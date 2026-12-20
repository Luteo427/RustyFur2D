# Записи 1024001–1025000

[По модулям](README.md) · [Предыдущий том](symbols-1024.md) · [Следующий том](symbols-1026.md)

<a id="sym-1024001"></a>

## FHierarchyCategoryViewModel::GetCategoryName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1174 · function

```
FText FHierarchyCategoryViewModel::GetCategoryName() const
```

AST · строки 1174–1174

```
1174 Возвращает GetData<UHierarchyCategory>()->GetCategoryAsText()
```

<a id="sym-1024002"></a>

## FHierarchyCategoryViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1176 · function

```
FResultWithUserFeedback FHierarchyCategoryViewModel::IsEditableByUser()
```

Возвращает результат FResultWithUserFeedback с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1176

```
1176 Возвращает FResultWithUserFeedback(true)
```

<a id="sym-1024003"></a>

## FHierarchyCategoryViewModel::CanHaveChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1177 · function

```
FResultWithUserFeedback FHierarchyCategoryViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1177–1177

```
1177 Возвращает true
```

<a id="sym-1024004"></a>

## FHierarchyCategoryViewModel::CanDragInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1178 · function

```
FResultWithUserFeedback FHierarchyCategoryViewModel::CanDragInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1178–1178

```
1178 Возвращает true
```

<a id="sym-1024005"></a>

## FHierarchyCategoryViewModel::CanRenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1179 · function

```
bool FHierarchyCategoryViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1179–1179

```
1179 Возвращает true
```

<a id="sym-1024006"></a>

## FHierarchyCategoryViewModel::RenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1180 · function

```
void FHierarchyCategoryViewModel::RenameInternal(FName NewName)
```

AST · строки 1180–1180

```
1180 Вызывает GetDataMutable<UHierarchyCategory>()->SetCategoryName(NewName)
```

<a id="sym-1024007"></a>

## FHierarchyCategoryViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1182 · prototype

```
UE_API FResultWithUserFeedback FHierarchyCategoryViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElement)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023423)

<a id="sym-1024008"></a>

## FHierarchyCategoryViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1183 · prototype

```
UE_API FResultWithUserFeedback FHierarchyCategoryViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023424)

<a id="sym-1024009"></a>

## FHierarchyCategoryViewModel::GetRowStyle

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1185 · prototype

```
UE_API const FTableRowStyle * FHierarchyCategoryViewModel::GetRowStyle() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023535)

<a id="sym-1024010"></a>

## FSectionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1191 · function

```
FSectionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSectionDragDropOp,FHierarchyDragDropOp)
```

Границы Ctags · строки 1191–1193

```
1193 Пустое тело функции.
```

<a id="sym-1024011"></a>

## FSectionDragDropOp::GetDraggedSection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1195 · function

```
TWeakPtr<FHierarchySectionViewModel> FSectionDragDropOp::GetDraggedSection() const
```

AST · строки 1195–1195

```
1195 Возвращает StaticCastSharedPtr<FHierarchySectionViewModel>(GetDraggedElement().Pin())
```

<a id="sym-1024012"></a>

## FSectionDragDropOp::CreateCustomDecorator

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1197 · prototype

```
UE_API TSharedRef<SWidget> FSectionDragDropOp::CreateCustomDecorator() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023557)

<a id="sym-1024013"></a>

## FDataLayerActorTreeItemData::FDataLayerActorTreeItemData

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 21 · function

```
FDataLayerActorTreeItemData::FDataLayerActorTreeItemData(AActor * InActor,UDataLayerInstance * InDataLayerInstance)
```

AST · строки 21–24

```
22 Инициализирует — : Actor(InActor) , DataLayerInstance(InDataLayerInstance)
24 Пустое тело функции.
```

<a id="sym-1024014"></a>

## FDataLayerActorTreeItem::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 35 · prototype

```
FDataLayerActorTreeItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FFilterPredicate,const AActor *,const UDataLayerInstance * InDataLayerInstance)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const AActor *,const UDataLayerInstance * InDataLayerInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1024015"></a>

## FDataLayerActorTreeItem::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 36 · prototype

```
FDataLayerActorTreeItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FInteractivePredicate,const AActor *,const UDataLayerInstance * InDataLayerInstance)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const AActor *,const UDataLayerInstance * InDataLayerInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1024016"></a>

## FDataLayerActorTreeItem::FDataLayerActorTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 38 · function

```
FDataLayerActorTreeItem::FDataLayerActorTreeItem(const FDataLayerActorTreeItemData & InData)
```

AST · строки 38–44

```
39 Инициализирует — : FActorTreeItem(InData.Actor.Get()) , DataLayerInstance(InData.DataLayerInstance) , IDDataLayerActor(FDataLayerActorTreeItem::ComputeTreeItemID(Actor.Get(), DataLayerInstance.Get()))
43 Вызывает UpdateDisplayStringInternal()
```

<a id="sym-1024017"></a>

## FDataLayerActorTreeItem::GetDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 46 · function

```
UDataLayerInstance * FDataLayerActorTreeItem::GetDataLayer() const
```

Возвращает результат DataLayerInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает DataLayerInstance.Get()
```

<a id="sym-1024018"></a>

## FDataLayerActorTreeItem::GetActor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 48 · function

```
const AActor * FDataLayerActorTreeItem::GetActor() const
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Actor.Get()
```

<a id="sym-1024019"></a>

## FDataLayerActorTreeItem::GetActor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 49 · function

```
AActor * FDataLayerActorTreeItem::GetActor()
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Actor.Get()
```

<a id="sym-1024020"></a>

## FDataLayerActorTreeItem::ComputeTreeItemID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 51 · function

```
FSceneOutlinerTreeItemID FDataLayerActorTreeItem::ComputeTreeItemID(AActor * InActor,const UDataLayerInstance * InDataLayerInstance)
```

AST · строки 51–60

```
53 Объявляет — FObjectKey ActorKey(InActor);
54 Объявляет — FObjectKey DataLayerInstanceKey(InDataLayerInstance);
56 Объявляет — FArchiveMD5 Ar;
57 Операция — Ar << ActorKey << DataLayerInstanceKey
59 Возвращает FSceneOutlinerTreeItemID(Ar.GetGuidFromHash())
```

<a id="sym-1024021"></a>

## FDataLayerActorTreeItem::Filter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 62 · function

```
bool FDataLayerActorTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 62–65

```
64 Возвращает Pred.Execute(Actor.Get(), DataLayerInstance.Get())
```

<a id="sym-1024022"></a>

## FDataLayerActorTreeItem::GetInteractiveState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 67 · function

```
bool FDataLayerActorTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 67–70

```
69 Возвращает Pred.Execute(Actor.Get(), DataLayerInstance.Get())
```

<a id="sym-1024023"></a>

## FDataLayerActorTreeItem::IsValid

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 73 · function

```
bool FDataLayerActorTreeItem::IsValid() const
```

AST · строки 73–73

```
73 Возвращает Actor.IsValid() && DataLayerInstance.IsValid()
```

<a id="sym-1024024"></a>

## FDataLayerActorTreeItem::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 74 · function

```
FSceneOutlinerTreeItemID FDataLayerActorTreeItem::GetID() const
```

AST · строки 74–74

```
74 Возвращает IDDataLayerActor
```

<a id="sym-1024025"></a>

## FDataLayerActorTreeItem::ShouldShowVisibilityState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 75 · function

```
bool FDataLayerActorTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1024026"></a>

## FDataLayerActorTreeItem::HasVisibilityInfo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 76 · function

```
bool FDataLayerActorTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1024027"></a>

## FDataLayerActorTreeItem::OnVisibilityChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 77 · function

```
void FDataLayerActorTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1024028"></a>

## FDataLayerActorTreeItem::GetVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 78 · function

```
bool FDataLayerActorTreeItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1024029"></a>

## FDataLayerActorTreeItem::UpdateDisplayString

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 83 · function

```
void FDataLayerActorTreeItem::UpdateDisplayString()
```

Передаёт управление UpdateDisplayStringInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает UpdateDisplayStringInternal()
```

<a id="sym-1024030"></a>

## FDataLayerActorTreeItem::UpdateDisplayStringInternal

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerActorTreeItem.h, строка 90 · function

```
void FDataLayerActorTreeItem::UpdateDisplayStringInternal()
```

AST · строки 90–103

```
92 Вызывает FActorTreeItem::UpdateDisplayString()
94 Если (UWorld* OwningWorld = Actor.IsValid() ? Actor->GetWorld() : nullptr)
96   Объявляет — ULevel* Level = Actor.IsValid() ? Actor->GetLevel() : nullptr;
97   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld);
98   Если (LevelInstanceSubsystem && Level && (Level != OwningWorld->GetCurrentLevel()))
100     Записывает в DisplayString значение LevelInstanceSubsystem->PrefixWithParentLevelInstanceActorLabels(DisplayString, Level)
```

<a id="sym-1024031"></a>

## FDataLayerDragDropOp::Construct

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerDragDropOp.cpp, строка 18 · function

```
void FDataLayerDragDropOp::Construct()
```

AST · строки 18–33

```
20 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("DataLayer.Editor"));
21 Если (DataLayerInstances.Num() == 1 && DataLayerInstances[0].IsValid())
23   Вызывает SetToolTip(FText::FromString(DataLayerInstances[0]->GetDataLayerShortName()), Icon)
25 Иначе
27   Объявляет — FText Text = FText::Format(NSLOCTEXT("FDataLayerDragDropOp", "MultipleFormat", "{0} DataLayers"), DataLayerInstances.Num());
28   Вызывает SetToolTip(Text, Icon)
31 Вызывает SetupDefaults()
32 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-1024032"></a>

## FDataLayerActorMoveOp::Construct

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerDragDropOp.cpp, строка 35 · function

```
void FDataLayerActorMoveOp::Construct()
```

AST · строки 35–56

```
38 Объявляет — TArray< TWeakObjectPtr< AActor > > Actors;
39 Вызывает Algo::TransformIf(DataLayerActorMoveElements, Actors, [](const FDataLayerActorMoveElement& MoveElement) { return MoveElement.Key.IsValid(); }, [](const FDataLayerActorMoveElement& MoveElement) { return MoveElement.Key; })
41 Объявляет — UClass* CommonSelClass = nullptr;
42 Объявляет — const FSlateBrush* Icon = FClassIconFinder::FindIconForActors(Actors, CommonSelClass);
44 Если (DataLayerActorMoveElements.Num() == 1)
46   Вызывает SetToolTip(FText::FromString(DataLayerActorMoveElements[0].Key->GetActorLabel()), Icon)
48 Иначе
50   Объявляет — const FText Text = FText::Format(NSLOCTEXT("FDataLayerActorDragDropOp", "FormatActors", "{0} Actors"), DataLayerActorMoveElements.Num());
51   Вызывает SetToolTip(Text, Icon)
54 Вызывает SetupDefaults()
55 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-1024033"></a>

## FDataLayerActorMoveOp::Construct::__anone73e2ff20102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerDragDropOp.cpp, строка 39 · function

```
FDataLayerActorMoveOp::Construct::__anone73e2ff20102(const FDataLayerActorMoveElement& MoveElement)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024033)

<a id="sym-1024034"></a>

## FDataLayerActorMoveOp::Construct::__anone73e2ff20202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerDragDropOp.cpp, строка 39 · function

```
FDataLayerActorMoveOp::Construct::__anone73e2ff20202(const FDataLayerActorMoveElement& MoveElement)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024034)

<a id="sym-1024035"></a>

## UDataLayerEditorState::UDataLayerEditorState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 13 · function

```
UDataLayerEditorState::UDataLayerEditorState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1024036"></a>

## UDataLayerEditorState::GetCategoryText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 18 · function

```
FText UDataLayerEditorState::GetCategoryText() const
```

AST · строки 18–21

```
20 Возвращает FText(LOCTEXT("DataLayersEditorStateCategoryText", "Data Layers"))
```

<a id="sym-1024037"></a>

## UDataLayerEditorState::CaptureState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 23 · function

```
UEditorState::FOperationResult UDataLayerEditorState::CaptureState()
```

AST · строки 23–53

```
25 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetStateWorld());
26 Если (!DataLayerManager)
28   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("CaptureStateSkipped_NoDataLayerManager", "No data layer manager, world is probably not partitioned"))
31 Вызывает DataLayerManager->ForEachDataLayerInstance([this](const UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance && DataLayerInstance->GetAsset()) { if (DataLayerInstance->IsLoadedInEditor() != DataLayerInstance->IsInitiallyLoadedInEditor()) { if (DataLayerInstance->IsLoadedInEditor()) { LoadedDataLayers.Add(DataLayerInstance->GetAsset()); } else { NotLoadedDataLayers.Add(DataLayerInstance->GetAsset()); } } } return true; })
51 Объявляет — FOperationResult::EResult OperationResult = LoadedDataLayers.IsEmpty() && NotLoadedDataLayers.IsEmpty() ? FOperationResult::Skipped : FOperationResult::Success;
52 Возвращает FOperationResult(OperationResult, FText::Format(LOCTEXT("CaptureStateSuccess", "LoadedDataLayers={0}, NotLoadedDataLayers={1}"), LoadedDataLayers.Num(), NotLoadedDataLayers.Num()))
```

<a id="sym-1024038"></a>

## UDataLayerEditorState::CaptureState::__anonfccccd480102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 32 · function

```
UDataLayerEditorState::CaptureState::__anonfccccd480102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 32–49

```
31 Захват лямбды — [this]
33 Если (DataLayerInstance && DataLayerInstance->GetAsset())
35   Если (DataLayerInstance->IsLoadedInEditor() != DataLayerInstance->IsInitiallyLoadedInEditor())
37     Если (DataLayerInstance->IsLoadedInEditor())
39       Вызывает LoadedDataLayers.Add(DataLayerInstance->GetAsset())
41     Иначе
43       Вызывает NotLoadedDataLayers.Add(DataLayerInstance->GetAsset())
48 Возвращает true
```

<a id="sym-1024039"></a>

## UDataLayerEditorState::RestoreState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 55 · function

```
UEditorState::FOperationResult UDataLayerEditorState::RestoreState() const
```

AST · строки 55–122

```
57 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetStateWorld());
58 Если (!DataLayerManager)
60   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("RestoreStateSkipped_NoDataLayerManager", "No data layer manager, world is probably not partitioned"))
64 Объявляет — TMap<const UDataLayerInstance*, bool> DataLayersLoadedInEditor;
67 Перебор — for (const TObjectPtr<const UDataLayerAsset>& DataLayerAsset : NotLoadedDataLayers)
69   Если (DataLayerAsset != nullptr)
71     Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerAsset);
72     Если (DataLayerInstance != nullptr)
74       Вызывает DataLayersLoadedInEditor.Emplace(DataLayerInstance, false)
80 Перебор — for (const TObjectPtr<const UDataLayerAsset>& DataLayerAsset : LoadedDataLayers)
82   Если (DataLayerAsset != nullptr)
84     Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerAsset);
85     Если (DataLayerInstance != nullptr)
87       Вызывает DataLayersLoadedInEditor.Emplace(DataLayerInstance, true)
92 Объявляет — TArray<UDataLayerInstance*> DataLayersLoaded;
93 Объявляет — TArray<UDataLayerInstance*> DataLayersUnloaded;
94 Вызывает DataLayerManager->ForEachDataLayerInstance([&DataLayersLoaded, &DataLayersUnloaded, &DataLayersLoadedInEditor](UDataLayerInstance* DataLayerInstance) { bool bDataLayerLoadedInEditor = DataLayerInstance->IsInitiallyLoadedInEditor(); if (bool* bBookmarkValue = DataLayersLoadedInEditor.Find(DataLayerInstance)) { bDataLayerLoadedInEditor = *bBookmarkValue; } TArray<UDataLayerInstance*>& DataLayersArray = bDataLayerLoadedInEditor ? DataLayersLoaded : DataLayersUnloaded; DataLayersArray.Add(DataLayerInstance); // Visibility of Data Layers is not currently saved to users settings or world bookmarks // Until then, we restore them to their initial visibility DataLayerInstance->SetVisible(DataLayerInstance->IsInitiallyVisible()); return true; })
112 Если (UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get())
114   Объявляет — const bool LOAD_DATALAYER = true;
115   Объявляет — const bool UNLOAD_DATALAYER = false;
116   Объявляет — const bool FROM_USER_CHANGE = true;
117   Вызывает DataLayerEditorSubsystem->SetDataLayersIsLoadedInEditor(DataLayersLoaded, LOAD_DATALAYER, FROM_USER_CHANGE)
118   Вызывает DataLayerEditorSubsystem->SetDataLayersIsLoadedInEditor(DataLayersUnloaded, UNLOAD_DATALAYER, FROM_USER_CHANGE)
121 Возвращает FOperationResult(FOperationResult::Success, FText::Format(LOCTEXT("RestoreStateSuccess", "LoadedDataLayers={0}, NotLoadedDataLayers={1}"), LoadedDataLayers.Num(), NotLoadedDataLayers.Num()))
```

<a id="sym-1024040"></a>

## UDataLayerEditorState::RestoreState::__anonfccccd480202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorState.cpp, строка 95 · function

```
UDataLayerEditorState::RestoreState::__anonfccccd480202(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 95–110

```
94 Захват лямбды — [&DataLayersLoaded, &DataLayersUnloaded, &DataLayersLoadedInEditor]
96 Объявляет — bool bDataLayerLoadedInEditor = DataLayerInstance->IsInitiallyLoadedInEditor();
97 Если (bool* bBookmarkValue = DataLayersLoadedInEditor.Find(DataLayerInstance))
99   Записывает в bDataLayerLoadedInEditor значение *bBookmarkValue
102 Объявляет — TArray<UDataLayerInstance*>& DataLayersArray = bDataLayerLoadedInEditor ? DataLayersLoaded : DataLayersUnloaded;
103 Вызывает DataLayersArray.Add(DataLayerInstance)
107 Вызывает DataLayerInstance->SetVisible(DataLayerInstance->IsInitiallyVisible())
109 Возвращает true
```

<a id="sym-1024041"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 79 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataLayerEditorSubsystem,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1024042"></a>

## FDataLayerCreationParameters::FDataLayerCreationParameters

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 85 · function

```
FDataLayerCreationParameters::FDataLayerCreationParameters()
```

AST · строки 85–89

```
86 Инициализирует — : DataLayerAsset(nullptr) , WorldDataLayers(nullptr) , bIsPrivate(false)
89 Пустое тело функции.
```

<a id="sym-1024043"></a>

## FDataLayersBroadcast::FDataLayersBroadcast

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 97 · prototype

```
FDataLayersBroadcast::FDataLayersBroadcast(UDataLayerEditorSubsystem * InDataLayerEditorSubsystem)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024058)

<a id="sym-1024044"></a>

## FDataLayersBroadcast::~FDataLayersBroadcast

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 98 · prototype

```
FDataLayersBroadcast::~FDataLayersBroadcast()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024059)

<a id="sym-1024045"></a>

## FDataLayersBroadcast::Deinitialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 99 · prototype

```
void FDataLayersBroadcast::Deinitialize()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024060)

<a id="sym-1024046"></a>

## FDataLayersBroadcast::Initialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 102 · prototype

```
void FDataLayersBroadcast::Initialize()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024061)

<a id="sym-1024047"></a>

## FDataLayersBroadcast::OnEditorMapChange

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 103 · function

```
void FDataLayersBroadcast::OnEditorMapChange(uint32 MapChangeFlags=0)
```

Передаёт управление DataLayerEditorSubsystem->EditorMapChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает DataLayerEditorSubsystem->EditorMapChange()
```

<a id="sym-1024048"></a>

## FDataLayersBroadcast::OnPostUndoRedo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 104 · function

```
void FDataLayersBroadcast::OnPostUndoRedo()
```

Передаёт управление DataLayerEditorSubsystem->PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает DataLayerEditorSubsystem->PostUndoRedo()
```

<a id="sym-1024049"></a>

## FDataLayersBroadcast::OnNewActorsPlaced

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 105 · function

```
void FDataLayersBroadcast::OnNewActorsPlaced(UObject * ObjToUse,const TArray<AActor * > & PlacedActors)
```

Передаёт управление DataLayerEditorSubsystem->OnNewActorsPlaced с аргументами ObjToUse, PlacedActors. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает DataLayerEditorSubsystem->OnNewActorsPlaced(ObjToUse, PlacedActors)
```

<a id="sym-1024050"></a>

## FDataLayersBroadcast::OnEditorActorReplaced

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 106 · function

```
void FDataLayersBroadcast::OnEditorActorReplaced(AActor * OldActor,AActor * NewActor)
```

Передаёт управление DataLayerEditorSubsystem->OnEditorActorReplaced с аргументами OldActor, NewActor. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает DataLayerEditorSubsystem->OnEditorActorReplaced(OldActor, NewActor)
```

<a id="sym-1024051"></a>

## FDataLayersBroadcast::OnCurrentLevelChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 107 · function

```
void FDataLayersBroadcast::OnCurrentLevelChanged(ULevel * InNewLevel,ULevel * InOldLevel,UWorld * InWorld)
```

Передаёт управление DataLayerEditorSubsystem->EditorRefreshDataLayerBrowser без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает DataLayerEditorSubsystem->EditorRefreshDataLayerBrowser()
```

<a id="sym-1024052"></a>

## FDataLayersBroadcast::OnPostWorldInitialization

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 108 · function

```
void FDataLayersBroadcast::OnPostWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 108–108

```
108 Если (World == DataLayerEditorSubsystem->GetWorld())
108   Вызывает DataLayerEditorSubsystem->EditorMapChange()
```

<a id="sym-1024053"></a>

## FDataLayersBroadcast::OnObjectPostEditChange

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 109 · prototype

```
void FDataLayersBroadcast::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024071)

<a id="sym-1024054"></a>

## FDataLayersBroadcast::OnLevelActorsAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 110 · function

```
void FDataLayersBroadcast::OnLevelActorsAdded(AActor * InActor)
```

Передаёт управление DataLayerEditorSubsystem->InitializeNewActorDataLayers с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает DataLayerEditorSubsystem->InitializeNewActorDataLayers(InActor)
```

<a id="sym-1024055"></a>

## FDataLayersBroadcast::OnLevelSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 111 · function

```
void FDataLayersBroadcast::OnLevelSelectionChanged(UObject * InObject)
```

Передаёт управление DataLayerEditorSubsystem->OnSelectionChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает DataLayerEditorSubsystem->OnSelectionChanged()
```

<a id="sym-1024056"></a>

## FDataLayersBroadcast::OnExternalDataLayerAssetRegistrationStateChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 112 · function

```
void FDataLayersBroadcast::OnExternalDataLayerAssetRegistrationStateChanged(const UExternalDataLayerAsset * ExternalDataLayerAsset,EExternalDataLayerRegistrationState OldState,EExternalDataLayerRegistrationState NewState)
```

Передаёт управление DataLayerEditorSubsystem->OnExternalDataLayerAssetRegistrationStateChanged с аргументами ExternalDataLayerAsset, OldState, NewState. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает DataLayerEditorSubsystem->OnExternalDataLayerAssetRegistrationStateChanged(ExternalDataLayerAsset, OldState, NewState)
```

<a id="sym-1024057"></a>

## FDataLayersBroadcast::OnLevelEditorDragDropWorldSurrogateReferencingObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 113 · function

```
TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject> FDataLayersBroadcast::OnLevelEditorDragDropWorldSurrogateReferencingObject(UWorld * ReferencingWorld,const FSoftObjectPath & Object)
```

Возвращает результат DataLayerEditorSubsystem->OnLevelEditorDragDropWorldSurrogateReferencingObject с аргументами ReferencingWorld, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает DataLayerEditorSubsystem->OnLevelEditorDragDropWorldSurrogateReferencingObject(ReferencingWorld, Object)
```

<a id="sym-1024058"></a>

## FDataLayersBroadcast::FDataLayersBroadcast

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 119 · function

```
FDataLayersBroadcast::FDataLayersBroadcast(UDataLayerEditorSubsystem * InDataLayerEditorSubsystem)
```

AST · строки 119–124

```
120 Инициализирует — : DataLayerEditorSubsystem(InDataLayerEditorSubsystem) , bIsInitialized(false)
123 Вызывает Initialize()
```

<a id="sym-1024059"></a>

## FDataLayersBroadcast::~FDataLayersBroadcast

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 126 · function

```
FDataLayersBroadcast::~FDataLayersBroadcast()
```

Передаёт управление Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Deinitialize()
```

<a id="sym-1024060"></a>

## FDataLayersBroadcast::Deinitialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 131 · function

```
void FDataLayersBroadcast::Deinitialize()
```

AST · строки 131–160

```
133 Если (bIsInitialized)
135   Записывает в bIsInitialized значение false
137   Если (!IsEngineExitRequested())
139     Вызывает FEditorDelegates::MapChange.RemoveAll(this)
140     Вызывает FEditorDelegates::PostUndoRedo.RemoveAll(this)
141     Вызывает FEditorDelegates::OnNewActorsPlaced.RemoveAll(this)
142     Вызывает FEditorDelegates::OnEditorActorReplaced.RemoveAll(this)
143     Вызывает FWorldDelegates::OnCurrentLevelChanged.RemoveAll(this)
144     Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
145     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
146     Если (GEngine)
148       Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
150     Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
151     Вызывает USelection::SelectObjectEvent.RemoveAll(this)
152     Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
153     Вызывает ExternalDataLayerEngineSubsystem.OnExternalDataLayerAssetRegistrationStateChanged.RemoveAll(this)
154     Если (ULevelEditorDragDropHandler* DragDrop = GEditor ? GEditor->GetLevelEditorDragDropHandler() : nullptr)
156       Вызывает DragDrop->OnLevelEditorDragDropWorldSurrogateReferencingObject().Unbind()
```

<a id="sym-1024061"></a>

## FDataLayersBroadcast::Initialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 162 · function

```
void FDataLayersBroadcast::Initialize()
```

AST · строки 162–274

```
164 Если (!bIsInitialized)
166   Записывает в bIsInitialized значение true
167   Вызывает FEditorDelegates::MapChange.AddRaw(this, &FDataLayersBroadcast::OnEditorMapChange)
168   Вызывает FEditorDelegates::PostUndoRedo.AddRaw(this, &FDataLayersBroadcast::OnPostUndoRedo)
169   Вызывает FEditorDelegates::OnNewActorsPlaced.AddRaw(this, &FDataLayersBroadcast::OnNewActorsPlaced)
170   Вызывает FEditorDelegates::OnEditorActorReplaced.AddRaw(this, &FDataLayersBroadcast::OnEditorActorReplaced)
171   Вызывает FWorldDelegates::OnCurrentLevelChanged.AddRaw(this, &FDataLayersBroadcast::OnCurrentLevelChanged)
172   Вызывает FWorldDelegates::OnPostWorldInitialization.AddRaw(this, &FDataLayersBroadcast::OnPostWorldInitialization)
173   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDataLayersBroadcast::OnObjectPostEditChange)
174   Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FDataLayersBroadcast::OnLevelActorsAdded)
175   Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FDataLayersBroadcast::OnLevelSelectionChanged)
176   Вызывает USelection::SelectObjectEvent.AddRaw(this, &FDataLayersBroadcast::OnLevelSelectionChanged)
177   Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
178   Вызывает ExternalDataLayerEngineSubsystem.OnExternalDataLayerAssetRegistrationStateChanged.AddRaw(this, &FDataLayersBroadcast::OnExternalDataLayerAssetRegistrationStateChanged)
180   Если (ULevelEditorDragDropHandler* DragDrop = GEditor->GetLevelEditorDragDropHandler())
182     Вызывает DragDrop->OnLevelEditorDragDropWorldSurrogateReferencingObject().BindRaw(this, &FDataLayersBroadcast::OnLevelEditorDragDropWorldSurrogateReferencingObject)
185   Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
189     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(NAME_CurrentDataLayerColor, LOCTEXT("CurrentDataLayerColor", "Current Data Layer Color"), [](const UPrimitiveComponent* InPrimitiveComponent) -> FLinearColor { if (AActor* Actor = InPrimitiveComponent->GetOwner()) { for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances()) { if (DataLayerInstance->IsActorEditorContextCurrentColorized()) { return DataLayerInstance->GetDebugColor(); } } for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances()) { if (DataLayerInstance->IsInActorEditorContext()) { return FLinearColor::White; } } } return FLinearColor::Gray; }, []() {}, LOCTEXT("CurrentDataLayerColor_ToolTip", "Colorize actor using its Data Layer Debug Color only if the Data Layer is in the Actor Editor Context. White means multiple values, the rest is Gray.") )
214     Объявляет — auto GetActorExternalDataLayerInstance = [](AActor* InActor) -> const UDataLayerInstance* { if (const UExternalDataLayerAsset* ExternalDataLayerAsset = InActor ? InActor->GetExternalDataLayerAsset() : nullptr) { if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor)) { if (const UDataLayerInstance* ExternalDataLayerInstance = DataLayerManager->GetDataLayerInstance(ExternalDataLayerAsset)) { return ExternalDataLayerInstance; } } } return nullptr; };
233     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(NAME_RuntimeDataLayerColor, LOCTEXT("RuntimeDataLayerColor", "Runtime Data Layer Color"), [](const UPrimitiveComponent* InPrimitiveComponent) -> FLinearColor { if (AActor* Actor = InPrimitiveComponent->GetOwner()) { TArray<const UDataLayerInstance*> RuntimeDataLayerInstances; Algo::TransformIf(Actor->GetDataLayerInstances(), RuntimeDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsRuntime(); }, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance; }); if (uint32 Count = RuntimeDataLayerInstances.Num()) { if (Count == 1) { return RuntimeDataLayerInstances[0]->GetDebugColor(); } else if (Count == 2) { if (RuntimeDataLayerInstances[0]->IsA<UExternalDataLayerInstance>()) { return RuntimeDataLayerInstances[1]->GetDebugColor(); } else if (RuntimeDataLayerInstances[1]->IsA<UExternalDataLayerInstance>()) { return RuntimeDataLayerInstances[0]->GetDebugColor(); } } return FLinearColor::White; } } return FLinearColor::Gray; }, []() {}, LOCTEXT("RuntimeDataLayerColor_ToolTip", "Colorize actor using its Data Layer Debug Color only if the Data Layer is in the Actor Editor Context. White means multiple values, the rest is Gray."))
265     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(NAME_ExternalDataLayerColor, LOCTEXT("ExternalDataLayerColor", "External Data Layer Color"), [&GetActorExternalDataLayerInstance](const UPrimitiveComponent* InPrimitiveComponent) -> FLinearColor { const UDataLayerInstance* ExternalDataLayerInstance = GetActorExternalDataLayerInstance(InPrimitiveComponent->GetOwner()); return ExternalDataLayerInstance ? ExternalDataLayerInstance->GetDebugColor() : FLinearColor::Gray; }, []() {}, LOCTEXT("ExternalDataLayerColor_ToolTip", "Colorize actor using its External Data Layer Debug Color (Use Gray if none)."))
```

<a id="sym-1024062"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 190 · function

```
FLinearColor FDataLayersBroadcast::Initialize::__anon8218d5560102(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 190–210

```
189 Захват лямбды — []
191 Если (AActor* Actor = InPrimitiveComponent->GetOwner())
193   Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances())
195     Если (DataLayerInstance->IsActorEditorContextCurrentColorized())
197       Возвращает DataLayerInstance->GetDebugColor()
201   Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances())
203     Если (DataLayerInstance->IsInActorEditorContext())
205       Возвращает FLinearColor::White
209 Возвращает FLinearColor::Gray
```

<a id="sym-1024063"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 211 · function

```
FDataLayersBroadcast::Initialize::__anon8218d5560202()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — []
211 Пустое тело функции.
```

<a id="sym-1024064"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 215 · function

```
const UDataLayerInstance * FDataLayersBroadcast::Initialize::__anon8218d5560302(AActor* InActor)
```

Лямбда AST · строки 215–227

```
214 Захват лямбды — []
216 Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = InActor ? InActor->GetExternalDataLayerAsset() : nullptr)
218   Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor))
220     Если (const UDataLayerInstance* ExternalDataLayerInstance = DataLayerManager->GetDataLayerInstance(ExternalDataLayerAsset))
222       Возвращает ExternalDataLayerInstance
226 Возвращает nullptr
```

<a id="sym-1024065"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 234 · function

```
FLinearColor FDataLayersBroadcast::Initialize::__anon8218d5560402(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 234–260

```
233 Захват лямбды — []
235 Если (AActor* Actor = InPrimitiveComponent->GetOwner())
237   Объявляет — TArray<const UDataLayerInstance*> RuntimeDataLayerInstances;
238   Вызывает Algo::TransformIf(Actor->GetDataLayerInstances(), RuntimeDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsRuntime(); }, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance; })
239   Если (uint32 Count = RuntimeDataLayerInstances.Num())
241     Если (Count == 1)
243       Возвращает RuntimeDataLayerInstances[0]->GetDebugColor()
245     Иначе
245       Если (Count == 2)
247         Если (RuntimeDataLayerInstances[0]->IsA<UExternalDataLayerInstance>())
249           Возвращает RuntimeDataLayerInstances[1]->GetDebugColor()
251         Иначе
251           Если (RuntimeDataLayerInstances[1]->IsA<UExternalDataLayerInstance>())
253             Возвращает RuntimeDataLayerInstances[0]->GetDebugColor()
256     Возвращает FLinearColor::White
259 Возвращает FLinearColor::Gray
```

<a id="sym-1024066"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560402::__anon8218d5560502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 238 · function

```
FDataLayersBroadcast::Initialize::__anon8218d5560402::__anon8218d5560502(const UDataLayerInstance* DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024066)

<a id="sym-1024067"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560402::__anon8218d5560602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 238 · function

```
FDataLayersBroadcast::Initialize::__anon8218d5560402::__anon8218d5560602(const UDataLayerInstance* DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024067)

<a id="sym-1024068"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 261 · function

```
FDataLayersBroadcast::Initialize::__anon8218d5560702()
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — []
261 Пустое тело функции.
```

<a id="sym-1024069"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 266 · function

```
FLinearColor FDataLayersBroadcast::Initialize::__anon8218d5560802(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 266–269

```
265 Захват лямбды — [&GetActorExternalDataLayerInstance]
267 Объявляет — const UDataLayerInstance* ExternalDataLayerInstance = GetActorExternalDataLayerInstance(InPrimitiveComponent->GetOwner());
268 Возвращает ExternalDataLayerInstance ? ExternalDataLayerInstance->GetDebugColor() : FLinearColor::Gray
```

<a id="sym-1024070"></a>

## FDataLayersBroadcast::Initialize::__anon8218d5560902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 270 · function

```
FDataLayersBroadcast::Initialize::__anon8218d5560902()
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — []
270 Пустое тело функции.
```

<a id="sym-1024071"></a>

## FDataLayersBroadcast::OnObjectPostEditChange

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 276 · function

```
void FDataLayersBroadcast::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 276–303

```
278 Если (!Object || Object->IsTemplate() || PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
280   Завершает вызов без значения
284 Объявляет — const UWorld* World = Object->GetWorld();
285 Объявляет — const bool bIsGameWorld = World && World->IsGameWorld();
286 Если (!bIsGameWorld)
288   Объявляет — bool bRefresh = false;
289   Если (Object->IsA<UDataLayerInstance>() || Object->IsA<UDataLayerAsset>())
291     Записывает в bRefresh значение true
293   Иначе
293     Если (const AActor* Actor = Cast<AActor>(Object))
295       Записывает в bRefresh значение Actor->IsPropertyChangedAffectingDataLayers(PropertyChangedEvent)
297   Если (bRefresh)
300     Вызывает DataLayerEditorSubsystem->EditorRefreshDataLayerBrowser()
```

<a id="sym-1024072"></a>

## UDataLayerEditorSubsystem::UDataLayerEditorSubsystem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 315 · function

```
UDataLayerEditorSubsystem::UDataLayerEditorSubsystem()
```

AST · строки 315–320

```
316 Инициализирует — : bRebuildSelectedDataLayersFromEditorSelection(false) , bAsyncBroadcastDataLayerChanged(false) , bAsyncUpdateAllActorsVisibility(false) , bAsyncInvalidateViewports(false)
320 Пустое тело функции.
```

<a id="sym-1024073"></a>

## UDataLayerEditorSubsystem::Get

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 322 · function

```
UDataLayerEditorSubsystem * UDataLayerEditorSubsystem::Get()
```

AST · строки 322–325

```
324 Возвращает GEditor ? GEditor->GetEditorSubsystem<UDataLayerEditorSubsystem>() : nullptr
```

<a id="sym-1024074"></a>

## UDataLayerEditorSubsystem::Initialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 327 · function

```
void UDataLayerEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 327–374

```
329 Вызывает Collection.InitializeDependency<UActorEditorContextSubsystem>()
331 Вызывает Super::Initialize(Collection)
334 Записывает в DataLayersBroadcast значение MakeShareable(new FDataLayersBroadcast(this))
336 Вызывает UpdateRegisteredWorldDelegates()
338 Вызывает UActorEditorContextSubsystem::Get()->RegisterClient(this)
341 Записывает в OnActorDataLayersEditorLoadingStateChangedEngineBridgeHandle значение DataLayerEditorLoadingStateChanged.AddStatic(&FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged)
343 Операция — class FDataLayerActorDescFilter : public IWorldPartitionActorLoaderInterface::FActorDescFilter { public: FDataLayerActorDescFilter(UDataLayerEditorSubsystem* InSubsystem) : Subsystem(InSubsystem) {} bool PassFilter(class UWorld* InWorld, const FWorldPartitionHandle& InHandle) override { if (!Subsystem->PassDataLayersFilter(InWorld, InHandle)) { return false; } return true; } // Leave [0,9] for Game code virtual uint32 GetFilterPriority() const { return 10; } virtual FText* GetFilterReason() const override { static FText UnloadedReason(LOCTEXT("DataLayerFilterReason", "Unloaded Datalayer")); return &UnloadedReason; } private: UDataLayerEditorSubsystem* Subsystem; }
370 Вызывает IWorldPartitionActorLoaderInterface::RegisterActorDescFilter(MakeShareable<IWorldPartitionActorLoaderInterface::FActorDescFilter>(new FDataLayerActorDescFilter(this)))
372 Вызывает Collection.InitializeDependency<UEditorStateSubsystem>()
373 Вызывает UEditorStateSubsystem::RegisterEditorStateType<UDataLayerEditorState>()
```

<a id="sym-1024075"></a>

## UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::FDataLayerActorDescFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 346 · function

```
UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::FDataLayerActorDescFilter(UDataLayerEditorSubsystem * InSubsystem)
```

AST · строки 346–346

```
346 Инициализирует — : Subsystem(InSubsystem)
346 Пустое тело функции.
```

<a id="sym-1024076"></a>

## UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::PassFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 347 · function

```
bool UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::PassFilter(class UWorld * InWorld,const FWorldPartitionHandle & InHandle)
```

AST · строки 347–355

```
349 Если (!Subsystem->PassDataLayersFilter(InWorld, InHandle))
351   Возвращает false
354 Возвращает true
```

<a id="sym-1024077"></a>

## UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::GetFilterPriority

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 358 · function

```
uint32 UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::GetFilterPriority() const
```

AST · строки 358–358

```
358 Возвращает 10
```

<a id="sym-1024078"></a>

## UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::GetFilterReason

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 360 · function

```
FText * UDataLayerEditorSubsystem::Initialize::FDataLayerActorDescFilter::GetFilterReason() const
```

AST · строки 360–364

```
362 Объявляет — static FText UnloadedReason(LOCTEXT("DataLayerFilterReason", "Unloaded Datalayer"));
363 Возвращает &UnloadedReason
```

<a id="sym-1024079"></a>

## UDataLayerEditorSubsystem::Deinitialize

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 376 · function

```
void UDataLayerEditorSubsystem::Deinitialize()
```

AST · строки 376–394

```
378 Вызывает UActorEditorContextSubsystem::Get()->UnregisterClient(this)
380 Вызывает Super::Deinitialize()
382 Вызывает DataLayersBroadcast->Deinitialize()
385 Вызывает DataLayerEditorLoadingStateChanged.Remove(OnActorDataLayersEditorLoadingStateChangedEngineBridgeHandle)
387 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
388   Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_RuntimeDataLayerColor)
389   Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_CurrentDataLayerColor)
390   Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_ExternalDataLayerColor)
393 Вызывает UEditorStateSubsystem::UnregisterEditorStateType<UDataLayerEditorState>()
```

<a id="sym-1024080"></a>

## UDataLayerEditorSubsystem::ShouldHandleActor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 396 · function

```
bool UDataLayerEditorSubsystem::ShouldHandleActor(AActor * InActor) const
```

AST · строки 396–403

```
398 Если (GIsReinstancing || InActor->bIsEditorPreviewActor || !InActor->IsPackageExternal() || !InActor->IsMainPackageActor() || !InActor->GetWorld() || (InActor->GetWorld() != GetWorld()))
400   Возвращает false
402 Возвращает true
```

<a id="sym-1024081"></a>

## UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 405 · function

```
const UExternalDataLayerInstance * UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance(AActor * InActor) const
```

AST · строки 405–453

```
407 Если (!ShouldHandleActor(InActor))
409   Возвращает nullptr
413 Если (IWorldPartitionEditorModule::Get().IsEditingContentBundle())
415   Возвращает nullptr
418 Объявляет — const UWorld* OwningWorld = InActor->GetWorld();
419 Объявляет — const UObject* OverrideSpawningLevelMountPointObject = ULevel::GetOverrideSpawningLevelMountPointObject();
420 Объявляет — const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(OwningWorld);
425 Объявляет — const UPackage* WorldPackage = OwningWorld ? OwningWorld->GetPackage() : nullptr;
426 Объявляет — auto IsInDifferentPluginThanWorld = [WorldPackage](const UObject* Object) -> bool { const UPackage* ObjectPackage = Object ? Object->GetPackage() : nullptr; return ObjectPackage && WorldPackage && FPackageName::GetPackageMountPoint(ObjectPackage->GetName()) != FPackageName::GetPackageMountPoint(WorldPackage->GetName()); };
434 Объявляет — const UExternalDataLayerAsset* ResolvedExternalDataLayerAsset = FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject(OverrideSpawningLevelMountPointObject);
435 Если (!ResolvedExternalDataLayerAsset && IsInDifferentPluginThanWorld(OverrideSpawningLevelMountPointObject))
438   Записывает в ResolvedExternalDataLayerAsset значение ExternalDataLayerManager ? ExternalDataLayerManager->GetMatchingExternalDataLayerAssetForObjectPath(OverrideSpawningLevelMountPointObject) : nullptr
440 Если (!ResolvedExternalDataLayerAsset && IsInDifferentPluginThanWorld(InActor->GetClass()))
443   Записывает в ResolvedExternalDataLayerAsset значение ExternalDataLayerManager ? ExternalDataLayerManager->GetMatchingExternalDataLayerAssetForObjectPath(InActor->GetClass()) : nullptr
445 Если (!ResolvedExternalDataLayerAsset)
448   Записывает в ResolvedExternalDataLayerAsset значение GetActorEditorContextCurrentExternalDataLayer()
451 Объявляет — const UExternalDataLayerInstance* ResolvedExternalDataLayerInstance = (ResolvedExternalDataLayerAsset && ExternalDataLayerManager) ? ExternalDataLayerManager->GetExternalDataLayerInstance(ResolvedExternalDataLayerAsset) : nullptr;
452 Возвращает ResolvedExternalDataLayerInstance
```

<a id="sym-1024082"></a>

## UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance::__anon8218d5560a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 427 · function

```
bool UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance::__anon8218d5560a02(const UObject* Object)
```

Лямбда AST · строки 427–431

```
426 Захват лямбды — [WorldPackage]
428 Объявляет — const UPackage* ObjectPackage = Object ? Object->GetPackage() : nullptr;
429 Возвращает ObjectPackage && WorldPackage && FPackageName::GetPackageMountPoint(ObjectPackage->GetName()) != FPackageName::GetPackageMountPoint(WorldPackage->GetName())
```

<a id="sym-1024083"></a>

## UDataLayerEditorSubsystem::MoveActorToExternalDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 455 · function

```
void UDataLayerEditorSubsystem::MoveActorToExternalDataLayer(AActor * InActor,const UExternalDataLayerInstance * InExternalDataLayerInstance,bool bInNotifyFailureReason)
```

AST · строки 455–466

```
457 Объявляет — FText FailureReason;
458 Если (!FExternalDataLayerHelper::MoveActorsToExternalDataLayer({ InActor }, InExternalDataLayerInstance, &FailureReason))
460   Если (bInNotifyFailureReason)
462     Вызывает UE_LOGF(LogWorldPartition, Warning, "%ls", *FailureReason.ToString())
463     Записывает в LastWarningNotification значение FailureReason
```

<a id="sym-1024084"></a>

## UDataLayerEditorSubsystem::OnActorPreSpawnInitialization

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 468 · function

```
void UDataLayerEditorSubsystem::OnActorPreSpawnInitialization(AActor * InActor)
```

AST · строки 468–475

```
470 Если (const UExternalDataLayerInstance* ExternalDataLayerInstance = GetActorSpawningExternalDataLayerInstance(InActor))
472   Вызывает check(!InActor->GetExternalDataLayerAsset())
473   Вызывает MoveActorToExternalDataLayer(InActor, ExternalDataLayerInstance)
```

<a id="sym-1024085"></a>

## UDataLayerEditorSubsystem::OnEditorActorReplaced

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 477 · function

```
void UDataLayerEditorSubsystem::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

AST · строки 477–505

```
480 Объявляет — const bool bForceTryApply = true;
481 Вызывает ApplyContext(InNewActor, bForceTryApply, InOldActor)
483 Если (ShouldHandleActor(InNewActor))
488   Объявляет — UPackage* ActorPackage = InNewActor->GetExternalPackage();
489   Объявляет — const UWorld* OwningWorld = InNewActor->GetWorld();
490   Если (const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(OwningWorld); ActorPackage && ExternalDataLayerManager)
494     Если (FExternalDataLayerHelper::IsExternalDataLayerPath(ActorPackage->GetPathName(), nullptr))
496       Объявляет — const UExternalDataLayerAsset* PackageDataLayerAsset = ExternalDataLayerManager->GetMatchingExternalDataLayerAssetForObjectPath(ActorPackage->GetPathName());
497       Если (PackageDataLayerAsset != InNewActor->GetExternalDataLayerAsset())
499         Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = ExternalDataLayerManager->GetExternalDataLayerInstance(PackageDataLayerAsset);
500         Вызывает MoveActorToExternalDataLayer(InNewActor, ExternalDataLayerInstance)
```

<a id="sym-1024086"></a>

## UDataLayerEditorSubsystem::OnNewActorsPlaced

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 507 · function

```
void UDataLayerEditorSubsystem::OnNewActorsPlaced(UObject * InObjToUse,const TArray<AActor * > & InPlacedActors)
```

AST · строки 507–515

```
509 Перебор — for (AActor* PlacedActor : InPlacedActors)
512   Объявляет — const bool bForceTryApply = true;
513   Вызывает ApplyContext(PlacedActor, bForceTryApply)
```

<a id="sym-1024087"></a>

## UDataLayerEditorSubsystem::GetTickableGameObjectWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 517 · function

```
UWorld * UDataLayerEditorSubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает GetWorld()
```

<a id="sym-1024088"></a>

## UDataLayerEditorSubsystem::GetTickableTickType

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 522 · function

```
ETickableTickType UDataLayerEditorSubsystem::GetTickableTickType() const
```

AST · строки 522–525

```
524 Возвращает IsTemplate() ? ETickableTickType::Never : ETickableTickType::Conditional
```

<a id="sym-1024089"></a>

## UDataLayerEditorSubsystem::IsTickable

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 527 · function

```
bool UDataLayerEditorSubsystem::IsTickable() const
```

AST · строки 527–530

```
529 Возвращает GetWorld() && (bAsyncBroadcastDataLayerChanged || bAsyncUpdateAllActorsVisibility || bAsyncInvalidateViewports || LastWarningNotification.IsSet())
```

<a id="sym-1024090"></a>

## UDataLayerEditorSubsystem::Tick

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 532 · function

```
void UDataLayerEditorSubsystem::Tick(float DeltaTime)
```

AST · строки 532–562

```
534 Если (bAsyncBroadcastDataLayerChanged)
536   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
537   Записывает в bAsyncBroadcastDataLayerChanged значение false
540 Если (bAsyncUpdateAllActorsVisibility)
542   Вызывает UpdateAllActorsVisibility(false, false)
543   Записывает в bAsyncUpdateAllActorsVisibility значение false
546 Если (bAsyncInvalidateViewports)
548   Вызывает GEditor->RedrawLevelEditingViewports()
549   Записывает в bAsyncInvalidateViewports значение false
552 Если (LastWarningNotification.IsSet())
555   Объявляет — FNotificationInfo WarningInfo(LastWarningNotification.GetValue());
556   Записывает в WarningInfo.ExpireDuration значение 3.0f
557   Записывает в WarningInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
558   Записывает в WarningInfo.HyperlinkText значение LOCTEXT("ShowMessageLogHyperlink", "Show Output Log")
559   Вызывает FSlateNotificationManager::Get().AddNotification(WarningInfo)
560   Вызывает LastWarningNotification.Reset()
```

<a id="sym-1024091"></a>

## UDataLayerEditorSubsystem::Tick::__anon8218d5560b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 557 · function

```
UDataLayerEditorSubsystem::Tick::__anon8218d5560b02()
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — []
557 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-1024092"></a>

## UDataLayerEditorSubsystem::BeginDestroy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 564 · function

```
void UDataLayerEditorSubsystem::BeginDestroy()
```

AST · строки 564–573

```
566 Если (DataLayersBroadcast)
568   Вызывает DataLayersBroadcast->Deinitialize()
569   Вызывает DataLayersBroadcast.Reset()
572 Вызывает Super::BeginDestroy()
```

<a id="sym-1024093"></a>

## UDataLayerEditorSubsystem::ApplyContext

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 575 · function

```
void UDataLayerEditorSubsystem::ApplyContext(AActor * InActor,bool bInForceTryApply,AActor * InReplacedActor)
```

AST · строки 575–628

```
577 Если (!ShouldHandleActor(InActor))
579   Завершает вызов без значения
582 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor->GetWorld());
583 Если (!DataLayerManager)
585   Завершает вызов без значения
589 Объявляет — const UExternalDataLayerAsset* CurrentExternalDataLayer = GetActorEditorContextCurrentExternalDataLayer();
590 Объявляет — const UExternalDataLayerAsset* ActorExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
591 Объявляет — const UExternalDataLayerAsset* ReplacedActorExternalDataLayerAsset = InReplacedActor ? InReplacedActor->GetExternalDataLayerAsset() : nullptr;
592 Если (CurrentExternalDataLayer)
594   Если (ActorExternalDataLayerAsset != CurrentExternalDataLayer)
597     Объявляет — const UExternalDataLayerInstance* SpawningExternalDataLayer = ULevel::GetOverrideSpawningLevelMountPointObject() ? GetActorSpawningExternalDataLayerInstance(InActor) : nullptr;
598     Если (!SpawningExternalDataLayer || bInForceTryApply)
600       Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(InActor);
601       Если (const UExternalDataLayerInstance* CurrentExternalDataLayerInstance = CurrentExternalDataLayer ? ExternalDataLayerManager->GetExternalDataLayerInstance(CurrentExternalDataLayer) : nullptr)
603         Вызывает MoveActorToExternalDataLayer(InActor, CurrentExternalDataLayerInstance)
609 Иначе
609   Если (ReplacedActorExternalDataLayerAsset && (ActorExternalDataLayerAsset != ReplacedActorExternalDataLayerAsset))
611     Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(InActor);
612     Если (const UExternalDataLayerInstance* ReplacedExternalDataLayerInstance = ExternalDataLayerManager ? ExternalDataLayerManager->GetExternalDataLayerInstance(ReplacedActorExternalDataLayerAsset) : nullptr)
615       Объявляет — const bool bNotifyFailureReason = false;
616       Вызывает MoveActorToExternalDataLayer(InActor, ReplacedExternalDataLayerInstance, bNotifyFailureReason)
621 Объявляет — TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->GetActorEditorContextDataLayers();
622 Если (!DataLayerInstances.IsEmpty())
624   Вызывает DataLayerInstances.SetNum(Algo::RemoveIf(DataLayerInstances, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); }))
625   Вызывает AddActorToDataLayers(InActor, DataLayerInstances)
626   Вызывает InActor->FixupDataLayers()
```

<a id="sym-1024094"></a>

## UDataLayerEditorSubsystem::ApplyContext::__anon8218d5560c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 624 · function

```
UDataLayerEditorSubsystem::ApplyContext::__anon8218d5560c02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 624–624

```
624 Захват лямбды — []
624 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1024095"></a>

## UDataLayerEditorSubsystem::OnExecuteActorEditorContextAction

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 630 · function

```
void UDataLayerEditorSubsystem::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,AActor * InActor)
```

AST · строки 630–669

```
632 Вызывает UE_CLOGF(!InWorld, LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
633 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld))
635   Выбор ветви — switch (InType)
637     Ветка EActorEditorContextAction::ApplyContext
638       Вызывает check(InActor && InActor->GetWorld() == InWorld)
640       Вызывает ApplyContext(InActor)
642       Выходит из ближайшего цикла или switch — break;
643     Ветка EActorEditorContextAction::ResetContext
644       Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerManager->GetActorEditorContextDataLayers())
646         Вызывает RemoveFromActorEditorContext(DataLayerInstance)
648       Выходит из ближайшего цикла или switch — break;
649     Ветка EActorEditorContextAction::PushContext
650     Ветка EActorEditorContextAction::PushDuplicateContext
651       Вызывает DataLayerManager->PushActorEditorContext(InType == EActorEditorContextAction::PushDuplicateContext)
652       Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
653       Выходит из ближайшего цикла или switch — break;
654     Ветка EActorEditorContextAction::PopContext
655       Вызывает DataLayerManager->PopActorEditorContext()
656       Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
657       Выходит из ближайшего цикла или switch — break;
658     Ветка EActorEditorContextAction::InitializeContextFromActor
659       Перебор — for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances())
661         Если (DataLayerInstance->CanBeInActorEditorContext())
663           Вызывает const_cast<UDataLayerInstance*>(DataLayerInstance)->AddToActorEditorContext()
666       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1024096"></a>

## UDataLayerEditorSubsystem::CaptureActorEditorContextState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 671 · function

```
void UDataLayerEditorSubsystem::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

AST · строки 671–702

```
673 Объявляет — UActorEditorContextDataLayerState* State = nullptr;
675 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld))
677   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerManager->GetActorEditorContextDataLayers())
679     Если (const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset())
681       Если (State == nullptr)
683         Записывает в State значение NewObject<UActorEditorContextDataLayerState>(InStateCollection)
686       Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset))
688         Записывает в State->ExternalDataLayerAsset значение ExternalDataLayerAsset
690       Иначе
692         Вызывает State->DataLayerAssets.Add(DataLayerAsset)
698 Если (State)
700   Вызывает InStateCollection->AddState(State)
```

<a id="sym-1024097"></a>

## UDataLayerEditorSubsystem::RestoreActorEditorContextState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 704 · function

```
void UDataLayerEditorSubsystem::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

AST · строки 704–741

```
706 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld))
708   Объявляет — TSet<UDataLayerInstance*> CurrentDataLayers(DataLayerManager->GetActorEditorContextDataLayers());
709   Объявляет — TSet<const UDataLayerInstance*> DataLayersToRestore;
711   Если (const UActorEditorContextDataLayerState* State = InStateCollection->GetState<UActorEditorContextDataLayerState>())
713     Перебор — for (const TSoftObjectPtr<const UDataLayerAsset>& DLAsset : State->DataLayerAssets)
715       Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstanceFromAssetName(FName(DLAsset.ToString()));
716       Если (DataLayerInstance && DataLayerInstance->CanBeInActorEditorContext())
718         Вызывает DataLayersToRestore.Add(DataLayerInstance)
724   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayersToRestore)
726     Если (!CurrentDataLayers.Contains(DataLayerInstance))
728       Вызывает AddToActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance))
733   Перебор — for (UDataLayerInstance* DataLayerInstance : CurrentDataLayers)
735     Если (!DataLayersToRestore.Contains(DataLayerInstance))
737       Вызывает RemoveFromActorEditorContext(DataLayerInstance)
```

<a id="sym-1024098"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextDisplayInfo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 743 · function

```
bool UDataLayerEditorSubsystem::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

AST · строки 743–755

```
745 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld))
747   Если (!DataLayerManager->GetActorEditorContextDataLayers().IsEmpty())
749     Записывает в OutDiplayInfo.Title значение TEXT("Data Layers")
750     Записывает в OutDiplayInfo.Brush значение FAppStyle::GetBrush(TEXT("DataLayer.Editor"))
751     Возвращает true
754 Возвращает false
```

<a id="sym-1024099"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 757 · function

```
TSharedRef<SWidget> UDataLayerEditorSubsystem::GetActorEditorContextWidget(UWorld * InWorld) const
```

AST · строки 757–792

```
759 Объявляет — TSharedRef<SVerticalBox> OutWidget = SNew(SVerticalBox);
761 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld))
763   Объявляет — TArray<UDataLayerInstance*> DataLayers = DataLayerManager->GetActorEditorContextDataLayers();
764   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
766     Вызывает check(IsValid(DataLayerInstance))
767     Операция — OutWidget->AddSlot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 1.0f, 1.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(DataLayerInstance->GetDebugColor()) .Image(FAppStyle::Get().GetBrush("DataLayer.ColorIcon")) .DesiredSizeOverride(FVector2D(8, 8)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f, 1.0f, 1.0f) [ SNew(STextBlock) .Text(FText::FromString(DataLayerInstance->GetDataLayerShortName())) ] ]
791 Возвращает OutWidget
```

<a id="sym-1024100"></a>

## UDataLayerEditorSubsystem::AddToActorEditorContext

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 794 · function

```
void UDataLayerEditorSubsystem::AddToActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

AST · строки 794–802

```
796 Вызывает check(InDataLayerInstance->CanBeInActorEditorContext())
797 Если (InDataLayerInstance->AddToActorEditorContext())
799   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, InDataLayerInstance, NAME_None)
800   Вызывает ActorEditorContextClientChanged.Broadcast(this)
```

<a id="sym-1024101"></a>

## UDataLayerEditorSubsystem::RemoveFromActorEditorContext

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 804 · function

```
void UDataLayerEditorSubsystem::RemoveFromActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

AST · строки 804–811

```
806 Если (InDataLayerInstance->RemoveFromActorEditorContext())
808   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, InDataLayerInstance, NAME_None)
809   Вызывает ActorEditorContextClientChanged.Broadcast(this)
```

<a id="sym-1024102"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 813 · function

```
const UExternalDataLayerAsset * UDataLayerEditorSubsystem::GetActorEditorContextCurrentExternalDataLayer() const
```

AST · строки 813–817

```
815 Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(GetWorld());
816 Возвращает ExternalDataLayerManager ? ExternalDataLayerManager->GetActorEditorContextCurrentExternalDataLayer() : nullptr
```

<a id="sym-1024103"></a>

## UDataLayerEditorSubsystem::SetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 819 · function

```
bool UDataLayerEditorSubsystem::SetActorEditorContextCurrentExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 819–838

```
821 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
822 Если (const UExternalDataLayerInstance* ExternalDataLayerInstance = DataLayerManager ? Cast<UExternalDataLayerInstance>(DataLayerManager->GetDataLayerInstance(InExternalDataLayerAsset)) : nullptr)
824   Если (ExternalDataLayerInstance->CanBeInActorEditorContext())
826     Вызывает AddToActorEditorContext(const_cast<UExternalDataLayerInstance*>(ExternalDataLayerInstance))
827     Возвращает true
830 Иначе
830   Если (const UExternalDataLayerAsset* CurrentExternalDataLayer = GetActorEditorContextCurrentExternalDataLayer())
832     Если (const UExternalDataLayerInstance* CurrentExternalDataLayerInstance = DataLayerManager ? Cast<UExternalDataLayerInstance>(DataLayerManager->GetDataLayerInstance(CurrentExternalDataLayer)) : nullptr)
834       Вызывает RemoveFromActorEditorContext(const_cast<UExternalDataLayerInstance*>(CurrentExternalDataLayerInstance))
837 Возвращает false
```

<a id="sym-1024104"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 840 · function

```
TArray<const UDataLayerInstance * > UDataLayerEditorSubsystem::GetDataLayerInstances(const TArray<const UDataLayerAsset * > DataLayerAssets) const
```

AST · строки 840–848

```
842 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
844   Возвращает DataLayerManager->GetDataLayerInstances(DataLayerAssets)
847 Возвращает TArray<const UDataLayerInstance*>()
```

<a id="sym-1024105"></a>

## UDataLayerEditorSubsystem::UpdateRegisteredWorldDelegates

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 850 · function

```
void UDataLayerEditorSubsystem::UpdateRegisteredWorldDelegates()
```

AST · строки 850–871

```
852 Если (UWorld* PreviousWorld = LastRegisteredWorldDelegates.Get())
854   Вызывает PreviousWorld->RemoveOnActorPreSpawnInitialization(OnActorPreSpawnInitializationDelegate)
855   Вызывает PreviousWorld->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
856   Вызывает PreviousWorld->OnWorldPartitionInitialized().RemoveAll(this)
857   Вызывает PreviousWorld->OnWorldPartitionUninitialized().RemoveAll(this)
860 Вызывает LastRegisteredWorldDelegates.Reset()
861 Вызывает OnActorPreSpawnInitializationDelegate.Reset()
863 Если (UWorld* World = GetWorld())
865   Записывает в LastRegisteredWorldDelegates значение World
866   Записывает в OnActorPreSpawnInitializationDelegate значение World->AddOnActorPreSpawnInitialization(FOnActorSpawned::FDelegate::CreateUObject(this, &UDataLayerEditorSubsystem::OnActorPreSpawnInitialization))
867   Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddUObject(this, &UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel)
868   Вызывает World->OnWorldPartitionInitialized().AddUObject(this, &UDataLayerEditorSubsystem::OnWorldPartitionInitialized)
869   Вызывает World->OnWorldPartitionUninitialized().AddUObject(this, &UDataLayerEditorSubsystem::OnWorldPartitionUninitialized)
```

<a id="sym-1024106"></a>

## UDataLayerEditorSubsystem::EditorMapChange

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 873 · function

```
void UDataLayerEditorSubsystem::EditorMapChange()
```

AST · строки 873–878

```
875 Вызывает UpdateRegisteredWorldDelegates()
876 Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
877 Вызывает UpdateAllActorsVisibility(true, true)
```

<a id="sym-1024107"></a>

## UDataLayerEditorSubsystem::EditorRefreshDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 880 · function

```
void UDataLayerEditorSubsystem::EditorRefreshDataLayerBrowser()
```

AST · строки 880–884

```
882 Записывает в bAsyncBroadcastDataLayerChanged значение true
883 Записывает в bAsyncUpdateAllActorsVisibility значение true
```

<a id="sym-1024108"></a>

## UDataLayerEditorSubsystem::PostUndoRedo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 886 · function

```
void UDataLayerEditorSubsystem::PostUndoRedo()
```

AST · строки 886–890

```
888 Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
889 Вызывает UpdateAllActorsVisibility(true, true)
```

<a id="sym-1024109"></a>

## UDataLayerEditorSubsystem::IsActorValidForDataLayerInstances

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 897 · function

```
bool UDataLayerEditorSubsystem::IsActorValidForDataLayerInstances(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayerInstances)
```

AST · строки 897–905

```
899 Объявляет — TSet<TSubclassOf<UDataLayerInstance>> DataLayerInstanceClasses;
900 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstances)
902   Вызывает DataLayerInstanceClasses.Add(DataLayerInstance->GetClass())
904 Возвращает IsActorValidForDataLayerForClasses(Actor, DataLayerInstanceClasses)
```

<a id="sym-1024110"></a>

## UDataLayerEditorSubsystem::IsActorValidForDataLayerForClasses

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 907 · function

```
bool UDataLayerEditorSubsystem::IsActorValidForDataLayerForClasses(AActor * Actor,const TSet<TSubclassOf<UDataLayerInstance>> & DataLayerInstanceClasses)
```

AST · строки 907–922

```
909 Объявляет — UWorld* World = Actor ? Actor->GetWorld() : nullptr;
910 Если (World && (World->WorldType == EWorldType::Editor) && World->IsPartitionedWorld() && Actor && ((Actor->GetLevel() == Actor->GetWorld()->PersistentLevel) || Actor->GetLevel()->GetWorldDataLayers()))
912   Перебор — for (const TSubclassOf<UDataLayerInstance>& DataLayerInstanceClass : DataLayerInstanceClasses)
914     Если (!Actor->SupportsDataLayerType(DataLayerInstanceClass))
916       Возвращает false
919   Возвращает true
921 Возвращает false
```

<a id="sym-1024111"></a>

## UDataLayerEditorSubsystem::OnWorldPartitionInitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 924 · function

```
void UDataLayerEditorSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 924–929

```
926 Объявляет — ULevel* WorldPartitionLevel = InWorldPartition->GetTypedOuter<ULevel>();
927 Вызывает WorldPartitionLevel->OnLoadedActorAddedToLevelEvent.AddUObject(this, &UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel)
928 Вызывает UpdateAllActorsVisibility(true, true, WorldPartitionLevel)
```

<a id="sym-1024112"></a>

## UDataLayerEditorSubsystem::OnWorldPartitionUninitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 931 · function

```
void UDataLayerEditorSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 931–934

```
933 Вызывает InWorldPartition->GetTypedOuter<ULevel>()->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
```

<a id="sym-1024113"></a>

## UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 936 · function

```
void UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel(AActor & InActor)
```

Передаёт управление InitializeNewActorDataLayers с аргументами &InActor. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает InitializeNewActorDataLayers(&InActor)
```

<a id="sym-1024114"></a>

## UDataLayerEditorSubsystem::InitializeNewActorDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 941 · function

```
void UDataLayerEditorSubsystem::InitializeNewActorDataLayers(AActor * Actor)
```

AST · строки 941–950

```
943 Вызывает Actor->FixupDataLayers()
946 Объявляет — bool bActorModified = false;
947 Объявляет — bool bActorSelectionChanged = false;
948 Вызывает UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/true, /*bActorRedrawViewports*/false)
949 Записывает в bAsyncInvalidateViewports значение true
```

<a id="sym-1024115"></a>

## UDataLayerEditorSubsystem::GetWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 952 · function

```
UWorld * UDataLayerEditorSubsystem::GetWorld() const
```

AST · строки 952–955

```
954 Возвращает GEditor->GetEditorWorldContext().World()
```

<a id="sym-1024116"></a>

## UDataLayerEditorSubsystem::SetParentDataLayerForDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 957 · function

```
void UDataLayerEditorSubsystem::SetParentDataLayerForDataLayers(const TArray<UDataLayerInstance * > & DataLayers,UDataLayerInstance * ParentDataLayer)
```

Передаёт управление SetParentDataLayerForDataLayersInternal с аргументами DataLayers, ParentDataLayer. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает SetParentDataLayerForDataLayersInternal(DataLayers, ParentDataLayer)
```

<a id="sym-1024117"></a>

## UDataLayerEditorSubsystem::SetParentDataLayerForDataLayersInternal

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 962 · function

```
bool UDataLayerEditorSubsystem::SetParentDataLayerForDataLayersInternal(const TArray<UDataLayerInstance * > & DataLayers,UDataLayerInstance * ParentDataLayer)
```

AST · строки 962–990

```
964 Объявляет — bool bResult = false;
965 Объявляет — bool bLoadingStateChanged = false;
967 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
969   Если (DataLayerInstance->CanBeChildOf(ParentDataLayer))
971     Объявляет — const bool bIsLoaded = DataLayerInstance->IsEffectiveLoadedInEditor();
972     Вызывает DataLayerInstance->SetParent(ParentDataLayer)
973     Если (bIsLoaded != DataLayerInstance->IsEffectiveLoadedInEditor())
975       Записывает в bLoadingStateChanged значение true
977     Записывает в bResult значение true
980 Если (bResult)
982   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Reset, NULL, NAME_None)
983   Вызывает UpdateAllActorsVisibility(true, true)
984   Если (bLoadingStateChanged)
986     Вызывает OnDataLayerEditorLoadingStateChanged(true)
989 Возвращает bResult
```

<a id="sym-1024118"></a>

## UDataLayerEditorSubsystem::SetParentDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 992 · function

```
bool UDataLayerEditorSubsystem::SetParentDataLayer(UDataLayerInstance * DataLayerInstance,UDataLayerInstance * ParentDataLayer)
```

Возвращает результат SetParentDataLayerForDataLayersInternal с аргументами { DataLayerInstance }, ParentDataLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает SetParentDataLayerForDataLayersInternal({ DataLayerInstance }, ParentDataLayer)
```

<a id="sym-1024119"></a>

## UDataLayerEditorSubsystem::SetDataLayerInitialRuntimeState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 997 · function

```
void UDataLayerEditorSubsystem::SetDataLayerInitialRuntimeState(UDataLayerInstance * DataLayerInstance,EDataLayerRuntimeState InitialRuntimeState)
```

AST · строки 997–1003

```
999 Если (DataLayerInstance)
1001   Вызывает DataLayerInstance->SetInitialRuntimeState(InitialRuntimeState)
```

<a id="sym-1024120"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsInitiallyVisible

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1005 · function

```
void UDataLayerEditorSubsystem::SetDataLayerIsInitiallyVisible(UDataLayerInstance * DataLayerInstance,bool bIsInitiallyVisible)
```

AST · строки 1005–1011

```
1007 Если (DataLayerInstance)
1009   Вызывает DataLayerInstance->SetIsInitiallyVisible(bIsInitiallyVisible)
```

<a id="sym-1024121"></a>

## UDataLayerEditorSubsystem::AddActorToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1013 · function

```
bool UDataLayerEditorSubsystem::AddActorToDataLayer(AActor * Actor,UDataLayerInstance * DataLayerInstance)
```

AST · строки 1013–1019

```
1015 Объявляет — TArray<AActor*> Actors;
1016 Вызывает Actors.Add(Actor)
1018 Возвращает AddActorsToDataLayers(Actors, { DataLayerInstance })
```

<a id="sym-1024122"></a>

## UDataLayerEditorSubsystem::AddActorToDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1021 · function

```
bool UDataLayerEditorSubsystem::AddActorToDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 1021–1027

```
1023 Объявляет — TArray<AActor*> Actors;
1024 Вызывает Actors.Add(Actor)
1026 Возвращает AddActorsToDataLayers(Actors, DataLayers)
```

<a id="sym-1024123"></a>

## UDataLayerEditorSubsystem::AddActorsToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1029 · function

```
bool UDataLayerEditorSubsystem::AddActorsToDataLayer(const TArray<AActor * > & Actors,UDataLayerInstance * DataLayerInstance)
```

Возвращает результат AddActorsToDataLayers с аргументами Actors, { DataLayerInstance }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1029–1032

```
1031 Возвращает AddActorsToDataLayers(Actors, { DataLayerInstance })
```

<a id="sym-1024124"></a>

## UDataLayerEditorSubsystem::AddActorsToDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1034 · function

```
bool UDataLayerEditorSubsystem::AddActorsToDataLayers(const TArray<AActor * > & Actors,const TArray<UDataLayerInstance * > & DataLayerInstances)
```

AST · строки 1034–1102

```
1036 Объявляет — bool bChangesOccurred = false;
1038 Если (DataLayerInstances.Num() > 0)
1040   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1042   Перебор — for (AActor* Actor : Actors)
1044     Если (!IsActorValidForDataLayerInstances(Actor, DataLayerInstances))
1046       Переходит к следующей итерации — continue;
1049     Объявляет — bool bActorWasModified = false;
1050     Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1052       Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
1057         Если (!DataLayerInstanceWithAsset->IsA<UExternalDataLayerInstance>())
1059           Объявляет — AWorldDataLayers* TargetWorldDataLayers = Actor->GetLevel()->GetWorldDataLayers();
1060           Если (TargetWorldDataLayers != DataLayerInstance->GetOuterWorldDataLayers())
1062             Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(Actor);
1063             Если (ensureMsgf(DataLayerManager, TEXT("No DataLayerManager found for Actor %s, can't add actors to data layers."), *Actor->GetName()))
1065               Записывает в DataLayerInstance значение DataLayerManager->GetDataLayerInstance(DataLayerInstanceWithAsset->GetAsset())
1067               Объявляет — bool bDataLayerInstanceExistsInActorLevel = DataLayerInstance != nullptr;
1068               Если (!bDataLayerInstanceExistsInActorLevel)
1070                 Записывает в DataLayerInstance значение CreateDataLayerInstance<UDataLayerInstanceWithAsset>(TargetWorldDataLayers, DataLayerInstanceWithAsset->GetAsset())
1077       Если (DataLayerInstance)
1079         Если (Actor->AddDataLayer(DataLayerInstance))
1081           Записывает в bActorWasModified значение true
1082           Вызывает BroadcastActorDataLayersChanged(Actor)
1087     Если (bActorWasModified)
1090       Объявляет — bool bActorModified = false;
1091       Объявляет — bool bActorSelectionChanged = false;
1092       Вызывает UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/true, /*bActorRedrawViewports*/false)
1094       Записывает в bChangesOccurred значение true
1098   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
1101 Возвращает bChangesOccurred
```

<a id="sym-1024125"></a>

## UDataLayerEditorSubsystem::RemoveActorFromAllDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1104 · function

```
bool UDataLayerEditorSubsystem::RemoveActorFromAllDataLayers(AActor * Actor)
```

Возвращает результат RemoveActorsFromAllDataLayers с аргументами { Actor }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает RemoveActorsFromAllDataLayers({ Actor })
```

<a id="sym-1024126"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromAllDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1109 · function

```
bool UDataLayerEditorSubsystem::RemoveActorsFromAllDataLayers(const TArray<AActor * > & Actors)
```

AST · строки 1109–1137

```
1111 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1113 Объявляет — bool bRemoveAllDataLayersOnAllActor = true;
1114 Перебор — for (AActor* Actor : Actors)
1116   Объявляет — TArray<const UDataLayerInstance*> RemovedDataLayers = Actor->RemoveAllDataLayers();
1117   Если (!RemovedDataLayers.IsEmpty())
1119     Перебор — for (const UDataLayerInstance* DataLayerInstance : RemovedDataLayers)
1121       Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, NAME_None)
1123     Вызывает BroadcastActorDataLayersChanged(Actor)
1126     Объявляет — bool bActorModified = false;
1127     Объявляет — bool bActorSelectionChanged = false;
1128     Вызывает UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/true, /*bActorRedrawViewports*/false)
1130     Обновляет bRemoveAllDataLayersOnAllActor операцией &= с !Actor->HasDataLayers()
1134 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
1136 Возвращает bRemoveAllDataLayersOnAllActor
```

<a id="sym-1024127"></a>

## UDataLayerEditorSubsystem::RemoveActorFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1139 · function

```
bool UDataLayerEditorSubsystem::RemoveActorFromDataLayer(AActor * Actor,UDataLayerInstance * DataLayerInstance)
```

AST · строки 1139–1145

```
1141 Объявляет — TArray<AActor*> Actors;
1142 Вызывает Actors.Add(Actor)
1144 Возвращает RemoveActorsFromDataLayers(Actors, { DataLayerInstance })
```

<a id="sym-1024128"></a>

## UDataLayerEditorSubsystem::RemoveActorFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1147 · function

```
bool UDataLayerEditorSubsystem::RemoveActorFromDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 1147–1153

```
1149 Объявляет — TArray<AActor*> Actors;
1150 Вызывает Actors.Add(Actor)
1152 Возвращает RemoveActorsFromDataLayers(Actors, DataLayers)
```

<a id="sym-1024129"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1155 · function

```
bool UDataLayerEditorSubsystem::RemoveActorsFromDataLayer(const TArray<AActor * > & Actors,UDataLayerInstance * DataLayerInstance)
```

Возвращает результат RemoveActorsFromDataLayers с аргументами Actors, { DataLayerInstance }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1158

```
1157 Возвращает RemoveActorsFromDataLayers(Actors, { DataLayerInstance })
```

<a id="sym-1024130"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1160 · function

```
bool UDataLayerEditorSubsystem::RemoveActorsFromDataLayers(const TArray<AActor * > & Actors,const TArray<UDataLayerInstance * > & DataLayerInstances)
```

AST · строки 1160–1197

```
1162 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1164 Объявляет — bool bChangesOccurred = false;
1165 Перебор — for (AActor* Actor : Actors)
1167   Если (!IsActorValidForDataLayerInstances(Actor, DataLayerInstances))
1169     Переходит к следующей итерации — continue;
1172   Объявляет — bool bActorWasModified = false;
1173   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1175     Если (Actor->RemoveDataLayer(DataLayerInstance))
1177       Записывает в bActorWasModified значение true
1178       Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, NAME_None)
1179       Вызывает BroadcastActorDataLayersChanged(Actor)
1183   Если (bActorWasModified)
1186     Объявляет — bool bActorModified = false;
1187     Объявляет — bool bActorSelectionChanged = false;
1188     Вызывает UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/true, /*bActorRedrawViewports*/false)
1190     Записывает в bChangesOccurred значение true
1194 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
1196 Возвращает bChangesOccurred
```

<a id="sym-1024131"></a>

## UDataLayerEditorSubsystem::GetSelectedActors

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1205 · function

```
TArray<AActor * > UDataLayerEditorSubsystem::GetSelectedActors() const
```

AST · строки 1205–1210

```
1207 Объявляет — TArray<AActor*> CurrentlySelectedActors;
1208 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(CurrentlySelectedActors)
1209 Возвращает CurrentlySelectedActors
```

<a id="sym-1024132"></a>

## UDataLayerEditorSubsystem::AddSelectedActorsToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1212 · function

```
bool UDataLayerEditorSubsystem::AddSelectedActorsToDataLayer(UDataLayerInstance * DataLayerInstance)
```

AST · строки 1212–1215

```
1214 Возвращает AddActorsToDataLayer(GetSelectedActors(), DataLayerInstance)
```

<a id="sym-1024133"></a>

## UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1217 · function

```
bool UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayer(UDataLayerInstance * DataLayerInstance)
```

AST · строки 1217–1220

```
1219 Возвращает RemoveActorsFromDataLayer(GetSelectedActors(), DataLayerInstance)
```

<a id="sym-1024134"></a>

## UDataLayerEditorSubsystem::AddSelectedActorsToDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1222 · function

```
bool UDataLayerEditorSubsystem::AddSelectedActorsToDataLayers(const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 1222–1225

```
1224 Возвращает AddActorsToDataLayers(GetSelectedActors(), DataLayers)
```

<a id="sym-1024135"></a>

## UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1227 · function

```
bool UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 1227–1230

```
1229 Возвращает RemoveActorsFromDataLayers(GetSelectedActors(), DataLayers)
```

<a id="sym-1024136"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1238 · function

```
bool UDataLayerEditorSubsystem::SelectActorsInDataLayer(UDataLayerInstance * DataLayerInstance,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden)
```

Возвращает результат SelectActorsInDataLayer с аргументами DataLayerInstance, bSelect, bNotify, bSelectEvenIfHidden, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1241

```
1240 Возвращает SelectActorsInDataLayer(DataLayerInstance, bSelect, bNotify, bSelectEvenIfHidden, nullptr)
```

<a id="sym-1024137"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1243 · function

```
bool UDataLayerEditorSubsystem::SelectActorsInDataLayer(UDataLayerInstance * DataLayerInstance,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<FActorFilter> & Filter)
```

Возвращает результат SelectActorsInDataLayers с аргументами { DataLayerInstance }, bSelect, bNotify, bSelectEvenIfHidden, Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает SelectActorsInDataLayers({ DataLayerInstance }, bSelect, bNotify, bSelectEvenIfHidden, Filter)
```

<a id="sym-1024138"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1248 · function

```
bool UDataLayerEditorSubsystem::SelectActorsInDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden)
```

Возвращает результат SelectActorsInDataLayers с аргументами DataLayerInstances, bSelect, bNotify, bSelectEvenIfHidden, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1251

```
1250 Возвращает SelectActorsInDataLayers(DataLayerInstances, bSelect, bNotify, bSelectEvenIfHidden, nullptr)
```

<a id="sym-1024139"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1253 · function

```
bool UDataLayerEditorSubsystem::SelectActorsInDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<FActorFilter> & Filter)
```

AST · строки 1253–1298

```
1255 Если (DataLayerInstances.Num() == 0)
1257   Возвращает true
1260 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1261 Объявляет — bool bChangesOccurred = false;
1264 Перебор — for (AActor* Actor : FActorRange(GetWorld()))
1266   Если (!IsActorValidForDataLayerInstances(Actor, DataLayerInstances))
1268     Переходит к следующей итерации — continue;
1271   Если (Filter.IsValid() && !Filter->PassesFilter(Actor))
1273     Переходит к следующей итерации — continue;
1276   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1278     Если (Actor->ContainsDataLayer(DataLayerInstance) || Actor->GetDataLayerInstancesForLevel().Contains(DataLayerInstance))
1281       Объявляет — bool bNotifyForActor = false;
1282       Вызывает GEditor->GetSelectedActors()->Modify()
1283       Вызывает GEditor->SelectActor(Actor, bSelect, bNotifyForActor, bSelectEvenIfHidden)
1284       Записывает в bChangesOccurred значение true
1285       Выходит из ближайшего цикла или switch — break;
1290 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
1292 Если (bNotify)
1294   Вызывает GEditor->NoteSelectionChange()
1297 Возвращает bChangesOccurred
```

<a id="sym-1024140"></a>

## UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1300 · function

```
void UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,const bool bPinned)
```

AST · строки 1300–1339

```
1302 Объявляет — UWorld* World = GetWorld();
1303 Если (UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr)
1305   Объявляет — TSet<FName> DataLayerInstanceNames;
1306   Вызывает Algo::TransformIf(DataLayerInstances, DataLayerInstanceNames, [](UDataLayerInstance* DataLayerInstance) { return !!DataLayerInstance; }, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->GetFName(); })
1308   Если (DataLayerInstanceNames.Num())
1310     Объявляет — TArray<FGuid> ActorGuids;
1311     Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(WorldPartition); Iterator; ++Iterator)
1313       Объявляет — const FDataLayerInstanceNames& ActorDescDataLayerInstanceNames = Iterator->GetDataLayerInstanceNames();
1314       Если (ActorDescDataLayerInstanceNames.Num())
1316         Перебор — for (const FName& DataLayerInstance : DataLayerInstanceNames)
1318           Если (ActorDescDataLayerInstanceNames.Contains(DataLayerInstance))
1320             Вызывает ActorGuids.Add(Iterator->GetGuid())
1326     Если (ActorGuids.Num())
1328       Если (bPinned)
1330         Вызывает WorldPartition->PinActors(ActorGuids)
1332       Иначе
1334         Вызывает WorldPartition->UnpinActors(ActorGuids)
```

<a id="sym-1024141"></a>

## UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers::__anon8218d5560d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1306 · function

```
UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers::__anon8218d5560d02(UDataLayerInstance* DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024141)

<a id="sym-1024142"></a>

## UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers::__anon8218d5560e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1306 · function

```
UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers::__anon8218d5560e02(UDataLayerInstance* DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024142)

<a id="sym-1024143"></a>

## UDataLayerEditorSubsystem::UpdateActorVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1347 · function

```
bool UDataLayerEditorSubsystem::UpdateActorVisibility(AActor * Actor,bool & bOutSelectionChanged,bool & bOutActorModified,const bool bNotifySelectionChange,const bool bRedrawViewports)
```

AST · строки 1347–1420

```
1349 Записывает в bOutActorModified значение false
1350 Записывает в bOutSelectionChanged значение false
1353 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = Actor->GetDataLayerInstances();
1354 Если (DataLayerInstances.IsEmpty())
1357   Записывает в bOutActorModified значение Actor->SetIsHiddenEdLayer(false)
1358   Возвращает bOutActorModified
1361 Объявляет — bool bActorVisible = false;
1362 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
1363 Если (const bool bActorShouldBeLoaded = DataLayerManager ? DataLayerManager->ResolveIsLoadedInEditor(Actor->GetDataLayerInstanceNames()) : true)
1365   Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = nullptr;
1366   Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Actor->GetExternalDataLayerAsset())
1368     Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(GetWorld());
1369     Записывает в ExternalDataLayerInstance значение ExternalDataLayerManager ? ExternalDataLayerManager->GetExternalDataLayerInstance(ExternalDataLayerAsset) : nullptr
1370     Вызывает DataLayerInstances.Remove(ExternalDataLayerInstance)
1374   Объявляет — const bool bActorHiddenByEDL = ExternalDataLayerInstance && !ExternalDataLayerInstance->IsEffectiveVisible();
1375   Если (!bActorHiddenByEDL)
1378     Записывает в bActorVisible значение DataLayerInstances.Num() ? Algo::AnyOf(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsEffectiveVisible(); }) : true
1382 Объявляет — const bool bIsHiddenEdLayer = !bActorVisible;
1383 Если (Actor->SetIsHiddenEdLayer(bIsHiddenEdLayer))
1385   Записывает в bOutActorModified значение true
1389 Если (bIsHiddenEdLayer)
1392   Если (Actor->IsSelected())
1394     Объявляет — bool bSelect = false;
1395     Объявляет — bool bNotify = false;
1396     Объявляет — bool bIncludeHidden = true;
1397     Вызывает GEditor->SelectActor(Actor, bSelect, bNotify, bIncludeHidden)
1399     Записывает в bOutSelectionChanged значение true
1400     Записывает в bOutActorModified значение true
1404 Если (bNotifySelectionChange && bOutSelectionChanged)
1406   Вызывает GEditor->NoteSelectionChange()
1409 Если (bRedrawViewports)
1411   Вызывает GEditor->RedrawLevelEditingViewports()
1414 Если (bOutActorModified || bOutSelectionChanged)
1416   Записывает в bAsyncInvalidateViewports значение true
1417   Возвращает true
1419 Возвращает false
1419 Операция — ;
```

<a id="sym-1024144"></a>

## UDataLayerEditorSubsystem::UpdateActorVisibility::__anon8218d5560f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1378 · function

```
UDataLayerEditorSubsystem::UpdateActorVisibility::__anon8218d5560f02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1378–1378

```
1378 Захват лямбды — []
1378 Возвращает DataLayerInstance->IsEffectiveVisible()
```

<a id="sym-1024145"></a>

## UDataLayerEditorSubsystem::UpdateAllActorsVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1422 · function

```
bool UDataLayerEditorSubsystem::UpdateAllActorsVisibility(const bool bNotifySelectionChange,const bool bRedrawViewports)
```

Возвращает результат UpdateAllActorsVisibility с аргументами bNotifySelectionChange, bRedrawViewports, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1422–1425

```
1424 Возвращает UpdateAllActorsVisibility(bNotifySelectionChange, bRedrawViewports, nullptr)
```

<a id="sym-1024146"></a>

## UDataLayerEditorSubsystem::UpdateAllActorsVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1427 · function

```
bool UDataLayerEditorSubsystem::UpdateAllActorsVisibility(const bool bNotifySelectionChange,const bool bRedrawViewports,ULevel * InLevel)
```

AST · строки 1427–1471

```
1429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDataLayerEditorSubsystem::UpdateAllActorsVisibility)
1431 Объявляет — bool bSelectionChanged = false;
1432 Объявляет — bool bChangesOccurred = false;
1434 Объявляет — auto UpdateActorVisibilityLambda = [this, &bSelectionChanged, &bChangesOccurred](AActor* Actor) { if (Actor) { bool bActorModified = false; bool bActorSelectionChanged = false; bChangesOccurred |= UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/false, /*bActorRedrawViewports*/false); bSelectionChanged |= bActorSelectionChanged; } };
1445 Если (InLevel)
1447   Перебор — for (AActor* Actor : InLevel->Actors)
1449     Вызывает UpdateActorVisibilityLambda(Actor)
1452 Иначе
1452   Если (UWorld* World = GetWorld())
1454     Перебор — for (AActor* Actor : FActorRange(World))
1456       Вызывает UpdateActorVisibilityLambda(Actor)
1460 Если (bNotifySelectionChange && bSelectionChanged)
1462   Вызывает GEditor->NoteSelectionChange()
1465 Если (bRedrawViewports)
1467   Вызывает GEditor->RedrawLevelEditingViewports()
1470 Возвращает bChangesOccurred
```

<a id="sym-1024147"></a>

## UDataLayerEditorSubsystem::UpdateAllActorsVisibility::__anon8218d5561002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1435 · function

```
UDataLayerEditorSubsystem::UpdateAllActorsVisibility::__anon8218d5561002(AActor* Actor)
```

Лямбда AST · строки 1435–1443

```
1434 Захват лямбды — [this, &bSelectionChanged, &bChangesOccurred]
1436 Если (Actor)
1438   Объявляет — bool bActorModified = false;
1439   Объявляет — bool bActorSelectionChanged = false;
1440   Обновляет bChangesOccurred операцией |= с UpdateActorVisibility(Actor, bActorSelectionChanged, bActorModified, /*bActorNotifySelectionChange*/false, /*bActorRedrawViewports*/false)
1441   Обновляет bSelectionChanged операцией |= с bActorSelectionChanged
```

<a id="sym-1024148"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1480 · function

```
void UDataLayerEditorSubsystem::AppendActorsFromDataLayer(UDataLayerInstance * DataLayerInstance,TArray<AActor * > & InOutActors) const
```

Передаёт управление AppendActorsFromDataLayer с аргументами DataLayerInstance, InOutActors, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1480–1483

```
1482 Вызывает AppendActorsFromDataLayer(DataLayerInstance, InOutActors, nullptr)
```

<a id="sym-1024149"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1485 · function

```
void UDataLayerEditorSubsystem::AppendActorsFromDataLayer(UDataLayerInstance * DataLayerInstance,TArray<AActor * > & InOutActors,const TSharedPtr<FActorFilter> & Filter) const
```

Передаёт управление AppendActorsFromDataLayers с аргументами { DataLayerInstance }, InOutActors, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 1485–1488

```
1487 Вызывает AppendActorsFromDataLayers({ DataLayerInstance }, InOutActors, Filter)
```

<a id="sym-1024150"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1490 · function

```
void UDataLayerEditorSubsystem::AppendActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,TArray<AActor * > & InOutActors) const
```

Передаёт управление AppendActorsFromDataLayers с аргументами DataLayerInstances, InOutActors, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1490–1493

```
1492 Вызывает AppendActorsFromDataLayers(DataLayerInstances, InOutActors, nullptr)
```

<a id="sym-1024151"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1495 · function

```
void UDataLayerEditorSubsystem::AppendActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,TArray<AActor * > & InOutActors,const TSharedPtr<FActorFilter> & Filter) const
```

AST · строки 1495–1515

```
1497 Перебор — for (AActor* Actor : FActorRange(GetWorld()))
1499   Если (Filter.IsValid() && !Filter->PassesFilter(Actor))
1501     Переходит к следующей итерации — continue;
1503   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1505     Если (DataLayerInstance)
1507       Если (Actor->ContainsDataLayer(DataLayerInstance) || Actor->GetDataLayerInstancesForLevel().Contains(DataLayerInstance))
1509         Вызывает InOutActors.Add(Actor)
1510         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1024152"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1517 · function

```
TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayer(UDataLayerInstance * DataLayerInstance) const
```

AST · строки 1517–1522

```
1519 Объявляет — TArray<AActor*> OutActors;
1520 Вызывает AppendActorsFromDataLayer(DataLayerInstance, OutActors)
1521 Возвращает OutActors
```

<a id="sym-1024153"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1524 · function

```
TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayer(UDataLayerInstance * DataLayerInstance,const TSharedPtr<FActorFilter> & Filter) const
```

AST · строки 1524–1529

```
1526 Объявляет — TArray<AActor*> OutActors;
1527 Вызывает AppendActorsFromDataLayer(DataLayerInstance, OutActors, Filter)
1528 Возвращает OutActors
```

<a id="sym-1024154"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1531 · function

```
TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers) const
```

AST · строки 1531–1536

```
1533 Объявляет — TArray<AActor*> OutActors;
1534 Вызывает AppendActorsFromDataLayers(DataLayers, OutActors)
1535 Возвращает OutActors
```

<a id="sym-1024155"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1538 · function

```
TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers,const TSharedPtr<FActorFilter> & Filter) const
```

AST · строки 1538–1543

```
1540 Объявляет — TArray<AActor*> OutActors;
1541 Вызывает AppendActorsFromDataLayers(DataLayers, OutActors, Filter)
1542 Возвращает OutActors
```

<a id="sym-1024156"></a>

## UDataLayerEditorSubsystem::SetDataLayerVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1545 · function

```
void UDataLayerEditorSubsystem::SetDataLayerVisibility(UDataLayerInstance * DataLayerInstance,const bool bIsVisible)
```

Передаёт управление SetDataLayersVisibility с аргументами { DataLayerInstance }, bIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 1545–1548

```
1547 Вызывает SetDataLayersVisibility({ DataLayerInstance }, bIsVisible)
```

<a id="sym-1024157"></a>

## UDataLayerEditorSubsystem::SetDataLayersVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1550 · function

```
void UDataLayerEditorSubsystem::SetDataLayersVisibility(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsVisible)
```

AST · строки 1550–1570

```
1552 Объявляет — bool bChangeOccurred = false;
1553 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
1555   Вызывает check(DataLayerInstance)
1557   Если (DataLayerInstance->IsVisible() != bIsVisible)
1559     Вызывает DataLayerInstance->Modify(/*bAlswaysMarkDirty*/false)
1560     Вызывает DataLayerInstance->SetVisible(bIsVisible)
1561     Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, "bIsVisible")
1562     Записывает в bChangeOccurred значение true
1566 Если (bChangeOccurred)
1568   Вызывает UpdateAllActorsVisibility(true, true)
```

<a id="sym-1024158"></a>

## UDataLayerEditorSubsystem::ToggleDataLayerVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1572 · function

```
void UDataLayerEditorSubsystem::ToggleDataLayerVisibility(UDataLayerInstance * DataLayerInstance)
```

AST · строки 1572–1576

```
1574 Вызывает check(DataLayerInstance)
1575 Вызывает SetDataLayerVisibility(DataLayerInstance, !DataLayerInstance->IsVisible())
```

<a id="sym-1024159"></a>

## UDataLayerEditorSubsystem::ToggleDataLayersVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1578 · function

```
void UDataLayerEditorSubsystem::ToggleDataLayersVisibility(const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 1578–1593

```
1580 Если (DataLayers.Num() == 0)
1582   Завершает вызов без значения
1585 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
1587   Вызывает DataLayerInstance->Modify()
1588   Вызывает DataLayerInstance->SetVisible(!DataLayerInstance->IsVisible())
1589   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, "bIsVisible")
1592 Вызывает UpdateAllActorsVisibility(true, true)
```

<a id="sym-1024160"></a>

## UDataLayerEditorSubsystem::MakeAllDataLayersVisible

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1595 · function

```
void UDataLayerEditorSubsystem::MakeAllDataLayersVisible()
```

AST · строки 1595–1613

```
1597 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1598 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1600   Вызывает DataLayerManager->ForEachDataLayerInstance([this](UDataLayerInstance* DataLayerInstance) { if (!DataLayerInstance->IsVisible()) { DataLayerInstance->Modify(); DataLayerInstance->SetVisible(true); BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, "bIsVisible"); } return true; })
1611   Вызывает UpdateAllActorsVisibility(true, true)
```

<a id="sym-1024161"></a>

## UDataLayerEditorSubsystem::MakeAllDataLayersVisible::__anon8218d5561102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1601 · function

```
UDataLayerEditorSubsystem::MakeAllDataLayersVisible::__anon8218d5561102(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1601–1609

```
1600 Захват лямбды — [this]
1602 Если (!DataLayerInstance->IsVisible())
1604   Вызывает DataLayerInstance->Modify()
1605   Вызывает DataLayerInstance->SetVisible(true)
1606   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, "bIsVisible")
1608 Возвращает true
```

<a id="sym-1024162"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditorInternal

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1615 · function

```
bool UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditorInternal(UDataLayerInstance * DataLayerInstance,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

AST · строки 1615–1633

```
1617 Вызывает check(DataLayerInstance)
1618 Если (DataLayerInstance->IsLoadedInEditor() != bIsLoadedInEditor)
1620   Объявляет — const bool bWasVisible = DataLayerInstance->IsEffectiveVisible();
1622   Вызывает DataLayerInstance->Modify(false)
1623   Вызывает DataLayerInstance->SetIsLoadedInEditor(bIsLoadedInEditor, /*bFromUserChange*/bIsFromUserChange)
1624   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Modify, DataLayerInstance, "bIsLoadedInEditor")
1626   Если (DataLayerInstance->IsEffectiveVisible() != bWasVisible)
1628     Вызывает UpdateAllActorsVisibility(true, true)
1630   Возвращает true
1632 Возвращает false
```

<a id="sym-1024163"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1635 · function

```
bool UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditor(UDataLayerInstance * DataLayerInstance,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

AST · строки 1635–1642

```
1637 Если (SetDataLayerIsLoadedInEditorInternal(DataLayerInstance, bIsLoadedInEditor, bIsFromUserChange))
1639   Вызывает OnDataLayerEditorLoadingStateChanged(bIsFromUserChange)
1641 Возвращает true
```

<a id="sym-1024164"></a>

## UDataLayerEditorSubsystem::SetDataLayersIsLoadedInEditor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1644 · function

```
bool UDataLayerEditorSubsystem::SetDataLayersIsLoadedInEditor(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

AST · строки 1644–1658

```
1646 Объявляет — bool bChanged = false;
1647 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
1649   Обновляет bChanged операцией |= с SetDataLayerIsLoadedInEditorInternal(DataLayerInstance, bIsLoadedInEditor, bIsFromUserChange)
1652 Если (bChanged)
1654   Вызывает OnDataLayerEditorLoadingStateChanged(bIsFromUserChange)
1657 Возвращает true
```

<a id="sym-1024165"></a>

## UDataLayerEditorSubsystem::ToggleDataLayerIsLoadedInEditor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1660 · function

```
bool UDataLayerEditorSubsystem::ToggleDataLayerIsLoadedInEditor(UDataLayerInstance * DataLayerInstance,const bool bIsFromUserChange)
```

AST · строки 1660–1664

```
1662 Вызывает check(DataLayerInstance)
1663 Возвращает SetDataLayerIsLoadedInEditor(DataLayerInstance, !DataLayerInstance->IsLoadedInEditor(), bIsFromUserChange)
```

<a id="sym-1024166"></a>

## UDataLayerEditorSubsystem::ToggleDataLayersIsLoadedInEditor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1666 · function

```
bool UDataLayerEditorSubsystem::ToggleDataLayersIsLoadedInEditor(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsFromUserChange)
```

AST · строки 1666–1680

```
1668 Объявляет — bool bChanged = false;
1669 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayers)
1671   Обновляет bChanged операцией |= с SetDataLayerIsLoadedInEditorInternal(DataLayerInstance, !DataLayerInstance->IsLoadedInEditor(), bIsFromUserChange)
1674 Если (bChanged)
1676   Вызывает OnDataLayerEditorLoadingStateChanged(bIsFromUserChange)
1679 Возвращает true
```

<a id="sym-1024167"></a>

## UDataLayerEditorSubsystem::GetAllDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1682 · function

```
TArray<UDataLayerInstance * > UDataLayerEditorSubsystem::GetAllDataLayers()
```

AST · строки 1682–1694

```
1684 Объявляет — TArray<UDataLayerInstance*> DataLayerInstances;
1685 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1687   Вызывает DataLayerManager->ForEachDataLayerInstance([&DataLayerInstances](UDataLayerInstance* DataLayerInstance) { DataLayerInstances.Add(DataLayerInstance); return true; })
1693 Возвращает DataLayerInstances
```

<a id="sym-1024168"></a>

## UDataLayerEditorSubsystem::GetAllDataLayers::__anon8218d5561202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1688 · function

```
UDataLayerEditorSubsystem::GetAllDataLayers::__anon8218d5561202(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1688–1691

```
1687 Захват лямбды — [&DataLayerInstances]
1689 Вызывает DataLayerInstances.Add(DataLayerInstance)
1690 Возвращает true
```

<a id="sym-1024169"></a>

## UDataLayerEditorSubsystem::ResetUserSettings

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1696 · function

```
bool UDataLayerEditorSubsystem::ResetUserSettings()
```

AST · строки 1696–1714

```
1698 Объявляет — bool bChanged = false;
1699 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1700 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1702   Вызывает DataLayerManager->ForEachDataLayerInstance([this, &bChanged](UDataLayerInstance* DataLayerInstance) { bChanged |= SetDataLayerIsLoadedInEditorInternal(DataLayerInstance, DataLayerInstance->IsInitiallyLoadedInEditor(), true); return true; })
1708   Если (bChanged)
1710     Вызывает OnDataLayerEditorLoadingStateChanged(true)
1713 Возвращает true
```

<a id="sym-1024170"></a>

## UDataLayerEditorSubsystem::ResetUserSettings::__anon8218d5561302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1703 · function

```
UDataLayerEditorSubsystem::ResetUserSettings::__anon8218d5561302(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1703–1706

```
1702 Захват лямбды — [this, &bChanged]
1704 Обновляет bChanged операцией |= с SetDataLayerIsLoadedInEditorInternal(DataLayerInstance, DataLayerInstance->IsInitiallyLoadedInEditor(), true)
1705 Возвращает true
```

<a id="sym-1024171"></a>

## UDataLayerEditorSubsystem::PassDataLayersFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1716 · function

```
bool UDataLayerEditorSubsystem::PassDataLayersFilter(UWorld * World,const FWorldPartitionHandle & ActorHandle)
```

AST · строки 1716–1755

```
1718 Объявляет — UWorld* OwningWorld = World->PersistentLevel->GetWorld();
1720 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld))
1723   Объявляет — auto GetLatestDataLayerInstanceNames = [DataLayerManager, ActorHandle]() -> FDataLayerInstanceNames { if(AActor* Actor = ActorHandle->GetActor(false); Actor && Actor->GetPackage()->IsDirty()) { TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = Actor->CreateActorDesc(); return FDataLayerUtils::ResolveDataLayerInstanceNames(DataLayerManager, NewActorDesc.Get()); } else { return ActorHandle->GetDataLayerInstanceNames(); } };
1736   Если (IsRunningCookCommandlet())
1739     Перебор — for (const FName& DataLayerInstanceName : GetLatestDataLayerInstanceNames().ToArray())
1741       Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName);
1742       Если (DataLayerInstance && DataLayerInstance->IsRuntime())
1744         Возвращает false
1748     Возвращает true
1751   Возвращает DataLayerManager->ResolveIsLoadedInEditor(GetLatestDataLayerInstanceNames().ToArray())
1754 Возвращает true
```

<a id="sym-1024172"></a>

## UDataLayerEditorSubsystem::PassDataLayersFilter::__anon8218d5561402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1724 · function

```
FDataLayerInstanceNames UDataLayerEditorSubsystem::PassDataLayersFilter::__anon8218d5561402()
```

Лямбда AST · строки 1724–1734

```
1723 Захват лямбды — [DataLayerManager, ActorHandle]
1725 Если (AActor* Actor = ActorHandle->GetActor(false); Actor && Actor->GetPackage()->IsDirty())
1727   Объявляет — TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = Actor->CreateActorDesc();
1728   Возвращает FDataLayerUtils::ResolveDataLayerInstanceNames(DataLayerManager, NewActorDesc.Get())
1730 Иначе
1732   Возвращает ActorHandle->GetDataLayerInstanceNames()
```

<a id="sym-1024173"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1757 · function

```
UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayerInstance(const FName & DataLayerInstanceName) const
```

AST · строки 1757–1764

```
1759 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1761   Возвращает const_cast<UDataLayerInstance*>(DataLayerManager->GetDataLayerInstance(DataLayerInstanceName))
1763 Возвращает nullptr
```

<a id="sym-1024174"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1766 · function

```
UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayerInstance(const UDataLayerAsset * DataLayerAsset) const
```

AST · строки 1766–1773

```
1768 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1770   Возвращает const_cast<UDataLayerInstance*>(DataLayerManager->GetDataLayerInstance(DataLayerAsset))
1772 Возвращает nullptr
```

<a id="sym-1024175"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1775 · function

```
TArray<UDataLayerInstance * > UDataLayerEditorSubsystem::GetDataLayerInstances(const TArray<UDataLayerAsset * > DataLayerAssets) const
```

AST · строки 1775–1785

```
1777 Объявляет — TArray<const UDataLayerAsset*> ConstAssets;
1778 Вызывает Algo::Transform(DataLayerAssets, ConstAssets, [](UDataLayerAsset* DataLayerAsset) { return DataLayerAsset; })
1780 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = GetDataLayerInstances(ConstAssets);
1782 Объявляет — TArray<UDataLayerInstance*> Result;
1783 Вызывает Algo::Transform(DataLayerInstances, Result, [](const UDataLayerInstance* DataLayerInstance) { return const_cast<UDataLayerInstance*>(DataLayerInstance); })
1784 Возвращает Result
```

<a id="sym-1024176"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances::__anon8218d5561502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1778 · function

```
UDataLayerEditorSubsystem::GetDataLayerInstances::__anon8218d5561502(UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 1778–1778

```
1778 Захват лямбды — []
1778 Возвращает DataLayerAsset
```

<a id="sym-1024177"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances::__anon8218d5561602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1783 · function

```
UDataLayerEditorSubsystem::GetDataLayerInstances::__anon8218d5561602(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1783–1783

```
1783 Захват лямбды — []
1783 Возвращает const_cast<UDataLayerInstance*>(DataLayerInstance)
```

<a id="sym-1024178"></a>

## UDataLayerEditorSubsystem::AddAllDataLayersTo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1787 · function

```
void UDataLayerEditorSubsystem::AddAllDataLayersTo(TArray<TWeakObjectPtr<UDataLayerInstance>> & OutDataLayers) const
```

AST · строки 1787–1798

```
1789 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1790 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1792   Вызывает DataLayerManager->ForEachDataLayerInstance([&OutDataLayers](UDataLayerInstance* DataLayerInstance) { OutDataLayers.Add(DataLayerInstance); return true; })
```

<a id="sym-1024179"></a>

## UDataLayerEditorSubsystem::AddAllDataLayersTo::__anon8218d5561702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1793 · function

```
UDataLayerEditorSubsystem::AddAllDataLayersTo::__anon8218d5561702(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1793–1796

```
1792 Захват лямбды — [&OutDataLayers]
1794 Вызывает OutDataLayers.Add(DataLayerInstance)
1795 Возвращает true
```

<a id="sym-1024180"></a>

## UDataLayerEditorSubsystem::CreateDataLayerInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1800 · function

```
UDataLayerInstance * UDataLayerEditorSubsystem::CreateDataLayerInstance(const FDataLayerCreationParameters & Parameters)
```

AST · строки 1800–1883

```
1802 Объявляет — UDataLayerInstance* NewDataLayerInstance = nullptr;
1804 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1806 Если (AWorldDataLayers* WorldDataLayers = Parameters.WorldDataLayers != nullptr ? Parameters.WorldDataLayers.Get() : (GetWorld() ? GetWorld()->GetWorldDataLayers() : nullptr))
1808   Если (Parameters.bIsPrivate || !Parameters.DataLayerAsset)
1810     Вызывает ensureMsgf(Parameters.bIsPrivate, TEXT("When a DataLayerAsset is not provided, bIsPrivate should be set to true for clarity"))
1811     Записывает в NewDataLayerInstance значение CreateDataLayerInstance<UDataLayerInstancePrivate>(WorldDataLayers)
1813   Иначе
1815     Если (UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(Parameters.DataLayerAsset))
1817       Объявляет — UWorld* OuterWorld = WorldDataLayers->GetTypedOuter<UWorld>();
1818       Если (UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(OuterWorld))
1820         Объявляет — FText FailureReason;
1821         Если (ExternalDataLayerManager->CanInjectExternalDataLayerAsset(ExternalDataLayerAsset, &FailureReason))
1823           Объявляет — const bool bAllowCreate = true;
1824           Если (AWorldDataLayers* EDLWorldDataLayers = ExternalDataLayerManager->GetWorldDataLayers(ExternalDataLayerAsset, bAllowCreate))
1826             Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = EDLWorldDataLayers->GetExternalDataLayerInstance(ExternalDataLayerAsset);
1827             Если (ensure(!ExternalDataLayerInstance))
1830               Записывает в ExternalDataLayerInstance значение EDLWorldDataLayers->CreateDataLayer<UExternalDataLayerInstance>(ExternalDataLayerAsset)
1831               Если (ensure(ExternalDataLayerInstance))
1833                 Если (ExternalDataLayerManager->InjectExternalDataLayer(ExternalDataLayerAsset))
1835                   Записывает в NewDataLayerInstance значение const_cast<UExternalDataLayerInstance*>(ExternalDataLayerManager->GetExternalDataLayerInstance(ExternalDataLayerAsset))
1836                   Вызывает ensure(NewDataLayerInstance == ExternalDataLayerInstance)
1838                 Иначе
1840                   Вызывает UE_LOGF(LogDataLayerEditorSubsystem, Warning, "[EDL %ls] Failed to inject External Data Layer.", *ExternalDataLayerAsset->GetName())
1846         Иначе
1848           Вызывает UE_LOGF(LogDataLayerEditorSubsystem, Warning, "%ls", *FailureReason.ToString())
1849           Записывает в LastWarningNotification значение FailureReason
1852       Вызывает UE_CLOGF(!NewDataLayerInstance, LogDataLayerEditorSubsystem, Error, "[EDL %ls] Failed to create External Data Layer Instance.", *ExternalDataLayerAsset->GetName())
1854     Иначе
1856       Записывает в NewDataLayerInstance значение CreateDataLayerInstance<UDataLayerInstanceWithAsset>(WorldDataLayers, Parameters.DataLayerAsset)
1861 Если (const UExternalDataLayerInstance* RootExternalDataLayerInstance = NewDataLayerInstance ? NewDataLayerInstance->GetDirectOuterWorldDataLayers()->GetRootExternalDataLayerInstance() : nullptr)
1863   Объявляет — UExternalDataLayerInstance* Parent = const_cast<UExternalDataLayerInstance*>(RootExternalDataLayerInstance);
1864   Если ((NewDataLayerInstance != Parent) && !NewDataLayerInstance->SetParent(Parent))
1866     Объявляет — FText Reason;
1867     Если (!NewDataLayerInstance->CanBeChildOf(Parent, &Reason))
1869       Вызывает UE_LOGF(LogDataLayerEditorSubsystem, Warning, "Can't create Data Layer Instance %ls under %ls : %ls", *NewDataLayerInstance->GetDataLayerShortName(), *Parent->GetDataLayerShortName(), *Reason.ToString())
1872     Вызывает DeleteDataLayer(NewDataLayerInstance)
1873     Записывает в NewDataLayerInstance значение nullptr
1877 Если (NewDataLayerInstance)
1879   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Add, NewDataLayerInstance, NAME_None)
1882 Возвращает NewDataLayerInstance
```

<a id="sym-1024181"></a>

## UDataLayerEditorSubsystem::DeleteDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1885 · function

```
void UDataLayerEditorSubsystem::DeleteDataLayers(const TArray<UDataLayerInstance * > & DataLayersToDelete)
```

AST · строки 1885–1912

```
1887 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1889 Объявляет — TArray<UDataLayerInstance*> DeletedDataLayerInstances;
1890 Перебор — for (UDataLayerInstance* DataLayerToDelete : DataLayersToDelete)
1892   Если (!DataLayerToDelete)
1894     Переходит к следующей итерации — continue;
1897   Если (!DataLayerToDelete->CanBeRemoved())
1899     Переходит к следующей итерации — continue;
1902   Объявляет — AWorldDataLayers* OuterWorldDataLayers = DataLayerToDelete->GetDirectOuterWorldDataLayers();
1903   Если (OuterWorldDataLayers->RemoveDataLayer(DataLayerToDelete))
1905     Вызывает DeletedDataLayerInstances.Add(DataLayerToDelete)
1908 Перебор — for (UDataLayerInstance* DeletedDataLayerInstance : DeletedDataLayerInstances)
1910   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Delete, DeletedDataLayerInstance, NAME_None)
```

<a id="sym-1024182"></a>

## UDataLayerEditorSubsystem::DeleteDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1914 · function

```
void UDataLayerEditorSubsystem::DeleteDataLayer(UDataLayerInstance * DataLayerToDelete)
```

AST · строки 1914–1933

```
1916 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1918 Если (!DataLayerToDelete)
1920   Завершает вызов без значения
1923 Если (!DataLayerToDelete->CanBeRemoved())
1925   Завершает вызов без значения
1928 Объявляет — AWorldDataLayers* OuterWorldDataLayers = DataLayerToDelete->GetDirectOuterWorldDataLayers();
1929 Если (OuterWorldDataLayers->RemoveDataLayer(DataLayerToDelete))
1931   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Delete, DataLayerToDelete, NAME_None)
```

<a id="sym-1024183"></a>

## UDataLayerEditorSubsystem::BroadcastActorDataLayersChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1935 · function

```
void UDataLayerEditorSubsystem::BroadcastActorDataLayersChanged(const TWeakObjectPtr<AActor> & ChangedActor)
```

AST · строки 1935–1939

```
1937 Записывает в bRebuildSelectedDataLayersFromEditorSelection значение true
1938 Вызывает ActorDataLayersChanged.Broadcast(ChangedActor)
```

<a id="sym-1024184"></a>

## UDataLayerEditorSubsystem::BroadcastDataLayerChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1941 · function

```
void UDataLayerEditorSubsystem::BroadcastDataLayerChanged(const EDataLayerAction Action,const TWeakObjectPtr<const UDataLayerInstance> & ChangedDataLayer,const FName & ChangedProperty)
```

AST · строки 1941–1954

```
1943 Записывает в bRebuildSelectedDataLayersFromEditorSelection значение true
1944 Вызывает DataLayerChanged.Broadcast(Action, ChangedDataLayer, ChangedProperty)
1946 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
1947   Если (UWorld* World = GetWorld())
1949     Вызывает FActorPrimitiveColorHandler::Get().RefreshPrimitiveColorHandler(NAME_RuntimeDataLayerColor, World)
1950     Вызывает FActorPrimitiveColorHandler::Get().RefreshPrimitiveColorHandler(NAME_CurrentDataLayerColor, World)
1951     Вызывает FActorPrimitiveColorHandler::Get().RefreshPrimitiveColorHandler(NAME_ExternalDataLayerColor, World)
```

<a id="sym-1024185"></a>

## UDataLayerEditorSubsystem::OnDataLayerEditorLoadingStateChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1956 · function

```
void UDataLayerEditorSubsystem::OnDataLayerEditorLoadingStateChanged(bool bIsFromUserChange)
```

AST · строки 1956–1962

```
1958 Объявляет — FScopedSlowTask SlowTask(1, LOCTEXT("UpdatingLoadedActors", "Updating loaded actors..."));
1959 Вызывает SlowTask.MakeDialog()
1961 Вызывает BroadcastDataLayerEditorLoadingStateChanged(bIsFromUserChange)
```

<a id="sym-1024186"></a>

## UDataLayerEditorSubsystem::BroadcastDataLayerEditorLoadingStateChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1964 · function

```
void UDataLayerEditorSubsystem::BroadcastDataLayerEditorLoadingStateChanged(bool bIsFromUserChange)
```

AST · строки 1964–1972

```
1966 Вызывает UE_CLOGF(!GetWorld(), LogDataLayerEditorSubsystem, Error, "%ls - Failed because world in null.", ANSI_TO_TCHAR(__FUNCTION__))
1967 Вызывает DataLayerEditorLoadingStateChanged.Broadcast(bIsFromUserChange)
1968 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1970   Вызывает DataLayerManager->UpdateDataLayerEditorPerProjectUserSettings()
```

<a id="sym-1024187"></a>

## UDataLayerEditorSubsystem::OnSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1974 · function

```
void UDataLayerEditorSubsystem::OnSelectionChanged()
```

Выполняет присваивание bRebuildSelectedDataLayersFromEditorSelection из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1974–1977

```
1976 Записывает в bRebuildSelectedDataLayersFromEditorSelection значение true
```

<a id="sym-1024188"></a>

## UDataLayerEditorSubsystem::GetReferencingWorldSurrogateObjectForObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1979 · function

```
const UExternalDataLayerAsset * UDataLayerEditorSubsystem::GetReferencingWorldSurrogateObjectForObject(UWorld * ReferencingWorld,const FSoftObjectPath & ObjectPath)
```

AST · строки 1979–1991

```
1981 Объявляет — const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(ReferencingWorld);
1982 Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerManager ? ExternalDataLayerManager->GetMatchingExternalDataLayerAssetForObjectPath(ObjectPath) : nullptr)
1984   Объявляет — const UDataLayerInstance* ExternalDataLayerInstance = UDataLayerManager::GetDataLayerManager(ReferencingWorld)->GetDataLayerInstance(ExternalDataLayerAsset);
1985   Если (ExternalDataLayerInstance && ExternalDataLayerInstance->CanBeInActorEditorContext())
1987     Возвращает ExternalDataLayerAsset
1990 Возвращает nullptr
```

<a id="sym-1024189"></a>

## FExternalDataLayerWorldSurrogateReferencingObject::FExternalDataLayerWorldSurrogateReferencingObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 1996 · function

```
FExternalDataLayerWorldSurrogateReferencingObject::FExternalDataLayerWorldSurrogateReferencingObject(const UObject * InSurrogateObject)
```

AST · строки 1996–1998

```
1997 Инициализирует — : FLevelEditorDragDropWorldSurrogateReferencingObject(InSurrogateObject)
1998 Пустое тело функции.
```

<a id="sym-1024190"></a>

## FExternalDataLayerWorldSurrogateReferencingObject::OnPreDropObjects

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2000 · function

```
bool FExternalDataLayerWorldSurrogateReferencingObject::OnPreDropObjects(UWorld * World,const TArray<UObject * > & DroppedObjects)
```

AST · строки 2000–2014

```
2002 Если (!FLevelEditorDragDropWorldSurrogateReferencingObject::OnPreDropObjects(World, DroppedObjects))
2004   Возвращает false
2007 Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
2008 Объявляет — UWorld* CurrentLevelOuterWorld = CurrentLevel ? Cast<UWorld>(CurrentLevel->GetOuter()) : nullptr;
2009 Объявляет — UWorld* ReferencingWorld = CurrentLevelOuterWorld ? CurrentLevelOuterWorld : World;
2011 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = UDataLayerEditorSubsystem::GetReferencingWorldSurrogateObjectForObject(ReferencingWorld, FSoftObjectPath(DroppedObjects[0]));
2012 Записывает в EDLContext значение ExternalDataLayerAsset ? TUniquePtr<FScopedOverrideSpawningLevelMountPointObject>(new FScopedOverrideSpawningLevelMountPointObject(ExternalDataLayerAsset)) : nullptr
2013 Возвращает EDLContext.IsValid() && (ULevel::GetOverrideSpawningLevelMountPointObject() == ExternalDataLayerAsset)
```

<a id="sym-1024191"></a>

## FExternalDataLayerWorldSurrogateReferencingObject::OnPostDropObjects

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2016 · function

```
bool FExternalDataLayerWorldSurrogateReferencingObject::OnPostDropObjects(UWorld * World,const TArray<UObject * > & DroppedObjects)
```

AST · строки 2016–2024

```
2018 Если (!FLevelEditorDragDropWorldSurrogateReferencingObject::OnPostDropObjects(World, DroppedObjects))
2020   Возвращает false
2022 Вызывает EDLContext.Reset()
2023 Возвращает true
```

<a id="sym-1024192"></a>

## UDataLayerEditorSubsystem::OnLevelEditorDragDropWorldSurrogateReferencingObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2030 · function

```
TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject> UDataLayerEditorSubsystem::OnLevelEditorDragDropWorldSurrogateReferencingObject(UWorld * ReferencingWorld,const FSoftObjectPath & Object)
```

AST · строки 2030–2041

```
2033 Если (!IWorldPartitionEditorModule::Get().IsEditingContentBundle())
2035   Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = GetReferencingWorldSurrogateObjectForObject(ReferencingWorld, Object))
2037     Возвращает MakeUnique<FExternalDataLayerWorldSurrogateReferencingObject>(ExternalDataLayerAsset)
2040 Возвращает nullptr
```

<a id="sym-1024193"></a>

## UDataLayerEditorSubsystem::OnExternalDataLayerAssetRegistrationStateChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2043 · function

```
void UDataLayerEditorSubsystem::OnExternalDataLayerAssetRegistrationStateChanged(const UExternalDataLayerAsset * ExternalDataLayerAsset,EExternalDataLayerRegistrationState OldState,EExternalDataLayerRegistrationState NewState)
```

AST · строки 2043–2049

```
2045 Если (ExternalDataLayerAsset)
2047   Вызывает EditorRefreshDataLayerBrowser()
```

<a id="sym-1024194"></a>

## UDataLayerEditorSubsystem::GetSelectedDataLayersFromEditorSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2051 · function

```
const TSet<TWeakObjectPtr<const UDataLayerInstance>> & UDataLayerEditorSubsystem::GetSelectedDataLayersFromEditorSelection() const
```

Границы Ctags · строки 2051–2073

```
2053 Если (bRebuildSelectedDataLayersFromEditorSelection)
2055   Записывает в bRebuildSelectedDataLayersFromEditorSelection значение false
2057   Вызывает SelectedDataLayersFromEditorSelection.Reset()
2058   Объявляет — TArray<AActor*> Actors;
2059   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(Actors)
2060   Перебор — for (const AActor* Actor : Actors)
2062     Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances())
2064       Вызывает SelectedDataLayersFromEditorSelection.Add(DataLayerInstance)
2066     Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstancesForLevel())
2068       Вызывает SelectedDataLayersFromEditorSelection.Add(DataLayerInstance)
2072 Возвращает SelectedDataLayersFromEditorSelection
```

<a id="sym-1024195"></a>

## UDataLayerEditorSubsystem::SetDataLayerShortName

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2075 · function

```
bool UDataLayerEditorSubsystem::SetDataLayerShortName(UDataLayerInstance * DataLayerInstance,const FString & InNewShortName)
```

AST · строки 2075–2087

```
2077 Если (DataLayerInstance->CanEditDataLayerShortName())
2079   Если (FDataLayerUtils::SetDataLayerShortName(DataLayerInstance, InNewShortName))
2081     Вызывает BroadcastDataLayerChanged(EDataLayerAction::Rename, DataLayerInstance, "DataLayerShortName")
2082     Возвращает true
2086 Возвращает false
```

<a id="sym-1024196"></a>

## UDataLayerEditorSubsystem::MoveActorToDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2089 · function

```
bool UDataLayerEditorSubsystem::MoveActorToDataLayers(AActor * InActor,const TArray<UDataLayerInstance * > & InDataLayerInstances)
```

AST · строки 2089–2167

```
2091 Объявляет — UWorld* World = GetWorld();
2092 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(World);
2093 Если (!DataLayerManager)
2095   Возвращает false
2098 Объявляет — TSet<UDataLayerInstance*> AllDataLayerInstance(DataLayerManager->GetDataLayerInstances());
2099 Перебор — for (UDataLayerInstance* DataLayerInstance : InDataLayerInstances)
2101   Если (!AllDataLayerInstance.Contains(DataLayerInstance))
2103     Вызывает UE_LOGF(LogWorldPartition, Warning, "Can't move actor %ls to Data Layers: Invalid Data Layer %ls", *InActor->GetActorNameOrLabel(), *DataLayerInstance->GetDataLayerShortName())
2104     Возвращает false
2108 Объявляет — TSet<const UDataLayerInstance*> ActorDataLayers(InActor->GetDataLayerInstances());
2109 Объявляет — TSet<const UDataLayerInstance*> NewDataLayers(InDataLayerInstances);
2110 Если ((ActorDataLayers.Num() == NewDataLayers.Num()) && (ActorDataLayers.Intersect(NewDataLayers).Num() == ActorDataLayers.Num()))
2113   Возвращает true
2117 Объявляет — APartitionActor* PartitionActor = Cast<APartitionActor>(InActor);
2118 Если (PartitionActor && PartitionActor->IsPartitionActorNameAffectedByDataLayers())
2120   Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = UWorld::GetSubsystem<UActorPartitionSubsystem>(World);
2121   Если (!ActorPartitionSubsystem || !ActorPartitionSubsystem->MoveActorToDataLayers(PartitionActor, InDataLayerInstances))
2123     Возвращает false
2126 Иначе
2129   Объявляет — const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
2130   Объявляет — const UDataLayerInstance* const* ExternalDataLayerInstance = Algo::FindByPredicate(InDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); });
2131   Объявляет — const UExternalDataLayerInstance* NewExternalDataLayerInstance = ExternalDataLayerInstance ? Cast<UExternalDataLayerInstance>(*ExternalDataLayerInstance) : nullptr;
2132   Объявляет — const UExternalDataLayerAsset* NewExternalDataLayerAsset = NewExternalDataLayerInstance ? NewExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr;
2133   Объявляет — constexpr bool bAllowNonUserManaged = true;
2134   Объявляет — FMoveToExternalDataLayerParams Params(NewExternalDataLayerInstance, bAllowNonUserManaged);
2135   Если ((OldExternalDataLayerAsset != NewExternalDataLayerAsset))
2137     Объявляет — FText FailureReason;
2138     Если (!FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer({ InActor }, Params, &FailureReason))
2140       Вызывает UE_LOGF(LogWorldPartition, Warning, "Can't move actor %ls to External Data Layer. %ls", *InActor->GetName(), *FailureReason.ToString())
2141       Возвращает false
2147   Объявляет — const bool bIncludeExternalDataLayerAsset = false;
2148   Перебор — for (const UDataLayerAsset* DataLayerAsset : InActor->GetDataLayerAssets(bIncludeExternalDataLayerAsset))
2150     Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerAsset)
2153   Если (OldExternalDataLayerAsset != NewExternalDataLayerAsset)
2155     Вызывает verify(FExternalDataLayerHelper::MoveActorsToExternalDataLayer({ InActor }, Params))
2158   Перебор — for (UDataLayerInstance* DataLayerInstance : InDataLayerInstances)
2160     Если (!DataLayerInstance->IsA<UExternalDataLayerInstance>())
2162       Вызывает AddActorToDataLayer(InActor, DataLayerInstance)
2166 Возвращает true
```

<a id="sym-1024197"></a>

## UDataLayerEditorSubsystem::MoveActorToDataLayers::__anon8218d5561802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2130 · function

```
UDataLayerEditorSubsystem::MoveActorToDataLayers::__anon8218d5561802(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 2130–2130

```
2130 Захват лямбды — []
2130 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1024198"></a>

## UDataLayerEditorSubsystem::ApplyActorEditorContextDataLayersToActors

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerEditorSubsystem.cpp, строка 2169 · function

```
bool UDataLayerEditorSubsystem::ApplyActorEditorContextDataLayersToActors(const TArray<AActor * > & InActors)
```

AST · строки 2169–2187

```
2171 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
2172 Если (!DataLayerManager)
2174   Возвращает false
2176 Объявляет — TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->GetActorEditorContextDataLayers();
2178 Объявляет — bool bSuccess = true;
2179 Перебор — for (AActor* Actor : InActors)
2181   Если (!MoveActorToDataLayers(Actor, DataLayerInstances))
2183     Записывает в bSuccess значение false
2186 Возвращает bSuccess
```

<a id="sym-1024199"></a>

## UDataLayerFactory::UDataLayerFactory

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerFactory.cpp, строка 12 · function

```
UDataLayerFactory::UDataLayerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UDataLayerAsset::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditorImport значение false
18 Записывает в bEditAfterNew значение true
```

<a id="sym-1024200"></a>

## UDataLayerFactory::FactoryCreateNew

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerFactory.cpp, строка 21 · function

```
UObject * UDataLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–26

```
23 Объявляет — UDataLayerAsset* DataLayerAsset = NewObject<UDataLayerAsset>(InParent, InName, Flags);
24 Вызывает DataLayerAsset->OnCreated()
25 Возвращает DataLayerAsset
```

<a id="sym-1024201"></a>

## FDataLayerHierarchy::Create

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 37 · function

```
TUniquePtr<FDataLayerHierarchy> FDataLayerHierarchy::Create(FDataLayerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 37–40

```
39 Возвращает TUniquePtr<FDataLayerHierarchy>(new FDataLayerHierarchy(Mode, World))
```

<a id="sym-1024202"></a>

## FDataLayerHierarchy::FDataLayerHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 42 · function

```
FDataLayerHierarchy::FDataLayerHierarchy(FDataLayerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 42–84

```
43 Инициализирует — : ISceneOutlinerHierarchy(Mode) , RepresentingWorld(World) , bShowEditorDataLayers(true) , bShowRuntimeDataLayers(true) , bShowDataLayerActors(true) , bShowUnloadedActors(true) , bShowOnlySelectedActors(false) , bHighlightSelectedDataLayers(false) , bShowLevelInstanceContent(false)
53 Если (GEngine)
55   Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FDataLayerHierarchy::OnLevelActorAdded)
56   Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FDataLayerHierarchy::OnLevelActorDeleted)
57   Вызывает GEngine->OnLevelActorListChanged().AddRaw(this, &FDataLayerHierarchy::OnLevelActorListChanged)
60 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().AddRaw(this, &FDataLayerHierarchy::OnWorldPartitionCreated)
62 Если (World.IsValid())
64   Если (World->PersistentLevel)
66     Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddRaw(this, &FDataLayerHierarchy::OnLoadedActorAdded)
67     Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.AddRaw(this, &FDataLayerHierarchy::OnLoadedActorRemoved)
70   Вызывает World->OnWorldPartitionInitialized().AddRaw(this, &FDataLayerHierarchy::OnWorldPartitionInitialized)
71   Вызывает World->OnWorldPartitionUninitialized().AddRaw(this, &FDataLayerHierarchy::OnWorldPartitionUninitialized)
73   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
75     Вызывает WorldPartition->OnActorDescInstanceAddedEvent.AddRaw(this, &FDataLayerHierarchy::OnActorDescInstanceAdded)
76     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(this, &FDataLayerHierarchy::OnActorDescInstanceRemoved)
80 Вызывает UDataLayerEditorSubsystem::Get()->OnDataLayerChanged().AddRaw(this, &FDataLayerHierarchy::OnDataLayerChanged)
81 Вызывает UDataLayerEditorSubsystem::Get()->OnActorDataLayersChanged().AddRaw(this, &FDataLayerHierarchy::OnActorDataLayersChanged)
82 Вызывает FWorldDelegates::LevelAddedToWorld.AddRaw(this, &FDataLayerHierarchy::OnLevelAdded)
83 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FDataLayerHierarchy::OnLevelRemoved)
```

<a id="sym-1024203"></a>

## FDataLayerHierarchy::~FDataLayerHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 86 · function

```
FDataLayerHierarchy::~FDataLayerHierarchy()
```

AST · строки 86–122

```
88 Если (GEngine)
90   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
91   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
92   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
95 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().RemoveAll(this)
97 Если (RepresentingWorld.IsValid())
99   Если (RepresentingWorld->PersistentLevel)
101     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
102     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.RemoveAll(this)
105   Вызывает RepresentingWorld->OnWorldPartitionInitialized().RemoveAll(this)
106   Вызывает RepresentingWorld->OnWorldPartitionUninitialized().RemoveAll(this)
108   Если (UWorldPartition* WorldPartition = RepresentingWorld->GetWorldPartition())
110     Вызывает WorldPartition->OnActorDescInstanceAddedEvent.RemoveAll(this)
111     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
115 Если (UDataLayerEditorSubsystem* DataLayerEditorSubSystem = UDataLayerEditorSubsystem::Get())
117   Вызывает DataLayerEditorSubSystem->OnDataLayerChanged().RemoveAll(this)
118   Вызывает DataLayerEditorSubSystem->OnActorDataLayersChanged().RemoveAll(this)
120 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
121 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
```

<a id="sym-1024204"></a>

## FDataLayerHierarchy::IsDataLayerPartOfSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 125 · function

```
bool FDataLayerHierarchy::IsDataLayerPartOfSelection(const UDataLayerInstance * DataLayerInstance) const
```

AST · строки 125–144

```
127 Если (!bShowOnlySelectedActors)
129   Возвращает true
132 Если (UDataLayerEditorSubsystem::Get()->DoesDataLayerContainSelectedActors(DataLayerInstance))
134   Возвращает true
137 Объявляет — bool bFoundSelected = false;
138 Вызывает DataLayerInstance->ForEachChild([this, &bFoundSelected](const UDataLayerInstance* Child) { bFoundSelected = IsDataLayerPartOfSelection(Child); return !bFoundSelected; // Continue iterating if not found })
143 Возвращает bFoundSelected
```

<a id="sym-1024205"></a>

## FDataLayerHierarchy::IsDataLayerPartOfSelection::__anona1f39c9f0102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 139 · function

```
FDataLayerHierarchy::IsDataLayerPartOfSelection::__anona1f39c9f0102(const UDataLayerInstance* Child)
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — [this, &bFoundSelected]
140 Записывает в bFoundSelected значение IsDataLayerPartOfSelection(Child)
141 Возвращает !bFoundSelected
```

<a id="sym-1024206"></a>

## FDataLayerHierarchy::CreateDataLayerTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 146 · function

```
FSceneOutlinerTreeItemPtr FDataLayerHierarchy::CreateDataLayerTreeItem(UDataLayerInstance * InDataLayer,bool bInForce) const
```

AST · строки 146–154

```
148 Объявляет — FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FDataLayerTreeItem>(InDataLayer, bInForce);
149 Если (FDataLayerTreeItem* DataLayerTreeItem = Item ? Item->CastTo<FDataLayerTreeItem>() : nullptr)
151   Вызывает DataLayerTreeItem->SetIsHighlightedIfSelected(bHighlightSelectedDataLayers)
153 Возвращает Item
```

<a id="sym-1024207"></a>

## FDataLayerHierarchy::GetOwningWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 156 · function

```
UWorld * FDataLayerHierarchy::GetOwningWorld() const
```

AST · строки 156–160

```
158 Объявляет — UWorld* World = RepresentingWorld.Get();
159 Возвращает World ? World->PersistentLevel->GetWorld() : nullptr
```

<a id="sym-1024208"></a>

## FDataLayerHierarchy::CreateItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 162 · function

```
void FDataLayerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 162–335

```
164 Объявляет — auto IsDataLayerShown = [this](const UDataLayerInstance* DataLayerInstance) { const bool bIsRuntimeDataLayer = DataLayerInstance->IsRuntime(); return ((bIsRuntimeDataLayer && bShowRuntimeDataLayers) || (!bIsRuntimeDataLayer && bShowEditorDataLayers)) && IsDataLayerPartOfSelection(DataLayerInstance); };
170 Объявляет — auto CreateDataLayerTreeItems = [this, &OutItems, IsDataLayerShown](const UDataLayerManager* InDataLayerManager) { if (InDataLayerManager) { if (AWorldDataLayers* WorldDataLayers = InDataLayerManager->GetWorldDataLayers()) { if (FSceneOutlinerTreeItemPtr WorldDataLayersItem = Mode->CreateItemFor<FWorldDataLayersTreeItem>(WorldDataLayers)) { OutItems.Add(WorldDataLayersItem); } } InDataLayerManager->ForEachDataLayerInstance([this, &OutItems, IsDataLayerShown](UDataLayerInstance* DataLayerInstance) { if (IsDataLayerShown(DataLayerInstance)) { if (FSceneOutlinerTreeItemPtr DataLayerItem = CreateDataLayerTreeItem(DataLayerInstance)) { OutItems.Add(DataLayerItem); } } return true; }); } };
196 Объявляет — UWorld* OwningWorld = GetOwningWorld();
197 Если (!OwningWorld)
199   Завершает вызов без значения
202 Если (OwningWorld->IsPlayInEditor())
206   Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(OwningWorld);
207   Вызывает WorldPartitionSubsystem->ForEachWorldPartition([&CreateDataLayerTreeItems](UWorldPartition* WorldPartition) { CreateDataLayerTreeItems(WorldPartition->GetDataLayerManager()); return true; })
213 Иначе
216   Объявляет — ULevel* CurrentLevel = (OwningWorld->GetCurrentLevel() && !OwningWorld->GetCurrentLevel()->IsPersistentLevel()) ? OwningWorld->GetCurrentLevel() : nullptr;
219   Вызывает CreateDataLayerTreeItems(OwningWorld->GetDataLayerManager())
221   Если (CurrentLevel)
223     Вызывает CreateDataLayerTreeItems(UDataLayerManager::GetDataLayerManager(CurrentLevel))
226   Если (bShowDataLayerActors)
228     Перебор — for (AActor* Actor : FActorRange(OwningWorld))
231       Объявляет — bool bConsiderActor = !CurrentLevel || (Actor->GetLevel() == CurrentLevel);
232       Если (bConsiderActor)
234         Перебор — for (const UDataLayerInstance* DataLayerInstance : (Actor->GetLevel() == CurrentLevel) ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances())
236           Если (IsDataLayerShown(DataLayerInstance))
238             Если (FSceneOutlinerTreeItemPtr DataLayerActorItem = Mode->CreateItemFor<FDataLayerActorTreeItem>(FDataLayerActorTreeItemData(Actor, const_cast<UDataLayerInstance*>(DataLayerInstance))))
240               Вызывает OutItems.Add(DataLayerActorItem)
247     Если (bShowUnloadedActors)
250       Объявляет — TMap<UDataLayerInstance*, UDataLayerInstance*> WorldToLevelDataLayerMap;
251       Если (CurrentLevel)
253         Объявляет — AWorldDataLayers* OwningWorldWorldDataLayers = OwningWorld->GetWorldDataLayers();
254         Объявляет — AWorldDataLayers* CurrentLevelWorldDataLayers = CurrentLevel->GetWorldDataLayers();
255         Если (OwningWorldWorldDataLayers && CurrentLevelWorldDataLayers)
257           Вызывает check(OwningWorldWorldDataLayers != CurrentLevelWorldDataLayers)
258           Вызывает OwningWorldWorldDataLayers->ForEachDataLayerInstance([&WorldToLevelDataLayerMap, CurrentLevelWorldDataLayers](UDataLayerInstance* DataLayerInstance) { if (UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance)) { const UDataLayerAsset* DataLayerAsset = DataLayerInstanceWithAsset->GetAsset(); if (const UDataLayerInstance* LevelDataLayerInstance = DataLayerAsset ? CurrentLevelWorldDataLayers->GetDataLayerInstance(DataLayerAsset) : nullptr) { WorldToLevelDataLayerMap.Add(DataLayerInstance, const_cast<UDataLayerInstance*>(LevelDataLayerInstance)); } } return true; })
273       Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(OwningWorld);
274       Объявляет — const UDataLayerManager* DataLayerManager = OwningWorld->GetDataLayerManager();
275       Если (WorldPartitionSubsystem && DataLayerManager)
277         Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld);
278         Вызывает WorldPartitionSubsystem->ForEachWorldPartition([this, DataLayerManager, CurrentLevel, LevelInstanceSubsystem, IsDataLayerShown, &WorldToLevelDataLayerMap, &OutItems](UWorldPartition* WorldPartition) { // Skip WorldPartition if it's not the one of the current level (the editing level instance)
						// or if we hide the content of level instances
						UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>();
						ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr;
						if ((CurrentLevel && (CurrentLevel != OuterLevel)) ||
							(!bShowLevelInstanceContent && OuterLevel && LevelInstanceSubsystem && LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel)))
						{
							return true;
						}

						const TMap<FGuid, AActor*> LoadedActors = FWorldPartitionHelpers::GetLoadedActorsForLevel(OuterLevel);
						const TMap<FGuid, AActor*> RegisteredActors = FWorldPartitionHelpers::GetRegisteredActorsForLevel(OuterLevel);

						// Create an FDataLayerActorDescTreeItem for each unloaded actor of this WorldPartition
						FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, IsDataLayerShown, DataLayerManager, CurrentLevel, &WorldToLevelDataLayerMap, &LoadedActors, &RegisteredActors, &OutItems](const FWorldPartitionActorDescInstance* ActorDescInstance)
						{
							if (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance))
							{
								if (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid()))
								{
									if (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid()))
									{
										return true;
									}
								}

								for (const FName& DataLayerInstanceName : ActorDescInstance->GetDataLayerInstanceNames().ToArray())
								{
									if (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName))
									{
										if (IsDataLayerShown(DataLayerInstance))
										{
											UDataLayerInstance* EffectiveDataLayerInstance = const_cast<UDataLayerInstance*>(DataLayerInstance);
											// If current level is valid, build Item with current level's DataLayerInstance if (CurrentLevel) { UDataLayerInstance** LevelDataLayerInstance = WorldToLevelDataLayerMap.Find(DataLayerInstance); EffectiveDataLayerInstance = *LevelDataLayerInstance; } if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FDataLayerActorDescTreeItem>(FDataLayerActorDescTreeItemData(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance(), EffectiveDataLayerInstance))) { OutItems.Add(ActorDescItem); } } } } } return true; }); return true; })
```

<a id="sym-1024209"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 165 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [this]
166 Объявляет — const bool bIsRuntimeDataLayer = DataLayerInstance->IsRuntime();
167 Возвращает ((bIsRuntimeDataLayer && bShowRuntimeDataLayers) || (!bIsRuntimeDataLayer && bShowEditorDataLayers)) && IsDataLayerPartOfSelection(DataLayerInstance)
```

<a id="sym-1024210"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 171 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0302(const UDataLayerManager* InDataLayerManager)
```

Лямбда AST · строки 171–194

```
170 Захват лямбды — [this, &OutItems, IsDataLayerShown]
172 Если (InDataLayerManager)
174   Если (AWorldDataLayers* WorldDataLayers = InDataLayerManager->GetWorldDataLayers())
176     Если (FSceneOutlinerTreeItemPtr WorldDataLayersItem = Mode->CreateItemFor<FWorldDataLayersTreeItem>(WorldDataLayers))
178       Вызывает OutItems.Add(WorldDataLayersItem)
182   Вызывает InDataLayerManager->ForEachDataLayerInstance([this, &OutItems, IsDataLayerShown](UDataLayerInstance* DataLayerInstance) { if (IsDataLayerShown(DataLayerInstance)) { if (FSceneOutlinerTreeItemPtr DataLayerItem = CreateDataLayerTreeItem(DataLayerInstance)) { OutItems.Add(DataLayerItem); } } return true; })
```

<a id="sym-1024211"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0302::__anona1f39c9f0402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 183 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0302::__anona1f39c9f0402(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 183–192

```
182 Захват лямбды — [this, &OutItems, IsDataLayerShown]
184 Если (IsDataLayerShown(DataLayerInstance))
186   Если (FSceneOutlinerTreeItemPtr DataLayerItem = CreateDataLayerTreeItem(DataLayerInstance))
188     Вызывает OutItems.Add(DataLayerItem)
191 Возвращает true
```

<a id="sym-1024212"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 208 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0502(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [&CreateDataLayerTreeItems]
209 Вызывает CreateDataLayerTreeItems(WorldPartition->GetDataLayerManager())
210 Возвращает true
```

<a id="sym-1024213"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 259 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0602(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 259–269

```
258 Захват лямбды — [&WorldToLevelDataLayerMap, CurrentLevelWorldDataLayers]
260 Если (UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
262   Объявляет — const UDataLayerAsset* DataLayerAsset = DataLayerInstanceWithAsset->GetAsset();
263   Если (const UDataLayerInstance* LevelDataLayerInstance = DataLayerAsset ? CurrentLevelWorldDataLayers->GetDataLayerInstance(DataLayerAsset) : nullptr)
265     Вызывает WorldToLevelDataLayerMap.Add(DataLayerInstance, const_cast<UDataLayerInstance*>(LevelDataLayerInstance))
268 Возвращает true
```

<a id="sym-1024214"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 279 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0702(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 279–330

```
278 Захват лямбды — [this, DataLayerManager, CurrentLevel, LevelInstanceSubsystem, IsDataLayerShown, &WorldToLevelDataLayerMap, &OutItems]
282 Объявляет — UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>();
283 Объявляет — ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr;
284 Если ((CurrentLevel && (CurrentLevel != OuterLevel)) || (!bShowLevelInstanceContent && OuterLevel && LevelInstanceSubsystem && LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel)))
287   Возвращает true
290 Объявляет — const TMap<FGuid, AActor*> LoadedActors = FWorldPartitionHelpers::GetLoadedActorsForLevel(OuterLevel);
291 Объявляет — const TMap<FGuid, AActor*> RegisteredActors = FWorldPartitionHelpers::GetRegisteredActorsForLevel(OuterLevel);
294 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, IsDataLayerShown, DataLayerManager, CurrentLevel, &WorldToLevelDataLayerMap, &LoadedActors, &RegisteredActors, &OutItems](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance)) { if (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid())) { if (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid())) { return true; } } for (const FName& DataLayerInstanceName : ActorDescInstance->GetDataLayerInstanceNames().ToArray()) { if (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName)) { if (IsDataLayerShown(DataLayerInstance)) { UDataLayerInstance* EffectiveDataLayerInstance = const_cast<UDataLayerInstance*>(DataLayerInstance); // If current level is valid, build Item with current level's DataLayerInstance if (CurrentLevel) { UDataLayerInstance** LevelDataLayerInstance = WorldToLevelDataLayerMap.Find(DataLayerInstance); EffectiveDataLayerInstance = *LevelDataLayerInstance; } if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FDataLayerActorDescTreeItem>(FDataLayerActorDescTreeItemData(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance(), EffectiveDataLayerInstance))) { OutItems.Add(ActorDescItem); } } } } } return true; })
329 Возвращает true
```

<a id="sym-1024215"></a>

## FDataLayerHierarchy::CreateItems::__anona1f39c9f0702::__anona1f39c9f0802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 295 · function

```
FDataLayerHierarchy::CreateItems::__anona1f39c9f0702::__anona1f39c9f0802(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 295–328

```
294 Захват лямбды — [this, IsDataLayerShown, DataLayerManager, CurrentLevel, &WorldToLevelDataLayerMap, &LoadedActors, &RegisteredActors, &OutItems]
296 Если (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance))
298   Если (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid()))
300     Если (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid()))
302       Возвращает true
306   Перебор — for (const FName& DataLayerInstanceName : ActorDescInstance->GetDataLayerInstanceNames().ToArray())
308     Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName))
310       Если (IsDataLayerShown(DataLayerInstance))
312         Объявляет — UDataLayerInstance* EffectiveDataLayerInstance = const_cast<UDataLayerInstance*>(DataLayerInstance);
314         Если (CurrentLevel)
316           Объявляет — UDataLayerInstance** LevelDataLayerInstance = WorldToLevelDataLayerMap.Find(DataLayerInstance);
317           Записывает в EffectiveDataLayerInstance значение *LevelDataLayerInstance
319         Если (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FDataLayerActorDescTreeItem>(FDataLayerActorDescTreeItemData(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance(), EffectiveDataLayerInstance)))
321           Вызывает OutItems.Add(ActorDescItem)
327 Возвращает true
```

<a id="sym-1024216"></a>

## FDataLayerHierarchy::FindOrCreateParentItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 337 · function

```
FSceneOutlinerTreeItemPtr FDataLayerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 337–400

```
339 Если (const FDataLayerTreeItem* DataLayerTreeItem = Item.CastTo<FDataLayerTreeItem>())
341   Если (UDataLayerInstance* DataLayerInstance = DataLayerTreeItem->GetDataLayer())
343     Если (UDataLayerInstance* ParentDataLayer = DataLayerInstance->GetParent())
345       Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentDataLayer))
347         Возвращает *ParentItem
349       Иначе
349         Если (bCreate)
351           Возвращает CreateDataLayerTreeItem(ParentDataLayer, true)
354     Иначе
357       Если (AWorldDataLayers* OuterWorldDataLayers = DataLayerInstance->GetOuterWorldDataLayers())
359         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OuterWorldDataLayers))
361           Возвращает *ParentItem
363         Иначе
363           Если (bCreate)
365             Возвращает Mode->CreateItemFor<FWorldDataLayersTreeItem>(OuterWorldDataLayers, true)
371 Иначе
371   Если (const FDataLayerActorTreeItem* DataLayerActorTreeItem = Item.CastTo<FDataLayerActorTreeItem>())
373     Если (UDataLayerInstance* DataLayerInstance = DataLayerActorTreeItem->GetDataLayer())
375       Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(DataLayerInstance))
377         Возвращает *ParentItem
379       Иначе
379         Если (bCreate)
381           Возвращает CreateDataLayerTreeItem(DataLayerInstance, true)
385   Иначе
385     Если (const FDataLayerActorDescTreeItem* DataLayerActorDescTreeItem = Item.CastTo<FDataLayerActorDescTreeItem>())
387       Если (UDataLayerInstance* DataLayerInstance = DataLayerActorDescTreeItem->GetDataLayer())
389         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(DataLayerInstance))
391           Возвращает *ParentItem
393         Иначе
393           Если (bCreate)
395             Возвращает CreateDataLayerTreeItem(DataLayerInstance, true)
399 Возвращает nullptr
```

<a id="sym-1024217"></a>

## FDataLayerHierarchy::OnWorldPartitionCreated

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 402 · function

```
void FDataLayerHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

AST · строки 402–408

```
404 Если (RepresentingWorld.Get() == InWorld)
406   Вызывает FullRefreshEvent()
```

<a id="sym-1024218"></a>

## FDataLayerHierarchy::OnLevelActorsAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 410 · function

```
void FDataLayerHierarchy::OnLevelActorsAdded(const TArray<AActor * > & InActors)
```

AST · строки 410–440

```
412 Если (!bShowDataLayerActors)
414   Завершает вызов без значения
417 Если (UWorld* OwningWorld = GetOwningWorld())
419   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
420   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
422   Перебор — for (AActor* Actor : InActors)
424     Если (Actor && (Actor->GetWorld() == OwningWorld))
426       Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = Actor->GetDataLayerInstances();
427       Вызывает EventData.Items.Reserve(DataLayerInstances.Num())
428       Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
430         Вызывает EventData.Items.Add(Mode->CreateItemFor<FDataLayerActorTreeItem>(FDataLayerActorTreeItemData(Actor, const_cast<UDataLayerInstance*>(DataLayerInstance))))
435   Если (!EventData.Items.IsEmpty())
437     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024219"></a>

## FDataLayerHierarchy::OnLevelActorsRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 442 · function

```
void FDataLayerHierarchy::OnLevelActorsRemoved(const TArray<AActor * > & InActors)
```

AST · строки 442–466

```
444 Если (UWorld* OwningWorld = GetOwningWorld())
446   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
447   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
449   Перебор — for (AActor* Actor : InActors)
451     Если (Actor != nullptr)
453       Объявляет — const TArray<const UDataLayerInstance*> DataLayerInstances = Actor->GetDataLayerInstances();
454       Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
456         Вызывает EventData.ItemIDs.Add(FDataLayerActorTreeItem::ComputeTreeItemID(Actor, DataLayerInstance))
461   Если (!EventData.ItemIDs.IsEmpty())
463     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024220"></a>

## FDataLayerHierarchy::OnLevelActorAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 468 · function

```
void FDataLayerHierarchy::OnLevelActorAdded(AActor * InActor)
```

Передаёт управление OnLevelActorsAdded с аргументами { InActor }. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает OnLevelActorsAdded({ InActor })
```

<a id="sym-1024221"></a>

## FDataLayerHierarchy::OnActorDataLayersChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 473 · function

```
void FDataLayerHierarchy::OnActorDataLayersChanged(const TWeakObjectPtr<AActor> & InActor)
```

AST · строки 473–480

```
475 Объявляет — AActor* Actor = InActor.Get();
476 Если (Actor && (GetOwningWorld() == Actor->GetWorld()))
478   Вызывает FullRefreshEvent()
```

<a id="sym-1024222"></a>

## FDataLayerHierarchy::OnDataLayerChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 482 · function

```
void FDataLayerHierarchy::OnDataLayerChanged(const EDataLayerAction Action,const TWeakObjectPtr<const UDataLayerInstance> & ChangedDataLayer,const FName & ChangedProperty)
```

AST · строки 482–489

```
484 Объявляет — const UDataLayerInstance* DataLayerInstance = ChangedDataLayer.Get();
485 Если (DataLayerInstance || (Action == EDataLayerAction::Delete) || (Action == EDataLayerAction::Reset))
487   Вызывает FullRefreshEvent()
```

<a id="sym-1024223"></a>

## FDataLayerHierarchy::OnLevelActorDeleted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 491 · function

```
void FDataLayerHierarchy::OnLevelActorDeleted(AActor * InActor)
```

Передаёт управление OnLevelActorsRemoved с аргументами { InActor }. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает OnLevelActorsRemoved({ InActor })
```

<a id="sym-1024224"></a>

## FDataLayerHierarchy::OnLevelActorListChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 496 · function

```
void FDataLayerHierarchy::OnLevelActorListChanged()
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает FullRefreshEvent()
```

<a id="sym-1024225"></a>

## FDataLayerHierarchy::OnWorldPartitionInitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 501 · function

```
void FDataLayerHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает FullRefreshEvent()
```

<a id="sym-1024226"></a>

## FDataLayerHierarchy::OnWorldPartitionUninitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 506 · function

```
void FDataLayerHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает FullRefreshEvent()
```

<a id="sym-1024227"></a>

## FDataLayerHierarchy::OnLevelAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 511 · function

```
void FDataLayerHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 511–517

```
513 Если (!InWorld->IsGameWorld() && InLevel && (GetOwningWorld() == InWorld))
515   Вызывает OnLevelActorsAdded(ObjectPtrDecay(InLevel->Actors))
```

<a id="sym-1024228"></a>

## FDataLayerHierarchy::OnLevelRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 519 · function

```
void FDataLayerHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 519–525

```
521 Если (!InWorld->IsGameWorld() && InLevel && (GetOwningWorld() == InWorld))
523   Вызывает OnLevelActorsRemoved(ObjectPtrDecay(InLevel->Actors))
```

<a id="sym-1024229"></a>

## FDataLayerHierarchy::OnLoadedActorAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 527 · function

```
void FDataLayerHierarchy::OnLoadedActorAdded(AActor & InActor)
```

AST · строки 527–561

```
529 Если (!bShowDataLayerActors)
531   Завершает вызов без значения
535 Вызывает OnLevelActorAdded(&InActor)
538 Если ((GetOwningWorld() == InActor.GetWorld()))
540   Объявляет — const TArray<const UDataLayerInstance*> DataLayerInstances = InActor.GetDataLayerInstances();
541   Если (DataLayerInstances.Num() > 0)
543     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
544     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
545     Вызывает EventData.ItemIDs.Reserve(DataLayerInstances.Num())
547     Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(&InActor))
549       Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(InActor.GetActorGuid()))
551         Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
553           Вызывает EventData.ItemIDs.Add(FDataLayerActorDescTreeItem::ComputeTreeItemID(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance(), DataLayerInstance))
558     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024230"></a>

## FDataLayerHierarchy::OnLoadedActorRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 563 · function

```
void FDataLayerHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

AST · строки 563–588

```
566 Вызывает OnLevelActorDeleted(&InActor)
569 Объявляет — UWorldPartition* const WorldPartition = FWorldPartitionHelpers::GetWorldPartition(&InActor);
570 Если ((GetOwningWorld() == InActor.GetWorld()) && WorldPartition != nullptr)
572   Объявляет — const TArray<const UDataLayerInstance*> DataLayerInstances = InActor.GetDataLayerInstances();
573   Если (DataLayerInstances.Num() > 0)
575     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
576     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
577     Вызывает EventData.Items.Reserve(DataLayerInstances.Num())
578     Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
580       Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(InActor.GetActorGuid()); FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance))
582         Вызывает EventData.Items.Add(Mode->CreateItemFor<FDataLayerActorDescTreeItem>(FDataLayerActorDescTreeItemData(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance(), const_cast<UDataLayerInstance*>(DataLayerInstance))))
585     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024231"></a>

## FDataLayerHierarchy::OnActorDescInstanceAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 590 · function

```
void FDataLayerHierarchy::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 590–613

```
592 Если (!bShowUnloadedActors || !InActorDescInstance || InActorDescInstance->IsLoaded(true) || !FActorDescTreeItem::ShouldDisplayInOutliner(InActorDescInstance))
594   Завершает вызов без значения
597 Объявляет — const UDataLayerManager* const DataLayerManager = UDataLayerManager::GetDataLayerManager(GetOwningWorld());
598 Объявляет — const FDataLayerInstanceNames& DataLayerInstanceNames = InActorDescInstance->GetDataLayerInstanceNames();
600 Если (DataLayerManager && DataLayerInstanceNames.Num() > 0)
602   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
603   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
605   Вызывает EventData.Items.Reserve(DataLayerInstanceNames.Num())
606   Перебор — for (const FName& DataLayerInstanceName : DataLayerInstanceNames.ToArray())
608     Объявляет — const UDataLayerInstance* const DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName);
609     Вызывает EventData.Items.Add(Mode->CreateItemFor<FDataLayerActorDescTreeItem>(FDataLayerActorDescTreeItemData(InActorDescInstance->GetGuid(), InActorDescInstance->GetContainerInstance(), const_cast<UDataLayerInstance*>(DataLayerInstance))))
611   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024232"></a>

## FDataLayerHierarchy::OnActorDescInstanceRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 615 · function

```
void FDataLayerHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 615–638

```
617 Если (!bShowUnloadedActors || (InActorDescInstance == nullptr))
619   Завершает вызов без значения
622 Объявляет — const UDataLayerManager* const DataLayerManager = UDataLayerManager::GetDataLayerManager(GetOwningWorld());
623 Объявляет — const FDataLayerInstanceNames& DataLayerInstanceNames = InActorDescInstance->GetDataLayerInstanceNames();
625 Если (DataLayerManager && DataLayerInstanceNames.Num() > 0)
627   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
628   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
629   Вызывает EventData.ItemIDs.Reserve(DataLayerInstanceNames.Num())
631   Перебор — for (const FName& DataLayerInstanceName : DataLayerInstanceNames.ToArray())
633     Объявляет — const UDataLayerInstance* const DataLayer = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName);
634     Вызывает EventData.ItemIDs.Add(FDataLayerActorDescTreeItem::ComputeTreeItemID(InActorDescInstance->GetGuid(), InActorDescInstance->GetContainerInstance(), DataLayer))
636   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024233"></a>

## FDataLayerHierarchy::FullRefreshEvent

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.cpp, строка 640 · function

```
void FDataLayerHierarchy::FullRefreshEvent()
```

AST · строки 640–645

```
642 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
643 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
644 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1024234"></a>

## FDataLayerHierarchy::~FDataLayerHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 28 · prototype

```
FDataLayerHierarchy::~FDataLayerHierarchy()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024203)

<a id="sym-1024235"></a>

## FDataLayerHierarchy::Create

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 29 · prototype

```
TUniquePtr<FDataLayerHierarchy> FDataLayerHierarchy::Create(FDataLayerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024201)

<a id="sym-1024236"></a>

## FDataLayerHierarchy::CreateItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 30 · prototype

```
void FDataLayerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024208)

<a id="sym-1024237"></a>

## FDataLayerHierarchy::CreateChildren

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 31 · function

```
void FDataLayerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1024238"></a>

## FDataLayerHierarchy::FindOrCreateParentItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 32 · prototype

```
FSceneOutlinerTreeItemPtr FDataLayerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024216)

<a id="sym-1024239"></a>

## FDataLayerHierarchy::SetShowEditorDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 33 · function

```
void FDataLayerHierarchy::SetShowEditorDataLayers(bool bInShowEditorDataLayers)
```

Выполняет присваивание bShowEditorDataLayers из bInShowEditorDataLayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bShowEditorDataLayers значение bInShowEditorDataLayers
```

<a id="sym-1024240"></a>

## FDataLayerHierarchy::SetShowRuntimeDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 34 · function

```
void FDataLayerHierarchy::SetShowRuntimeDataLayers(bool bInShowRuntimeDataLayers)
```

Выполняет присваивание bShowRuntimeDataLayers из bInShowRuntimeDataLayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bShowRuntimeDataLayers значение bInShowRuntimeDataLayers
```

<a id="sym-1024241"></a>

## FDataLayerHierarchy::SetShowDataLayerActors

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 35 · function

```
void FDataLayerHierarchy::SetShowDataLayerActors(bool bInShowDataLayerActors)
```

Выполняет присваивание bShowDataLayerActors из bInShowDataLayerActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bShowDataLayerActors значение bInShowDataLayerActors
```

<a id="sym-1024242"></a>

## FDataLayerHierarchy::SetShowUnloadedActors

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 36 · function

```
void FDataLayerHierarchy::SetShowUnloadedActors(bool bInShowUnloadedActors)
```

Выполняет присваивание bShowUnloadedActors из bInShowUnloadedActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bShowUnloadedActors значение bInShowUnloadedActors
```

<a id="sym-1024243"></a>

## FDataLayerHierarchy::SetShowOnlySelectedActors

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 37 · function

```
void FDataLayerHierarchy::SetShowOnlySelectedActors(bool bInbShowOnlySelectedActors)
```

Выполняет присваивание bShowOnlySelectedActors из bInbShowOnlySelectedActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bShowOnlySelectedActors значение bInbShowOnlySelectedActors
```

<a id="sym-1024244"></a>

## FDataLayerHierarchy::SetHighlightSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 38 · function

```
void FDataLayerHierarchy::SetHighlightSelectedDataLayers(bool bInHighlightSelectedDataLayers)
```

Выполняет присваивание bHighlightSelectedDataLayers из bInHighlightSelectedDataLayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bHighlightSelectedDataLayers значение bInHighlightSelectedDataLayers
```

<a id="sym-1024245"></a>

## FDataLayerHierarchy::SetShowLevelInstanceContent

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 39 · function

```
void FDataLayerHierarchy::SetShowLevelInstanceContent(bool bInShowLevelInstanceContent)
```

Выполняет присваивание bShowLevelInstanceContent из bInShowLevelInstanceContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bShowLevelInstanceContent значение bInShowLevelInstanceContent
```

<a id="sym-1024246"></a>

## FDataLayerHierarchy::GetShowLevelInstanceContent

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 40 · function

```
bool FDataLayerHierarchy::GetShowLevelInstanceContent() const
```

AST · строки 40–40

```
40 Возвращает bShowLevelInstanceContent
```

<a id="sym-1024247"></a>

## FDataLayerHierarchy::GetOwningWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 42 · prototype

```
UWorld * FDataLayerHierarchy::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024207)

<a id="sym-1024248"></a>

## FDataLayerHierarchy::FDataLayerHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 43 · prototype

```
FDataLayerHierarchy::FDataLayerHierarchy(FDataLayerMode * Mode,const TWeakObjectPtr<UWorld> & Worlds)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024202)

<a id="sym-1024249"></a>

## FDataLayerHierarchy::FDataLayerHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 44 · prototype

```
FDataLayerHierarchy::FDataLayerHierarchy(const FDataLayerHierarchy &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1024250"></a>

## FDataLayerHierarchy::operator =

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 45 · prototype

```
FDataLayerHierarchy & FDataLayerHierarchy::operator =(const FDataLayerHierarchy &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1024251"></a>

## FDataLayerHierarchy::OnWorldPartitionCreated

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 47 · prototype

```
void FDataLayerHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024217)

<a id="sym-1024252"></a>

## FDataLayerHierarchy::OnLevelActorsAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 48 · prototype

```
void FDataLayerHierarchy::OnLevelActorsAdded(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024218)

<a id="sym-1024253"></a>

## FDataLayerHierarchy::OnLevelActorsRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 49 · prototype

```
void FDataLayerHierarchy::OnLevelActorsRemoved(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024219)

<a id="sym-1024254"></a>

## FDataLayerHierarchy::OnLevelActorAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 50 · prototype

```
void FDataLayerHierarchy::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024220)

<a id="sym-1024255"></a>

## FDataLayerHierarchy::OnLevelActorDeleted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 51 · prototype

```
void FDataLayerHierarchy::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024223)

<a id="sym-1024256"></a>

## FDataLayerHierarchy::OnLevelActorListChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 52 · prototype

```
void FDataLayerHierarchy::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024224)

<a id="sym-1024257"></a>

## FDataLayerHierarchy::OnWorldPartitionInitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 53 · prototype

```
void FDataLayerHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024225)

<a id="sym-1024258"></a>

## FDataLayerHierarchy::OnWorldPartitionUninitialized

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 54 · prototype

```
void FDataLayerHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024226)

<a id="sym-1024259"></a>

## FDataLayerHierarchy::OnLevelAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 55 · prototype

```
void FDataLayerHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024227)

<a id="sym-1024260"></a>

## FDataLayerHierarchy::OnLevelRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 56 · prototype

```
void FDataLayerHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024228)

<a id="sym-1024261"></a>

## FDataLayerHierarchy::OnLoadedActorAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 57 · prototype

```
void FDataLayerHierarchy::OnLoadedActorAdded(AActor & InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024229)

<a id="sym-1024262"></a>

## FDataLayerHierarchy::OnLoadedActorRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 58 · prototype

```
void FDataLayerHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024230)

<a id="sym-1024263"></a>

## FDataLayerHierarchy::OnActorDescInstanceAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 59 · prototype

```
void FDataLayerHierarchy::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024231)

<a id="sym-1024264"></a>

## FDataLayerHierarchy::OnActorDescInstanceRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 60 · prototype

```
void FDataLayerHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024232)

<a id="sym-1024265"></a>

## FDataLayerHierarchy::OnActorDataLayersChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 61 · prototype

```
void FDataLayerHierarchy::OnActorDataLayersChanged(const TWeakObjectPtr<AActor> & InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024221)

<a id="sym-1024266"></a>

## FDataLayerHierarchy::OnDataLayerChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 62 · prototype

```
void FDataLayerHierarchy::OnDataLayerChanged(const EDataLayerAction Action,const TWeakObjectPtr<const UDataLayerInstance> & ChangedDataLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024222)

<a id="sym-1024267"></a>

## FDataLayerHierarchy::FullRefreshEvent

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 63 · prototype

```
void FDataLayerHierarchy::FullRefreshEvent()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024233)

<a id="sym-1024268"></a>

## FDataLayerHierarchy::CreateDataLayerTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 64 · prototype

```
FSceneOutlinerTreeItemPtr FDataLayerHierarchy::CreateDataLayerTreeItem(UDataLayerInstance * InDataLayer,bool bInForce=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024206)

<a id="sym-1024269"></a>

## FDataLayerHierarchy::IsDataLayerPartOfSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerHierarchy.h, строка 65 · prototype

```
bool FDataLayerHierarchy::IsDataLayerPartOfSelection(const UDataLayerInstance * DataLayer) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024204)

<a id="sym-1024270"></a>

## FDataLayerInstanceDetails::MakeInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FDataLayerInstanceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataLayerInstanceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FDataLayerInstanceDetails)
```

<a id="sym-1024271"></a>

## FDataLayerInstanceDetails::CustomizeDetails

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.cpp, строка 27 · function

```
void FDataLayerInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–92

```
29 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
30 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
32 Объявляет — uint32 CustomizedDataLayerInstanceWithAssetCount = 0;
33 Объявляет — bool bHasInitialRuntimeState = false;
34 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : ObjectsBeingCustomized)
36   Объявляет — UDataLayerInstance* DataLayerInstance = Cast<UDataLayerInstance>(SelectedObject.Get());
37   Если (DataLayerInstance && DataLayerInstance->IsRuntime())
39     Записывает в bHasInitialRuntimeState значение true
41   Если (Cast<UDataLayerInstanceWithAsset>(SelectedObject.Get()))
43     Операция — ++CustomizedDataLayerInstanceWithAssetCount
46 Если (!bHasInitialRuntimeState)
48   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataLayerInstance, InitialRuntimeState))
49   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataLayerInstance, OverrideBlockOnSlowStreaming))
50   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataLayerInstance, StreamingPriority))
53 Объявляет — TSharedRef<IPropertyHandle> DataLayerAssetProperty = DetailBuilder.GetProperty("DataLayerAsset", UDataLayerInstanceWithAsset::StaticClass());
54 Объявляет — UDataLayerInstanceWithAsset* CustomizedDataLayerInstanceWithAsset = (ObjectsBeingCustomized.Num() == 1) ? Cast<UDataLayerInstanceWithAsset>(ObjectsBeingCustomized[0].Get()) : nullptr;
55 Если (AWorldDataLayers* CustomizedWorldDataLayers = CustomizedDataLayerInstanceWithAsset ? CustomizedDataLayerInstanceWithAsset->GetDirectOuterWorldDataLayers() : nullptr)
57   Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Data Layer");
58   Операция — Category.AddCustomRow(DataLayerAssetProperty->GetPropertyDisplayName()) .RowTag(DataLayerAssetProperty->GetProperty()->GetFName()) .NameContent() [ DataLayerAssetProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SObjectPropertyEntryBox) .AllowClear(false) .AllowCreate(true) .AllowedClass(UDataLayerAsset::StaticClass()) .PropertyHandle(DataLayerAssetProperty) .DisplayThumbnail(true) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset_Lambda([CustomizedWorldDataLayers](const FAssetData& AssetData) { FText FailureReason; const UDataLayerAsset* DataLayerAsset = CastChecked<UDataLayerAsset>(AssetData.GetAsset()); return !CustomizedWorldDataLayers->CanReferenceDataLayerAsset(DataLayerAsset, &FailureReason); }) ]
82   Вызывает DetailBuilder.HideProperty(DataLayerAssetProperty)
84 Иначе
84   Если (CustomizedDataLayerInstanceWithAssetCount > 1)
87     Если (IDetailPropertyRow* DetailPropertyRow = DetailBuilder.EditDefaultProperty(DataLayerAssetProperty))
89       Вызывает DetailPropertyRow->IsEnabled(false)
```

<a id="sym-1024272"></a>

## FDataLayerInstanceDetails::CustomizeDetails::__anon714f638e0102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.cpp, строка 75 · function

```
FDataLayerInstanceDetails::CustomizeDetails::__anon714f638e0102(const FAssetData& AssetData)
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [CustomizedWorldDataLayers]
76 Объявляет — FText FailureReason;
77 Объявляет — const UDataLayerAsset* DataLayerAsset = CastChecked<UDataLayerAsset>(AssetData.GetAsset());
78 Возвращает !CustomizedWorldDataLayers->CanReferenceDataLayerAsset(DataLayerAsset, &FailureReason)
```

<a id="sym-1024273"></a>

## FDataLayerInstanceDetails::MakeInstance

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FDataLayerInstanceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024270)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1024274"></a>

## FDataLayerInstanceDetails::FDataLayerInstanceDetails

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.h, строка 20 · function

```
FDataLayerInstanceDetails::FDataLayerInstanceDetails()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1024275"></a>

## FDataLayerInstanceDetails::CustomizeDetails

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerInstanceCustomization.h, строка 24 · prototype

```
void FDataLayerInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024271)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1024276"></a>

## FDataLayerModeParams::FDataLayerModeParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 116 · function

```
FDataLayerModeParams::FDataLayerModeParams(SSceneOutliner * InSceneOutliner,SDataLayerBrowser * InDataLayerBrowser,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay,FOnSceneOutlinerItemPicked InOnItemPicked)
```

AST · строки 116–121

```
117 Инициализирует — : SpecifiedWorldToDisplay(InSpecifiedWorldToDisplay) , DataLayerBrowser(InDataLayerBrowser) , SceneOutliner(InSceneOutliner) , OnItemPicked(InOnItemPicked)
121 Пустое тело функции.
```

<a id="sym-1024277"></a>

## FDataLayerMode::FDataLayerMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 123 · function

```
FDataLayerMode::FDataLayerMode(const FDataLayerModeParams & Params)
```

AST · строки 123–249

```
124 Инициализирует — : ISceneOutlinerMode(Params.SceneOutliner) , OnItemPicked(Params.OnItemPicked) , DataLayerBrowser(Params.DataLayerBrowser) , SpecifiedWorldToDisplay(Params.SpecifiedWorldToDisplay) , FilteredDataLayerCount(0)
131 Записывает в Commands значение MakeShareable(new FUICommandList())
132 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FUIAction( FExecuteAction::CreateRaw(this, &FDataLayerMode::FindInContentBrowser), FCanExecuteAction::CreateRaw(this, &FDataLayerMode::CanFindInContentBrowser) ))
137 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FDataLayerMode::OnLevelSelectionChanged)
138 Вызывает USelection::SelectObjectEvent.AddRaw(this, &FDataLayerMode::OnLevelSelectionChanged)
139 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FDataLayerMode::OnPostLoadMapWithWorld)
141 Объявляет — UWorldPartitionEditorPerProjectUserSettings* SharedSettings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
142 Записывает в bHideEditorDataLayers значение SharedSettings->bHideEditorDataLayers
143 Записывает в bHideRuntimeDataLayers значение SharedSettings->bHideRuntimeDataLayers
144 Записывает в bHideDataLayerActors значение SharedSettings->bHideDataLayerActors
145 Записывает в bHideUnloadedActors значение SharedSettings->bHideUnloadedActors
146 Записывает в bShowOnlySelectedActors значение SharedSettings->bShowOnlySelectedActors
147 Записывает в bHighlightSelectedDataLayers значение SharedSettings->bHighlightSelectedDataLayers
148 Записывает в bHideLevelInstanceContent значение SharedSettings->bHideLevelInstanceContent
150 Объявляет — FSceneOutlinerFilterInfo ShowOnlySelectedActorsInfo(LOCTEXT("ToggleShowOnlySelected", "Only Selected"), LOCTEXT("ToggleShowOnlySelectedToolTip", "When enabled, only displays actors that are currently selected."), bShowOnlySelectedActors, FCreateSceneOutlinerFilter::CreateStatic(&FDataLayerMode::CreateShowOnlySelectedActorsFilter));
151 Вызывает ShowOnlySelectedActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); Settings->bShowOnlySelectedActors = bShowOnlySelectedActors = bIsActive; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowOnlySelectedActors(bIsActive); } RefreshSelection(); })
164 Вызывает FilterInfoMap.Add(TEXT("ShowOnlySelectedActors"), ShowOnlySelectedActorsInfo)
166 Объявляет — FSceneOutlinerFilterInfo HideEditorDataLayersInfo(LOCTEXT("ToggleHideEditorDataLayers", "Hide Editor Data Layers"), LOCTEXT("ToggleHideEditorDataLayersToolTip", "When enabled, hides Editor Data Layers."), bHideEditorDataLayers, FCreateSceneOutlinerFilter::CreateStatic(&FDataLayerMode::CreateHideEditorDataLayersFilter));
167 Вызывает HideEditorDataLayersInfo.OnToggle().AddLambda([this](bool bIsActive) { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); Settings->bHideEditorDataLayers = bHideEditorDataLayers = bIsActive; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowEditorDataLayers(!bIsActive); } })
178 Вызывает FilterInfoMap.Add(TEXT("HideEditorDataLayersFilter"), HideEditorDataLayersInfo)
180 Объявляет — FSceneOutlinerFilterInfo HideRuntimeDataLayersInfo(LOCTEXT("ToggleHideRuntimeDataLayers", "Hide Runtime Data Layers"), LOCTEXT("ToggleHideRuntimeDataLayersToolTip", "When enabled, hides Runtime Data Layers."), bHideRuntimeDataLayers, FCreateSceneOutlinerFilter::CreateStatic(&FDataLayerMode::CreateHideRuntimeDataLayersFilter));
181 Вызывает HideRuntimeDataLayersInfo.OnToggle().AddLambda([this](bool bIsActive) { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); Settings->bHideRuntimeDataLayers = bHideRuntimeDataLayers = bIsActive; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowRuntimeDataLayers(!bIsActive); } })
192 Вызывает FilterInfoMap.Add(TEXT("HideRuntimeDataLayersFilter"), HideRuntimeDataLayersInfo)
194 Объявляет — FSceneOutlinerFilterInfo HideDataLayerActorsInfo(LOCTEXT("ToggleHideDataLayerActors", "Hide Actors"), LOCTEXT("ToggleHideDataLayerActorsToolTip", "When enabled, hides Data Layer Actors."), bHideDataLayerActors, FCreateSceneOutlinerFilter::CreateStatic(&FDataLayerMode::CreateHideDataLayerActorsFilter));
195 Вызывает HideDataLayerActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); Settings->bHideDataLayerActors = bHideDataLayerActors = bIsActive; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowDataLayerActors(!bIsActive); } })
206 Вызывает FilterInfoMap.Add(TEXT("HideDataLayerActorsFilter"), HideDataLayerActorsInfo)
208 Объявляет — FSceneOutlinerFilterInfo HideUnloadedActorsInfo(LOCTEXT("ToggleHideUnloadedActors", "Hide Unloaded Actors"), LOCTEXT("ToggleHideUnloadedActorsToolTip", "When enabled, hides all unloaded world partition actors."), bHideUnloadedActors, FCreateSceneOutlinerFilter::CreateStatic(&FDataLayerMode::CreateHideUnloadedActorsFilter));
209 Вызывает HideUnloadedActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); Settings->bHideUnloadedActors = bHideUnloadedActors = bIsActive; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowUnloadedActors(!bIsActive); } })
220 Вызывает FilterInfoMap.Add(TEXT("HideUnloadedActorsFilter"), HideUnloadedActorsInfo)
224 Вызывает SceneOutliner->AddFilter(MakeShared<FDataLayerActorFilter>( FDataLayerActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* Actor, const UDataLayerInstance* DataLayer) { return FActorMode::IsActorDisplayable(SceneOutliner, Actor, !bHideLevelInstanceContent); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FDataLayerActorTreeItem::FInteractivePredicate::CreateLambda([this](const AActor* Actor, const UDataLayerInstance* DataLayer) { if (!bHideLevelInstanceContent) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(RepresentingWorld.Get())) { const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor); if (ParentLevelInstance && !LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance)) { return false; } } } return true; })))
246 Записывает в DataLayerEditorSubsystem значение UDataLayerEditorSubsystem::Get()
247 Вызывает Rebuild()
248 Записывает в const_cast<FSharedSceneOutlinerData&>(SceneOutliner->GetSharedData()).CustomDelete значение FCustomSceneOutlinerDeleteDelegate::CreateRaw(this, &FDataLayerMode::DeleteItems)
```

<a id="sym-1024278"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 152 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650102(bool bIsActive)
```

Лямбда AST · строки 152–163

```
151 Захват лямбды — [this]
153 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
154 Записывает в Settings->bShowOnlySelectedActors значение bShowOnlySelectedActors = bIsActive
155 Вызывает Settings->PostEditChange()
157 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
159   Вызывает DataLayerHierarchy->SetShowOnlySelectedActors(bIsActive)
162 Вызывает RefreshSelection()
```

<a id="sym-1024279"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 168 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650202(bool bIsActive)
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — [this]
169 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
170 Записывает в Settings->bHideEditorDataLayers значение bHideEditorDataLayers = bIsActive
171 Вызывает Settings->PostEditChange()
173 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
175   Вызывает DataLayerHierarchy->SetShowEditorDataLayers(!bIsActive)
```

<a id="sym-1024280"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 182 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650302(bool bIsActive)
```

Лямбда AST · строки 182–191

```
181 Захват лямбды — [this]
183 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
184 Записывает в Settings->bHideRuntimeDataLayers значение bHideRuntimeDataLayers = bIsActive
185 Вызывает Settings->PostEditChange()
187 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
189   Вызывает DataLayerHierarchy->SetShowRuntimeDataLayers(!bIsActive)
```

<a id="sym-1024281"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 196 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650402(bool bIsActive)
```

Лямбда AST · строки 196–205

```
195 Захват лямбды — [this]
197 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
198 Записывает в Settings->bHideDataLayerActors значение bHideDataLayerActors = bIsActive
199 Вызывает Settings->PostEditChange()
201 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
203   Вызывает DataLayerHierarchy->SetShowDataLayerActors(!bIsActive)
```

<a id="sym-1024282"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 210 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650502(bool bIsActive)
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — [this]
211 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
212 Записывает в Settings->bHideUnloadedActors значение bHideUnloadedActors = bIsActive
213 Вызывает Settings->PostEditChange()
215 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
217   Вызывает DataLayerHierarchy->SetShowUnloadedActors(!bIsActive)
```

<a id="sym-1024283"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 226 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650602(const AActor* Actor, const UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Возвращает FActorMode::IsActorDisplayable(SceneOutliner, Actor, !bHideLevelInstanceContent)
```

<a id="sym-1024284"></a>

## FDataLayerMode::FDataLayerMode::__anon7d899d650702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 231 · function

```
FDataLayerMode::FDataLayerMode::__anon7d899d650702(const AActor* Actor, const UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 231–244

```
230 Захват лямбды — [this]
232 Если (!bHideLevelInstanceContent)
234   Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(RepresentingWorld.Get()))
236     Объявляет — const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor);
237     Если (ParentLevelInstance && !LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance))
239       Возвращает false
243 Возвращает true
```

<a id="sym-1024285"></a>

## FDataLayerMode::~FDataLayerMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 251 · function

```
FDataLayerMode::~FDataLayerMode()
```

AST · строки 251–256

```
253 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
254 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
255 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
```

<a id="sym-1024286"></a>

## FDataLayerMode::CreateHideEditorDataLayersFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 258 · function

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideEditorDataLayersFilter()
```

AST · строки 258–261

```
260 Возвращает MakeShareable(new FDataLayerFilter(FDataLayerTreeItem::FFilterPredicate::CreateStatic([](const UDataLayerInstance* DataLayerInstance) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1024287"></a>

## FDataLayerMode::CreateHideEditorDataLayersFilter::__anon7d899d650802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 260 · function

```
FDataLayerMode::CreateHideEditorDataLayersFilter::__anon7d899d650802(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает true
```

<a id="sym-1024288"></a>

## FDataLayerMode::CreateHideRuntimeDataLayersFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 263 · function

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideRuntimeDataLayersFilter()
```

AST · строки 263–266

```
265 Возвращает MakeShareable(new FDataLayerFilter(FDataLayerTreeItem::FFilterPredicate::CreateStatic([](const UDataLayerInstance* DataLayerInstance) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1024289"></a>

## FDataLayerMode::CreateHideRuntimeDataLayersFilter::__anon7d899d650902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 265 · function

```
FDataLayerMode::CreateHideRuntimeDataLayersFilter::__anon7d899d650902(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Возвращает true
```

<a id="sym-1024290"></a>

## FDataLayerMode::CreateHideDataLayerActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 268 · function

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideDataLayerActorsFilter()
```

AST · строки 268–271

```
270 Возвращает MakeShareable(new FDataLayerActorFilter(FDataLayerActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* Actor, const UDataLayerInstance* DataLayerInstance) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1024291"></a>

## FDataLayerMode::CreateHideDataLayerActorsFilter::__anon7d899d650a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 270 · function

```
FDataLayerMode::CreateHideDataLayerActorsFilter::__anon7d899d650a02(const AActor* Actor, const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — []
270 Возвращает true
```

<a id="sym-1024292"></a>

## FDataLayerMode::CreateHideUnloadedActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 273 · function

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideUnloadedActorsFilter()
```

AST · строки 273–276

```
275 Возвращает MakeShareable(new FActorDescFilter(FActorDescTreeItem::FFilterPredicate::CreateStatic([](const FWorldPartitionActorDescInstance* ActorDescInstance) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1024293"></a>

## FDataLayerMode::CreateHideUnloadedActorsFilter::__anon7d899d650b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 275 · function

```
FDataLayerMode::CreateHideUnloadedActorsFilter::__anon7d899d650b02(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — []
275 Возвращает true
```

<a id="sym-1024294"></a>

## FDataLayerMode::GetTypeSortPriority

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 278 · function

```
int32 FDataLayerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 278–296

```
280 Если (Item.IsA<FWorldDataLayersTreeItem>())
282   Объявляет — FWorldDataLayersTreeItem* WorldDataLayersTreeItem = (FWorldDataLayersTreeItem*)&Item;
283   Возвращает static_cast<int32>(EItemSortOrder::WorldDataLayers) + WorldDataLayersTreeItem->GetSortPriority()
285 Иначе
285   Если (Item.IsA<FDataLayerTreeItem>())
287     Возвращает static_cast<int32>(EItemSortOrder::DataLayer)
289   Иначе
289     Если (Item.IsA<FDataLayerActorTreeItem>() || Item.IsA<FDataLayerActorDescTreeItem>())
291       Возвращает static_cast<int32>(EItemSortOrder::Actor)
294 Вызывает check(false)
295 Возвращает -1
```

<a id="sym-1024295"></a>

## FDataLayerMode::CanRenameItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 298 · function

```
bool FDataLayerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 298–306

```
300 Если (Item.IsValid() && (Item.IsA<FDataLayerTreeItem>()))
302   Объявляет — FDataLayerTreeItem* DataLayerTreeItem = (FDataLayerTreeItem*)&Item;
303   Возвращает !DataLayerTreeItem->GetDataLayer()->IsReadOnly() && DataLayerTreeItem->GetDataLayer()->CanEditDataLayerShortName()
305 Возвращает false
```

<a id="sym-1024296"></a>

## FDataLayerMode::GetStatusText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 308 · function

```
FText FDataLayerMode::GetStatusText() const
```

AST · строки 308–337

```
311 Объявляет — const int32 TotalDataLayerCount = ApplicableDataLayers.Num();
312 Объявляет — const int32 SelectedDataLayerCount = SceneOutliner->GetSelection().Num<FDataLayerTreeItem>();
314 Если (!SceneOutliner->IsTextFilterActive())
316   Если (SelectedDataLayerCount == 0)
318     Возвращает FText::Format(LOCTEXT("ShowingAllDataLayersFmt", "{0} data layers"), FText::AsNumber(FilteredDataLayerCount))
320   Иначе
322     Возвращает FText::Format(LOCTEXT("ShowingAllDataLayersSelectedFmt", "{0} data layers ({1} selected)"), FText::AsNumber(FilteredDataLayerCount), FText::AsNumber(SelectedDataLayerCount))
325 Иначе
325   Если (SceneOutliner->IsTextFilterActive() && FilteredDataLayerCount == 0)
327     Возвращает FText::Format(LOCTEXT("ShowingNoDataLayersFmt", "No matching data layers ({0} total)"), FText::AsNumber(TotalDataLayerCount))
329   Иначе
329     Если (SelectedDataLayerCount != 0)
331       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeDataLayersSelectedFmt", "Showing {0} of {1} data layers ({2} selected)"), FText::AsNumber(FilteredDataLayerCount), FText::AsNumber(TotalDataLayerCount), FText::AsNumber(SelectedDataLayerCount))
333     Иначе
335       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeDataLayersFmt", "Showing {0} of {1} data layers"), FText::AsNumber(FilteredDataLayerCount), FText::AsNumber(TotalDataLayerCount))
```

<a id="sym-1024297"></a>

## FDataLayerMode::GetRootObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 339 · function

```
FFolder::FRootObject FDataLayerMode::GetRootObject() const
```

AST · строки 339–342

```
341 Возвращает FFolder::GetWorldRootFolder(RepresentingWorld.Get()).GetRootObject()
```

<a id="sym-1024298"></a>

## FDataLayerMode::GetDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 344 · function

```
SDataLayerBrowser * FDataLayerMode::GetDataLayerBrowser() const
```

AST · строки 344–347

```
346 Возвращает DataLayerBrowser
```

<a id="sym-1024299"></a>

## FDataLayerMode::OnItemAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 349 · function

```
void FDataLayerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 349–375

```
351 Если (FDataLayerTreeItem* DataLayerItem = Item->CastTo<FDataLayerTreeItem>())
353   Если (!Item->Flags.bIsFilteredOut)
355     Операция — ++FilteredDataLayerCount
357     Если (ShouldExpandDataLayer(DataLayerItem->GetDataLayer()))
359       Вызывает SceneOutliner->SetItemExpansion(DataLayerItem->AsShared(), true)
362     Если (SelectedDataLayersSet.Contains(DataLayerItem->GetDataLayer()))
364       Вызывает SceneOutliner->AddToSelection({Item})
368 Иначе
368   Если (const FDataLayerActorTreeItem* DataLayerActorTreeItem = Item->CastTo<FDataLayerActorTreeItem>())
370     Если (SelectedDataLayerActors.Contains(FSelectedDataLayerActor(DataLayerActorTreeItem->GetDataLayer(), DataLayerActorTreeItem->GetActor())))
372       Вызывает SceneOutliner->AddToSelection({Item})
```

<a id="sym-1024300"></a>

## FDataLayerMode::OnItemRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 377 · function

```
void FDataLayerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 377–386

```
379 Если (const FDataLayerTreeItem* DataLayerItem = Item->CastTo<FDataLayerTreeItem>())
381   Если (!Item->Flags.bIsFilteredOut)
383     Операция — --FilteredDataLayerCount
```

<a id="sym-1024301"></a>

## FDataLayerMode::OnItemPassesFilters

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 388 · function

```
void FDataLayerMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

AST · строки 388–394

```
390 Если (const FDataLayerTreeItem* const DataLayerItem = Item.CastTo<FDataLayerTreeItem>())
392   Вызывает ApplicableDataLayers.Add(DataLayerItem->GetDataLayer())
```

<a id="sym-1024302"></a>

## FDataLayerMode::OnItemDoubleClick

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 396 · function

```
void FDataLayerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 396–458

```
398 Если (FDataLayerTreeItem* DataLayerItem = Item->CastTo<FDataLayerTreeItem>())
400   Если (UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer())
402     Если (DataLayerInstance->CanBeInActorEditorContext())
404       Если (!DataLayerInstance->IsInActorEditorContext())
406         Объявляет — const FScopedTransaction Transaction(LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)"));
408         Если (!FSlateApplication::Get().GetModifierKeys().IsControlDown())
410           Объявляет — const UDataLayerManager* DataLayerManger = UDataLayerManager::GetDataLayerManager(GetOwningWorld());
411           Объявляет — const TArray<UDataLayerInstance*> ActorEditorContextDataLayers = DataLayerManger->GetActorEditorContextDataLayers();
413           Перебор — for (UDataLayerInstance* DataLayerInstanceIt : ActorEditorContextDataLayers)
415             Вызывает UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(DataLayerInstanceIt)
419         Вызывает UDataLayerEditorSubsystem::Get()->AddToActorEditorContext(DataLayerInstance)
421       Иначе
423         Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)"));
425         Если (!FSlateApplication::Get().GetModifierKeys().IsControlDown())
427           Объявляет — const UDataLayerManager* DataLayerManger = UDataLayerManager::GetDataLayerManager(GetOwningWorld());
428           Объявляет — const TArray<UDataLayerInstance*> ActorEditorContextDataLayers = DataLayerManger->GetActorEditorContextDataLayers();
429           Перебор — for (UDataLayerInstance* DataLayerInstanceIt : ActorEditorContextDataLayers)
431             Вызывает UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(DataLayerInstanceIt)
434         Иначе
436           Вызывает UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(DataLayerInstance)
442 Иначе
442   Если (FDataLayerActorTreeItem* DataLayerActorItem = Item->CastTo<FDataLayerActorTreeItem>())
444     Если (AActor * Actor = DataLayerActorItem->GetActor())
446       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClickingOnActor", "Clicking on Actor in Data Layer"));
447       Вызывает GEditor->GetSelectedActors()->Modify()
448       Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/false, true)
449       Вызывает GEditor->SelectActor(Actor, /*bSelected*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true)
450       Вызывает GEditor->NoteSelectionChange()
451       Вызывает GEditor->MoveViewportCamerasToActor(*Actor, /*bActiveViewportOnly*/false)
454   Иначе
454     Если (FDataLayerActorDescTreeItem* DataLayerActorDescItem = Item->CastTo<FDataLayerActorDescTreeItem>())
456       Вызывает GEditor->BroadcastSelectUnloadedActors({ DataLayerActorDescItem->GetGuid() })
```

<a id="sym-1024303"></a>

## FDataLayerMode::DeleteItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 460 · function

```
void FDataLayerMode::DeleteItems(const TArray<TWeakPtr<ISceneOutlinerTreeItem>> & Items)
```

AST · строки 460–500

```
462 Объявляет — TArray<UDataLayerInstance*> DataLayersToDelete;
463 Объявляет — TMap<UDataLayerInstance*, TArray<AActor*>> ActorsToRemoveFromDataLayer;
465 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Items)
467   Если (FDataLayerActorTreeItem* DataLayerActorItem = Item.Pin()->CastTo<FDataLayerActorTreeItem>())
469     Объявляет — UDataLayerInstance* DataLayerInstance = DataLayerActorItem->GetDataLayer();
470     Объявляет — AActor* Actor = DataLayerActorItem->GetActor();
471     Если (DataLayerInstance && !DataLayerInstance->IsReadOnly() && Actor)
473       Вызывает ActorsToRemoveFromDataLayer.FindOrAdd(DataLayerInstance).Add(Actor)
476   Иначе
476     Если (FDataLayerTreeItem* DataLayerItem = Item.Pin()->CastTo< FDataLayerTreeItem>())
478       Если (UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer())
480         Если (!DataLayerInstance->IsReadOnly())
482           Вызывает DataLayersToDelete.Add(DataLayerInstance)
488 Если (!ActorsToRemoveFromDataLayer.IsEmpty())
490   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActorsFromDataLayer", "Remove Actors from Data Layer"));
491   Перебор — for (const auto& ItPair : ActorsToRemoveFromDataLayer)
493     Вызывает DataLayerEditorSubsystem->RemoveActorsFromDataLayer(ItPair.Value, ItPair.Key)
496 Иначе
496   Если (!DataLayersToDelete.IsEmpty())
498     Вызывает DeleteDataLayers(DataLayersToDelete)
```

<a id="sym-1024304"></a>

## FDataLayerMode::DeleteDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 502 · function

```
void FDataLayerMode::DeleteDataLayers(const TArray<UDataLayerInstance * > & InDataLayersToDelete)
```

AST · строки 502–528

```
504 Объявляет — TArray<UDataLayerInstance*> DataLayersToDelete;
505 Перебор — for (UDataLayerInstance* DataLayerInstance : InDataLayersToDelete)
507   Если (DataLayerInstance->CanBeRemoved())
509     Вызывает DataLayersToDelete.Add(DataLayerInstance)
513 Объявляет — int32 PrevDeleteCount = SelectedDataLayersSet.Num();
514 Перебор — for (UDataLayerInstance* DataLayerToDelete : DataLayersToDelete)
516   Вызывает SelectedDataLayersSet.Remove(DataLayerToDelete)
520 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSelectedDataLayers", "Delete Selected Data Layer(s)"));
521 Вызывает DataLayerEditorSubsystem->DeleteDataLayers(DataLayersToDelete)
524 Если ((SelectedDataLayersSet.Num() != PrevDeleteCount) && DataLayerBrowser)
526   Вызывает DataLayerBrowser->OnSelectionChanged(SelectedDataLayersSet)
```

<a id="sym-1024305"></a>

## FDataLayerMode::OnKeyDown

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 530 · function

```
FReply FDataLayerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 530–569

```
532 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
535 Если (InKeyEvent.GetKey() == EKeys::F2)
537   Если (Selection.Num() == 1)
539     Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
540     Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
542       Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
543       Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
545     Возвращает FReply::Handled()
550 Иначе
550   Если (InKeyEvent.GetKey() == EKeys::F5)
552     Вызывает SceneOutliner->FullRefresh()
553     Возвращает FReply::Handled()
557   Иначе
557     Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
559       Вызывает DeleteItems(Selection.SelectedItems)
560       Возвращает FReply::Handled()
563 Если (Commands->ProcessCommandBindings(InKeyEvent))
565   Возвращает FReply::Handled()
568 Возвращает FReply::Unhandled()
```

<a id="sym-1024306"></a>

## FDataLayerMode::ParseDragDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 571 · function

```
bool FDataLayerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 571–577

```
573 Возвращает !GetDataLayerActorPairsFromOperation(Operation).IsEmpty() || !GetActorsFromOperation(Operation, true).IsEmpty() || !GetDataLayerInstancesFromOperation(Operation, true).IsEmpty() || !GetDataLayerAssetsFromOperation(Operation, true).IsEmpty()
```

<a id="sym-1024307"></a>

## FDataLayerMode::ValidateActorDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 579 · function

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateActorDrop(const ISceneOutlinerTreeItem & DropTarget,TArray<AActor * > PayloadActors,bool bMoveOperation) const
```

AST · строки 579–622

```
582 Объявляет — const FDataLayerTreeItem* DataLayerItem = DropTarget.CastTo<FDataLayerTreeItem>();
583 Объявляет — const UDataLayerInstance* DropTargetDataLayerInstance = DataLayerItem ? GetDataLayerInstanceFromTreeItem(DropTarget) : nullptr;
584 Если (!DropTargetDataLayerInstance)
586   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
591 Объявляет — FText Reason;
592 Если (!DropTargetDataLayerInstance->CanUserAddActors(&Reason))
594   Объявляет — const FText Text = FText::Format(LOCTEXT("CantMoveOrAssignActorsToLockedDataLayer", "Can't {0} actor(s) to Data Layer \"{1}\" : {2}"), bMoveOperation ? FText::FromString(TEXT("move")) : FText::FromString(TEXT("assign")), FText::FromString(DropTargetDataLayerInstance->GetDataLayerShortName()), Reason);
595   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
600 Перебор — for (AActor* Actor : PayloadActors)
602   Объявляет — FText Reason;
603   Если (!DropTargetDataLayerInstance->CanAddActor(Actor, &Reason))
605     Объявляет — const FText Text = FText::Format(LOCTEXT("CantMoveOrAssignActorsToDataLayer", "Can't {0} actor(s) to Data Layer \"{1}\" : {2}"), bMoveOperation ? FText::FromString(TEXT("move")) : FText::FromString(TEXT("assign")), FText::FromString(DropTargetDataLayerInstance->GetDataLayerShortName()), Reason);
606     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
610 Если (!bMoveOperation)
612   Если (GetSelectedDataLayers(SceneOutliner).Num() > 1)
614     Если (SceneOutliner->GetTree().IsItemSelected(const_cast<ISceneOutlinerTreeItem&>(DropTarget).AsShared()))
616       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, LOCTEXT("AssignToDataLayers", "Assign to Selected Data Layers"))
620 Объявляет — const FText Text = FText::Format(LOCTEXT("MoveOrAssignToDataLayer", "{0} to Data Layer \"{1}\""), bMoveOperation ? FText::FromString(TEXT("Move")) : FText::FromString(TEXT("Assign")), FText::FromString(DropTargetDataLayerInstance->GetDataLayerShortName()));
621 Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, Text)
```

<a id="sym-1024308"></a>

## FDataLayerMode::ValidateDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 624 · function

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 624–749

```
626 Объявляет — TArray<AActor*> PayloadActors = GetActorsFromOperation(Payload.SourceOperation);
627 Если (!PayloadActors.IsEmpty())
629   Объявляет — const FDataLayerTreeItem* DataLayerItem = DropTarget.CastTo<FDataLayerTreeItem>();
630   Если (UDataLayerInstance* TargetDataLayerInstance = DataLayerItem ? DataLayerItem->GetDataLayer() : nullptr)
632     Объявляет — const bool bIsPrivateDataLayer = TargetDataLayerInstance->GetAsset() && TargetDataLayerInstance->GetAsset()->IsPrivate();
633     Объявляет — const AWorldDataLayers* OuterWorldDataLayers = TargetDataLayerInstance->GetDirectOuterWorldDataLayers();
635     Перебор — for (AActor* Actor : PayloadActors)
637       Если (!Actor->IsUserManaged() || !DataLayerEditorSubsystem->IsActorValidForDataLayerInstances(Actor, { TargetDataLayerInstance }))
639         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("ActorCantBeAssignedToDataLayer", "Can't assign actors to Data Layer"))
641       Иначе
641         Если (bIsPrivateDataLayer && (Actor->GetLevel()->GetWorldDataLayers() != OuterWorldDataLayers))
643           Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("ActorCantBeAssignedToPrivateDataLayerOfOtherWorldDataLayers", "Can't assign actors to Private Data Layer of another WorldDataLayers actor"))
648   Возвращает ValidateActorDrop(DropTarget, PayloadActors)
652 Если (!GetDataLayerActorPairsFromOperation(Payload.SourceOperation).IsEmpty())
654   Возвращает ValidateActorDrop(DropTarget, PayloadActors, true)
659 Объявляет — TArray<const UDataLayerAsset*> DataLayerAssets = GetDataLayerAssetsFromOperation(Payload.SourceOperation);
660 Если (!DataLayerAssets.IsEmpty())
662   Возвращает ValidateDataLayerAssetDrop(DropTarget, DataLayerAssets)
667 Объявляет — TArray<UDataLayerInstance*> PayloadDataLayers = GetDataLayerInstancesFromOperation(Payload.SourceOperation);
668 Если (!PayloadDataLayers.IsEmpty())
671   Объявляет — AWorldDataLayers* PayloadWorldDatalayers = nullptr;
672   Перебор — for (UDataLayerInstance* DataLayerInstance : PayloadDataLayers)
674     Если (!PayloadWorldDatalayers)
676       Записывает в PayloadWorldDatalayers значение DataLayerInstance->GetDirectOuterWorldDataLayers()
678     Иначе
678       Если (PayloadWorldDatalayers != DataLayerInstance->GetDirectOuterWorldDataLayers())
680         Записывает в PayloadWorldDatalayers значение nullptr
681         Выходит из ближайшего цикла или switch — break;
684   Если (!PayloadWorldDatalayers)
686     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantMoveMultipleDataLayersComingFromDifferentWorldDataLayers", "Can't move multiple Data Layers coming from different WorldDataLayers"))
690   Объявляет — AWorldDataLayers* DropTargetWorldDataLayers = GetWorldDataLayersFromTreeItem(DropTarget);
691   Если (DropTargetWorldDataLayers && (PayloadWorldDatalayers != DropTargetWorldDataLayers))
693     Объявляет — TSet<const UDataLayerAsset*> DataLayerAssets;
694     Перебор — for (UDataLayerInstance* DataLayerInstance : PayloadDataLayers)
696       Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
698         Если (const UDataLayerAsset* DataLayerAsset = DataLayerInstanceWithAsset->GetAsset())
700           Вызывает DataLayerAssets.Add(DataLayerAsset)
704     Если (!DataLayerAssets.IsEmpty())
706       Объявляет — const bool bIsMovingDataLayerInstances = true;
707       Возвращает ValidateDataLayerAssetDrop(DropTarget, DataLayerAssets.Array(), bIsMovingDataLayerInstances)
709     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("NoValidDataLayersToMove", "No valid Data Layer to move"))
712   Объявляет — const UDataLayerInstance* ParentDataLayerInstance = GetDataLayerInstanceFromTreeItem(DropTarget);
713   Перебор — for (UDataLayerInstance* DataLayerInstance : PayloadDataLayers)
716     Объявляет — FText Reason;
717     Если (DataLayerInstance->IsReadOnly(&Reason))
719       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("CantMoveReadOnlyDataLayer", "Can't move Data Layer : {0}"), Reason))
723     Если (ParentDataLayerInstance != nullptr)
725       Объявляет — FText Reason;
726       Если (!DataLayerInstance->CanBeChildOf(ParentDataLayerInstance, &Reason))
728         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Reason)
731       Если (ParentDataLayerInstance->IsReadOnly(&Reason))
733         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("CantMoveDataLayerToLockedDataLayer", "Can't move to Data Layer : {0}"), Reason))
738   Если (ParentDataLayerInstance)
740     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, FText::Format(LOCTEXT("MoveDataLayerToDataLayer", "Move to Data Layer \"{0}\""), FText::FromString(ParentDataLayerInstance->GetDataLayerShortName())))
742   Иначе
744     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, LOCTEXT("MoveDataLayerToRoot", "Move to root"))
748 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-1024309"></a>

## FDataLayerMode::GetDataLayerInstanceFromTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 751 · function

```
UDataLayerInstance * FDataLayerMode::GetDataLayerInstanceFromTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

AST · строки 751–757

```
753 Объявляет — const FDataLayerActorTreeItem* DataLayerActorTargetItem = TreeItem.CastTo<FDataLayerActorTreeItem>();
754 Объявляет — const FDataLayerTreeItem* DataLayerTargetItem = TreeItem.CastTo<FDataLayerTreeItem>();
755 Объявляет — UDataLayerInstance* DataLayerTarget = DataLayerTargetItem ? DataLayerTargetItem->GetDataLayer() : (DataLayerActorTargetItem ? DataLayerActorTargetItem->GetDataLayer() : nullptr);
756 Возвращает DataLayerTarget
```

<a id="sym-1024310"></a>

## FDataLayerMode::GetWorldDataLayersFromTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 759 · function

```
AWorldDataLayers * FDataLayerMode::GetWorldDataLayersFromTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

AST · строки 759–783

```
761 Объявляет — AWorldDataLayers* WorldDataLayers = GetOwningWorldAWorldDataLayers();
763 Если (const FWorldDataLayersTreeItem* WorldDataLayerTreeItem = TreeItem.CastTo<FWorldDataLayersTreeItem>())
765   Записывает в WorldDataLayers значение WorldDataLayerTreeItem->GetWorldDataLayers()
767 Иначе
767   Если (const FFolderTreeItem* FolderTreeItem = TreeItem.CastTo<FFolderTreeItem>())
769     Если (const UObject* RootObject = FolderTreeItem->GetFolder().GetRootObjectPtr())
771       Если (AWorldDataLayers* RootObjectWorldDataLayers = RootObject->GetWorld() ? RootObject->GetWorld()->GetWorldDataLayers() : nullptr)
773         Записывает в WorldDataLayers значение RootObjectWorldDataLayers
777   Иначе
777     Если (const UDataLayerInstance* DataLayerTarget = GetDataLayerInstanceFromTreeItem(TreeItem))
779       Записывает в WorldDataLayers значение DataLayerTarget->GetDirectOuterWorldDataLayers()
782 Возвращает WorldDataLayers
```

<a id="sym-1024311"></a>

## FDataLayerMode::CanReferenceDataLayerAssets

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 785 · function

```
bool FDataLayerMode::CanReferenceDataLayerAssets(const AWorldDataLayers * InWorldDataLayers,const TArray<const UDataLayerAsset * > & InReferencedDataLayerAssets,FText * OutFailureReason) const
```

AST · строки 785–796

```
787 Объявляет — const AWorldDataLayers* ReferencingWorldDataLayers = InWorldDataLayers ? InWorldDataLayers : GetOwningWorldAWorldDataLayers();
788 Перебор — for (const UDataLayerAsset* DataLayerAsset : InReferencedDataLayerAssets)
790   Если (!ReferencingWorldDataLayers->CanReferenceDataLayerAsset(DataLayerAsset, OutFailureReason))
792     Возвращает false
795 Возвращает true
```

<a id="sym-1024312"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 798 · function

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateDataLayerAssetDrop(const ISceneOutlinerTreeItem & DropTarget,const TArray<const UDataLayerAsset * > & DataLayerAssetsToDrop,bool bIsMovingDataLayerInstances) const
```

AST · строки 798–886

```
800 Вызывает check(!DataLayerAssetsToDrop.IsEmpty())
801 Объявляет — const FString CreateOrMoveString(bIsMovingDataLayerInstances ? "move" : "create");
803 Объявляет — const AWorldDataLayers* DropTargetWorldDataLayers = GetWorldDataLayersFromTreeItem(DropTarget);
804 Объявляет — const UDataLayerInstance* DropTargetDataLayerInstance = GetDataLayerInstanceFromTreeItem(DropTarget);
805 Объявляет — const UDataLayerInstanceWithAsset* DropTargetDataLayerWithAsset = DropTargetDataLayerInstance ? Cast<UDataLayerInstanceWithAsset>(DropTargetDataLayerInstance) : nullptr;
806 Если (!DropTarget.CanInteract() || (DropTargetDataLayerWithAsset && DropTargetDataLayerWithAsset->IsReadOnly()))
808   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("DropTargetIsReadOnly", "\"{0}\" is read only."), FText::FromString(DropTarget.GetDisplayString())))
812 Объявляет — UWorld* OuterWorld = DropTargetWorldDataLayers->GetTypedOuter<UWorld>();
813 Объявляет — const AWorldDataLayers* OuterWorldDataLayers = OuterWorld->GetWorldDataLayers();
814 Объявляет — const TArray<const UDataLayerInstance*> ExistingDataLayerInstances = OuterWorldDataLayers->GetDataLayerInstances(DataLayerAssetsToDrop);
815 Если (!ExistingDataLayerInstances.IsEmpty())
817   Объявляет — TArray<FString> ExistingAssestNames;
818   Вызывает Algo::Transform(ExistingDataLayerInstances, ExistingAssestNames, [](const UDataLayerInstance* DataLayerInstance) { return Cast<UDataLayerInstanceWithAsset>(DataLayerInstance)->GetAsset()->GetName(); })
819   Объявляет — FString ExistingAssetNamesString = FString::Join(ExistingAssestNames, TEXT(","));
820   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("CantCreateDataLayerInstanceSameAsset", "Cannot create Data Layer Instance(s), there are already Data Layer Instance(s) for \"{0}\"."), FText::FromString(ExistingAssetNamesString)))
823 Если (Algo::AnyOf(DataLayerAssetsToDrop, [](const UDataLayerAsset* DataLayerAsset) { return DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>(); }))
826   Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(OuterWorld);
827   Если (!ExternalDataLayerManager)
829     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, LOCTEXT("CantCreateDataLayerInstanceWithExternalDataLayerAssetNotSupported", "Cannot create External Data Layer Instance : Partitioned world doesn't support External Data Layers."))
831   Если (!GetDefault<UEditorExperimentalSettings>()->bEnableWorldPartitionExternalDataLayers)
833     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, LOCTEXT("CantCreateExternalDataLayerInstanceExperimentalFlagDisabled", "Cannot create External Data Layer Instance : Experimental flag 'Enable World Partition External Data Layers' is disabled."))
835   Объявляет — FText InjectionFailureReason;
836   Если (Algo::AnyOf(DataLayerAssetsToDrop, [ExternalDataLayerManager, &InjectionFailureReason](const UDataLayerAsset* DataLayerAsset) { return DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>() && !ExternalDataLayerManager->CanInjectExternalDataLayerAsset(Cast<UExternalDataLayerAsset>(DataLayerAsset), &InjectionFailureReason); }))
838     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("CantCreateDataLayerInstanceWithExternalDataLayerAsset", "Cannot create External Data Layer Instance : {0}"), InjectionFailureReason))
841   Если (DropTarget.IsA<FDataLayerTreeItem>() || DropTarget.IsA<FDataLayerActorTreeItem>())
843     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("CantCreateDataLayerInstanceUnderItem", "Cannot create External Data Layer Instance under {0}"), FText::FromString(DropTarget.GetDisplayString())))
848 Если (Algo::AllOf(DataLayerAssetsToDrop, [](const UDataLayerAsset* DataLayerAsset) { return DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>(); }))
851   Если (DropTargetWorldDataLayers == GetOwningWorldAWorldDataLayers())
853     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, LOCTEXT("CreateAllExternalDataLayerFromAssetDrop", "Create External Data Layer Instances"))
858 Объявляет — FText FailureReason;
859 Если (!CanReferenceDataLayerAssets(DropTargetWorldDataLayers, DataLayerAssetsToDrop, &FailureReason))
861   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("CantCreateOrMoveDataLayerInstancePassFilterFailed", "Cannot {0} Data Layer Instance: {1}"), FText::FromString(CreateOrMoveString), FailureReason))
865 Если (DropTargetDataLayerWithAsset)
867   Объявляет — EDataLayerType ParentType = DropTargetDataLayerWithAsset->GetType();
868   Перебор — for (const UDataLayerAsset* DataLayerAssetToDrop : DataLayerAssetsToDrop)
870     Объявляет — FText Reason;
871     Если (!FDataLayerUtils::AreDataLayerTypesCompatible(ParentType, DataLayerAssetToDrop->GetType(), DropTargetDataLayerWithAsset->IsA<UExternalDataLayerInstance>(), &Reason))
873       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FText::Format(LOCTEXT("CantCreateOrMoveDataLayerInstanceIncompatibleChildType", "Cannot {0} Data Layer Instance: {1}"), FText::FromString(CreateOrMoveString), Reason))
878 Если (DropTarget.CastTo<FDataLayerTreeItem>() || DropTarget.CastTo<FWorldDataLayersTreeItem>())
880   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, FText::Format(LOCTEXT("CreateAllDataLayerFromAssetDropOnPart", "Create Data Layer Instances under \"{0}\""), FText::FromString(DropTarget.GetDisplayString())))
882 Иначе
884   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Compatible, LOCTEXT("CreateAllDataLayerFromAssetDrop", "Create Data Layer Instances"))
```

<a id="sym-1024313"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 818 · function

```
FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650c02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 818–818

```
818 Захват лямбды — []
818 Возвращает Cast<UDataLayerInstanceWithAsset>(DataLayerInstance)->GetAsset()->GetName()
```

<a id="sym-1024314"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 823 · function

```
FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650d02(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 823–823

```
823 Захват лямбды — []
823 Возвращает DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>()
```

<a id="sym-1024315"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 836 · function

```
FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650e02(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [ExternalDataLayerManager, &InjectionFailureReason]
836 Возвращает DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>() && !ExternalDataLayerManager->CanInjectExternalDataLayerAsset(Cast<UExternalDataLayerAsset>(DataLayerAsset), &InjectionFailureReason)
```

<a id="sym-1024316"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 848 · function

```
FDataLayerMode::ValidateDataLayerAssetDrop::__anon7d899d650f02(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 848–848

```
848 Захват лямбды — []
848 Возвращает DataLayerAsset && DataLayerAsset->IsA<UExternalDataLayerAsset>()
```

<a id="sym-1024317"></a>

## FDataLayerMode::GetDataLayerInstancesFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 888 · function

```
TArray<UDataLayerInstance * > FDataLayerMode::GetDataLayerInstancesFromOperation(const FDragDropOperation & Operation,bool bOnlyFindFirst) const
```

AST · строки 888–918

```
890 Объявляет — TArray<UDataLayerInstance*> OutDataLayerInstances;
892 Объявляет — auto GetDataLayers = [this, &OutDataLayerInstances](const FDataLayerDragDropOp& DataLayerOp) { for (const TWeakObjectPtr<UDataLayerInstance>& DragDropInfo : DataLayerOp.DataLayerInstances) { if (UDataLayerInstance* DataLayerInstance = DragDropInfo.Get()) { OutDataLayerInstances.AddUnique(DataLayerInstance); } } };
903 Если (Operation.IsOfType<FCompositeDragDropOp>())
905   Объявляет — const FCompositeDragDropOp& CompositeDragDropOp = StaticCast<const FCompositeDragDropOp&>(Operation);
906   Если (TSharedPtr<const FDataLayerDragDropOp> DataLayerDragDropOp = CompositeDragDropOp.GetSubOp<FDataLayerDragDropOp>())
908     Вызывает GetDataLayers(*DataLayerDragDropOp)
911 Иначе
911   Если (Operation.IsOfType<FDataLayerDragDropOp>())
913     Объявляет — const FDataLayerDragDropOp& DataLayerDragDropOp = StaticCast<const FDataLayerDragDropOp&>(Operation);
914     Вызывает GetDataLayers(DataLayerDragDropOp)
917 Возвращает OutDataLayerInstances
```

<a id="sym-1024318"></a>

## FDataLayerMode::GetDataLayerInstancesFromOperation::__anon7d899d651002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 893 · function

```
FDataLayerMode::GetDataLayerInstancesFromOperation::__anon7d899d651002(const FDataLayerDragDropOp& DataLayerOp)
```

Лямбда AST · строки 893–901

```
892 Захват лямбды — [this, &OutDataLayerInstances]
894 Перебор — for (const TWeakObjectPtr<UDataLayerInstance>& DragDropInfo : DataLayerOp.DataLayerInstances)
896   Если (UDataLayerInstance* DataLayerInstance = DragDropInfo.Get())
898     Вызывает OutDataLayerInstances.AddUnique(DataLayerInstance)
```

<a id="sym-1024319"></a>

## FDataLayerMode::GetDataLayerAssetsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 920 · function

```
TArray<const UDataLayerAsset * > FDataLayerMode::GetDataLayerAssetsFromOperation(const FDragDropOperation & InDragDrop,bool bOnlyFindFirst) const
```

AST · строки 920–937

```
922 Объявляет — TArray<const UDataLayerAsset*> OutDataLayerAssets;
924 Объявляет — TArray<FAssetData> AssetDatas = AssetUtil::ExtractAssetDataFromDrag(InDragDrop.AsShared());
925 Перебор — for (const FAssetData& AssetData : AssetDatas)
927   Если (AssetData.GetClass()->IsChildOf<UDataLayerAsset>())
929     Если (UObject* Asset = AssetData.GetAsset())
931       Вызывает OutDataLayerAssets.Add(StaticCast<UDataLayerAsset*>(Asset))
936 Возвращает OutDataLayerAssets
```

<a id="sym-1024320"></a>

## FDataLayerMode::GetDataLayerActorPairsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 939 · function

```
TArray<FDataLayerActorMoveElement> FDataLayerMode::GetDataLayerActorPairsFromOperation(const FDragDropOperation & Operation) const
```

AST · строки 939–950

```
941 Объявляет — TArray<FDataLayerActorMoveElement> Out;
943 Если (Operation.IsOfType<FDataLayerActorMoveOp>())
945   Объявляет — const FDataLayerActorMoveOp& DataLayerActorDragOp = StaticCast<const FDataLayerActorMoveOp&>(Operation);
946   Возвращает DataLayerActorDragOp.DataLayerActorMoveElements
949 Возвращает Out
```

<a id="sym-1024321"></a>

## FDataLayerMode::GetActorsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 952 · function

```
TArray<AActor * > FDataLayerMode::GetActorsFromOperation(const FDragDropOperation & Operation,bool bOnlyFindFirst) const
```

AST · строки 952–1023

```
954 Объявляет — TSet<AActor*> Actors;
956 Объявляет — auto GetActorsFromFolderOperation = [&Actors, bOnlyFindFirst](const FFolderDragDropOp& FolderOp) { if (bOnlyFindFirst && Actors.Num()) { return; } if (UWorld* World = FolderOp.World.Get()) { TArray<TWeakObjectPtr<AActor>> ActorsToDrop; FActorFolders::GetWeakActorsFromFolders(*World, FolderOp.Folders, ActorsToDrop, FolderOp.RootObject); for (const auto& Actor : ActorsToDrop) { if (AActor* ActorPtr = Actor.Get()) { Actors.Add(ActorPtr); if (bOnlyFindFirst) { break; } } } } };
981 Объявляет — auto GetActorsFromActorOperation = [&Actors, bOnlyFindFirst](const FActorDragDropOp& ActorOp) { if (bOnlyFindFirst && Actors.Num()) { return; } for (const auto& Actor : ActorOp.Actors) { if (AActor* ActorPtr = Actor.Get()) { Actors.Add(ActorPtr); if (bOnlyFindFirst) { break; } } } };
1000 Если (Operation.IsOfType<FActorDragDropOp>())
1002   Объявляет — const FActorDragDropOp& ActorDragOp = StaticCast<const FActorDragDropOp&>(Operation);
1003   Вызывает GetActorsFromActorOperation(ActorDragOp)
1005 Если (Operation.IsOfType<FFolderDragDropOp>())
1007   Объявляет — const FFolderDragDropOp& FolderDragOp = StaticCast<const FFolderDragDropOp&>(Operation);
1008   Вызывает GetActorsFromFolderOperation(FolderDragOp)
1010 Если (Operation.IsOfType<FCompositeDragDropOp>())
1012   Объявляет — const FCompositeDragDropOp& CompositeDragOp = StaticCast<const FCompositeDragDropOp&>(Operation);
1013   Если (TSharedPtr<const FActorDragDropOp> ActorSubOp = CompositeDragOp.GetSubOp<FActorDragDropOp>())
1015     Вызывает GetActorsFromActorOperation(*ActorSubOp)
1017   Если (TSharedPtr<const FFolderDragDropOp> FolderSubOp = CompositeDragOp.GetSubOp<FFolderDragDropOp>())
1019     Вызывает GetActorsFromFolderOperation(*FolderSubOp)
1022 Возвращает Actors.Array()
```

<a id="sym-1024322"></a>

## FDataLayerMode::GetActorsFromOperation::__anon7d899d651102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 957 · function

```
FDataLayerMode::GetActorsFromOperation::__anon7d899d651102(const FFolderDragDropOp& FolderOp)
```

Лямбда AST · строки 957–979

```
956 Захват лямбды — [&Actors, bOnlyFindFirst]
958 Если (bOnlyFindFirst && Actors.Num())
960   Завершает вызов без значения
963 Если (UWorld* World = FolderOp.World.Get())
965   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToDrop;
966   Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderOp.Folders, ActorsToDrop, FolderOp.RootObject)
967   Перебор — for (const auto& Actor : ActorsToDrop)
969     Если (AActor* ActorPtr = Actor.Get())
971       Вызывает Actors.Add(ActorPtr)
972       Если (bOnlyFindFirst)
974         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1024323"></a>

## FDataLayerMode::GetActorsFromOperation::__anon7d899d651202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 982 · function

```
FDataLayerMode::GetActorsFromOperation::__anon7d899d651202(const FActorDragDropOp& ActorOp)
```

Лямбда AST · строки 982–998

```
981 Захват лямбды — [&Actors, bOnlyFindFirst]
983 Если (bOnlyFindFirst && Actors.Num())
985   Завершает вызов без значения
987 Перебор — for (const auto& Actor : ActorOp.Actors)
989   Если (AActor* ActorPtr = Actor.Get())
991     Вызывает Actors.Add(ActorPtr)
992     Если (bOnlyFindFirst)
994       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1024324"></a>

## FDataLayerMode::OnDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1025 · function

```
void FDataLayerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 1025–1104

```
1027 Объявляет — UDataLayerInstance* TargetDataLayerInstance = GetDataLayerInstanceFromTreeItem(DropTarget);
1029 Объявляет — TArray<AActor*> ActorsToAdd = GetActorsFromOperation(Payload.SourceOperation);
1030 Если (!ActorsToAdd.IsEmpty())
1032   Если (SceneOutliner->GetTree().IsItemSelected(const_cast<ISceneOutlinerTreeItem&>(DropTarget).AsShared()))
1034     Объявляет — TArray<UDataLayerInstance*> AllSelectedDataLayers = GetSelectedDataLayers(SceneOutliner);
1035     Если (AllSelectedDataLayers.Num() > 1)
1037       Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerOutlinerAddActorsToDataLayers", "Add Actors to Data Layers"));
1038       Вызывает DataLayerEditorSubsystem->AddActorsToDataLayers(ActorsToAdd, AllSelectedDataLayers)
1039       Завершает вызов без значения
1043   Если (TargetDataLayerInstance)
1045     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerOutlinerAddActorsToDataLayer", "Add Actors to Data Layer"));
1046     Вызывает DataLayerEditorSubsystem->AddActorsToDataLayer(ActorsToAdd, TargetDataLayerInstance)
1049   Завершает вызов без значения
1052 Если (Payload.SourceOperation.IsOfType<FDataLayerActorMoveOp>())
1054   Объявляет — TArray<FDataLayerActorMoveElement> ActorsToMove = GetDataLayerActorPairsFromOperation(Payload.SourceOperation);
1055   Если (!ActorsToMove.IsEmpty() && TargetDataLayerInstance)
1057     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerOutlinerMoveActorsToDataLayer", "Move Actors to Data Layer"));
1058     Перебор — for (const auto& DataLayerActorPair : ActorsToMove)
1060       Если (AActor* ActorPtr = DataLayerActorPair.Key.Get())
1062         Вызывает DataLayerEditorSubsystem->AddActorToDataLayer(ActorPtr, TargetDataLayerInstance)
1063         Вызывает DataLayerEditorSubsystem->RemoveActorFromDataLayer(ActorPtr, DataLayerActorPair.Value.Get())
1068   Завершает вызов без значения
1072 Объявляет — TArray<const UDataLayerAsset*> DataLayerAssetToDrop = GetDataLayerAssetsFromOperation(Payload.SourceOperation);
1073 Если (!DataLayerAssetToDrop.IsEmpty())
1075   Вызывает OnDataLayerAssetDropped(DataLayerAssetToDrop, DropTarget)
1076   Завершает вызов без значения
1080 Объявляет — TArray<UDataLayerInstance*> DataLayerInstances = GetDataLayerInstancesFromOperation(Payload.SourceOperation);
1083 Объявляет — AWorldDataLayers* DropTargetWorldDataLayers = GetWorldDataLayersFromTreeItem(DropTarget);
1084 Объявляет — AWorldDataLayers* PayloadWorldDatalayers = DataLayerInstances.Num() ? DataLayerInstances[0]->GetDirectOuterWorldDataLayers() : nullptr;
1085 Если (DropTargetWorldDataLayers && (PayloadWorldDatalayers != DropTargetWorldDataLayers))
1087   Объявляет — TSet<const UDataLayerAsset*> DataLayerAssets;
1088   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1090     Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
1092       Вызывает DataLayerAssets.Add(DataLayerInstanceWithAsset->GetAsset())
1095   Если (!DataLayerAssets.IsEmpty())
1097     Вызывает OnDataLayerAssetDropped(DataLayerAssets.Array(), DropTarget)
1098     Завершает вызов без значения
1103 Вызывает SetParentDataLayer(DataLayerInstances, TargetDataLayerInstance)
```

<a id="sym-1024325"></a>

## FDataLayerMode::OnDataLayerAssetDropped

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1106 · function

```
void FDataLayerMode::OnDataLayerAssetDropped(const TArray<const UDataLayerAsset * > & DroppedDataLayerAsset,ISceneOutlinerTreeItem & DropTarget) const
```

AST · строки 1106–1123

```
1108 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerOutlinerCreateDataLayerInstanceFromAssetDrop", "Create Data Layer Instance from Data Layer Asset Drop"));
1110 Перебор — for (const UDataLayerAsset* DataLayerAsset : DroppedDataLayerAsset)
1112   Объявляет — FDataLayerCreationParameters Params;
1113   Записывает в Params.DataLayerAsset значение const_cast<UDataLayerAsset*>(DataLayerAsset)
1114   Записывает в Params.WorldDataLayers значение GetWorldDataLayersFromTreeItem(DropTarget)
1115   Если (UDataLayerInstance* DataLayerInstance = DataLayerEditorSubsystem->CreateDataLayerInstance(Params))
1117     Если (UDataLayerInstance* ParentDataLayerInstance = GetDataLayerInstanceFromTreeItem(DropTarget))
1119       Вызывает DataLayerEditorSubsystem->SetParentDataLayer(DataLayerInstance, ParentDataLayerInstance)
```

<a id="sym-1024326"></a>

## FDataLayerMode::OnDragOverItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1125 · function

```
FReply FDataLayerMode::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

AST · строки 1125–1144

```
1127 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = Event.GetOperation();
1129 Если (!DragOperation.IsValid())
1131   Возвращает FReply::Handled()
1134 Если (DragOperation->IsOfType<FDataLayerActorMoveOp>())
1136   Вызывает DragOperation->SetCursorOverride(EMouseCursor::GrabHandClosed)
1138 Иначе
1138   Если (DragOperation->IsOfType<FActorDragDropOp>())
1140     Вызывает DragOperation->SetCursorOverride(EMouseCursor::Default)
1143 Возвращает FReply::Handled()
```

<a id="sym-1024327"></a>

## FDataLayerMode::SetParentDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1146 · function

```
void FDataLayerMode::SetParentDataLayer(const TArray<UDataLayerInstance * > DataLayerInstances,UDataLayerInstance * ParentDataLayer) const
```

AST · строки 1146–1166

```
1148 Если (!DataLayerInstances.IsEmpty())
1150   Объявляет — TArray<UDataLayerInstance*> ValidDataLayers;
1151   Вызывает ValidDataLayers.Reserve(DataLayerInstances.Num())
1152   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1154     Если (DataLayerInstance->CanBeChildOf(ParentDataLayer))
1156       Вызывает ValidDataLayers.Add(DataLayerInstance)
1160   Если (!ValidDataLayers.IsEmpty())
1162     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerOutlinerChangeDataLayersParent", "Change Data Layers Parent"));
1163     Вызывает DataLayerEditorSubsystem->SetParentDataLayerForDataLayers(ValidDataLayers, ParentDataLayer)
```

<a id="sym-1024328"></a>

## FWeakDataLayerActorSelector::operator ()

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1170 · function

```
bool FWeakDataLayerActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

AST · строки 1170–1184

```
1172 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
1174   Если (FDataLayerActorTreeItem* TypedItem = ItemPtr->CastTo<FDataLayerActorTreeItem>())
1176     Если (TypedItem->IsValid())
1178       Записывает в DataOut значение TypedItem->Actor
1179       Возвращает true
1183 Возвращает false
```

<a id="sym-1024329"></a>

## FDataLayerActorPairSelector::operator ()

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1189 · function

```
bool FDataLayerActorPairSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FDataLayerActorMoveElement & DataOut) const
```

AST · строки 1189–1203

```
1191 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
1193   Если (FDataLayerActorTreeItem* TypedItem = ItemPtr->CastTo<FDataLayerActorTreeItem>())
1195     Если (TypedItem->IsValid())
1197       Записывает в DataOut значение FDataLayerActorMoveElement(TypedItem->Actor.Get(), TypedItem->GetDataLayer())
1198       Возвращает true
1202 Возвращает false
```

<a id="sym-1024330"></a>

## FWeakDataLayerSelector::operator ()

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1209 · function

```
bool FWeakDataLayerSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<UDataLayerInstance> & DataOut) const
```

AST · строки 1209–1223

```
1211 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
1213   Если (FDataLayerTreeItem* TypedItem = ItemPtr->CastTo<FDataLayerTreeItem>())
1215     Если (TypedItem->IsValid())
1217       Записывает в DataOut значение TypedItem->GetDataLayer()
1218       Возвращает true
1222 Возвращает false
```

<a id="sym-1024331"></a>

## FDataLayerMode::CreateDragDropOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1226 · function

```
TSharedPtr<FDragDropOperation> FDataLayerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 1226–1296

```
1228 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(InTreeItems);
1230 Если (DraggedObjects.Has<FDataLayerTreeItem>())
1232   Объявляет — TArray<TWeakObjectPtr<UDataLayerInstance>> DataLayerInstances = DraggedObjects.GetData<TWeakObjectPtr<UDataLayerInstance>>(FWeakDataLayerSelector());
1233   Если (DataLayerInstances.FindByPredicate([&](const TWeakObjectPtr<UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->IsReadOnly(); }))
1235     Возвращает TSharedPtr<FDragDropOperation>()
1239 Объявляет — auto GetDataLayerOperation = [&DraggedObjects]() { TSharedPtr<FDataLayerDragDropOp> DataLayerOperation = MakeShareable(new FDataLayerDragDropOp); TArray<TWeakObjectPtr<UDataLayerInstance>> DataLayers = DraggedObjects.GetData<TWeakObjectPtr<UDataLayerInstance>>(FWeakDataLayerSelector()); DataLayerOperation->Init(DataLayers); DataLayerOperation->Construct(); return DataLayerOperation; };
1248 Объявляет — auto GetActorOperation = [&DraggedObjects]() { TSharedPtr<FActorDragDropOp> ActorOperation = MakeShareable(new FActorDragDropOp); ActorOperation->Init(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(FWeakDataLayerActorSelector())); ActorOperation->Construct(); return ActorOperation; };
1256 Объявляет — auto GetActorDataLayerOperation = [&DraggedObjects]() { TSharedPtr<FDataLayerActorMoveOp> DataLayerActorOperation = MakeShareable(new FDataLayerActorMoveOp); DataLayerActorOperation->DataLayerActorMoveElements = DraggedObjects.GetData<FDataLayerActorMoveElement>(FDataLayerActorPairSelector()); DataLayerActorOperation->Construct(); return DataLayerActorOperation; };
1264 Если (DraggedObjects.Has<FDataLayerTreeItem>() && !DraggedObjects.Has<FDataLayerActorTreeItem>())
1266   Возвращает GetDataLayerOperation()
1268 Иначе
1268   Если (!DraggedObjects.Has<FDataLayerTreeItem>() && DraggedObjects.Has<FDataLayerActorTreeItem>())
1270     Если (MouseEvent.IsLeftAltDown())
1272       Возвращает GetActorDataLayerOperation()
1274     Иначе
1276       Возвращает GetActorOperation()
1279   Иначе
1281     Объявляет — TSharedPtr<FSceneOutlinerDragDropOp> OutlinerOp = MakeShareable(new FSceneOutlinerDragDropOp());
1283     Если (DraggedObjects.Has<FDataLayerActorTreeItem>())
1285       Вызывает OutlinerOp->AddSubOp(GetActorOperation())
1288     Если (DraggedObjects.Has<FDataLayerTreeItem>())
1290       Вызывает OutlinerOp->AddSubOp(GetDataLayerOperation())
1293     Вызывает OutlinerOp->Construct()
1294     Возвращает OutlinerOp
```

<a id="sym-1024332"></a>

## FDataLayerMode::CreateDragDropOperation::__anon7d899d651302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1233 · function

```
FDataLayerMode::CreateDragDropOperation::__anon7d899d651302(const TWeakObjectPtr<UDataLayerInstance>& DataLayerInstance)
```

Лямбда AST · строки 1233–1233

```
1233 Захват лямбды — [&]
1233 Возвращает DataLayerInstance.IsValid() && DataLayerInstance->IsReadOnly()
```

<a id="sym-1024333"></a>

## FDataLayerMode::CreateDragDropOperation::__anon7d899d651402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1240 · function

```
FDataLayerMode::CreateDragDropOperation::__anon7d899d651402()
```

Лямбда AST · строки 1240–1246

```
1239 Захват лямбды — [&DraggedObjects]
1241 Объявляет — TSharedPtr<FDataLayerDragDropOp> DataLayerOperation = MakeShareable(new FDataLayerDragDropOp);
1242 Объявляет — TArray<TWeakObjectPtr<UDataLayerInstance>> DataLayers = DraggedObjects.GetData<TWeakObjectPtr<UDataLayerInstance>>(FWeakDataLayerSelector());
1243 Вызывает DataLayerOperation->Init(DataLayers)
1244 Вызывает DataLayerOperation->Construct()
1245 Возвращает DataLayerOperation
```

<a id="sym-1024334"></a>

## FDataLayerMode::CreateDragDropOperation::__anon7d899d651502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1249 · function

```
FDataLayerMode::CreateDragDropOperation::__anon7d899d651502()
```

Лямбда AST · строки 1249–1254

```
1248 Захват лямбды — [&DraggedObjects]
1250 Объявляет — TSharedPtr<FActorDragDropOp> ActorOperation = MakeShareable(new FActorDragDropOp);
1251 Вызывает ActorOperation->Init(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(FWeakDataLayerActorSelector()))
1252 Вызывает ActorOperation->Construct()
1253 Возвращает ActorOperation
```

<a id="sym-1024335"></a>

## FDataLayerMode::CreateDragDropOperation::__anon7d899d651602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1257 · function

```
FDataLayerMode::CreateDragDropOperation::__anon7d899d651602()
```

Лямбда AST · строки 1257–1262

```
1256 Захват лямбды — [&DraggedObjects]
1258 Объявляет — TSharedPtr<FDataLayerActorMoveOp> DataLayerActorOperation = MakeShareable(new FDataLayerActorMoveOp);
1259 Записывает в DataLayerActorOperation->DataLayerActorMoveElements значение DraggedObjects.GetData<FDataLayerActorMoveElement>(FDataLayerActorPairSelector())
1260 Вызывает DataLayerActorOperation->Construct()
1261 Возвращает DataLayerActorOperation
```

<a id="sym-1024336"></a>

## FDataLayerMode::GetSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1301 · function

```
TArray<UDataLayerInstance * > FDataLayerMode::GetSelectedDataLayers(SSceneOutliner * InSceneOutliner) const
```

AST · строки 1301–1309

```
1303 Объявляет — FSceneOutlinerItemSelection ItemSelection(InSceneOutliner->GetSelection());
1304 Объявляет — TArray<FDataLayerTreeItem*> SelectedDataLayerItems;
1305 Вызывает ItemSelection.Get<FDataLayerTreeItem>(SelectedDataLayerItems)
1306 Объявляет — TArray<UDataLayerInstance*> ValidSelectedDataLayers;
1307 Вызывает Algo::TransformIf(SelectedDataLayerItems, ValidSelectedDataLayers, [](const auto Item) { return Item && Item->GetDataLayer(); }, [](const auto Item) { return Item->GetDataLayer(); })
1308 Возвращает MoveTemp(ValidSelectedDataLayers)
```

<a id="sym-1024337"></a>

## FDataLayerMode::GetSelectedDataLayers::__anon7d899d651702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1307 · function

```
FDataLayerMode::GetSelectedDataLayers::__anon7d899d651702(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024337)

<a id="sym-1024338"></a>

## FDataLayerMode::GetSelectedDataLayers::__anon7d899d651802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1307 · function

```
FDataLayerMode::GetSelectedDataLayers::__anon7d899d651802(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024338)

<a id="sym-1024339"></a>

## FDataLayerMode::CreateDataLayerPicker

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1311 · function

```
void FDataLayerMode::CreateDataLayerPicker(UToolMenu * InMenu,FOnDataLayerInstancePicked OnDataLayerInstancePicked,FOnShouldFilterDataLayerInstance OnShouldFilterDataLayerInstance=FOnShouldFilterDataLayerInstance (),bool bInShowRoot)
```

AST · строки 1311–1320

```
1313 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayers", LOCTEXT("DataLayers", "Data Layers"));
1314 Если (bInShowRoot)
1316   Вызывает Section.AddMenuEntry("Root", LOCTEXT("Root", "<Root>"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([=]() { OnDataLayerInstancePicked.ExecuteIfBound(nullptr); })))
1318 Объявляет — TSharedRef<SWidget> DataLayerPickerWidget = FDataLayerPickingMode::CreateDataLayerPickerWidget(OnDataLayerInstancePicked, OnShouldFilterDataLayerInstance);
1319 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DataLayerPickerWidget", DataLayerPickerWidget, FText::GetEmpty(), false))
```

<a id="sym-1024340"></a>

## FDataLayerMode::CreateDataLayerPicker::__anon7d899d651902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1316 · function

```
FDataLayerMode::CreateDataLayerPicker::__anon7d899d651902()
```

Лямбда AST · строки 1316–1316

```
1316 Захват лямбды — [=]
1316 Вызывает OnDataLayerInstancePicked.ExecuteIfBound(nullptr)
```

<a id="sym-1024341"></a>

## FDataLayerMode::GetOwningWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1322 · function

```
UWorld * FDataLayerMode::GetOwningWorld() const
```

AST · строки 1322–1326

```
1324 Объявляет — UWorld* World = RepresentingWorld.Get();
1325 Возвращает World ? World->PersistentLevel->GetWorld() : nullptr
```

<a id="sym-1024342"></a>

## FDataLayerMode::GetOwningWorldAWorldDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1328 · function

```
AWorldDataLayers * FDataLayerMode::GetOwningWorldAWorldDataLayers() const
```

AST · строки 1328–1332

```
1330 Объявляет — UWorld* OwningWorld = GetOwningWorld();
1331 Возвращает OwningWorld ? OwningWorld->GetWorldDataLayers() : nullptr
```

<a id="sym-1024343"></a>

## FDataLayerMode::FindInContentBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1334 · function

```
void FDataLayerMode::FindInContentBrowser()
```

AST · строки 1334–1354

```
1336 Если (SceneOutliner)
1338   Объявляет — TArray<UObject*> Objects;
1339   Перебор — for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : SelectedDataLayersSet)
1341     Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance.Get()))
1343       Если (const UDataLayerAsset* Asset = DataLayerInstanceWithAsset->GetAsset())
1345         Вызывает Objects.Add(const_cast<UDataLayerAsset*>(Asset))
1349   Если (!Objects.IsEmpty())
1351     Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1024344"></a>

## FDataLayerMode::CanFindInContentBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1356 · function

```
bool FDataLayerMode::CanFindInContentBrowser() const
```

AST · строки 1356–1369

```
1358 Перебор — for (const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : SelectedDataLayersSet)
1360   Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance.Get()))
1362     Если (const UDataLayerAsset* Asset = DataLayerInstanceWithAsset->GetAsset())
1364       Возвращает true
1368 Возвращает false
```

<a id="sym-1024345"></a>

## FDataLayerMode::RegisterContextMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1371 · function

```
void FDataLayerMode::RegisterContextMenu()
```

AST · строки 1371–1914

```
1373 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1375 Если (!ToolMenus->IsMenuRegistered(DefaultContextBaseMenuName))
1377   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(DefaultContextBaseMenuName);
1379   Вызывает Menu->AddDynamicSection("DataLayerDynamicSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>(); if (!Context || !Context->SceneOutliner.IsValid()) { return; } SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get(); FDataLayerMode* Mode = const_cast<FDataLayerMode*>(static_cast<const FDataLayerMode*>(SceneOutliner->GetMode())); check(Mode); TArray<UDataLayerInstance*> SelectedDataLayers = Mode->GetSelectedDataLayers(SceneOutliner); const bool bSelectedDataLayersContainsLocked = Algo::AnyOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsReadOnly(); }); const bool bSelectedDataLayersContainsExternalPackage = Algo::AnyOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsPackageExternal(); }); TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors); const bool bSelectedActorsAreAllUserManaged = Algo::AllOf(SelectedActors, [](const AActor* Actor) { return Actor->IsUserManaged(); }); static const FText SelectionContainsNonUserManagedActorsText = LOCTEXT("SelectionContainsUserManagedActors", "Selection Contains Non User Managed Actors"); bool bHasActorEditorContextDataLayers = false; TArray<const UDataLayerInstance*> AllDataLayers; if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(Mode->GetOwningWorld())) { DataLayerManager->ForEachDataLayerInstance([&AllDataLayers](UDataLayerInstance* DataLayerInstance) { AllDataLayers.Add(DataLayerInstance); return true; }); bHasActorEditorContextDataLayers = !DataLayerManager->GetActorEditorContextDataLayers().IsEmpty(); } { FToolMenuSection& Section = InMenu->AddSection("DataLayers", LOCTEXT("DataLayers", "Data Layers")); auto GetBestCandidateWorldDataLayersFromSelection = [](SSceneOutliner* SceneOutliner, FDataLayerMode* Mode) { FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection()); TArray<FWorldDataLayersTreeItem*> SelectedWorldDataLayersItems; Selection.Get<FWorldDataLayersTreeItem>(SelectedWorldDataLayersItems); TArray<AWorldDataLayers*> SelectedDataLayers; Algo::TransformIf(SelectedWorldDataLayersItems, SelectedDataLayers, [](const FWorldDataLayersTreeItem* Item) { return Item && Item->GetWorldDataLayers(); }, [](const FWorldDataLayersTreeItem* Item) { return Item->GetWorldDataLayers(); }); AWorldDataLayers* BestCandidate = (SelectedDataLayers.Num() == 1) ? SelectedDataLayers[0] : nullptr; if (!BestCandidate) { TSet<AWorldDataLayers*> OuterWorldDataLayers; Algo::TransformIf(Mode->SelectedDataLayersSet, OuterWorldDataLayers, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->GetDirectOuterWorldDataLayers(); }, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance->GetDirectOuterWorldDataLayers(); }); if (OuterWorldDataLayers.Num() == 1) { BestCandidate = *OuterWorldDataLayers.CreateConstIterator(); } } if (!BestCandidate) { TSet<AWorldDataLayers*> OuterWorldDataLayers; Algo::TransformIf(Mode->SelectedDataLayerActors, OuterWorldDataLayers, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key.IsValid() && DataLayerActor.Key->GetDirectOuterWorldDataLayers(); }, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key->GetDirectOuterWorldDataLayers(); }); if (OuterWorldDataLayers.Num() == 1) { BestCandidate = *OuterWorldDataLayers.CreateConstIterator(); } } if (!BestCandidate) { BestCandidate = Mode->GetOwningWorldAWorldDataLayers(); } return BestCandidate; }; auto CreateNewDataLayerInternal = [&GetBestCandidateWorldDataLayersFromSelection, SceneOutliner, Mode](const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false) -> UDataLayerInstance* { const FScopedTransaction Transaction(LOCTEXT("CreateNewDataLayer", "Create New Data Layer")); AWorldDataLayers* TargetWorldDataLayers = GetBestCandidateWorldDataLayersFromSelection(SceneOutliner, Mode); Mode->SelectedDataLayersSet.Empty(); Mode->SelectedDataLayerActors.Empty(); FDataLayerCreationParameters CreationParams; CreationParams.DataLayerAsset = const_cast<UDataLayerAsset*>(InDataLayerAsset); CreationParams.WorldDataLayers = TargetWorldDataLayers; CreationParams.bIsPrivate = bInIsPrivate; if (UDataLayerInstance* NewDataLayerInstance = UDataLayerEditorSubsystem::Get()->CreateDataLayerInstance(CreationParams)) { Mode->SelectedDataLayersSet.Add(NewDataLayerInstance); // Select it and open a rename when it gets refreshed SceneOutliner->OnItemAdded(NewDataLayerInstance, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename); return NewDataLayerInstance; } return nullptr; }; auto CreateNewDataLayer = [SceneOutliner, Mode, CreateNewDataLayerInternal](UDataLayerInstance* InParentDataLayer = nullptr, const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false) -> UDataLayerInstance* { return CreateNewDataLayerInternal(InDataLayerAsset, bInIsPrivate); }; auto CreateNewEmptyDataLayer = [SceneOutliner, Mode, CreateNewDataLayerInternal](bool bInIsPrivate = false) -> UDataLayerInstance* { return CreateNewDataLayerInternal(nullptr, bInIsPrivate); }; const AWorldDataLayers* OwningWorldAWorldDataLayers = Mode->GetOwningWorldAWorldDataLayers(); if (OwningWorldAWorldDataLayers) { const AWorldDataLayers* TargetWorldDataLayers = GetBestCandidateWorldDataLayersFromSelection(SceneOutliner, Mode); Section.AddSubMenu("CreateNewDataLayerWithAsset", LOCTEXT("CreateNewDataLayerWithAssetSubMenu", "Create New Data Layer With Asset"), LOCTEXT("CreateNewDataLayerWithAssetSubMenu_ToolTip", "Create New Data Layer With Asset"), FNewToolMenuDelegate::CreateLambda([Mode, CreateNewDataLayer, OwningWorldAWorldDataLayers, TargetWorldDataLayers](UToolMenu* InSubMenu) { const bool bAllowClear = false; const bool bAllowCopyPaste = false; const TArray<const UClass*> AllowedClasses = { UDataLayerAsset::StaticClass() }; const TArray<const UClass*> NewAssetDisallowedClasses = { UExternalDataLayerAsset::StaticClass() }; FToolMenuSection& Section = InSubMenu->AddSection("Data Layer Asset"); TSharedRef<SWidget> MenuWidget = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, bAllowCopyPaste, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses, NewAssetDisallowedClasses), FOnShouldFilterAsset::CreateLambda([Mode, OwningWorldAWorldDataLayers, TargetWorldDataLayers](const FAssetData& InAssetData) { const UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset()); const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset); // Filter all External Data Layer Assets except if the target WorldDataLayers is the main one if (ExternalDataLayerAsset && (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { return true; } // Skip asset filtering for External Data Layer asset if target WorldDataLayers is the main one if (!ExternalDataLayerAsset || (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { if (!Mode->CanReferenceDataLayerAssets(TargetWorldDataLayers, { DataLayerAsset })) { return true; } } // Filter already used Data Layers Assets and External Data Layer Assets that can't be added (those already added or not part of a registered GFD action) const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(Mode->GetOwningWorld()); const bool bCanInjectExternalDataLayerAsset = ExternalDataLayerAsset && ExternalDataLayerManager && ExternalDataLayerManager->CanInjectExternalDataLayerAsset(ExternalDataLayerAsset); return !DataLayerAsset || (ExternalDataLayerAsset && !bCanInjectExternalDataLayerAsset) || OwningWorldAWorldDataLayers->GetDataLayerInstance(DataLayerAsset); }), FOnAssetSelected::CreateLambda([CreateNewDataLayer](const FAssetData& InAssetData) { if (UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset())) { CreateNewDataLayer(nullptr, DataLayerAsset); } }), FSimpleDelegate::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); })); Section.AddEntry(FToolMenuEntry::InitWidget("PickDataLayerAsset", MenuWidget, FText::GetEmpty(), false)); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Import")); } else { Section.AddMenuEntry("CreateNewDataLayer", LOCTEXT("CreateNewDataLayer", "Create New Data Layer"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.AddCircle"), FUIAction(FExecuteAction::CreateLambda([CreateNewEmptyDataLayer]() { CreateNewEmptyDataLayer(); }))); } Section.AddMenuEntry("CreateNewDataLayerPrivate", LOCTEXT("CreateNewDataLayerPrivate", "Create New Private Data Layer"), LOCTEXT("CreateNewDataLayerPrivateToolTip", "Creates an Editor Only Data Layer that cannot be used by other Worlds."), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.AddCircle"), FUIAction(FExecuteAction::CreateLambda([CreateNewEmptyDataLayer]() { CreateNewEmptyDataLayer(true); } ))); bool bCanRename = false; if (SelectedDataLayers.Num() == 1) { FSceneOutlinerTreeItemPtr ItemToRename = SceneOutliner->GetSelection().SelectedItems[0].Pin(); if (ItemToRename.IsValid() && Mode->CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()) { bCanRename = true; } } Section.AddMenuEntry("RenameSelectedDataLayer", LOCTEXT("RenameSelectedDataLayer", "Rename Selected Data Layer"), (bCanRename) ? FText() : LOCTEXT("RenameSelectedDataLayerTooltip", "Only Private data layers can be renamed, as Asset data layers take their name from the asset. Also a single data layer can be renamed at a time"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateLambda([Mode, SelectedDataLayers, SceneOutliner]() { if (SelectedDataLayers.Num() == 1) { FSceneOutlinerTreeItemPtr ItemToRename = SceneOutliner->GetSelection().SelectedItems[0].Pin(); if (ItemToRename.IsValid() && Mode->CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()) { SceneOutliner->SetPendingRenameItem(ItemToRename); SceneOutliner->ScrollItemIntoView(ItemToRename); } } }), FCanExecuteAction::CreateLambda([bCanRename] { return bCanRename; }) ), EUserInterfaceActionType::Button, NAME_None, LOCTEXT("F2", "F2")); const bool bAllSelectedDataLayersCanBeRemoved = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanBeRemoved(); }); Section.AddMenuEntry("DeleteSelectedDataLayers", LOCTEXT("DeleteSelectedDataLayers", "Delete Selected Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateLambda([Mode, SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); Mode->DeleteDataLayers(SelectedDataLayers); }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bSelectedDataLayersContainsLocked, bAllSelectedDataLayersCanBeRemoved] { return !SelectedDataLayers.IsEmpty() && !bSelectedDataLayersContainsLocked && bAllSelectedDataLayersCanBeRemoved; }) ), EUserInterfaceActionType::Button, NAME_None, LOCTEXT("Delete", "Delete")); const bool bSelectedDataLayersSupportParenting = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return !DataLayerInstance->IsReadOnly() && DataLayerInstance->CanHaveParentDataLayerInstance(); }); if (!SelectedDataLayers.IsEmpty() && !bSelectedDataLayersContainsLocked && bSelectedDataLayersSupportParenting) { Section.AddSubMenu("MoveSelectedDataLayersTo", LOCTEXT("MoveSelectedDataLayersTo", "Move Selected Data Layer(s) To"), FText(), FNewToolMenuDelegate::CreateLambda([Mode, SelectedDataLayers](UToolMenu* InSubMenu) { const bool bShowRoot = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanBeChildOf(nullptr); }); CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode, SelectedDataLayers](UDataLayerInstance* TargetDataLayerInstance) { TArray<UDataLayerInstance*> DataLayerInstances; for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (DataLayerInstance->CanBeChildOf(TargetDataLayerInstance)) { DataLayerInstances.Add(DataLayerInstance); } } Mode->SetParentDataLayer(DataLayerInstances, TargetDataLayerInstance); }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode, SelectedDataLayers](const UDataLayerInstance* InCandidateDataLayerInstance) { for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (!DataLayerInstance->CanBeChildOf(InCandidateDataLayerInstance)) { // True means should filter return true; } } return false; }), bShowRoot); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Reimport")); } Section.AddMenuEntry("Copy Selected Data Layer Instances(s) File Path", LOCTEXT("CopySelectedDataLayerInstancessFilePath", "Copy Selected Data Layer Instance(s) File Path"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { TArray<const UObject*> Objects; Algo::Transform(SelectedDataLayers, Objects, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance; }); FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard(Objects); } }), FCanExecuteAction::CreateLambda([bSelectedDataLayersContainsExternalPackage] { return bSelectedDataLayersContainsExternalPackage; }) )); Section.AddSeparator("SectionsSeparator"); const bool bAllSelectedDataLayersCanAddActors = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanUserAddActors(); }); FText AddActorToolTip = bSelectedActorsAreAllUserManaged ? FText::GetEmpty() : SelectionContainsNonUserManagedActorsText; Section.AddMenuEntry("AddSelectedActorsToSelectedDataLayers", LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)"), AddActorToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.AddSelection"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)")); UDataLayerEditorSubsystem::Get()->AddSelectedActorsToDataLayers(SelectedDataLayers); } }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bAllSelectedDataLayersCanAddActors, bSelectedActorsAreAllUserManaged] { return !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanAddActors && bSelectedActorsAreAllUserManaged; }) )); if (!Mode->SelectedDataLayerActors.IsEmpty()) { Section.AddSubMenu("AddSelectedActorsTo", LOCTEXT("AddSelectedActorsTo", "Add Selected Actor(s) To"), FText(), FNewToolMenuDelegate::CreateLambda([Mode](UToolMenu* InSubMenu) { CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode](UDataLayerInstance* TargetDataLayer) { check(TargetDataLayer); TArray<AActor*> Actors; Algo::TransformIf(Mode->SelectedDataLayerActors, Actors, [](const FSelectedDataLayerActor& InActor) { return InActor.Value.Get(); }, [](const FSelectedDataLayerActor& InActor) { return const_cast<AActor*>(InActor.Value.Get()); }); if (!Actors.IsEmpty()) { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToDataLayer", "Add Selected Actors to Selected Data Layer")); UDataLayerEditorSubsystem::Get()->AddActorsToDataLayers(Actors, { TargetDataLayer }); } }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode](const UDataLayerInstance* InCandidateDataLayerInstance) { for (auto& [DataLayerInstance, SelectedActor] : Mode->SelectedDataLayerActors) { if (!InCandidateDataLayerInstance->CanAddActor(const_cast<AActor*>(SelectedActor.Get()))) { // True means should filter return true; } } return false; }) ); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.AddSelection")); } const bool bAllSelectedDataLayersCanRemoveActors = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanUserRemoveActors(); }); FText RemoveActorToolTip = bSelectedActorsAreAllUserManaged ? FText::GetEmpty() : SelectionContainsNonUserManagedActorsText; Section.AddMenuEntry("RemoveSelectedActorsFromSelectedDataLayers", LOCTEXT("RemoveSelectedActorsFromSelectedDataLayersMenu", "Remove Selected Actor(s) from Selected Data Layer(s)"), RemoveActorToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.RemoveSelection"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("RemoveSelectedActorsFromSelectedDataLayers_DataLayerMode", "Remove Selected Actors from Selected Data Layers")); UDataLayerEditorSubsystem::Get()->RemoveSelectedActorsFromDataLayers(SelectedDataLayers); } }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bAllSelectedDataLayersCanRemoveActors, bSelectedActorsAreAllUserManaged] { return !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanRemoveActors && bSelectedActorsAreAllUserManaged; }) )); Section.AddSeparator("SectionsSeparator"); } { FToolMenuSection& Section = InMenu->AddSection("DataLayerSelection", LOCTEXT("DataLayerSelection", "Selection")); Section.AddMenuEntry("SelectActorsInDataLayers", LOCTEXT("SelectActorsInDataLayers", "Select Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.SelectAll"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("SelectActorsInDataLayers", "Select Actor(s) in Data Layer(s)")); GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); Section.AddMenuEntry("AddActorsToSelection", LOCTEXT("AddActorsToSelection", "Add Actors in Data Layer(s) to Selection"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Merge"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("AppendActorsToSelection", "Append Actors in Data Layer to Selection")); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); Section.AddMenuEntry("DeselectActors", LOCTEXT("DeselectActors", "Deselect Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.XCircle"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("DeselectActors", "Deselect Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/false, /*bNotifySelectActors*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); } { FToolMenuSection& Section = InMenu->AddSection("DataLayerLoading", LOCTEXT("DataLayerLoading", "Loading")); Section.AddMenuEntry("ForceLoadActorsInDataLayers", LOCTEXT("ForceLoadActorsInDataLayers", "Force Load Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Pinned"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); const FScopedTransaction Transaction(LOCTEXT("ForceLoadActorsInDataLayers", "Force Load Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, true); }), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); Section.AddMenuEntry("ReleaseForceLoadActorsInDataLayers", LOCTEXT("ReleaseForceLoadActorsInDataLayers", "Release Force Load Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Unpinned"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); const FScopedTransaction Transaction(LOCTEXT("ReleaseForceLoadActorsInDataLayers", "Release Force Load Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, false); }), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); } { FToolMenuSection& Section = InMenu->AddSection("DataLayerExpansion", LOCTEXT("DataLayerExpansion", "Expansion")); Section.AddMenuEntry("CollapseAllDataLayers", LOCTEXT("CollapseAllDataLayers", "Collapse All Data Layers"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.ChevronUp"), FUIAction( FExecuteAction::CreateLambda([SceneOutliner,SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); SceneOutliner->CollapseAll(); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); Section.AddMenuEntry("ExpandAllDataLayers", LOCTEXT("ExpandAllDataLayers", "Expand All Data Layers"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.ChevronDown"), FUIAction( FExecuteAction::CreateLambda([SceneOutliner,SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); SceneOutliner->ExpandAll(); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) )); } { FToolMenuSection& Section = InMenu->AddSection("DataLayerActorEditorContext", LOCTEXT("DataLayerActorEditorContext", "Actor Editor Context")); Section.AddMenuEntry("MakeCurrentDataLayers", LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Check"), FUIAction( FExecuteAction::CreateLambda([Mode, SceneOutliner, SelectedDataLayers]() { const FScopedTransaction Transaction(LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)")); for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet) { if (DataLayerInstance.IsValid()) { UDataLayerEditorSubsystem::Get()->AddToActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get())); } } }), FCanExecuteAction::CreateLambda([Mode] { return Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->CanBeInActorEditorContext() && !DataLayerInstance->IsInActorEditorContext(); }); }) )); Section.AddMenuEntry("RemoveCurrentDataLayers", LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.X"), FUIAction( FExecuteAction::CreateLambda([Mode, SceneOutliner, SelectedDataLayers]() { const FScopedTransaction Transaction(LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)")); for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet) { if (DataLayerInstance.IsValid()) { UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get())); } } }), FCanExecuteAction::CreateLambda([Mode] { return Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DatalLayerInstance) { return DatalLayerInstance.IsValid() && DatalLayerInstance->CanBeInActorEditorContext() && DatalLayerInstance->IsInActorEditorContext(); }); }) )); Section.AddMenuEntry("ClearCurrentDataLayers", LOCTEXT("ClearCurrentDataLayers", "Clear Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([AllDataLayers]() { check(!AllDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("ClearCurrentDataLayers", "Clear Current Data Layer(s)")); for (const UDataLayerInstance* DataLayer : AllDataLayers) { UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayer)); } } }), FCanExecuteAction::CreateLambda([bHasActorEditorContextDataLayers] { return bHasActorEditorContextDataLayers; }) )); } { FToolMenuSection& Section = InMenu->AddSection("DataLayerVisibility", LOCTEXT("DataLayerVisibility", "Visibility")); Section.AddMenuEntry("MakeAllDataLayersVisible", LOCTEXT("MakeAllDataLayersVisible", "Make All Data Layers Visible"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Visible"), FUIAction( FExecuteAction::CreateLambda([AllDataLayers]() { check(!AllDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("MakeAllDataLayersVisible", "Make All Data Layers Visible")); UDataLayerEditorSubsystem::Get()->MakeAllDataLayersVisible(); } }), FCanExecuteAction::CreateLambda([AllDataLayers] { return !AllDataLayers.IsEmpty(); }) )); } FToolMenuSection& Section = InMenu->AddSection("AssetOptionsSection", LOCTEXT("AssetOptionsText", "Asset Options")); Section.AddMenuEntryWithCommandList(FGlobalEditorCommonCommands::Get().FindInContentBrowser, Mode->Commands); const UExternalDataLayerInstance* ExternalDataLayerInstance = SelectedDataLayers.Num() == 1 ? Cast<UExternalDataLayerInstance>(SelectedDataLayers[0]) : nullptr; if (const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr) { Section.AddMenuEntry("BrowseToPluginAsset", LOCTEXT("BrowseToPluginAsset", "Browse to Plugin Asset"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), FUIAction( FExecuteAction::CreateLambda([ExternalDataLayerAsset]() { UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get(); TArray<UObject*> Objects;; for (UObject* Client : ExternalDataLayerEngineSubsystem.GetClientsForExternalDataLayerAsset(ExternalDataLayerAsset)) { if (UDataAsset* DataAsset = Client->GetTypedOuter<UDataAsset>()) { Objects.Add(DataAsset); } } if (!Objects.IsEmpty()) { GEditor->SyncBrowserToObjects(Objects); } }) )); } }))
1910 Если (!ToolMenus->IsMenuRegistered(DefaultContextMenuName))
1912   Вызывает ToolMenus->RegisterMenu(DefaultContextMenuName, DefaultContextBaseMenuName)
```

<a id="sym-1024346"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1380 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02(UToolMenu* InMenu)
```

Лямбда AST · строки 1380–1907

```
1379 Захват лямбды — []
1381 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
1382 Если (!Context || !Context->SceneOutliner.IsValid())
1384   Завершает вызов без значения
1387 Объявляет — SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get();
1388 Объявляет — FDataLayerMode* Mode = const_cast<FDataLayerMode*>(static_cast<const FDataLayerMode*>(SceneOutliner->GetMode()));
1389 Вызывает check(Mode)
1390 Объявляет — TArray<UDataLayerInstance*> SelectedDataLayers = Mode->GetSelectedDataLayers(SceneOutliner);
1391 Объявляет — const bool bSelectedDataLayersContainsLocked = Algo::AnyOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsReadOnly(); });
1392 Объявляет — const bool bSelectedDataLayersContainsExternalPackage = Algo::AnyOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsPackageExternal(); });
1394 Объявляет — TArray<AActor*> SelectedActors;
1395 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
1396 Объявляет — const bool bSelectedActorsAreAllUserManaged = Algo::AllOf(SelectedActors, [](const AActor* Actor) { return Actor->IsUserManaged(); });
1397 Объявляет — static const FText SelectionContainsNonUserManagedActorsText = LOCTEXT("SelectionContainsUserManagedActors", "Selection Contains Non User Managed Actors");
1399 Объявляет — bool bHasActorEditorContextDataLayers = false;
1400 Объявляет — TArray<const UDataLayerInstance*> AllDataLayers;
1401 Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(Mode->GetOwningWorld()))
1403   Вызывает DataLayerManager->ForEachDataLayerInstance([&AllDataLayers](UDataLayerInstance* DataLayerInstance) { AllDataLayers.Add(DataLayerInstance); return true; })
1409   Записывает в bHasActorEditorContextDataLayers значение !DataLayerManager->GetActorEditorContextDataLayers().IsEmpty()
1413 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayers", LOCTEXT("DataLayers", "Data Layers"));
1415 Объявляет — auto GetBestCandidateWorldDataLayersFromSelection = [](SSceneOutliner* SceneOutliner, FDataLayerMode* Mode) { FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection()); TArray<FWorldDataLayersTreeItem*> SelectedWorldDataLayersItems; Selection.Get<FWorldDataLayersTreeItem>(SelectedWorldDataLayersItems); TArray<AWorldDataLayers*> SelectedDataLayers; Algo::TransformIf(SelectedWorldDataLayersItems, SelectedDataLayers, [](const FWorldDataLayersTreeItem* Item) { return Item && Item->GetWorldDataLayers(); }, [](const FWorldDataLayersTreeItem* Item) { return Item->GetWorldDataLayers(); }); AWorldDataLayers* BestCandidate = (SelectedDataLayers.Num() == 1) ? SelectedDataLayers[0] : nullptr; if (!BestCandidate) { TSet<AWorldDataLayers*> OuterWorldDataLayers; Algo::TransformIf(Mode->SelectedDataLayersSet, OuterWorldDataLayers, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->GetDirectOuterWorldDataLayers(); }, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance->GetDirectOuterWorldDataLayers(); }); if (OuterWorldDataLayers.Num() == 1) { BestCandidate = *OuterWorldDataLayers.CreateConstIterator(); } } if (!BestCandidate) { TSet<AWorldDataLayers*> OuterWorldDataLayers; Algo::TransformIf(Mode->SelectedDataLayerActors, OuterWorldDataLayers, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key.IsValid() && DataLayerActor.Key->GetDirectOuterWorldDataLayers(); }, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key->GetDirectOuterWorldDataLayers(); }); if (OuterWorldDataLayers.Num() == 1) { BestCandidate = *OuterWorldDataLayers.CreateConstIterator(); } } if (!BestCandidate) { BestCandidate = Mode->GetOwningWorldAWorldDataLayers(); } return BestCandidate; };
1448 Объявляет — auto CreateNewDataLayerInternal = [&GetBestCandidateWorldDataLayersFromSelection, SceneOutliner, Mode](const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false) -> UDataLayerInstance* { const FScopedTransaction Transaction(LOCTEXT("CreateNewDataLayer", "Create New Data Layer")); AWorldDataLayers* TargetWorldDataLayers = GetBestCandidateWorldDataLayersFromSelection(SceneOutliner, Mode); Mode->SelectedDataLayersSet.Empty(); Mode->SelectedDataLayerActors.Empty(); FDataLayerCreationParameters CreationParams; CreationParams.DataLayerAsset = const_cast<UDataLayerAsset*>(InDataLayerAsset); CreationParams.WorldDataLayers = TargetWorldDataLayers; CreationParams.bIsPrivate = bInIsPrivate; if (UDataLayerInstance* NewDataLayerInstance = UDataLayerEditorSubsystem::Get()->CreateDataLayerInstance(CreationParams)) { Mode->SelectedDataLayersSet.Add(NewDataLayerInstance); // Select it and open a rename when it gets refreshed SceneOutliner->OnItemAdded(NewDataLayerInstance, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename); return NewDataLayerInstance; } return nullptr; };
1469 Объявляет — auto CreateNewDataLayer = [SceneOutliner, Mode, CreateNewDataLayerInternal](UDataLayerInstance* InParentDataLayer = nullptr, const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false) -> UDataLayerInstance* { return CreateNewDataLayerInternal(InDataLayerAsset, bInIsPrivate); };
1474 Объявляет — auto CreateNewEmptyDataLayer = [SceneOutliner, Mode, CreateNewDataLayerInternal](bool bInIsPrivate = false) -> UDataLayerInstance* { return CreateNewDataLayerInternal(nullptr, bInIsPrivate); };
1479 Объявляет — const AWorldDataLayers* OwningWorldAWorldDataLayers = Mode->GetOwningWorldAWorldDataLayers();
1480 Если (OwningWorldAWorldDataLayers)
1482   Объявляет — const AWorldDataLayers* TargetWorldDataLayers = GetBestCandidateWorldDataLayersFromSelection(SceneOutliner, Mode);
1483   Вызывает Section.AddSubMenu("CreateNewDataLayerWithAsset", LOCTEXT("CreateNewDataLayerWithAssetSubMenu", "Create New Data Layer With Asset"), LOCTEXT("CreateNewDataLayerWithAssetSubMenu_ToolTip", "Create New Data Layer With Asset"), FNewToolMenuDelegate::CreateLambda([Mode, CreateNewDataLayer, OwningWorldAWorldDataLayers, TargetWorldDataLayers](UToolMenu* InSubMenu) { const bool bAllowClear = false; const bool bAllowCopyPaste = false; const TArray<const UClass*> AllowedClasses = { UDataLayerAsset::StaticClass() }; const TArray<const UClass*> NewAssetDisallowedClasses = { UExternalDataLayerAsset::StaticClass() }; FToolMenuSection& Section = InSubMenu->AddSection("Data Layer Asset"); TSharedRef<SWidget> MenuWidget = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, bAllowCopyPaste, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses, NewAssetDisallowedClasses), FOnShouldFilterAsset::CreateLambda([Mode, OwningWorldAWorldDataLayers, TargetWorldDataLayers](const FAssetData& InAssetData) { const UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset()); const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset); // Filter all External Data Layer Assets except if the target WorldDataLayers is the main one if (ExternalDataLayerAsset && (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { return true; } // Skip asset filtering for External Data Layer asset if target WorldDataLayers is the main one if (!ExternalDataLayerAsset || (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { if (!Mode->CanReferenceDataLayerAssets(TargetWorldDataLayers, { DataLayerAsset })) { return true; } } // Filter already used Data Layers Assets and External Data Layer Assets that can't be added (those already added or not part of a registered GFD action) const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(Mode->GetOwningWorld()); const bool bCanInjectExternalDataLayerAsset = ExternalDataLayerAsset && ExternalDataLayerManager && ExternalDataLayerManager->CanInjectExternalDataLayerAsset(ExternalDataLayerAsset); return !DataLayerAsset || (ExternalDataLayerAsset && !bCanInjectExternalDataLayerAsset) || OwningWorldAWorldDataLayers->GetDataLayerInstance(DataLayerAsset); }), FOnAssetSelected::CreateLambda([CreateNewDataLayer](const FAssetData& InAssetData) { if (UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset())) { CreateNewDataLayer(nullptr, DataLayerAsset); } }), FSimpleDelegate::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); })); Section.AddEntry(FToolMenuEntry::InitWidget("PickDataLayerAsset", MenuWidget, FText::GetEmpty(), false)); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Import"))
1533 Иначе
1535   Вызывает Section.AddMenuEntry("CreateNewDataLayer", LOCTEXT("CreateNewDataLayer", "Create New Data Layer"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.AddCircle"), FUIAction(FExecuteAction::CreateLambda([CreateNewEmptyDataLayer]() { CreateNewEmptyDataLayer(); })))
1539 Вызывает Section.AddMenuEntry("CreateNewDataLayerPrivate", LOCTEXT("CreateNewDataLayerPrivate", "Create New Private Data Layer"), LOCTEXT("CreateNewDataLayerPrivateToolTip", "Creates an Editor Only Data Layer that cannot be used by other Worlds."), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.AddCircle"), FUIAction(FExecuteAction::CreateLambda([CreateNewEmptyDataLayer]() { CreateNewEmptyDataLayer(true); } )))
1542 Объявляет — bool bCanRename = false;
1543 Если (SelectedDataLayers.Num() == 1)
1545   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = SceneOutliner->GetSelection().SelectedItems[0].Pin();
1546   Если (ItemToRename.IsValid() && Mode->CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
1548     Записывает в bCanRename значение true
1552 Вызывает Section.AddMenuEntry("RenameSelectedDataLayer", LOCTEXT("RenameSelectedDataLayer", "Rename Selected Data Layer"), (bCanRename) ? FText() : LOCTEXT("RenameSelectedDataLayerTooltip", "Only Private data layers can be renamed, as Asset data layers take their name from the asset. Also a single data layer can be renamed at a time"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateLambda([Mode, SelectedDataLayers, SceneOutliner]() { if (SelectedDataLayers.Num() == 1) { FSceneOutlinerTreeItemPtr ItemToRename = SceneOutliner->GetSelection().SelectedItems[0].Pin(); if (ItemToRename.IsValid() && Mode->CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()) { SceneOutliner->SetPendingRenameItem(ItemToRename); SceneOutliner->ScrollItemIntoView(ItemToRename); } } }), FCanExecuteAction::CreateLambda([bCanRename] { return bCanRename; }) ), EUserInterfaceActionType::Button, NAME_None, LOCTEXT("F2", "F2"))
1572 Объявляет — const bool bAllSelectedDataLayersCanBeRemoved = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanBeRemoved(); });
1573 Вызывает Section.AddMenuEntry("DeleteSelectedDataLayers", LOCTEXT("DeleteSelectedDataLayers", "Delete Selected Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateLambda([Mode, SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); Mode->DeleteDataLayers(SelectedDataLayers); }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bSelectedDataLayersContainsLocked, bAllSelectedDataLayersCanBeRemoved] { return !SelectedDataLayers.IsEmpty() && !bSelectedDataLayersContainsLocked && bAllSelectedDataLayersCanBeRemoved; }) ), EUserInterfaceActionType::Button, NAME_None, LOCTEXT("Delete", "Delete"))
1586 Объявляет — const bool bSelectedDataLayersSupportParenting = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return !DataLayerInstance->IsReadOnly() && DataLayerInstance->CanHaveParentDataLayerInstance(); });
1587 Если (!SelectedDataLayers.IsEmpty() && !bSelectedDataLayersContainsLocked && bSelectedDataLayersSupportParenting)
1589   Вызывает Section.AddSubMenu("MoveSelectedDataLayersTo", LOCTEXT("MoveSelectedDataLayersTo", "Move Selected Data Layer(s) To"), FText(), FNewToolMenuDelegate::CreateLambda([Mode, SelectedDataLayers](UToolMenu* InSubMenu) { const bool bShowRoot = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanBeChildOf(nullptr); }); CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode, SelectedDataLayers](UDataLayerInstance* TargetDataLayerInstance) { TArray<UDataLayerInstance*> DataLayerInstances; for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (DataLayerInstance->CanBeChildOf(TargetDataLayerInstance)) { DataLayerInstances.Add(DataLayerInstance); } } Mode->SetParentDataLayer(DataLayerInstances, TargetDataLayerInstance); }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode, SelectedDataLayers](const UDataLayerInstance* InCandidateDataLayerInstance) { for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (!DataLayerInstance->CanBeChildOf(InCandidateDataLayerInstance)) { // True means should filter return true; } } return false; }), bShowRoot); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Reimport"))
1622 Вызывает Section.AddMenuEntry("Copy Selected Data Layer Instances(s) File Path", LOCTEXT("CopySelectedDataLayerInstancessFilePath", "Copy Selected Data Layer Instance(s) File Path"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { TArray<const UObject*> Objects; Algo::Transform(SelectedDataLayers, Objects, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance; }); FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard(Objects); } }), FCanExecuteAction::CreateLambda([bSelectedDataLayersContainsExternalPackage] { return bSelectedDataLayersContainsExternalPackage; }) ))
1636 Вызывает Section.AddSeparator("SectionsSeparator")
1639 Объявляет — const bool bAllSelectedDataLayersCanAddActors = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanUserAddActors(); });
1640 Объявляет — FText AddActorToolTip = bSelectedActorsAreAllUserManaged ? FText::GetEmpty() : SelectionContainsNonUserManagedActorsText;
1641 Вызывает Section.AddMenuEntry("AddSelectedActorsToSelectedDataLayers", LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)"), AddActorToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.AddSelection"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)")); UDataLayerEditorSubsystem::Get()->AddSelectedActorsToDataLayers(SelectedDataLayers); } }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bAllSelectedDataLayersCanAddActors, bSelectedActorsAreAllUserManaged] { return !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanAddActors && bSelectedActorsAreAllUserManaged; }) ))
1657 Если (!Mode->SelectedDataLayerActors.IsEmpty())
1659   Вызывает Section.AddSubMenu("AddSelectedActorsTo", LOCTEXT("AddSelectedActorsTo", "Add Selected Actor(s) To"), FText(), FNewToolMenuDelegate::CreateLambda([Mode](UToolMenu* InSubMenu) { CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode](UDataLayerInstance* TargetDataLayer) { check(TargetDataLayer); TArray<AActor*> Actors; Algo::TransformIf(Mode->SelectedDataLayerActors, Actors, [](const FSelectedDataLayerActor& InActor) { return InActor.Value.Get(); }, [](const FSelectedDataLayerActor& InActor) { return const_cast<AActor*>(InActor.Value.Get()); }); if (!Actors.IsEmpty()) { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToDataLayer", "Add Selected Actors to Selected Data Layer")); UDataLayerEditorSubsystem::Get()->AddActorsToDataLayers(Actors, { TargetDataLayer }); } }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode](const UDataLayerInstance* InCandidateDataLayerInstance) { for (auto& [DataLayerInstance, SelectedActor] : Mode->SelectedDataLayerActors) { if (!InCandidateDataLayerInstance->CanAddActor(const_cast<AActor*>(SelectedActor.Get()))) { // True means should filter return true; } } return false; }) ); }), false, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.AddSelection"))
1690 Объявляет — const bool bAllSelectedDataLayersCanRemoveActors = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanUserRemoveActors(); });
1691 Объявляет — FText RemoveActorToolTip = bSelectedActorsAreAllUserManaged ? FText::GetEmpty() : SelectionContainsNonUserManagedActorsText;
1692 Вызывает Section.AddMenuEntry("RemoveSelectedActorsFromSelectedDataLayers", LOCTEXT("RemoveSelectedActorsFromSelectedDataLayersMenu", "Remove Selected Actor(s) from Selected Data Layer(s)"), RemoveActorToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "DataLayerBrowser.RemoveSelection"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("RemoveSelectedActorsFromSelectedDataLayers_DataLayerMode", "Remove Selected Actors from Selected Data Layers")); UDataLayerEditorSubsystem::Get()->RemoveSelectedActorsFromDataLayers(SelectedDataLayers); } }), FCanExecuteAction::CreateLambda([SelectedDataLayers, bAllSelectedDataLayersCanRemoveActors, bSelectedActorsAreAllUserManaged] { return !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanRemoveActors && bSelectedActorsAreAllUserManaged; }) ))
1708 Вызывает Section.AddSeparator("SectionsSeparator")
1712 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayerSelection", LOCTEXT("DataLayerSelection", "Selection"));
1714 Вызывает Section.AddMenuEntry("SelectActorsInDataLayers", LOCTEXT("SelectActorsInDataLayers", "Select Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.SelectAll"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("SelectActorsInDataLayers", "Select Actor(s) in Data Layer(s)")); GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1726 Вызывает Section.AddMenuEntry("AddActorsToSelection", LOCTEXT("AddActorsToSelection", "Add Actors in Data Layer(s) to Selection"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Merge"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("AppendActorsToSelection", "Append Actors in Data Layer to Selection")); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1737 Вызывает Section.AddMenuEntry("DeselectActors", LOCTEXT("DeselectActors", "Deselect Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.XCircle"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("DeselectActors", "Deselect Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/false, /*bNotifySelectActors*/true); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1750 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayerLoading", LOCTEXT("DataLayerLoading", "Loading"));
1752 Вызывает Section.AddMenuEntry("ForceLoadActorsInDataLayers", LOCTEXT("ForceLoadActorsInDataLayers", "Force Load Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Pinned"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); const FScopedTransaction Transaction(LOCTEXT("ForceLoadActorsInDataLayers", "Force Load Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, true); }), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1763 Вызывает Section.AddMenuEntry("ReleaseForceLoadActorsInDataLayers", LOCTEXT("ReleaseForceLoadActorsInDataLayers", "Release Force Load Actor(s) in Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Unpinned"), FUIAction( FExecuteAction::CreateLambda([SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); const FScopedTransaction Transaction(LOCTEXT("ReleaseForceLoadActorsInDataLayers", "Release Force Load Actor(s) in Data Layer(s)")); UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, false); }), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1776 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayerExpansion", LOCTEXT("DataLayerExpansion", "Expansion"));
1778 Вызывает Section.AddMenuEntry("CollapseAllDataLayers", LOCTEXT("CollapseAllDataLayers", "Collapse All Data Layers"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.ChevronUp"), FUIAction( FExecuteAction::CreateLambda([SceneOutliner,SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); SceneOutliner->CollapseAll(); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1789 Вызывает Section.AddMenuEntry("ExpandAllDataLayers", LOCTEXT("ExpandAllDataLayers", "Expand All Data Layers"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.ChevronDown"), FUIAction( FExecuteAction::CreateLambda([SceneOutliner,SelectedDataLayers]() { check(!SelectedDataLayers.IsEmpty()); { GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true); SceneOutliner->ExpandAll(); }}), FCanExecuteAction::CreateLambda([SelectedDataLayers] { return !SelectedDataLayers.IsEmpty(); }) ))
1802 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayerActorEditorContext", LOCTEXT("DataLayerActorEditorContext", "Actor Editor Context"));
1804 Вызывает Section.AddMenuEntry("MakeCurrentDataLayers", LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Check"), FUIAction( FExecuteAction::CreateLambda([Mode, SceneOutliner, SelectedDataLayers]() { const FScopedTransaction Transaction(LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)")); for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet) { if (DataLayerInstance.IsValid()) { UDataLayerEditorSubsystem::Get()->AddToActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get())); } } }), FCanExecuteAction::CreateLambda([Mode] { return Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->CanBeInActorEditorContext() && !DataLayerInstance->IsInActorEditorContext(); }); }) ))
1826 Вызывает Section.AddMenuEntry("RemoveCurrentDataLayers", LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.X"), FUIAction( FExecuteAction::CreateLambda([Mode, SceneOutliner, SelectedDataLayers]() { const FScopedTransaction Transaction(LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)")); for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet) { if (DataLayerInstance.IsValid()) { UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get())); } } }), FCanExecuteAction::CreateLambda([Mode] { return Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DatalLayerInstance) { return DatalLayerInstance.IsValid() && DatalLayerInstance->CanBeInActorEditorContext() && DatalLayerInstance->IsInActorEditorContext(); }); }) ))
1848 Вызывает Section.AddMenuEntry("ClearCurrentDataLayers", LOCTEXT("ClearCurrentDataLayers", "Clear Current Data Layer(s)"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([AllDataLayers]() { check(!AllDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("ClearCurrentDataLayers", "Clear Current Data Layer(s)")); for (const UDataLayerInstance* DataLayer : AllDataLayers) { UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayer)); } } }), FCanExecuteAction::CreateLambda([bHasActorEditorContextDataLayers] { return bHasActorEditorContextDataLayers; }) ))
1866 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DataLayerVisibility", LOCTEXT("DataLayerVisibility", "Visibility"));
1868 Вызывает Section.AddMenuEntry("MakeAllDataLayersVisible", LOCTEXT("MakeAllDataLayersVisible", "Make All Data Layers Visible"), FText(), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "Icons.Visible"), FUIAction( FExecuteAction::CreateLambda([AllDataLayers]() { check(!AllDataLayers.IsEmpty()); { const FScopedTransaction Transaction(LOCTEXT("MakeAllDataLayersVisible", "Make All Data Layers Visible")); UDataLayerEditorSubsystem::Get()->MakeAllDataLayersVisible(); } }), FCanExecuteAction::CreateLambda([AllDataLayers] { return !AllDataLayers.IsEmpty(); }) ))
1882 Объявляет — FToolMenuSection& Section = InMenu->AddSection("AssetOptionsSection", LOCTEXT("AssetOptionsText", "Asset Options"));
1883 Вызывает Section.AddMenuEntryWithCommandList(FGlobalEditorCommonCommands::Get().FindInContentBrowser, Mode->Commands)
1884 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = SelectedDataLayers.Num() == 1 ? Cast<UExternalDataLayerInstance>(SelectedDataLayers[0]) : nullptr;
1885 Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr)
1887   Вызывает Section.AddMenuEntry("BrowseToPluginAsset", LOCTEXT("BrowseToPluginAsset", "Browse to Plugin Asset"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), FUIAction( FExecuteAction::CreateLambda([ExternalDataLayerAsset]() { UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get(); TArray<UObject*> Objects;; for (UObject* Client : ExternalDataLayerEngineSubsystem.GetClientsForExternalDataLayerAsset(ExternalDataLayerAsset)) { if (UDataAsset* DataAsset = Client->GetTypedOuter<UDataAsset>()) { Objects.Add(DataAsset); } } if (!Objects.IsEmpty()) { GEditor->SyncBrowserToObjects(Objects); } }) ))
```

<a id="sym-1024347"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1391 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651b02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1391–1391

```
1391 Захват лямбды — []
1391 Возвращает DataLayerInstance->IsReadOnly()
```

<a id="sym-1024348"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1392 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651c02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1392–1392

```
1392 Захват лямбды — []
1392 Возвращает DataLayerInstance->IsPackageExternal()
```

<a id="sym-1024349"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1396 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651d02(const AActor* Actor)
```

Лямбда AST · строки 1396–1396

```
1396 Захват лямбды — []
1396 Возвращает Actor->IsUserManaged()
```

<a id="sym-1024350"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1404 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651e02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1404–1407

```
1403 Захват лямбды — [&AllDataLayers]
1405 Вызывает AllDataLayers.Add(DataLayerInstance)
1406 Возвращает true
```

<a id="sym-1024351"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1416 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02(SSceneOutliner* SceneOutliner, FDataLayerMode* Mode)
```

Лямбда AST · строки 1416–1446

```
1415 Захват лямбды — []
1417 Объявляет — FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
1418 Объявляет — TArray<FWorldDataLayersTreeItem*> SelectedWorldDataLayersItems;
1419 Вызывает Selection.Get<FWorldDataLayersTreeItem>(SelectedWorldDataLayersItems)
1420 Объявляет — TArray<AWorldDataLayers*> SelectedDataLayers;
1421 Вызывает Algo::TransformIf(SelectedWorldDataLayersItems, SelectedDataLayers, [](const FWorldDataLayersTreeItem* Item) { return Item && Item->GetWorldDataLayers(); }, [](const FWorldDataLayersTreeItem* Item) { return Item->GetWorldDataLayers(); })
1422 Объявляет — AWorldDataLayers* BestCandidate = (SelectedDataLayers.Num() == 1) ? SelectedDataLayers[0] : nullptr;
1423 Если (!BestCandidate)
1425   Объявляет — TSet<AWorldDataLayers*> OuterWorldDataLayers;
1426   Вызывает Algo::TransformIf(Mode->SelectedDataLayersSet, OuterWorldDataLayers, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->GetDirectOuterWorldDataLayers(); }, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance->GetDirectOuterWorldDataLayers(); })
1427   Если (OuterWorldDataLayers.Num() == 1)
1429     Записывает в BestCandidate значение *OuterWorldDataLayers.CreateConstIterator()
1432 Если (!BestCandidate)
1434   Объявляет — TSet<AWorldDataLayers*> OuterWorldDataLayers;
1435   Вызывает Algo::TransformIf(Mode->SelectedDataLayerActors, OuterWorldDataLayers, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key.IsValid() && DataLayerActor.Key->GetDirectOuterWorldDataLayers(); }, [](const FSelectedDataLayerActor& DataLayerActor) { return DataLayerActor.Key->GetDirectOuterWorldDataLayers(); })
1436   Если (OuterWorldDataLayers.Num() == 1)
1438     Записывает в BestCandidate значение *OuterWorldDataLayers.CreateConstIterator()
1441 Если (!BestCandidate)
1443   Записывает в BestCandidate значение Mode->GetOwningWorldAWorldDataLayers()
1445 Возвращает BestCandidate
```

<a id="sym-1024352"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1421 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652002(const FWorldDataLayersTreeItem* Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024352)

<a id="sym-1024353"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1421 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652102(const FWorldDataLayersTreeItem* Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024353)

<a id="sym-1024354"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1426 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652202(const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024354)

<a id="sym-1024355"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1426 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652302(const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024355)

<a id="sym-1024356"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1435 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652402(const FSelectedDataLayerActor& DataLayerActor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024356)

<a id="sym-1024357"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1435 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d651f02::__anon7d899d652502(const FSelectedDataLayerActor& DataLayerActor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024357)

<a id="sym-1024358"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1449 · function

```
UDataLayerInstance * FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652602(const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false)
```

Лямбда AST · строки 1449–1467

```
1448 Захват лямбды — [&GetBestCandidateWorldDataLayersFromSelection, SceneOutliner, Mode]
1450 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewDataLayer", "Create New Data Layer"));
1451 Объявляет — AWorldDataLayers* TargetWorldDataLayers = GetBestCandidateWorldDataLayersFromSelection(SceneOutliner, Mode);
1452 Вызывает Mode->SelectedDataLayersSet.Empty()
1453 Вызывает Mode->SelectedDataLayerActors.Empty()
1455 Объявляет — FDataLayerCreationParameters CreationParams;
1456 Записывает в CreationParams.DataLayerAsset значение const_cast<UDataLayerAsset*>(InDataLayerAsset)
1457 Записывает в CreationParams.WorldDataLayers значение TargetWorldDataLayers
1458 Записывает в CreationParams.bIsPrivate значение bInIsPrivate
1459 Если (UDataLayerInstance* NewDataLayerInstance = UDataLayerEditorSubsystem::Get()->CreateDataLayerInstance(CreationParams))
1461   Вызывает Mode->SelectedDataLayersSet.Add(NewDataLayerInstance)
1463   Вызывает SceneOutliner->OnItemAdded(NewDataLayerInstance, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
1464   Возвращает NewDataLayerInstance
1466 Возвращает nullptr
```

<a id="sym-1024359"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1470 · function

```
UDataLayerInstance * FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652702(UDataLayerInstance* InParentDataLayer = nullptr, const UDataLayerAsset* InDataLayerAsset = nullptr, bool bInIsPrivate = false)
```

Лямбда AST · строки 1470–1472

```
1469 Захват лямбды — [SceneOutliner, Mode, CreateNewDataLayerInternal]
1471 Возвращает CreateNewDataLayerInternal(InDataLayerAsset, bInIsPrivate)
```

<a id="sym-1024360"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1475 · function

```
UDataLayerInstance * FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652802(bool bInIsPrivate = false)
```

Лямбда AST · строки 1475–1477

```
1474 Захват лямбды — [SceneOutliner, Mode, CreateNewDataLayerInternal]
1476 Возвращает CreateNewDataLayerInternal(nullptr, bInIsPrivate)
```

<a id="sym-1024361"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1485 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1485–1531

```
1484 Захват лямбды — [Mode, CreateNewDataLayer, OwningWorldAWorldDataLayers, TargetWorldDataLayers]
1486 Объявляет — const bool bAllowClear = false;
1487 Объявляет — const bool bAllowCopyPaste = false;
1488 Объявляет — const TArray<const UClass*> AllowedClasses = { UDataLayerAsset::StaticClass() };
1489 Объявляет — const TArray<const UClass*> NewAssetDisallowedClasses = { UExternalDataLayerAsset::StaticClass() };
1490 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("Data Layer Asset");
1491 Объявляет — TSharedRef<SWidget> MenuWidget = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, bAllowCopyPaste, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses, NewAssetDisallowedClasses), FOnShouldFilterAsset::CreateLambda([Mode, OwningWorldAWorldDataLayers, TargetWorldDataLayers](const FAssetData& InAssetData) { const UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset()); const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset); // Filter all External Data Layer Assets except if the target WorldDataLayers is the main one if (ExternalDataLayerAsset && (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { return true; } // Skip asset filtering for External Data Layer asset if target WorldDataLayers is the main one if (!ExternalDataLayerAsset || (TargetWorldDataLayers != OwningWorldAWorldDataLayers)) { if (!Mode->CanReferenceDataLayerAssets(TargetWorldDataLayers, { DataLayerAsset })) { return true; } } // Filter already used Data Layers Assets and External Data Layer Assets that can't be added (those already added or not part of a registered GFD action) const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(Mode->GetOwningWorld()); const bool bCanInjectExternalDataLayerAsset = ExternalDataLayerAsset && ExternalDataLayerManager && ExternalDataLayerManager->CanInjectExternalDataLayerAsset(ExternalDataLayerAsset); return !DataLayerAsset || (ExternalDataLayerAsset && !bCanInjectExternalDataLayerAsset) || OwningWorldAWorldDataLayers->GetDataLayerInstance(DataLayerAsset); }), FOnAssetSelected::CreateLambda([CreateNewDataLayer](const FAssetData& InAssetData) { if (UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset())) { CreateNewDataLayer(nullptr, DataLayerAsset); } }), FSimpleDelegate::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); }));
1530 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("PickDataLayerAsset", MenuWidget, FText::GetEmpty(), false))
```

<a id="sym-1024362"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1498 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652a02(const FAssetData& InAssetData)
```

Лямбда AST · строки 1498–1521

```
1497 Захват лямбды — [Mode, OwningWorldAWorldDataLayers, TargetWorldDataLayers]
1499 Объявляет — const UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset());
1500 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset);
1503 Если (ExternalDataLayerAsset && (TargetWorldDataLayers != OwningWorldAWorldDataLayers))
1505   Возвращает true
1509 Если (!ExternalDataLayerAsset || (TargetWorldDataLayers != OwningWorldAWorldDataLayers))
1511   Если (!Mode->CanReferenceDataLayerAssets(TargetWorldDataLayers, { DataLayerAsset }))
1513     Возвращает true
1518 Объявляет — const UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(Mode->GetOwningWorld());
1519 Объявляет — const bool bCanInjectExternalDataLayerAsset = ExternalDataLayerAsset && ExternalDataLayerManager && ExternalDataLayerManager->CanInjectExternalDataLayerAsset(ExternalDataLayerAsset);
1520 Возвращает !DataLayerAsset || (ExternalDataLayerAsset && !bCanInjectExternalDataLayerAsset) || OwningWorldAWorldDataLayers->GetDataLayerInstance(DataLayerAsset)
```

<a id="sym-1024363"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1523 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652b02(const FAssetData& InAssetData)
```

Лямбда AST · строки 1523–1528

```
1522 Захват лямбды — [CreateNewDataLayer]
1524 Если (UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(InAssetData.GetAsset()))
1526   Вызывает CreateNewDataLayer(nullptr, DataLayerAsset)
```

<a id="sym-1024364"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1529 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652902::__anon7d899d652c02()
```

Лямбда AST · строки 1529–1529

```
1529 Захват лямбды — []
1529 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1024365"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1536 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652d02()
```

Лямбда AST · строки 1536–1536

```
1536 Захват лямбды — [CreateNewEmptyDataLayer]
1536 Вызывает CreateNewEmptyDataLayer()
```

<a id="sym-1024366"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1540 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652e02()
```

Лямбда AST · строки 1540–1540

```
1540 Захват лямбды — [CreateNewEmptyDataLayer]
1540 Вызывает CreateNewEmptyDataLayer(true)
```

<a id="sym-1024367"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1555 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d652f02()
```

Лямбда AST · строки 1555–1565

```
1554 Захват лямбды — [Mode, SelectedDataLayers, SceneOutliner]
1556 Если (SelectedDataLayers.Num() == 1)
1558   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = SceneOutliner->GetSelection().SelectedItems[0].Pin();
1559   Если (ItemToRename.IsValid() && Mode->CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
1561     Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
1562     Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-1024368"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1567 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653002
```

Лямбда AST · строки 1567–1569

```
1566 Захват лямбды — [bCanRename]
1568 Возвращает bCanRename
```

<a id="sym-1024369"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1572 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1572–1572

```
1572 Захват лямбды — []
1572 Возвращает DataLayerInstance->CanBeRemoved()
```

<a id="sym-1024370"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1576 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653202()
```

Лямбда AST · строки 1576–1579

```
1575 Захват лямбды — [Mode, SelectedDataLayers]
1577 Вызывает check(!SelectedDataLayers.IsEmpty())
1578 Вызывает Mode->DeleteDataLayers(SelectedDataLayers)
```

<a id="sym-1024371"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1581 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653302
```

Лямбда AST · строки 1581–1583

```
1580 Захват лямбды — [SelectedDataLayers, bSelectedDataLayersContainsLocked, bAllSelectedDataLayersCanBeRemoved]
1582 Возвращает !SelectedDataLayers.IsEmpty() && !bSelectedDataLayersContainsLocked && bAllSelectedDataLayersCanBeRemoved
```

<a id="sym-1024372"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1586 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653402(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1586–1586

```
1586 Захват лямбды — []
1586 Возвращает !DataLayerInstance->IsReadOnly() && DataLayerInstance->CanHaveParentDataLayerInstance()
```

<a id="sym-1024373"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1591 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1591–1619

```
1590 Захват лямбды — [Mode, SelectedDataLayers]
1592 Объявляет — const bool bShowRoot = Algo::AllOf(SelectedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanBeChildOf(nullptr); });
1593 Вызывает CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode, SelectedDataLayers](UDataLayerInstance* TargetDataLayerInstance) { TArray<UDataLayerInstance*> DataLayerInstances; for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (DataLayerInstance->CanBeChildOf(TargetDataLayerInstance)) { DataLayerInstances.Add(DataLayerInstance); } } Mode->SetParentDataLayer(DataLayerInstances, TargetDataLayerInstance); }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode, SelectedDataLayers](const UDataLayerInstance* InCandidateDataLayerInstance) { for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers) { if (!DataLayerInstance->CanBeChildOf(InCandidateDataLayerInstance)) { // True means should filter return true; } } return false; }), bShowRoot)
```

<a id="sym-1024374"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1592 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653602(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1592–1592

```
1592 Захват лямбды — []
1592 Возвращает DataLayerInstance->CanBeChildOf(nullptr)
```

<a id="sym-1024375"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1595 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653702(UDataLayerInstance* TargetDataLayerInstance)
```

Лямбда AST · строки 1595–1605

```
1594 Захват лямбды — [Mode, SelectedDataLayers]
1596 Объявляет — TArray<UDataLayerInstance*> DataLayerInstances;
1597 Перебор — for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers)
1599   Если (DataLayerInstance->CanBeChildOf(TargetDataLayerInstance))
1601     Вызывает DataLayerInstances.Add(DataLayerInstance)
1604 Вызывает Mode->SetParentDataLayer(DataLayerInstances, TargetDataLayerInstance)
```

<a id="sym-1024376"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1607 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653502::__anon7d899d653802(const UDataLayerInstance* InCandidateDataLayerInstance)
```

Лямбда AST · строки 1607–1617

```
1606 Захват лямбды — [Mode, SelectedDataLayers]
1608 Перебор — for (UDataLayerInstance* DataLayerInstance : SelectedDataLayers)
1610   Если (!DataLayerInstance->CanBeChildOf(InCandidateDataLayerInstance))
1613     Возвращает true
1616 Возвращает false
```

<a id="sym-1024377"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1625 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653902()
```

Лямбда AST · строки 1625–1632

```
1624 Захват лямбды — [SelectedDataLayers]
1626 Вызывает check(!SelectedDataLayers.IsEmpty())
1628 Объявляет — TArray<const UObject*> Objects;
1629 Вызывает Algo::Transform(SelectedDataLayers, Objects, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance; })
1630 Вызывает FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard(Objects)
```

<a id="sym-1024378"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653902::__anon7d899d653a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1629 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653902::__anon7d899d653a02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — []
1629 Возвращает DataLayerInstance
```

<a id="sym-1024379"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1633 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653b02
```

Лямбда AST · строки 1633–1633

```
1633 Захват лямбды — [bSelectedDataLayersContainsExternalPackage]
1633 Возвращает bSelectedDataLayersContainsExternalPackage
```

<a id="sym-1024380"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1639 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653c02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1639–1639

```
1639 Захват лямбды — []
1639 Возвращает DataLayerInstance->CanUserAddActors()
```

<a id="sym-1024381"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1644 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653d02()
```

Лямбда AST · строки 1644–1650

```
1643 Захват лямбды — [SelectedDataLayers]
1645 Вызывает check(!SelectedDataLayers.IsEmpty())
1647 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)"));
1648 Вызывает UDataLayerEditorSubsystem::Get()->AddSelectedActorsToDataLayers(SelectedDataLayers)
```

<a id="sym-1024382"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1652 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653e02
```

Лямбда AST · строки 1652–1654

```
1651 Захват лямбды — [SelectedDataLayers, bAllSelectedDataLayersCanAddActors, bSelectedActorsAreAllUserManaged]
1653 Возвращает !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanAddActors && bSelectedActorsAreAllUserManaged
```

<a id="sym-1024383"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1661 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1661–1687

```
1660 Захват лямбды — [Mode]
1662 Вызывает CreateDataLayerPicker(InSubMenu, FOnDataLayerInstancePicked::CreateLambda([Mode](UDataLayerInstance* TargetDataLayer) { check(TargetDataLayer); TArray<AActor*> Actors; Algo::TransformIf(Mode->SelectedDataLayerActors, Actors, [](const FSelectedDataLayerActor& InActor) { return InActor.Value.Get(); }, [](const FSelectedDataLayerActor& InActor) { return const_cast<AActor*>(InActor.Value.Get()); }); if (!Actors.IsEmpty()) { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToDataLayer", "Add Selected Actors to Selected Data Layer")); UDataLayerEditorSubsystem::Get()->AddActorsToDataLayers(Actors, { TargetDataLayer }); } }), FOnShouldFilterDataLayerInstance::CreateLambda([Mode](const UDataLayerInstance* InCandidateDataLayerInstance) { for (auto& [DataLayerInstance, SelectedActor] : Mode->SelectedDataLayerActors) { if (!InCandidateDataLayerInstance->CanAddActor(const_cast<AActor*>(SelectedActor.Get()))) { // True means should filter return true; } } return false; }) )
```

<a id="sym-1024384"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1664 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002(UDataLayerInstance* TargetDataLayer)
```

Лямбда AST · строки 1664–1673

```
1663 Захват лямбды — [Mode]
1665 Вызывает check(TargetDataLayer)
1666 Объявляет — TArray<AActor*> Actors;
1667 Вызывает Algo::TransformIf(Mode->SelectedDataLayerActors, Actors, [](const FSelectedDataLayerActor& InActor) { return InActor.Value.Get(); }, [](const FSelectedDataLayerActor& InActor) { return const_cast<AActor*>(InActor.Value.Get()); })
1668 Если (!Actors.IsEmpty())
1670   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToDataLayer", "Add Selected Actors to Selected Data Layer"));
1671   Вызывает UDataLayerEditorSubsystem::Get()->AddActorsToDataLayers(Actors, { TargetDataLayer })
```

<a id="sym-1024385"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002::__anon7d899d654102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1667 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002::__anon7d899d654102(const FSelectedDataLayerActor& InActor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024385)

<a id="sym-1024386"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002::__anon7d899d654202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1667 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654002::__anon7d899d654202(const FSelectedDataLayerActor& InActor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024386)

<a id="sym-1024387"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1675 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d653f02::__anon7d899d654302(const UDataLayerInstance* InCandidateDataLayerInstance)
```

Лямбда AST · строки 1675–1685

```
1674 Захват лямбды — [Mode]
1676 Перебор — for (auto& [DataLayerInstance, SelectedActor] : Mode->SelectedDataLayerActors)
1678   Если (!InCandidateDataLayerInstance->CanAddActor(const_cast<AActor*>(SelectedActor.Get())))
1681     Возвращает true
1684 Возвращает false
```

<a id="sym-1024388"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1690 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654402(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1690–1690

```
1690 Захват лямбды — []
1690 Возвращает DataLayerInstance->CanUserRemoveActors()
```

<a id="sym-1024389"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1695 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654502()
```

Лямбда AST · строки 1695–1701

```
1694 Захват лямбды — [SelectedDataLayers]
1696 Вызывает check(!SelectedDataLayers.IsEmpty())
1698 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSelectedActorsFromSelectedDataLayers_DataLayerMode", "Remove Selected Actors from Selected Data Layers"));
1699 Вызывает UDataLayerEditorSubsystem::Get()->RemoveSelectedActorsFromDataLayers(SelectedDataLayers)
```

<a id="sym-1024390"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1703 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654602
```

Лямбда AST · строки 1703–1705

```
1702 Захват лямбды — [SelectedDataLayers, bAllSelectedDataLayersCanRemoveActors, bSelectedActorsAreAllUserManaged]
1704 Возвращает !SelectedDataLayers.IsEmpty() && GEditor->GetSelectedActorCount() > 0 && bAllSelectedDataLayersCanRemoveActors && bSelectedActorsAreAllUserManaged
```

<a id="sym-1024391"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1716 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654702()
```

Лямбда AST · строки 1716–1722

```
1716 Захват лямбды — [SelectedDataLayers]
1717 Вызывает check(!SelectedDataLayers.IsEmpty())
1719 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectActorsInDataLayers", "Select Actor(s) in Data Layer(s)"));
1720 Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true)
1721 Вызывает UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true)
```

<a id="sym-1024392"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1723 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654802
```

Лямбда AST · строки 1723–1723

```
1723 Захват лямбды — [SelectedDataLayers]
1723 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024393"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1728 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654902()
```

Лямбда AST · строки 1728–1733

```
1728 Захват лямбды — [SelectedDataLayers]
1729 Вызывает check(!SelectedDataLayers.IsEmpty())
1731 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AppendActorsToSelection", "Append Actors in Data Layer to Selection"));
1732 Вызывает UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/true, /*bNotify*/true, /*bSelectEvenIfHidden*/true)
```

<a id="sym-1024394"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1734 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654a02
```

Лямбда AST · строки 1734–1734

```
1734 Захват лямбды — [SelectedDataLayers]
1734 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024395"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1739 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654b02()
```

Лямбда AST · строки 1739–1744

```
1739 Захват лямбды — [SelectedDataLayers]
1740 Вызывает check(!SelectedDataLayers.IsEmpty())
1742 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeselectActors", "Deselect Actor(s) in Data Layer(s)"));
1743 Вызывает UDataLayerEditorSubsystem::Get()->SelectActorsInDataLayers(SelectedDataLayers, /*bSelect*/false, /*bNotifySelectActors*/true)
```

<a id="sym-1024396"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1745 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654c02
```

Лямбда AST · строки 1745–1745

```
1745 Захват лямбды — [SelectedDataLayers]
1745 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024397"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1755 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654d02()
```

Лямбда AST · строки 1755–1759

```
1754 Захват лямбды — [SelectedDataLayers]
1756 Вызывает check(!SelectedDataLayers.IsEmpty())
1757 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ForceLoadActorsInDataLayers", "Force Load Actor(s) in Data Layer(s)"));
1758 Вызывает UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, true)
```

<a id="sym-1024398"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1760 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654e02
```

Лямбда AST · строки 1760–1760

```
1760 Захват лямбды — [SelectedDataLayers]
1760 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024399"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1766 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d654f02()
```

Лямбда AST · строки 1766–1770

```
1765 Захват лямбды — [SelectedDataLayers]
1767 Вызывает check(!SelectedDataLayers.IsEmpty())
1768 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReleaseForceLoadActorsInDataLayers", "Release Force Load Actor(s) in Data Layer(s)"));
1769 Вызывает UDataLayerEditorSubsystem::Get()->SetActorsPinStateInDataLayers(SelectedDataLayers, false)
```

<a id="sym-1024400"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1771 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655002
```

Лямбда AST · строки 1771–1771

```
1771 Захват лямбды — [SelectedDataLayers]
1771 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024401"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1780 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655102()
```

Лямбда AST · строки 1780–1785

```
1780 Захват лямбды — [SceneOutliner,SelectedDataLayers]
1781 Вызывает check(!SelectedDataLayers.IsEmpty())
1783 Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true)
1784 Вызывает SceneOutliner->CollapseAll()
```

<a id="sym-1024402"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1786 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655202
```

Лямбда AST · строки 1786–1786

```
1786 Захват лямбды — [SelectedDataLayers]
1786 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024403"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1791 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655302()
```

Лямбда AST · строки 1791–1796

```
1791 Захват лямбды — [SceneOutliner,SelectedDataLayers]
1792 Вызывает check(!SelectedDataLayers.IsEmpty())
1794 Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/false, /*bDeselectBSPSurfs*/true)
1795 Вызывает SceneOutliner->ExpandAll()
```

<a id="sym-1024404"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1797 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655402
```

Лямбда AST · строки 1797–1797

```
1797 Захват лямбды — [SelectedDataLayers]
1797 Возвращает !SelectedDataLayers.IsEmpty()
```

<a id="sym-1024405"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1807 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655502()
```

Лямбда AST · строки 1807–1816

```
1806 Захват лямбды — [Mode, SceneOutliner, SelectedDataLayers]
1808 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MakeCurrentDataLayers", "Make Current Data Layer(s)"));
1809 Перебор — for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet)
1811   Если (DataLayerInstance.IsValid())
1813     Вызывает UDataLayerEditorSubsystem::Get()->AddToActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get()))
```

<a id="sym-1024406"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1818 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655602
```

Лямбда AST · строки 1818–1823

```
1817 Захват лямбды — [Mode]
1819 Возвращает Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance) { return DataLayerInstance.IsValid() && DataLayerInstance->CanBeInActorEditorContext() && !DataLayerInstance->IsInActorEditorContext(); })
```

<a id="sym-1024407"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655602::__anon7d899d655702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1820 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655602::__anon7d899d655702(const TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance)
```

Лямбда AST · строки 1820–1822

```
1819 Захват лямбды — []
1821 Возвращает DataLayerInstance.IsValid() && DataLayerInstance->CanBeInActorEditorContext() && !DataLayerInstance->IsInActorEditorContext()
```

<a id="sym-1024408"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1829 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655802()
```

Лямбда AST · строки 1829–1838

```
1828 Захват лямбды — [Mode, SceneOutliner, SelectedDataLayers]
1830 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveCurrentDataLayers", "Remove Current Data Layer(s)"));
1831 Перебор — for (TWeakObjectPtr<const UDataLayerInstance>& DataLayerInstance : Mode->SelectedDataLayersSet)
1833   Если (DataLayerInstance.IsValid())
1835     Вызывает UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayerInstance.Get()))
```

<a id="sym-1024409"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1840 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655902
```

Лямбда AST · строки 1840–1845

```
1839 Захват лямбды — [Mode]
1841 Возвращает Algo::AnyOf(Mode->SelectedDataLayersSet, [](const TWeakObjectPtr<const UDataLayerInstance>& DatalLayerInstance) { return DatalLayerInstance.IsValid() && DatalLayerInstance->CanBeInActorEditorContext() && DatalLayerInstance->IsInActorEditorContext(); })
```

<a id="sym-1024410"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655902::__anon7d899d655a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1842 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655902::__anon7d899d655a02(const TWeakObjectPtr<const UDataLayerInstance>& DatalLayerInstance)
```

Лямбда AST · строки 1842–1844

```
1841 Захват лямбды — []
1843 Возвращает DatalLayerInstance.IsValid() && DatalLayerInstance->CanBeInActorEditorContext() && DatalLayerInstance->IsInActorEditorContext()
```

<a id="sym-1024411"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1851 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655b02()
```

Лямбда AST · строки 1851–1860

```
1850 Захват лямбды — [AllDataLayers]
1852 Вызывает check(!AllDataLayers.IsEmpty())
1854 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClearCurrentDataLayers", "Clear Current Data Layer(s)"));
1855 Перебор — for (const UDataLayerInstance* DataLayer : AllDataLayers)
1857   Вызывает UDataLayerEditorSubsystem::Get()->RemoveFromActorEditorContext(const_cast<UDataLayerInstance*>(DataLayer))
```

<a id="sym-1024412"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1861 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655c02
```

Лямбда AST · строки 1861–1861

```
1861 Захват лямбды — [bHasActorEditorContextDataLayers]
1861 Возвращает bHasActorEditorContextDataLayers
```

<a id="sym-1024413"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1871 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655d02()
```

Лямбда AST · строки 1871–1877

```
1870 Захват лямбды — [AllDataLayers]
1872 Вызывает check(!AllDataLayers.IsEmpty())
1874 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MakeAllDataLayersVisible", "Make All Data Layers Visible"));
1875 Вызывает UDataLayerEditorSubsystem::Get()->MakeAllDataLayersVisible()
```

<a id="sym-1024414"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1878 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655e02
```

Лямбда AST · строки 1878–1878

```
1878 Захват лямбды — [AllDataLayers]
1878 Возвращает !AllDataLayers.IsEmpty()
```

<a id="sym-1024415"></a>

## FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1890 · function

```
FDataLayerMode::RegisterContextMenu::__anon7d899d651a02::__anon7d899d655f02()
```

Лямбда AST · строки 1890–1904

```
1889 Захват лямбды — [ExternalDataLayerAsset]
1891 Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
1892 Объявляет — TArray<UObject*> Objects;
1892 Операция — ;
1893 Перебор — for (UObject* Client : ExternalDataLayerEngineSubsystem.GetClientsForExternalDataLayerAsset(ExternalDataLayerAsset))
1895   Если (UDataAsset* DataAsset = Client->GetTypedOuter<UDataAsset>())
1897     Вызывает Objects.Add(DataAsset)
1900 Если (!Objects.IsEmpty())
1902   Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1024416"></a>

## FDataLayerMode::CreateContextMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1916 · function

```
TSharedPtr<SWidget> FDataLayerMode::CreateContextMenu()
```

AST · строки 1916–1963

```
1918 Вызывает RegisterContextMenu()
1920 Объявляет — FSceneOutlinerItemSelection ItemSelection(SceneOutliner->GetSelection());
1921 Вызывает CacheSelectedItems(ItemSelection)
1923 Объявляет — USceneOutlinerMenuContext* ContextObject = NewObject<USceneOutlinerMenuContext>();
1924 Записывает в ContextObject->SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutliner->AsShared())
1925 Записывает в ContextObject->bShowParentTree значение SceneOutliner->GetSharedData().bShowParentTree
1926 Записывает в ContextObject->NumSelectedItems значение ItemSelection.Num()
1927 Объявляет — FToolMenuContext Context(ContextObject);
1929 Объявляет — FName MenuName = DefaultContextMenuName;
1930 Вызывает SceneOutliner->GetSharedData().ModifyContextMenu.ExecuteIfBound(MenuName, Context)
1933 Объявляет — FDataLayerEditorModule& DataLayerEditorModule = FModuleManager::LoadModuleChecked<FDataLayerEditorModule>("DataLayerEditor");
1934 Объявляет — TArray<FDataLayerEditorModule::FDataLayersMenuExtender>& MenuExtenderDelegates = DataLayerEditorModule.GetAllDataLayersMenuExtenders();
1935 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
1936 Если (!MenuExtenderDelegates.IsEmpty())
1938   Перебор — for (const FDataLayerEditorModule::FDataLayersMenuExtender& MenuExtender : MenuExtenderDelegates)
1940     Если (MenuExtender.IsBound())
1942       Вызывает Extenders.Add(MenuExtender.Execute(Commands.ToSharedRef(), SelectedDataLayersSet, SelectedDataLayerActors))
1945   Если (!Extenders.IsEmpty())
1947     Вызывает Context.AddExtender(FExtender::Combine(Extenders))
1952 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1953 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
1954 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
1956   Если (Section.Blocks.Num() > 0)
1958     Возвращает ToolMenus->GenerateWidget(Menu)
1962 Возвращает nullptr
```

<a id="sym-1024417"></a>

## FDataLayerMode::InitializeViewMenuExtender

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1965 · function

```
void FDataLayerMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 1965–2076

```
1967 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstanceContentToolTip", "When enabled, hides all level instance content."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); bHideLevelInstanceContent = !bHideLevelInstanceContent; Settings->bHideLevelInstanceContent = bHideLevelInstanceContent; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowLevelInstanceContent(!bHideLevelInstanceContent); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bHideLevelInstanceContent; })), NAME_None, EUserInterfaceActionType::ToggleButton ); }))
1994 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHighlightSelectedDataLayers", "Highlight Selected"), LOCTEXT("ToggleHighlightSelectedDataLayersToolTip", "When enabled, highlights Data Layers containing actors that are currently selected."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); bHighlightSelectedDataLayers = !bHighlightSelectedDataLayers; Settings->bHighlightSelectedDataLayers = bHighlightSelectedDataLayers; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetHighlightSelectedDataLayers(bHighlightSelectedDataLayers); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bHighlightSelectedDataLayers; })), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.BeginSection("Advanced", LOCTEXT("ShowAdvancedHeading", "Advanced")); MenuBuilder.AddMenuEntry( LOCTEXT("ToggleAllowRuntimeDataLayerEditing", "Allow Runtime Data Layer Editing"), LOCTEXT("ToggleAllowRuntimeDataLayerEditingToolTip", "When enabled, allows editing of Runtime Data Layers."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr) { const FScopedTransaction Transaction(LOCTEXT("ToggleAllowRuntimeDataLayerEditingTransaction", "Toggle Allow Runtime Data Layer Editing")); WorldDataLayers->SetAllowRuntimeDataLayerEditing(!WorldDataLayers->GetAllowRuntimeDataLayerEditing()); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr; return WorldDataLayers ? WorldDataLayers->GetAllowRuntimeDataLayerEditing() : true; })), NAME_None, EUserInterfaceActionType::ToggleButton ); TArray<UDataLayerInstance*> AllDataLayers; if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetOwningWorld())) { DataLayerManager->ForEachDataLayerInstance([&AllDataLayers](UDataLayerInstance* DataLayer) { AllDataLayers.Add(DataLayer); return true; }); } MenuBuilder.AddMenuEntry( LOCTEXT("ResetDataLayerUserSettings", "Reset User Settings"), LOCTEXT("ResetDataLayerUserSettingsToolTip", "Resets Data Layers User Settings to their initial values."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { const FScopedTransaction Transaction(LOCTEXT("ResetDataLayerUserSettings", "Reset User Settings")); DataLayerEditorSubsystem->ResetUserSettings(); })) ); MenuBuilder.EndSection(); MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World")); MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateRaw(this, &FDataLayerMode::BuildWorldPickerMenu) ); MenuBuilder.EndSection(); }))
```

<a id="sym-1024418"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1968 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1968–1992

```
1967 Захват лямбды — [this]
1969 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstanceContentToolTip", "When enabled, hides all level instance content."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); bHideLevelInstanceContent = !bHideLevelInstanceContent; Settings->bHideLevelInstanceContent = bHideLevelInstanceContent; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetShowLevelInstanceContent(!bHideLevelInstanceContent); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bHideLevelInstanceContent; })), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1024419"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002::__anon7d899d656102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1974 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002::__anon7d899d656102()
```

Лямбда AST · строки 1974–1986

```
1973 Захват лямбды — [this]
1975 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
1976 Записывает в bHideLevelInstanceContent значение !bHideLevelInstanceContent
1977 Записывает в Settings->bHideLevelInstanceContent значение bHideLevelInstanceContent
1978 Вызывает Settings->PostEditChange()
1980 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
1982   Вызывает DataLayerHierarchy->SetShowLevelInstanceContent(!bHideLevelInstanceContent)
1985 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1024420"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002::__anon7d899d656202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1988 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656002::__anon7d899d656202()
```

Лямбда AST · строки 1988–1988

```
1988 Захват лямбды — [this]
1988 Возвращает bHideLevelInstanceContent
```

<a id="sym-1024421"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 1995 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1995–2075

```
1994 Захват лямбды — [this]
1996 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHighlightSelectedDataLayers", "Highlight Selected"), LOCTEXT("ToggleHighlightSelectedDataLayersToolTip", "When enabled, highlights Data Layers containing actors that are currently selected."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>(); bHighlightSelectedDataLayers = !bHighlightSelectedDataLayers; Settings->bHighlightSelectedDataLayers = bHighlightSelectedDataLayers; Settings->PostEditChange(); if (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get())) { DataLayerHierarchy->SetHighlightSelectedDataLayers(bHighlightSelectedDataLayers); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bHighlightSelectedDataLayers; })), NAME_None, EUserInterfaceActionType::ToggleButton )
2020 Вызывает MenuBuilder.BeginSection("Advanced", LOCTEXT("ShowAdvancedHeading", "Advanced"))
2021 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleAllowRuntimeDataLayerEditing", "Allow Runtime Data Layer Editing"), LOCTEXT("ToggleAllowRuntimeDataLayerEditingToolTip", "When enabled, allows editing of Runtime Data Layers."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr) { const FScopedTransaction Transaction(LOCTEXT("ToggleAllowRuntimeDataLayerEditingTransaction", "Toggle Allow Runtime Data Layer Editing")); WorldDataLayers->SetAllowRuntimeDataLayerEditing(!WorldDataLayers->GetAllowRuntimeDataLayerEditing()); } SceneOutliner->FullRefresh(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr; return WorldDataLayers ? WorldDataLayers->GetAllowRuntimeDataLayerEditing() : true; })), NAME_None, EUserInterfaceActionType::ToggleButton )
2044 Объявляет — TArray<UDataLayerInstance*> AllDataLayers;
2045 Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetOwningWorld()))
2047   Вызывает DataLayerManager->ForEachDataLayerInstance([&AllDataLayers](UDataLayerInstance* DataLayer) { AllDataLayers.Add(DataLayer); return true; })
2054 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetDataLayerUserSettings", "Reset User Settings"), LOCTEXT("ResetDataLayerUserSettingsToolTip", "Resets Data Layers User Settings to their initial values."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { const FScopedTransaction Transaction(LOCTEXT("ResetDataLayerUserSettings", "Reset User Settings")); DataLayerEditorSubsystem->ResetUserSettings(); })) )
2065 Вызывает MenuBuilder.EndSection()
2067 Вызывает MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World"))
2069 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateRaw(this, &FDataLayerMode::BuildWorldPickerMenu) )
2074 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1024422"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2001 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656402()
```

Лямбда AST · строки 2001–2013

```
2000 Захват лямбды — [this]
2002 Объявляет — UWorldPartitionEditorPerProjectUserSettings* Settings = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>();
2003 Записывает в bHighlightSelectedDataLayers значение !bHighlightSelectedDataLayers
2004 Записывает в Settings->bHighlightSelectedDataLayers значение bHighlightSelectedDataLayers
2005 Вызывает Settings->PostEditChange()
2007 Если (auto DataLayerHierarchy = StaticCast<FDataLayerHierarchy*>(Hierarchy.Get()))
2009   Вызывает DataLayerHierarchy->SetHighlightSelectedDataLayers(bHighlightSelectedDataLayers)
2012 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1024423"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656502

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2015 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656502()
```

Лямбда AST · строки 2015–2015

```
2015 Захват лямбды — [this]
2015 Возвращает bHighlightSelectedDataLayers
```

<a id="sym-1024424"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656602

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2026 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656602()
```

Лямбда AST · строки 2026–2033

```
2025 Захват лямбды — [this]
2027 Если (AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr)
2029   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleAllowRuntimeDataLayerEditingTransaction", "Toggle Allow Runtime Data Layer Editing"));
2030   Вызывает WorldDataLayers->SetAllowRuntimeDataLayerEditing(!WorldDataLayers->GetAllowRuntimeDataLayerEditing())
2032 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1024425"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656702

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2036 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656702()
```

Лямбда AST · строки 2036–2039

```
2035 Захват лямбды — [this]
2037 Объявляет — const AWorldDataLayers* WorldDataLayers = RepresentingWorld.IsValid() ? RepresentingWorld->GetWorldDataLayers() : nullptr;
2038 Возвращает WorldDataLayers ? WorldDataLayers->GetAllowRuntimeDataLayerEditing() : true
```

<a id="sym-1024426"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656802

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2048 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656802(UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 2048–2051

```
2047 Захват лямбды — [&AllDataLayers]
2049 Вызывает AllDataLayers.Add(DataLayer)
2050 Возвращает true
```

<a id="sym-1024427"></a>

## FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656902

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2059 · function

```
FDataLayerMode::InitializeViewMenuExtender::__anon7d899d656302::__anon7d899d656902()
```

Лямбда AST · строки 2059–2062

```
2058 Захват лямбды — [this]
2060 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetDataLayerUserSettings", "Reset User Settings"));
2061 Вызывает DataLayerEditorSubsystem->ResetUserSettings()
```

<a id="sym-1024428"></a>

## FDataLayerMode::BuildWorldPickerMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2078 · function

```
void FDataLayerMode::BuildWorldPickerMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2078–2116

```
2080 Вызывает MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds"))
2082 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDataLayerMode::OnSelectWorld, TWeakObjectPtr<UWorld>()), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FDataLayerMode::IsWorldChecked, TWeakObjectPtr<UWorld>()) ), NAME_None, EUserInterfaceActionType::RadioButton )
2095 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
2097   Объявляет — UWorld* World = Context.World();
2098   Если (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor))
2100     Вызывает MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDataLayerMode::OnSelectWorld, MakeWeakObjectPtr(World)), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FDataLayerMode::IsWorldChecked, MakeWeakObjectPtr(World)) ), NAME_None, EUserInterfaceActionType::RadioButton )
2115 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1024429"></a>

## FDataLayerMode::OnSelectWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2118 · function

```
void FDataLayerMode::OnSelectWorld(TWeakObjectPtr<UWorld> World)
```

AST · строки 2118–2122

```
2120 Записывает в UserChosenWorld значение World
2121 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1024430"></a>

## FDataLayerMode::IsWorldChecked

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2124 · function

```
bool FDataLayerMode::IsWorldChecked(TWeakObjectPtr<UWorld> World) const
```

AST · строки 2124–2127

```
2126 Возвращает (UserChosenWorld == World) || (World.IsExplicitlyNull() && !UserChosenWorld.IsValid())
```

<a id="sym-1024431"></a>

## FDataLayerMode::CreateHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2129 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FDataLayerMode::CreateHierarchy()
```

AST · строки 2129–2140

```
2131 Объявляет — TUniquePtr<FDataLayerHierarchy> DataLayerHierarchy = FDataLayerHierarchy::Create(this, RepresentingWorld);
2132 Вызывает DataLayerHierarchy->SetShowEditorDataLayers(!bHideEditorDataLayers)
2133 Вызывает DataLayerHierarchy->SetShowRuntimeDataLayers(!bHideRuntimeDataLayers)
2134 Вызывает DataLayerHierarchy->SetShowDataLayerActors(!bHideDataLayerActors)
2135 Вызывает DataLayerHierarchy->SetShowUnloadedActors(!bHideUnloadedActors)
2136 Вызывает DataLayerHierarchy->SetShowOnlySelectedActors(bShowOnlySelectedActors)
2137 Вызывает DataLayerHierarchy->SetHighlightSelectedDataLayers(bHighlightSelectedDataLayers)
2138 Вызывает DataLayerHierarchy->SetShowLevelInstanceContent(!bHideLevelInstanceContent)
2139 Возвращает DataLayerHierarchy
```

<a id="sym-1024432"></a>

## FDataLayerMode::CacheSelectedItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2143 · function

```
void FDataLayerMode::CacheSelectedItems(const FSceneOutlinerItemSelection & Selection)
```

AST · строки 2143–2149

```
2145 Вызывает SelectedDataLayersSet.Empty()
2146 Вызывает SelectedDataLayerActors.Empty()
2147 Вызывает Selection.ForEachItem<FDataLayerTreeItem>([this](const FDataLayerTreeItem& Item) { SelectedDataLayersSet.Add(Item.GetDataLayer()); })
2148 Вызывает Selection.ForEachItem<FDataLayerActorTreeItem>([this](const FDataLayerActorTreeItem& Item) { SelectedDataLayerActors.Add(FSelectedDataLayerActor(Item.GetDataLayer(), Item.GetActor())); })
```

<a id="sym-1024433"></a>

## FDataLayerMode::CacheSelectedItems::__anon7d899d656a02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2147 · function

```
FDataLayerMode::CacheSelectedItems::__anon7d899d656a02(const FDataLayerTreeItem& Item)
```

Лямбда AST · строки 2147–2147

```
2147 Захват лямбды — [this]
2147 Вызывает SelectedDataLayersSet.Add(Item.GetDataLayer())
```

<a id="sym-1024434"></a>

## FDataLayerMode::CacheSelectedItems::__anon7d899d656b02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2148 · function

```
FDataLayerMode::CacheSelectedItems::__anon7d899d656b02(const FDataLayerActorTreeItem& Item)
```

Лямбда AST · строки 2148–2148

```
2148 Захват лямбды — [this]
2148 Вызывает SelectedDataLayerActors.Add(FSelectedDataLayerActor(Item.GetDataLayer(), Item.GetActor()))
```

<a id="sym-1024435"></a>

## FDataLayerMode::OnItemSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2151 · function

```
void FDataLayerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 2151–2172

```
2153 Вызывает CacheSelectedItems(Selection)
2155 Если (DataLayerBrowser)
2157   Вызывает DataLayerBrowser->OnSelectionChanged(SelectedDataLayersSet)
2160 Если (OnItemPicked.IsBound())
2162   Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
2163   Если (SelectedItems.Num() > 0)
2165     Объявляет — auto FirstItem = SelectedItems[0];
2166     Если (FirstItem->CanInteract())
2168       Вызывает OnItemPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-1024436"></a>

## FDataLayerMode::Rebuild

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2174 · function

```
void FDataLayerMode::Rebuild()
```

AST · строки 2174–2189

```
2176 Записывает в FilteredDataLayerCount значение 0
2177 Вызывает ApplicableDataLayers.Empty()
2178 Вызывает ChooseRepresentingWorld()
2179 Записывает в Hierarchy значение CreateHierarchy()
2182 Объявляет — const bool bShowDeleteButtonColumn = !bHideDataLayerActors && RepresentingWorld.IsValid() && !RepresentingWorld->IsPlayInEditor();
2183 Вызывает SceneOutliner->SetColumnVisibility(FDataLayerOutlinerDeleteButtonColumn::GetID(), bShowDeleteButtonColumn)
2185 Если (DataLayerBrowser)
2187   Вызывает DataLayerBrowser->OnSelectionChanged(SelectedDataLayersSet)
```

<a id="sym-1024437"></a>

## FDataLayerMode::ChooseRepresentingWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2191 · function

```
void FDataLayerMode::ChooseRepresentingWorld()
```

AST · строки 2191–2256

```
2195 Записывает в RepresentingWorld значение nullptr
2198 Если (SpecifiedWorldToDisplay.IsValid())
2200   Записывает в RepresentingWorld значение SpecifiedWorldToDisplay.Get()
2205 Если (!RepresentingWorld.IsValid() && UserChosenWorld.IsValid())
2207   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
2209     Если (UserChosenWorld.Get() == Context.World())
2211       Записывает в RepresentingWorld значение UserChosenWorld.Get()
2212       Выходит из ближайшего цикла или switch — break;
2218 Если (!RepresentingWorld.IsValid())
2221   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
2223     Объявляет — UWorld* World = Context.World();
2224     Если (World && Context.WorldType == EWorldType::PIE)
2226       Если (World->GetNetMode() == NM_Standalone)
2228         Записывает в RepresentingWorld значение World
2229         Выходит из ближайшего цикла или switch — break;
2231       Иначе
2231         Если (World->GetNetMode() == NM_Client && Context.PIEInstance == 2)
2233           Записывает в RepresentingWorld значение World
2234           Выходит из ближайшего цикла или switch — break;
2240 Если (RepresentingWorld == nullptr)
2243   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
2245     Если (Context.WorldType == EWorldType::PIE)
2247       Записывает в RepresentingWorld значение Context.World()
2248       Выходит из ближайшего цикла или switch — break;
2250     Иначе
2250       Если (Context.WorldType == EWorldType::Editor)
2252         Записывает в RepresentingWorld значение Context.World()
```

<a id="sym-1024438"></a>

## FDataLayerMode::ShouldExpandDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2258 · function

```
bool FDataLayerMode::ShouldExpandDataLayer(const UDataLayerInstance * DataLayer) const
```

AST · строки 2258–2272

```
2260 Если (bHighlightSelectedDataLayers || bShowOnlySelectedActors)
2262   Если (DataLayer)
2264     Если ((bShowOnlySelectedActors && DataLayerEditorSubsystem->DoesDataLayerContainSelectedActors(DataLayer)) || (ContainsSelectedChildDataLayer(DataLayer) && !DataLayer->GetChildren().IsEmpty()))
2267       Возвращает true
2271 Возвращает false
```

<a id="sym-1024439"></a>

## FDataLayerMode::ContainsSelectedChildDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2274 · function

```
bool FDataLayerMode::ContainsSelectedChildDataLayer(const UDataLayerInstance * DataLayer) const
```

AST · строки 2274–2291

```
2276 Если (DataLayer)
2278   Объявляет — bool bFoundSelected = false;
2279   Вызывает DataLayer->ForEachChild([this, &bFoundSelected](const UDataLayerInstance* Child) { if (DataLayerEditorSubsystem->DoesDataLayerContainSelectedActors(Child) || ContainsSelectedChildDataLayer(Child)) { bFoundSelected = true; return false; } return true; })
2288   Возвращает bFoundSelected
2290 Возвращает false
```

<a id="sym-1024440"></a>

## FDataLayerMode::ContainsSelectedChildDataLayer::__anon7d899d656c02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2280 · function

```
FDataLayerMode::ContainsSelectedChildDataLayer::__anon7d899d656c02(const UDataLayerInstance* Child)
```

Лямбда AST · строки 2280–2287

```
2279 Захват лямбды — [this, &bFoundSelected]
2281 Если (DataLayerEditorSubsystem->DoesDataLayerContainSelectedActors(Child) || ContainsSelectedChildDataLayer(Child))
2283   Записывает в bFoundSelected значение true
2284   Возвращает false
2286 Возвращает true
```

<a id="sym-1024441"></a>

## FDataLayerMode::CreateShowOnlySelectedActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2293 · function

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateShowOnlySelectedActorsFilter()
```

AST · строки 2293–2300

```
2295 Объявляет — auto IsActorSelected = [](const AActor* InActor, const UDataLayerInstance* InDataLayer) { return InActor && InActor->IsSelected(); };
2299 Возвращает MakeShareable(new FDataLayerActorFilter(FDataLayerActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FDataLayerActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected)))
```

<a id="sym-1024442"></a>

## FDataLayerMode::CreateShowOnlySelectedActorsFilter::__anon7d899d656d02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2296 · function

```
FDataLayerMode::CreateShowOnlySelectedActorsFilter::__anon7d899d656d02(const AActor* InActor, const UDataLayerInstance* InDataLayer)
```

Лямбда AST · строки 2296–2298

```
2295 Захват лямбды — []
2297 Возвращает InActor && InActor->IsSelected()
```

<a id="sym-1024443"></a>

## FDataLayerMode::SynchronizeSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2302 · function

```
void FDataLayerMode::SynchronizeSelection()
```

AST · строки 2302–2334

```
2304 Если (!bShowOnlySelectedActors && !bHighlightSelectedDataLayers)
2306   Завершает вызов без значения
2309 Объявляет — TArray<AActor*> Actors;
2310 Объявляет — TSet<const UDataLayerInstance*> ActorDataLayersIncludingParents;
2311 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(Actors)
2312 Перебор — for (const AActor* Actor : Actors)
2314   Объявляет — TArray<const UDataLayerInstance*> ActorDataLayers = Actor->GetDataLayerInstances();
2315   Перебор — for (const UDataLayerInstance* DataLayer : ActorDataLayers)
2317     Объявляет — const UDataLayerInstance* CurrentDataLayer = DataLayer;
2318     Цикл с условием — while (CurrentDataLayer)
2320       Объявляет — bool bIsAlreadyInSet = false;
2321       Вызывает ActorDataLayersIncludingParents.Add(CurrentDataLayer, &bIsAlreadyInSet)
2322       Если (!bIsAlreadyInSet)
2324         Объявляет — FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(CurrentDataLayer, false);
2325         Если (TreeItem && ShouldExpandDataLayer(CurrentDataLayer))
2327           Вызывает SceneOutliner->SetItemExpansion(TreeItem, true)
2330       Записывает в CurrentDataLayer значение CurrentDataLayer->GetParent()
```

<a id="sym-1024444"></a>

## FDataLayerMode::OnPostLoadMapWithWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2336 · function

```
void FDataLayerMode::OnPostLoadMapWithWorld(UWorld * World)
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2336–2339

```
2338 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1024445"></a>

## FDataLayerMode::OnLevelSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2341 · function

```
void FDataLayerMode::OnLevelSelectionChanged(UObject * Obj)
```

AST · строки 2341–2349

```
2343 Если (!bShowOnlySelectedActors && !bHighlightSelectedDataLayers)
2345   Завершает вызов без значения
2348 Вызывает RefreshSelection()
```

<a id="sym-1024446"></a>

## FDataLayerMode::RefreshSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2351 · function

```
void FDataLayerMode::RefreshSelection()
```

AST · строки 2351–2355

```
2353 Вызывает SceneOutliner->FullRefresh()
2354 Вызывает SceneOutliner->RefreshSelection()
```

<a id="sym-1024447"></a>

## FDataLayerPickingMode::FDataLayerPickingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2361 · function

```
FDataLayerPickingMode::FDataLayerPickingMode(const FDataLayerModeParams & Params)
```

AST · строки 2361–2367

```
2362 Инициализирует — : FDataLayerMode(Params)
2364 Записывает в bHideDataLayerActors значение true
2365 Вызывает Rebuild()
2366 Вызывает SceneOutliner->ExpandAll()
```

<a id="sym-1024448"></a>

## FDataLayerPickingMode::CreateDataLayerPickerWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2369 · function

```
TSharedRef<SWidget> FDataLayerPickingMode::CreateDataLayerPickerWidget(FOnDataLayerInstancePicked OnDataLayerInstancePicked,FOnShouldFilterDataLayerInstance OnShouldFilterDataLayerInstance)
```

AST · строки 2369–2407

```
2372 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
2373 Записывает в InitOptions.bShowHeaderRow значение false
2374 Записывает в InitOptions.bShowParentTree значение true
2375 Записывает в InitOptions.bShowCreateNewFolder значение false
2376 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
2377 Если (OnShouldFilterDataLayerInstance.IsBound())
2379   Вызывает InitOptions.Filters->AddFilterPredicate<FDataLayerTreeItem>(FDataLayerTreeItem::FFilterPredicate::CreateLambda([OnShouldFilterDataLayerInstance](const UDataLayerInstance* DataLayerInstance) { return !OnShouldFilterDataLayerInstance.Execute(DataLayerInstance); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass)
2381 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 2))
2382 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([OnDataLayerInstancePicked](SSceneOutliner* Outliner) { return new FDataLayerPickingMode(FDataLayerModeParams(Outliner, nullptr, nullptr, FOnSceneOutlinerItemPicked::CreateLambda([OnDataLayerInstancePicked](const FSceneOutlinerTreeItemRef& NewParent) { FDataLayerTreeItem* DataLayerItem = NewParent->CastTo<FDataLayerTreeItem>(); if (UDataLayerInstance* DataLayer = DataLayerItem ? DataLayerItem->GetDataLayer() : nullptr) { OnDataLayerInstancePicked.ExecuteIfBound(DataLayer); } FSlateApplication::Get().DismissAllMenus(); }))); })
2395 Объявляет — TSharedRef<SDataLayerOutliner> Outliner = SNew(SDataLayerOutliner, InitOptions).IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute());
2396 Объявляет — TSharedRef<SWidget> DataLayerPickerWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) [ Outliner ];
2404 Вызывает Outliner->ExpandAll()
2406 Возвращает DataLayerPickerWidget
```

<a id="sym-1024449"></a>

## FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656e02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2379 · function

```
FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656e02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 2379–2379

```
2379 Захват лямбды — [OnShouldFilterDataLayerInstance]
2379 Возвращает !OnShouldFilterDataLayerInstance.Execute(DataLayerInstance)
```

<a id="sym-1024450"></a>

## FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656f02

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2383 · function

```
FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656f02(SSceneOutliner* Outliner)
```

Лямбда AST · строки 2383–2393

```
2382 Захват лямбды — [OnDataLayerInstancePicked]
2384 Возвращает new FDataLayerPickingMode(FDataLayerModeParams(Outliner, nullptr, nullptr, FOnSceneOutlinerItemPicked::CreateLambda([OnDataLayerInstancePicked](const FSceneOutlinerTreeItemRef& NewParent) { FDataLayerTreeItem* DataLayerItem = NewParent->CastTo<FDataLayerTreeItem>(); if (UDataLayerInstance* DataLayer = DataLayerItem ? DataLayerItem->GetDataLayer() : nullptr) { OnDataLayerInstancePicked.ExecuteIfBound(DataLayer); } FSlateApplication::Get().DismissAllMenus(); })))
```

<a id="sym-1024451"></a>

## FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656f02::__anon7d899d657002

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2385 · function

```
FDataLayerPickingMode::CreateDataLayerPickerWidget::__anon7d899d656f02::__anon7d899d657002(const FSceneOutlinerTreeItemRef& NewParent)
```

Лямбда AST · строки 2385–2392

```
2384 Захват лямбды — [OnDataLayerInstancePicked]
2386 Объявляет — FDataLayerTreeItem* DataLayerItem = NewParent->CastTo<FDataLayerTreeItem>();
2387 Если (UDataLayerInstance* DataLayer = DataLayerItem ? DataLayerItem->GetDataLayer() : nullptr)
2389   Вызывает OnDataLayerInstancePicked.ExecuteIfBound(DataLayer)
2391 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1024452"></a>

## FDataLayerPickingMode::OnItemSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.cpp, строка 2409 · function

```
void FDataLayerPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 2409–2430

```
2411 Если (OnItemPicked.IsBound())
2413   Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
2414   Если (SelectedItems.Num() > 0)
2416     Объявляет — auto FirstItem = SelectedItems[0];
2417     Если (FirstItem->CanInteract())
2419       Если (const FDataLayerTreeItem* DataLayerItem = FirstItem->CastTo<FDataLayerTreeItem>())
2421         Объявляет — UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer();
2422         Если (DataLayerInstance && !DataLayerInstance->IsReadOnly())
2424           Вызывает OnItemPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-1024453"></a>

## FDataLayerModeParams::FDataLayerModeParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 49 · function

```
FDataLayerModeParams::FDataLayerModeParams()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1024454"></a>

## FDataLayerModeParams::FDataLayerModeParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 51 · prototype

```
FDataLayerModeParams::FDataLayerModeParams(SSceneOutliner * InSceneOutliner,SDataLayerBrowser * InDataLayerBrowser,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay=nullptr,FOnSceneOutlinerItemPicked InOnItemPicked=FOnSceneOutlinerItemPicked ())
```

[Разбор связанной реализации](symbols-1025.md#sym-1024276)

<a id="sym-1024455"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 60 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDataLayerInstancePicked,UDataLayerInstance *)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataLayerInstancePicked,UDataLayerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1024456"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 63 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterDataLayerInstance,const UDataLayerInstance *)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterDataLayerInstance,const UDataLayerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1024457"></a>

## FDataLayerMode::FDataLayerMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 75 · prototype

```
FDataLayerMode::FDataLayerMode(const FDataLayerModeParams & Params)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024277)

<a id="sym-1024458"></a>

## FDataLayerMode::~FDataLayerMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 76 · prototype

```
FDataLayerMode::~FDataLayerMode()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024285)

<a id="sym-1024459"></a>

## FDataLayerMode::Rebuild

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 78 · prototype

```
void FDataLayerMode::Rebuild()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024436)

<a id="sym-1024460"></a>

## FDataLayerMode::CreateContextMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 79 · prototype

```
TSharedPtr<SWidget> FDataLayerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024416)

<a id="sym-1024461"></a>

## FDataLayerMode::InitializeViewMenuExtender

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 80 · prototype

```
void FDataLayerMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024417)

<a id="sym-1024462"></a>

## FDataLayerMode::GetTypeSortPriority

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 81 · prototype

```
int32 FDataLayerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024294)

<a id="sym-1024463"></a>

## FDataLayerMode::GetSelectionMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 82 · function

```
ESelectionMode::Type FDataLayerMode::GetSelectionMode() const
```

AST · строки 82–82

```
82 Возвращает ESelectionMode::Multi
```

<a id="sym-1024464"></a>

## FDataLayerMode::SupportsKeyboardFocus

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 83 · function

```
bool FDataLayerMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-1024465"></a>

## FDataLayerMode::IsInteractive

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 84 · function

```
bool FDataLayerMode::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1024466"></a>

## FDataLayerMode::CanRename

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 85 · function

```
bool FDataLayerMode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1024467"></a>

## FDataLayerMode::CanRenameItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 86 · prototype

```
bool FDataLayerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024295)

<a id="sym-1024468"></a>

## FDataLayerMode::CanCustomizeToolbar

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 87 · function

```
bool FDataLayerMode::CanCustomizeToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1024469"></a>

## FDataLayerMode::ShowStatusBar

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 88 · function

```
bool FDataLayerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-1024470"></a>

## FDataLayerMode::ShowViewButton

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 89 · function

```
bool FDataLayerMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-1024471"></a>

## FDataLayerMode::ShowFilterOptions

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 90 · function

```
bool FDataLayerMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-1024472"></a>

## FDataLayerMode::GetStatusText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 91 · prototype

```
FText FDataLayerMode::GetStatusText() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024296)

<a id="sym-1024473"></a>

## FDataLayerMode::GetStatusTextColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 92 · function

```
FSlateColor FDataLayerMode::GetStatusTextColor() const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1024474"></a>

## FDataLayerMode::GetRootObject

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 93 · prototype

```
FFolder::FRootObject FDataLayerMode::GetRootObject() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024297)

<a id="sym-1024475"></a>

## FDataLayerMode::SynchronizeSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 95 · prototype

```
void FDataLayerMode::SynchronizeSelection()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024443)

<a id="sym-1024476"></a>

## FDataLayerMode::OnItemDoubleClick

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 96 · prototype

```
void FDataLayerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024302)

<a id="sym-1024477"></a>

## FDataLayerMode::OnItemAdded

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 97 · prototype

```
void FDataLayerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024299)

<a id="sym-1024478"></a>

## FDataLayerMode::OnItemRemoved

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 98 · prototype

```
void FDataLayerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024300)

<a id="sym-1024479"></a>

## FDataLayerMode::OnItemPassesFilters

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 99 · prototype

```
void FDataLayerMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024301)

<a id="sym-1024480"></a>

## FDataLayerMode::OnKeyDown

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 100 · prototype

```
FReply FDataLayerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024305)

<a id="sym-1024481"></a>

## FDataLayerMode::OnItemSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 101 · prototype

```
void FDataLayerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024435)

<a id="sym-1024482"></a>

## FDataLayerMode::CanSupportDragAndDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 103 · function

```
bool FDataLayerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1024483"></a>

## FDataLayerMode::ParseDragDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 104 · prototype

```
bool FDataLayerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024306)

<a id="sym-1024484"></a>

## FDataLayerMode::ValidateDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 105 · prototype

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024308)

<a id="sym-1024485"></a>

## FDataLayerMode::OnDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 106 · prototype

```
void FDataLayerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024324)

<a id="sym-1024486"></a>

## FDataLayerMode::CreateDragDropOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 107 · prototype

```
TSharedPtr<FDragDropOperation> FDataLayerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024331)

<a id="sym-1024487"></a>

## FDataLayerMode::OnDragOverItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 108 · prototype

```
FReply FDataLayerMode::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024326)

<a id="sym-1024488"></a>

## FDataLayerMode::DeleteItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 110 · prototype

```
void FDataLayerMode::DeleteItems(const TArray<TWeakPtr<ISceneOutlinerTreeItem>> & Items)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024303)

<a id="sym-1024489"></a>

## FDataLayerMode::GetDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 111 · prototype

```
SDataLayerBrowser * FDataLayerMode::GetDataLayerBrowser() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024298)

<a id="sym-1024490"></a>

## FDataLayerMode::BuildWorldPickerMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 113 · prototype

```
void FDataLayerMode::BuildWorldPickerMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024428)

<a id="sym-1024491"></a>

## FDataLayerMode::CreateHierarchy

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 116 · prototype

```
TUniquePtr<ISceneOutlinerHierarchy> FDataLayerMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024431)

<a id="sym-1024492"></a>

## FDataLayerMode::RegisterContextMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 138 · prototype

```
void FDataLayerMode::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024345)

Комментарий исходника

```
Private Helpers
```

<a id="sym-1024493"></a>

## FDataLayerMode::ChooseRepresentingWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 139 · prototype

```
void FDataLayerMode::ChooseRepresentingWorld()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024437)

<a id="sym-1024494"></a>

## FDataLayerMode::OnSelectWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 140 · prototype

```
void FDataLayerMode::OnSelectWorld(TWeakObjectPtr<UWorld> World)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024429)

<a id="sym-1024495"></a>

## FDataLayerMode::IsWorldChecked

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 141 · prototype

```
bool FDataLayerMode::IsWorldChecked(TWeakObjectPtr<UWorld> World) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024430)

<a id="sym-1024496"></a>

## FDataLayerMode::GetDataLayerActorPairsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 142 · prototype

```
TArray<FDataLayerActorMoveElement> FDataLayerMode::GetDataLayerActorPairsFromOperation(const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024320)

<a id="sym-1024497"></a>

## FDataLayerMode::GetActorsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 143 · prototype

```
TArray<AActor * > FDataLayerMode::GetActorsFromOperation(const FDragDropOperation & Operation,bool bOnlyFindFirst=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024321)

<a id="sym-1024498"></a>

## FDataLayerMode::GetDataLayerInstancesFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 144 · prototype

```
TArray<UDataLayerInstance * > FDataLayerMode::GetDataLayerInstancesFromOperation(const FDragDropOperation & Operation,bool bOnlyFindFirst=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024317)

<a id="sym-1024499"></a>

## FDataLayerMode::GetDataLayerAssetsFromOperation

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 145 · prototype

```
TArray<const UDataLayerAsset * > FDataLayerMode::GetDataLayerAssetsFromOperation(const FDragDropOperation & InDragDrop,bool bOnlyFindFirst=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024319)

<a id="sym-1024500"></a>

## FDataLayerMode::GetSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 146 · prototype

```
TArray<UDataLayerInstance * > FDataLayerMode::GetSelectedDataLayers(SSceneOutliner * InSceneOutliner) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024336)

<a id="sym-1024501"></a>

## FDataLayerMode::SetParentDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 147 · prototype

```
void FDataLayerMode::SetParentDataLayer(const TArray<UDataLayerInstance * > DataLayers,UDataLayerInstance * ParentDataLayer) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024327)

<a id="sym-1024502"></a>

## FDataLayerMode::OnLevelSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 148 · prototype

```
void FDataLayerMode::OnLevelSelectionChanged(UObject * Obj)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024445)

<a id="sym-1024503"></a>

## FDataLayerMode::OnPostLoadMapWithWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 149 · prototype

```
void FDataLayerMode::OnPostLoadMapWithWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024444)

<a id="sym-1024504"></a>

## FDataLayerMode::CreateDataLayerPicker

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 150 · prototype

```
void FDataLayerMode::CreateDataLayerPicker(UToolMenu * InMenu,FOnDataLayerInstancePicked OnDataLayerInstancePicked,FOnShouldFilterDataLayerInstance OnShouldFilterDataLayerInstance,bool bInShowRoot=false)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024339)

<a id="sym-1024505"></a>

## FDataLayerMode::ShouldExpandDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 151 · prototype

```
bool FDataLayerMode::ShouldExpandDataLayer(const UDataLayerInstance * DataLayer) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024438)

<a id="sym-1024506"></a>

## FDataLayerMode::ContainsSelectedChildDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 152 · prototype

```
bool FDataLayerMode::ContainsSelectedChildDataLayer(const UDataLayerInstance * DataLayer) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024439)

<a id="sym-1024507"></a>

## FDataLayerMode::DeleteDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 153 · prototype

```
void FDataLayerMode::DeleteDataLayers(const TArray<UDataLayerInstance * > & InDataLayersToDelete)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024304)

<a id="sym-1024508"></a>

## FDataLayerMode::RefreshSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 154 · prototype

```
void FDataLayerMode::RefreshSelection()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024446)

<a id="sym-1024509"></a>

## FDataLayerMode::CacheSelectedItems

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 155 · prototype

```
void FDataLayerMode::CacheSelectedItems(const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024432)

<a id="sym-1024510"></a>

## FDataLayerMode::GetOwningWorld

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 156 · prototype

```
UWorld * FDataLayerMode::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024341)

<a id="sym-1024511"></a>

## FDataLayerMode::GetOwningWorldAWorldDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 157 · prototype

```
AWorldDataLayers * FDataLayerMode::GetOwningWorldAWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024342)

<a id="sym-1024512"></a>

## FDataLayerMode::GetWorldDataLayersFromTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 158 · prototype

```
AWorldDataLayers * FDataLayerMode::GetWorldDataLayersFromTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024310)

<a id="sym-1024513"></a>

## FDataLayerMode::GetDataLayerInstanceFromTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 159 · prototype

```
UDataLayerInstance * FDataLayerMode::GetDataLayerInstanceFromTreeItem(const ISceneOutlinerTreeItem & TreeItem) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024309)

<a id="sym-1024514"></a>

## FDataLayerMode::ValidateActorDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 160 · prototype

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateActorDrop(const ISceneOutlinerTreeItem & DropTarget,TArray<AActor * > PayloadActors,bool bMoveOperation=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024307)

<a id="sym-1024515"></a>

## FDataLayerMode::ValidateDataLayerAssetDrop

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 161 · prototype

```
FSceneOutlinerDragValidationInfo FDataLayerMode::ValidateDataLayerAssetDrop(const ISceneOutlinerTreeItem & DropTarget,const TArray<const UDataLayerAsset * > & DataLayerAssetsToDrop,bool bIsMovingDataLayerInstances=false) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024312)

<a id="sym-1024516"></a>

## FDataLayerMode::CanReferenceDataLayerAssets

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 162 · prototype

```
bool FDataLayerMode::CanReferenceDataLayerAssets(const AWorldDataLayers * InWorldDataLayers,const TArray<const UDataLayerAsset * > & InReferencedDataLayerAssets,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024311)

<a id="sym-1024517"></a>

## FDataLayerMode::OnDataLayerAssetDropped

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 163 · prototype

```
void FDataLayerMode::OnDataLayerAssetDropped(const TArray<const UDataLayerAsset * > & DroppedDataLayerAsset,ISceneOutlinerTreeItem & DropTarget) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024325)

<a id="sym-1024518"></a>

## FDataLayerMode::CreateShowOnlySelectedActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 166 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateShowOnlySelectedActorsFilter()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024441)

Комментарий исходника

```
Filter factories
```

<a id="sym-1024519"></a>

## FDataLayerMode::CreateHideEditorDataLayersFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 167 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideEditorDataLayersFilter()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024286)

<a id="sym-1024520"></a>

## FDataLayerMode::CreateHideRuntimeDataLayersFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 168 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideRuntimeDataLayersFilter()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024288)

<a id="sym-1024521"></a>

## FDataLayerMode::CreateHideDataLayerActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 169 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideDataLayerActorsFilter()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024290)

<a id="sym-1024522"></a>

## FDataLayerMode::CreateHideUnloadedActorsFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 170 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideUnloadedActorsFilter()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024292)

<a id="sym-1024523"></a>

## FDataLayerMode::CreateHideLevelInstancesFilter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 171 · prototype

```
TSharedRef<FSceneOutlinerFilter> FDataLayerMode::CreateHideLevelInstancesFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1024524"></a>

## FDataLayerMode::FindInContentBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 176 · prototype

```
void FDataLayerMode::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024343)

Комментарий исходника

```
Delegate to handle "Find in Content Browser" context menu option
```

<a id="sym-1024525"></a>

## FDataLayerMode::CanFindInContentBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 178 · prototype

```
bool FDataLayerMode::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024344)

Комментарий исходника

```
Delegate to handle enabling the "Find in Content Browser" context menu option
```

<a id="sym-1024526"></a>

## FDataLayerPickingMode::FDataLayerPickingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 206 · prototype

```
FDataLayerPickingMode::FDataLayerPickingMode(const FDataLayerModeParams & Params)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024447)

<a id="sym-1024527"></a>

## FDataLayerPickingMode::CreateContextMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 207 · function

```
TSharedPtr<SWidget> FDataLayerPickingMode::CreateContextMenu()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 207–207

```
207 Возвращает nullptr
```

<a id="sym-1024528"></a>

## FDataLayerPickingMode::ShowStatusBar

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 208 · function

```
bool FDataLayerPickingMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-1024529"></a>

## FDataLayerPickingMode::ShowViewButton

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 209 · function

```
bool FDataLayerPickingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-1024530"></a>

## FDataLayerPickingMode::ShowFilterOptions

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 210 · function

```
bool FDataLayerPickingMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 210–210

```
210 Возвращает false
```

<a id="sym-1024531"></a>

## FDataLayerPickingMode::SupportsKeyboardFocus

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 211 · function

```
bool FDataLayerPickingMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–211

```
211 Возвращает false
```

<a id="sym-1024532"></a>

## FDataLayerPickingMode::CanRename

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 212 · function

```
bool FDataLayerPickingMode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-1024533"></a>

## FDataLayerPickingMode::CanRenameItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 213 · function

```
bool FDataLayerPickingMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–213

```
213 Возвращает false
```

<a id="sym-1024534"></a>

## FDataLayerPickingMode::CanCustomizeToolbar

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 214 · function

```
bool FDataLayerPickingMode::CanCustomizeToolbar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-1024535"></a>

## FDataLayerPickingMode::OnItemDoubleClick

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 215 · function

```
void FDataLayerPickingMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1024536"></a>

## FDataLayerPickingMode::OnKeyDown

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 216 · function

```
FReply FDataLayerPickingMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает FReply::Unhandled()
```

<a id="sym-1024537"></a>

## FDataLayerPickingMode::OnItemSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 217 · prototype

```
void FDataLayerPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024452)

<a id="sym-1024538"></a>

## FDataLayerPickingMode::SynchronizeSelection

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 218 · function

```
void FDataLayerPickingMode::SynchronizeSelection()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1024539"></a>

## FDataLayerPickingMode::CreateDataLayerPickerWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerMode.h, строка 220 · prototype

```
TSharedRef<SWidget> FDataLayerPickingMode::CreateDataLayerPickerWidget(FOnDataLayerInstancePicked OnDataLayerInstancePicked,FOnShouldFilterDataLayerInstance OnShouldFilterDataLayerInstance=FOnShouldFilterDataLayerInstance ())
```

[Разбор связанной реализации](symbols-1025.md#sym-1024448)

<a id="sym-1024540"></a>

## FDataLayerNameEditSink::GetSupportedClass

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerNameEditSink.h, строка 14 · function

```
UClass * FDataLayerNameEditSink::GetSupportedClass() const
```

Возвращает результат UDataLayerInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UDataLayerInstance::StaticClass()
```

<a id="sym-1024541"></a>

## FDataLayerNameEditSink::GetObjectDisplayName

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerNameEditSink.h, строка 19 · function

```
FText FDataLayerNameEditSink::GetObjectDisplayName(UObject * Object) const
```

AST · строки 19–33

```
21 Объявляет — UDataLayerInstance* DataLayerInstance = CastChecked<UDataLayerInstance>(Object);
22 Если (DataLayerInstance->CanEditDataLayerShortName())
24   Возвращает FText::Format(FText::FromString("{0}"), FText::FromString(DataLayerInstance->GetDataLayerShortName()))
27 Объявляет — UDataLayerInstanceWithAsset* DataLayerWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance);
28 Если (DataLayerWithAsset && !DataLayerWithAsset->GetAsset())
30   Возвращает FText::FromString(TEXT("Unknown"))
32 Возвращает FText::Format(FText::FromString("{0} ({1})"), FText::FromString(DataLayerInstance->GetDataLayerShortName()), FText::FromString(DataLayerInstance->GetDataLayerFullName()))
```

<a id="sym-1024542"></a>

## FDataLayerNameEditSink::IsObjectDisplayNameReadOnly

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerNameEditSink.h, строка 35 · function

```
bool FDataLayerNameEditSink::IsObjectDisplayNameReadOnly(UObject * Object) const
```

AST · строки 35–39

```
37 Объявляет — UDataLayerInstance* DataLayerInstance = CastChecked<UDataLayerInstance>(Object);
38 Возвращает !DataLayerInstance->CanEditDataLayerShortName() || DataLayerInstance->IsReadOnly()
```

<a id="sym-1024543"></a>

## FDataLayerNameEditSink::SetObjectDisplayName

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerNameEditSink.h, строка 41 · function

```
bool FDataLayerNameEditSink::SetObjectDisplayName(UObject * Object,FString DisplayName)
```

AST · строки 41–55

```
43 Объявляет — UDataLayerInstance* DataLayerInstance = CastChecked<UDataLayerInstance>(Object);
44 Если (DataLayerInstance->CanEditDataLayerShortName())
46   Если (!DisplayName.Equals(DataLayerInstance->GetDataLayerShortName(), ESearchCase::CaseSensitive))
48     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DataLayerNameEditSinkRenameDataLayerTransaction", "Rename Data Layer"));
50     Возвращает UDataLayerEditorSubsystem::Get()->SetDataLayerShortName(DataLayerInstance, DisplayName)
54 Возвращает false
```

<a id="sym-1024544"></a>

## FDataLayerNameEditSink::GetObjectNameTooltip

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerNameEditSink.h, строка 57 · function

```
FText FDataLayerNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

AST · строки 57–60

```
59 Возвращает IsObjectDisplayNameReadOnly(Object) ? LOCTEXT("NonEditableDataLayerLabel_TooltipFmt", "Data Layer Name") : FText::Format(LOCTEXT("EditableDataLayerLabel_TooltipFmt", "Rename the selected {0}"), FText::FromString(Object->GetClass()->GetName()))
```

<a id="sym-1024545"></a>

## FDataLayerOutlinerDebugColorColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.cpp, строка 15 · function

```
FName FDataLayerOutlinerDebugColorColumn::GetID()
```

AST · строки 15–19

```
17 Объявляет — static FName DataLayeDebugColor("Debug Color");
18 Возвращает DataLayeDebugColor
```

<a id="sym-1024546"></a>

## FDataLayerOutlinerDebugColorColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.cpp, строка 21 · function

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerDebugColorColumn::ConstructHeaderRowColumn()
```

AST · строки 21–29

```
23 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(20.f) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(SSpacer) ]
```

<a id="sym-1024547"></a>

## FDataLayerOutlinerDebugColorColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.cpp, строка 31 · function

```
const TSharedRef<SWidget> FDataLayerOutlinerDebugColorColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 31–51

```
33 Если (TreeItem->IsA<FDataLayerTreeItem>())
35   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .ColorAndOpacity_Lambda([TreeItem]() { FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>(); UDataLayerInstance* DataLayerInstance = DataLayerTreeItem ? DataLayerTreeItem->GetDataLayer() : nullptr; return DataLayerInstance ? DataLayerInstance->GetDebugColor() : FColor::Black; }) .Image(FAppStyle::Get().GetBrush("Level.ColorIcon")) ]
50 Возвращает SNullWidget::NullWidget
```

<a id="sym-1024548"></a>

## FDataLayerOutlinerDebugColorColumn::ConstructRowWidget::__anon3def69e60102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.cpp, строка 42 · function

```
FDataLayerOutlinerDebugColorColumn::ConstructRowWidget::__anon3def69e60102()
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [TreeItem]
43 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>();
44 Объявляет — UDataLayerInstance* DataLayerInstance = DataLayerTreeItem ? DataLayerTreeItem->GetDataLayer() : nullptr;
45 Возвращает DataLayerInstance ? DataLayerInstance->GetDebugColor() : FColor::Black
```

<a id="sym-1024549"></a>

## FDataLayerOutlinerDebugColorColumn::FDataLayerOutlinerDebugColorColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 19 · function

```
FDataLayerOutlinerDebugColorColumn::FDataLayerOutlinerDebugColorColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 19–19

```
19 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
19 Пустое тело функции.
```

<a id="sym-1024550"></a>

## FDataLayerOutlinerDebugColorColumn::~FDataLayerOutlinerDebugColorColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 20 · prototype

```
FDataLayerOutlinerDebugColorColumn::~FDataLayerOutlinerDebugColorColumn()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024551"></a>

## FDataLayerOutlinerDebugColorColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 21 · prototype

```
FName FDataLayerOutlinerDebugColorColumn::GetID()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024545)

<a id="sym-1024552"></a>

## FDataLayerOutlinerDebugColorColumn::GetColumnID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 25 · function

```
FName FDataLayerOutlinerDebugColorColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetID()
```

<a id="sym-1024553"></a>

## FDataLayerOutlinerDebugColorColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 26 · prototype

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerDebugColorColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024546)

<a id="sym-1024554"></a>

## FDataLayerOutlinerDebugColorColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 27 · prototype

```
const TSharedRef<SWidget> FDataLayerOutlinerDebugColorColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024547)

<a id="sym-1024555"></a>

## FDataLayerOutlinerDebugColorColumn::SupportsSorting

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDebugColorColumn.h, строка 28 · function

```
bool FDataLayerOutlinerDebugColorColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1024556"></a>

## FDataLayerOutlinerDeleteButtonColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.cpp, строка 36 · function

```
FName FDataLayerOutlinerDeleteButtonColumn::GetID()
```

AST · строки 36–40

```
38 Объявляет — static FName DataLayeDeleteButton("Remove Actor");
39 Возвращает DataLayeDeleteButton
```

<a id="sym-1024557"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.cpp, строка 42 · function

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerDeleteButtonColumn::ConstructHeaderRowColumn()
```

AST · строки 42–50

```
44 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(40.f) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(SSpacer) ]
```

<a id="sym-1024558"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.cpp, строка 52 · function

```
const TSharedRef<SWidget> FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 52–107

```
54 Если (FDataLayerActorTreeItem* DataLayerActorItem = TreeItem->CastTo<FDataLayerActorTreeItem>())
56   Возвращает SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "DataLayerBrowserButton") .ContentPadding(0) .Visibility_Lambda([this, TreeItem, DataLayerActorItem]() { AActor* Actor = DataLayerActorItem->GetActor(); const UDataLayerInstance* DataLayerInstance = DataLayerActorItem->GetDataLayer(); return (Actor && Actor->IsUserManaged() && DataLayerInstance && DataLayerInstance->CanRemoveActor(Actor) && DataLayerInstance->CanUserRemoveActors() && TreeItem->CanInteract()) ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([this, TreeItem, DataLayerActorItem]() { AActor* Actor = DataLayerActorItem->GetActor(); const UDataLayerInstance* DataLayerInstance = DataLayerActorItem->GetDataLayer(); if (Actor && DataLayerInstance) { UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get(); if (auto SceneOutliner = WeakSceneOutliner.IsValid() ? WeakSceneOutliner.Pin() : nullptr) { const auto& Tree = SceneOutliner->GetTree(); if (SceneOutliner->GetSharedData().CustomDelete.IsBound()) { TArray<TWeakPtr<ISceneOutlinerTreeItem>> SelectedItems; if (Tree.IsItemSelected(TreeItem)) { for (auto& SelectedItem : Tree.GetSelectedItems()) { if (FDataLayerActorTreeItem* SelectedDataLayerActorTreeItem = SelectedItem->CastTo<FDataLayerActorTreeItem>()) { SelectedItems.Add(SelectedDataLayerActorTreeItem->AsShared()); } } } else { SelectedItems.Add(TreeItem); } SceneOutliner->GetSharedData().CustomDelete.Execute(SelectedItems); } } } return FReply::Handled(); }) .ToolTipText(LOCTEXT("RemoveFromDataLayerButtonText", "Remove from Data Layer")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("DataLayerBrowser.Actor.RemoveFromDataLayer"))) ]
106 Возвращает SNullWidget::NullWidget
```

<a id="sym-1024559"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget::__anona096088f0102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.cpp, строка 62 · function

```
FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget::__anona096088f0102()
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [this, TreeItem, DataLayerActorItem]
63 Объявляет — AActor* Actor = DataLayerActorItem->GetActor();
64 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerActorItem->GetDataLayer();
65 Возвращает (Actor && Actor->IsUserManaged() && DataLayerInstance && DataLayerInstance->CanRemoveActor(Actor) && DataLayerInstance->CanUserRemoveActors() && TreeItem->CanInteract()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1024560"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget::__anona096088f0202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.cpp, строка 68 · function

```
FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget::__anona096088f0202()
```

Лямбда AST · строки 68–99

```
67 Захват лямбды — [this, TreeItem, DataLayerActorItem]
69 Объявляет — AActor* Actor = DataLayerActorItem->GetActor();
70 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerActorItem->GetDataLayer();
71 Если (Actor && DataLayerInstance)
73   Объявляет — UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get();
74   Если (auto SceneOutliner = WeakSceneOutliner.IsValid() ? WeakSceneOutliner.Pin() : nullptr)
76     Объявляет — const auto& Tree = SceneOutliner->GetTree();
77     Если (SceneOutliner->GetSharedData().CustomDelete.IsBound())
79       Объявляет — TArray<TWeakPtr<ISceneOutlinerTreeItem>> SelectedItems;
80       Если (Tree.IsItemSelected(TreeItem))
82         Перебор — for (auto& SelectedItem : Tree.GetSelectedItems())
84           Если (FDataLayerActorTreeItem* SelectedDataLayerActorTreeItem = SelectedItem->CastTo<FDataLayerActorTreeItem>())
86             Вызывает SelectedItems.Add(SelectedDataLayerActorTreeItem->AsShared())
90       Иначе
92         Вызывает SelectedItems.Add(TreeItem)
94       Вызывает SceneOutliner->GetSharedData().CustomDelete.Execute(SelectedItems)
98 Возвращает FReply::Handled()
```

<a id="sym-1024561"></a>

## FDataLayerOutlinerDeleteButtonColumn::FDataLayerOutlinerDeleteButtonColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 19 · function

```
FDataLayerOutlinerDeleteButtonColumn::FDataLayerOutlinerDeleteButtonColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 19–19

```
19 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
19 Пустое тело функции.
```

<a id="sym-1024562"></a>

## FDataLayerOutlinerDeleteButtonColumn::~FDataLayerOutlinerDeleteButtonColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 20 · prototype

```
FDataLayerOutlinerDeleteButtonColumn::~FDataLayerOutlinerDeleteButtonColumn()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024563"></a>

## FDataLayerOutlinerDeleteButtonColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 21 · prototype

```
FName FDataLayerOutlinerDeleteButtonColumn::GetID()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024556)

<a id="sym-1024564"></a>

## FDataLayerOutlinerDeleteButtonColumn::GetColumnID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 25 · function

```
FName FDataLayerOutlinerDeleteButtonColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetID()
```

<a id="sym-1024565"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 26 · prototype

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerDeleteButtonColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024557)

<a id="sym-1024566"></a>

## FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 27 · prototype

```
const TSharedRef<SWidget> FDataLayerOutlinerDeleteButtonColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024558)

<a id="sym-1024567"></a>

## FDataLayerOutlinerDeleteButtonColumn::SupportsSorting

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerDeleteButtonColumn.h, строка 28 · function

```
bool FDataLayerOutlinerDeleteButtonColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1024568"></a>

## FDataLayerOutlinerHasErrorsColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.cpp, строка 35 · function

```
FName FDataLayerOutlinerHasErrorsColumn::GetID()
```

AST · строки 35–38

```
37 Возвращает ::DataLayerOutlinerHasErrors
```

<a id="sym-1024569"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.cpp, строка 40 · function

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerHasErrorsColumn::ConstructHeaderRowColumn()
```

AST · строки 40–53

```
42 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(FText::FromString(TEXT(""))) ]
```

<a id="sym-1024570"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.cpp, строка 55 · function

```
const TSharedRef<SWidget> FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 55–94

```
57 Если (FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>())
59   Если (UDataLayerInstance* DataLayerInstance = DataLayerTreeItem->GetDataLayer())
61     Объявляет — FTokenizedMessageAccumulatorErrorHandler ErrorHandler;
62     Если (!DataLayerInstance->Validate(&ErrorHandler))
64       Объявляет — auto MakeErrorMessage = [](const TArray<TSharedRef<FTokenizedMessage>>& ErrorMessages) { TArray<FText> ErrorsAsText; Algo::Transform(ErrorMessages, ErrorsAsText, [](const TSharedRef<FTokenizedMessage>& Error) { return Error->ToText(); }); return FText::Join(FText::FromString("\n"), ErrorsAsText); };
72       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Error"))) .ToolTipText(MakeErrorMessage(ErrorHandler.GetErrorMessages())) ]
83     Иначе
85       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center)
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-1024571"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget::__anon627c54c60202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.cpp, строка 65 · function

```
FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget::__anon627c54c60202(const TArray<TSharedRef<FTokenizedMessage>>& ErrorMessages)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — []
66 Объявляет — TArray<FText> ErrorsAsText;
67 Вызывает Algo::Transform(ErrorMessages, ErrorsAsText, [](const TSharedRef<FTokenizedMessage>& Error) { return Error->ToText(); })
69 Возвращает FText::Join(FText::FromString("\n"), ErrorsAsText)
```

<a id="sym-1024572"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget::__anon627c54c60202::__anon627c54c60302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.cpp, строка 67 · function

```
FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget::__anon627c54c60202::__anon627c54c60302(const TSharedRef<FTokenizedMessage>& Error)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Error->ToText()
```

<a id="sym-1024573"></a>

## FDataLayerOutlinerHasErrorsColumn::FDataLayerOutlinerHasErrorsColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 18 · function

```
FDataLayerOutlinerHasErrorsColumn::FDataLayerOutlinerHasErrorsColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 18–18

```
18 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
18 Пустое тело функции.
```

<a id="sym-1024574"></a>

## FDataLayerOutlinerHasErrorsColumn::~FDataLayerOutlinerHasErrorsColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 19 · prototype

```
FDataLayerOutlinerHasErrorsColumn::~FDataLayerOutlinerHasErrorsColumn()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024575"></a>

## FDataLayerOutlinerHasErrorsColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 20 · prototype

```
FName FDataLayerOutlinerHasErrorsColumn::GetID()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024568)

<a id="sym-1024576"></a>

## FDataLayerOutlinerHasErrorsColumn::GetColumnID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 24 · function

```
FName FDataLayerOutlinerHasErrorsColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetID()
```

<a id="sym-1024577"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerHasErrorsColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024569)

<a id="sym-1024578"></a>

## FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 26 · prototype

```
const TSharedRef<SWidget> FDataLayerOutlinerHasErrorsColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024570)

<a id="sym-1024579"></a>

## FDataLayerOutlinerHasErrorsColumn::SupportsSorting

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerHasErrorColumn.h, строка 27 · function

```
bool FDataLayerOutlinerHasErrorsColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1024580"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 34 · function

```
FName FDataLayerOutlinerIsLoadedInEditorColumn::GetID()
```

AST · строки 34–38

```
36 Объявляет — static FName DataLayerIsLoadedInEditor("Data Layer Loaded In Editor");
37 Возвращает DataLayerIsLoadedInEditor
```

<a id="sym-1024581"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 40 · function

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerIsLoadedInEditorColumn::ConstructHeaderRowColumn()
```

AST · строки 40–54

```
42 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("DataLayerLoadedInEditorTooltip", "Data Layer Loaded In Editor")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("DataLayer.LoadedInEditor"))) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-1024582"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 56 · function

```
const TSharedRef<SWidget> FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 56–129

```
58 Если (TreeItem->IsA<FDataLayerTreeItem>())
60   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsEnabled_Lambda([TreeItem]() { FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>(); const UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer(); const UDataLayerInstance* ParentDataLayer = DataLayer ? DataLayer->GetParent() : nullptr; const bool bIsParentLoaded = ParentDataLayer ? ParentDataLayer->IsEffectiveLoadedInEditor() : true; return bIsParentLoaded && DataLayer && DataLayer->GetWorld() && !DataLayer->GetWorld()->IsPlayInEditor(); }) .Visibility_Lambda([TreeItem]() { FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>(); const UDataLayerInstance* DataLayerInstance = DataLayerTreeItem->GetDataLayer(); const AWorldDataLayers* OuterWorldDataLayers = DataLayerInstance ? DataLayerInstance->GetDirectOuterWorldDataLayers() : nullptr; const bool bIsSubWorldDataLayers = OuterWorldDataLayers && OuterWorldDataLayers->IsSubWorldDataLayers(); return DataLayerInstance && !DataLayerInstance->IsReadOnly() && !bIsSubWorldDataLayers ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([TreeItem]() { FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>(); UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer(); return DataLayer && DataLayer->IsEffectiveLoadedInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, TreeItem](ECheckBoxState NewState) { bool bNewState = (NewState == ECheckBoxState::Checked); FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>(); if (UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer()) { UWorld* World = DataLayer->GetWorld(); UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get(); const auto& Tree = WeakSceneOutliner.Pin()->GetTree(); if (Tree.IsItemSelected(TreeItem)) { // Toggle IsLoadedInEditor flag of selected DataLayers to the same state as the given DataLayer const bool bIsLoadedInEditor = DataLayer->IsLoadedInEditor(); TArray<UDataLayerInstance*> AllSelectedDataLayers; for (auto& SelectedItem : Tree.GetSelectedItems()) { FDataLayerTreeItem* SelectedDataLayerTreeItem = SelectedItem->CastTo<FDataLayerTreeItem>(); UDataLayerInstance* SelectedDataLayer = SelectedDataLayerTreeItem ? SelectedDataLayerTreeItem->GetDataLayer() : nullptr; if (SelectedDataLayer && SelectedDataLayer->IsLoadedInEditor() == bIsLoadedInEditor) { AllSelectedDataLayers.Add(SelectedDataLayer); } } const FScopedTransaction Transaction(LOCTEXT("ToggleDataLayersIsLoadedInEditor", "Toggle Data Layers Dynamically Loaded In Editor Flag")); DataLayerEditorSubsystem->ToggleDataLayersIsLoadedInEditor(AllSelectedDataLayers, /*bIsFromUserChange*/true); } else { const FScopedTransaction Transaction(LOCTEXT("ToggleDataLayerIsLoadedInEditor", "Toggle Data Layer Dynamically Loaded In Editor Flag")); DataLayerEditorSubsystem->ToggleDataLayerIsLoadedInEditor(DataLayer, /*bIsFromUserChange*/true); } } }) .ToolTipText(LOCTEXT("IsLoadedInEditorCheckBoxToolTip", "Toggle Loaded In Editor Flag")) .HAlign(HAlign_Center) ]
128 Возвращает SNullWidget::NullWidget
```

<a id="sym-1024583"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 68 · function

```
FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30102()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [TreeItem]
69 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>();
70 Объявляет — const UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer();
71 Объявляет — const UDataLayerInstance* ParentDataLayer = DataLayer ? DataLayer->GetParent() : nullptr;
72 Объявляет — const bool bIsParentLoaded = ParentDataLayer ? ParentDataLayer->IsEffectiveLoadedInEditor() : true;
73 Возвращает bIsParentLoaded && DataLayer && DataLayer->GetWorld() && !DataLayer->GetWorld()->IsPlayInEditor()
```

<a id="sym-1024584"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 76 · function

```
FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30202()
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [TreeItem]
77 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>();
78 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerTreeItem->GetDataLayer();
79 Объявляет — const AWorldDataLayers* OuterWorldDataLayers = DataLayerInstance ? DataLayerInstance->GetDirectOuterWorldDataLayers() : nullptr;
80 Объявляет — const bool bIsSubWorldDataLayers = OuterWorldDataLayers && OuterWorldDataLayers->IsSubWorldDataLayers();
81 Возвращает DataLayerInstance && !DataLayerInstance->IsReadOnly() && !bIsSubWorldDataLayers ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1024585"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 84 · function

```
FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30302()
```

Лямбда AST · строки 84–88

```
83 Захват лямбды — [TreeItem]
85 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>();
86 Объявляет — UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer();
87 Возвращает DataLayer && DataLayer->IsEffectiveLoadedInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1024586"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30402

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.cpp, строка 90 · function

```
FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget::__anon277907a30402(ECheckBoxState NewState)
```

Лямбда AST · строки 90–123

```
89 Захват лямбды — [this, TreeItem]
91 Объявляет — bool bNewState = (NewState == ECheckBoxState::Checked);
92 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem->CastTo<FDataLayerTreeItem>();
93 Если (UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer())
95   Объявляет — UWorld* World = DataLayer->GetWorld();
96   Объявляет — UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get();
97   Объявляет — const auto& Tree = WeakSceneOutliner.Pin()->GetTree();
98   Если (Tree.IsItemSelected(TreeItem))
101     Объявляет — const bool bIsLoadedInEditor = DataLayer->IsLoadedInEditor();
103     Объявляет — TArray<UDataLayerInstance*> AllSelectedDataLayers;
104     Перебор — for (auto& SelectedItem : Tree.GetSelectedItems())
106       Объявляет — FDataLayerTreeItem* SelectedDataLayerTreeItem = SelectedItem->CastTo<FDataLayerTreeItem>();
107       Объявляет — UDataLayerInstance* SelectedDataLayer = SelectedDataLayerTreeItem ? SelectedDataLayerTreeItem->GetDataLayer() : nullptr;
108       Если (SelectedDataLayer && SelectedDataLayer->IsLoadedInEditor() == bIsLoadedInEditor)
110         Вызывает AllSelectedDataLayers.Add(SelectedDataLayer)
114     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleDataLayersIsLoadedInEditor", "Toggle Data Layers Dynamically Loaded In Editor Flag"));
115     Вызывает DataLayerEditorSubsystem->ToggleDataLayersIsLoadedInEditor(AllSelectedDataLayers, /*bIsFromUserChange*/true)
117   Иначе
119     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleDataLayerIsLoadedInEditor", "Toggle Data Layer Dynamically Loaded In Editor Flag"));
120     Вызывает DataLayerEditorSubsystem->ToggleDataLayerIsLoadedInEditor(DataLayer, /*bIsFromUserChange*/true)
```

<a id="sym-1024587"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::FDataLayerOutlinerIsLoadedInEditorColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 18 · function

```
FDataLayerOutlinerIsLoadedInEditorColumn::FDataLayerOutlinerIsLoadedInEditorColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 18–18

```
18 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
18 Пустое тело функции.
```

<a id="sym-1024588"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::~FDataLayerOutlinerIsLoadedInEditorColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 19 · prototype

```
FDataLayerOutlinerIsLoadedInEditorColumn::~FDataLayerOutlinerIsLoadedInEditorColumn()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024589"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 20 · prototype

```
FName FDataLayerOutlinerIsLoadedInEditorColumn::GetID()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024580)

<a id="sym-1024590"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::GetColumnID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 24 · function

```
FName FDataLayerOutlinerIsLoadedInEditorColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetID()
```

<a id="sym-1024591"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructHeaderRowColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments FDataLayerOutlinerIsLoadedInEditorColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024581)

<a id="sym-1024592"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 26 · prototype

```
const TSharedRef<SWidget> FDataLayerOutlinerIsLoadedInEditorColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024582)

<a id="sym-1024593"></a>

## FDataLayerOutlinerIsLoadedInEditorColumn::SupportsSorting

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsLoadedInEditorColumn.h, строка 27 · function

```
bool FDataLayerOutlinerIsLoadedInEditorColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1024594"></a>

## FDataLayerOutlinerIsVisibleColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 29 · function

```
FName FDataLayerOutlinerIsVisibleColumn::GetID()
```

AST · строки 29–33

```
31 Объявляет — static FName DataLayerOutlinerIsVisible("Data Layer Visibility");
32 Возвращает DataLayerOutlinerIsVisible
```

<a id="sym-1024595"></a>

## SDataLayerVisibilityWidget::IsEnabled

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 40 · function

```
bool SDataLayerVisibilityWidget::IsEnabled() const
```

AST · строки 40–51

```
42 Объявляет — auto TreeItem = WeakTreeItem.Pin();
43 Если (FDataLayerTreeItem* DataLayerTreeItem = TreeItem.IsValid() ? TreeItem->CastTo<FDataLayerTreeItem>() : nullptr)
45   Объявляет — const UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer();
46   Объявляет — const UDataLayerInstance* ParentDataLayer = DataLayer ? DataLayer->GetParent() : nullptr;
47   Объявляет — const bool bIsParentVisible = ParentDataLayer ? ParentDataLayer->IsEffectiveVisible() : true;
48   Возвращает bIsParentVisible && DataLayer && DataLayer->GetWorld() && !DataLayer->GetWorld()->IsPlayInEditor() && DataLayer->IsEffectiveLoadedInEditor()
50 Возвращает false
```

<a id="sym-1024596"></a>

## SDataLayerVisibilityWidget::GetBrush

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 53 · function

```
const FSlateBrush * SDataLayerVisibilityWidget::GetBrush() const
```

AST · строки 53–71

```
55 Объявляет — bool bIsEffectiveVisible = false;
56 Объявляет — auto TreeItem = WeakTreeItem.Pin();
57 Если (FDataLayerTreeItem* DataLayerTreeItem = TreeItem.IsValid() ? TreeItem->CastTo<FDataLayerTreeItem>() : nullptr)
59   Объявляет — UDataLayerInstance* DataLayer = DataLayerTreeItem->GetDataLayer();
60   Записывает в bIsEffectiveVisible значение DataLayer && DataLayer->IsEffectiveVisible()
63 Если (bIsEffectiveVisible)
65   Возвращает IsHovered() ? VisibleHoveredBrush : VisibleNotHoveredBrush
67 Иначе
69   Возвращает IsHovered() ? NotVisibleHoveredBrush : NotVisibleNotHoveredBrush
```

<a id="sym-1024597"></a>

## SDataLayerVisibilityWidget::GetForegroundColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 73 · function

```
FSlateColor SDataLayerVisibilityWidget::GetForegroundColor() const
```

AST · строки 73–90

```
75 Если (IsEnabled())
77   Объявляет — auto Outliner = WeakOutliner.Pin();
78   Объявляет — auto TreeItem = WeakTreeItem.Pin();
79   Объявляет — const bool bIsSelected = Outliner->GetTree().IsItemSelected(TreeItem.ToSharedRef());
80   Если (IsVisible() && !Row->IsHovered() && !bIsSelected)
82     Возвращает FLinearColor::Transparent
84   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
86 Иначе
88   Возвращает FLinearColor(FColorList::DimGrey)
```

<a id="sym-1024598"></a>

## SDataLayerVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 92 · function

```
bool SDataLayerVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1024599"></a>

## FDataLayerOutlinerIsVisibleColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.cpp, строка 95 · function

```
const TSharedRef<SWidget> FDataLayerOutlinerIsVisibleColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 95–108

```
97 Если (TreeItem->ShouldShowVisibilityState())
99   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SDataLayerVisibilityWidget, SharedThis(this), WeakOutliner, TreeItem, &Row) ]
107 Возвращает SNullWidget::NullWidget
```

<a id="sym-1024600"></a>

## FDataLayerOutlinerIsVisibleColumn::FDataLayerOutlinerIsVisibleColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 17 · function

```
FDataLayerOutlinerIsVisibleColumn::FDataLayerOutlinerIsVisibleColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 17–17

```
17 Инициализирует — : FSceneOutlinerGutter(SceneOutliner)
17 Пустое тело функции.
```

<a id="sym-1024601"></a>

## FDataLayerOutlinerIsVisibleColumn::~FDataLayerOutlinerIsVisibleColumn

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 18 · prototype

```
FDataLayerOutlinerIsVisibleColumn::~FDataLayerOutlinerIsVisibleColumn()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024602"></a>

## FDataLayerOutlinerIsVisibleColumn::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 19 · prototype

```
FName FDataLayerOutlinerIsVisibleColumn::GetID()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024594)

<a id="sym-1024603"></a>

## FDataLayerOutlinerIsVisibleColumn::GetColumnID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 23 · function

```
FName FDataLayerOutlinerIsVisibleColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetID()
```

<a id="sym-1024604"></a>

## FDataLayerOutlinerIsVisibleColumn::ConstructRowWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 24 · prototype

```
const TSharedRef<SWidget> FDataLayerOutlinerIsVisibleColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024599)

<a id="sym-1024605"></a>

## FDataLayerOutlinerIsVisibleColumn::SupportsSorting

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerOutlinerIsVisibleColumn.h, строка 25 · function

```
bool FDataLayerOutlinerIsVisibleColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1024606"></a>

## FDataLayerPropertyTypeCustomization::CustomizeHeader

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerPropertyTypeCustomization.h, строка 28 · function

```
void FDataLayerPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1024607"></a>

## FDataLayerPropertyTypeCustomization::CustomizeChildren

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerPropertyTypeCustomization.h, строка 29 · function

```
void FDataLayerPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1024608"></a>

## FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerPropertyTypeCustomizationHelper.cpp, строка 12 · function

```
TSharedRef<SWidget> FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu(TFunction<void (const UDataLayerInstance * DataLayerInstance)> OnDataLayerSelectedFunction,TFunction<bool (const UDataLayerInstance *)> OnShouldFilterDataLayerInstanceFunction)
```

AST · строки 12–23

```
14 Возвращает FDataLayerPickingMode::CreateDataLayerPickerWidget( FOnDataLayerInstancePicked::CreateLambda([OnDataLayerSelectedFunction](UDataLayerInstance* TargetDataLayerInstance) { OnDataLayerSelectedFunction(TargetDataLayerInstance); }), FOnShouldFilterDataLayerInstance::CreateLambda([OnShouldFilterDataLayerInstanceFunction](const UDataLayerInstance* DataLayerInstance) { return OnShouldFilterDataLayerInstanceFunction(DataLayerInstance); }))
```

<a id="sym-1024609"></a>

## FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu::__anon429c04e00102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerPropertyTypeCustomizationHelper.cpp, строка 16 · function

```
FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu::__anon429c04e00102(UDataLayerInstance* TargetDataLayerInstance)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [OnDataLayerSelectedFunction]
17 Вызывает OnDataLayerSelectedFunction(TargetDataLayerInstance)
```

<a id="sym-1024610"></a>

## FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu::__anon429c04e00202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerPropertyTypeCustomizationHelper.cpp, строка 20 · function

```
FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu::__anon429c04e00202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [OnShouldFilterDataLayerInstanceFunction]
21 Возвращает OnShouldFilterDataLayerInstanceFunction(DataLayerInstance)
```

<a id="sym-1024611"></a>

## SDataLayerTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 40 · function

```
SDataLayerTreeLabel::SLATE_BEGIN_ARGS(SDataLayerTreeLabel)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1024612"></a>

## SDataLayerTreeLabel::SLATE_END_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 41 · prototype

```
SDataLayerTreeLabel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1024613"></a>

## SDataLayerTreeLabel::GetDisplayNameFont

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 47 · prototype

```
FSlateFontInfo SDataLayerTreeLabel::GetDisplayNameFont() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024644)

<a id="sym-1024614"></a>

## SDataLayerTreeLabel::GetDisplayText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 48 · prototype

```
FText SDataLayerTreeLabel::GetDisplayText() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024645)

<a id="sym-1024615"></a>

## SDataLayerTreeLabel::GetTooltipText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 49 · prototype

```
FText SDataLayerTreeLabel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024646)

<a id="sym-1024616"></a>

## SDataLayerTreeLabel::GetTypeText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 50 · prototype

```
FText SDataLayerTreeLabel::GetTypeText() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024647)

<a id="sym-1024617"></a>

## SDataLayerTreeLabel::GetTypeTextVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 51 · prototype

```
EVisibility SDataLayerTreeLabel::GetTypeTextVisibility() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024648)

<a id="sym-1024618"></a>

## SDataLayerTreeLabel::GetIcon

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 52 · prototype

```
const FSlateBrush * SDataLayerTreeLabel::GetIcon() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024649)

<a id="sym-1024619"></a>

## SDataLayerTreeLabel::GetIconTooltip

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 53 · prototype

```
FText SDataLayerTreeLabel::GetIconTooltip() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024650)

<a id="sym-1024620"></a>

## SDataLayerTreeLabel::GetIconColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 54 · prototype

```
FSlateColor SDataLayerTreeLabel::GetIconColor() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024651)

<a id="sym-1024621"></a>

## SDataLayerTreeLabel::GetForegroundColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 55 · prototype

```
FSlateColor SDataLayerTreeLabel::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024652)

<a id="sym-1024622"></a>

## SDataLayerTreeLabel::OnVerifyItemLabelChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 56 · prototype

```
bool SDataLayerTreeLabel::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024653)

<a id="sym-1024623"></a>

## SDataLayerTreeLabel::OnLabelCommitted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 57 · prototype

```
void SDataLayerTreeLabel::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024654)

<a id="sym-1024624"></a>

## SDataLayerTreeLabel::ShouldBeHighlighted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 58 · prototype

```
bool SDataLayerTreeLabel::ShouldBeHighlighted() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024641)

<a id="sym-1024625"></a>

## SDataLayerTreeLabel::ShouldBeItalic

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 59 · prototype

```
bool SDataLayerTreeLabel::ShouldBeItalic() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024642)

<a id="sym-1024626"></a>

## SDataLayerTreeLabel::IsInActorEditorContext

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 60 · prototype

```
bool SDataLayerTreeLabel::IsInActorEditorContext() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024643)

<a id="sym-1024627"></a>

## SDataLayerTreeLabel::OnEnterEditingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 61 · prototype

```
void SDataLayerTreeLabel::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024655)

<a id="sym-1024628"></a>

## SDataLayerTreeLabel::OnExitEditingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 62 · prototype

```
void SDataLayerTreeLabel::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024656)

<a id="sym-1024629"></a>

## FDataLayerTreeItem::FDataLayerTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 70 · function

```
FDataLayerTreeItem::FDataLayerTreeItem(UDataLayerInstance * InDataLayerInstance)
```

AST · строки 70–77

```
71 Инициализирует — : ISceneOutlinerTreeItem(Type) , DataLayerInstance(InDataLayerInstance) , ID(InDataLayerInstance) , bIsHighlighedtIfSelected(false)
76 Записывает в Flags.bIsExpanded значение false
```

<a id="sym-1024630"></a>

## FDataLayerTreeItem::GetDisplayString

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 79 · function

```
FString FDataLayerTreeItem::GetDisplayString() const
```

AST · строки 79–83

```
81 Объявляет — const UDataLayerInstance* DataLayerInstancePtr = DataLayerInstance.Get();
82 Возвращает DataLayerInstancePtr ? DataLayerInstancePtr->GetDataLayerShortName() : LOCTEXT("DataLayerForMissingDataLayer", "(Deleted Data Layer)").ToString()
```

<a id="sym-1024631"></a>

## FDataLayerTreeItem::GetVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 85 · function

```
bool FDataLayerTreeItem::GetVisibility() const
```

AST · строки 85–89

```
87 Объявляет — const UDataLayerInstance* DataLayerInstancePtr = DataLayerInstance.Get();
88 Возвращает DataLayerInstancePtr && DataLayerInstancePtr->IsVisible()
```

<a id="sym-1024632"></a>

## FDataLayerTreeItem::ShouldShowVisibilityState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 91 · function

```
bool FDataLayerTreeItem::ShouldShowVisibilityState() const
```

AST · строки 91–97

```
93 Объявляет — const UDataLayerInstance* DataLayerInstancePtr = DataLayerInstance.Get();
94 Объявляет — const AWorldDataLayers* OuterWorldDataLayers = DataLayerInstancePtr ? DataLayerInstancePtr->GetDirectOuterWorldDataLayers() : nullptr;
95 Объявляет — const bool bIsSubWorldDataLayers = OuterWorldDataLayers && OuterWorldDataLayers->IsSubWorldDataLayers();
96 Возвращает DataLayerInstancePtr && !DataLayerInstancePtr->IsReadOnly() && !bIsSubWorldDataLayers
```

<a id="sym-1024633"></a>

## FDataLayerTreeItem::CanInteract

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 99 · function

```
bool FDataLayerTreeItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-1024634"></a>

## FDataLayerTreeItem::GenerateLabelWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 104 · function

```
TSharedRef<SWidget> FDataLayerTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SDataLayerTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает SNew(SDataLayerTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1024635"></a>

## FDataLayerTreeItem::OnVisibilityChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 109 · function

```
void FDataLayerTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 109–115

```
111 Если (UDataLayerInstance* DataLayerInstancePtr = DataLayerInstance.Get())
113   Вызывает UDataLayerEditorSubsystem::Get()->SetDataLayerVisibility(DataLayerInstancePtr, bNewVisibility)
```

<a id="sym-1024636"></a>

## FDataLayerTreeItem::ShouldBeHighlighted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 117 · function

```
bool FDataLayerTreeItem::ShouldBeHighlighted() const
```

AST · строки 117–127

```
119 Если (bIsHighlighedtIfSelected)
121   Если (UDataLayerInstance* DataLayerInstancePtr = DataLayerInstance.Get())
123     Возвращает UDataLayerEditorSubsystem::Get()->DoesDataLayerContainSelectedActors(DataLayerInstancePtr)
126 Возвращает false
```

<a id="sym-1024637"></a>

## SDataLayerTreeLabel::Construct

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 129 · function

```
void SDataLayerTreeLabel::Construct(const FArguments & InArgs,FDataLayerTreeItem & DataLayerItem,ISceneOutliner & SceneOutliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 129–224

```
131 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
132 Записывает в TreeItemPtr значение StaticCastSharedRef<FDataLayerTreeItem>(DataLayerItem.AsShared())
133 Записывает в DataLayerPtr значение DataLayerItem.GetDataLayer()
134 Записывает в HighlightText значение SceneOutliner.GetFilterHighlightText()
135 Записывает в bInEditingMode значение false
137 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock;
138 Вызывает check(!InlineTextBlock.IsValid())
140 Объявляет — auto MainContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Font(this, &SDataLayerTreeLabel::GetDisplayNameFont) .Text(this, &SDataLayerTreeLabel::GetDisplayText) .ToolTipText(this, &SDataLayerTreeLabel::GetTooltipText) .HighlightText(HighlightText) .ColorAndOpacity(this, &SDataLayerTreeLabel::GetForegroundColor) .OnTextCommitted(this, &SDataLayerTreeLabel::OnLabelCommitted) .OnVerifyTextChanged(this, &SDataLayerTreeLabel::OnVerifyItemLabelChanged) .OnEnterEditingMode(this, &SDataLayerTreeLabel::OnEnterEditingMode) .OnExitEditingMode(this, &SDataLayerTreeLabel::OnExitEditingMode) .IsSelected(FIsSelected::CreateSP(&InRow, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelectedExclusively)) .IsReadOnly_Lambda([Item = DataLayerItem.AsShared(), this]() { return DataLayerPtr == nullptr || !DataLayerPtr->CanEditDataLayerShortName() || !CanExecuteRenameRequest(Item.Get()); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.f, 3.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDataLayerTreeLabel::GetTypeText) .Visibility(this, &SDataLayerTreeLabel::GetTypeTextVisibility) .HighlightText(HighlightText) ];
171 Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
173   Вызывает DataLayerItem.RenameRequestEvent.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
176 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) .HeightOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) [ SNew(SImage) .Image(this, &SDataLayerTreeLabel::GetIcon) .ToolTipText(this, &SDataLayerTreeLabel::GetIconTooltip) .ColorAndOpacity(this, &SDataLayerTreeLabel::GetIconColor) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ MainContent ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility_Lambda([this] { return (DataLayerPtr.IsValid() && DataLayerPtr->IsReadOnly() && DataLayerPtr->GetWorld() && !DataLayerPtr->GetWorld()->IsPlayInEditor()) ? EVisibility::Visible : EVisibility::Collapsed; }) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("PropertyWindow.Locked"))) .ToolTipText_Lambda([this] { if (const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get()) { FText Reason; if (DataLayerInstance->IsReadOnly(&Reason)) { return FText::Format(LOCTEXT("ReadOnlyDataLayerInstance", "{0}"), Reason); } } return FText::GetEmpty(); }) ] ]
```

<a id="sym-1024638"></a>

## SDataLayerTreeLabel::Construct::__anon12c767ff0102

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 156 · function

```
SDataLayerTreeLabel::Construct::__anon12c767ff0102()
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [Item = DataLayerItem.AsShared(), this]
157 Возвращает DataLayerPtr == nullptr || !DataLayerPtr->CanEditDataLayerShortName() || !CanExecuteRenameRequest(Item.Get())
```

<a id="sym-1024639"></a>

## SDataLayerTreeLabel::Construct::__anon12c767ff0202

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 207 · function

```
SDataLayerTreeLabel::Construct::__anon12c767ff0202
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает (DataLayerPtr.IsValid() && DataLayerPtr->IsReadOnly() && DataLayerPtr->GetWorld() && !DataLayerPtr->GetWorld()->IsPlayInEditor()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1024640"></a>

## SDataLayerTreeLabel::Construct::__anon12c767ff0302

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 211 · function

```
SDataLayerTreeLabel::Construct::__anon12c767ff0302
```

Лямбда AST · строки 211–221

```
210 Захват лямбды — [this]
212 Если (const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get())
214   Объявляет — FText Reason;
215   Если (DataLayerInstance->IsReadOnly(&Reason))
217     Возвращает FText::Format(LOCTEXT("ReadOnlyDataLayerInstance", "{0}"), Reason)
220 Возвращает FText::GetEmpty()
```

<a id="sym-1024641"></a>

## SDataLayerTreeLabel::ShouldBeHighlighted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 226 · function

```
bool SDataLayerTreeLabel::ShouldBeHighlighted() const
```

AST · строки 226–231

```
228 Объявляет — const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin();
229 Объявляет — FDataLayerTreeItem* DataLayerTreeItem = TreeItem ? TreeItem->CastTo<FDataLayerTreeItem>() : nullptr;
230 Возвращает DataLayerTreeItem && DataLayerTreeItem->ShouldBeHighlighted()
```

<a id="sym-1024642"></a>

## SDataLayerTreeLabel::ShouldBeItalic

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 233 · function

```
bool SDataLayerTreeLabel::ShouldBeItalic() const
```

AST · строки 233–241

```
235 Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerPtr.Get()))
237   Возвращает !DataLayerInstanceWithAsset->GetAsset()
240 Возвращает false
```

<a id="sym-1024643"></a>

## SDataLayerTreeLabel::IsInActorEditorContext

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 243 · function

```
bool SDataLayerTreeLabel::IsInActorEditorContext() const
```

AST · строки 243–247

```
245 Объявляет — const UDataLayerInstance* DataLayer = DataLayerPtr.Get();
246 Возвращает DataLayer && DataLayer->IsInActorEditorContext()
```

<a id="sym-1024644"></a>

## SDataLayerTreeLabel::GetDisplayNameFont

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 249 · function

```
FSlateFontInfo SDataLayerTreeLabel::GetDisplayNameFont() const
```

AST · строки 249–261

```
251 Если (ShouldBeHighlighted())
253   Возвращает FAppStyle::Get().GetFontStyle("DataLayerBrowser.LabelFontBold")
255 Иначе
255   Если (ShouldBeItalic())
257     Возвращает FAppStyle::Get().GetFontStyle("PropertyWindow.ItalicFont")
260 Возвращает FAppStyle::Get().GetFontStyle("DataLayerBrowser.LabelFont")
```

<a id="sym-1024645"></a>

## SDataLayerTreeLabel::GetDisplayText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 263 · function

```
FText SDataLayerTreeLabel::GetDisplayText() const
```

AST · строки 263–295

```
265 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get();
266 Объявляет — bool bIsDataLayerActive = false;
267 Объявляет — FText SuffixText = FText::GetEmpty();
268 Если (!bInEditingMode)
270   Если (DataLayerInstance && DataLayerInstance->IsRuntime() && DataLayerInstance->GetWorld() && DataLayerInstance->GetWorld()->IsPlayInEditor())
272     Записывает в SuffixText значение FText::Format(LOCTEXT("DataLayerRuntimeState", " ({0})"), FTextStringHelper::CreateFromBuffer(GetDataLayerRuntimeStateName(DataLayerInstance->GetEffectiveRuntimeState())))
274   Иначе
274     Если (IsInActorEditorContext())
276       Записывает в SuffixText значение FText(LOCTEXT("IsCurrentSuffix", " (Current)"))
280 Если (DataLayerInstance)
282   Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
284     Если (!DataLayerInstanceWithAsset->GetAsset())
286       Возвращает LOCTEXT("DataLayerLabelUnknown", "Unknown")
290   Возвращает FText::Format(LOCTEXT("DataLayerDisplayText", "{0}{1}"), FText::FromString(DataLayerInstance->GetDataLayerShortName()), SuffixText)
293 Объявляет — static const FText DataLayerDeleted = LOCTEXT("DataLayerLabelForMissingDataLayer", "(Deleted Data Layer)");
294 Возвращает DataLayerDeleted
```

<a id="sym-1024646"></a>

## SDataLayerTreeLabel::GetTooltipText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 297 · function

```
FText SDataLayerTreeLabel::GetTooltipText() const
```

AST · строки 297–306

```
299 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
301   Объявляет — FText Description = IsInActorEditorContext() ? LOCTEXT("DataLayerIsCurrentDescription", "This Data Layer is part of Current Data Layers. New actors will attempt to be added to this Data Layer.") : FText::GetEmpty();
302   Возвращает FText::Format(LOCTEXT("DataLayerTooltipText", "{0}\n{1}"), FText::FromString(TreeItem->GetDisplayString()), Description)
305 Возвращает FText()
```

<a id="sym-1024647"></a>

## SDataLayerTreeLabel::GetTypeText

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 308 · function

```
FText SDataLayerTreeLabel::GetTypeText() const
```

AST · строки 308–312

```
310 Объявляет — const UDataLayerInstance* DataLayer = DataLayerPtr.Get();
311 Возвращает DataLayer ? FText::FromName(DataLayer->GetClass()->GetFName()) : FText()
```

<a id="sym-1024648"></a>

## SDataLayerTreeLabel::GetTypeTextVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 314 · function

```
EVisibility SDataLayerTreeLabel::GetTypeTextVisibility() const
```

AST · строки 314–317

```
316 Возвращает HighlightText.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1024649"></a>

## SDataLayerTreeLabel::GetIcon

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 319 · function

```
const FSlateBrush * SDataLayerTreeLabel::GetIcon() const
```

AST · строки 319–335

```
321 Объявляет — const UDataLayerInstance* DataLayer = DataLayerPtr.Get();
322 Если (DataLayer && WeakSceneOutliner.IsValid())
324   Объявляет — const TCHAR* IconName = DataLayer->GetDataLayerIconName();
325   Если (const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(IconName))
327     Возвращает CachedBrush
330   Объявляет — const FSlateBrush* FoundSlateBrush = FAppStyle::GetBrush(IconName);
331   Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(IconName, FoundSlateBrush)
332   Возвращает FoundSlateBrush
334 Возвращает nullptr
```

<a id="sym-1024650"></a>

## SDataLayerTreeLabel::GetIconTooltip

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 337 · function

```
FText SDataLayerTreeLabel::GetIconTooltip() const
```

AST · строки 337–352

```
339 Если (const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get())
341   Если (DataLayerInstance->IsA<UExternalDataLayerInstance>())
343     Возвращает FText(LOCTEXT("ExternalDataLayer", "External Data Layer"))
345   Если (DataLayerInstance->IsRuntime())
347     Возвращает FText(LOCTEXT("RuntimeDataLayer", "Runtime Data Layer"))
349   Возвращает FText(LOCTEXT("EditorDataLayer", "Editor Data Layer"))
351 Возвращает FText()
```

<a id="sym-1024651"></a>

## SDataLayerTreeLabel::GetIconColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 354 · function

```
FSlateColor SDataLayerTreeLabel::GetIconColor() const
```

AST · строки 354–359

```
356 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get();
357 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = DataLayerInstance ? DataLayerInstance->GetRootExternalDataLayerInstance() : nullptr;
358 Возвращает ExternalDataLayerInstance ? UExternalDataLayerAsset::EditorUXColor : FSlateColor::UseForeground()
```

<a id="sym-1024652"></a>

## SDataLayerTreeLabel::GetForegroundColor

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 361 · function

```
FSlateColor SDataLayerTreeLabel::GetForegroundColor() const
```

AST · строки 361–402

```
363 Если (TOptional<FLinearColor> BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
365   Возвращает BaseColor.GetValue()
368 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get();
369 Если (!DataLayerInstance || !DataLayerInstance->GetWorld())
371   Возвращает FLinearColor(0.2f, 0.2f, 0.25f)
373 Если (DataLayerInstance->GetWorld()->IsPlayInEditor())
375   Если (DataLayerInstance->IsRuntime())
377     Объявляет — EDataLayerRuntimeState State = DataLayerInstance->GetEffectiveRuntimeState();
378     Выбор ветви — switch (State)
380       Ветка EDataLayerRuntimeState::Activated
381         Возвращает FColorList::LimeGreen
382       Ветка EDataLayerRuntimeState::Loaded
383         Возвращает FColorList::NeonBlue
384       Ветка EDataLayerRuntimeState::Unloaded
385         Возвращает FColorList::DarkSlateGrey
388   Иначе
390     Возвращает FSceneOutlinerCommonLabelData::DarkColor
393 Иначе
393   Если (DataLayerInstance->IsReadOnly())
395     Возвращает FSceneOutlinerCommonLabelData::DarkColor
397 Если (IsInActorEditorContext())
399   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
401 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1024653"></a>

## SDataLayerTreeLabel::OnVerifyItemLabelChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 404 · function

```
bool SDataLayerTreeLabel::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 404–433

```
406 Если (InLabel.IsEmptyOrWhitespace())
408   Записывает в OutErrorMessage значение LOCTEXT("EmptyDataLayerLabel", "Data Layer must be given a name")
409   Возвращает false
412 Объявляет — UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get();
413 Если (!DataLayerInstance->CanEditDataLayerShortName())
415   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_NotPermittedOnDataLayer", "This Data Layer does not support renaming")
416   Возвращает false
419 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(DataLayerPtr.Get());
420 Вызывает check(DataLayerManager)
422 Объявляет — TSet<UDataLayerInstance*> OutDataLayersWithShortName;
423 Если (FDataLayerUtils::FindDataLayerByShortName(DataLayerManager, InLabel.ToString(), OutDataLayersWithShortName))
425   Если (!OutDataLayersWithShortName.Contains(DataLayerPtr.Get()))
427     Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_AlreadyExists", "This Data Layer already exists")
428     Возвращает false
432 Возвращает true
```

<a id="sym-1024654"></a>

## SDataLayerTreeLabel::OnLabelCommitted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 435 · function

```
void SDataLayerTreeLabel::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 435–450

```
437 Объявляет — UDataLayerInstance* DataLayerInstance = DataLayerPtr.Get();
438 Вызывает check(DataLayerInstance->CanEditDataLayerShortName())
439 Если (!InLabel.ToString().Equals(DataLayerInstance->GetDataLayerShortName(), ESearchCase::CaseSensitive))
441   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SceneOutlinerRenameDataLayerTransaction", "Rename Data Layer"));
443   Вызывает UDataLayerEditorSubsystem::Get()->SetDataLayerShortName(DataLayerInstance, InLabel.ToString())
445   Если (WeakSceneOutliner.IsValid())
447     Вызывает WeakSceneOutliner.Pin()->SetKeyboardFocus()
```

<a id="sym-1024655"></a>

## SDataLayerTreeLabel::OnEnterEditingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 452 · function

```
void SDataLayerTreeLabel::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в bInEditingMode значение true
```

<a id="sym-1024656"></a>

## SDataLayerTreeLabel::OnExitEditingMode

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.cpp, строка 457 · function

```
void SDataLayerTreeLabel::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 457–460

```
459 Записывает в bInEditingMode значение false
```

<a id="sym-1024657"></a>

## FDataLayerTreeItem::FDataLayerTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 23 · prototype

```
FDataLayerTreeItem::FDataLayerTreeItem(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024629)

<a id="sym-1024658"></a>

## FDataLayerTreeItem::GetDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 24 · function

```
UDataLayerInstance * FDataLayerTreeItem::GetDataLayer() const
```

Возвращает результат DataLayerInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает DataLayerInstance.Get()
```

<a id="sym-1024659"></a>

## FDataLayerTreeItem::IsValid

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 27 · function

```
bool FDataLayerTreeItem::IsValid() const
```

Возвращает результат DataLayerInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает DataLayerInstance.IsValid()
```

<a id="sym-1024660"></a>

## FDataLayerTreeItem::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 28 · function

```
FSceneOutlinerTreeItemID FDataLayerTreeItem::GetID() const
```

AST · строки 28–28

```
28 Возвращает ID
```

<a id="sym-1024661"></a>

## FDataLayerTreeItem::GetDisplayString

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 29 · prototype

```
FString FDataLayerTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024630)

<a id="sym-1024662"></a>

## FDataLayerTreeItem::CanInteract

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 30 · prototype

```
bool FDataLayerTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024633)

<a id="sym-1024663"></a>

## FDataLayerTreeItem::GenerateLabelWidget

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 31 · prototype

```
TSharedRef<SWidget> FDataLayerTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024634)

<a id="sym-1024664"></a>

## FDataLayerTreeItem::HasVisibilityInfo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 32 · function

```
bool FDataLayerTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1024665"></a>

## FDataLayerTreeItem::OnVisibilityChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 33 · prototype

```
void FDataLayerTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024635)

<a id="sym-1024666"></a>

## FDataLayerTreeItem::GetVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 34 · prototype

```
bool FDataLayerTreeItem::GetVisibility() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024631)

<a id="sym-1024667"></a>

## FDataLayerTreeItem::ShouldShowVisibilityState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 35 · prototype

```
bool FDataLayerTreeItem::ShouldShowVisibilityState() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024632)

<a id="sym-1024668"></a>

## FDataLayerTreeItem::ShouldBeHighlighted

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 38 · prototype

```
bool FDataLayerTreeItem::ShouldBeHighlighted() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024636)

<a id="sym-1024669"></a>

## FDataLayerTreeItem::SetIsHighlightedIfSelected

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 39 · function

```
void FDataLayerTreeItem::SetIsHighlightedIfSelected(bool bInIsHighlightedIfSelected)
```

Выполняет присваивание bIsHighlighedtIfSelected из bInIsHighlightedIfSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bIsHighlighedtIfSelected значение bInIsHighlightedIfSelected
```

<a id="sym-1024670"></a>

## FDataLayerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 43 · prototype

```
FDataLayerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const UDataLayerInstance *)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const UDataLayerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1024671"></a>

## FDataLayerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 44 · prototype

```
FDataLayerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const UDataLayerInstance *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const UDataLayerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1024672"></a>

## FDataLayerTreeItem::Filter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 46 · function

```
bool FDataLayerTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 46–49

```
48 Возвращает Pred.Execute(GetDataLayer())
```

<a id="sym-1024673"></a>

## FDataLayerTreeItem::GetInteractiveState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayerTreeItem.h, строка 51 · function

```
bool FDataLayerTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 51–54

```
53 Возвращает Pred.Execute(GetDataLayer())
```

<a id="sym-1024674"></a>

## FDataLayerActorDescTreeItemData::FDataLayerActorDescTreeItemData

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 25 · function

```
FDataLayerActorDescTreeItemData::FDataLayerActorDescTreeItemData(const FGuid & InActorGuid,UActorDescContainerInstance * InContainerInstance,UDataLayerInstance * InDataLayer)
```

AST · строки 25–29

```
26 Инициализирует — : ActorGuid(InActorGuid) , ContainerInstance(InContainerInstance) , DataLayer(InDataLayer)
29 Пустое тело функции.
```

<a id="sym-1024675"></a>

## FDataLayerActorDescTreeItem::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 42 · prototype

```
FDataLayerActorDescTreeItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FFilterPredicate,const FWorldPartitionActorDescInstance * ActorDescInstance,const UDataLayerInstance * DataLayer)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const FWorldPartitionActorDescInstance * ActorDescInstance,const UDataLayerInstance * DataLayer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1024676"></a>

## FDataLayerActorDescTreeItem::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 43 · prototype

```
FDataLayerActorDescTreeItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FInteractivePredicate,const FWorldPartitionActorDescInstance * ActorDescInstance,const UDataLayerInstance * DataLayer)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const FWorldPartitionActorDescInstance * ActorDescInstance,const UDataLayerInstance * DataLayer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1024677"></a>

## FDataLayerActorDescTreeItem::FDataLayerActorDescTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 45 · function

```
FDataLayerActorDescTreeItem::FDataLayerActorDescTreeItem(const FDataLayerActorDescTreeItemData & InData)
```

AST · строки 45–61

```
46 Инициализирует — : FActorDescTreeItem(InData.ActorGuid, InData.ContainerInstance) , DataLayer(InData.DataLayer) , IDDataLayerActorDesc(FDataLayerActorDescTreeItem::ComputeTreeItemID(InData.ActorGuid, InData.ContainerInstance, InData.DataLayer.Get()))
50 Если (ActorDescHandle.IsValid())
52   Объявляет — UActorDescContainerInstance* ContainerInstance = ActorDescHandle->GetContainerInstance();
53   Объявляет — UWorld* OwningWorld = ContainerInstance->GetOuterWorldPartition()->GetWorld();
54   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld);
55   Объявляет — ULevel* Level = ContainerInstance->GetTypedOuter<UWorld>()->PersistentLevel;
56   Если (LevelInstanceSubsystem && Level && (Level != OwningWorld->GetCurrentLevel()))
58     Записывает в DisplayString значение LevelInstanceSubsystem->PrefixWithParentLevelInstanceActorLabels(DisplayString, Level)
```

<a id="sym-1024678"></a>

## FDataLayerActorDescTreeItem::GetDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 63 · function

```
UDataLayerInstance * FDataLayerActorDescTreeItem::GetDataLayer() const
```

Возвращает результат DataLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает DataLayer.Get()
```

<a id="sym-1024679"></a>

## FDataLayerActorDescTreeItem::ComputeTreeItemID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 65 · function

```
FSceneOutlinerTreeItemID FDataLayerActorDescTreeItem::ComputeTreeItemID(FGuid InActorGuid,UActorDescContainerInstance * InContainerInstance,const UDataLayerInstance * InDataLayer)
```

AST · строки 65–74

```
67 Объявляет — FObjectKey ContainerKey(InContainerInstance);
68 Объявляет — FObjectKey DataLayerInstanceKey(InDataLayer);
70 Объявляет — FArchiveMD5 Ar;
71 Операция — Ar << InActorGuid << ContainerKey << DataLayerInstanceKey
73 Возвращает FSceneOutlinerTreeItemID(Ar.GetGuidFromHash())
```

<a id="sym-1024680"></a>

## FDataLayerActorDescTreeItem::Filter

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 76 · function

```
bool FDataLayerActorDescTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 76–79

```
78 Возвращает Pred.Execute(*ActorDescHandle, DataLayer.Get())
```

<a id="sym-1024681"></a>

## FDataLayerActorDescTreeItem::GetInteractiveState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 81 · function

```
bool FDataLayerActorDescTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 81–84

```
83 Возвращает Pred.Execute(*ActorDescHandle, DataLayer.Get())
```

<a id="sym-1024682"></a>

## FDataLayerActorDescTreeItem::IsValid

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 87 · function

```
bool FDataLayerActorDescTreeItem::IsValid() const
```

AST · строки 87–87

```
87 Возвращает ActorDescHandle.IsValid() && DataLayer.IsValid()
```

<a id="sym-1024683"></a>

## FDataLayerActorDescTreeItem::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 88 · function

```
FSceneOutlinerTreeItemID FDataLayerActorDescTreeItem::GetID() const
```

AST · строки 88–88

```
88 Возвращает IDDataLayerActorDesc
```

<a id="sym-1024684"></a>

## FDataLayerActorDescTreeItem::ShouldShowVisibilityState

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 89 · function

```
bool FDataLayerActorDescTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-1024685"></a>

## FDataLayerActorDescTreeItem::HasVisibilityInfo

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 90 · function

```
bool FDataLayerActorDescTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1024686"></a>

## FDataLayerActorDescTreeItem::OnVisibilityChanged

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 91 · function

```
void FDataLayerActorDescTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1024687"></a>

## FDataLayerActorDescTreeItem::GetVisibility

Source/Editor/DataLayerEditor/Private/DataLayer/DataLayersActorDescTreeItem.h, строка 92 · function

```
bool FDataLayerActorDescTreeItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1024688"></a>

## UExternalDataLayerFactory::UExternalDataLayerFactory

Source/Editor/DataLayerEditor/Private/DataLayer/ExternalDataLayerFactory.cpp, строка 9 · function

```
UExternalDataLayerFactory::UExternalDataLayerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–16

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UExternalDataLayerAsset::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditorImport значение false
15 Записывает в bEditAfterNew значение true
```

<a id="sym-1024689"></a>

## UExternalDataLayerFactory::CanCreateNew

Source/Editor/DataLayerEditor/Private/DataLayer/ExternalDataLayerFactory.cpp, строка 18 · function

```
bool UExternalDataLayerFactory::CanCreateNew() const
```

AST · строки 18–25

```
20 Если (!GetDefault<UEditorExperimentalSettings>()->bEnableWorldPartitionExternalDataLayers)
22   Возвращает false
24 Возвращает Super::CanCreateNew()
```

<a id="sym-1024690"></a>

## UExternalDataLayerFactory::FactoryCreateNew

Source/Editor/DataLayerEditor/Private/DataLayer/ExternalDataLayerFactory.cpp, строка 27 · function

```
UObject * UExternalDataLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–32

```
29 Объявляет — UDataLayerAsset* DataLayerAsset = NewObject<UExternalDataLayerAsset>(InParent, InName, Flags);
30 Вызывает DataLayerAsset->OnCreated()
31 Возвращает DataLayerAsset
```

<a id="sym-1024691"></a>

## SDataLayerBrowser::Construct

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 62 · function

```
void SDataLayerBrowser::Construct(const FArguments & InArgs)
```

AST · строки 62–212

```
64 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Объявляет — FDetailsViewArgs Args;
66 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
67 Записывает в Args.bAllowSearch значение true
68 Записывает в Args.bAllowFavoriteSystem значение true
69 Записывает в Args.bHideSelectionTip значение true
70 Записывает в Args.bShowObjectLabel значение true
71 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
72 Записывает в Args.ColumnWidth значение 0.5f
73 Записывает в DetailsWidget значение PropertyModule.CreateDetailView(Args)
74 Вызывает DetailsWidget->SetVisibility(EVisibility::Visible)
78 Вызывает SAssignNew(DataLayerContentsHeader, SBorder) .BorderImage(FAppStyle::GetBrush("DataLayerBrowser.DataLayerContentsQuickbarBackground")) .Visibility(EVisibility::Visible)
85 Объявляет — FGetTextForItem InternalNameInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>()) { if (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer()) { return DataLayerInstance->GetFName().ToString(); } } else if (const FDataLayerActorTreeItem* DataLayerActorTreeItem = Item.CastTo<FDataLayerActorTreeItem>()) { if (const AActor* Actor = DataLayerActorTreeItem->GetActor()) { return Actor->GetFName().ToString(); } } else if (const FDataLayerActorDescTreeItem* ActorDescItem = Item.CastTo<FDataLayerActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { return ActorDescInstance->GetActorNameString(); } } return FString(); });
111 Объявляет — FGetTextForItem InternalInitialRuntimeStateInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>()) { if (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer()) { if (DataLayerInstance->IsRuntime()) { return GetDataLayerRuntimeStateName(DataLayerInstance->GetInitialRuntimeState()); } } } return FString(); });
126 Объявляет — FGetTextForItem InternalStreamingPriorityInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>()) { if (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer()) { if (DataLayerInstance->GetStreamingPriority() != 0) { return FString::FromInt(DataLayerInstance->GetStreamingPriority()); } } } return FString(); });
141 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
142 Записывает в InitOptions.OutlinerIdentifier значение TEXT("DataLayerEditorOutliner")
143 Записывает в InitOptions.bShowHeaderRow значение true
144 Записывает в InitOptions.bShowParentTree значение true
145 Записывает в InitOptions.bShowCreateNewFolder значение false
146 Записывает в InitOptions.bShowTransient значение true
147 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this](SSceneOutliner* Outliner) { return new FDataLayerMode(FDataLayerModeParams(Outliner, this, nullptr)); })
148 Вызывает InitOptions.ColumnMap.Add(FDataLayerOutlinerIsVisibleColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDataLayerOutlinerIsVisibleColumn(InSceneOutliner)); })))
149 Вызывает InitOptions.ColumnMap.Add(FDataLayerOutlinerIsLoadedInEditorColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 1, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDataLayerOutlinerIsLoadedInEditorColumn(InSceneOutliner)); })))
150 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 2, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
151 Вызывает InitOptions.ColumnMap.Add(FDataLayerOutlinerDeleteButtonColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDataLayerOutlinerDeleteButtonColumn(InSceneOutliner)); })))
152 Вызывает InitOptions.ColumnMap.Add("ID Name", FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateStatic(&FTextInfoColumn::CreateTextInfoColumn, FName("ID Name"), InternalNameInfoText, LOCTEXT("DataLayerIDNameToolTip", "ID Name")), true, TOptional<float>(), LOCTEXT("DataLayerIDName", "ID Name")))
153 Вызывает InitOptions.ColumnMap.Add("Initial State", FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateStatic(&FTextInfoColumn::CreateTextInfoColumn, FName("Initial State"), InternalInitialRuntimeStateInfoText, LOCTEXT("DataLayerInitialRuntimeStateToolTip", "Initial Runtime State")), true, TOptional<float>(), LOCTEXT("DataLayerInitialState", "Initial State")))
154 Вызывает InitOptions.ColumnMap.Add(FDataLayerOutlinerHasErrorsColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 100, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDataLayerOutlinerHasErrorsColumn(InSceneOutliner)); }), false))
155 Вызывает InitOptions.ColumnMap.Add(FDataLayerOutlinerDebugColorColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 100, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDataLayerOutlinerDebugColorColumn(InSceneOutliner)); })))
156 Вызывает InitOptions.ColumnMap.Add("Streaming Priority", FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateStatic(&FTextInfoColumn::CreateTextInfoColumn, FName("Streaming Priority"), InternalStreamingPriorityInfoText, LOCTEXT("DataLayerStreamingPriorityToolTip", "Streaming Priority")), true, TOptional<float>(), LOCTEXT("DataLayerStreamingPriority", "Streaming Priority")))
157 Записывает в DataLayerOutliner значение SNew(SDataLayerOutliner, InitOptions).IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
159 Операция — SAssignNew(DataLayerContentsSection, SBorder) .Padding(5) .BorderImage(FAppStyle::GetBrush("NoBrush")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ // Data Layer Outliner SNew(SSplitter) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "DetailsView.Splitter") + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ DataLayerOutliner.ToSharedRef() ] ] // Details + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2, 4, 0, 0) [ DetailsWidget.ToSharedRef() ] ] ] ]
194 Операция — ChildSlot [ SAssignNew(ContentAreaBox, SVerticalBox) .IsEnabled_Lambda([]() { if (UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr) { if (ULevel* CurrentLevel = World->GetCurrentLevel() && World->GetCurrentLevel() != World->PersistentLevel ? World->GetCurrentLevel() : nullptr) { World = CurrentLevel->GetTypedOuter<UWorld>(); } return UWorld::IsPartitionedWorld(World); } return false; }) ]
211 Вызывает InitializeDataLayerBrowser()
```

<a id="sym-1024692"></a>

## SDataLayerBrowser::Construct::__anon37482bd70102

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 86 · function

```
FString SDataLayerBrowser::Construct::__anon37482bd70102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 86–109

```
85 Захват лямбды — []
87 Если (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>())
89   Если (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer())
91     Возвращает DataLayerInstance->GetFName().ToString()
94 Иначе
94   Если (const FDataLayerActorTreeItem* DataLayerActorTreeItem = Item.CastTo<FDataLayerActorTreeItem>())
96     Если (const AActor* Actor = DataLayerActorTreeItem->GetActor())
98       Возвращает Actor->GetFName().ToString()
101   Иначе
101     Если (const FDataLayerActorDescTreeItem* ActorDescItem = Item.CastTo<FDataLayerActorDescTreeItem>())
103       Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
105         Возвращает ActorDescInstance->GetActorNameString()
108 Возвращает FString()
```

<a id="sym-1024693"></a>

## SDataLayerBrowser::Construct::__anon37482bd70202

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 112 · function

```
FString SDataLayerBrowser::Construct::__anon37482bd70202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — []
113 Если (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>())
115   Если (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer())
117     Если (DataLayerInstance->IsRuntime())
119       Возвращает GetDataLayerRuntimeStateName(DataLayerInstance->GetInitialRuntimeState())
123 Возвращает FString()
```

<a id="sym-1024694"></a>

## SDataLayerBrowser::Construct::__anon37482bd70302

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 127 · function

```
FString SDataLayerBrowser::Construct::__anon37482bd70302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 127–139

```
126 Захват лямбды — []
128 Если (const FDataLayerTreeItem* DataLayerItem = Item.CastTo<FDataLayerTreeItem>())
130   Если (const UDataLayerInstance* DataLayerInstance = DataLayerItem->GetDataLayer())
132     Если (DataLayerInstance->GetStreamingPriority() != 0)
134       Возвращает FString::FromInt(DataLayerInstance->GetStreamingPriority())
138 Возвращает FString()
```

<a id="sym-1024695"></a>

## SDataLayerBrowser::Construct::__anon37482bd70402

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 147 · function

```
SDataLayerBrowser::Construct::__anon37482bd70402(SSceneOutliner* Outliner)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Возвращает new FDataLayerMode(FDataLayerModeParams(Outliner, this, nullptr))
```

<a id="sym-1024696"></a>

## SDataLayerBrowser::Construct::__anon37482bd70502

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 148 · function

```
SDataLayerBrowser::Construct::__anon37482bd70502(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает MakeShareable(new FDataLayerOutlinerIsVisibleColumn(InSceneOutliner))
```

<a id="sym-1024697"></a>

## SDataLayerBrowser::Construct::__anon37482bd70602

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 149 · function

```
SDataLayerBrowser::Construct::__anon37482bd70602(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает MakeShareable(new FDataLayerOutlinerIsLoadedInEditorColumn(InSceneOutliner))
```

<a id="sym-1024698"></a>

## SDataLayerBrowser::Construct::__anon37482bd70702

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 151 · function

```
SDataLayerBrowser::Construct::__anon37482bd70702(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает MakeShareable(new FDataLayerOutlinerDeleteButtonColumn(InSceneOutliner))
```

<a id="sym-1024699"></a>

## SDataLayerBrowser::Construct::__anon37482bd70802

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 154 · function

```
SDataLayerBrowser::Construct::__anon37482bd70802(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает MakeShareable(new FDataLayerOutlinerHasErrorsColumn(InSceneOutliner))
```

<a id="sym-1024700"></a>

## SDataLayerBrowser::Construct::__anon37482bd70902

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 155 · function

```
SDataLayerBrowser::Construct::__anon37482bd70902(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Возвращает MakeShareable(new FDataLayerOutlinerDebugColorColumn(InSceneOutliner))
```

<a id="sym-1024701"></a>

## SDataLayerBrowser::Construct::__anon37482bd70a02

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 198 · function

```
SDataLayerBrowser::Construct::__anon37482bd70a02()
```

Лямбда AST · строки 198–208

```
197 Захват лямбды — []
199 Если (UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr)
201   Если (ULevel* CurrentLevel = World->GetCurrentLevel() && World->GetCurrentLevel() != World->PersistentLevel ? World->GetCurrentLevel() : nullptr)
203     Записывает в World значение CurrentLevel->GetTypedOuter<UWorld>()
205   Возвращает UWorld::IsPartitionedWorld(World)
207 Возвращает false
```

<a id="sym-1024702"></a>

## SDataLayerBrowser::SyncDataLayerBrowserToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 214 · function

```
void SDataLayerBrowser::SyncDataLayerBrowserToDataLayer(const UDataLayerInstance * DataLayer)
```

AST · строки 214–227

```
216 Объявляет — FSceneOutlinerTreeItemPtr Item = DataLayerOutliner->GetTreeItem(DataLayer);
217 Если (Item.IsValid())
219   Вызывает DataLayerOutliner->SetItemSelection(Item, true, ESelectInfo::OnMouseClick)
220   Объявляет — FSceneOutlinerTreeItemPtr Parent = Item->GetParent();
221   Цикл с условием — while(Parent.IsValid())
223     Вызывает DataLayerOutliner->SetItemExpansion(Parent, true)
224     Записывает в Parent значение Parent->GetParent()
225   Операция — ;
```

<a id="sym-1024703"></a>

## SDataLayerBrowser::OnSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 229 · function

```
void SDataLayerBrowser::OnSelectionChanged(TSet<TWeakObjectPtr<const UDataLayerInstance>> & InSelectedDataLayersSet)
```

AST · строки 229–242

```
231 Записывает в SelectedDataLayersSet значение InSelectedDataLayersSet
232 Объявляет — TArray<UObject*> SelectedDataLayers;
233 Перебор — for (const auto& WeakDataLayer : SelectedDataLayersSet)
235   Если (WeakDataLayer.IsValid())
237     Объявляет — UDataLayerInstance* DataLayer = const_cast<UDataLayerInstance*>(WeakDataLayer.Get());
238     Вызывает SelectedDataLayers.Add(DataLayer)
241 Вызывает DetailsWidget->SetObjects(SelectedDataLayers, /*bForceRefresh*/ true)
```

<a id="sym-1024704"></a>

## SDataLayerBrowser::InitializeDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.cpp, строка 245 · function

```
void SDataLayerBrowser::InitializeDataLayerBrowser()
```

AST · строки 245–262

```
247 Вызывает ContentAreaBox->ClearChildren()
248 Операция — ContentAreaBox->AddSlot() .AutoHeight() .FillHeight(1.0f) [ DataLayerContentsSection.ToSharedRef() ]
255 Операция — ContentAreaBox->AddSlot() .AutoHeight() .VAlign(VAlign_Bottom) .MaxHeight(23) [ DataLayerContentsHeader.ToSharedRef() ]
```

<a id="sym-1024705"></a>

## SDataLayerBrowser::SLATE_BEGIN_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.h, строка 23 · function

```
SDataLayerBrowser::SLATE_BEGIN_ARGS(SDataLayerBrowser)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1024706"></a>

## SDataLayerBrowser::SLATE_END_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.h, строка 24 · prototype

```
SDataLayerBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1024707"></a>

## SDataLayerBrowser::SyncDataLayerBrowserToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.h, строка 34 · prototype

```
void SDataLayerBrowser::SyncDataLayerBrowserToDataLayer(const UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024702)

<a id="sym-1024708"></a>

## SDataLayerBrowser::OnSelectionChanged

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.h, строка 35 · prototype

```
void SDataLayerBrowser::OnSelectionChanged(TSet<TWeakObjectPtr<const UDataLayerInstance>> & SelectedDataLayersSet)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024703)

<a id="sym-1024709"></a>

## SDataLayerBrowser::InitializeDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerBrowser.h, строка 38 · prototype

```
void SDataLayerBrowser::InitializeDataLayerBrowser()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024704)

<a id="sym-1024710"></a>

## SDataLayerOutliner::CustomAddToToolbar

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 29 · function

```
void SDataLayerOutliner::CustomAddToToolbar(TSharedPtr<SHorizontalBox> Toolbar)
```

AST · строки 29–63

```
31 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .IsEnabled(this, &SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddSelectedActorsToSelectedDataLayersTooltip", "Add selected actors to selected Data Layers")) .OnClicked(this, &SDataLayerOutliner::OnAddSelectedActorsToSelectedDataLayersClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("DataLayerBrowser.AddSelection")) ] ]
48 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .IsEnabled(this, &SDataLayerOutliner::CanRemoveSelectedActorsFromSelectedDataLayers) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("RemoveSelectedActorsFromSelectedDataLayersTooltip", "Remove selected actors from selected Data Layers")) .OnClicked(this, &SDataLayerOutliner::OnRemoveSelectedActorsFromSelectedDataLayersClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("DataLayerBrowser.RemoveSelection")) ] ]
```

<a id="sym-1024711"></a>

## SDataLayerOutliner::GetSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 65 · function

```
TArray<UDataLayerInstance * > SDataLayerOutliner::GetSelectedDataLayers() const
```

AST · строки 65–73

```
67 Объявляет — FSceneOutlinerItemSelection ItemSelection(GetSelection());
68 Объявляет — TArray<FDataLayerTreeItem*> SelectedDataLayerItems;
69 Вызывает ItemSelection.Get<FDataLayerTreeItem>(SelectedDataLayerItems)
70 Объявляет — TArray<UDataLayerInstance*> ValidSelectedDataLayers;
71 Вызывает Algo::TransformIf(SelectedDataLayerItems, ValidSelectedDataLayers, [](const auto Item) { return Item && Item->GetDataLayer(); }, [](const auto Item) { return Item->GetDataLayer(); })
72 Возвращает ValidSelectedDataLayers
```

<a id="sym-1024712"></a>

## SDataLayerOutliner::GetSelectedDataLayers::__anona0337c250102

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 71 · function

```
SDataLayerOutliner::GetSelectedDataLayers::__anona0337c250102(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024712)

<a id="sym-1024713"></a>

## SDataLayerOutliner::GetSelectedDataLayers::__anona0337c250202

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 71 · function

```
SDataLayerOutliner::GetSelectedDataLayers::__anona0337c250202(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024713)

<a id="sym-1024714"></a>

## SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 75 · function

```
bool SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers() const
```

AST · строки 75–92

```
77 Если (GEditor->GetSelectedActorCount() > 0)
79   Объявляет — TArray<UDataLayerInstance*> SelectedDataLayerInstances = GetSelectedDataLayers();
80   Если (!SelectedDataLayerInstances.IsEmpty())
82     Объявляет — TArray<AActor*> SelectedActors;
83     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
85     Объявляет — const bool bSelectedActorsAreAllUserManaged = Algo::AllOf(SelectedActors, [](const AActor* Actor) { return Actor->IsUserManaged(); });
86     Объявляет — const bool bAllSelectedDataLayersCanAddActors = Algo::AllOf(SelectedDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->CanUserAddActors(); });
88     Возвращает bAllSelectedDataLayersCanAddActors && bSelectedActorsAreAllUserManaged
91 Возвращает false
```

<a id="sym-1024715"></a>

## SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers::__anona0337c250302

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 85 · function

```
SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers::__anona0337c250302(const AActor* Actor)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает Actor->IsUserManaged()
```

<a id="sym-1024716"></a>

## SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers::__anona0337c250402

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 86 · function

```
SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers::__anona0337c250402(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает DataLayerInstance->CanUserAddActors()
```

<a id="sym-1024717"></a>

## SDataLayerOutliner::CanRemoveSelectedActorsFromSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 94 · function

```
bool SDataLayerOutliner::CanRemoveSelectedActorsFromSelectedDataLayers() const
```

Возвращает результат CanAddSelectedActorsToSelectedDataLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает CanAddSelectedActorsToSelectedDataLayers()
```

<a id="sym-1024718"></a>

## SDataLayerOutliner::OnAddSelectedActorsToSelectedDataLayersClicked

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 99 · function

```
FReply SDataLayerOutliner::OnAddSelectedActorsToSelectedDataLayersClicked()
```

AST · строки 99–108

```
101 Если (CanAddSelectedActorsToSelectedDataLayers())
103   Объявляет — TArray<UDataLayerInstance*> SelectedDataLayers = GetSelectedDataLayers();
104   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToSelectedDataLayers", "Add Selected Actor(s) to Selected Data Layer(s)"));
105   Вызывает UDataLayerEditorSubsystem::Get()->AddSelectedActorsToDataLayers(SelectedDataLayers)
107 Возвращает FReply::Handled()
```

<a id="sym-1024719"></a>

## SDataLayerOutliner::OnRemoveSelectedActorsFromSelectedDataLayersClicked

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.cpp, строка 110 · function

```
FReply SDataLayerOutliner::OnRemoveSelectedActorsFromSelectedDataLayersClicked()
```

AST · строки 110–119

```
112 Если (CanRemoveSelectedActorsFromSelectedDataLayers())
114   Объявляет — TArray<UDataLayerInstance*> SelectedDataLayers = GetSelectedDataLayers();
115   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSelectedActorsFromSelectedDataLayers", "Remove Selected Actors from Selected Data Layers"));
116   Вызывает UDataLayerEditorSubsystem::Get()->RemoveSelectedActorsFromDataLayers(SelectedDataLayers)
118 Возвращает FReply::Handled()
```

<a id="sym-1024720"></a>

## SDataLayerOutliner::Construct

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 15 · function

```
void SDataLayerOutliner::Construct(const FArguments & InArgs,const FSceneOutlinerInitializationOptions & InitOptions)
```

Передаёт управление SSceneOutliner::Construct с аргументами InArgs, InitOptions. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает SSceneOutliner::Construct(InArgs, InitOptions)
```

<a id="sym-1024721"></a>

## SDataLayerOutliner::SDataLayerOutliner

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 20 · function

```
SDataLayerOutliner::SDataLayerOutliner()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1024722"></a>

## SDataLayerOutliner::~SDataLayerOutliner

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 21 · prototype

```
SDataLayerOutliner::~SDataLayerOutliner()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024723"></a>

## SDataLayerOutliner::CustomAddToToolbar

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 23 · prototype

```
void SDataLayerOutliner::CustomAddToToolbar(TSharedPtr<class SHorizontalBox> Toolbar)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024710)

<a id="sym-1024724"></a>

## SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 25 · prototype

```
bool SDataLayerOutliner::CanAddSelectedActorsToSelectedDataLayers() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024714)

<a id="sym-1024725"></a>

## SDataLayerOutliner::CanRemoveSelectedActorsFromSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 26 · prototype

```
bool SDataLayerOutliner::CanRemoveSelectedActorsFromSelectedDataLayers() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024717)

<a id="sym-1024726"></a>

## SDataLayerOutliner::OnAddSelectedActorsToSelectedDataLayersClicked

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 27 · prototype

```
FReply SDataLayerOutliner::OnAddSelectedActorsToSelectedDataLayersClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024718)

<a id="sym-1024727"></a>

## SDataLayerOutliner::OnRemoveSelectedActorsFromSelectedDataLayersClicked

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 28 · prototype

```
FReply SDataLayerOutliner::OnRemoveSelectedActorsFromSelectedDataLayersClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024719)

<a id="sym-1024728"></a>

## SDataLayerOutliner::GetSelectedDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/SDataLayerOutliner.h, строка 29 · prototype

```
TArray<class UDataLayerInstance * > SDataLayerOutliner::GetSelectedDataLayers() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024711)

<a id="sym-1024729"></a>

## SWorldDataLayersTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 42 · function

```
SWorldDataLayersTreeLabel::SLATE_BEGIN_ARGS(SWorldDataLayersTreeLabel)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1024730"></a>

## SWorldDataLayersTreeLabel::SLATE_END_ARGS

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 43 · function

```
SWorldDataLayersTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 43–81

```
47 Записывает в TreeItemPtr значение StaticCastSharedRef<FWorldDataLayersTreeItem>(WorldDataLayersItem.AsShared())
48 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
50 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) .HeightOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UWorld::StaticClass())) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("LevelIcon_Tooltip", "Level")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SWorldDataLayersTreeLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SWorldDataLayersTreeLabel::GetForegroundColor) ] ]
```

<a id="sym-1024731"></a>

## SWorldDataLayersTreeLabel::IsInActorEditorContext

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 86 · function

```
bool SWorldDataLayersTreeLabel::IsInActorEditorContext() const
```

AST · строки 86–93

```
88 Объявляет — auto Item = TreeItemPtr.Pin();
89 Объявляет — const AWorldDataLayers* WorldDataLayers = Item.IsValid() ? Item->GetWorldDataLayers() : nullptr;
90 Объявляет — const UWorld* OwningWorld = WorldDataLayers ? WorldDataLayers->GetWorld() : nullptr;
91 Объявляет — ULevel* CurrentLevel = (OwningWorld && OwningWorld->GetCurrentLevel() && !OwningWorld->GetCurrentLevel()->IsPersistentLevel()) ? OwningWorld->GetCurrentLevel() : nullptr;
92 Возвращает CurrentLevel && (CurrentLevel == WorldDataLayers->GetLevel())
```

<a id="sym-1024732"></a>

## SWorldDataLayersTreeLabel::GetDisplayText

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 95 · function

```
FText SWorldDataLayersTreeLabel::GetDisplayText() const
```

AST · строки 95–108

```
97 Объявляет — auto Item = TreeItemPtr.Pin();
98 Если (Item.IsValid())
100   Объявляет — FText SuffixText = FText::GetEmpty();
101   Если (IsInActorEditorContext())
103     Записывает в SuffixText значение FText(LOCTEXT("IsCurrentSuffix", " (Current)"))
105   Возвращает FText::Format(LOCTEXT("WorldDataLayersDisplayText", "{0}{1}"), FText::FromString(Item->GetDisplayString()), SuffixText)
107 Возвращает FText()
```

<a id="sym-1024733"></a>

## SWorldDataLayersTreeLabel::GetForegroundColor

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 110 · function

```
FSlateColor SWorldDataLayersTreeLabel::GetForegroundColor() const
```

AST · строки 110–122

```
112 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
114   Возвращает BaseColor.GetValue()
116 Иначе
116   Если (IsInActorEditorContext())
118     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
121 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1024734"></a>

## FWorldDataLayersTreeItem::FWorldDataLayersTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 125 · function

```
FWorldDataLayersTreeItem::FWorldDataLayersTreeItem(AWorldDataLayers * InWorldDataLayers)
```

AST · строки 125–131

```
126 Инициализирует — : ISceneOutlinerTreeItem(Type) , WorldDataLayers(InWorldDataLayers) , ID(InWorldDataLayers)
130 Записывает в Flags.bIsExpanded значение true
```

<a id="sym-1024735"></a>

## FWorldDataLayersTreeItem::GetDisplayString

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 133 · function

```
FString FWorldDataLayersTreeItem::GetDisplayString() const
```

AST · строки 133–141

```
135 Если (const AWorldDataLayers* WorldDataLayersPtr = WorldDataLayers.Get())
137   Вызывает check(WorldDataLayersPtr->GetLevel())
138   Возвращает SceneOutliner::GetWorldDescription(WorldDataLayersPtr->GetLevel()->GetTypedOuter<UWorld>()).ToString()
140 Возвращает LOCTEXT("UnknownWorldDataLayers", "Unknown").ToString()
```

<a id="sym-1024736"></a>

## FWorldDataLayersTreeItem::CanInteract

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 143 · function

```
bool FWorldDataLayersTreeItem::CanInteract() const
```

AST · строки 143–146

```
145 Возвращает !IsReadOnly()
```

<a id="sym-1024737"></a>

## FWorldDataLayersTreeItem::IsReadOnly

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 148 · function

```
bool FWorldDataLayersTreeItem::IsReadOnly() const
```

AST · строки 148–153

```
150 Объявляет — const AWorldDataLayers* WorldDataLayersPtr = WorldDataLayers.Get();
151 Объявляет — UWorld* WorldPtr = WorldDataLayersPtr ? WorldDataLayersPtr->GetLevel()->GetTypedOuter<UWorld>() : nullptr;
152 Возвращает (WorldDataLayersPtr && WorldDataLayersPtr->IsReadOnly()) || !WorldPtr || (WorldPtr->WorldType != EWorldType::Editor)
```

<a id="sym-1024738"></a>

## FWorldDataLayersTreeItem::GenerateLabelWidget

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 155 · function

```
TSharedRef<SWidget> FWorldDataLayersTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SWorldDataLayersTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает SNew(SWorldDataLayersTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1024739"></a>

## FWorldDataLayersTreeItem::GetSortPriority

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.cpp, строка 160 · function

```
int32 FWorldDataLayersTreeItem::GetSortPriority() const
```

AST · строки 160–163

```
162 Возвращает CanInteract() ? 0 : 1
```

<a id="sym-1024740"></a>

## FWorldDataLayersTreeItem::FWorldDataLayersTreeItem

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 24 · prototype

```
FWorldDataLayersTreeItem::FWorldDataLayersTreeItem(AWorldDataLayers * InWorldDataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024734)

<a id="sym-1024741"></a>

## FWorldDataLayersTreeItem::GetWorldDataLayers

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 25 · function

```
AWorldDataLayers * FWorldDataLayersTreeItem::GetWorldDataLayers() const
```

Возвращает результат WorldDataLayers.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает WorldDataLayers.Get()
```

<a id="sym-1024742"></a>

## FWorldDataLayersTreeItem::IsValid

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 28 · function

```
bool FWorldDataLayersTreeItem::IsValid() const
```

Возвращает результат WorldDataLayers.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает WorldDataLayers.IsValid()
```

<a id="sym-1024743"></a>

## FWorldDataLayersTreeItem::GetID

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 29 · function

```
FSceneOutlinerTreeItemID FWorldDataLayersTreeItem::GetID() const
```

AST · строки 29–29

```
29 Возвращает ID
```

<a id="sym-1024744"></a>

## FWorldDataLayersTreeItem::GetDisplayString

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 30 · prototype

```
FString FWorldDataLayersTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024735)

<a id="sym-1024745"></a>

## FWorldDataLayersTreeItem::CanInteract

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 31 · prototype

```
bool FWorldDataLayersTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024736)

<a id="sym-1024746"></a>

## FWorldDataLayersTreeItem::GenerateLabelWidget

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 32 · prototype

```
TSharedRef<SWidget> FWorldDataLayersTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024738)

<a id="sym-1024747"></a>

## FWorldDataLayersTreeItem::ShouldShowVisibilityState

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 33 · function

```
bool FWorldDataLayersTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1024748"></a>

## FWorldDataLayersTreeItem::GetSortPriority

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 36 · prototype

```
int32 FWorldDataLayersTreeItem::GetSortPriority() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024739)

<a id="sym-1024749"></a>

## FWorldDataLayersTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 40 · prototype

```
FWorldDataLayersTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const AWorldDataLayers *)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const AWorldDataLayers *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1024750"></a>

## FWorldDataLayersTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 41 · prototype

```
FWorldDataLayersTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const AWorldDataLayers *)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const AWorldDataLayers *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1024751"></a>

## FWorldDataLayersTreeItem::Filter

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 43 · function

```
bool FWorldDataLayersTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 43–46

```
45 Возвращает Pred.Execute(GetWorldDataLayers())
```

<a id="sym-1024752"></a>

## FWorldDataLayersTreeItem::GetInteractiveState

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 48 · function

```
bool FWorldDataLayersTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 48–51

```
50 Возвращает Pred.Execute(GetWorldDataLayers())
```

<a id="sym-1024753"></a>

## FWorldDataLayersTreeItem::IsReadOnly

Source/Editor/DataLayerEditor/Private/DataLayer/WorldDataLayersTreeItem.h, строка 54 · prototype

```
bool FWorldDataLayersTreeItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024737)

<a id="sym-1024754"></a>

## IMPLEMENT_MODULE

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FDataLayerEditorModule,DataLayerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1024755"></a>

## FDataLayerEditorModule::StartupModule

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 43 · function

```
void FDataLayerEditorModule::StartupModule()
```

AST · строки 43–52

```
45 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Вызывает PropertyModule.RegisterCustomClassLayout(NAME_DataLayerInstance, FOnGetDetailCustomizationInstance::CreateStatic(&FDataLayerInstanceDetails::MakeInstance))
48 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
49 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->RegisterObjectNameEditSink(MakeShared<FDataLayerNameEditSink>())
51 Вызывает UToolMenus::Get()->RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FDataLayerEditorModule::RegisterMenus))
```

<a id="sym-1024756"></a>

## FDataLayerEditorModule::ShutdownModule

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 54 · function

```
void FDataLayerEditorModule::ShutdownModule()
```

AST · строки 54–63

```
56 Вызывает UToolMenus::UnRegisterStartupCallback(this)
57 Вызывает UToolMenus::UnregisterOwner(this)
59 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
61   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(NAME_DataLayerInstance)
```

<a id="sym-1024757"></a>

## FDataLayerEditorModule::CreateDataLayerBrowser

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 65 · function

```
TSharedRef<SWidget> FDataLayerEditorModule::CreateDataLayerBrowser()
```

AST · строки 65–70

```
67 Объявляет — TSharedRef<SWidget> NewDataLayerBrowser = SNew(SDataLayerBrowser);
68 Записывает в DataLayerBrowser значение NewDataLayerBrowser
69 Возвращает NewDataLayerBrowser
```

<a id="sym-1024758"></a>

## FDataLayerEditorModule::SyncDataLayerBrowserToDataLayer

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 72 · function

```
void FDataLayerEditorModule::SyncDataLayerBrowserToDataLayer(const UDataLayerInstance * DataLayerInstance)
```

AST · строки 72–79

```
74 Если (DataLayerBrowser.IsValid())
76   Объявляет — TSharedRef<SDataLayerBrowser> Browser = StaticCastSharedRef<SDataLayerBrowser>(DataLayerBrowser.Pin().ToSharedRef());
77   Вызывает Browser->SyncDataLayerBrowserToDataLayer(DataLayerInstance)
```

<a id="sym-1024759"></a>

## FDataLayerEditorModule::AddActorToDataLayers

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 81 · function

```
bool FDataLayerEditorModule::AddActorToDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

AST · строки 81–84

```
83 Возвращает UDataLayerEditorSubsystem::Get()->AddActorToDataLayers(Actor, DataLayers)
```

<a id="sym-1024760"></a>

## FDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 86 · function

```
void FDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 86–89

```
88 Вызывает UDataLayerEditorSubsystem::Get()->SetActorEditorContextCurrentExternalDataLayer(InExternalDataLayerAsset)
```

<a id="sym-1024761"></a>

## FDataLayerEditorModule::MoveActorsToExternalDataLayer

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 91 · function

```
bool FDataLayerEditorModule::MoveActorsToExternalDataLayer(const TArray<AActor * > & InSelectedActors,const UExternalDataLayerInstance * InExternalDataLayerInstance,FText * OutReason)
```

AST · строки 91–102

```
93 Если (InSelectedActors.IsEmpty())
95   Если (OutReason)
97     Записывает в *OutReason значение LOCTEXT("NoActorToProcess", "No actor to process")
99   Возвращает false
101 Возвращает FExternalDataLayerHelper::MoveActorsToExternalDataLayer(InSelectedActors, InExternalDataLayerInstance, OutReason)
```

<a id="sym-1024762"></a>

## UE::Private::DataLayerEditorModule::LogWarningAndNotify

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 106 · function

```
void UE::Private::DataLayerEditorModule::LogWarningAndNotify(const FText & InWarningMessage,const FText & InDetailedMessage)
```

AST · строки 106–115

```
108 Вызывает UE_LOGF(LogWorldPartition, Warning, "%ls : %ls", *InWarningMessage.ToString(), *InDetailedMessage.ToString())
109 Объявляет — FNotificationInfo WarningInfo(InWarningMessage);
110 Записывает в WarningInfo.SubText значение InDetailedMessage
111 Записывает в WarningInfo.ExpireDuration значение 5.0f
112 Записывает в WarningInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
113 Записывает в WarningInfo.HyperlinkText значение LOCTEXT("ShowMessageLogHyperlink", "Show Output Log")
114 Вызывает FSlateNotificationManager::Get().AddNotification(WarningInfo)
```

<a id="sym-1024763"></a>

## UE::Private::DataLayerEditorModule::LogWarningAndNotify::__anonab676d870102

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 112 · function

```
UE::Private::DataLayerEditorModule::LogWarningAndNotify::__anonab676d870102()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-1024764"></a>

## FDataLayerEditorModule::RegisterMenus

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 118 · function

```
void FDataLayerEditorModule::RegisterMenus()
```

AST · строки 118–266

```
120 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
121 Объявляет — FToolUIAction RemoveExternalDataLayerAction;
122 Записывает в RemoveExternalDataLayerAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { FText FailureReason; FScopedTransaction Transaction(LOCTEXT("RemoveActorsFromExternalDataLayer", "Remove Actor(s) From External Data Layer")); TArray<AActor*> ActorsWithExternalDataLayer; Algo::TransformIf(GetSelectedActors(), ActorsWithExternalDataLayer, [](const AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); }, [](AActor* Actor) { return Actor; }); if (!MoveActorsToExternalDataLayer(ActorsWithExternalDataLayer, nullptr, &FailureReason)) { Transaction.Cancel(); const FText WarningMessage = LOCTEXT("RemoveActorsFromExternalDataLayerFailed", "Failed to remove actor(s) from External Data Layer"); UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, FailureReason); } })
135 Записывает в RemoveExternalDataLayerAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { return Algo::AnyOf(GetSelectedActors(), [](AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); }); })
140 Объявляет — auto MoveToExternalDataLayerMenu = [this](UToolMenu* Menu) { TSet<const UExternalDataLayerAsset*> ExternalDataLayerAssets; Algo::TransformIf(GetSelectedActors(), ExternalDataLayerAssets, [](AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); }, [](AActor* Actor) { return Actor->GetExternalDataLayerAsset(); }); FToolMenuSection& Section = Menu->AddSection("External Data Layer Picker"); TSharedRef< SWidget > MenuWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) [ FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu( // OnDataLayerSelectedFunction [this](const UDataLayerInstance* DataLayerInstance) { const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance); if (ExternalDataLayerInstance && ExternalDataLayerInstance->GetExternalDataLayerAsset()) { FText FailureReason; FScopedTransaction Transaction(LOCTEXT("MoveActorsToExternalDataLayer", "Move Actor(s) To External Data Layer")); if (!MoveActorsToExternalDataLayer(GetSelectedActors(), ExternalDataLayerInstance, &FailureReason)) { Transaction.Cancel(); const FText WarningMessage = LOCTEXT("MoveActorsToExternalDataLayerFailed", "Failed to move actor(s) to External Data Layer"); UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, FailureReason); } } }, // OnShouldFilterDataLayerInstanceFunction [ExternalDataLayerAssets](const UDataLayerInstance* DataLayerInstance) { const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance); const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr; return (!ExternalDataLayerAsset || ExternalDataLayerAssets.Contains(ExternalDataLayerAsset)); }) ]; Section.AddEntry(FToolMenuEntry::InitWidget("PickExternalDataLayer", MenuWidget, FText::GetEmpty(), false)); };
180 Объявляет — auto FillExternalDataLayerMenu = [this, RemoveExternalDataLayerAction, MoveToExternalDataLayerMenu](UToolMenu* SubMenu) { FToolMenuSection& ExternalDataLayerSection = SubMenu->AddSection("External Data Layer"); ExternalDataLayerSection.AddMenuEntry( "ActorRemoveFromExternalDataLayerMenu", LOCTEXT("RemoveActorsFromTheirExternalDataLayerMenuEntry", "Remove Actors(s)"), LOCTEXT("RemoveActorsFromTheirExternalDataLayerMenu_ToolTip", "Remove Actor(s) from their External Data Layer"), FSlateIcon(), RemoveExternalDataLayerAction); ExternalDataLayerSection.AddSubMenu( "MoveToExternalDataLayerSubMenu", LOCTEXT("MoveActorsToPickedExternalDataLayerSubMenu", "Move Actor(s) To"), LOCTEXT("MoveActorsToPickedExternalDataLayerSubMenu_ToolTip", "Move Actor(s) to picked External Data Layer"), FNewToolMenuDelegate::CreateLambda(MoveToExternalDataLayerMenu)); };
197 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu");
198 Объявляет — FToolMenuSection& ActorSection = Menu->FindOrAddSection("ActorOptions");
200 Объявляет — FToolUIAction FillExternalDataLayerMenuAction;
201 Записывает в FillExternalDataLayerMenuAction.IsActionVisibleDelegate значение FToolMenuCanExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { UWorld* EditorWorld = GEditor->GetEditorWorldContext().World(); return EditorWorld && EditorWorld->IsPartitionedWorld(); })
206 Записывает в FillExternalDataLayerMenuAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { TArray<AActor*> SelectedActors = GetSelectedActors(); if (Algo::AnyOf(GetSelectedActors(), [](AActor* Actor) { return Actor && !Actor->IsUserManaged(); })) { return false; } UExternalDataLayerManager* ExternalDataLayerManager = SelectedActors.Num() ? UExternalDataLayerManager::GetExternalDataLayerManager(SelectedActors[0]) : nullptr; return ExternalDataLayerManager && ExternalDataLayerManager->HasInjectedExternalDataLayerAssets(); })
217 Объявляет — FToolUIAction ApplyActorEditorContextDataLayersToActorAction;
218 Записывает в ApplyActorEditorContextDataLayersToActorAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { FScopedTransaction Transaction(LOCTEXT("ApplyActorEditorContextDataLayersToActors", "Apply Actor Editor Context Data Layers To Actor(s)")); if (!UDataLayerEditorSubsystem::Get()->ApplyActorEditorContextDataLayersToActors(GetSelectedActors())) { const FText WarningMessage = LOCTEXT("ApplyActorEditorContextDataLayersToActorFailed", "Failed apply actor editor context data layers to actor(s)"); const FText DetailedMessage = LOCTEXT("ApplyActorEditorContextDataLayersToActorFailedDetailed", "See log for details."); UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, DetailedMessage); } })
229 Объявляет — auto FillDataLayerMenu = [this, ApplyActorEditorContextDataLayersToActorAction, FillExternalDataLayerMenu, FillExternalDataLayerMenuAction](UToolMenu* SubMenu) { FToolMenuSection& DataLayerSection = SubMenu->AddSection("Data Layer"); DataLayerSection.AddMenuEntry( "ApplyActorEditorContextDataLayersToActorsMenu", LOCTEXT("ApplyActorEditorContextDataLayersToActorMenuEntry", "Apply Actor Editor Context"), LOCTEXT("ApplyActorEditorContextDataLayersToActorMenu_ToolTip", "Applies the Actor Editor Context's Current Data Layers to the actor(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataLayer.Editor"), ApplyActorEditorContextDataLayersToActorAction); DataLayerSection.AddSubMenu( "ExternalDataLayerSubMenu", LOCTEXT("ExternalDataLayerSubMenu", "External Data Layer"), LOCTEXT("ExternalDataLayerSubMenu_ToolTip", "External Data Layer Utils"), FNewToolMenuDelegate::CreateLambda(FillExternalDataLayerMenu), FillExternalDataLayerMenuAction, EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataLayer.External")); };
250 Объявляет — FToolUIAction FillDataLayerMenuAction;
251 Записывает в FillExternalDataLayerMenuAction.IsActionVisibleDelegate значение FToolMenuCanExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { UWorld* EditorWorld = GEditor->GetEditorWorldContext().World(); return EditorWorld && EditorWorld->IsPartitionedWorld(); })
257 Вызывает ActorSection.AddSubMenu( "ExternalDataLayerSubMenu", LOCTEXT("DataLayerSubMenu", "Data Layer"), LOCTEXT("DataLayerSubMenu_ToolTip", "Data Layer Utils"), FNewToolMenuDelegate::CreateLambda(FillDataLayerMenu), FillDataLayerMenuAction, EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataLayer.Editor"))
```

<a id="sym-1024765"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870202

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 123 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 123–134

```
122 Захват лямбды — [this]
124 Объявляет — FText FailureReason;
125 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveActorsFromExternalDataLayer", "Remove Actor(s) From External Data Layer"));
126 Объявляет — TArray<AActor*> ActorsWithExternalDataLayer;
127 Вызывает Algo::TransformIf(GetSelectedActors(), ActorsWithExternalDataLayer, [](const AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); }, [](AActor* Actor) { return Actor; })
128 Если (!MoveActorsToExternalDataLayer(ActorsWithExternalDataLayer, nullptr, &FailureReason))
130   Вызывает Transaction.Cancel()
131   Объявляет — const FText WarningMessage = LOCTEXT("RemoveActorsFromExternalDataLayerFailed", "Failed to remove actor(s) from External Data Layer");
132   Вызывает UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, FailureReason)
```

<a id="sym-1024766"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870202::__anonab676d870302

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 127 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870202::__anonab676d870302(const AActor* Actor)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает Actor && Actor->GetExternalDataLayerAsset()
```

<a id="sym-1024767"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870202::__anonab676d870402

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 127 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870202::__anonab676d870402(AActor* Actor)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает Actor
```

<a id="sym-1024768"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870502

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 136 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает Algo::AnyOf(GetSelectedActors(), [](AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); })
```

<a id="sym-1024769"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870502::__anonab676d870602

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 137 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870502::__anonab676d870602(AActor* Actor)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает Actor && Actor->GetExternalDataLayerAsset()
```

<a id="sym-1024770"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870702

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 141 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870702(UToolMenu* Menu)
```

Лямбда AST · строки 141–178

```
140 Захват лямбды — [this]
142 Объявляет — TSet<const UExternalDataLayerAsset*> ExternalDataLayerAssets;
143 Вызывает Algo::TransformIf(GetSelectedActors(), ExternalDataLayerAssets, [](AActor* Actor) { return Actor && Actor->GetExternalDataLayerAsset(); }, [](AActor* Actor) { return Actor->GetExternalDataLayerAsset(); })
145 Объявляет — FToolMenuSection& Section = Menu->AddSection("External Data Layer Picker");
146 Объявляет — TSharedRef< SWidget > MenuWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) [ FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu( // OnDataLayerSelectedFunction [this](const UDataLayerInstance* DataLayerInstance) { const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance); if (ExternalDataLayerInstance && ExternalDataLayerInstance->GetExternalDataLayerAsset()) { FText FailureReason; FScopedTransaction Transaction(LOCTEXT("MoveActorsToExternalDataLayer", "Move Actor(s) To External Data Layer")); if (!MoveActorsToExternalDataLayer(GetSelectedActors(), ExternalDataLayerInstance, &FailureReason)) { Transaction.Cancel(); const FText WarningMessage = LOCTEXT("MoveActorsToExternalDataLayerFailed", "Failed to move actor(s) to External Data Layer"); UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, FailureReason); } } }, // OnShouldFilterDataLayerInstanceFunction [ExternalDataLayerAssets](const UDataLayerInstance* DataLayerInstance) { const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance); const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr; return (!ExternalDataLayerAsset || ExternalDataLayerAssets.Contains(ExternalDataLayerAsset)); }) ];
177 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("PickExternalDataLayer", MenuWidget, FText::GetEmpty(), false))
```

<a id="sym-1024771"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870802

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 143 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870802(AActor* Actor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024771)

<a id="sym-1024772"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870902

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 143 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870902(AActor* Actor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024772)

<a id="sym-1024773"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870a02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 154 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870a02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 154–167

```
153 Захват лямбды — [this]
155 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance);
156 Если (ExternalDataLayerInstance && ExternalDataLayerInstance->GetExternalDataLayerAsset())
158   Объявляет — FText FailureReason;
159   Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveActorsToExternalDataLayer", "Move Actor(s) To External Data Layer"));
160   Если (!MoveActorsToExternalDataLayer(GetSelectedActors(), ExternalDataLayerInstance, &FailureReason))
162     Вызывает Transaction.Cancel()
163     Объявляет — const FText WarningMessage = LOCTEXT("MoveActorsToExternalDataLayerFailed", "Failed to move actor(s) to External Data Layer");
164     Вызывает UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, FailureReason)
```

<a id="sym-1024774"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870b02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 170 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870702::__anonab676d870b02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [ExternalDataLayerAssets]
171 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance);
172 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr;
173 Возвращает (!ExternalDataLayerAsset || ExternalDataLayerAssets.Contains(ExternalDataLayerAsset))
```

<a id="sym-1024775"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870c02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 181 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870c02(UToolMenu* SubMenu)
```

Лямбда AST · строки 181–195

```
180 Захват лямбды — [this, RemoveExternalDataLayerAction, MoveToExternalDataLayerMenu]
182 Объявляет — FToolMenuSection& ExternalDataLayerSection = SubMenu->AddSection("External Data Layer");
183 Вызывает ExternalDataLayerSection.AddMenuEntry( "ActorRemoveFromExternalDataLayerMenu", LOCTEXT("RemoveActorsFromTheirExternalDataLayerMenuEntry", "Remove Actors(s)"), LOCTEXT("RemoveActorsFromTheirExternalDataLayerMenu_ToolTip", "Remove Actor(s) from their External Data Layer"), FSlateIcon(), RemoveExternalDataLayerAction)
190 Вызывает ExternalDataLayerSection.AddSubMenu( "MoveToExternalDataLayerSubMenu", LOCTEXT("MoveActorsToPickedExternalDataLayerSubMenu", "Move Actor(s) To"), LOCTEXT("MoveActorsToPickedExternalDataLayerSubMenu_ToolTip", "Move Actor(s) to picked External Data Layer"), FNewToolMenuDelegate::CreateLambda(MoveToExternalDataLayerMenu))
```

<a id="sym-1024776"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870d02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 202 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870d02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — [this]
203 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
204 Возвращает EditorWorld && EditorWorld->IsPartitionedWorld()
```

<a id="sym-1024777"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870e02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 207 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870e02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 207–215

```
206 Захват лямбды — [this]
208 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
209 Если (Algo::AnyOf(GetSelectedActors(), [](AActor* Actor) { return Actor && !Actor->IsUserManaged(); }))
211   Возвращает false
213 Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = SelectedActors.Num() ? UExternalDataLayerManager::GetExternalDataLayerManager(SelectedActors[0]) : nullptr;
214 Возвращает ExternalDataLayerManager && ExternalDataLayerManager->HasInjectedExternalDataLayerAssets()
```

<a id="sym-1024778"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d870e02::__anonab676d870f02

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 209 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d870e02::__anonab676d870f02(AActor* Actor)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает Actor && !Actor->IsUserManaged()
```

<a id="sym-1024779"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d871002

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 219 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d871002(const FToolMenuContext& InContext)
```

Лямбда AST · строки 219–227

```
218 Захват лямбды — [this]
220 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyActorEditorContextDataLayersToActors", "Apply Actor Editor Context Data Layers To Actor(s)"));
221 Если (!UDataLayerEditorSubsystem::Get()->ApplyActorEditorContextDataLayersToActors(GetSelectedActors()))
223   Объявляет — const FText WarningMessage = LOCTEXT("ApplyActorEditorContextDataLayersToActorFailed", "Failed apply actor editor context data layers to actor(s)");
224   Объявляет — const FText DetailedMessage = LOCTEXT("ApplyActorEditorContextDataLayersToActorFailedDetailed", "See log for details.");
225   Вызывает UE::Private::DataLayerEditorModule::LogWarningAndNotify(WarningMessage, DetailedMessage)
```

<a id="sym-1024780"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d871102

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 230 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d871102(UToolMenu* SubMenu)
```

Лямбда AST · строки 230–248

```
229 Захват лямбды — [this, ApplyActorEditorContextDataLayersToActorAction, FillExternalDataLayerMenu, FillExternalDataLayerMenuAction]
231 Объявляет — FToolMenuSection& DataLayerSection = SubMenu->AddSection("Data Layer");
232 Вызывает DataLayerSection.AddMenuEntry( "ApplyActorEditorContextDataLayersToActorsMenu", LOCTEXT("ApplyActorEditorContextDataLayersToActorMenuEntry", "Apply Actor Editor Context"), LOCTEXT("ApplyActorEditorContextDataLayersToActorMenu_ToolTip", "Applies the Actor Editor Context's Current Data Layers to the actor(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataLayer.Editor"), ApplyActorEditorContextDataLayersToActorAction)
239 Вызывает DataLayerSection.AddSubMenu( "ExternalDataLayerSubMenu", LOCTEXT("ExternalDataLayerSubMenu", "External Data Layer"), LOCTEXT("ExternalDataLayerSubMenu_ToolTip", "External Data Layer Utils"), FNewToolMenuDelegate::CreateLambda(FillExternalDataLayerMenu), FillExternalDataLayerMenuAction, EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataLayer.External"))
```

<a id="sym-1024781"></a>

## FDataLayerEditorModule::RegisterMenus::__anonab676d871202

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 252 · function

```
FDataLayerEditorModule::RegisterMenus::__anonab676d871202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — [this]
253 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
254 Возвращает EditorWorld && EditorWorld->IsPartitionedWorld()
```

<a id="sym-1024782"></a>

## FDataLayerEditorModule::GetSelectedActors

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 268 · function

```
TArray<AActor * > FDataLayerEditorModule::GetSelectedActors() const
```

AST · строки 268–275

```
270 Объявляет — TArray<UObject*> SelectedObjects;
271 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(AActor::StaticClass(), /*out*/ SelectedObjects)
272 Объявляет — TArray<AActor*> SelectedActors;
273 Вызывает Algo::TransformIf(SelectedObjects, SelectedActors, [](UObject* Object) { return Object && Object->IsA<AActor>(); }, [](UObject* Object) { return Cast<AActor>(Object); })
274 Возвращает SelectedActors
```

<a id="sym-1024783"></a>

## FDataLayerEditorModule::GetSelectedActors::__anonab676d871302

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 273 · function

```
FDataLayerEditorModule::GetSelectedActors::__anonab676d871302(UObject* Object)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024783)

<a id="sym-1024784"></a>

## FDataLayerEditorModule::GetSelectedActors::__anonab676d871402

Source/Editor/DataLayerEditor/Private/DataLayerEditorModule.cpp, строка 273 · function

```
FDataLayerEditorModule::GetSelectedActors::__anonab676d871402(UObject* Object)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1024784)

<a id="sym-1024785"></a>

## FDataLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerDragDropOp.h, строка 22 · function

```
FDataLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDataLayerDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 22–33

```
26 Перебор — for (const auto& DataLayerInstance : InDataLayerInstances)
28   Если (DataLayerInstance.IsValid())
30     Вызывает DataLayerInstances.Emplace(DataLayerInstance.Get())
```

<a id="sym-1024786"></a>

## FDataLayerDragDropOp::Construct

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerDragDropOp.h, строка 38 · prototype

```
void FDataLayerDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024031)

<a id="sym-1024787"></a>

## FDataLayerActorMoveOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerDragDropOp.h, строка 45 · prototype

```
FDataLayerActorMoveOp::DRAG_DROP_OPERATOR_TYPE(FDataLayerActorMoveOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1024788"></a>

## FDataLayerActorMoveOp::Construct

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerDragDropOp.h, строка 50 · prototype

```
void FDataLayerActorMoveOp::Construct()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024032)

<a id="sym-1024789"></a>

## UDataLayerEditorState::GetCategoryText

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorState.h, строка 16 · prototype

```
FText UDataLayerEditorState::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024036)

Комментарий исходника

```
~ Begin UEditorState Interface
```

<a id="sym-1024790"></a>

## UDataLayerEditorState::CaptureState

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorState.h, строка 18 · prototype

```
FOperationResult UDataLayerEditorState::CaptureState()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024037)

<a id="sym-1024791"></a>

## UDataLayerEditorState::RestoreState

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorState.h, строка 19 · prototype

```
FOperationResult UDataLayerEditorState::RestoreState() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024039)

<a id="sym-1024792"></a>

## FDataLayerCreationParameters::GENERATED_USTRUCT_BODY

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 57 · prototype

```
FDataLayerCreationParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1024793"></a>

## UDataLayerEditorSubsystem::UDataLayerEditorSubsystem

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 92 · prototype

```
UE_API UDataLayerEditorSubsystem::UDataLayerEditorSubsystem()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024072)

<a id="sym-1024794"></a>

## UDataLayerEditorSubsystem::Get

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 94 · prototype

```
UE_API UDataLayerEditorSubsystem * UDataLayerEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024073)

<a id="sym-1024795"></a>

## UDataLayerEditorSubsystem::Initialize

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 101 · prototype

```
UE_API void UDataLayerEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024074)

Комментарий исходника

```
Prepares for use
```

<a id="sym-1024796"></a>

## UDataLayerEditorSubsystem::Deinitialize

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 106 · prototype

```
UE_API void UDataLayerEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024079)

Комментарий исходника

```
Internal cleanup
```

<a id="sym-1024797"></a>

## UDataLayerEditorSubsystem::~UDataLayerEditorSubsystem

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 111 · prototype

```
UDataLayerEditorSubsystem::~UDataLayerEditorSubsystem()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024798"></a>

## UDataLayerEditorSubsystem::GetTickableGameObjectWorld

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 114 · prototype

```
UE_API UWorld * UDataLayerEditorSubsystem::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024087)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-1024799"></a>

## UDataLayerEditorSubsystem::IsTickableInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 115 · function

```
bool UDataLayerEditorSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-1024800"></a>

## UDataLayerEditorSubsystem::GetTickableTickType

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 116 · prototype

```
UE_API ETickableTickType UDataLayerEditorSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024088)

<a id="sym-1024801"></a>

## UDataLayerEditorSubsystem::IsTickable

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 117 · prototype

```
UE_API bool UDataLayerEditorSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024089)

<a id="sym-1024802"></a>

## UDataLayerEditorSubsystem::Tick

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 118 · prototype

```
UE_API void UDataLayerEditorSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024090)

<a id="sym-1024803"></a>

## UDataLayerEditorSubsystem::GetStatId

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 119 · function

```
TStatId UDataLayerEditorSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDataLayerEditorSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDataLayerEditorSubsystem, STATGROUP_Tickables)
```

<a id="sym-1024804"></a>

## UDataLayerEditorSubsystem::BeginDestroy

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 123 · prototype

```
UE_API void UDataLayerEditorSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024092)

Комментарий исходника

```
~ Begin UObject overrides.
```

<a id="sym-1024805"></a>

## UDataLayerEditorSubsystem::OnExecuteActorEditorContextAction

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 127 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,AActor * InActor=nullptr)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024095)

Комментарий исходника

```
~ Begin IActorEditorContextClient interface
```

<a id="sym-1024806"></a>

## UDataLayerEditorSubsystem::CaptureActorEditorContextState

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 128 · prototype

```
UE_API void UDataLayerEditorSubsystem::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024096)

<a id="sym-1024807"></a>

## UDataLayerEditorSubsystem::RestoreActorEditorContextState

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 129 · prototype

```
UE_API void UDataLayerEditorSubsystem::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024097)

<a id="sym-1024808"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextDisplayInfo

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 130 · prototype

```
UE_API bool UDataLayerEditorSubsystem::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024098)

<a id="sym-1024809"></a>

## UDataLayerEditorSubsystem::CanResetContext

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 131 · function

```
bool UDataLayerEditorSubsystem::CanResetContext(UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-1024810"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextWidget

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 132 · prototype

```
UE_API TSharedRef<SWidget> UDataLayerEditorSubsystem::GetActorEditorContextWidget(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024099)

<a id="sym-1024811"></a>

## UDataLayerEditorSubsystem::GetOnActorEditorContextClientChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 133 · function

```
FOnActorEditorContextClientChanged & UDataLayerEditorSubsystem::GetOnActorEditorContextClientChanged()
```

Границы Ctags · строки 133–133

```
133 Возвращает ActorEditorContextClientChanged
```

<a id="sym-1024812"></a>

## UDataLayerEditorSubsystem::AddToActorEditorContext

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 136 · prototype

```
UE_API void UDataLayerEditorSubsystem::AddToActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024100)

Комментарий исходника

```
~ End IActorEditorContextClient interface
```

<a id="sym-1024813"></a>

## UDataLayerEditorSubsystem::RemoveFromActorEditorContext

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 138 · prototype

```
UE_API void UDataLayerEditorSubsystem::RemoveFromActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024101)

<a id="sym-1024814"></a>

## UDataLayerEditorSubsystem::SetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 140 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetActorEditorContextCurrentExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024103)

<a id="sym-1024815"></a>

## UDataLayerEditorSubsystem::GetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 142 · prototype

```
UE_API const UExternalDataLayerAsset * UDataLayerEditorSubsystem::GetActorEditorContextCurrentExternalDataLayer() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024102)

<a id="sym-1024816"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 144 · prototype

```
UE_API TArray<const UDataLayerInstance * > UDataLayerEditorSubsystem::GetDataLayerInstances(const TArray<const UDataLayerAsset * > DataLayerAssets) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024104)

<a id="sym-1024817"></a>

## UDataLayerEditorSubsystem::CreateDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 147 · prototype

```
DataLayerType * UDataLayerEditorSubsystem::CreateDataLayerInstance(AWorldDataLayers * WorldDataLayers,Args &&...InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1024818"></a>

## UDataLayerEditorSubsystem::DECLARE_EVENT_ThreeParams

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 159 · prototype

```
UDataLayerEditorSubsystem::DECLARE_EVENT_ThreeParams(UDataLayerEditorSubsystem,FOnDataLayerChanged,const EDataLayerAction,const TWeakObjectPtr<const UDataLayerInstance> &,const FName &)
```

Явное объявление · строки 159–159

```
Объявляет событие. Аргументы объявления — (UDataLayerEditorSubsystem,FOnDataLayerChanged,const EDataLayerAction,const TWeakObjectPtr<const UDataLayerInstance> &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1024819"></a>

## UDataLayerEditorSubsystem::OnDataLayerChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 160 · function

```
FOnDataLayerChanged & UDataLayerEditorSubsystem::OnDataLayerChanged()
```

Границы Ctags · строки 160–160

```
160 Возвращает DataLayerChanged
```

<a id="sym-1024820"></a>

## UDataLayerEditorSubsystem::DECLARE_EVENT_OneParam

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 163 · prototype

```
UDataLayerEditorSubsystem::DECLARE_EVENT_OneParam(UDataLayerEditorSubsystem,FOnActorDataLayersChanged,const TWeakObjectPtr<AActor> &)
```

Явное объявление · строки 163–163

```
Объявляет событие. Аргументы объявления — (UDataLayerEditorSubsystem,FOnActorDataLayersChanged,const TWeakObjectPtr<AActor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1024821"></a>

## UDataLayerEditorSubsystem::OnActorDataLayersChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 164 · function

```
FOnActorDataLayersChanged & UDataLayerEditorSubsystem::OnActorDataLayersChanged()
```

Границы Ctags · строки 164–164

```
164 Возвращает ActorDataLayersChanged
```

<a id="sym-1024822"></a>

## UDataLayerEditorSubsystem::DECLARE_EVENT_OneParam

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 167 · prototype

```
UDataLayerEditorSubsystem::DECLARE_EVENT_OneParam(UDataLayerEditorSubsystem,FOnActorDataLayersEditorLoadingStateChanged,bool)
```

Явное объявление · строки 167–167

```
Объявляет событие. Аргументы объявления — (UDataLayerEditorSubsystem,FOnActorDataLayersEditorLoadingStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1024823"></a>

## UDataLayerEditorSubsystem::OnActorDataLayersEditorLoadingStateChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 168 · function

```
FOnActorDataLayersEditorLoadingStateChanged & UDataLayerEditorSubsystem::OnActorDataLayersEditorLoadingStateChanged()
```

Границы Ctags · строки 168–168

```
168 Возвращает DataLayerEditorLoadingStateChanged
```

<a id="sym-1024824"></a>

## UDataLayerEditorSubsystem::IsActorValidForDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 175 · function

```
bool UDataLayerEditorSubsystem::IsActorValidForDataLayer(AActor * Actor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1024825"></a>

## UDataLayerEditorSubsystem::IsActorValidForDataLayerInstances

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 184 · prototype

```
UE_API bool UDataLayerEditorSubsystem::IsActorValidForDataLayerInstances(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayerInstances)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024109)

Комментарий исходника

```
Checks to see if the specified actor is in an appropriate state to interact with DataLayers

@param	Actor				The actor to validate
 @param  DataLayerInstances	The data layers used to do the validation
```

<a id="sym-1024826"></a>

## UDataLayerEditorSubsystem::AddActorToDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 194 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddActorToDataLayer(AActor * Actor,UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024121)

Комментарий исходника

```
Adds the actor to the DataLayer.

@param	Actor		The actor to add to the DataLayer
@param	DataLayer	The DataLayer to add the actor to
@return				true if the actor was added.  false is returned if the actor already belongs to the DataLayer.
```

<a id="sym-1024827"></a>

## UDataLayerEditorSubsystem::AddActorToDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 204 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddActorToDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024122)

Комментарий исходника

```
Adds the provided actor to the DataLayers.

@param	Actor		The actor to add to the provided DataLayers
@param	DataLayers	A valid list of DataLayers.
@return				true if the actor was added to at least one of the provided DataLayers.
```

<a id="sym-1024828"></a>

## UDataLayerEditorSubsystem::RemoveActorFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 214 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorFromDataLayer(AActor * Actor,UDataLayerInstance * DataLayerToRemove)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024127)

Комментарий исходника

```
Removes an actor from the specified DataLayer.

@param	Actor			The actor to remove from the provided DataLayer
@param	DataLayerToRemove	The DataLayer to remove the actor from
@return					true if the actor was removed from the DataLayer.  false is returned if the actor already belonged to the DataLayer.
```

<a id="sym-1024829"></a>

## UDataLayerEditorSubsystem::RemoveActorFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 224 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorFromDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024128)

Комментарий исходника

```
Removes the provided actor from the DataLayers.

@param	Actor		The actor to remove from the provided DataLayers
@param	DataLayers	A valid list of DataLayers.
@return				true if the actor was removed from at least one of the provided DataLayers.
```

<a id="sym-1024830"></a>

## UDataLayerEditorSubsystem::RemoveActorFromAllDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 233 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorFromAllDataLayers(AActor * Actor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024125)

Комментарий исходника

```
Removes an actor from all DataLayers.

@param	Actor			The actor to modify
@return					true if the actor was changed.
```

<a id="sym-1024831"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromAllDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 242 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorsFromAllDataLayers(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024126)

Комментарий исходника

```
Removes an actor from all DataLayers.

@param	Actor			The actors to modify
@return					true if any actor was changed.
```

<a id="sym-1024832"></a>

## UDataLayerEditorSubsystem::AddActorsToDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 255 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddActorsToDataLayer(const TArray<AActor * > & Actors,UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024123)

Комментарий исходника

```
Add the actors to the DataLayer

@param	Actors		The actors to add to the DataLayer
@param	DataLayer	The DataLayer to add to
@return				true if at least one actor was added to the DataLayer.  false is returned if all the actors already belonged to the DataLayer.
```

<a id="sym-1024833"></a>

## UDataLayerEditorSubsystem::AddActorsToDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 265 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddActorsToDataLayers(const TArray<AActor * > & Actors,const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024124)

Комментарий исходника

```
Add the actors to the DataLayers

@param	Actors		The actors to add to the DataLayers
@param	DataLayers	A valid list of DataLayers.
@return				true if at least one actor was added to at least one DataLayer.  false is returned if all the actors already belonged to all specified DataLayers.
```

<a id="sym-1024834"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 275 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorsFromDataLayer(const TArray<AActor * > & Actors,UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024129)

Комментарий исходника

```
Removes the actors from the specified DataLayer.

@param	Actors			The actors to remove from the provided DataLayer
@param	DataLayerToRemove	The DataLayer to remove the actors from
@return					true if at least one actor was removed from the DataLayer.  false is returned if all the actors already belonged to the DataLayer.
```

<a id="sym-1024835"></a>

## UDataLayerEditorSubsystem::RemoveActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 285 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveActorsFromDataLayers(const TArray<AActor * > & Actors,const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024130)

Комментарий исходника

```
Remove the actors from the DataLayers

@param	Actors		The actors to remove to the DataLayers
@param	DataLayers	A valid list of DataLayers.
@return				true if at least one actor was removed from at least one DataLayer.  false is returned if none of the actors belonged to any of the specified DataLayers.
```

<a id="sym-1024836"></a>

## UDataLayerEditorSubsystem::AddSelectedActorsToDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 297 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddSelectedActorsToDataLayer(UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024132)

Комментарий исходника

```
Adds selected actors to the DataLayer.

@param	DataLayer	A DataLayer.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the DataLayer.
```

<a id="sym-1024837"></a>

## UDataLayerEditorSubsystem::AddSelectedActorsToDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 306 · prototype

```
UE_API bool UDataLayerEditorSubsystem::AddSelectedActorsToDataLayers(const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024134)

Комментарий исходника

```
Adds selected actors to the DataLayers.

@param	DataLayers	A valid list of DataLayers.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the DataLayers.
```

<a id="sym-1024838"></a>

## UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 315 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayer(UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024133)

Комментарий исходника

```
Removes the selected actors from the DataLayer.

@param	DataLayer	A DataLayer.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the DataLayer.
```

<a id="sym-1024839"></a>

## UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 324 · prototype

```
UE_API bool UDataLayerEditorSubsystem::RemoveSelectedActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024135)

Комментарий исходника

```
Removes selected actors from the DataLayers.

@param	DataLayers	A valid list of DataLayers.
@return				true if at least one actor was removed.
```

<a id="sym-1024840"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 340 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SelectActorsInDataLayer(UDataLayerInstance * DataLayer,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden=false)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024136)

Комментарий исходника

```
Selects/de-selects actors belonging to the DataLayer.

@param	DataLayer						A valid DataLayer.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified.
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1024841"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 352 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SelectActorsInDataLayer(UDataLayerInstance * DataLayer,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<FActorFilter> & Filter)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024137)

Комментарий исходника

```
Selects/de-selects actors belonging to the DataLayer.

@param	DataLayer						A valid DataLayer.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified.
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@param	Filter	[optional]				Actor that don't pass the specified filter restrictions won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1024842"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 364 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SelectActorsInDataLayers(const TArray<UDataLayerInstance * > & DataLayers,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden=false)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024138)

Комментарий исходника

```
Selects/de-selects actors belonging to the DataLayers.

@param	DataLayers						A valid list of DataLayers.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1024843"></a>

## UDataLayerEditorSubsystem::SelectActorsInDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 376 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SelectActorsInDataLayers(const TArray<UDataLayerInstance * > & DataLayers,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<FActorFilter> & Filter)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024139)

Комментарий исходника

```
Selects/de-selects actors belonging to the DataLayers.

@param	DataLayers						A valid list of DataLayers.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@param	Filter	[optional]				Actor that don't pass the specified filter restrictions won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1024844"></a>

## UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 385 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetActorsPinStateInDataLayers(const TArray<UDataLayerInstance * > & DataLayerInstances,const bool bPinned)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024140)

Комментарий исходника

```
Pin/unpin actors belonging to the DataLayers.

@param	DataLayerInstances				A valid list of Data Layer Instances.
@param	bPinned							If true actors are pinned; if false, actors are unpinned.
```

<a id="sym-1024845"></a>

## UDataLayerEditorSubsystem::UpdateActorVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 403 · prototype

```
UE_API bool UDataLayerEditorSubsystem::UpdateActorVisibility(AActor * Actor,bool & bOutSelectionChanged,bool & bOutActorModified,const bool bNotifySelectionChange,const bool bRedrawViewports)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024143)

Комментарий исходника

```
Updates the provided actors visibility in the viewports

@param	Actor						Actor to update
@param	bOutSelectionChanged [OUT]	Whether the Editors selection changed
@param	bOutActorModified [OUT]		Whether the actor was modified
@param	bNotifySelectionChange		If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bRedrawViewports			If true the viewports will be redrawn; if false, they will not
```

<a id="sym-1024846"></a>

## UDataLayerEditorSubsystem::UpdateAllActorsVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 412 · prototype

```
UE_API bool UDataLayerEditorSubsystem::UpdateAllActorsVisibility(const bool bNotifySelectionChange,const bool bRedrawViewports)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024145)

Комментарий исходника

```
Updates the visibility of all actors in the viewports

@param	bNotifySelectionChange		If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bRedrawViewports			If true the viewports will be redrawn; if false, they will not
```

<a id="sym-1024847"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 425 · prototype

```
UE_API void UDataLayerEditorSubsystem::AppendActorsFromDataLayer(UDataLayerInstance * DataLayer,TArray<AActor * > & InOutActors) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024148)

Комментарий исходника

```
Appends all the actors associated with the specified DataLayer.

@param	DataLayer			The DataLayer to find actors for.
@param	InOutActors			The list to append the found actors to.
```

<a id="sym-1024848"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 434 · prototype

```
UE_API void UDataLayerEditorSubsystem::AppendActorsFromDataLayer(UDataLayerInstance * DataLayer,TArray<AActor * > & InOutActors,const TSharedPtr<FActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024149)

Комментарий исходника

```
Appends all the actors associated with the specified DataLayer.

@param	DataLayer			The DataLayer to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1024849"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 443 · prototype

```
UE_API void UDataLayerEditorSubsystem::AppendActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers,TArray<AActor * > & InOutActors) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024150)

Комментарий исходника

```
Appends all the actors associated with ANY of the specified DataLayers.

@param	DataLayers			The DataLayers to find actors for.
@param	InOutActors			The list to append the found actors to.
```

<a id="sym-1024850"></a>

## UDataLayerEditorSubsystem::AppendActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 452 · prototype

```
UE_API void UDataLayerEditorSubsystem::AppendActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers,TArray<AActor * > & InOutActors,const TSharedPtr<FActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024151)

Комментарий исходника

```
Appends all the actors associated with ANY of the specified DataLayers.

@param	DataLayers			The DataLayers to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1024851"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 461 · prototype

```
UE_API TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayer(UDataLayerInstance * DataLayer) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024152)

Комментарий исходника

```
Gets all the actors associated with the specified DataLayer. Analog to AppendActorsFromDataLayer but it returns rather than appends the actors.

@param	DataLayer			The DataLayer to find actors for.
@return						The list to assign the found actors to.
```

<a id="sym-1024852"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 470 · prototype

```
UE_API TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayer(UDataLayerInstance * DataLayer,const TSharedPtr<FActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024153)

Комментарий исходника

```
Gets all the actors associated with the specified DataLayer. Analog to AppendActorsFromDataLayer but it returns rather than appends the actors.

@param	DataLayer			The DataLayer to find actors for.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
@return						The list to assign the found actors to.
```

<a id="sym-1024853"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 479 · prototype

```
UE_API TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024154)

Комментарий исходника

```
Gets all the actors associated with ANY of the specified DataLayers. Analog to AppendActorsFromDataLayers but it returns rather than appends the actors.

@param	DataLayers			The DataLayers to find actors for.
@return						The list to assign the found actors to.
```

<a id="sym-1024854"></a>

## UDataLayerEditorSubsystem::GetActorsFromDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 488 · prototype

```
UE_API TArray<AActor * > UDataLayerEditorSubsystem::GetActorsFromDataLayers(const TArray<UDataLayerInstance * > & DataLayers,const TSharedPtr<FActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024155)

Комментарий исходника

```
Gets all the actors associated with ANY of the specified DataLayers. Analog to AppendActorsFromDataLayers but it returns rather than appends the actors.

@param	DataLayers			The DataLayers to find actors for.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
@return						The list to assign the found actors to.
```

<a id="sym-1024855"></a>

## UDataLayerEditorSubsystem::SetDataLayerVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 497 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetDataLayerVisibility(UDataLayerInstance * DataLayer,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024156)

Комментарий исходника

```
Changes the DataLayer's visibility to the provided state

@param	DataLayer	The DataLayer to affect.
@param	bIsVisible	If true the DataLayer will be visible; if false, the DataLayer will not be visible.
```

<a id="sym-1024856"></a>

## UDataLayerEditorSubsystem::SetDataLayersVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 506 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetDataLayersVisibility(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024157)

Комментарий исходника

```
Changes visibility of the DataLayers to the provided state

@param	DataLayers	The DataLayers to affect
@param	bIsVisible	If true the DataLayers will be visible; if false, the DataLayers will not be visible
```

<a id="sym-1024857"></a>

## UDataLayerEditorSubsystem::ToggleDataLayerVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 514 · prototype

```
UE_API void UDataLayerEditorSubsystem::ToggleDataLayerVisibility(UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024158)

Комментарий исходника

```
Toggles the DataLayer's visibility

@param DataLayer	The DataLayer to affect
```

<a id="sym-1024858"></a>

## UDataLayerEditorSubsystem::ToggleDataLayersVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 522 · prototype

```
UE_API void UDataLayerEditorSubsystem::ToggleDataLayersVisibility(const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024159)

Комментарий исходника

```
Toggles the visibility of all of the DataLayers

@param	DataLayers	The DataLayers to affect
```

<a id="sym-1024859"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 534 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditor(UDataLayerInstance * DataLayer,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024163)

Комментарий исходника

```
Changes the DataLayer's IsLoadedInEditor flag to the provided state

@param	DataLayer						The DataLayer to affect.
@param	bIsLoadedInEditor				The new value of the flag IsLoadedInEditor.
										If True, the Editor loading will consider this DataLayer to load or not an Actor part of this DataLayer.
										An Actor will not be loaded in the Editor if all its DataLayers are not LoadedInEditor.
@param	bIsFromUserChange				If this change originates from a user change or not.
```

<a id="sym-1024860"></a>

## UDataLayerEditorSubsystem::SetDataLayersIsLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 546 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetDataLayersIsLoadedInEditor(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024164)

Комментарий исходника

```
Changes the IsLoadedInEditor flag of the DataLayers to the provided state

@param	DataLayers						The DataLayers to affect
@param	bIsLoadedInEditor				The new value of the flag IsLoadedInEditor.
										If True, the Editor loading will consider this DataLayer to load or not an Actor part of this DataLayer.
										An Actor will not be loaded in the Editor if all its DataLayers are not LoadedInEditor.
@param	bIsFromUserChange				If this change originates from a user change or not.
```

<a id="sym-1024861"></a>

## UDataLayerEditorSubsystem::ToggleDataLayerIsLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 555 · prototype

```
UE_API bool UDataLayerEditorSubsystem::ToggleDataLayerIsLoadedInEditor(UDataLayerInstance * DataLayer,const bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024165)

Комментарий исходника

```
Toggles the DataLayer's IsLoadedInEditor flag

@param	DataLayer						The DataLayer to affect
@param	bIsFromUserChange				If this change originates from a user change or not.
```

<a id="sym-1024862"></a>

## UDataLayerEditorSubsystem::ToggleDataLayersIsLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 564 · prototype

```
UE_API bool UDataLayerEditorSubsystem::ToggleDataLayersIsLoadedInEditor(const TArray<UDataLayerInstance * > & DataLayers,const bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024166)

Комментарий исходника

```
Toggles the IsLoadedInEditor flag of all of the DataLayers

@param	DataLayers						The DataLayers to affect
@param	bIsFromUserChange				If this change originates from a user change or not.
```

<a id="sym-1024863"></a>

## UDataLayerEditorSubsystem::MakeAllDataLayersVisible

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 570 · prototype

```
UE_API void UDataLayerEditorSubsystem::MakeAllDataLayersVisible()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024160)

Комментарий исходника

```
Set the visibility of all DataLayers to true
```

<a id="sym-1024864"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 579 · prototype

```
UE_API UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayerInstance(const UDataLayerAsset * DataLayerAsset) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024174)

Комментарий исходника

```
Gets the UDataLayerInstance associated to the DataLayerAsset

@param	DataLayerAsset	The DataLayerAsset associated to the UDataLayerInstance
@return					The UDataLayerInstance of the provided DataLayerAsset
```

<a id="sym-1024865"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstances

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 588 · prototype

```
UE_API TArray<UDataLayerInstance * > UDataLayerEditorSubsystem::GetDataLayerInstances(const TArray<UDataLayerAsset * > DataLayerAssets) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024175)

Комментарий исходника

```
Gets the UDataLayerInstances associated to the each DataLayerAssets

@param	DataLayerAssets	The array of DataLayerAssets associated to UDataLayerInstances
@return					The array of UDataLayerInstances corresponding to a DataLayerAsset in the DataLayerAssets array
```

<a id="sym-1024866"></a>

## UDataLayerEditorSubsystem::GetDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 596 · prototype

```
UE_API UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayerInstance(const FName & DataLayerInstanceName) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024173)

Комментарий исходника

```
Gets the UDataLayerInstance Object of the DataLayer name

@param	DataLayerName	The name of the DataLayer whose UDataLayerInstance Object is returned
@return					The UDataLayerInstance Object of the provided DataLayer name
```

<a id="sym-1024867"></a>

## UDataLayerEditorSubsystem::AddAllDataLayersTo

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 603 · prototype

```
UE_API void UDataLayerEditorSubsystem::AddAllDataLayersTo(TArray<TWeakObjectPtr<UDataLayerInstance>> & OutDataLayers) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024178)

Комментарий исходника

```
Gets all known DataLayers and appends them to the provided array

@param OutDataLayers[OUT] Output array to store all known DataLayers
```

<a id="sym-1024868"></a>

## UDataLayerEditorSubsystem::CreateDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 612 · prototype

```
UE_API UDataLayerInstance * UDataLayerEditorSubsystem::CreateDataLayerInstance(const FDataLayerCreationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024180)

Комментарий исходника

```
Creates a UDataLayerInstance Object

@param	Parameters The Data Layer Instance creation parameters
@return	The newly created UDataLayerInstance Object
```

<a id="sym-1024869"></a>

## UDataLayerEditorSubsystem::SetParentDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 623 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetParentDataLayer(UDataLayerInstance * DataLayer,UDataLayerInstance * ParentDataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024118)

Комментарий исходника

```
Sets a Parent DataLayer for a specified DataLayer

 @param DataLayer		The child DataLayer.
 @param ParentDataLayer	The parent DataLayer.

 @return	true if succeeded, false if failed.
```

<a id="sym-1024870"></a>

## UDataLayerEditorSubsystem::SetParentDataLayerForDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 632 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetParentDataLayerForDataLayers(const TArray<UDataLayerInstance * > & DataLayers,UDataLayerInstance * ParentDataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024116)

Комментарий исходника

```
Sets a Parent DataLayer for a specified list of DataLayers

 @param DataLayers		The child DataLayers.
 @param ParentDataLayer	The parent DataLayer.
```

<a id="sym-1024871"></a>

## UDataLayerEditorSubsystem::SetDataLayerInitialRuntimeState

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 641 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetDataLayerInitialRuntimeState(UDataLayerInstance * DataLayer,EDataLayerRuntimeState InitialRuntimeState)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024119)

Комментарий исходника

```
Sets the initial runtime state of the DataLayers

@param	DataLayer						The DataLayer to affect
@param	InitialRuntimeState				The initial runtime state.
```

<a id="sym-1024872"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsInitiallyVisible

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 650 · prototype

```
UE_API void UDataLayerEditorSubsystem::SetDataLayerIsInitiallyVisible(UDataLayerInstance * DataLayer,bool bIsInitiallyVisible)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024120)

Комментарий исходника

```
Sets the initial editor visibility state of the DataLayers

@param	DataLayer						The DataLayer to affect
@param	InitialRuntimeState				The initial editor visibility state.
```

<a id="sym-1024873"></a>

## UDataLayerEditorSubsystem::DeleteDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 658 · prototype

```
UE_API void UDataLayerEditorSubsystem::DeleteDataLayers(const TArray<UDataLayerInstance * > & DataLayersToDelete)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024181)

Комментарий исходника

```
Deletes all of the provided DataLayers

@param DataLayersToDelete	A valid list of DataLayer.
```

<a id="sym-1024874"></a>

## UDataLayerEditorSubsystem::DeleteDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 666 · prototype

```
UE_API void UDataLayerEditorSubsystem::DeleteDataLayer(UDataLayerInstance * DataLayerToDelete)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024182)

Комментарий исходника

```
Deletes the provided DataLayer

@param DataLayerToDelete		A valid DataLayer
```

<a id="sym-1024875"></a>

## UDataLayerEditorSubsystem::GetAllDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 672 · prototype

```
UE_API TArray<UDataLayerInstance * > UDataLayerEditorSubsystem::GetAllDataLayers()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024167)

Комментарий исходника

```
Returns all Data Layers
```

<a id="sym-1024876"></a>

## UDataLayerEditorSubsystem::ResetUserSettings

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 677 · prototype

```
UE_API bool UDataLayerEditorSubsystem::ResetUserSettings()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024169)

Комментарий исходника

```
Resets user override settings of all DataLayers
```

<a id="sym-1024877"></a>

## UDataLayerEditorSubsystem::DoesDataLayerContainSelectedActors

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 682 · function

```
bool UDataLayerEditorSubsystem::DoesDataLayerContainSelectedActors(const UDataLayerInstance * DataLayer) const
```

AST · строки 682–682

```
682 Возвращает GetSelectedDataLayersFromEditorSelection().Contains(DataLayer)
```

<a id="sym-1024878"></a>

## UDataLayerEditorSubsystem::HasDeprecatedDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 688 · function

```
bool UDataLayerEditorSubsystem::HasDeprecatedDataLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 688–688

```
688 Возвращает false
```

<a id="sym-1024879"></a>

## UDataLayerEditorSubsystem::SetDataLayerShortName

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 693 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetDataLayerShortName(UDataLayerInstance * InDataLayerInstance,const FString & InNewShortName)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024195)

Комментарий исходника

```
Assign new unique short name to DataLayerInstance if it supports it.
```

<a id="sym-1024880"></a>

## UDataLayerEditorSubsystem::ApplyActorEditorContextDataLayersToActors

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 700 · prototype

```
UE_API bool UDataLayerEditorSubsystem::ApplyActorEditorContextDataLayersToActors(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024198)

Комментарий исходника

```
Move actors to the Actor Editor Context's Data Layers.

@return true if operation succeeded.
```

<a id="sym-1024881"></a>

## UDataLayerEditorSubsystem::PassDataLayersFilter

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 703 · prototype

```
UE_API bool UDataLayerEditorSubsystem::PassDataLayersFilter(UWorld * World,const FWorldPartitionHandle & ActorHandle)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024171)

Комментарий исходника

```
Returns whether the actor handle passes the data layers filter.
```

<a id="sym-1024882"></a>

## UDataLayerEditorSubsystem::UpdateAllViewVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 711 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDataLayerEditorSubsystem::UpdateAllViewVisibility(UDEPRECATED_DataLayer * DataLayerThatChanged)
```

AST · строки 711–711

```
711 Пустое тело функции.
```

<a id="sym-1024883"></a>

## UDataLayerEditorSubsystem::UpdateActorAllViewsVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 715 · function

```
void UDataLayerEditorSubsystem::UpdateActorAllViewsVisibility(AActor * Actor)
```

AST · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1024884"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsDynamicallyLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 719 · function

```
bool UDataLayerEditorSubsystem::SetDataLayerIsDynamicallyLoadedInEditor(UDEPRECATED_DataLayer * DataLayer,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 719–719

```
719 Возвращает false
```

<a id="sym-1024885"></a>

## UDataLayerEditorSubsystem::SetDataLayersIsDynamicallyLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 723 · function

```
bool UDataLayerEditorSubsystem::SetDataLayersIsDynamicallyLoadedInEditor(const TArray<UDEPRECATED_DataLayer * > & DataLayers,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 723–723

```
723 Возвращает false
```

<a id="sym-1024886"></a>

## UDataLayerEditorSubsystem::ToggleDataLayerIsDynamicallyLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 727 · function

```
bool UDataLayerEditorSubsystem::ToggleDataLayerIsDynamicallyLoadedInEditor(UDEPRECATED_DataLayer * DataLayer,const bool bIsFromUserChange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 727–727

```
727 Возвращает false
```

<a id="sym-1024887"></a>

## UDataLayerEditorSubsystem::ToggleDataLayersIsDynamicallyLoadedInEditor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 731 · function

```
bool UDataLayerEditorSubsystem::ToggleDataLayersIsDynamicallyLoadedInEditor(const TArray<UDEPRECATED_DataLayer * > & DataLayers,const bool bIsFromUserChange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 731–731

```
731 Возвращает false
```

<a id="sym-1024888"></a>

## UDataLayerEditorSubsystem::GetDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 735 · function

```
UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayer(const struct FActorDataLayer & ActorDataLayer) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 735–735

```
735 Возвращает nullptr
```

<a id="sym-1024889"></a>

## UDataLayerEditorSubsystem::GetDataLayerFromLabel

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 741 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDataLayerInstance * UDataLayerEditorSubsystem::GetDataLayerFromLabel(const FName & DataLayerLabel) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 741–741

```
741 Возвращает nullptr
```

<a id="sym-1024890"></a>

## UDataLayerEditorSubsystem::RenameDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 745 · function

```
bool UDataLayerEditorSubsystem::RenameDataLayer(UDataLayerInstance * DataLayer,const FName & NewDataLayerLabel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 745–745

```
745 Возвращает false
```

<a id="sym-1024891"></a>

## UDataLayerEditorSubsystem::CreateDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 749 · function

```
UDataLayerInstance * UDataLayerEditorSubsystem::CreateDataLayer(UDataLayerInstance * ParentDataLayer=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 749–749

```
749 Возвращает nullptr
```

<a id="sym-1024892"></a>

## UDataLayerEditorSubsystem::InitializeNewActorDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 760 · prototype

```
UE_API void UDataLayerEditorSubsystem::InitializeNewActorDataLayers(AActor * Actor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024114)

Комментарий исходника

```
Synchronizes an newly created Actor's DataLayers with the DataLayer system

@param	Actor	The actor to initialize
```

<a id="sym-1024893"></a>

## UDataLayerEditorSubsystem::GetSelectedActors

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 767 · prototype

```
UE_API TArray<AActor * > UDataLayerEditorSubsystem::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024131)

Комментарий исходника

```
Find and return the selected actors.

@return				The selected AActor's as a TArray.
```

<a id="sym-1024894"></a>

## UDataLayerEditorSubsystem::GetWorld

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 774 · prototype

```
UE_API UWorld * UDataLayerEditorSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024115)

Комментарий исходника

```
Get the current UWorld object.

@return						The UWorld* object
```

<a id="sym-1024895"></a>

## UDataLayerEditorSubsystem::EditorMapChange

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 777 · prototype

```
UE_API void UDataLayerEditorSubsystem::EditorMapChange()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024106)

Комментарий исходника

```
Delegate handler for FEditorDelegates::MapChange. It internally calls DataLayerChanged.Broadcast.
```

<a id="sym-1024896"></a>

## UDataLayerEditorSubsystem::EditorRefreshDataLayerBrowser

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 780 · prototype

```
UE_API void UDataLayerEditorSubsystem::EditorRefreshDataLayerBrowser()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024107)

Комментарий исходника

```
Delegate handler for FEditorDelegates::RefreshDataLayerBrowser. It internally calls UpdateAllActorsVisibility to refresh the actors of each DataLayer.
```

<a id="sym-1024897"></a>

## UDataLayerEditorSubsystem::PostUndoRedo

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 783 · prototype

```
UE_API void UDataLayerEditorSubsystem::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024108)

Комментарий исходника

```
Delegate handler for FEditorDelegates::PostUndoRedo. It internally calls DataLayerChanged.Broadcast and UpdateAllActorsVisibility to refresh the actors of each DataLayer.
```

<a id="sym-1024898"></a>

## UDataLayerEditorSubsystem::UpdateRegisteredWorldDelegates

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 785 · prototype

```
UE_API void UDataLayerEditorSubsystem::UpdateRegisteredWorldDelegates()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024105)

<a id="sym-1024899"></a>

## UDataLayerEditorSubsystem::OnWorldPartitionInitialized

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 786 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024111)

<a id="sym-1024900"></a>

## UDataLayerEditorSubsystem::OnWorldPartitionUninitialized

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 787 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024112)

<a id="sym-1024901"></a>

## UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 788 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnLoadedActorAddedToLevel(AActor & InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024113)

<a id="sym-1024902"></a>

## UDataLayerEditorSubsystem::OnDataLayerEditorLoadingStateChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 789 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnDataLayerEditorLoadingStateChanged(bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024185)

<a id="sym-1024903"></a>

## UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditorInternal

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 791 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetDataLayerIsLoadedInEditorInternal(UDataLayerInstance * DataLayer,const bool bIsLoadedInEditor,const bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024162)

<a id="sym-1024904"></a>

## UDataLayerEditorSubsystem::BroadcastActorDataLayersChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 793 · prototype

```
UE_API void UDataLayerEditorSubsystem::BroadcastActorDataLayersChanged(const TWeakObjectPtr<AActor> & ChangedActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024183)

<a id="sym-1024905"></a>

## UDataLayerEditorSubsystem::BroadcastDataLayerChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 794 · prototype

```
UE_API void UDataLayerEditorSubsystem::BroadcastDataLayerChanged(const EDataLayerAction Action,const TWeakObjectPtr<const UDataLayerInstance> & ChangedDataLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024184)

<a id="sym-1024906"></a>

## UDataLayerEditorSubsystem::BroadcastDataLayerEditorLoadingStateChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 795 · prototype

```
UE_API void UDataLayerEditorSubsystem::BroadcastDataLayerEditorLoadingStateChanged(bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024186)

<a id="sym-1024907"></a>

## UDataLayerEditorSubsystem::OnSelectionChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 796 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024187)

<a id="sym-1024908"></a>

## UDataLayerEditorSubsystem::RebuildSelectedDataLayersFromEditorSelection

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 797 · prototype

```
UE_API void UDataLayerEditorSubsystem::RebuildSelectedDataLayersFromEditorSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1024909"></a>

## UDataLayerEditorSubsystem::GetSelectedDataLayersFromEditorSelection

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 798 · prototype

```
UE_API const TSet<TWeakObjectPtr<const UDataLayerInstance>> & UDataLayerEditorSubsystem::GetSelectedDataLayersFromEditorSelection() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024194)

<a id="sym-1024910"></a>

## UDataLayerEditorSubsystem::SetParentDataLayerForDataLayersInternal

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 799 · prototype

```
UE_API bool UDataLayerEditorSubsystem::SetParentDataLayerForDataLayersInternal(const TArray<UDataLayerInstance * > & DataLayers,UDataLayerInstance * ParentDataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024117)

<a id="sym-1024911"></a>

## UDataLayerEditorSubsystem::UpdateAllActorsVisibility

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 801 · prototype

```
UE_API bool UDataLayerEditorSubsystem::UpdateAllActorsVisibility(const bool bNotifySelectionChange,const bool bRedrawViewports,ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024146)

<a id="sym-1024912"></a>

## UDataLayerEditorSubsystem::IsActorValidForDataLayerForClasses

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 803 · prototype

```
UE_API bool UDataLayerEditorSubsystem::IsActorValidForDataLayerForClasses(AActor * Actor,const TSet<TSubclassOf<UDataLayerInstance>> & DataLayerInstanceClasses)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024110)

<a id="sym-1024913"></a>

## UDataLayerEditorSubsystem::OnActorPreSpawnInitialization

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 806 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnActorPreSpawnInitialization(AActor * InActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024084)

Комментарий исходника

```
External Data Layer methods
```

<a id="sym-1024914"></a>

## UDataLayerEditorSubsystem::OnNewActorsPlaced

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 807 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnNewActorsPlaced(UObject * InObjToUse,const TArray<AActor * > & InPlacedActors)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024086)

<a id="sym-1024915"></a>

## UDataLayerEditorSubsystem::OnEditorActorReplaced

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 808 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024085)

<a id="sym-1024916"></a>

## UDataLayerEditorSubsystem::OnExternalDataLayerAssetRegistrationStateChanged

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 809 · prototype

```
UE_API void UDataLayerEditorSubsystem::OnExternalDataLayerAssetRegistrationStateChanged(const UExternalDataLayerAsset * ExternalDataLayerAsset,EExternalDataLayerRegistrationState OldState,EExternalDataLayerRegistrationState NewState)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024193)

<a id="sym-1024917"></a>

## UDataLayerEditorSubsystem::OnLevelEditorDragDropWorldSurrogateReferencingObject

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 810 · prototype

```
UE_API TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject> UDataLayerEditorSubsystem::OnLevelEditorDragDropWorldSurrogateReferencingObject(UWorld * ReferencingWorld,const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024192)

<a id="sym-1024918"></a>

## UDataLayerEditorSubsystem::ApplyContext

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 811 · prototype

```
UE_API void UDataLayerEditorSubsystem::ApplyContext(AActor * InActor,bool bInForceTryApply=false,AActor * InReplacedActor=nullptr)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024093)

<a id="sym-1024919"></a>

## UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 812 · prototype

```
UE_API const UExternalDataLayerInstance * UDataLayerEditorSubsystem::GetActorSpawningExternalDataLayerInstance(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024081)

<a id="sym-1024920"></a>

## UDataLayerEditorSubsystem::GetReferencingWorldSurrogateObjectForObject

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 813 · prototype

```
UE_API const UExternalDataLayerAsset * UDataLayerEditorSubsystem::GetReferencingWorldSurrogateObjectForObject(UWorld * ReferencingWorld,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024188)

<a id="sym-1024921"></a>

## UDataLayerEditorSubsystem::MoveActorToDataLayers

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 814 · prototype

```
UE_API bool UDataLayerEditorSubsystem::MoveActorToDataLayers(AActor * InActor,const TArray<UDataLayerInstance * > & InDataLayerInstances)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024196)

<a id="sym-1024922"></a>

## UDataLayerEditorSubsystem::MoveActorToExternalDataLayer

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 815 · prototype

```
UE_API void UDataLayerEditorSubsystem::MoveActorToExternalDataLayer(AActor * InActor,const UExternalDataLayerInstance * InExternalDataLayerInstance,bool bInNotifyFailureReason=true)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024083)

<a id="sym-1024923"></a>

## UDataLayerEditorSubsystem::ShouldHandleActor

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 816 · prototype

```
UE_API bool UDataLayerEditorSubsystem::ShouldHandleActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024080)

<a id="sym-1024924"></a>

## UDataLayerEditorSubsystem::CreateDataLayerInstance

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerEditorSubsystem.h, строка 866 · function

```
DataLayerInstanceType * UDataLayerEditorSubsystem::CreateDataLayerInstance(AWorldDataLayers * WorldDataLayers,Args &&...InArgs)
```

AST · строки 866–881

```
868 Объявляет — UDataLayerInstance* NewDataLayer = nullptr;
870 Если (WorldDataLayers)
872   Записывает в NewDataLayer значение WorldDataLayers->CreateDataLayer<DataLayerInstanceType>(Forward<Args>(InArgs)...)
875 Если (NewDataLayer != nullptr)
877   Вызывает BroadcastDataLayerChanged(EDataLayerAction::Add, NewDataLayer, NAME_None)
880 Возвращает CastChecked<DataLayerInstanceType>(NewDataLayer)
```

<a id="sym-1024925"></a>

## UDataLayerFactory::FactoryCreateNew

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerFactory.h, строка 24 · prototype

```
UObject * UDataLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024200)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1024926"></a>

## FDataLayerPropertyTypeCustomizationHelper::__anonc7cee9a90102

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerPropertyTypeCustomizationHelper.h, строка 17 · function

```
FDataLayerPropertyTypeCustomizationHelper::__anonc7cee9a90102(const UDataLayerInstance*)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает false
```

<a id="sym-1024927"></a>

## FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu

Source/Editor/DataLayerEditor/Public/DataLayer/DataLayerPropertyTypeCustomizationHelper.h, строка 17 · prototype

```
UE_API TSharedRef<SWidget> FDataLayerPropertyTypeCustomizationHelper::CreateDataLayerMenu(TFunction<void (const UDataLayerInstance * DataLayer)> OnDataLayerSelectedFunction,TFunction<bool (const UDataLayerInstance *)> OnShouldFilterDataLayerInstanceFunction=[](const UDataLayerInstance *){})
```

Реализация для этой записи пока не установлена.

<a id="sym-1024928"></a>

## UExternalDataLayerFactory::CanCreateNew

Source/Editor/DataLayerEditor/Public/DataLayer/ExternalDataLayerFactory.h, строка 15 · prototype

```
bool UExternalDataLayerFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024689)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1024929"></a>

## UExternalDataLayerFactory::FactoryCreateNew

Source/Editor/DataLayerEditor/Public/DataLayer/ExternalDataLayerFactory.h, строка 16 · prototype

```
UObject * UExternalDataLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024690)

<a id="sym-1024930"></a>

## FDataLayerEditorModule::StartupModule

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 32 · prototype

```
void FDataLayerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024755)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1024931"></a>

## FDataLayerEditorModule::ShutdownModule

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 37 · prototype

```
void FDataLayerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024756)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1024932"></a>

## FDataLayerEditorModule::CreateDataLayerBrowser

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 42 · prototype

```
TSharedRef<class SWidget> FDataLayerEditorModule::CreateDataLayerBrowser()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024757)

Комментарий исходника

```
Creates a DataLayer Browser widget
```

<a id="sym-1024933"></a>

## FDataLayerEditorModule::SyncDataLayerBrowserToDataLayer

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 47 · prototype

```
void FDataLayerEditorModule::SyncDataLayerBrowserToDataLayer(const UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024758)

Комментарий исходника

```
Selected DataLayer in DataLayer Browser widget
```

<a id="sym-1024934"></a>

## FDataLayerEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 51 · prototype

```
FDataLayerEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedRef<FExtender>,FDataLayersMenuExtender,const TSharedRef<FUICommandList>,const TSet<TWeakObjectPtr<const UDataLayerInstance>> &,const TSet<FDataLayerActor> &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FDataLayersMenuExtender,const TSharedRef<FUICommandList>,const TSet<TWeakObjectPtr<const UDataLayerInstance>> &,const TSet<FDataLayerActor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1024935"></a>

## FDataLayerEditorModule::GetAllDataLayersMenuExtenders

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 52 · function

```
TArray<FDataLayersMenuExtender> & FDataLayerEditorModule::GetAllDataLayersMenuExtenders()
```

Границы Ctags · строки 52–52

```
52 Возвращает DataLayersMenuExtenders
```

<a id="sym-1024936"></a>

## FDataLayerEditorModule::AddActorToDataLayers

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 55 · prototype

```
bool FDataLayerEditorModule::AddActorToDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024759)

Комментарий исходника

```
Implement IDataLayerEditorModule
```

<a id="sym-1024937"></a>

## FDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 56 · prototype

```
void FDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024760)

<a id="sym-1024938"></a>

## FDataLayerEditorModule::RegisterMenus

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 59 · prototype

```
void FDataLayerEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024764)

<a id="sym-1024939"></a>

## FDataLayerEditorModule::MoveToExternalDataLayerMenu

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 60 · prototype

```
void FDataLayerEditorModule::MoveToExternalDataLayerMenu(UToolMenu * Menu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1024940"></a>

## FDataLayerEditorModule::MoveActorsToExternalDataLayer

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 61 · prototype

```
bool FDataLayerEditorModule::MoveActorsToExternalDataLayer(const TArray<AActor * > & InSelectedActors,const UExternalDataLayerInstance * InExternalDataLayerInstance,FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024761)

<a id="sym-1024941"></a>

## FDataLayerEditorModule::GetSelectedActors

Source/Editor/DataLayerEditor/Public/DataLayerEditorModule.h, строка 62 · prototype

```
TArray<AActor * > FDataLayerEditorModule::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024782)

<a id="sym-1024942"></a>

## FCompositeDataTableEditor::FCompositeDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 41 · function

```
FCompositeDataTableEditor::FCompositeDataTableEditor()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1024943"></a>

## FCompositeDataTableEditor::~FCompositeDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 45 · function

```
FCompositeDataTableEditor::~FCompositeDataTableEditor()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1024944"></a>

## FCompositeDataTableEditor::RegisterTabSpawners

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 49 · function

```
void FCompositeDataTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 49–54

```
51 Вызывает FDataTableEditor::RegisterTabSpawners(InTabManager)
53 Вызывает CreateAndRegisterPropertiesTab(InTabManager)
```

<a id="sym-1024945"></a>

## FCompositeDataTableEditor::UnregisterTabSpawners

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 56 · function

```
void FCompositeDataTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 56–65

```
58 Вызывает FDataTableEditor::UnregisterTabSpawners(InTabManager)
60 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
61 Вызывает InTabManager->UnregisterTabSpawner(StackTabId)
63 Вызывает DetailsView.Reset()
64 Вызывает StackTabWidget.Reset()
```

<a id="sym-1024946"></a>

## FCompositeDataTableEditor::CreateAndRegisterRowEditorTab

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 67 · function

```
void FCompositeDataTableEditor::CreateAndRegisterRowEditorTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление RowEditorTabWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–71

```
70 Вызывает RowEditorTabWidget.Reset()
```

<a id="sym-1024947"></a>

## FCompositeDataTableEditor::CreateAndRegisterPropertiesTab

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 73 · function

```
void FCompositeDataTableEditor::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 73–83

```
75 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
76 Объявляет — FDetailsViewArgs DetailsViewArgs;
77 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
78 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
80 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FCompositeDataTableEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Properties")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1024948"></a>

## FCompositeDataTableEditor::InitDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 85 · function

```
void FCompositeDataTableEditor::InitDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

AST · строки 85–143

```
87 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_CompositeDataTableEditor_temp_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetHideTabWell(true) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) // ->Split // ( // FTabManager::NewStack() // ->SetHideTabWell(true) // ->AddTab(StackTabId, ETabState::OpenedTab) // ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(DataTableTabId, ETabState::OpenedTab) ) // ->Split // ( // FTabManager::NewStack() // ->AddTab(RowEditorTabId, ETabState::OpenedTab) // ) ) );
128 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
129 Объявляет — const bool bCreateDefaultToolbar = true;
130 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FDataTableEditorModule::DataTableEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Table)
132 Объявляет — FDataTableEditorModule& DataTableEditorModule = FModuleManager::LoadModuleChecked<FDataTableEditorModule>("DataTableEditor");
133 Вызывает AddMenuExtender(DataTableEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
136 Вызывает GEditor->RegisterForUndo(this)
138 Если (DetailsView.IsValid())
141   Вызывает DetailsView->SetObject(GetEditingObject())
```

<a id="sym-1024949"></a>

## FCompositeDataTableEditor::CanEditRows

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 145 · function

```
bool FCompositeDataTableEditor::CanEditRows() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–148

```
147 Возвращает false
```

<a id="sym-1024950"></a>

## FCompositeDataTableEditor::SpawnTab_Stack

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 150 · function

```
TSharedRef<SDockTab> FCompositeDataTableEditor::SpawnTab_Stack(const FSpawnTabArgs & Args)
```

AST · строки 150–167

```
152 Вызывает check(Args.GetTabId().TabType == StackTabId)
154 Возвращает SNew(SDockTab) .Label(LOCTEXT("StackTitle", "Datatable Stack")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .Padding(2) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ StackTabWidget.ToSharedRef() ] ]
```

<a id="sym-1024951"></a>

## FCompositeDataTableEditor::SpawnTab_Properties

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 169 · function

```
TSharedRef<SDockTab> FCompositeDataTableEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 169–179

```
171 Вызывает check(Args.GetTabId().TabType == PropertiesTabId)
173 Возвращает SNew(SDockTab) .Label(LOCTEXT("PropertiesTitle", "Properties")) .TabColorScale(GetTabColorScale()) [ DetailsView.ToSharedRef() ]
```

<a id="sym-1024952"></a>

## FCompositeDataTableEditor::CreateStackBox

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 181 · function

```
TSharedRef<SWidget> FCompositeDataTableEditor::CreateStackBox()
```

AST · строки 181–192

```
183 Объявляет — UDataTable* Table = Cast<UDataTable>(GetEditingObject());
186 Если (Table)
188   Вызывает Table->SetFlags(RF_Transactional)
191 Возвращает CreateRowEditor(Table)
```

<a id="sym-1024953"></a>

## FCompositeDataTableEditor::CreateRowEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.cpp, строка 194 · function

```
TSharedRef<SRowEditor> FCompositeDataTableEditor::CreateRowEditor(UDataTable * Table)
```

AST · строки 194–199

```
196 Объявляет — UCompositeDataTable* DataTable = Cast<UCompositeDataTable>(Table);
197 Возвращает SNew(SCompositeRowEditor, DataTable)
```

<a id="sym-1024954"></a>

## FCompositeDataTableEditor::FCompositeDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 22 · prototype

```
FCompositeDataTableEditor::FCompositeDataTableEditor()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024942)

Комментарий исходника

```
Constructor
```

<a id="sym-1024955"></a>

## FCompositeDataTableEditor::~FCompositeDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 25 · prototype

```
FCompositeDataTableEditor::~FCompositeDataTableEditor()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024943)

Комментарий исходника

```
Destructor
```

<a id="sym-1024956"></a>

## FCompositeDataTableEditor::RegisterTabSpawners

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 27 · prototype

```
void FCompositeDataTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024944)

<a id="sym-1024957"></a>

## FCompositeDataTableEditor::UnregisterTabSpawners

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 28 · prototype

```
void FCompositeDataTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024945)

<a id="sym-1024958"></a>

## FCompositeDataTableEditor::InitDataTableEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 30 · prototype

```
void FCompositeDataTableEditor::InitDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024948)

<a id="sym-1024959"></a>

## FCompositeDataTableEditor::CanEditRows

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 31 · prototype

```
bool FCompositeDataTableEditor::CanEditRows() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024949)

<a id="sym-1024960"></a>

## FCompositeDataTableEditor::SpawnTab_Properties

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 34 · prototype

```
TSharedRef<SDockTab> FCompositeDataTableEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024951)

Комментарий исходника

```
Spawns the tab with the details view inside
```

<a id="sym-1024961"></a>

## FCompositeDataTableEditor::SpawnTab_Stack

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 37 · prototype

```
TSharedRef<SDockTab> FCompositeDataTableEditor::SpawnTab_Stack(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024950)

Комментарий исходника

```
Spawns the tab with the stack of data tables inside
```

<a id="sym-1024962"></a>

## FCompositeDataTableEditor::CreateAndRegisterRowEditorTab

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 41 · prototype

```
void FCompositeDataTableEditor::CreateAndRegisterRowEditorTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024946)

<a id="sym-1024963"></a>

## FCompositeDataTableEditor::CreateAndRegisterPropertiesTab

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 44 · prototype

```
void FCompositeDataTableEditor::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024947)

Комментарий исходника

```
Helper function for creating and registering the tab containing the properties tab
```

<a id="sym-1024964"></a>

## FCompositeDataTableEditor::CreateStackBox

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 47 · prototype

```
TSharedRef<SWidget> FCompositeDataTableEditor::CreateStackBox()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024952)

<a id="sym-1024965"></a>

## FCompositeDataTableEditor::CreateRowEditor

Source/Editor/DataTableEditor/Private/CompositeDataTableEditor.h, строка 49 · prototype

```
TSharedRef<SRowEditor> FCompositeDataTableEditor::CreateRowEditor(UDataTable * Table)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024953)

<a id="sym-1024966"></a>

## SDataTableModeSeparator::SLATE_BEGIN_ARGS

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 104 · function

```
SDataTableModeSeparator::SLATE_BEGIN_ARGS(SDataTableModeSeparator)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1024967"></a>

## SDataTableModeSeparator::SLATE_END_ARGS

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 105 · function

```
SDataTableModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 105–114

```
109 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-1024968"></a>

## SDataTableModeSeparator::ComputeDesiredSize

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 117 · function

```
FVector2D SDataTableModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 117–122

```
119 Объявляет — const float Height = 20.0f;
120 Объявляет — const float Thickness = 16.0f;
121 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-1024969"></a>

## FDataTableEditor::RegisterTabSpawners

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 127 · function

```
void FDataTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 127–136

```
129 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_Data Table Editor", "Data Table Editor"))
131 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
133 Вызывает CreateAndRegisterDataTableTab(InTabManager)
134 Вызывает CreateAndRegisterDataTableDetailsTab(InTabManager)
135 Вызывает CreateAndRegisterRowEditorTab(InTabManager)
```

<a id="sym-1024970"></a>

## FDataTableEditor::UnregisterTabSpawners

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 138 · function

```
void FDataTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 138–148

```
140 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
142 Вызывает InTabManager->UnregisterTabSpawner(DataTableTabId)
143 Вызывает InTabManager->UnregisterTabSpawner(DataTableDetailsTabId)
144 Вызывает InTabManager->UnregisterTabSpawner(RowEditorTabId)
146 Вызывает DataTableTabWidget.Reset()
147 Вызывает RowEditorTabWidget.Reset()
```

<a id="sym-1024971"></a>

## FDataTableEditor::CreateAndRegisterDataTableTab

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 150 · function

```
void FDataTableEditor::CreateAndRegisterDataTableTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 150–157

```
152 Записывает в DataTableTabWidget значение CreateContentBox()
154 Вызывает InTabManager->RegisterTabSpawner(DataTableTabId, FOnSpawnTab::CreateSP(this, &FDataTableEditor::SpawnTab_DataTable)) .SetDisplayName(LOCTEXT("DataTableTab", "Data Table")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1024972"></a>

## FDataTableEditor::CreateAndRegisterDataTableDetailsTab

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 159 · function

```
void FDataTableEditor::CreateAndRegisterDataTableDetailsTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 159–170

```
161 Объявляет — FPropertyEditorModule & EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
162 Объявляет — FDetailsViewArgs DetailsViewArgs;
163 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
164 Записывает в DetailsViewArgs.bHideSelectionTip значение true
165 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
167 Вызывает InTabManager->RegisterTabSpawner(DataTableDetailsTabId, FOnSpawnTab::CreateSP(this, &FDataTableEditor::SpawnTab_DataTableDetails)) .SetDisplayName(LOCTEXT("DataTableDetailsTab", "Data Table Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1024973"></a>

## FDataTableEditor::CreateAndRegisterRowEditorTab

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 172 · function

```
void FDataTableEditor::CreateAndRegisterRowEditorTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 172–179

```
174 Записывает в RowEditorTabWidget значение CreateRowEditorBox()
176 Вызывает InTabManager->RegisterTabSpawner(RowEditorTabId, FOnSpawnTab::CreateSP(this, &FDataTableEditor::SpawnTab_RowEditor)) .SetDisplayName(LOCTEXT("RowEditorTab", "Row Editor")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1024974"></a>

## FDataTableEditor::FDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 181 · function

```
FDataTableEditor::FDataTableEditor()
```

AST · строки 181–187

```
182 Инициализирует — : RowNameColumnWidth(0) , RowNumberColumnWidth(0) , HighlightedVisibleRowIndex(INDEX_NONE) , SortMode(EColumnSortMode::Ascending)
186 Пустое тело функции.
```

<a id="sym-1024975"></a>

## FDataTableEditor::~FDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 189 · function

```
FDataTableEditor::~FDataTableEditor()
```

AST · строки 189–198

```
191 Вызывает GEditor->UnregisterForUndo(this)
193 Объявляет — UDataTable* Table = GetEditableDataTable();
194 Если (Table)
196   Вызывает SaveLayoutData()
```

<a id="sym-1024976"></a>

## FDataTableEditor::PostUndo

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 200 · function

```
void FDataTableEditor::PostUndo(bool bSuccess)
```

Передаёт управление HandleUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает HandleUndoRedo()
```

<a id="sym-1024977"></a>

## FDataTableEditor::PostRedo

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 205 · function

```
void FDataTableEditor::PostRedo(bool bSuccess)
```

Передаёт управление HandleUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает HandleUndoRedo()
```

<a id="sym-1024978"></a>

## FDataTableEditor::HandleUndoRedo

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 210 · function

```
void FDataTableEditor::HandleUndoRedo()
```

AST · строки 210–218

```
212 Объявляет — const UDataTable* Table = GetDataTable();
213 Если (Table)
215   Вызывает HandlePostChange()
216   Вызывает CallbackOnDataTableUndoRedo.ExecuteIfBound()
```

<a id="sym-1024979"></a>

## FDataTableEditor::PreChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 220 · function

```
void FDataTableEditor::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 220–222

```
221 Пустое тело функции.
```

<a id="sym-1024980"></a>

## FDataTableEditor::PostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 224 · function

```
void FDataTableEditor::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 224–231

```
226 Объявляет — const UDataTable* Table = GetDataTable();
227 Если (Struct && Table && (Table->GetRowStruct() == Struct))
229   Вызывает HandlePostChange()
```

<a id="sym-1024981"></a>

## FDataTableEditor::SelectionChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 233 · function

```
void FDataTableEditor::SelectionChange(const UDataTable * Changed,FName RowName)
```

AST · строки 233–246

```
235 Объявляет — const UDataTable* Table = GetDataTable();
236 Если (Changed == Table)
238   Объявляет — const bool bSelectionChanged = HighlightedRowName != RowName;
239   Вызывает SetHighlightedRow(RowName)
241   Если (bSelectionChanged)
243     Вызывает CallbackOnRowHighlighted.ExecuteIfBound(HighlightedRowName)
```

<a id="sym-1024982"></a>

## FDataTableEditor::PreChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 248 · function

```
void FDataTableEditor::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-1024983"></a>

## FDataTableEditor::PostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 252 · function

```
void FDataTableEditor::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 252–260

```
254 Объявляет — UDataTable* Table = GetEditableDataTable();
255 Если (Changed == Table)
258   Вызывает HandlePostChange()
```

<a id="sym-1024984"></a>

## FDataTableEditor::GetDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 262 · function

```
const UDataTable * FDataTableEditor::GetDataTable() const
```

AST · строки 262–265

```
264 Возвращает Cast<const UDataTable>(GetEditingObject())
```

<a id="sym-1024985"></a>

## FDataTableEditor::HandlePostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 267 · function

```
void FDataTableEditor::HandlePostChange()
```

AST · строки 267–273

```
270 Объявляет — const FName CachedSelection = HighlightedRowName;
271 Записывает в HighlightedRowName значение NAME_None
272 Вызывает RefreshCachedDataTable(CachedSelection, true/*bUpdateEvenIfValid*/)
```

<a id="sym-1024986"></a>

## FDataTableEditor::InitDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 275 · function

```
void FDataTableEditor::InitDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

AST · строки 275–326

```
277 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_DataTableEditor_Layout_v6" ) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(DataTableTabId, ETabState::OpenedTab) ->AddTab(DataTableDetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(DataTableTabId) ) ->Split ( FTabManager::NewStack() ->AddTab(RowEditorTabId, ETabState::OpenedTab) ) );
295 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
296 Объявляет — const bool bCreateDefaultToolbar = true;
297 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FDataTableEditorModule::DataTableEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Table )
299 Объявляет — FDataTableEditorModule& DataTableEditorModule = FModuleManager::LoadModuleChecked<FDataTableEditorModule>( "DataTableEditor" );
300 Вызывает AddMenuExtender(DataTableEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
302 Объявляет — TSharedPtr<FExtender> ToolbarExtender = DataTableEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
303 Вызывает ExtendToolbar(ToolbarExtender)
305 Вызывает AddToolbarExtender(ToolbarExtender)
307 Вызывает RegenerateMenusAndToolbars()
310 Вызывает GEditor->RegisterForUndo(this)
321 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FDataTableEditor::CopySelectedRow), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable))
322 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FDataTableEditor::PasteOnSelectedRow), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable))
323 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FDataTableEditor::DuplicateSelectedRow), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable))
324 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FDataTableEditor::RenameSelectedRowCommand), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable))
325 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FDataTableEditor::DeleteSelectedRow), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable))
```

<a id="sym-1024987"></a>

## FDataTableEditor::CanEditRows

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 328 · function

```
bool FDataTableEditor::CanEditRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 328–331

```
330 Возвращает true
```

<a id="sym-1024988"></a>

## FDataTableEditor::GetToolkitFName

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 333 · function

```
FName FDataTableEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DataTableEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает FName("DataTableEditor")
```

<a id="sym-1024989"></a>

## FDataTableEditor::GetDocumentationLink

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 338 · function

```
FString FDataTableEditor::GetDocumentationLink() const
```

AST · строки 338–341

```
340 Возвращает FString(TEXT("Gameplay/DataDriven"))
```

<a id="sym-1024990"></a>

## FDataTableEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 343 · function

```
void FDataTableEditor::OnAddClicked()
```

AST · строки 343–360

```
345 Объявляет — UDataTable* Table = GetEditableDataTable();
347 Если (Table)
349   Объявляет — FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow"));
350   Цикл с условием — while (Table->GetRowMap().Contains(NewName))
352     Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
355   Вызывает FDataTableEditorUtils::AddRow(Table, NewName)
356   Вызывает FDataTableEditorUtils::SelectRow(Table, NewName)
358   Вызывает SetDefaultSort()
```

<a id="sym-1024991"></a>

## FDataTableEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 362 · function

```
void FDataTableEditor::OnRemoveClicked()
```

Передаёт управление DeleteSelectedRow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает DeleteSelectedRow()
```

<a id="sym-1024992"></a>

## FDataTableEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 367 · function

```
FReply FDataTableEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

AST · строки 367–376

```
369 Объявляет — UDataTable* Table = GetEditableDataTable();
371 Если (Table)
373   Вызывает FDataTableEditorUtils::MoveRow(Table, HighlightedRowName, MoveDirection)
375 Возвращает FReply::Handled()
```

<a id="sym-1024993"></a>

## FDataTableEditor::OnMoveToExtentClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 378 · function

```
FReply FDataTableEditor::OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

AST · строки 378–391

```
380 Объявляет — UDataTable* Table = GetEditableDataTable();
382 Если (Table)
385   Вызывает FDataTableEditorUtils::MoveRow(Table, HighlightedRowName, MoveDirection, Table->GetRowMap().Num())
386   Вызывает FDataTableEditorUtils::SelectRow(Table, HighlightedRowName)
388   Вызывает SetDefaultSort()
390 Возвращает FReply::Handled()
```

<a id="sym-1024994"></a>

## FDataTableEditor::OnCopyClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 393 · function

```
void FDataTableEditor::OnCopyClicked()
```

AST · строки 393–400

```
395 Объявляет — UDataTable* Table = GetEditableDataTable();
396 Если (Table)
398   Вызывает CopySelectedRow()
```

<a id="sym-1024995"></a>

## FDataTableEditor::OnPasteClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 402 · function

```
void FDataTableEditor::OnPasteClicked()
```

AST · строки 402–409

```
404 Объявляет — UDataTable* Table = GetEditableDataTable();
405 Если (Table)
407   Вызывает PasteOnSelectedRow()
```

<a id="sym-1024996"></a>

## FDataTableEditor::OnDuplicateClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 411 · function

```
void FDataTableEditor::OnDuplicateClicked()
```

AST · строки 411–418

```
413 Объявляет — UDataTable* Table = GetEditableDataTable();
414 Если (Table)
416   Вызывает DuplicateSelectedRow()
```

<a id="sym-1024997"></a>

## FDataTableEditor::OnCopySheetClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 420 · function

```
void FDataTableEditor::OnCopySheetClicked()
```

AST · строки 420–436

```
422 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
423 Если (!TablePtr)
425   Завершает вызов без значения
428 Объявляет — TArray<FDataTableRowData> Rows;
429 Перебор — for (const TTuple<FName, unsigned char*>& RowMap : TablePtr->GetRowMap())
431   Вызывает Rows.Emplace(RowMap.Key, RowMap.Value)
434 Объявляет — const FString ClipboardValue = USheetSerializationSubSystem::Get()->ExportForSheet(Rows, TablePtr, true);
435 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardValue)
```

<a id="sym-1024998"></a>

## FDataTableEditor::OnPasteSheetClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 438 · function

```
void FDataTableEditor::OnPasteSheetClicked()
```

AST · строки 438–464

```
440 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
441 Если (!TablePtr)
443   Завершает вызов без значения
446 Объявляет — FString ClipboardValue;
447 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardValue)
448 Вызывает ClipboardValue.TrimEndInline()
450 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteSheetOverTable", "Paste Spreadsheet Over Data Table"));
451 Вызывает TablePtr->Modify()
453 Вызывает FDataTableEditorUtils::BroadcastPreChange(TablePtr, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
455 Если (!USheetSerializationSubSystem::Get()->ImportFromSheet(ClipboardValue, TablePtr, GWarn))
457   Объявляет — FNotificationInfo Info(LOCTEXT("FailedPasteSheet", "Failed to paste rows from sheet"));
458   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
461 Вызывает TablePtr->HandleDataTableChanged(NAME_None)
462 Вызывает TablePtr->MarkPackageDirty()
463 Вызывает FDataTableEditorUtils::BroadcastPostChange(TablePtr, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
```

<a id="sym-1024999"></a>

## FDataTableEditor::CanEditTable

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 466 · function

```
bool FDataTableEditor::CanEditTable() const
```

Результат определяет оператор != для левого операнда HighlightedRowName и правого операнда NAME_None.

AST · строки 466–469

```
468 Возвращает HighlightedRowName != NAME_None
```

<a id="sym-1025000"></a>

## FDataTableEditor::SetDefaultSort

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 471 · function

```
void FDataTableEditor::SetDefaultSort()
```

AST · строки 471–475

```
473 Записывает в SortMode значение EColumnSortMode::Ascending
474 Записывает в SortByColumn значение FDataTableEditor::RowNumberColumnId
```

