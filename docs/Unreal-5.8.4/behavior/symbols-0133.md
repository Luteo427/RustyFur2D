# Записи 132001–133000

[По модулям](README.md) · [Предыдущий том](symbols-0132.md) · [Следующий том](symbols-0134.md)

<a id="sym-132001"></a>

## SDataflowMembersWidget::OnCreateWidgetForAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 89 · prototype

```
TSharedRef<SWidget> SDataflowMembersWidget::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0132.md#sym-131945)

<a id="sym-132002"></a>

## SDataflowMembersWidget::CollectAllActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 90 · prototype

```
void SDataflowMembersWidget::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0132.md#sym-131946)

<a id="sym-132003"></a>

## SDataflowMembersWidget::CollectStaticSections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 91 · prototype

```
void SDataflowMembersWidget::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

[Разбор связанной реализации](symbols-0132.md#sym-131947)

<a id="sym-132004"></a>

## SDataflowMembersWidget::OnActionDragged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 92 · prototype

```
FReply SDataflowMembersWidget::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131948)

<a id="sym-132005"></a>

## SDataflowMembersWidget::OnActionDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 93 · prototype

```
void SDataflowMembersWidget::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-0132.md#sym-131949)

<a id="sym-132006"></a>

## SDataflowMembersWidget::OnContextMenuOpening

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 94 · prototype

```
TSharedPtr<SWidget> SDataflowMembersWidget::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0132.md#sym-131950)

<a id="sym-132007"></a>

## SDataflowMembersWidget::CanRequestRenameOnActionNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 95 · prototype

```
bool SDataflowMembersWidget::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131963)

<a id="sym-132008"></a>

## SDataflowMembersWidget::OnGetSectionTitle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 96 · prototype

```
FText SDataflowMembersWidget::OnGetSectionTitle(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0132.md#sym-131951)

<a id="sym-132009"></a>

## SDataflowMembersWidget::OnGetSectionWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 97 · prototype

```
TSharedRef<SWidget> SDataflowMembersWidget::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

[Разбор связанной реализации](symbols-0132.md#sym-131952)

<a id="sym-132010"></a>

## SDataflowMembersWidget::HandleActionMatchesName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 98 · prototype

```
bool SDataflowMembersWidget::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131956)

<a id="sym-132011"></a>

## SDataflowMembersWidget::CreateAddToSectionButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 100 · prototype

```
TSharedRef<SWidget> SDataflowMembersWidget::CreateAddToSectionButton(int32 InSectionID,TWeakPtr<SWidget> WeakRowWidget)
```

[Разбор связанной реализации](symbols-0132.md#sym-131953)

<a id="sym-132012"></a>

## SDataflowMembersWidget::OnAddButtonClickedOnSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 101 · prototype

```
FReply SDataflowMembersWidget::OnAddButtonClickedOnSection(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0132.md#sym-131954)

<a id="sym-132013"></a>

## SDataflowMembersWidget::CanAddNewElementToSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 102 · prototype

```
bool SDataflowMembersWidget::CanAddNewElementToSection(int32 InSectionID) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131955)

<a id="sym-132014"></a>

## SDataflowMembersWidget::SelectItemByName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 104 · prototype

```
void SDataflowMembersWidget::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct,int32 SectionId=INDEX_NONE,bool bIsCategory=false)
```

[Разбор связанной реализации](symbols-0132.md#sym-131957)

<a id="sym-132015"></a>

## SDataflowMembersWidget::IsAnyActionSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 105 · prototype

```
bool SDataflowMembersWidget::IsAnyActionSelected() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131958)

<a id="sym-132016"></a>

## SDataflowMembersWidget::IsOnlySubgraphActionsSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 106 · prototype

```
bool SDataflowMembersWidget::IsOnlySubgraphActionsSelected() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131959)

<a id="sym-132017"></a>

## SDataflowMembersWidget::GetFirstSelectedAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 107 · prototype

```
TSharedPtr<FEdGraphSchemaAction> SDataflowMembersWidget::GetFirstSelectedAction() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131960)

<a id="sym-132018"></a>

## SDataflowMembersWidget::GetSectionById

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 109 · prototype

```
const TSharedPtr<ISection> SDataflowMembersWidget::GetSectionById(int32 SectionId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-132019"></a>

## SDataflowMembersWidget::CacheAssets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 111 · prototype

```
void SDataflowMembersWidget::CacheAssets()
```

[Разбор связанной реализации](symbols-0132.md#sym-131934)

<a id="sym-132020"></a>

## SDataflowMembersWidget::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 112 · prototype

```
UDataflow * SDataflowMembersWidget::GetDataflowAsset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-132021"></a>

## SDataflowMembersWidget::GetDataflowInstanceInterface

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 113 · prototype

```
IDataflowInstanceInterface * SDataflowMembersWidget::GetDataflowInstanceInterface() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131935)

<a id="sym-132022"></a>

## SDataflowMembersWidget::OnRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 116 · prototype

```
void SDataflowMembersWidget::OnRequestRename()
```

[Разбор связанной реализации](symbols-0132.md#sym-131961)

Комментарий исходника

```
command functions
```

<a id="sym-132023"></a>

## SDataflowMembersWidget::CanRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 117 · prototype

```
bool SDataflowMembersWidget::CanRequestRename() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131962)

<a id="sym-132024"></a>

## SDataflowMembersWidget::OnCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 118 · prototype

```
void SDataflowMembersWidget::OnCopy()
```

[Разбор связанной реализации](symbols-0132.md#sym-131964)

<a id="sym-132025"></a>

## SDataflowMembersWidget::CanCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 119 · prototype

```
bool SDataflowMembersWidget::CanCopy() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131965)

<a id="sym-132026"></a>

## SDataflowMembersWidget::OnCut

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 120 · prototype

```
void SDataflowMembersWidget::OnCut()
```

[Разбор связанной реализации](symbols-0132.md#sym-131966)

<a id="sym-132027"></a>

## SDataflowMembersWidget::CanCut

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 121 · prototype

```
bool SDataflowMembersWidget::CanCut() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131967)

<a id="sym-132028"></a>

## SDataflowMembersWidget::OnPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 122 · prototype

```
void SDataflowMembersWidget::OnPaste()
```

[Разбор связанной реализации](symbols-0132.md#sym-131968)

<a id="sym-132029"></a>

## SDataflowMembersWidget::CanPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 123 · prototype

```
bool SDataflowMembersWidget::CanPaste() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131969)

<a id="sym-132030"></a>

## SDataflowMembersWidget::OnDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 124 · prototype

```
void SDataflowMembersWidget::OnDuplicate()
```

[Разбор связанной реализации](symbols-0132.md#sym-131970)

<a id="sym-132031"></a>

## SDataflowMembersWidget::CanDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 125 · prototype

```
bool SDataflowMembersWidget::CanDuplicate() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131971)

<a id="sym-132032"></a>

## SDataflowMembersWidget::OnDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 126 · prototype

```
void SDataflowMembersWidget::OnDelete()
```

[Разбор связанной реализации](symbols-0132.md#sym-131972)

<a id="sym-132033"></a>

## SDataflowMembersWidget::CanDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 127 · prototype

```
bool SDataflowMembersWidget::CanDelete() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131973)

<a id="sym-132034"></a>

## SDataflowMembersWidget::IsSelectionForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 128 · prototype

```
bool SDataflowMembersWidget::IsSelectionForEachSubGraph() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131975)

<a id="sym-132035"></a>

## SDataflowMembersWidget::SetForEachSubGraphOnSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 129 · prototype

```
void SDataflowMembersWidget::SetForEachSubGraphOnSelection(bool bValue)
```

[Разбор связанной реализации](symbols-0132.md#sym-131974)

<a id="sym-132036"></a>

## SDataflowMembersWidget::IsDataflowAssetEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 131 · prototype

```
bool SDataflowMembersWidget::IsDataflowAssetEditable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131929)

<a id="sym-132037"></a>

## SDataflowMembersWidget::Refresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 134 · prototype

```
void SDataflowMembersWidget::Refresh()
```

[Разбор связанной реализации](symbols-0132.md#sym-131942)

Комментарий исходника

```
UI refresh
```

<a id="sym-132038"></a>

## SDataflowMembersWidget::InitializeCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 136 · prototype

```
void SDataflowMembersWidget::InitializeCommands()
```

[Разбор связанной реализации](symbols-0132.md#sym-131930)

<a id="sym-132039"></a>

## SDataflowMembersWidget::InitializeSections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 137 · prototype

```
void SDataflowMembersWidget::InitializeSections()
```

[Разбор связанной реализации](symbols-0132.md#sym-131931)

<a id="sym-132040"></a>

## SDataflowMembersWidget::CreateVariableOverrideDetailView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 138 · prototype

```
void SDataflowMembersWidget::CreateVariableOverrideDetailView()
```

[Разбор связанной реализации](symbols-0132.md#sym-131924)

<a id="sym-132041"></a>

## SDataflowMembersWidget::RefreshVariableOverrideDetailView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 139 · prototype

```
void SDataflowMembersWidget::RefreshVariableOverrideDetailView()
```

[Разбор связанной реализации](symbols-0132.md#sym-131926)

<a id="sym-132042"></a>

## SDataflowMembersWidget::OverridesDetailsViewFinishedChangingProperties

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 140 · prototype

```
void SDataflowMembersWidget::OverridesDetailsViewFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131938)

<a id="sym-132043"></a>

## SDataflowMembersWidget::GetGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 142 · prototype

```
const TSharedPtr<SDataflowGraphEditor> SDataflowMembersWidget::GetGraphEditor() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131928)

<a id="sym-132044"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 11 · function

```
FDataflowNodeDetailExtensionRegistry & UE::Dataflow::FDataflowNodeDetailExtensionRegistry::GetInstance()
```

Границы Ctags · строки 11–14

```
13 Возвращает TLazySingleton<FDataflowNodeDetailExtensionRegistry>::Get()
```

<a id="sym-132045"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 16 · function

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::TearDown()
```

AST · строки 16–19

```
18 Возвращает TLazySingleton<FDataflowNodeDetailExtensionRegistry>::TearDown()
```

<a id="sym-132046"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::RegisterExtension

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 21 · function

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::RegisterExtension(TUniquePtr<IDataflowNodeDetailExtension> && Extension)
```

AST · строки 21–32

```
23 Объявляет — const FName NewExtensionName = Extension->GetName();
24 Если (ExtensionMap.Contains(NewExtensionName))
26   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow node detail extension registration conflicts with existing extension: %ls", *NewExtensionName.ToString())
28 Иначе
30   Вызывает ExtensionMap.Add(NewExtensionName, MoveTemp(Extension))
```

<a id="sym-132047"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::DeregisterExtension

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 34 · function

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::DeregisterExtension(const FName & ExtensionName)
```

AST · строки 34–44

```
36 Если (!ExtensionMap.Contains(ExtensionName))
38   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow node detail extension deregistration -- extension not registered : %ls", *ExtensionName.ToString())
40 Иначе
42   Вызывает ExtensionMap.Remove(ExtensionName)
```

<a id="sym-132048"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::IsPropertyExtendable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 46 · function

```
bool UE::Dataflow::FDataflowNodeDetailExtensionRegistry::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 46–56

```
48 Цикл — for (TMap<FName, TUniquePtr<IDataflowNodeDetailExtension>>::TConstIterator Iter = ExtensionMap.CreateConstIterator(); Iter; ++Iter)
50   Если (Iter.Value() && Iter.Value()->IsPropertyExtendable(InObjectClass, PropertyHandle))
52     Возвращает true
55 Возвращает false
```

<a id="sym-132049"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::ExtendWidgetRow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 58 · function

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 58–72

```
60 Если (!PropertyHandle)
62   Завершает вызов без значения
65 Цикл — for (TMap<FName, TUniquePtr<IDataflowNodeDetailExtension>>::TIterator Iter = ExtensionMap.CreateIterator(); Iter; ++Iter)
67   Если (Iter.Value() && Iter.Value()->IsPropertyExtendable(InObjectClass, *PropertyHandle))
69     Вызывает Iter.Value()->ExtendWidgetRow(InWidgetRow, InDetailBuilder, InObjectClass, PropertyHandle)
```

<a id="sym-132050"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionHandler::IsPropertyExtendable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 74 · function

```
bool UE::Dataflow::FDataflowNodeDetailExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 74–77

```
76 Возвращает FDataflowNodeDetailExtensionRegistry::GetInstance().IsPropertyExtendable(InObjectClass, PropertyHandle)
```

<a id="sym-132051"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionHandler::ExtendWidgetRow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowNodeDetailExtension.cpp, строка 79 · function

```
void UE::Dataflow::FDataflowNodeDetailExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 79–82

```
81 Вызывает FDataflowNodeDetailExtensionRegistry::GetInstance().ExtendWidgetRow(InWidgetRow, InDetailBuilder, InObjectClass, PropertyHandle)
```

<a id="sym-132052"></a>

## UE::Dataflow::Private::FSetActorVisibilityCommand::operator ()

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 23 · function

```
void UE::Dataflow::Private::FSetActorVisibilityCommand::operator ()()
```

AST · строки 23–30

```
25 Если (TStrongObjectPtr<AActor> PinnedActor = SceneActor.Pin())
27   Вызывает SceneActor->SetIsTemporarilyHiddenInEditor(!bIsVisible)
```

<a id="sym-132053"></a>

## UE::Dataflow::Private::FSetComponentVisibilityCommand::operator ()

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 38 · function

```
void UE::Dataflow::Private::FSetComponentVisibilityCommand::operator ()()
```

AST · строки 38–44

```
40 Если (TStrongObjectPtr<USceneComponent> PinnedComponent = SceneComponent.Pin())
42   Вызывает PinnedComponent->SetVisibility(bIsVisible)
```

<a id="sym-132054"></a>

## UE::Dataflow::Private::FSetElementVisibilityCommand::operator ()

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 52 · function

```
void UE::Dataflow::Private::FSetElementVisibilityCommand::operator ()()
```

AST · строки 52–58

```
54 Если (SceneElement)
56   Записывает в SceneElement->bIsVisible значение bIsVisible
```

<a id="sym-132055"></a>

## UDataflowObjectFactory::RegisterTables

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 64 · function

```
void UDataflowObjectFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility)
```

Передаёт управление Super::RegisterTables с аргументами DataStorage, DataStorageCompatibility. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Super::RegisterTables(DataStorage, DataStorageCompatibility)
```

<a id="sym-132056"></a>

## UDataflowObjectFactory::RegisterHierarchyQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 69 · function

```
void UDataflowObjectFactory::RegisterHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 69–135

```
71 Объявляет — using namespace UE::Editor::DataStorage::Queries;
72 Объявляет — using namespace UE::Editor::DataStorage;
74 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow object hierarchy to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&DataStorage](IQueryContext& Context, RowHandle ChildHandle, const FTypedElementUObjectColumn& RawObject, FTableRowParentColumn& ParentColumn) { UObject* ParentObject = nullptr; if (const USceneComponent* SceneComponent = Cast<USceneComponent>(RawObject.Object)) { if (USceneComponent* ParentComponent = SceneComponent->GetAttachParent()) { ParentObject = ParentComponent; } else if(AActor* ParentActor = SceneComponent->GetOwner()) { ParentObject = ParentActor; } } else if (const AActor* SceneActor = Cast<AActor>(RawObject.Object)) { if(AActor* ParentActor = SceneActor->GetOwner()) { ParentObject = ParentActor; } } if(ParentObject) { FMapKeyView IdKey = FMapKeyView(ParentObject); RowHandle ParentHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); ParentColumn.Parent = ParentHandle; } }) .Where(TColumn<FDataflowSceneObjectTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile())
112 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow struct hierarchy to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&DataStorage](IQueryContext& Context, RowHandle ChildHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTableRowParentColumn& ParentColumn) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct())) { FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object); if(SceneObject->ParentElement) { FMapKeyView IdKey = FMapKeyView(SceneObject->ParentElement); RowHandle ParentHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); ParentColumn.Parent = ParentHandle; } } }) .Where(TColumn<FDataflowSceneStructTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile())
```

<a id="sym-132057"></a>

## UDataflowObjectFactory::RegisterHierarchyQueries::__anon53ffe2b70102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 81 · function

```
UDataflowObjectFactory::RegisterHierarchyQueries::__anon53ffe2b70102(IQueryContext& Context, RowHandle ChildHandle, const FTypedElementUObjectColumn& RawObject, FTableRowParentColumn& ParentColumn)
```

Лямбда AST · строки 81–108

```
79 Захват лямбды — [&DataStorage]
82 Объявляет — UObject* ParentObject = nullptr;
83 Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(RawObject.Object))
85   Если (USceneComponent* ParentComponent = SceneComponent->GetAttachParent())
87     Записывает в ParentObject значение ParentComponent
89   Иначе
89     Если (AActor* ParentActor = SceneComponent->GetOwner())
91       Записывает в ParentObject значение ParentActor
94 Иначе
94   Если (const AActor* SceneActor = Cast<AActor>(RawObject.Object))
96     Если (AActor* ParentActor = SceneActor->GetOwner())
98       Записывает в ParentObject значение ParentActor
101 Если (ParentObject)
103   Объявляет — FMapKeyView IdKey = FMapKeyView(ParentObject);
104   Объявляет — RowHandle ParentHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey);
106   Записывает в ParentColumn.Parent значение ParentHandle
```

<a id="sym-132058"></a>

## UDataflowObjectFactory::RegisterHierarchyQueries::__anon53ffe2b70202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 119 · function

```
UDataflowObjectFactory::RegisterHierarchyQueries::__anon53ffe2b70202(IQueryContext& Context, RowHandle ChildHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTableRowParentColumn& ParentColumn)
```

Лямбда AST · строки 119–132

```
117 Захват лямбды — [&DataStorage]
120 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct()))
122   Объявляет — FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object);
124   Если (SceneObject->ParentElement)
126     Объявляет — FMapKeyView IdKey = FMapKeyView(SceneObject->ParentElement);
127     Объявляет — RowHandle ParentHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey);
129     Записывает в ParentColumn.Parent значение ParentHandle
```

<a id="sym-132059"></a>

## UDataflowObjectFactory::RegisterLabelQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 137 · function

```
void UDataflowObjectFactory::RegisterLabelQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 137–187

```
139 Объявляет — using namespace UE::Editor::DataStorage::Queries;
140 Объявляет — using namespace UE::Editor::DataStorage;
142 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow object label to column"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& RawObject, FTypedElementLabelColumn& ObjectLabel, FTypedElementLabelHashColumn& LabelHash) { if (const UObject* SceneObject = RawObject.Object.Get()) { const FString ObjectLabelName = SceneObject->GetName(); const uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*ObjectLabelName), ObjectLabelName.Len() * sizeof(**ObjectLabelName)); if (LabelHash.LabelHash != ObjectLabelHash) { LabelHash.LabelHash = ObjectLabelHash; ObjectLabel.Label = ObjectLabelName; } } }) .Where(TColumn<FDataflowSceneObjectTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile())
164 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow struct label to column"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTypedElementLabelColumn& ObjectLabel, FTypedElementLabelHashColumn& LabelHash) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct())) { FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object); const FString ObjectLabelName = SceneObject->ElementName; const uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*ObjectLabelName), ObjectLabelName.Len() * sizeof(**ObjectLabelName)); if (LabelHash.LabelHash != ObjectLabelHash) { LabelHash.LabelHash = ObjectLabelHash; ObjectLabel.Label = ObjectLabelName; } } }) .Where(TColumn<FDataflowSceneStructTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile())
```

<a id="sym-132060"></a>

## UDataflowObjectFactory::RegisterLabelQueries::__anon53ffe2b70302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 149 · function

```
UDataflowObjectFactory::RegisterLabelQueries::__anon53ffe2b70302(IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& RawObject, FTypedElementLabelColumn& ObjectLabel, FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 149–160

```
147 Захват лямбды — []
150 Если (const UObject* SceneObject = RawObject.Object.Get())
152   Объявляет — const FString ObjectLabelName = SceneObject->GetName();
153   Объявляет — const uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*ObjectLabelName), ObjectLabelName.Len() * sizeof(**ObjectLabelName));
154   Если (LabelHash.LabelHash != ObjectLabelHash)
156     Записывает в LabelHash.LabelHash значение ObjectLabelHash
157     Записывает в ObjectLabel.Label значение ObjectLabelName
```

<a id="sym-132061"></a>

## UDataflowObjectFactory::RegisterLabelQueries::__anon53ffe2b70402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 171 · function

```
UDataflowObjectFactory::RegisterLabelQueries::__anon53ffe2b70402(IQueryContext& Context, RowHandle RowHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTypedElementLabelColumn& ObjectLabel, FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 171–184

```
169 Захват лямбды — []
172 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct()))
174   Объявляет — FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object);
176   Объявляет — const FString ObjectLabelName = SceneObject->ElementName;
177   Объявляет — const uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*ObjectLabelName), ObjectLabelName.Len() * sizeof(**ObjectLabelName));
178   Если (LabelHash.LabelHash != ObjectLabelHash)
180     Записывает в LabelHash.LabelHash значение ObjectLabelHash
181     Записывает в ObjectLabel.Label значение ObjectLabelName
```

<a id="sym-132062"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 189 · function

```
void UDataflowObjectFactory::RegisterVisibilityQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 189–275

```
191 Объявляет — using namespace UE::Editor::DataStorage::Queries;
192 Объявляет — using namespace UE::Editor::DataStorage;
194 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow object visibility to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& ObjectColumn, FVisibleInEditorColumn& VisibilityColumn) { if (const USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectColumn.Object)) { VisibilityColumn.bIsVisibleInEditor = SceneComponent->IsVisible(); } else if (const AActor* SceneActor = Cast<AActor>(ObjectColumn.Object)) { VisibilityColumn.bIsVisibleInEditor = !SceneActor->IsHiddenEd(); } }) .Where(TColumn<FDataflowSceneObjectTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
213 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync dataflow object visibility to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FVisibleInEditorColumn& VisibilityColumn) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct())) { FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object); VisibilityColumn.bIsVisibleInEditor = SceneObject->bIsVisible; } }) .Where(TColumn<FDataflowSceneStructTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
229 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync visibility Column to dataflow object"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [&](IQueryContext& Context, RowHandle ObjectHandle, FTypedElementUObjectColumn& ObjectColumn, const FVisibleInEditorColumn& VisibilityColumn) { if (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectColumn.Object)) { Context.PushCommand(UE::Dataflow::Private::FSetComponentVisibilityCommand { .SceneComponent = SceneComponent, .bIsVisible = VisibilityColumn.bIsVisibleInEditor }); } else if (AActor* SceneActor = Cast<AActor>(ObjectColumn.Object)) { Context.PushCommand(UE::Dataflow::Private::FSetActorVisibilityCommand { .SceneActor = SceneActor, .bIsVisible = VisibilityColumn.bIsVisibleInEditor }); } }) .Where(TColumn<FDataflowSceneObjectTag>() && TColumn<FVisibilityChangedTag>()) .Compile() )
256 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync visibility Column to dataflow object"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [&](IQueryContext& Context, RowHandle ObjectHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, const FVisibleInEditorColumn& VisibilityColumn) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct())) { FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object); Context.PushCommand(UE::Dataflow::Private::FSetElementVisibilityCommand { .SceneElement = SceneObject, .bIsVisible = VisibilityColumn.bIsVisibleInEditor }); } }) .Where(TColumn<FDataflowSceneStructTag>() && TColumn<FVisibilityChangedTag>()) .Compile() )
```

<a id="sym-132063"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 199 · function

```
UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70502(IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& ObjectColumn, FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 199–208

```
198 Захват лямбды — []
200 Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectColumn.Object))
202   Записывает в VisibilityColumn.bIsVisibleInEditor значение SceneComponent->IsVisible()
204 Иначе
204   Если (const AActor* SceneActor = Cast<AActor>(ObjectColumn.Object))
206     Записывает в VisibilityColumn.bIsVisibleInEditor значение !SceneActor->IsHiddenEd()
```

<a id="sym-132064"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 218 · function

```
UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70602(IQueryContext& Context, RowHandle RowHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — []
219 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct()))
221   Объявляет — FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object);
222   Записывает в VisibilityColumn.bIsVisibleInEditor значение SceneObject->bIsVisible
```

<a id="sym-132065"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 234 · function

```
UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70702(IQueryContext& Context, RowHandle ObjectHandle, FTypedElementUObjectColumn& ObjectColumn, const FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 234–251

```
233 Захват лямбды — [&]
235 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectColumn.Object))
237   Вызывает Context.PushCommand(UE::Dataflow::Private::FSetComponentVisibilityCommand { .SceneComponent = SceneComponent, .bIsVisible = VisibilityColumn.bIsVisibleInEditor })
243 Иначе
243   Если (AActor* SceneActor = Cast<AActor>(ObjectColumn.Object))
245     Вызывает Context.PushCommand(UE::Dataflow::Private::FSetActorVisibilityCommand { .SceneActor = SceneActor, .bIsVisible = VisibilityColumn.bIsVisibleInEditor })
```

<a id="sym-132066"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 261 · function

```
UDataflowObjectFactory::RegisterVisibilityQueries::__anon53ffe2b70802(IQueryContext& Context, RowHandle ObjectHandle, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, const FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 261–271

```
260 Захват лямбды — [&]
262 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FDataflowBaseElement::StaticStruct()))
264   Объявляет — FDataflowBaseElement* SceneObject = static_cast<FDataflowBaseElement*>(RawObject.Object);
265   Вызывает Context.PushCommand(UE::Dataflow::Private::FSetElementVisibilityCommand { .SceneElement = SceneObject, .bIsVisible = VisibilityColumn.bIsVisibleInEditor })
```

<a id="sym-132067"></a>

## UDataflowObjectFactory::RegisterQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.cpp, строка 277 · function

```
void UDataflowObjectFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 277–284

```
279 Вызывает Super::RegisterQueries(DataStorage)
281 Вызывает RegisterLabelQueries(DataStorage)
282 Вызывает RegisterHierarchyQueries(DataStorage)
283 Вызывает RegisterVisibilityQueries(DataStorage)
```

<a id="sym-132068"></a>

## UDataflowObjectFactory::~UDataflowObjectFactory

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 15 · prototype

```
UDataflowObjectFactory::~UDataflowObjectFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-132069"></a>

## UDataflowObjectFactory::RegisterTables

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 18 · prototype

```
void UDataflowObjectFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider &)
```

[Разбор связанной реализации](symbols-0133.md#sym-132055)

Комментарий исходника

```
~ Begin UEditorDataStorageFactory interface
```

<a id="sym-132070"></a>

## UDataflowObjectFactory::RegisterQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 19 · prototype

```
void UDataflowObjectFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132067)

<a id="sym-132071"></a>

## UDataflowObjectFactory::RegisterVisibilityQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 24 · prototype

```
void UDataflowObjectFactory::RegisterVisibilityQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132062)

Комментарий исходника

```
Register all the visibility queries
```

<a id="sym-132072"></a>

## UDataflowObjectFactory::RegisterLabelQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 27 · prototype

```
void UDataflowObjectFactory::RegisterLabelQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132059)

Комментарий исходника

```
Register all the label queries
```

<a id="sym-132073"></a>

## UDataflowObjectFactory::RegisterHierarchyQueries

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerFactory.h, строка 30 · prototype

```
void UDataflowObjectFactory::RegisterHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132056)

Комментарий исходника

```
Register all the hierarchy queries
```

<a id="sym-132074"></a>

## UE::Dataflow::Private::GetOutlinerItemObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 24 · function

```
ObjectType * UE::Dataflow::Private::GetOutlinerItemObject(const TWeakPtr<ISceneOutlinerTreeItem> & WeakTreeItem)
```

AST · строки 24–43

```
26 Объявляет — using namespace UE::Editor::Outliner;
27 Объявляет — using namespace UE::Editor::DataStorage;
29 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin())
31   Если (FTedsOutlinerTreeItem* TEDSItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
33     Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
34     Если (TEDSItem->IsValid() && Storage)
36       Объявляет — const FTypedElementUObjectColumn* RawObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(TEDSItem->GetRowHandle());
37       Возвращает RawObjectColumn ? Cast<ObjectType>(RawObjectColumn->Object) : nullptr
42 Возвращает nullptr
```

<a id="sym-132075"></a>

## UE::Dataflow::Private::GetOutlinerItemStruct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 46 · function

```
ObjectType * UE::Dataflow::Private::GetOutlinerItemStruct(const TWeakPtr<ISceneOutlinerTreeItem> & WeakTreeItem)
```

AST · строки 46–72

```
48 Объявляет — using namespace UE::Editor::Outliner;
49 Объявляет — using namespace UE::Editor::DataStorage;
51 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin())
53   Если (FTedsOutlinerTreeItem* TEDSItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
55     Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
56     Если (TEDSItem->IsValid() && Storage)
58       Объявляет — const FTypedElementExternalObjectColumn* RawObjectColumn = Storage->GetColumn<FTypedElementExternalObjectColumn>(TEDSItem->GetRowHandle());
59       Объявляет — const FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = Storage->GetColumn<FTypedElementScriptStructTypeInfoColumn>(TEDSItem->GetRowHandle());
60       Если (RawObjectColumn && TypeInfoColumn)
62         Если (RawObjectColumn->Object && TypeInfoColumn->TypeInfo == ObjectType::StaticStruct())
64           Возвращает static_cast<ObjectType*>(RawObjectColumn->Object)
71 Возвращает nullptr
```

<a id="sym-132076"></a>

## UE::Dataflow::Private::SetOutlinerItemVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 74 · function

```
void UE::Dataflow::Private::SetOutlinerItemVisibility(const TWeakPtr<ISceneOutlinerTreeItem> & WeakTreeItem,const bool bIsVisible)
```

AST · строки 74–95

```
76 Объявляет — using namespace UE::Editor::Outliner;
77 Объявляет — using namespace UE::Editor::DataStorage;
79 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin())
81   Если (FTedsOutlinerTreeItem* TEDSItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
83     Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
84     Если (TEDSItem->IsValid() && Storage)
86       Объявляет — RowHandle Row = TEDSItem->GetRowHandle();
87       Если (FVisibleInEditorColumn* VisibilityColumn = Storage->GetColumn<FVisibleInEditorColumn>(Row))
89         Записывает в VisibilityColumn->bIsVisibleInEditor значение bIsVisible
90         Вызывает Storage->AddColumn<FVisibilityChangedTag>(Row)
```

<a id="sym-132077"></a>

## UE::Dataflow::Private::FDataflowObjectSelector::FDataflowObjectSelector

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 101 · function

```
UE::Dataflow::Private::FDataflowObjectSelector::FDataflowObjectSelector()
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-132078"></a>

## UE::Dataflow::Private::FDataflowObjectSelector::operator ()

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 104 · function

```
bool UE::Dataflow::Private::FDataflowObjectSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & TreeItem,ObjectType * & SceneObject) const
```

AST · строки 104–112

```
106 Если (ObjectType* ItemObject = GetOutlinerItemObject<ObjectType>(TreeItem))
108   Записывает в SceneObject значение ItemObject
109   Возвращает true
111 Возвращает false
```

<a id="sym-132079"></a>

## UE::Dataflow::Private::FDataflowStructSelector::FDataflowStructSelector

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 119 · function

```
UE::Dataflow::Private::FDataflowStructSelector::FDataflowStructSelector()
```

AST · строки 119–120

```
120 Пустое тело функции.
```

<a id="sym-132080"></a>

## UE::Dataflow::Private::FDataflowStructSelector::operator ()

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 122 · function

```
bool UE::Dataflow::Private::FDataflowStructSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & TreeItem,ObjectType * & SceneObject) const
```

AST · строки 122–130

```
124 Если (ObjectType* ItemObject = GetOutlinerItemStruct<ObjectType>(TreeItem))
126   Записывает в SceneObject значение ItemObject
127   Возвращает true
129 Возвращает false
```

<a id="sym-132081"></a>

## UE::Dataflow::Private::UpdateSceneSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 133 · function

```
void UE::Dataflow::Private::UpdateSceneSelection(const FSceneOutlinerItemSelection & Selection,FDataflowPreviewSceneBase * PreviewScene,USelection * SceneSelection)
```

AST · строки 133–186

```
136 Объявляет — TArray<UPrimitiveComponent*> SelectedComponents = Selection.GetData<UPrimitiveComponent*>(UE::Dataflow::Private::FDataflowObjectSelector<UPrimitiveComponent>());
139 Объявляет — TArray<UPrimitiveComponent*> PreviousSelection;
140 Вызывает SceneSelection->GetSelectedObjects<UPrimitiveComponent>(PreviousSelection)
142 Вызывает SceneSelection->Modify()
143 Вызывает SceneSelection->BeginBatchSelectOperation()
144 Вызывает SceneSelection->DeselectAll()
147 Перебор — for(UPrimitiveComponent* SelectedComponent : SelectedComponents)
149   Если (SelectedComponent->GetWorld() == PreviewScene->GetWorld())
151     Вызывает SceneSelection->Select(SelectedComponent)
152     Вызывает SelectedComponent->PushSelectionToProxy()
155 Вызывает SceneSelection->EndBatchSelectOperation()
158 Перебор — for(UPrimitiveComponent* PreviousComponent : PreviousSelection)
160   Если (PreviousComponent->GetWorld() == PreviewScene->GetWorld())
162     Вызывает PreviousComponent->PushSelectionToProxy()
167 Объявляет — TArray<FDataflowBaseElement*> SelectedElements = Selection.GetData<FDataflowBaseElement*>(UE::Dataflow::Private::FDataflowStructSelector<FDataflowBaseElement>());
170 Перебор — for(IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& SelectedElement : PreviewScene->ModifySceneElements())
172   Если (SelectedElement.IsValid())
174     Записывает в SelectedElement->bIsSelected значение false
179 Перебор — for(FDataflowBaseElement* SelectedElement : SelectedElements)
181   Если (SelectedElement)
183     Записывает в SelectedElement->bIsSelected значение true
```

<a id="sym-132082"></a>

## FDataflowOutlinerMode::FDataflowOutlinerMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 189 · function

```
FDataflowOutlinerMode::FDataflowOutlinerMode(const UE::Editor::Outliner::FTedsOutlinerParams & InModeParams,TWeakPtr<FDataflowConstructionScene> InConstructionScene,TWeakPtr<FDataflowSimulationScene> InSimulationScene)
```

AST · строки 189–202

```
191 Инициализирует — : FTedsOutlinerMode(InModeParams) , ConstructionScene(InConstructionScene) , SimulationScene(InSimulationScene)
195 Если (SceneOutliner)
197   Объявляет — TAttribute<bool> ConditionalEnabledAttribute(true);
198   Вызывает ConditionalEnabledAttribute.BindRaw(this, &FDataflowOutlinerMode::CanPopulate)
200   Вызывает SceneOutliner->SetEnabled(ConditionalEnabledAttribute)
```

<a id="sym-132083"></a>

## FDataflowOutlinerMode::~FDataflowOutlinerMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 204 · function

```
FDataflowOutlinerMode::~FDataflowOutlinerMode()
```

AST · строки 204–211

```
206 Если (SceneOutliner)
208   Объявляет — TAttribute<bool> EmptyConditionalEnabledAttribute;
209   Вызывает SceneOutliner->SetEnabled(EmptyConditionalEnabledAttribute)
```

<a id="sym-132084"></a>

## FDataflowOutlinerMode::OnItemSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 213 · function

```
void FDataflowOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 213–229

```
215 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
216 Объявляет — const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin();
217 Если ((SelectionType == ESelectInfo::Direct) || !ConstructionScenePtr || !SimulationScenePtr)
219   Завершает вызов без значения
221 Если (const TSharedPtr<FAssetEditorModeManager> ConstructionManager = ConstructionScenePtr->GetDataflowModeManager())
223   Вызывает UE::Dataflow::Private::UpdateSceneSelection(Selection, ConstructionScenePtr.Get(), ConstructionManager->GetSelectedComponents())
225 Если (const TSharedPtr<FAssetEditorModeManager> SimulationManager = SimulationScenePtr->GetDataflowModeManager())
227   Вызывает UE::Dataflow::Private::UpdateSceneSelection(Selection, SimulationScenePtr.Get(), SimulationManager->GetSelectedComponents())
```

<a id="sym-132085"></a>

## FDataflowOutlinerMode::OnItemAdded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 231 · function

```
void FDataflowOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 231–247

```
233 Объявляет — const UObject* AddedObject = UE::Dataflow::Private::GetOutlinerItemObject<UObject>(Item);
234 Объявляет — const FName ObjectName = AddedObject ? AddedObject->GetFName(): NAME_None;
237 Объявляет — bool bShouldExpand = false;
238 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
240   Если (ConstructionScenePtr->GetRootActor() == AddedObject)
242     Записывает в bShouldExpand значение true
245 Вызывает SceneOutliner->SetItemExpansion(Item, bShouldExpand)
246 Записывает в Item->Flags.bIsExpanded значение bShouldExpand
```

<a id="sym-132086"></a>

## FDataflowOutlinerMode::OnItemDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 249 · function

```
void FDataflowOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr SelectedItem)
```

AST · строки 249–280

```
251 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
252 Объявляет — const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin();
253 Если (!ConstructionScenePtr || !SimulationScenePtr)
255   Завершает вызов без значения
258 Если (const UPrimitiveComponent* SelectedComponent = UE::Dataflow::Private::GetOutlinerItemObject<UPrimitiveComponent>(SelectedItem))
260   Если (SelectedComponent->GetWorld() == ConstructionScenePtr->GetWorld())
262     Вызывает ConstructionScenePtr->OnFocusRequest().Broadcast(SelectedComponent->Bounds.GetBox())
264   Иначе
264     Если (SelectedComponent->GetWorld() == SimulationScenePtr->GetWorld())
266       Вызывает SimulationScenePtr->OnFocusRequest().Broadcast(SelectedComponent->Bounds.GetBox())
269 Иначе
269   Если (FDataflowBaseElement* SelectedElement = UE::Dataflow::Private::GetOutlinerItemStruct<FDataflowBaseElement>(SelectedItem))
271     Если (SelectedElement->bIsConstruction)
273       Вызывает ConstructionScenePtr->OnFocusRequest().Broadcast(SelectedElement->BoundingBox)
275     Иначе
277       Вызывает SimulationScenePtr->OnFocusRequest().Broadcast(SelectedElement->BoundingBox)
```

<a id="sym-132087"></a>

## FDataflowOutlinerMode::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.cpp, строка 282 · function

```
FReply FDataflowOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 282–349

```
284 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
285 Объявляет — const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin();
286 Если (SceneOutliner && ConstructionScenePtr && SimulationScenePtr)
288   Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
289   Объявляет — const FInputChord CheckChord( InKeyEvent.GetKey(), EModifierKey::FromBools(ModifierKeys.IsControlDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsShiftDown(), ModifierKeys.IsCommandDown()) );
291   Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
294   Если (FEditorViewportCommands::Get().FocusViewportToSelection->HasActiveChord(CheckChord))
296     Объявляет — FBox ConstructionBox, SimulationBox;
297     Перебор — for(TWeakPtr<ISceneOutlinerTreeItem>& SelectedItem: Selection.SelectedItems)
299       Если (const UPrimitiveComponent* SelectedComponent = UE::Dataflow::Private::GetOutlinerItemObject<UPrimitiveComponent>(SelectedItem))
301         Если (SelectedComponent->GetWorld() == ConstructionScenePtr->GetWorld())
303           Обновляет ConstructionBox операцией += с SelectedComponent->Bounds.GetBox()
305         Иначе
305           Если (SelectedComponent->GetWorld() == SimulationScenePtr->GetWorld())
307             Обновляет SimulationBox операцией += с SelectedComponent->Bounds.GetBox()
310       Иначе
310         Если (FDataflowBaseElement* SelectedElement = UE::Dataflow::Private::GetOutlinerItemStruct<FDataflowBaseElement>(SelectedItem))
312           Если (SelectedElement->bIsConstruction)
314             Обновляет ConstructionBox операцией += с SelectedElement->BoundingBox
316           Иначе
318             Обновляет SimulationBox операцией += с SelectedElement->BoundingBox
322     Если (ConstructionBox.IsValid)
324       Вызывает ConstructionScenePtr->OnFocusRequest().Broadcast(ConstructionBox)
326     Если (SimulationBox.IsValid)
328       Вызывает SimulationScenePtr->OnFocusRequest().Broadcast(SimulationBox)
331   Иначе
331     Если (InKeyEvent.GetKey() == EKeys::H)
333       Объявляет — const bool bIsVisible = (InKeyEvent.IsShiftDown() || InKeyEvent.IsControlDown()) ? true : false;
334       Перебор — for(TWeakPtr<ISceneOutlinerTreeItem>& SelectedItem : Selection.SelectedItems)
336         Если (UPrimitiveComponent* SelectedComponent = UE::Dataflow::Private::GetOutlinerItemObject<UPrimitiveComponent>(SelectedItem))
338           Вызывает SelectedComponent->SetVisibility(bIsVisible)
340         Иначе
340           Если (FDataflowBaseElement* SelectedElement = UE::Dataflow::Private::GetOutlinerItemStruct<FDataflowBaseElement>(SelectedItem))
342             Записывает в SelectedElement->bIsVisible значение bIsVisible
344         Вызывает UE::Dataflow::Private::SetOutlinerItemVisibility(SelectedItem, bIsVisible)
348 Возвращает UE::Editor::Outliner::FTedsOutlinerMode::OnKeyDown(InKeyEvent)
```

<a id="sym-132088"></a>

## FDataflowOutlinerMode::FDataflowOutlinerMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 17 · prototype

```
FDataflowOutlinerMode::FDataflowOutlinerMode(const UE::Editor::Outliner::FTedsOutlinerParams & InModeParams,TWeakPtr<FDataflowConstructionScene> InConstructionScene,TWeakPtr<FDataflowSimulationScene> InSimulationScene)
```

[Разбор связанной реализации](symbols-0133.md#sym-132082)

<a id="sym-132089"></a>

## FDataflowOutlinerMode::OnItemSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 23 · prototype

```
void FDataflowOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0133.md#sym-132084)

Комментарий исходника

```
~ Begin FTedsOutlinerMode interface
```

<a id="sym-132090"></a>

## FDataflowOutlinerMode::OnItemDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 24 · prototype

```
void FDataflowOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0133.md#sym-132086)

<a id="sym-132091"></a>

## FDataflowOutlinerMode::OnItemAdded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 25 · prototype

```
void FDataflowOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0133.md#sym-132085)

<a id="sym-132092"></a>

## FDataflowOutlinerMode::CanInteract

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 26 · function

```
bool FDataflowOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-132093"></a>

## FDataflowOutlinerMode::CanPopulate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 27 · function

```
bool FDataflowOutlinerMode::CanPopulate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-132094"></a>

## FDataflowOutlinerMode::CanSupportDragAndDrop

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 28 · function

```
bool FDataflowOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-132095"></a>

## FDataflowOutlinerMode::GetSelectionMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 29 · function

```
ESelectionMode::Type FDataflowOutlinerMode::GetSelectionMode() const
```

AST · строки 29–29

```
29 Возвращает ESelectionMode::Multi
```

<a id="sym-132096"></a>

## FDataflowOutlinerMode::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerMode.h, строка 30 · prototype

```
FReply FDataflowOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0133.md#sym-132087)

<a id="sym-132097"></a>

## FDataflowOutlinerView::FDataflowOutlinerView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 21 · function

```
FDataflowOutlinerView::FDataflowOutlinerView(TWeakPtr<FDataflowConstructionScene> InConstructionScene,TWeakPtr<FDataflowSimulationScene> InSimulationScene,TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 21–28

```
22 Инициализирует — : FDataflowNodeView(InContent) , OutlinerWidget(nullptr) , ConstructionScene(InConstructionScene) , SimulationScene(InSimulationScene)
27 Вызывает check(InContent)
```

<a id="sym-132098"></a>

## FDataflowOutlinerView::~FDataflowOutlinerView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 30 · function

```
FDataflowOutlinerView::~FDataflowOutlinerView()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-132099"></a>

## FDataflowOutlinerView::CreateWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 33 · function

```
TSharedPtr<ISceneOutliner> FDataflowOutlinerView::CreateWidget()
```

AST · строки 33–123

```
35 Объявляет — using namespace UE::Editor::DataStorage::Queries;
36 Объявляет — using namespace UE::Editor::Outliner;
38 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
40 Объявляет — const UE::Editor::DataStorage::FQueryDescription RowQueryDescription = Select() .Where(TColumn<FDataflowSceneObjectTag>(GetEditorContent()->GetDataflowOwner().GetFName()) || TColumn<FDataflowSceneStructTag>(GetEditorContent()->GetDataflowOwner().GetFName()) ) .Compile();
45 Объявляет — const TMap<TWeakObjectPtr<const UScriptStruct>, FTedsOutlinerColumnParams> ColumnParams { {FVisibleInEditorColumn::StaticStruct(), FTedsOutlinerColumnParams(FTedsOutlinerColumnParams::EColumnPriorityGroup::Left)} };
50 Объявляет — const UE::Editor::Outliner::FTedsOutlinerColumnDescription ColumnDescription({ FTypedElementClassTypeInfoColumn::StaticStruct(), FVisibleInEditorColumn::StaticStruct() }, ColumnParams);
55 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
56 Записывает в InitOptions.bShowHeaderRow значение true
57 Записывает в InitOptions.FilterBarOptions.bHasFilterBar значение true
58 Записывает в InitOptions.bShowTransient значение false
59 Записывает в InitOptions.OutlinerIdentifier значение "DataflowOutliner"
62 Вызывает InitOptions.Filters->AddFilterPredicate<UE::Editor::Outliner::FTedsOutlinerTreeItem>( UE::Editor::Outliner::FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda( [](const UE::Editor::DataStorage::RowHandle RowHandle) { using namespace UE::Editor::DataStorage; if (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName)) { if (const FTypedElementUObjectColumn* Col = Storage->GetColumn<FTypedElementUObjectColumn>(RowHandle)) { if (const UObject* Obj = Col->Object.Get()) { return !Obj->GetClass()->HasAnyClassFlags(CLASS_Hidden); } } } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass )
83 Объявляет — UE::Editor::Outliner::FTedsOutlinerParams Params(nullptr);
84 Записывает в Params.QueryDescription значение RowQueryDescription
85 Записывает в Params.bShowRowHandleColumn значение false
86 Записывает в Params.ColumnDescription значение ColumnDescription
89 Вызывает Params.Filters.Add(MakeShared<FTedsOutlinerFilter>("Dataflow Construction", LOCTEXT("FilterDataflowConstructionDisplayName", "Dataflow Construction"), Storage->RegisterQuery( Select() .Where(TColumn<FDataflowConstructionObjectTag>()) .Compile())))
95 Вызывает Params.Filters.Add(MakeShared<FTedsOutlinerFilter>("Dataflow Simulation", LOCTEXT("FilterDataflowSimulationDisplayName", "Dataflow Simulation"), Storage->RegisterQuery( Select() .Where(TColumn<FDataflowSimulationObjectTag>()) .Compile())))
101 Вызывает Params.Filters.Add(MakeShared<FTedsOutlinerFilter>("Dataflow Elements", LOCTEXT("FilterDataflowElementsDisplayName", "Dataflow Elements"), Storage->RegisterQuery( Select() .Where(TColumn<FDataflowSceneStructTag>(GetEditorContent()->GetDataflowOwner().GetFName())) .Compile())))
107 Вызывает Params.Filters.Add(MakeShared<FTedsOutlinerFilter>("Dataflow Components", LOCTEXT("FilterDataflowComponentsDisplayName", "Dataflow Components"), Storage->RegisterQuery( Select() .Where(TColumn<FDataflowSceneObjectTag>(GetEditorContent()->GetDataflowOwner().GetFName())) .Compile())))
114 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this, &Params](SSceneOutliner* Outliner) { Params.SceneOutliner = Outliner; return new FDataflowOutlinerMode(Params, ConstructionScene, SimulationScene); })
120 Записывает в OutlinerWidget значение SNew(SSceneOutliner, InitOptions)
122 Возвращает OutlinerWidget
```

<a id="sym-132100"></a>

## FDataflowOutlinerView::CreateWidget::__anon30f574ba0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 65 · function

```
FDataflowOutlinerView::CreateWidget::__anon30f574ba0102(const UE::Editor::DataStorage::RowHandle RowHandle)
```

Лямбда AST · строки 65–78

```
64 Захват лямбды — []
66 Объявляет — using namespace UE::Editor::DataStorage;
67 Если (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
69   Если (const FTypedElementUObjectColumn* Col = Storage->GetColumn<FTypedElementUObjectColumn>(RowHandle))
71     Если (const UObject* Obj = Col->Object.Get())
73       Возвращает !Obj->GetClass()->HasAnyClassFlags(CLASS_Hidden)
77 Возвращает true
```

<a id="sym-132101"></a>

## FDataflowOutlinerView::CreateWidget::__anon30f574ba0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 115 · function

```
FDataflowOutlinerView::CreateWidget::__anon30f574ba0202(SSceneOutliner* Outliner)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [this, &Params]
116 Записывает в Params.SceneOutliner значение Outliner
117 Возвращает new FDataflowOutlinerMode(Params, ConstructionScene, SimulationScene)
```

<a id="sym-132102"></a>

## FDataflowOutlinerView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 125 · function

```
void FDataflowOutlinerView::SetSupportedOutputTypes()
```

AST · строки 125–129

```
127 Вызывает GetSupportedOutputTypes().Empty()
128 Вызывает GetSupportedOutputTypes().Add("FManagedArrayCollection")
```

<a id="sym-132103"></a>

## FDataflowOutlinerView::RefreshView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 131 · function

```
void FDataflowOutlinerView::RefreshView()
```

Передаёт управление UpdateViewData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает UpdateViewData()
```

<a id="sym-132104"></a>

## FDataflowOutlinerView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 136 · function

```
void FDataflowOutlinerView::UpdateViewData()
```

AST · строки 136–143

```
138 Если (OutlinerWidget)
140   Вызывает OutlinerWidget->CollapseAll()
141   Вызывает OutlinerWidget->FullRefresh()
```

<a id="sym-132105"></a>

## FDataflowOutlinerView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 145 · function

```
void FDataflowOutlinerView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

AST · строки 145–174

```
147 Вызывает OutlinerWidget->ClearSelection()
149 Объявляет — using namespace UE::Editor::DataStorage;
150 Объявляет — TArray<RowHandle> SelectedRowHandles;
151 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
154   Перебор — for(UPrimitiveComponent* SelectedComponent : SelectedComponents)
156     Если (FSceneOutlinerTreeItemPtr SelectedTreeItem = OutlinerWidget->GetTreeItem( Compatibility->FindRowWithCompatibleObject(SelectedComponent), true))
159       Вызывает OutlinerWidget->AddToSelection(SelectedTreeItem)
160       Вызывает OutlinerWidget->ScrollItemIntoView(SelectedTreeItem)
164   Перебор — for(FDataflowBaseElement* SelectedElement : SelectedElements)
166     Если (FSceneOutlinerTreeItemPtr SelectedTreeItem = OutlinerWidget->GetTreeItem( Compatibility->FindRowWithCompatibleObject(SelectedElement), true))
169       Вызывает OutlinerWidget->AddToSelection(SelectedTreeItem)
170       Вызывает OutlinerWidget->ScrollItemIntoView(SelectedTreeItem)
```

<a id="sym-132106"></a>

## FDataflowOutlinerView::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 176 · function

```
void FDataflowOutlinerView::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Передаёт управление ConstructionViewSelectionChanged с аргументами SelectedComponents, SelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает ConstructionViewSelectionChanged(SelectedComponents, SelectedElements)
```

<a id="sym-132107"></a>

## FDataflowOutlinerView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.cpp, строка 181 · function

```
void FDataflowOutlinerView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FDataflowNodeView::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает FDataflowNodeView::AddReferencedObjects(Collector)
```

<a id="sym-132108"></a>

## FDataflowOutlinerView::FDataflowOutlinerView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 16 · prototype

```
FDataflowOutlinerView::FDataflowOutlinerView(TWeakPtr<FDataflowConstructionScene> InConstructionScene,TWeakPtr<FDataflowSimulationScene> InSimulationScene,TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132097)

<a id="sym-132109"></a>

## FDataflowOutlinerView::~FDataflowOutlinerView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 17 · prototype

```
FDataflowOutlinerView::~FDataflowOutlinerView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132098)

<a id="sym-132110"></a>

## FDataflowOutlinerView::CreateWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 20 · prototype

```
TSharedPtr<ISceneOutliner> FDataflowOutlinerView::CreateWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132099)

Комментарий исходника

```
Create the outliner widget
```

<a id="sym-132111"></a>

## FDataflowOutlinerView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 23 · prototype

```
void FDataflowOutlinerView::SetSupportedOutputTypes()
```

[Разбор связанной реализации](symbols-0133.md#sym-132102)

Комментарий исходника

```
Set the supported output types
```

<a id="sym-132112"></a>

## FDataflowOutlinerView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 26 · prototype

```
void FDataflowOutlinerView::UpdateViewData()
```

[Разбор связанной реализации](symbols-0133.md#sym-132104)

Комментарий исходника

```
Update the view if necessary
```

<a id="sym-132113"></a>

## FDataflowOutlinerView::RefreshView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 29 · prototype

```
void FDataflowOutlinerView::RefreshView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132103)

Комментарий исходника

```
Refresh the view if necessary
```

<a id="sym-132114"></a>

## FDataflowOutlinerView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 32 · prototype

```
void FDataflowOutlinerView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0133.md#sym-132105)

Комментарий исходника

```
Update the view based on changes in the construction view
```

<a id="sym-132115"></a>

## FDataflowOutlinerView::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 35 · prototype

```
void FDataflowOutlinerView::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0133.md#sym-132106)

Комментарий исходника

```
Update the view based on changes in the construction view
```

<a id="sym-132116"></a>

## FDataflowOutlinerView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutlinerView.h, строка 38 · prototype

```
void FDataflowOutlinerView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132107)

Комментарий исходника

```
Add GC managed objects
```

<a id="sym-132117"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowContextOutput,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-132118"></a>

## FDataflowOutputLog::FDataflowOutputLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 10 · function

```
FDataflowOutputLog::FDataflowOutputLog(TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 10–15

```
11 Инициализирует — : FDataflowNodeView(InContent)
13 Вызывает CreateMessageLog()
14 Вызывает CreateMessageLogWidget()
```

<a id="sym-132119"></a>

## FDataflowOutputLog::~FDataflowOutputLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 17 · function

```
FDataflowOutputLog::~FDataflowOutputLog()
```

AST · строки 17–23

```
19 Если (MessageLogListing)
21   Вызывает MessageLogListing->OnMessageTokenClicked().RemoveAll(this)
```

<a id="sym-132120"></a>

## FDataflowOutputLog::CreateMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 25 · function

```
void FDataflowOutputLog::CreateMessageLog()
```

AST · строки 25–53

```
27 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
29 Объявляет — const FString NameString = FString::Printf(TEXT("LogDataflow%lld"), UE::Dataflow::FTimestamp::Current());
30 Объявляет — const FName MessageLogName = FName(*NameString);
32 Если (MessageLogModule.IsRegisteredLogListing(MessageLogName))
34   Записывает в MessageLogListing значение MessageLogModule.GetLogListing(MessageLogName)
36 Иначе
38   Объявляет — FMessageLogInitializationOptions LogOptions;
39   Записывает в LogOptions.bShowPages значение false
40   Записывает в LogOptions.bShowFilters значение true
41   Записывает в LogOptions.bAllowClear значение true
42   Записывает в LogOptions.MaxPageCount значение 1
43   Записывает в LogOptions.bShowInLogWindow значение false
45   Записывает в MessageLogListing значение MessageLogModule.CreateLogListing(MessageLogName, LogOptions)
48 Если (MessageLogListing.IsValid())
50   Вызывает MessageLogListing->OnMessageTokenClicked().AddRaw(this, &FDataflowOutputLog::OnMessageTokenClicked)
51   Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-132121"></a>

## FDataflowOutputLog::GetMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 55 · function

```
TSharedRef<IMessageLogListing> FDataflowOutputLog::GetMessageLog() const
```

Возвращает результат MessageLogListing.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает MessageLogListing.ToSharedRef()
```

<a id="sym-132122"></a>

## FDataflowOutputLog::ClearMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 60 · function

```
void FDataflowOutputLog::ClearMessageLog()
```

AST · строки 60–66

```
62 Если (MessageLogListing.IsValid())
64   Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-132123"></a>

## UE::Dataflow::Private::BuildTokenizedMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 70 · function

```
TSharedRef<FTokenizedMessage> UE::Dataflow::Private::BuildTokenizedMessage(const EMessageSeverity::Type InSeverity,const FText & InMessage,const FDataflowPath & InPath)
```

AST · строки 70–90

```
77 Объявляет — const FDateTime TimeNow = FDateTime::Now();
78 Объявляет — const FString TimeString = FString::Printf(TEXT("[%02d:%02d:%02d:%02d]"), TimeNow.GetHour(), TimeNow.GetMinute(), TimeNow.GetSecond(), TimeNow.GetMillisecond());
80 Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = FTokenizedMessage::Create(InSeverity);
81 Объявляет — TSharedRef<IMessageToken> TokenTimecode = FTextToken::Create(FText::FromString(TimeString));
82 Вызывает TokenizedMessage->AddToken(TokenTimecode)
83 Объявляет — TSharedRef<IMessageToken> TokenPath = FTextToken::Create(FText::FromString("[" + InPath.ToString() + "]"));
84 Вызывает TokenizedMessage->AddToken(TokenPath)
85 Вызывает TokenizedMessage->SetMessageLink(TokenPath)
86 Объявляет — TSharedRef<IMessageToken> TokenMessage = FTextToken::Create(InMessage);
87 Вызывает TokenizedMessage->AddToken(TokenMessage)
89 Возвращает TokenizedMessage
```

<a id="sym-132124"></a>

## UE::Dataflow::Private::GetTokenString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 92 · function

```
FString UE::Dataflow::Private::GetTokenString(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 92–100

```
95 Объявляет — FString TokenString = InMessageToken->ToText().ToString();
96 Записывает в TokenString значение TokenString.TrimChar(TEXT('['))
97 Записывает в TokenString значение TokenString.TrimChar(TEXT(']'))
99 Возвращает TokenString
```

<a id="sym-132125"></a>

## FDataflowOutputLog::AddMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 103 · function

```
void FDataflowOutputLog::AddMessage(const EMessageSeverity::Type InSeverity,const FString & InMessage,const FDataflowPath & InPath)
```

AST · строки 103–107

```
105 Объявляет — const FText TextMessage = FText::FromString(InMessage);
106 Вызывает AddMessage(InSeverity, TextMessage, InPath)
```

<a id="sym-132126"></a>

## FDataflowOutputLog::AddMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 109 · function

```
void FDataflowOutputLog::AddMessage(const EMessageSeverity::Type InSeverity,const FText & InMessage,const FDataflowPath & InPath)
```

AST · строки 109–117

```
111 Если (MessageLogListing.IsValid())
113   Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = UE::Dataflow::Private::BuildTokenizedMessage(InSeverity, InMessage, InPath);
114   Вызывает MessageLogListing->AddMessage(TokenizedMessage, false)
116 Вызывает UE_LOGF(LogDataflowContextOutput, Verbose, "[%ls][%ls]", *InPath.ToString(), *InMessage.ToString())
```

<a id="sym-132127"></a>

## FDataflowOutputLog::CreateMessageLogWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 119 · function

```
void FDataflowOutputLog::CreateMessageLogWidget()
```

AST · строки 119–124

```
121 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
123 Записывает в OutputLogWidget значение MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef())
```

<a id="sym-132128"></a>

## FDataflowOutputLog::OnMessageTokenClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.cpp, строка 126 · function

```
void FDataflowOutputLog::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 126–134

```
128 Объявляет — FString TokenString = UE::Dataflow::Private::GetTokenString(InMessageToken);
130 Если (OnOutputLogMessageTokenClickedDelegate.IsBound())
132   Вызывает OnOutputLogMessageTokenClickedDelegate.Broadcast(TokenString)
```

<a id="sym-132129"></a>

## FDataflowOutputLog::FDataflowOutputLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 23 · prototype

```
FDataflowOutputLog::FDataflowOutputLog(TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132118)

<a id="sym-132130"></a>

## FDataflowOutputLog::~FDataflowOutputLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 24 · prototype

```
FDataflowOutputLog::~FDataflowOutputLog()
```

[Разбор связанной реализации](symbols-0133.md#sym-132119)

<a id="sym-132131"></a>

## FDataflowOutputLog::GetOutputLogWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 26 · function

```
TSharedPtr<SWidget> FDataflowOutputLog::GetOutputLogWidget()
```

AST · строки 26–26

```
26 Возвращает OutputLogWidget
```

<a id="sym-132132"></a>

## FDataflowOutputLog::GetMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 28 · prototype

```
TSharedRef<IMessageLogListing> FDataflowOutputLog::GetMessageLog() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132121)

<a id="sym-132133"></a>

## FDataflowOutputLog::ClearMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 29 · prototype

```
void FDataflowOutputLog::ClearMessageLog()
```

[Разбор связанной реализации](symbols-0133.md#sym-132122)

<a id="sym-132134"></a>

## FDataflowOutputLog::AddMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 32 · prototype

```
void FDataflowOutputLog::AddMessage(const EMessageSeverity::Type InSeverity,const FString & InMessage,const FDataflowPath & InPath)
```

[Разбор связанной реализации](symbols-0133.md#sym-132125)

<a id="sym-132135"></a>

## FDataflowOutputLog::AddMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 34 · prototype

```
void FDataflowOutputLog::AddMessage(const EMessageSeverity::Type InSeverity,const FText & InMessage,const FDataflowPath & InPath)
```

[Разбор связанной реализации](symbols-0133.md#sym-132126)

<a id="sym-132136"></a>

## FDataflowOutputLog::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 36 · prototype

```
FDataflowOutputLog::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOutputLogMessageTokenClicked,const FString)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutputLogMessageTokenClicked,const FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-132137"></a>

## FDataflowOutputLog::GetOnOutputLogMessageTokenClickedDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 37 · function

```
FOnOutputLogMessageTokenClicked & FDataflowOutputLog::GetOnOutputLogMessageTokenClickedDelegate()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnOutputLogMessageTokenClickedDelegate
```

<a id="sym-132138"></a>

## FDataflowOutputLog::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 40 · function

```
void FDataflowOutputLog::SetSupportedOutputTypes()
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-132139"></a>

## FDataflowOutputLog::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 41 · function

```
void FDataflowOutputLog::UpdateViewData()
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-132140"></a>

## FDataflowOutputLog::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 42 · function

```
void FDataflowOutputLog::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-132141"></a>

## FDataflowOutputLog::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 43 · function

```
void FDataflowOutputLog::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-132142"></a>

## FDataflowOutputLog::OnMessageTokenClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 45 · prototype

```
void FDataflowOutputLog::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

[Разбор связанной реализации](symbols-0133.md#sym-132128)

<a id="sym-132143"></a>

## FDataflowOutputLog::CreateMessageLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 47 · prototype

```
void FDataflowOutputLog::CreateMessageLog()
```

[Разбор связанной реализации](symbols-0133.md#sym-132120)

<a id="sym-132144"></a>

## FDataflowOutputLog::CreateMessageLogWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowOutputLog.h, строка 48 · prototype

```
void FDataflowOutputLog::CreateMessageLogWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132127)

<a id="sym-132145"></a>

## FDataflowPreviewProfileController::FDataflowPreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 6 · function

```
FDataflowPreviewProfileController::FDataflowPreviewProfileController(TSharedPtr<IProfileIndexStorage> ProfileIndexStorage)
```

AST · строки 6–30

```
6 Инициализирует — : ProfileIndexStorage(ProfileIndexStorage)
9 Записывает в AssetViewerSettings значение UAssetViewerSettings::Get()
10 Если (AssetViewerSettings)
12   Записывает в AssetViewerSettingsProfileAddRemoveHandle значение AssetViewerSettings->OnAssetViewerProfileAddRemoved().AddLambda([this]() { UpdateAssetViewerProfiles(); OnPreviewProfileListChanged().Broadcast(); })
18   Записывает в AssetViewerSettingsChangedHandle значение AssetViewerSettings->OnAssetViewerSettingsChanged().AddLambda([this](const FName& InPropertyName) { FString CurrProfileName = AssetViewerProfileNames[CurrentProfileIndex]; UpdateAssetViewerProfiles(); if (CurrProfileName != AssetViewerProfileNames[CurrentProfileIndex]) { OnPreviewProfileChanged().Broadcast(); } })
28   Вызывает UpdateAssetViewerProfiles()
```

<a id="sym-132146"></a>

## FDataflowPreviewProfileController::FDataflowPreviewProfileController::__anon441d85440102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 13 · function

```
FDataflowPreviewProfileController::FDataflowPreviewProfileController::__anon441d85440102()
```

Лямбда AST · строки 13–16

```
12 Захват лямбды — [this]
14 Вызывает UpdateAssetViewerProfiles()
15 Вызывает OnPreviewProfileListChanged().Broadcast()
```

<a id="sym-132147"></a>

## FDataflowPreviewProfileController::FDataflowPreviewProfileController::__anon441d85440202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 19 · function

```
FDataflowPreviewProfileController::FDataflowPreviewProfileController::__anon441d85440202(const FName& InPropertyName)
```

Лямбда AST · строки 19–26

```
18 Захват лямбды — [this]
20 Объявляет — FString CurrProfileName = AssetViewerProfileNames[CurrentProfileIndex];
21 Вызывает UpdateAssetViewerProfiles()
22 Если (CurrProfileName != AssetViewerProfileNames[CurrentProfileIndex])
24   Вызывает OnPreviewProfileChanged().Broadcast()
```

<a id="sym-132148"></a>

## FDataflowPreviewProfileController::~FDataflowPreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 32 · function

```
FDataflowPreviewProfileController::~FDataflowPreviewProfileController()
```

AST · строки 32–39

```
34 Если (IsValid(AssetViewerSettings))
36   Вызывает AssetViewerSettings->OnAssetViewerProfileAddRemoved().Remove(AssetViewerSettingsProfileAddRemoveHandle)
37   Вызывает AssetViewerSettings->OnAssetViewerSettingsChanged().Remove(AssetViewerSettingsChangedHandle)
```

<a id="sym-132149"></a>

## FDataflowPreviewProfileController::UpdateAssetViewerProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 41 · function

```
void FDataflowPreviewProfileController::UpdateAssetViewerProfiles()
```

AST · строки 41–57

```
43 Вызывает AssetViewerProfileNames.Empty()
45 Если (AssetViewerSettings && ProfileIndexStorage)
48   Перебор — for (const FPreviewSceneProfile& Profile : AssetViewerSettings->Profiles)
50     Вызывает AssetViewerProfileNames.Add(Profile.ProfileName)
53   Записывает в CurrentProfileIndex значение ProfileIndexStorage->RetrieveProfileIndex()
55   Вызывает EnsureProfilesStateCoherence()
```

<a id="sym-132150"></a>

## FDataflowPreviewProfileController::GetPreviewProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 59 · function

```
TArray<FString> FDataflowPreviewProfileController::GetPreviewProfiles(int32 & OutCurrentProfileIndex) const
```

AST · строки 59–67

```
61 Если (AssetViewerSettings)
63   Вызывает EnsureProfilesStateCoherence()
64   Записывает в OutCurrentProfileIndex значение CurrentProfileIndex
66 Возвращает AssetViewerProfileNames
```

<a id="sym-132151"></a>

## FDataflowPreviewProfileController::SetActiveProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 69 · function

```
bool FDataflowPreviewProfileController::SetActiveProfile(const FString & ProfileName)
```

AST · строки 69–88

```
71 Если (ProfileIndexStorage && IsValid(AssetViewerSettings))
73   Вызывает EnsureProfilesStateCoherence()
75   Объявляет — int32 Index = AssetViewerProfileNames.IndexOfByKey(ProfileName);
76   Если (Index != INDEX_NONE && Index != ProfileIndexStorage->RetrieveProfileIndex())
79     Вызывает ProfileIndexStorage->StoreProfileIndex(Index)
80     Записывает в CurrentProfileIndex значение Index
83     Вызывает AssetViewerSettings->OnAssetViewerSettingsChanged().Broadcast(GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName))
84     Возвращает true
87 Возвращает false
```

<a id="sym-132152"></a>

## FDataflowPreviewProfileController::GetActiveProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 90 · function

```
FString FDataflowPreviewProfileController::GetActiveProfile() const
```

AST · строки 90–98

```
92 Если (AssetViewerSettings)
94   Вызывает EnsureProfilesStateCoherence()
95   Возвращает AssetViewerProfileNames[CurrentProfileIndex]
97 Возвращает FString()
```

<a id="sym-132153"></a>

## FDataflowPreviewProfileController::HasAnyUserProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 100 · function

```
bool FDataflowPreviewProfileController::HasAnyUserProfiles() const
```

AST · строки 100–114

```
102 Если (AssetViewerSettings)
104   Перебор — for (const FPreviewSceneProfile& Profile : AssetViewerSettings->Profiles)
106     Если (!Profile.bIsEngineDefaultProfile)
108       Возвращает true
113 Возвращает false
```

<a id="sym-132154"></a>

## FDataflowPreviewProfileController::EnsureProfilesStateCoherence

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.cpp, строка 116 · function

```
void FDataflowPreviewProfileController::EnsureProfilesStateCoherence() const
```

AST · строки 116–120

```
118 Вызывает ensureMsgf(AssetViewerProfileNames.Num() == AssetViewerSettings->Profiles.Num(), TEXT("List of profiles is out of sync with the list of corresponding profile names."))
119 Вызывает ensureMsgf(AssetViewerProfileNames.Num() > 0, TEXT("The list of profiles is expected to always have at least one default profile"))
```

<a id="sym-132155"></a>

## FDataflowPreviewProfileController::IProfileIndexStorage::StoreProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 21 · prototype

```
void FDataflowPreviewProfileController::IProfileIndexStorage::StoreProfileIndex(int32)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132156"></a>

## FDataflowPreviewProfileController::IProfileIndexStorage::RetrieveProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 22 · prototype

```
int32 FDataflowPreviewProfileController::IProfileIndexStorage::RetrieveProfileIndex()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132157"></a>

## FDataflowPreviewProfileController::IProfileIndexStorage::~IProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 25 · prototype

```
FDataflowPreviewProfileController::IProfileIndexStorage::~IProfileIndexStorage()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-132158"></a>

## FDataflowPreviewProfileController::FDataflowPreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 28 · prototype

```
FDataflowPreviewProfileController::FDataflowPreviewProfileController(TSharedPtr<IProfileIndexStorage> ProfileIndexStorage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132145)

<a id="sym-132159"></a>

## FDataflowPreviewProfileController::~FDataflowPreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 29 · prototype

```
FDataflowPreviewProfileController::~FDataflowPreviewProfileController()
```

[Разбор связанной реализации](symbols-0133.md#sym-132148)

<a id="sym-132160"></a>

## FDataflowPreviewProfileController::GetPreviewProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 32 · prototype

```
TArray<FString> FDataflowPreviewProfileController::GetPreviewProfiles(int32 & OutCurrentProfileIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132150)

Комментарий исходника

```
Returns the list of available preview profiles names.
```

<a id="sym-132161"></a>

## FDataflowPreviewProfileController::SetActiveProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 35 · prototype

```
bool FDataflowPreviewProfileController::SetActiveProfile(const FString & ProfileName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132151)

Комментарий исходника

```
Set the specified preview profiles as the active one.
```

<a id="sym-132162"></a>

## FDataflowPreviewProfileController::GetActiveProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 38 · prototype

```
FString FDataflowPreviewProfileController::GetActiveProfile() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132152)

Комментарий исходника

```
Returns the preview profiles currently active.
```

<a id="sym-132163"></a>

## FDataflowPreviewProfileController::HasAnyUserProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 41 · prototype

```
bool FDataflowPreviewProfileController::HasAnyUserProfiles() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132153)

Комментарий исходника

```
Returns true if user has added one or more of their own profiles
```

<a id="sym-132164"></a>

## FDataflowPreviewProfileController::OnPreviewProfileListChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 44 · function

```
FOnPreviewProfileListChanged & FDataflowPreviewProfileController::OnPreviewProfileListChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnPreviewProfileListChangedDelegate
```

<a id="sym-132165"></a>

## FDataflowPreviewProfileController::OnPreviewProfileChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 47 · function

```
FOnPreviewProfileChanged & FDataflowPreviewProfileController::OnPreviewProfileChanged()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnPreviewSettingChangedDelegate
```

<a id="sym-132166"></a>

## FDataflowPreviewProfileController::UpdateAssetViewerProfiles

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 50 · prototype

```
void FDataflowPreviewProfileController::UpdateAssetViewerProfiles()
```

[Разбор связанной реализации](symbols-0133.md#sym-132149)

<a id="sym-132167"></a>

## FDataflowPreviewProfileController::EnsureProfilesStateCoherence

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowPreviewProfileController.h, строка 51 · prototype

```
void FDataflowPreviewProfileController::EnsureProfilesStateCoherence() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132154)

<a id="sym-132168"></a>

## UE::Dataflow::FRenderingFactory::RenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingFactory.cpp, строка 14 · function

```
void UE::Dataflow::FRenderingFactory::RenderNodeOutput(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const FGraphRenderingState & State)
```

AST · строки 14–28

```
16 Если (CallbackMap.Contains(State.GetRenderKey()))
18   Вызывает CallbackMap[State.GetRenderKey()]->Render(RenderingFacade, State)
20 Иначе
22   Вызывает UE_LOGF(LogChaos, Warning, "Warning : Dataflow missing output renderer <%ls,%ls> for node %ls", *State.GetRenderKey().Get<0>(), *State.GetRenderKey().Get<1>().ToString(), *State.GetNodeName().ToString())
```

<a id="sym-132169"></a>

## UE::Dataflow::FRenderingFactory::CanRenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingFactory.cpp, строка 30 · function

```
bool UE::Dataflow::FRenderingFactory::CanRenderNodeOutput(const FGraphRenderingState & State) const
```

AST · строки 30–38

```
32 Если (CallbackMap.Contains(State.GetRenderKey()))
34   Возвращает CallbackMap[State.GetRenderKey()]->CanRenderFromState(State)
37 Возвращает false
```

<a id="sym-132170"></a>

## UE::Dataflow::FRenderingFactory::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingFactory.cpp, строка 40 · function

```
FRenderingFactory * UE::Dataflow::FRenderingFactory::GetInstance()
```

AST · строки 40–47

```
42 Если (!Instance)
44   Записывает в Instance значение new FRenderingFactory()
46 Возвращает Instance
```

<a id="sym-132171"></a>

## UE::Dataflow::FRenderingFactory::RegisterCallbacks

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingFactory.cpp, строка 49 · function

```
void UE::Dataflow::FRenderingFactory::RegisterCallbacks(TUniquePtr<ICallbackInterface> InCallbacks)
```

AST · строки 49–63

```
51 Объявляет — const FRenderKey Key = InCallbacks->GetRenderKey();
52 Если (CallbackMap.Contains(Key))
54   Вызывает UE_LOGF(LogChaos, Warning, "Warning : Dataflow output rendering callback registration conflicts with existing rendering callback (<%ls,%ls>)", *Key.Get<0>(), *Key.Get<1>().ToString())
59 Иначе
61   Вызывает CallbackMap.Add(Key, MoveTemp(InCallbacks))
```

<a id="sym-132172"></a>

## UE::Dataflow::FRenderingFactory::DeregisterCallbacks

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingFactory.cpp, строка 65 · function

```
void UE::Dataflow::FRenderingFactory::DeregisterCallbacks(const FRenderKey & Key)
```

AST · строки 65–78

```
67 Если (!CallbackMap.Contains(Key))
69   Вызывает UE_LOGF(LogChaos, Warning, "Warning : Dataflow output rendering callback deregistration. Rendering callback not registered: (<%ls,%ls>)", *Key.Get<0>(), *Key.Get<1>().ToString())
74 Иначе
76   Вызывает CallbackMap.Remove(Key)
```

<a id="sym-132173"></a>

## UE::Dataflow::IDataflowConstructionViewMode::IsPerspective

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 11 · function

```
bool UE::Dataflow::IDataflowConstructionViewMode::IsPerspective() const
```

AST · строки 11–14

```
13 Возвращает GetViewportType() == ELevelViewportType::LVT_Perspective
```

<a id="sym-132174"></a>

## UE::Dataflow::FDataflowConstruction2DViewModeBase::GetViewportType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 16 · function

```
ELevelViewportType UE::Dataflow::FDataflowConstruction2DViewModeBase::GetViewportType() const
```

AST · строки 16–19

```
18 Возвращает ELevelViewportType::LVT_OrthoNegativeXY
```

<a id="sym-132175"></a>

## UE::Dataflow::FDataflowConstruction3DViewModeBase::GetViewportType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 21 · function

```
ELevelViewportType UE::Dataflow::FDataflowConstruction3DViewModeBase::GetViewportType() const
```

AST · строки 21–24

```
23 Возвращает ELevelViewportType::LVT_Perspective
```

<a id="sym-132176"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 30 · function

```
FName UE::Dataflow::FDataflowConstruction2DViewMode::GetName() const
```

AST · строки 30–33

```
32 Возвращает Name
```

<a id="sym-132177"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 35 · function

```
FText UE::Dataflow::FDataflowConstruction2DViewMode::GetButtonText() const
```

AST · строки 35–38

```
37 Возвращает FText(LOCTEXT("2DViewButtonText", "2DView"))
```

<a id="sym-132178"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 40 · function

```
FText UE::Dataflow::FDataflowConstruction2DViewMode::GetTooltipText() const
```

AST · строки 40–43

```
42 Возвращает FText(LOCTEXT("2DViewTooltipText", "Default 2D View"))
```

<a id="sym-132179"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 45 · function

```
FRotator UE::Dataflow::FDataflowConstruction2DViewMode::GetViewportOrientation() const
```

Возвращает результат FRotator с аргументами 90, -90, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FRotator(90, -90, 0)
```

<a id="sym-132180"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 54 · function

```
FName UE::Dataflow::FDataflowConstruction3DViewMode::GetName() const
```

AST · строки 54–57

```
56 Возвращает Name
```

<a id="sym-132181"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 59 · function

```
FText UE::Dataflow::FDataflowConstruction3DViewMode::GetButtonText() const
```

AST · строки 59–62

```
61 Возвращает FText(LOCTEXT("3DViewButtonText", "3DView"))
```

<a id="sym-132182"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 64 · function

```
FText UE::Dataflow::FDataflowConstruction3DViewMode::GetTooltipText() const
```

AST · строки 64–67

```
66 Возвращает FText(LOCTEXT("3DViewTooltipText", "Default 3D View"))
```

<a id="sym-132183"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 69 · function

```
FRotator UE::Dataflow::FDataflowConstruction3DViewMode::GetViewportOrientation() const
```

Возвращает результат FRotator с аргументами -30, -30, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FRotator(-30, -30, 0)
```

<a id="sym-132184"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 78 · function

```
FName UE::Dataflow::FDataflowConstructionUVViewMode::GetName() const
```

AST · строки 78–81

```
80 Возвращает Name
```

<a id="sym-132185"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 83 · function

```
FText UE::Dataflow::FDataflowConstructionUVViewMode::GetButtonText() const
```

AST · строки 83–86

```
85 Возвращает FText(LOCTEXT("UVViewButtonText", "UVView"))
```

<a id="sym-132186"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 88 · function

```
FText UE::Dataflow::FDataflowConstructionUVViewMode::GetTooltipText() const
```

AST · строки 88–91

```
90 Возвращает FText(LOCTEXT("UVViewTooltipText", "UV/Texture Coordinate View"))
```

<a id="sym-132187"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 93 · function

```
FRotator UE::Dataflow::FDataflowConstructionUVViewMode::GetViewportOrientation() const
```

Возвращает результат FRotator с аргументами -90, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FRotator(-90, 0, 0)
```

<a id="sym-132188"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 102 · function

```
FName UE::Dataflow::FDataflowConstructionMaterialViewMode::GetName() const
```

AST · строки 102–105

```
104 Возвращает Name
```

<a id="sym-132189"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 107 · function

```
FText UE::Dataflow::FDataflowConstructionMaterialViewMode::GetButtonText() const
```

AST · строки 107–110

```
109 Возвращает FText(LOCTEXT("MaterialViewButtonText", "MaterialView"))
```

<a id="sym-132190"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 112 · function

```
FText UE::Dataflow::FDataflowConstructionMaterialViewMode::GetTooltipText() const
```

AST · строки 112–115

```
114 Возвращает FText(LOCTEXT("MaterialViewTooltipText", "Material View"))
```

<a id="sym-132191"></a>

## UE::Dataflow::FRenderingViewModeFactory::FRenderingViewModeFactory

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 121 · function

```
UE::Dataflow::FRenderingViewModeFactory::FRenderingViewModeFactory()
```

AST · строки 121–128

```
124 Вызывает ViewModeMap.Add(FDataflowConstruction2DViewMode::Name, MakeUnique<FDataflowConstruction2DViewMode>())
125 Вызывает ViewModeMap.Add(FDataflowConstruction3DViewMode::Name, MakeUnique<FDataflowConstruction3DViewMode>())
126 Вызывает ViewModeMap.Add(FDataflowConstructionUVViewMode::Name, MakeUnique<FDataflowConstructionUVViewMode>())
127 Вызывает ViewModeMap.Add(FDataflowConstructionMaterialViewMode::Name, MakeUnique<FDataflowConstructionMaterialViewMode>())
```

<a id="sym-132192"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 130 · function

```
FRenderingViewModeFactory & UE::Dataflow::FRenderingViewModeFactory::GetInstance()
```

Границы Ctags · строки 130–133

```
132 Возвращает TLazySingleton<FRenderingViewModeFactory>::Get()
```

<a id="sym-132193"></a>

## UE::Dataflow::FRenderingViewModeFactory::TearDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 135 · function

```
void UE::Dataflow::FRenderingViewModeFactory::TearDown()
```

AST · строки 135–138

```
137 Возвращает TLazySingleton<FRenderingViewModeFactory>::TearDown()
```

<a id="sym-132194"></a>

## UE::Dataflow::FRenderingViewModeFactory::RegisterViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 140 · function

```
void UE::Dataflow::FRenderingViewModeFactory::RegisterViewMode(TUniquePtr<IDataflowConstructionViewMode> && ViewMode)
```

AST с фрагментами · строки 140–155

```
142 Вызывает ensureMsgf(!FDataflowEditorCommands::IsRegistered(), TEXT("FRenderingViewModeFactory: DataflowEditorCommands have already been registered. \
			Newly registered View Modes may not be available in the Editor. \
			Ensure that RegisterViewMode is called before the DataflowEditor module is loaded."))
146 Объявляет — const FName NewViewModeName = ViewMode->GetName();
147 Если (ViewModeMap.Contains(NewViewModeName))
149   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow rendering view mode registration conflicts with existing view mode : %ls", *NewViewModeName.ToString())
151 Иначе
153   Вызывает ViewModeMap.Add(NewViewModeName, MoveTemp(ViewMode))
```

<a id="sym-132195"></a>

## UE::Dataflow::FRenderingViewModeFactory::DeregisterViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 157 · function

```
void UE::Dataflow::FRenderingViewModeFactory::DeregisterViewMode(const FName & ViewModeName)
```

AST · строки 157–167

```
159 Если (!ViewModeMap.Contains(ViewModeName))
161   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow rendering view mode deregistration -- view mode not registered : %ls", *ViewModeName.ToString())
163 Иначе
165   Вызывает ViewModeMap.Remove(ViewModeName)
```

<a id="sym-132196"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 169 · function

```
const IDataflowConstructionViewMode * UE::Dataflow::FRenderingViewModeFactory::GetViewMode(const FName & ViewModeName) const
```

AST · строки 169–176

```
171 Если (ViewModeMap.Contains(ViewModeName))
173   Возвращает ViewModeMap[ViewModeName].Get()
175 Возвращает nullptr
```

<a id="sym-132197"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowRenderingViewMode.cpp, строка 178 · function

```
const TMap<FName,TUniquePtr<IDataflowConstructionViewMode>> & UE::Dataflow::FRenderingViewModeFactory::GetViewModes() const
```

Границы Ctags · строки 178–181

```
180 Возвращает ViewModeMap
```

<a id="sym-132198"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::CreateAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.cpp, строка 23 · function

```
TSharedPtr<FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode> FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::CreateAction(UEdGraph * ParentGraph,const TSharedPtr<SGraphEditor> & GraphEditor)
```

AST · строки 23–26

```
25 Возвращает MakeShared<FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode>(GraphEditor)
```

<a id="sym-132199"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.cpp, строка 31 · function

```
UEdGraphNode * FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 31–47

```
33 Объявляет — constexpr float MinSizeX = 500.f;
34 Объявляет — constexpr float MinSizeY = 250.f;
37 Объявляет — FSlateRect Bounds { Location.X, Location.Y, Location.X + MinSizeX, Location.Y + MinSizeY };
44 Вызывает GraphEditor->GetBoundsForSelectedNodes(Bounds, 50.0f)
46 Возвращает UE::Dataflow::FEditAssetUtils::AddNewComment(ParentGraph, Bounds.GetTopLeft(), Bounds.GetSize())
```

<a id="sym-132200"></a>

## SDataflowEdNodeComment::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 22 · function

```
SDataflowEdNodeComment::SLATE_BEGIN_ARGS(SDataflowEdNodeComment)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-132201"></a>

## SDataflowEdNodeComment::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 23 · function

```
SDataflowEdNodeComment::SLATE_END_ARGS()
```

Границы Ctags · строки 23–25

```
25 Вызывает Super::Construct(SGraphNodeComment::FArguments(), InNode)
```

<a id="sym-132202"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::GENERATED_USTRUCT_BODY

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 34 · prototype

```
FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-132203"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 37 · function

```
FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode(const TSharedPtr<SGraphEditor> & InGraphEditor)
```

AST · строки 37–39

```
37 Инициализирует — : FEdGraphSchemaAction() , GraphEditor(InGraphEditor)
39 Пустое тело функции.
```

<a id="sym-132204"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 41 · function

```
FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-132205"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::CreateAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 43 · prototype

```
UE_API TSharedPtr<FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode> FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::CreateAction(UEdGraph * ParentGraph,const TSharedPtr<SGraphEditor> & GraphEditor)
```

[Разбор связанной реализации](symbols-0133.md#sym-132198)

<a id="sym-132206"></a>

## FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSCommentNode.h, строка 46 · prototype

```
UE_API UEdGraphNode * FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0133.md#sym-132199)

<a id="sym-132207"></a>

## UE::Dataflow::Private::AddOutputValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 37 · function

```
void UE::Dataflow::Private::AddOutputValueToString(const FDataflowOutput & Output,FContext & Context,FString & OutString)
```

AST · строки 37–111

```
39 Объявляет — using namespace UE::Dataflow::Private;
41 Если (!Output.HasCachedValue(Context))
43   Обновляет OutString операцией += с TEXT("/!\\ ")
45 Если (Output.GetType() == "FBox")
47   Объявляет — const FBox DefaultValue(EForceInit::ForceInit);
48   Объявляет — const FBox& Value = Output.ReadValue(Context, DefaultValue);
49   Если (Value.IsValid)
51     Обновляет OutString операцией += с FString::Printf(TEXT("%s : %s\n"), *Output.GetName().ToString(), *Value.ToCompactString())
53   Иначе
55     Обновляет OutString операцией += с FString::Printf(TEXT("%s : FBox not set\n"), *Output.GetName().ToString())
59 Иначе
59   Если (Output.GetType() == "FSphere")
61     Объявляет — const FSphere DefaultValue(EForceInit::ForceInit);
62     Объявляет — const FSphere& Value = Output.ReadValue(Context, DefaultValue);
64     Обновляет OutString операцией += с FString::Printf(TEXT("%s : %s\n"), *Output.GetName().ToString(), *Value.ToString())
66   Иначе
66     Если (Output.GetType() == "FDataflowPoints")
68       Объявляет — const FDataflowPoints DefaultValue;
69       Объявляет — const FDataflowPoints& Value = Output.ReadValue(Context, DefaultValue);
71       Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = Value.GetPointsFacade();
73       Объявляет — const int32 NumPoints = PointFacade.GetNumPoints();
74       Объявляет — const int32 NumAttrs = PointFacade.GetNumAttrs() - 1;
75       Объявляет — FString Attrs = PointFacade.GetAttrsAsString(true);
77       Обновляет OutString операцией += с FString::Printf(TEXT("%s : %d point(s) | %d attribute(s): %s\n"), *Output.GetName().ToString(), NumPoints, NumAttrs, *Attrs)
79     Иначе
79       Если (FDataflowSelectionTypePolicy::SupportsTypeStatic(Output.GetType()))
81         Объявляет — const FDataflowSelection DefaultValue;
82         Объявляет — const FDataflowSelection& Value = Output.ReadValue(Context, DefaultValue);
83         Обновляет OutString операцией += с FString::Printf(TEXT("%s : (%s) %d/%d\n"), *Output.GetName().ToString(), *Value.GetGroupName().ToString(), Value.NumSelected(), Value.Num())
85       Иначе
85         Если (FDataflowStringConvertibleTypePolicy::SupportsTypeStatic(Output.GetType()))
88           Объявляет — const FString DefaultValue;
89           Объявляет — const FString Value = Output.ReadValue<FDataflowStringConvertibleTypes>(Context, DefaultValue);
90           Обновляет OutString операцией += с FString::Printf(TEXT("%s : %s\n"), *Output.GetName().ToString(), *Value)
92         Иначе
92           Если (FDataflowUObjectConvertibleTypePolicy::SupportsTypeStatic(Output.GetType()))
94             Объявляет — static const FName NullObject(TEXT("(null)"));
97             Объявляет — const TObjectPtr<UObject> DefaultValue;
98             Объявляет — const TObjectPtr<UObject> Value = Output.ReadValue<FDataflowUObjectConvertibleTypes>(Context, DefaultValue);
99             Объявляет — const FName ObjectName = Value ? Value->GetFName() : NullObject;
100             Обновляет OutString операцией += с FString::Printf(TEXT("%s : %s\n"), *Output.GetName().ToString(), *ObjectName.ToString())
102           Иначе
102             Если (FDataflowArrayTypePolicy::SupportsTypeStatic(Output.GetType()))
104               Объявляет — UE::Dataflow::FContextValue ContextValue(Context, Output.CacheKey());
105               Обновляет OutString операцией += с FString::Printf(TEXT("%s : Array Size : %d\n"), *Output.GetName().ToString(), ContextValue.Num())
107             Иначе
109               Обновляет OutString операцией += с FString::Printf(TEXT("%s : (Cannot watch this type)\n"), *Output.GetName().ToString())
```

<a id="sym-132208"></a>

## SDataflowEdNode::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 115 · function

```
const FSlateBrush * SDataflowEdNode::GetPinButtonImage() const
```

AST · строки 115–125

```
117 Если (DataflowGraphNode && DataflowGraphNode->ShouldWireframeRenderNode())
119   Возвращает FAppStyle::Get().GetBrush("Icons.Pinned")
121 Иначе
123   Возвращает FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-132209"></a>

## SDataflowEdNode::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 127 · function

```
void SDataflowEdNode::Construct(const FArguments & InArgs,UDataflowEdNode * InNode)
```

AST · строки 127–157

```
129 Записывает в GraphNode значение InNode
130 Записывает в DataflowGraphNode значение Cast<UDataflowEdNode>(InNode)
131 Записывает в DataflowInterface значение InArgs._DataflowInterface
133 Записывает в this->TitleBorderMargin значение FMargin(5.f, 5.f, 5.f, 5.f)
135 Вызывает UpdateGraphNode()
140 Записывает в FreezeImageWidget значение SNew(SImage) .Image(FDataflowEditorStyle::Get().GetBrush("Dataflow.FreezeNode")) .DesiredSizeOverride(FVector2D(24.f, 24.f)) .Visibility_Lambda([this]()->EVisibility { if (DataflowGraphNode && DataflowGraphNode->GetDataflowNode()) { if (DataflowGraphNode->GetDataflowNode()->IsFrozen()) { return EVisibility::Visible; } } return EVisibility::Collapsed; })
155 Записывает в PerfWidget значение SNew(STextBlock)
156 Записывает в WatchWidget значение SNew(STextBlock)
```

<a id="sym-132210"></a>

## SDataflowEdNode::Construct::__anonbe7cbf260102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 144 · function

```
EVisibility SDataflowEdNode::Construct::__anonbe7cbf260102()
```

Лямбда AST · строки 144–153

```
143 Захват лямбды — [this]
145 Если (DataflowGraphNode && DataflowGraphNode->GetDataflowNode())
147   Если (DataflowGraphNode->GetDataflowNode()->IsFrozen())
149     Возвращает EVisibility::Visible
152 Возвращает EVisibility::Collapsed
```

<a id="sym-132211"></a>

## SDataflowEdNode::CreatePinWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 159 · function

```
TSharedPtr<SGraphPin> SDataflowEdNode::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 159–214

```
161 Если (DataflowGraphNode)
163   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
165     Объявляет — bool bIsOutputInvalid = false;
167     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
169       Если (FDataflowOutput* Output = DataflowNode->FindOutput(Pin->GetFName()))
171         Если (DataflowInterface)
173           Если (const TSharedPtr<UE::Dataflow::FContext> DataflowContext = DataflowInterface->GetDataflowContext())
175             Объявляет — TSet<UE::Dataflow::FContextCacheKey> CacheKeys;
176             Объявляет — const int32 NumKeys = DataflowContext->GetKeys(CacheKeys);
184             Записывает в bIsOutputInvalid значение !NumKeys || !CacheKeys.Contains(Output->CacheKey()) || DataflowNode->GetTimestamp().IsInvalid() || !DataflowContext->IsCacheEntryAfterTimestamp(Output->CacheKey(), DataflowNode->GetTimestamp())
193     Объявляет — bool bColorOverriden = false;
194     Объявляет — FLinearColor OverrideColor = FLinearColor::Black;
196     Если (const UDataflowSchema* DataflowSchema = Cast<UDataflowSchema>(Pin->GetSchema()))
198       Объявляет — TOptional<FLinearColor> OverrideColorOpt = DataflowSchema->GetPinColorOverride(DataflowNode, Pin);
199       Если (OverrideColorOpt.IsSet())
201         Записывает в OverrideColor значение OverrideColorOpt.GetValue()
202         Записывает в bColorOverriden значение true
206     Возвращает SNew(SDataflowPin, Pin) .IsPinInvalid(bIsOutputInvalid) .bIsPinColorOverriden(bColorOverriden) .PinColorOverride(OverrideColor)
213 Возвращает SGraphNode::CreatePinWidget(Pin)
```

<a id="sym-132212"></a>

## SDataflowEdNode::CreateTitleWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 216 · function

```
TSharedRef<SWidget> SDataflowEdNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 216–244

```
218 Объявляет — TSharedRef<SWidget> DefaultTitle = SGraphNode::CreateTitleWidget(NodeTitle);
220 Объявляет — static const FName UnknownTypeName = TEXT("Unknown");
221 Объявляет — FName NodeType = UnknownTypeName;
222 Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
224   Записывает в NodeType значение DataflowNode->GetDisplayName()
226 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() [ DefaultTitle ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(FText::FromName(NodeType)) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Visibility_Lambda([InlineEditableText = InlineEditableText]() { return InlineEditableText->IsInEditMode() ? EVisibility::Collapsed : EVisibility::Visible; }) ]
```

<a id="sym-132213"></a>

## SDataflowEdNode::CreateTitleWidget::__anonbe7cbf260202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 237 · function

```
SDataflowEdNode::CreateTitleWidget::__anonbe7cbf260202()
```

Лямбда AST · строки 237–241

```
236 Захват лямбды — [InlineEditableText = InlineEditableText]
238 Возвращает InlineEditableText->IsInEditMode() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-132214"></a>

## SDataflowEdNode::CreateTitleRightWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 246 · function

```
TSharedRef<SWidget> SDataflowEdNode::CreateTitleRightWidget()
```

AST · строки 246–302

```
248 Записывает в RenderCheckBoxWidget значение SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([this]()-> ECheckBoxState { if (DataflowGraphNode && DataflowGraphNode->ShouldWireframeRenderNode()) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { if (DataflowGraphNode && DataflowInterface) { const bool bShouldWireframeRenderNode = (NewState == ECheckBoxState::Checked); DataflowGraphNode->SetShouldWireframeRenderNode(bShouldWireframeRenderNode); DataflowInterface->OnRenderToggleChanged(DataflowGraphNode); } }) .IsEnabled_Lambda([this]()->bool { if (DataflowGraphNode) { return DataflowGraphNode->CanEnableWireframeRenderNode(); } return false; }) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SDataflowEdNode::GetPinButtonImage) ]
283 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = DataflowGraphNode ? DataflowGraphNode->GetDataflowNode() : TSharedPtr<const FDataflowNode>();
285 Объявляет — const bool bHasRenderingCheckBox = ( DataflowInterface && DataflowInterface->NodesHaveToggleWidget() && DataflowNode && (DataflowNode->NumOutputs() > 0 || DataflowNode->CanDebugDraw()) );
292 Если (bHasRenderingCheckBox)
294   Возвращает SNew(SBox) .HAlign(HAlign_Fill) .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ RenderCheckBoxWidget.ToSharedRef() ]
301 Возвращает SNullWidget::NullWidget
```

<a id="sym-132215"></a>

## SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 251 · function

```
ECheckBoxState SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260302()
```

Лямбда AST · строки 251–257

```
250 Захват лямбды — [this]
252 Если (DataflowGraphNode && DataflowGraphNode->ShouldWireframeRenderNode())
254   Возвращает ECheckBoxState::Checked
256 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-132216"></a>

## SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 259 · function

```
SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260402(const ECheckBoxState NewState)
```

Лямбда AST · строки 259–266

```
258 Захват лямбды — [this]
260 Если (DataflowGraphNode && DataflowInterface)
262   Объявляет — const bool bShouldWireframeRenderNode = (NewState == ECheckBoxState::Checked);
263   Вызывает DataflowGraphNode->SetShouldWireframeRenderNode(bShouldWireframeRenderNode)
264   Вызывает DataflowInterface->OnRenderToggleChanged(DataflowGraphNode)
```

<a id="sym-132217"></a>

## SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 268 · function

```
bool SDataflowEdNode::CreateTitleRightWidget::__anonbe7cbf260502()
```

Лямбда AST · строки 268–274

```
267 Захват лямбды — [this]
269 Если (DataflowGraphNode)
271   Возвращает DataflowGraphNode->CanEnableWireframeRenderNode()
273 Возвращает false
```

<a id="sym-132218"></a>

## SDataflowEdNode::GetOverlayWidgets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 304 · function

```
TArray<FOverlayWidgetInfo> SDataflowEdNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 304–401

```
306 Объявляет — TArray<FOverlayWidgetInfo> Widgets = SGraphNode::GetOverlayWidgets(bSelected, WidgetSize);
308 Если (DataflowGraphNode && DataflowGraphNode->GetDataflowNode() && DataflowInterface)
310   Если (DataflowInterface->NodesHaveFreezeWidget())
312     Объявляет — static const FVector2f FreezeImageOverhang(10.f);
313     Объявляет — const FVector2f FreezeImageSize = FreezeImageWidget->GetDesiredSize();
314     Объявляет — FOverlayWidgetInfo FreezeImageInfo;
315     Записывает в FreezeImageInfo.OverlayOffset значение WidgetSize - FreezeImageSize + FreezeImageOverhang
316     Записывает в FreezeImageInfo.Widget значение FreezeImageWidget
317     Вызывает Widgets.Add(FreezeImageInfo)
320   Если (TSharedPtr<UE::Dataflow::FContext> Context = DataflowInterface->GetDataflowContext())
322     Если (TSharedPtr<const FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
324       Объявляет — UE::Dataflow::FContextPerfData::FData PerfData = Context->GetPerfDataForNode(*DataflowNode);
325       Если (DataflowNode->IsAsyncEvaluating())
327         Объявляет — constexpr double BlinkPeriod = 2000;
328         Объявляет — const double ElapsedMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
329         Объявляет — const double Fraction = FMath::Fractional(ElapsedMs / BlinkPeriod);
330         Объявляет — const double LerpFactor = FMath::Sin(Fraction * 2.0 * UE_PI) * 0.5 + 0.5;
331         Объявляет — const FLinearColor Color = FMath::Lerp(FLinearColor::Red, FLinearColor::White, LerpFactor);
332         Вызывает PerfWidget->SetColorAndOpacity(Color)
333         Вызывает PerfWidget->SetVisibility(EVisibility::Visible)
334         Вызывает PerfWidget->SetText(LOCTEXT("DataflowNodeEvaluatingMessage", "Evaluating..."))
336       Иначе
336         Если (Context->IsPerfDataEnabled() && PerfData.ExclusiveTimeMs > 0 && PerfData.InclusiveTimeMs > 0)
338           Объявляет — constexpr double FadeTimeMs = 5000;
339           Объявляет — const double MsSinceUpdate = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - PerfData.LastTimestamp.Value);
340           Объявляет — const double LerpFactor = FMath::Clamp(MsSinceUpdate / FadeTimeMs, 0.0, 1.0);
341           Объявляет — const FLinearColor Color = FMath::Lerp(FLinearColor::Red, FLinearColor::White, LerpFactor);
342           Вызывает PerfWidget->SetColorAndOpacity(Color)
343           Вызывает PerfWidget->SetVisibility(EVisibility::Visible)
344           Объявляет — FNumberFormattingOptions FmtOptions;
345           Записывает в FmtOptions.MaximumFractionalDigits значение 2
346           Записывает в FmtOptions.MinimumFractionalDigits значение 2
348           Объявляет — FText PerfText;
349           Если (PerfData.NumCalls > 1)
351             Записывает в PerfText значение FText::Format(LOCTEXT("DataflowNodePerfDataWithCallFormat", "Time: {0} ms - {1} calls"), FText::AsNumber(PerfData.ExclusiveTimeMs, &FmtOptions), FText::AsNumber(PerfData.NumCalls))
353           Иначе
355             Записывает в PerfText значение FText::Format(LOCTEXT("DataflowNodePerfDataFormat", "Time: {0} ms"), FText::AsNumber(PerfData.ExclusiveTimeMs, &FmtOptions))
358           Вызывает PerfWidget->SetText(PerfText)
360         Иначе
362           Вызывает PerfWidget->SetVisibility(EVisibility::Collapsed)
363           Вызывает PerfWidget->SetText(FText())
366       Объявляет — FOverlayWidgetInfo PerfWidgetInfo;
367       Записывает в PerfWidgetInfo.OverlayOffset значение FVector2f{ 0.0f, -20.0f }
368       Записывает в PerfWidgetInfo.Widget значение PerfWidget
369       Вызывает Widgets.Add(PerfWidgetInfo)
373   Объявляет — FString WatchString;
374   Если (DataflowGraphNode && DataflowGraphNode->HasAnyWatchedConnection())
376     Если (TSharedPtr<UE::Dataflow::FContext> Context = DataflowInterface->GetDataflowContext())
378       Если (TSharedPtr<const FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
380         Перебор — for (const FDataflowOutput* Output : DataflowNode->GetOutputs())
382           Если (Output && DataflowGraphNode->IsConnectionWatched(*Output))
384             Вызывает UE::Dataflow::Private::AddOutputValueToString(*Output, *Context, WatchString)
389       Вызывает WatchWidget->SetVisibility(WatchString.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
390       Вызывает WatchWidget->SetText(FText::FromString(WatchString))
392       Объявляет — FOverlayWidgetInfo WatchWidgetInfo;
393       Записывает в WatchWidgetInfo.OverlayOffset значение FVector2f{ 0.0f, WidgetSize.Y + 4.0f }
394       Записывает в WatchWidgetInfo.Widget значение WatchWidget
395       Вызывает Widgets.Add(WatchWidgetInfo)
400 Возвращает Widgets
```

<a id="sym-132219"></a>

## SDataflowEdNode::UpdateErrorInfo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 407 · function

```
void SDataflowEdNode::UpdateErrorInfo()
```

AST · строки 407–453

```
415 Если (DataflowGraphNode)
417   Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
419     Если (DataflowInterface)
421       Объявляет — const EMessageSeverity::Type Severity = DataflowInterface->GetMessageMaxSeverity(*DataflowGraphNode);
422       Выбор ветви — switch (Severity)
424         Ветка EMessageSeverity::Error
425           Записывает в ErrorMsg значение FString(TEXT("ERROR"))
426           Записывает в ErrorColor значение FLinearColor(1.f, 0.02f, 0.003f)
427           Завершает вызов без значения
428         Ветка EMessageSeverity::PerformanceWarning
429         Ветка EMessageSeverity::Warning
430           Записывает в ErrorMsg значение FString(TEXT("WARNING"))
431           Записывает в ErrorColor значение FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")
432           Завершает вызов без значения
433         Ветка EMessageSeverity::Info
434         Ветка default
435           Выходит из ближайшего цикла или switch — break;
439     Если (UE::Dataflow::FNodeFactory::IsNodeDeprecated(DataflowNode->GetType()))
441       Записывает в ErrorMsg значение FString(TEXT("Deprecated"))
442       Записывает в ErrorColor значение CDeprecatedColor
443       Завершает вызов без значения
445     Иначе
445       Если (UE::Dataflow::FNodeFactory::IsNodeExperimental(DataflowNode->GetType()))
447         Записывает в ErrorMsg значение FString(TEXT("Experimental"))
448         Записывает в ErrorColor значение CExperimentalColor
449         Завершает вызов без значения
```

<a id="sym-132220"></a>

## SDataflowEdNode::GetNodeTooltip

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 455 · function

```
FText SDataflowEdNode::GetNodeTooltip() const
```

AST · строки 455–470

```
457 Объявляет — FText TooltipText = SGraphNode::GetNodeTooltip();
458 Если (DataflowInterface)
460   Если (UDataflowEdNode* DataflowNode = Cast<UDataflowEdNode>(GraphNode))
462     Объявляет — const FText MessageText = DataflowInterface->GetMessageText(*DataflowNode);
463     Если (!MessageText.IsEmpty())
465       Записывает в TooltipText значение FText::Format(LOCTEXT("SDataflowNode_MergeText", "{0}\n{1}"), TooltipText, MessageText)
469 Возвращает TooltipText
```

<a id="sym-132221"></a>

## SDataflowEdNode::OnMouseButtonDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 472 · function

```
FReply SDataflowEdNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 472–506

```
474 Объявляет — TSharedPtr<FDataflowNode> Node;
475 Если (GraphNode)
477   Если (UDataflowEdNode* DataflowNode = Cast<UDataflowEdNode>(GraphNode))
479     Если (TSharedPtr<UE::Dataflow::FGraph> Graph = DataflowNode->GetDataflowGraph())
481       Записывает в Node значение Graph->FindBaseNode(DataflowNode->GetDataflowNodeGuid())
486 Если (Node)
488   Если (InMouseEvent.GetModifierKeys().IsControlDown())
490     Если (FSourceCodeNavigation::CanNavigateToStruct(Node->TypedScriptStruct()))
492       Вызывает FSourceCodeNavigation::NavigateToStruct(Node->TypedScriptStruct())
495   Иначе
497     Если (DataflowInterface)
499       Объявляет — TSharedPtr<UE::Dataflow::FContext> ContextPtr = DataflowInterface->GetDataflowContext();
500       Вызывает Node->OnDoubleClicked(ContextPtr.Get())
505 Возвращает Super::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-132222"></a>

## SDataflowEdNode::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 508 · function

```
void SDataflowEdNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 508–518

```
510 Если (DataflowGraphNode)
512   Вызывает Collector.AddReferencedObject(DataflowGraphNode)
513   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
515     Вызывает Collector.AddPropertyReferences(DataflowNode->TypedScriptStruct(), DataflowNode.Get())
```

<a id="sym-132223"></a>

## SDataflowEdNode::CreateOutputSideAddButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 520 · function

```
void SDataflowEdNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 520–546

```
522 Если (DataflowGraphNode)
524   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
526     Если (DataflowNode->CanAddPin())
528       Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( LOCTEXT("AddPinButton_Text", "Add Pin"), LOCTEXT("AddPinButton_Tooltip", "Add an optional input pin"), true );
534       Объявляет — const FMargin AddPinPadding = Settings->GetOutputPinPadding();
536       Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-132224"></a>

## SDataflowEdNode::CreateInputSideAddButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 548 · function

```
void SDataflowEdNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 548–581

```
550 Если (DataflowGraphNode)
552   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
554     Если (DataflowNode->HasHideableInputs())
556       Объявляет — TSharedRef<SWidget> ShowHideInputsButton = AddPinButtonContent( LOCTEXT("ShowHideInputsButton_Text", "Show/Hide Inputs"), LOCTEXT("ShowHideInputsButton_Tooltip", "Show/Hide input pins."), false );
563       Если (ShowHideInputsButton->GetWidgetClass().GetWidgetType() == SButton::StaticWidgetClass().GetWidgetType())
565         Объявляет — TSharedRef<SButton> TypedButtonWidget = StaticCastSharedRef<SButton>(ShowHideInputsButton);
566         Вызывает TypedButtonWidget->SetOnClicked(FOnClicked::CreateSP(this, &SDataflowEdNode::OnShowHideInputs))
569       Объявляет — const FMargin AddPinPadding = Settings->GetInputPinPadding();
571       Операция — InputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ ShowHideInputsButton ]
```

<a id="sym-132225"></a>

## SDataflowEdNode::OnAddPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 583 · function

```
FReply SDataflowEdNode::OnAddPin()
```

AST · строки 583–596

```
585 Если (DataflowGraphNode)
587   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
589     Если (DataflowNode->CanAddPin())
591       Вызывает DataflowGraphNode->AddOptionPin()
595 Возвращает FReply::Handled()
```

<a id="sym-132226"></a>

## SDataflowEdNode::OnShowHideInputs

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 598 · function

```
FReply SDataflowEdNode::OnShowHideInputs()
```

AST · строки 598–640

```
600 Если (DataflowGraphNode)
602   Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
603   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
605     Если (DataflowNode->HasHideableInputs())
607       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("HideAllInputs", "Hide all"), LOCTEXT("HideAllInputsTooltip", "Hide all hideable input pins"), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(DataflowGraphNode, &UDataflowEdNode::HideAllInputPins)))
610       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("UnhideAllInputs", "Show all"), LOCTEXT("UnhideAllInputsTooltip", "Show all hideable input pins"), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(DataflowGraphNode, &UDataflowEdNode::ShowAllInputPins)))
615       Объявляет — TArray<FDataflowInput*> Inputs = DataflowNode->GetInputs();
616       Перебор — for (FDataflowInput* Input : Inputs)
618         Если (Input->GetCanHidePin())
620           Объявляет — FText InputName = DataflowNode->GetPinDisplayName(Input->GetName(), UE::Dataflow::FPin::EDirection::INPUT);
621           Вызывает MenuBuilder.AddMenuEntry(InputName, LOCTEXT("UnhidePinTooltip", "Show/Hide pin"), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(DataflowGraphNode, &UDataflowEdNode::ToggleHideInputPin, Input->GetName()), FCanExecuteAction::CreateUObject(DataflowGraphNode, &UDataflowEdNode::CanToggleHideInputPin, Input->GetName()), FIsActionChecked::CreateUObject(DataflowGraphNode, &UDataflowEdNode::IsInputPinShown, Input->GetName())), NAME_None, EUserInterfaceActionType::ToggleButton)
631   Вызывает FSlateApplication::Get().PushMenu(AsShared(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
637   Возвращает FReply::Handled()
639 Возвращает FReply::Unhandled()
```

<a id="sym-132227"></a>

## SDataflowEdNode::IsAddPinButtonVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 642 · function

```
EVisibility SDataflowEdNode::IsAddPinButtonVisible() const
```

AST · строки 642–662

```
644 Объявляет — EVisibility Visibility = Super::IsAddPinButtonVisible();
645 Если (Visibility == EVisibility::Collapsed)
647   Возвращает Visibility
650 Если (DataflowGraphNode)
652   Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraphNode->GetDataflowNode())
654     Если (DataflowNode->HasHideableInputs() || DataflowNode->CanAddPin())
656       Возвращает Visibility
661 Возвращает EVisibility::Collapsed
```

<a id="sym-132228"></a>

## SDataflowEdNode::CopyDataflowNodeSettings

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNode.cpp, строка 664 · function

```
void SDataflowEdNode::CopyDataflowNodeSettings(TSharedPtr<FDataflowNode> SourceDataflowNode,TSharedPtr<FDataflowNode> TargetDataflowNode)
```

AST · строки 664–674

```
666 Объявляет — using namespace UE::Transaction;
667 Объявляет — FSerializedObject SerializationObject;
669 Объявляет — FSerializedObjectDataWriter ArWriter(SerializationObject);
670 Вызывает SourceDataflowNode->SerializeInternal(ArWriter)
672 Объявляет — FSerializedObjectDataReader ArReader(SerializationObject);
673 Вызывает TargetDataflowNode->SerializeInternal(ArReader)
```

<a id="sym-132229"></a>

## FDataflowGraphNodeFactory::CreateNodeWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSNodeFactories.cpp, строка 14 · function

```
TSharedPtr<SGraphNode> FDataflowGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

AST · строки 14–36

```
16 Если (UDataflowEdNode* Node = Cast<UDataflowEdNode>(InNode))
18   Если (const TSharedPtr<const FDataflowNode> DataflowNode = Node->GetDataflowNode())
20     Если (DataflowNode->GetType() == FDataflowReRouteNode::StaticType())
22       Возвращает SNew(SGraphNodeKnot, Node)
25   Возвращает SNew(SDataflowEdNode, Node) .DataflowInterface(DataflowInterface)
28 Иначе
28   Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(InNode))
30     Если (CommentNode->GetSchema()->IsA(UDataflowSchema::StaticClass()))
32       Возвращает SNew(SDataflowEdNodeComment, CommentNode)
35 Возвращает NULL
```

<a id="sym-132230"></a>

## SDataflowPin::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 15 · function

```
void SDataflowPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 15–35

```
17 Записывает в bIsPinInvalid значение InArgs._IsPinInvalid.Get()
18 Записывает в PinColorOverride значение InArgs._PinColorOverride.Get()
19 Записывает в bIsPinColorOverriden значение InArgs._bIsPinColorOverriden.Get()
21 Объявляет — const FText InvalidPinDisplayText = bIsPinInvalid.Get() ? LOCTEXT("DataflowOutputPinInvalidText", "*") : LOCTEXT("DataflowOutputPinValidText", " ");
23 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
25 Операция — GetLabelAndValue()->AddSlot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text_Lambda([InvalidPinDisplayText]() { return InvalidPinDisplayText; }) .MinDesiredWidth(5) ]
```

<a id="sym-132231"></a>

## SDataflowPin::Construct::__anon0e71f5070102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 30 · function

```
SDataflowPin::Construct::__anon0e71f5070102()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [InvalidPinDisplayText]
31 Возвращает InvalidPinDisplayText
```

<a id="sym-132232"></a>

## SDataflowPin::GetPinColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 37 · function

```
FSlateColor SDataflowPin::GetPinColor() const
```

AST · строки 37–74

```
39 Объявляет — const bool IsColorOverriden = bIsPinColorOverriden.Get();
40 Объявляет — const FLinearColor ColorOverride = PinColorOverride.Get();
42 Если (UEdGraphPin* GraphPin = GetPinObj())
44   Если (bIsDiffHighlighted)
46     Возвращает FSlateColor(FLinearColor(0.9f, 0.2f, 0.15f))
48   Если (GraphPin->bOrphanedPin)
50     Возвращает FSlateColor(FLinearColor::Red)
52   Если (const UEdGraphSchema* Schema = GraphPin->GetSchema())
54     Если (!GetPinObj()->GetOwningNode()->IsNodeEnabled() || GetPinObj()->GetOwningNode()->IsDisplayAsDisabledForced() || !IsEditingEnabled() || GetPinObj()->GetOwningNode()->IsNodeUnrelated())
56       Если (IsColorOverriden)
58         Возвращает FSlateColor(ColorOverride)
61       Возвращает Schema->GetPinTypeColor(GraphPin->PinType) * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
64     Если (IsColorOverriden)
66       Возвращает FSlateColor(ColorOverride)
69     Возвращает Schema->GetPinTypeColor(GraphPin->PinType) * PinColorModifier
73 Возвращает FLinearColor::White
```

<a id="sym-132233"></a>

## SDataflowPin::GetDefaultValueWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 76 · function

```
TSharedRef<SWidget> SDataflowPin::GetDefaultValueWidget()
```

AST · строки 76–105

```
78 Если (UEdGraphPin* GraphPin = GetPinObj())
80   Если (UDataflowEdNode::SupportsEditablePinType(*GraphPin))
82     Объявляет — const FName Pintype = GraphPin->PinType.PinCategory;
83     Если (!GraphPin->PinType.IsArray())
85       Если (Pintype == TDataflowPolicyTypeName<bool>::GetName())
87         Возвращает MakeBoolWidget(*GraphPin)
89       Иначе
89         Если (Pintype == TDataflowPolicyTypeName<int32>::GetName())
91           Возвращает MakeIntWidget(*GraphPin)
93         Иначе
93           Если (Pintype == TDataflowPolicyTypeName<float>::GetName())
95             Возвращает MakeFloatWidget(*GraphPin)
97           Иначе
97             Если (Pintype == TDataflowPolicyTypeName<FString>::GetName())
99               Возвращает MakeStringWidget(*GraphPin)
104 Возвращает SGraphPin::GetDefaultValueWidget()
```

<a id="sym-132234"></a>

## SDataflowPin::GetDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 107 · function

```
TSharedPtr<FDataflowNode> SDataflowPin::GetDataflowNode() const
```

AST · строки 107–117

```
109 Если (UEdGraphPin* GraphPin = GetPinObj())
111   Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(GraphPin->GetOwningNode()))
113     Возвращает EdNode->GetDataflowNode()
116 Возвращает {}
```

<a id="sym-132235"></a>

## SDataflowPin::GetBoolValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 121 · function

```
ECheckBoxState SDataflowPin::GetBoolValue() const
```

AST · строки 121–129

```
123 Если (UEdGraphPin* GraphPin = GetPinObj())
125   Объявляет — FString CurrentValue = GraphPin->GetDefaultAsString();
126   Возвращает CurrentValue.ToBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
128 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-132236"></a>

## SDataflowPin::SetBoolValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 131 · function

```
void SDataflowPin::SetBoolValue(ECheckBoxState InIsChecked)
```

AST · строки 131–143

```
133 Если (UEdGraphPin* GraphPin = GetPinObj())
135   Объявляет — const FString BoolString = (InIsChecked == ECheckBoxState::Checked) ? TEXT("true") : TEXT("false");
136   Если (GraphPin->GetDefaultAsString() != BoolString)
138     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeBoolPinValue", "Change Bool Pin Value"));
139     Вызывает GraphPin->Modify()
140     Вызывает GraphPin->GetSchema()->TrySetDefaultValue(*GraphPin, BoolString)
```

<a id="sym-132237"></a>

## SDataflowPin::MakeBoolWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 145 · function

```
TSharedRef<SWidget> SDataflowPin::MakeBoolWidget(const UEdGraphPin & Pin)
```

AST · строки 145–153

```
147 Возвращает SNew(SCheckBox) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsChecked(this, &SDataflowPin::GetBoolValue) .OnCheckStateChanged(this, &SDataflowPin::SetBoolValue)
```

<a id="sym-132238"></a>

## SDataflowPin::GetIntValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 157 · function

```
TOptional<int32> SDataflowPin::GetIntValue() const
```

AST · строки 157–165

```
159 Объявляет — int32 Value = 0;
160 Если (UEdGraphPin* GraphPin = GetPinObj())
162   Вызывает LexFromString(Value, *GraphPin->GetDefaultAsString())
164 Возвращает Value
```

<a id="sym-132239"></a>

## SDataflowPin::SetIntValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 167 · function

```
void SDataflowPin::SetIntValue(int32 InValue,ETextCommit::Type CommitType)
```

AST · строки 167–180

```
169 Если (UEdGraphPin* GraphPin = GetPinObj())
171   Объявляет — int32 CurrentValue = 0;
172   Вызывает LexFromString(CurrentValue, *GraphPin->GetDefaultAsString())
173   Если (CurrentValue != InValue)
175     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeIntPinValue", "Change Integer Pin Value"));
176     Вызывает GraphPin->Modify()
177     Вызывает GraphPin->GetSchema()->TrySetDefaultValue(*GraphPin, *LexToString(InValue))
```

<a id="sym-132240"></a>

## SDataflowPin::MakeIntWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 182 · function

```
TSharedRef<SWidget> SDataflowPin::MakeIntWidget(const UEdGraphPin & Pin)
```

AST · строки 182–196

```
184 Возвращает SNew(SBox) .MinDesiredWidth(35.0f) .MaxDesiredWidth(100.0f) [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Value(this, &SDataflowPin::GetIntValue) .OnValueCommitted(this, &SDataflowPin::SetIntValue) ]
```

<a id="sym-132241"></a>

## SDataflowPin::GetFloatValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 200 · function

```
TOptional<float> SDataflowPin::GetFloatValue() const
```

AST · строки 200–208

```
202 Объявляет — float Value = 0;
203 Если (UEdGraphPin* GraphPin = GetPinObj())
205   Вызывает LexFromString(Value, *GraphPin->GetDefaultAsString())
207 Возвращает Value
```

<a id="sym-132242"></a>

## SDataflowPin::SetFloatValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 210 · function

```
void SDataflowPin::SetFloatValue(float InValue,ETextCommit::Type CommitType)
```

AST · строки 210–223

```
212 Если (UEdGraphPin* GraphPin = GetPinObj())
214   Объявляет — float CurrentValue = 0.0f;
215   Вызывает LexFromString(CurrentValue, *GraphPin->GetDefaultAsString())
216   Если (CurrentValue != InValue)
218     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeFloatPinValue", "Change Float Pin Value"));
219     Вызывает GraphPin->Modify()
220     Вызывает GraphPin->GetSchema()->TrySetDefaultValue(*GraphPin, *LexToString(InValue))
```

<a id="sym-132243"></a>

## SDataflowPin::MakeFloatWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 225 · function

```
TSharedRef<SWidget> SDataflowPin::MakeFloatWidget(const UEdGraphPin & Pin)
```

AST · строки 225–239

```
227 Возвращает SNew(SBox) .MinDesiredWidth(35.0f) .MaxDesiredWidth(100.0f) [ SNew(SNumericEntryBox<float>) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Value(this, &SDataflowPin::GetFloatValue) .OnValueCommitted(this, &SDataflowPin::SetFloatValue) ]
```

<a id="sym-132244"></a>

## SDataflowPin::GetStringValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 243 · function

```
FText SDataflowPin::GetStringValue() const
```

AST · строки 243–250

```
245 Если (UEdGraphPin* GraphPin = GetPinObj())
247   Возвращает FText::FromString(GraphPin->GetDefaultAsString())
249 Возвращает {}
```

<a id="sym-132245"></a>

## SDataflowPin::SetStringValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 252 · function

```
void SDataflowPin::SetStringValue(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 252–263

```
254 Если (UEdGraphPin* GraphPin = GetPinObj())
256   Если (!GraphPin->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
258     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeStringPinValue", "Change String Pin Value"));
259     Вызывает GraphPin->Modify()
260     Вызывает GraphPin->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-132246"></a>

## SDataflowPin::MakeStringWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.cpp, строка 265 · function

```
TSharedRef<SWidget> SDataflowPin::MakeStringWidget(const UEdGraphPin & Pin)
```

AST · строки 265–282

```
267 Возвращает SNew(SBox) .MinDesiredWidth(100.0f) .MaxDesiredHeight(200.0f) [ SNew(SMultiLineEditableTextBox) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Text(this, &SDataflowPin::GetStringValue) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SDataflowPin::SetStringValue) .ForegroundColor(FSlateColor::UseForeground()) .WrapTextAt(400.0f) .ModiferKeyForNewLine(EModifierKey::Shift) ]
```

<a id="sym-132247"></a>

## SDataflowPin::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 16 · function

```
SDataflowPin::SLATE_BEGIN_ARGS(SDataflowPin)
```

AST · строки 16–20

```
17 Инициализирует — : _IsPinInvalid(false) , _PinColorOverride(FLinearColor::White) , _bIsPinColorOverriden(false)
20 Пустое тело функции.
```

<a id="sym-132248"></a>

## SDataflowPin::SLATE_ATTRIBUTE

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 21 · prototype

```
SDataflowPin::SLATE_ATTRIBUTE(bool,IsPinInvalid)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-132249"></a>

## SDataflowPin::GetPinColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 28 · prototype

```
FSlateColor SDataflowPin::GetPinColor() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132232)

<a id="sym-132250"></a>

## SDataflowPin::GetDefaultValueWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 29 · prototype

```
TSharedRef<SWidget> SDataflowPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132233)

<a id="sym-132251"></a>

## SDataflowPin::GetDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 32 · prototype

```
TSharedPtr<FDataflowNode> SDataflowPin::GetDataflowNode() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132234)

<a id="sym-132252"></a>

## SDataflowPin::GetBoolValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 34 · prototype

```
ECheckBoxState SDataflowPin::GetBoolValue() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132235)

<a id="sym-132253"></a>

## SDataflowPin::SetBoolValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 35 · prototype

```
void SDataflowPin::SetBoolValue(ECheckBoxState InIsChecked)
```

[Разбор связанной реализации](symbols-0133.md#sym-132236)

<a id="sym-132254"></a>

## SDataflowPin::MakeBoolWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 36 · prototype

```
TSharedRef<SWidget> SDataflowPin::MakeBoolWidget(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132237)

<a id="sym-132255"></a>

## SDataflowPin::MakeIntWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 38 · prototype

```
TSharedRef<SWidget> SDataflowPin::MakeIntWidget(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132240)

<a id="sym-132256"></a>

## SDataflowPin::GetIntValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 39 · prototype

```
TOptional<int32> SDataflowPin::GetIntValue() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132238)

<a id="sym-132257"></a>

## SDataflowPin::SetIntValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 40 · prototype

```
void SDataflowPin::SetIntValue(int32 InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132239)

<a id="sym-132258"></a>

## SDataflowPin::MakeFloatWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 42 · prototype

```
TSharedRef<SWidget> SDataflowPin::MakeFloatWidget(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132243)

<a id="sym-132259"></a>

## SDataflowPin::GetFloatValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 43 · prototype

```
TOptional<float> SDataflowPin::GetFloatValue() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132241)

<a id="sym-132260"></a>

## SDataflowPin::SetFloatValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 44 · prototype

```
void SDataflowPin::SetFloatValue(float InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132242)

<a id="sym-132261"></a>

## SDataflowPin::MakeStringWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 46 · prototype

```
TSharedRef<SWidget> SDataflowPin::MakeStringWidget(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132246)

<a id="sym-132262"></a>

## SDataflowPin::GetStringValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 47 · prototype

```
FText SDataflowPin::GetStringValue() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132244)

<a id="sym-132263"></a>

## SDataflowPin::SetStringValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSPin.h, строка 48 · prototype

```
void SDataflowPin::SetStringValue(const FText & NewTypeInValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0133.md#sym-132245)

<a id="sym-132264"></a>

## UE::Dataflow::Private::GetProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 12 · function

```
int32 UE::Dataflow::Private::GetProfileIndex(const FString & SearchName)
```

AST · строки 12–25

```
14 Если (UAssetViewerSettings* AssetViewerSettings = UAssetViewerSettings::Get())
16   Объявляет — const int32 FoundIndex = AssetViewerSettings->Profiles.IndexOfByPredicate([SearchName](const FPreviewSceneProfile& Profile) { return Profile.ProfileName == SearchName; });
21   Возвращает FoundIndex
24 Возвращает INDEX_NONE
```

<a id="sym-132265"></a>

## UE::Dataflow::Private::GetProfileIndex::__anon5f64db790102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 17 · function

```
UE::Dataflow::Private::GetProfileIndex::__anon5f64db790102(const FPreviewSceneProfile& Profile)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [SearchName]
18 Возвращает Profile.ProfileName == SearchName
```

<a id="sym-132266"></a>

## FDataflowConstructionSceneProfileIndexStorage::FDataflowConstructionSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 28 · function

```
FDataflowConstructionSceneProfileIndexStorage::FDataflowConstructionSceneProfileIndexStorage(TWeakPtr<FDataflowConstructionScene> InConstructionScene)
```

AST · строки 28–31

```
28 Инициализирует — : ConstructionScene(InConstructionScene)
30 Пустое тело функции.
```

<a id="sym-132267"></a>

## FDataflowConstructionSceneProfileIndexStorage::StoreProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 33 · function

```
void FDataflowConstructionSceneProfileIndexStorage::StoreProfileIndex(int32 Index)
```

AST · строки 33–51

```
35 Если (const UAssetViewerSettings* const AssetViewerSettings = UAssetViewerSettings::Get())
37   Если (AssetViewerSettings->Profiles.IsValidIndex(Index))
39     Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
41       Записывает в Options->ConstructionProfileName значение AssetViewerSettings->Profiles[Index].ProfileName
42       Вызывает Options->SaveConfig()
45     Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
47       Вызывает ConstructionScenePtr->SetCurrentProfileIndex(Index)
```

<a id="sym-132268"></a>

## FDataflowConstructionSceneProfileIndexStorage::RetrieveProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 53 · function

```
int32 FDataflowConstructionSceneProfileIndexStorage::RetrieveProfileIndex()
```

AST · строки 53–69

```
55 Если (const UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
57   Объявляет — const int32 FoundIndex = UE::Dataflow::Private::GetProfileIndex(Options->ConstructionProfileName);
58   Если (FoundIndex != INDEX_NONE)
60     Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
61     Если (ConstructionScenePtr && FoundIndex != ConstructionScenePtr->GetCurrentProfileIndex())
63       Вызывает ConstructionScenePtr->SetCurrentProfileIndex(FoundIndex)
65     Возвращает FoundIndex
68 Возвращает INDEX_NONE
```

<a id="sym-132269"></a>

## FDataflowSimulationSceneProfileIndexStorage::FDataflowSimulationSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 72 · function

```
FDataflowSimulationSceneProfileIndexStorage::FDataflowSimulationSceneProfileIndexStorage(TWeakPtr<FDataflowSimulationScene> InSimulationScene)
```

AST · строки 72–75

```
72 Инициализирует — : SimulationScene(InSimulationScene)
74 Пустое тело функции.
```

<a id="sym-132270"></a>

## FDataflowSimulationSceneProfileIndexStorage::StoreProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 77 · function

```
void FDataflowSimulationSceneProfileIndexStorage::StoreProfileIndex(int32 Index)
```

AST · строки 77–95

```
79 Если (const UAssetViewerSettings* const AssetViewerSettings = UAssetViewerSettings::Get())
81   Если (AssetViewerSettings->Profiles.IsValidIndex(Index))
83     Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
85       Записывает в Options->SimulationProfileName значение AssetViewerSettings->Profiles[Index].ProfileName
86       Вызывает Options->SaveConfig()
89     Если (const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin())
91       Вызывает SimulationScenePtr->SetCurrentProfileIndex(Index)
```

<a id="sym-132271"></a>

## FDataflowSimulationSceneProfileIndexStorage::RetrieveProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.cpp, строка 97 · function

```
int32 FDataflowSimulationSceneProfileIndexStorage::RetrieveProfileIndex()
```

AST · строки 97–113

```
99 Если (const UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
101   Объявляет — const int32 FoundIndex = UE::Dataflow::Private::GetProfileIndex(Options->SimulationProfileName);
102   Если (FoundIndex != INDEX_NONE)
104     Объявляет — const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin();
105     Если (SimulationScenePtr && FoundIndex != SimulationScenePtr->GetCurrentProfileIndex())
107       Вызывает SimulationScenePtr->SetCurrentProfileIndex(FoundIndex)
109     Возвращает FoundIndex
112 Возвращает INDEX_NONE
```

<a id="sym-132272"></a>

## FDataflowConstructionSceneProfileIndexStorage::FDataflowConstructionSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 14 · prototype

```
FDataflowConstructionSceneProfileIndexStorage::FDataflowConstructionSceneProfileIndexStorage(TWeakPtr<FDataflowConstructionScene> InConstructionScene)
```

[Разбор связанной реализации](symbols-0133.md#sym-132266)

<a id="sym-132273"></a>

## FDataflowConstructionSceneProfileIndexStorage::~FDataflowConstructionSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 15 · prototype

```
FDataflowConstructionSceneProfileIndexStorage::~FDataflowConstructionSceneProfileIndexStorage()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-132274"></a>

## FDataflowConstructionSceneProfileIndexStorage::StoreProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 17 · prototype

```
void FDataflowConstructionSceneProfileIndexStorage::StoreProfileIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0133.md#sym-132267)

<a id="sym-132275"></a>

## FDataflowConstructionSceneProfileIndexStorage::RetrieveProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 18 · prototype

```
int32 FDataflowConstructionSceneProfileIndexStorage::RetrieveProfileIndex()
```

[Разбор связанной реализации](symbols-0133.md#sym-132268)

<a id="sym-132276"></a>

## FDataflowSimulationSceneProfileIndexStorage::FDataflowSimulationSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 29 · prototype

```
FDataflowSimulationSceneProfileIndexStorage::FDataflowSimulationSceneProfileIndexStorage(TWeakPtr<FDataflowSimulationScene> InSimulationScene)
```

[Разбор связанной реализации](symbols-0133.md#sym-132269)

<a id="sym-132277"></a>

## FDataflowSimulationSceneProfileIndexStorage::~FDataflowSimulationSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 30 · prototype

```
FDataflowSimulationSceneProfileIndexStorage::~FDataflowSimulationSceneProfileIndexStorage()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-132278"></a>

## FDataflowSimulationSceneProfileIndexStorage::StoreProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 32 · prototype

```
void FDataflowSimulationSceneProfileIndexStorage::StoreProfileIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0133.md#sym-132270)

<a id="sym-132279"></a>

## FDataflowSimulationSceneProfileIndexStorage::RetrieveProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSceneProfileIndexStorage.h, строка 33 · prototype

```
int32 FDataflowSimulationSceneProfileIndexStorage::RetrieveProfileIndex()
```

[Разбор связанной реализации](symbols-0133.md#sym-132271)

<a id="sym-132280"></a>

## UDataflowSchema::UDataflowSchema

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 36 · function

```
UDataflowSchema::UDataflowSchema()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-132281"></a>

## UDataflowSchema::GetContextMenuActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 40 · function

```
void UDataflowSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 40–184

```
42 Если (Context->Node && !Context->Pin)
45   Объявляет — FToolMenuSection& Section = Menu->AddSection("TestGraphSchemaNodeActions", LOCTEXT("GraphSchemaNodeActions_MenuHeader", "Node Actions"));
47   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename)
48   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
49   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
50   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
51   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
52   Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().ToggleEnabledState, LOCTEXT("DataflowContextMenu_ToggleEnabledState", "Toggle Enabled State"))
53   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
54   Вызывает Section.AddSeparator(TEXT("ActionsSeparator1"))
55   Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().AddOptionPin, LOCTEXT("DataflowContextMenu_AddOptionPin", "Add Option Pin"))
56   Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().RemoveOptionPin, LOCTEXT("DataflowContextMenu_RemoveOptionPin", "Remove Option Pin"))
57   Вызывает Section.AddSeparator(TEXT("ActionsSeparator2"))
58   Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().EvaluateNode)
59   Вызывает Section.AddSeparator(TEXT("ActionsSeparator3"))
60   Ветка препроцессора — #if 0 // Disabled for 5.6
61     Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().FreezeNodes, LOCTEXT("DataflowContextMenu_Freeze", "Freeze"))
62     Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().UnfreezeNodes, LOCTEXT("DataflowContextMenu_Unfreeze", "Unfreeze"))
67   Объявляет — FToolMenuSection& Section = Menu->AddSection("TestGraphSchemaOrganization", LOCTEXT("GraphSchemaOrganization_MenuHeader", "Organization"));
69   Вызывает Section.AddSubMenu("Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* AlignmentMenu) { { FToolMenuSection& InSection = AlignmentMenu->AddSection("TestGraphSchemaAlignment", LOCTEXT("GraphSchemaAlignment_MenuHeader", "Align")); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); InSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& InSection = AlignmentMenu->AddSection("TestGraphSchemaDistribution", LOCTEXT("GraphSchemaDistribution_MenuHeader", "Distribution")); InSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); InSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
92   Объявляет — FToolMenuSection& Section = Menu->AddSection("TestGraphSchemaDisplay", LOCTEXT("GraphSchemaDisplay_MenuHeader", "Display"));
94   Вызывает Section.AddSubMenu("PinVisibility", LOCTEXT("PinVisibilityHeader", "Pin Visibility"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* PinVisibilityMenu) { FToolMenuSection& InSection = PinVisibilityMenu->AddSection("TestGraphSchemaPinVisibility"); InSection.AddMenuEntry(FGraphEditorCommands::Get().ShowAllPins); InSection.AddMenuEntry(FGraphEditorCommands::Get().HideNoConnectionPins); }))
105 Вызывает Super::GetContextMenuActions(Menu, Context)
107 Если (const UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Context->Node))
109   Если (Context->Pin && Context->Pin->Direction == EGPD_Output)
111     Если (FDataflowConnection* Connection = UDataflowEdNode::GetConnectionFromPin(Context->Pin))
113       Если (Connection->IsAnyType() && !Connection->IsTypeLocked())
115         Объявляет — TArray<FName> SupportedTypes;
116         Вызывает Connection->GetSupportedTypes(SupportedTypes)
117         Если (SupportedTypes.Num() > 0)
119           Объявляет — FToolMenuSection& Section = Menu->AddSection("DataflowSchema_PinContextMenu_SectionTypes", LOCTEXT("DataflowSchema_PinContextMenu_SectionTypes_Text", "Compatible Types"));
120           Перебор — for (FName SupportedType : SupportedTypes)
122             Вызывает Section.AddMenuEntry( SupportedType, FText::Format(LOCTEXT("PinConvertType_Label", "Convert to {0}"), FText::FromName(SupportedType)), FText::Format(LOCTEXT("PinConvertType_Tooltip", "Convert the output type {0}"), FText::FromName(SupportedType)), FSlateIcon(), FUIAction( // Fine to capture raw pointers because the lifetime of teh menu is shorter than the connection and node lifetime FExecuteAction::CreateLambda([SupportedType, Connection, EdNode]() { if (FDataflowNode* Node = Connection->GetOwningNode()) { Node->SetOutputConnectionConcreteType(Connection, SupportedType); Node->NotifyConnectionTypeChanged(Connection); // teh context only gives a const node, but we need to update the pins if (UDataflowEdNode* MutableEdNode = const_cast<UDataflowEdNode*>(EdNode)) { MutableEdNode->UpdatePinsFromDataflowNode(); } Node->Invalidate(); } }), // Fine to capture raw pointers because the lifetime of teh menu is shorter than the connection and node lifetime FCanExecuteAction::CreateLambda([SupportedType, Connection]() { return (Connection && !Connection->IsTypeLocked() && !Connection->IsConnected() && Connection->GetType() != SupportedType && !Connection->IsAnytypeDependencyConnected() ); }) ) )
160       Объявляет — FToolMenuSection& Section = Menu->AddSection("DataflowSchema_PinContextMenu_SectionDebug", LOCTEXT("DataflowSchema_PinContextMenu_SectionDebug_Text", "Debug"));
161       Объявляет — const bool bConnectionWatched = EdNode->IsConnectionWatched(*Connection);
162       Вызывает Section.AddMenuEntry(bConnectionWatched? FGraphEditorCommands::Get().StopWatchingPin: FGraphEditorCommands::Get().StartWatchingPin)
165   Иначе
165     Если (Context->Pin && Context->Pin->Direction == EGPD_Input)
167       Если (FDataflowConnection* Connection = UDataflowEdNode::GetConnectionFromPin(Context->Pin))
169         Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Pin Actions");
170         Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().PromoteToVariable)
172         Если (TSharedPtr<const FDataflowNode> DataflowNode = UDataflowEdNode::GetDataflowNodeFromEdNode(EdNode))
174           Если (DataflowNode->CanAddPin())
176             Вызывает Section.AddSeparator(TEXT("PinActionSeperator_OptionPins"))
177             Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().AddOptionPin, LOCTEXT("DataflowContextPinMenu_AddOptionPin", "Add Option Pin"))
178             Вызывает Section.AddMenuEntry(FDataflowEditorCommands::Get().RemoveOptionPin, LOCTEXT("DataflowContextPinMenu_RemoveOptionPin", "Remove Last Option Pin"))
```

<a id="sym-132282"></a>

## UDataflowSchema::GetContextMenuActions::__anon099e335e0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 70 · function

```
UDataflowSchema::GetContextMenuActions::__anon099e335e0102(UToolMenu* AlignmentMenu)
```

Лямбда AST · строки 70–88

```
69 Захват лямбды — []
72 Объявляет — FToolMenuSection& InSection = AlignmentMenu->AddSection("TestGraphSchemaAlignment", LOCTEXT("GraphSchemaAlignment_MenuHeader", "Align"));
74 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
75 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
76 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
77 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
78 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
79 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
80 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
84 Объявляет — FToolMenuSection& InSection = AlignmentMenu->AddSection("TestGraphSchemaDistribution", LOCTEXT("GraphSchemaDistribution_MenuHeader", "Distribution"));
85 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
86 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-132283"></a>

## UDataflowSchema::GetContextMenuActions::__anon099e335e0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 96 · function

```
UDataflowSchema::GetContextMenuActions::__anon099e335e0202(UToolMenu* PinVisibilityMenu)
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — []
97 Объявляет — FToolMenuSection& InSection = PinVisibilityMenu->AddSection("TestGraphSchemaPinVisibility");
98 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().ShowAllPins)
99 Вызывает InSection.AddMenuEntry(FGraphEditorCommands::Get().HideNoConnectionPins)
```

<a id="sym-132284"></a>

## UDataflowSchema::GetContextMenuActions::__anon099e335e0302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 130 · function

```
UDataflowSchema::GetContextMenuActions::__anon099e335e0302()
```

Лямбда AST · строки 130–143

```
129 Захват лямбды — [SupportedType, Connection, EdNode]
131 Если (FDataflowNode* Node = Connection->GetOwningNode())
133   Вызывает Node->SetOutputConnectionConcreteType(Connection, SupportedType)
134   Вызывает Node->NotifyConnectionTypeChanged(Connection)
137   Если (UDataflowEdNode* MutableEdNode = const_cast<UDataflowEdNode*>(EdNode))
139     Вызывает MutableEdNode->UpdatePinsFromDataflowNode()
141   Вызывает Node->Invalidate()
```

<a id="sym-132285"></a>

## UDataflowSchema::GetContextMenuActions::__anon099e335e0402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 146 · function

```
UDataflowSchema::GetContextMenuActions::__anon099e335e0402()
```

Лямбда AST · строки 146–153

```
145 Захват лямбды — [SupportedType, Connection]
147 Возвращает (Connection && !Connection->IsTypeLocked() && !Connection->IsConnected() && Connection->GetType() != SupportedType && !Connection->IsAnytypeDependencyConnected() )
```

<a id="sym-132286"></a>

## UDataflowSchema::CanPinBeConnectedToNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 185 · function

```
bool UDataflowSchema::CanPinBeConnectedToNode(const UEdGraphPin * Pin,const UE::Dataflow::FFactoryParameters & NodeParameters)
```

AST · строки 185–236

```
187 Если (Pin == nullptr)
190   Возвращает true
192 Если (NodeParameters.DefaultNodeObject)
195   Объявляет — TSharedPtr<const FDataflowNode> DataflowNode;
196   Объявляет — TSharedPtr<const UE::Dataflow::FGraph> DataflowGraph;
197   Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
199     Записывает в DataflowNode значение EdNode->GetDataflowNode()
200     Записывает в DataflowGraph значение EdNode->GetDataflowGraph()
203   Если (DataflowNode && DataflowGraph)
205     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
207       Если (const FDataflowOutput* PinOutput = DataflowNode->FindOutput(Pin->PinName))
209         Объявляет — const TArray<FDataflowInput*> Inputs = NodeParameters.DefaultNodeObject->GetInputs();
210         Перебор — for (const FDataflowInput* Input : Inputs)
212           Если (Input && DataflowGraph->CanConnect(*PinOutput, *Input))
214             Возвращает true
219     Иначе
219       Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
221         Если (const FDataflowInput* PinInput = DataflowNode->FindInput(Pin->PinName))
223           Объявляет — const TArray<FDataflowOutput*> Outputs = NodeParameters.DefaultNodeObject->GetOutputs();
224           Перебор — for (const FDataflowOutput* Output : Outputs)
226             Если (Output && DataflowGraph->CanConnect(*Output, *PinInput))
228               Возвращает true
235 Возвращает false
```

<a id="sym-132287"></a>

## UDataflowSchema::GetEditedAssetType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 238 · function

```
FName UDataflowSchema::GetEditedAssetType()
```

AST · строки 238–255

```
240 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = SDataflowGraphEditor::GetLastActionMenuGraphEditor().Pin())
242   Если (TSharedPtr<UE::Dataflow::FContext> DataflowContext = GraphEditor->GetDataflowContext())
244     Если (const UE::Dataflow::FEngineContext* EngineContext = DataflowContext->AsType<UE::Dataflow::FEngineContext>())
246       Объявляет — const FName AssetType = EngineContext->Owner.GetClass()->GetFName();
247       Если (AssetType != UDataflow::StaticClass()->GetFName())
249         Возвращает AssetType
254 Возвращает NAME_None
```

<a id="sym-132288"></a>

## UDataflowSchema::IsCategorySupported

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 257 · function

```
bool UDataflowSchema::IsCategorySupported(FName NodeCategory,FName AssetType)
```

AST · строки 257–280

```
259 Объявляет — bool bFilteringByAssettypeEnable = true;
260 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = SDataflowGraphEditor::GetLastActionMenuGraphEditor().Pin())
262   Обновляет bFilteringByAssettypeEnable операцией &= с GraphEditor->GetFilterActionMenyByAssetType()
264 Если (!bFilteringByAssettypeEnable)
266   Возвращает true
268 Если (AssetType.IsNone())
270   Возвращает true
272 Объявляет — FString NodeCategoryStr = NodeCategory.ToString();
273 Объявляет — int32 SeparatorPos = NodeCategoryStr.Find("|");
274 Если (SeparatorPos != INDEX_NONE)
276   Вызывает NodeCategoryStr.LeftInline(SeparatorPos, EAllowShrinking::No)
277   Возвращает UE::Dataflow::FCategoryRegistry::Get().IsCategoryForAssetType(FName(NodeCategoryStr), AssetType)
279 Возвращает UE::Dataflow::FCategoryRegistry::Get().IsCategoryForAssetType(NodeCategory, AssetType)
```

<a id="sym-132289"></a>

## UDataflowSchema::GetGraphContextActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 282 · function

```
void UDataflowSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 282–340

```
284 Объявляет — const FName AssetType = UDataflowSchema::GetEditedAssetType();
286 Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(const_cast<UEdGraph*>(ContextMenuBuilder.CurrentGraph)))
288   Объявляет — const bool bDisplayVariable = (ContextMenuBuilder.FromPin == nullptr || ContextMenuBuilder.FromPin->Direction == EEdGraphPinDirection::EGPD_Input);
289   Если (bDisplayVariable)
292     Объявляет — const FText VariablesCategory = LOCTEXT("DataflowContextActionVariablesCategory", "Variables");
293     Если (const UPropertyBag* PropertyBag = DataflowAsset->Variables.GetPropertyBagStruct())
295       Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyBag->GetPropertyDescs())
298         Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowVariable> VariableAction = MakeShareable(new FEdGraphSchemaAction_DataflowVariable(DataflowAsset, PropertyDesc));
300         Если (VariableAction)
302           Вызывает VariableAction->CosmeticUpdateRootCategory(VariablesCategory)
303           Вызывает ContextMenuBuilder.AddAction(VariableAction)
309   Объявляет — const FText SubGraphsCategory = LOCTEXT("DataflowContextActionSubGraphsCategory", "SubGraphs");
310   Перебор — for (UDataflowSubGraph* SubGraph : DataflowAsset->GetSubGraphs())
313     Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowSubGraph> SubGraphAction = MakeShareable(new FEdGraphSchemaAction_DataflowSubGraph(DataflowAsset, SubGraph->GetSubGraphGuid()));
315     Если (SubGraphAction)
317       Вызывает SubGraphAction->CosmeticUpdateRootCategory(SubGraphsCategory)
318       Вызывает ContextMenuBuilder.AddAction(SubGraphAction)
322 Если (UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance())
324   Перебор — for (UE::Dataflow::FFactoryParameters NodeParameters : Factory->RegisteredParameters())
326     Если (UDataflowSchema::IsCategorySupported(NodeParameters.Category, AssetType))
329       Если (UDataflowSchema::CanPinBeConnectedToNode(ContextMenuBuilder.FromPin, NodeParameters))
331         Если (TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> Action = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(ContextMenuBuilder.CurrentGraph, NodeParameters.TypeName, NodeParameters.DisplayName))
334           Вызывает ContextMenuBuilder.AddAction(Action)
```

<a id="sym-132290"></a>

## HasLoopIfConnected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 342 · function

```
bool HasLoopIfConnected(const UEdGraphNode * FromNode,const UEdGraphNode * ToNode)
```

AST · строки 342–390

```
344 Если (ToNode == FromNode)
346   Возвращает true
350 Объявляет — TArray<const UEdGraphNode*> NodesToProcess;
351 Вызывает NodesToProcess.Push(FromNode)
354 Объявляет — TSet<const UEdGraphNode*> VisitedNodes;
356 Цикл с условием — while (NodesToProcess.Num() > 0)
358   Объявляет — const UEdGraphNode* NodeToProcess = NodesToProcess.Pop();
359   Если (!VisitedNodes.Contains(NodeToProcess))
361     Вызывает VisitedNodes.Add(NodeToProcess)
363     Объявляет — int32 NumConnectedInputPins = 0;
364     Перебор — for (UEdGraphPin* Pin : NodeToProcess->GetAllPins())
366       Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
368         Если (Pin->HasAnyConnections())
370           Операция — NumConnectedInputPins++
371           Если (ensure(Pin->LinkedTo.Num() == 1))
373             Если (const UEdGraphNode* OwningNode = Pin->LinkedTo[0]->GetOwningNode())
375               Если (OwningNode == ToNode)
377                 Возвращает true
379               Вызывает NodesToProcess.Push(OwningNode)
389 Возвращает false
```

<a id="sym-132291"></a>

## UDataflowSchema::GetDataflowGraphFromPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 392 · function

```
TSharedPtr<UE::Dataflow::FGraph> UDataflowSchema::GetDataflowGraphFromPin(const UEdGraphPin & Pin)
```

Возвращает результат UDataflowEdNode::GetDataflowGraphFromPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает UDataflowEdNode::GetDataflowGraphFromPin(Pin)
```

<a id="sym-132292"></a>

## UDataflowSchema::GetDataflowNodeFromPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 397 · function

```
TSharedPtr<const FDataflowNode> UDataflowSchema::GetDataflowNodeFromPin(const UEdGraphPin & Pin)
```

Возвращает результат UDataflowEdNode::GetDataflowNodeFromPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает UDataflowEdNode::GetDataflowNodeFromPin(Pin)
```

<a id="sym-132293"></a>

## UDataflowSchema::GetDataflowInputFromPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 402 · function

```
const FDataflowInput * UDataflowSchema::GetDataflowInputFromPin(const UEdGraphPin & Pin)
```

Возвращает результат UDataflowEdNode::GetDataflowInputFromPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает UDataflowEdNode::GetDataflowInputFromPin(Pin)
```

<a id="sym-132294"></a>

## UDataflowSchema::GetDataflowOutputFromPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 407 · function

```
const FDataflowOutput * UDataflowSchema::GetDataflowOutputFromPin(const UEdGraphPin & Pin)
```

Возвращает результат UDataflowEdNode::GetDataflowOutputFromPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает UDataflowEdNode::GetDataflowOutputFromPin(Pin)
```

<a id="sym-132295"></a>

## UDataflowSchema::CanConnectPins

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 412 · function

```
bool UDataflowSchema::CanConnectPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

Возвращает результат UDataflowEdNode::CanConnectPins с аргументами OutputPin, InputPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает UDataflowEdNode::CanConnectPins(OutputPin, InputPin)
```

<a id="sym-132296"></a>

## UDataflowSchema::CanConvertPins

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 417 · function

```
bool UDataflowSchema::CanConvertPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

Возвращает результат UDataflowEdNode::CanConvertPins с аргументами OutputPin, InputPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает UDataflowEdNode::CanConvertPins(OutputPin, InputPin)
```

<a id="sym-132297"></a>

## UDataflowSchema::CanCreateConnection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 422 · function

```
const FPinConnectionResponse UDataflowSchema::CanCreateConnection(const UEdGraphPin * InPinA,const UEdGraphPin * InPinB) const
```

AST · строки 422–482

```
424 Объявляет — bool bSwapped = false;
425 Объявляет — const UEdGraphPin* PinA = InPinA;
426 Объявляет — const UEdGraphPin* PinB = InPinB;
427 Если (PinA->Direction == EEdGraphPinDirection::EGPD_Input && PinB->Direction == EEdGraphPinDirection::EGPD_Output)
430   Записывает в bSwapped значение true
431   Записывает в PinA значение InPinB
431   Записывает в PinB значение InPinA
434 Если (PinA->Direction == EEdGraphPinDirection::EGPD_Output)
436   Если (PinB->Direction == EEdGraphPinDirection::EGPD_Input)
439     Объявляет — UDataflowEdNode* EdNodeA = Cast<UDataflowEdNode>(PinA->GetOwningNode());
440     Объявляет — UDataflowEdNode* EdNodeB = Cast<UDataflowEdNode>(PinB->GetOwningNode());
442     Если (EdNodeA && EdNodeB && (EdNodeA != EdNodeB))
444       Если (HasLoopIfConnected(EdNodeA, EdNodeB))
446         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinError_Loop", "Graph Cycle"))
449       Объявляет — const bool bCompatibleTypes = CanConnectPins(*PinA, *PinB);
450       Объявляет — const bool bCanConvert = CanConvertPins(*PinA, *PinB);
452       Если (bCanConvert && !bCompatibleTypes)
454         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, LOCTEXT("PinConnectWithConversion", "Connect input to output using a conversion node."))
456       Если (bCompatibleTypes)
458         Если (PinB->LinkedTo.Num())
460           Возвращает (bSwapped) ? FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("PinSteal", "Disconnect existing input and connect new input.")) : FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("PinSteal", "Disconnect existing input and connect new input."))
465         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, LOCTEXT("PinConnect", "Connect input to output."))
467       Иначе
469         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinError_Type mismatch", "Type Mismatch"))
474 Объявляет — TArray<FText> NoConnectionResponse = { LOCTEXT("PinErrorSameNode_Nope", "Nope"), LOCTEXT("PinErrorSameNode_Sorry", "Sorry :("), LOCTEXT("PinErrorSameNode_NotGonnaWork", "Not gonna work."), LOCTEXT("PinErrorSameNode_StillNo", "Still no!"), LOCTEXT("PinErrorSameNode_TryAgain", "Try again?"), };
481 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, NoConnectionResponse[FMath::RandRange(0, NoConnectionResponse.Num()-1)])
```

<a id="sym-132298"></a>

## UDataflowSchema::CreateAutomaticConversionNodeAndConnections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 484 · function

```
bool UDataflowSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

AST · строки 484–567

```
486 Если (!InSourcePin || !InTargetPin)
488   Возвращает false
491 Объявляет — UEdGraphPin* FromPin = InSourcePin;
492 Объявляет — UEdGraphPin* ToPin = InTargetPin;
493 Если (FromPin->Direction == EEdGraphPinDirection::EGPD_Input)
495   Вызывает Swap(FromPin, ToPin)
497 Если (FromPin->Direction != EEdGraphPinDirection::EGPD_Output && ToPin->Direction != EEdGraphPinDirection::EGPD_Input)
499   Возвращает false
502 Объявляет — UDataflowEdNode* const SourceEdNode = Cast<UDataflowEdNode>(FromPin->GetOwningNode());
503 Объявляет — UDataflowEdNode* const TargetEdNode = Cast<UDataflowEdNode>(ToPin->GetOwningNode());
505 Если (!SourceEdNode || !TargetEdNode)
507   Возвращает false
510 Объявляет — const FDataflowOutput* Output = GetDataflowOutputFromPin(*FromPin);
511 Объявляет — const FDataflowInput* Input = GetDataflowInputFromPin(*ToPin);
512 Если (!Output || !Input)
514   Возвращает false
517 Объявляет — const FName AutoConvertNodeName = UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic(Output->GetType(), Input->GetType());
518 Если (AutoConvertNodeName == NAME_None)
520   Возвращает false
523 Объявляет — UEdGraph* EdGraph = SourceEdNode->GetGraph();
526 Объявляет — TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> NewAutoConvertNodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(EdGraph, AutoConvertNodeName);
528 Если (NewAutoConvertNodeAction)
530   Объявляет — const FVector2f AutoConvertNodeLocation = (SourceEdNode->GetPosition() + TargetEdNode->GetPosition()) * 0.5f;
531   Если (UEdGraphNode* AutoConvertEdNode = NewAutoConvertNodeAction->PerformAction(EdGraph, nullptr, AutoConvertNodeLocation, false))
533     Объявляет — UEdGraphPin* InputPin = nullptr;
534     Объявляет — UEdGraphPin* OutputPin = nullptr;
535     Перебор — for (UEdGraphPin* Pin : AutoConvertEdNode->GetAllPins())
537       Если (InputPin == nullptr && Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Input)
539         Если (CanConnectPins(*FromPin, *Pin))
541           Записывает в InputPin значение Pin
544       Если (OutputPin == nullptr && Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Output)
546         Если (CanConnectPins(*Pin, *ToPin))
548           Записывает в OutputPin значение Pin
551       Если (InputPin && OutputPin)
553         Выходит из ближайшего цикла или switch — break;
556     Если (InputPin && OutputPin)
558       Вызывает ToPin->BreakAllPinLinks(true)
559       Вызывает EdGraph->GetSchema()->TryCreateConnection(FromPin, InputPin)
560       Вызывает EdGraph->GetSchema()->TryCreateConnection(OutputPin, ToPin)
561       Возвращает true
566 Возвращает false
```

<a id="sym-132299"></a>

## UDataflowSchema::GetDirectionFromPinDirection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 569 · function

```
UE::Dataflow::FPin::EDirection UDataflowSchema::GetDirectionFromPinDirection(EEdGraphPinDirection InPinDirection)
```

AST · строки 569–580

```
571 Выбор ветви — switch (InPinDirection)
573   Ветка EEdGraphPinDirection::EGPD_Input
574     Возвращает UE::Dataflow::FPin::EDirection::INPUT
575   Ветка EEdGraphPinDirection::EGPD_Output
576     Возвращает UE::Dataflow::FPin::EDirection::OUTPUT
577   Ветка default
578     Возвращает UE::Dataflow::FPin::EDirection::NONE
```

<a id="sym-132300"></a>

## UDataflowSchema::GetAssetsGraphHoverMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 582 · function

```
void UDataflowSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 582–622

```
584 Операция — using FDataflowNodeFactory = UE::Dataflow::FNodeFactory;
586 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(HoverGraph);
588 Вызывает OutTooltipText.Reset()
589 Записывает в OutOkIcon значение false
591 Перебор — for (const FAssetData& AssetData : Assets)
593   Если (UObject* AssetObject = AssetData.GetAsset())
595     Объявляет — const FName GetterNodeType = FDataflowNodeFactory::GetInstance()->GetGetterNodeFromAssetClass(*AssetObject->GetClass());
596     Если (!GetterNodeType.IsNone())
598       Если (AssetReferenceFilter)
600         Объявляет — FText FailureReason;
601         Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
603           Если (OutTooltipText.IsEmpty())
605             Записывает в OutTooltipText значение FailureReason.ToString()
607           Переходит к следующей итерации — continue;
611       Записывает в OutTooltipText значение LOCTEXT("DataflowSchema_DropAssetOnGraphSupported", "Place as a getter node here.").ToString()
612       Записывает в OutOkIcon значение true
613       Завершает вызов без значения
618 Если (OutTooltipText.IsEmpty())
620   Записывает в OutTooltipText значение LOCTEXT("DataflowSchema_NoDropAssetOnGraphSupported", "No supported node found").ToString()
```

<a id="sym-132301"></a>

## UDataflowSchema::DroppedAssetsOnGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 624 · function

```
void UDataflowSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 624–655

```
626 Операция — using FDataflowNodeFactory = UE::Dataflow::FNodeFactory;
628 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(Graph);
629 Объявляет — const FVector2f NodeOffset{ 0.0f,100.0f };
630 Объявляет — FVector2f NodePosition = GraphPosition;
632 Перебор — for (const FAssetData& AssetData: Assets)
634   Если (UObject* AssetObject = AssetData.GetAsset())
636     Объявляет — const FName GetterNodeType = FDataflowNodeFactory::GetInstance()->GetGetterNodeFromAssetClass(*AssetObject->GetClass());
637     Если (!GetterNodeType.IsNone())
639       Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
641         Переходит к следующей итерации — continue;
644       Если (UDataflowEdNode* DataflowEdNode = UE::Dataflow::FEditAssetUtils::AddNewNode(Graph, FDeprecateSlateVector2D(NodePosition), AssetObject->GetFName(), GetterNodeType, nullptr))
646         Обновляет NodePosition операцией += с NodeOffset
647         Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
649           Вызывает DataflowNode->SetAssetProperty(AssetObject)
```

<a id="sym-132302"></a>

## UDataflowSchema::GetAssetsNodeHoverMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 657 · function

```
void UDataflowSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 657–697

```
659 Вызывает OutTooltipText.Reset()
660 Записывает в OutOkIcon значение false
662 Если (TSharedPtr<const FDataflowNode> DataflowNode = UDataflowEdNode::GetDataflowNodeFromEdNode(HoverNode))
664   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(HoverNode->GetGraph());
665   Объявляет — bool bNeedInvalidation = false;
666   Перебор — for (const FAssetData& AssetData : Assets)
668     Если (UObject* AssetObject = AssetData.GetAsset())
670       Если (DataflowNode->SupportsAssetProperty(AssetObject))
672         Если (AssetReferenceFilter)
674           Объявляет — FText FailureReason;
675           Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
677             Если (OutTooltipText.IsEmpty())
679               Записывает в OutTooltipText значение FailureReason.ToString()
681             Переходит к следующей итерации — continue;
685         Записывает в OutTooltipText значение LOCTEXT("DataflowSchema_DropAssetOnNodeSupported", "Set asset property on this node.").ToString()
686         Записывает в OutOkIcon значение true
687         Завершает вызов без значения
693 Если (OutTooltipText.IsEmpty())
695   Записывает в OutTooltipText значение LOCTEXT("DataflowSchema_NoDropAssetOnNodeSupported", "Asset type unsupported by this node").ToString()
```

<a id="sym-132303"></a>

## UDataflowSchema::DroppedAssetsOnNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 699 · function

```
void UDataflowSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 699–727

```
701 Если (TSharedPtr<FDataflowNode> DataflowNode = UDataflowEdNode::GetDataflowNodeFromEdNode(Node))
703   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(Node->GetGraph());
704   Объявляет — bool bNeedInvalidation = false;
705   Перебор — for (const FAssetData& AssetData : Assets)
707     Если (UObject* AssetObject = AssetData.GetAsset())
709       Если (DataflowNode->SupportsAssetProperty(AssetObject))
711         Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
713           Переходит к следующей итерации — continue;
716         Вызывает DataflowNode->SetAssetProperty(AssetObject)
717         Записывает в bNeedInvalidation значение true
718         Выходит из ближайшего цикла или switch — break;
722   Если (bNeedInvalidation)
724     Вызывает DataflowNode->Invalidate()
```

<a id="sym-132304"></a>

## UDataflowSchema::SupportsDropPinOnNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 729 · function

```
bool UDataflowSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutMessage) const
```

AST · строки 729–742

```
731 Если (TSharedPtr<FDataflowNode> TargetDataflowNode = UDataflowEdNode::GetDataflowNodeFromEdNode(InTargetNode))
733   Объявляет — const UE::Dataflow::FPin::EDirection SourceDirection = GetDirectionFromPinDirection(InSourcePinDirection);
734   Если (TargetDataflowNode->SupportsDropConnectionOnNode(InSourcePinType.PinCategory, SourceDirection))
736     Записывает в OutMessage значение LOCTEXT("DataflowSchema_DropPinOnNodeSupported", "Add pin to this node")
737     Возвращает true
740 Записывает в OutMessage значение LOCTEXT("DataflowSchema_NoDropPinOnNodeSupport", "This node does not support this pin type")
741 Возвращает false
```

<a id="sym-132305"></a>

## UDataflowSchema::DropPinOnNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 744 · function

```
UEdGraphPin * UDataflowSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

AST · строки 744–763

```
746 Объявляет — UEdGraphPin* ResultPin = nullptr;
748 Если (TSharedPtr<FDataflowNode> TargetDataflowNode = UDataflowEdNode::GetDataflowNodeFromEdNode(InTargetNode))
750   Если (const FDataflowConnection* SourceConnection = UDataflowEdNode::GetConnectionFromPin(PinBeingDropped))
752     Если (const FDataflowConnection* NewConnection = TargetDataflowNode->OnDropConnectionOnNode(*SourceConnection))
754       Если (UDataflowEdNode* TargetDataflowEdNode = Cast<UDataflowEdNode>(InTargetNode))
756         Вызывает TargetDataflowEdNode->UpdatePinsFromDataflowNode()
757         Записывает в ResultPin значение TargetDataflowEdNode->FindPin(NewConnection->GetName())
762 Возвращает ResultPin
```

<a id="sym-132306"></a>

## UDataflowSchema::GetPinTypeColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 765 · function

```
FLinearColor UDataflowSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

Возвращает результат GetTypeColor с аргументами PinType.PinCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает GetTypeColor(PinType.PinCategory)
```

<a id="sym-132307"></a>

## UDataflowSchema::GetTypeColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 770 · function

```
FLinearColor UDataflowSchema::GetTypeColor(const FName & Type)
```

AST · строки 770–781

```
772 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
773 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
775 Если (::UE::Dataflow::FPinSettingsRegistry::Get().IsPinTypeRegistered(Type))
777   Возвращает ::UE::Dataflow::FPinSettingsRegistry::Get().GetPinColor(Type)
780 Возвращает Settings->DefaultPinTypeColor
```

<a id="sym-132308"></a>

## UDataflowSchema::GetPinTypeWireThickness

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 783 · function

```
float UDataflowSchema::GetPinTypeWireThickness(const FName & Type) const
```

AST · строки 783–794

```
785 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
786 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
788 Если (::UE::Dataflow::FPinSettingsRegistry::Get().IsPinTypeRegistered(Type))
790   Возвращает ::UE::Dataflow::FPinSettingsRegistry::Get().GetPinWireThickness(Type)
793 Возвращает CDefaultWireThickness
```

<a id="sym-132309"></a>

## CreateAndConnectNewReRouteNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 796 · function

```
void CreateAndConnectNewReRouteNode(UEdGraphPin * FromPin,UEdGraphPin * ToPin,const UE::Slate::FDeprecateVector2DParameter & GraphPosition)
```

AST · строки 796–819

```
798 Объявляет — const UEdGraphNode* FromNode = FromPin->GetOwningNode();
799 Объявляет — UEdGraph* EdGraph = FromNode->GetGraph();
802 Объявляет — TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> NewNodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(EdGraph, FDataflowReRouteNode::StaticType());
804 Если (NewNodeAction)
806   Объявляет — UEdGraphNode* NewEdNode = NewNodeAction->PerformAction(EdGraph, nullptr, GraphPosition, false);
807   Если (NewEdNode)
809     Объявляет — const FName PinName = "Value";
810     Объявляет — UEdGraphPin* InputPin = NewEdNode->FindPin(PinName, EGPD_Input);
811     Объявляет — UEdGraphPin* OutputPin = NewEdNode->FindPin(PinName, EGPD_Output);
812     Если (InputPin && OutputPin)
814       Вызывает EdGraph->GetSchema()->TryCreateConnection(FromPin, InputPin)
815       Вызывает EdGraph->GetSchema()->TryCreateConnection(OutputPin, ToPin)
```

<a id="sym-132310"></a>

## UDataflowSchema::OnPinConnectionDoubleCicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 822 · function

```
void UDataflowSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST · строки 822–825

```
824 Вызывает CreateAndConnectNewReRouteNode(PinA, PinB, FDeprecateSlateVector2D(GraphPosition))
```

<a id="sym-132311"></a>

## UDataflowSchema::BreakPinLinks

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 827 · function

```
void UDataflowSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 827–831

```
829 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakPinLinks", "Break Pin Links"));
830 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
```

<a id="sym-132312"></a>

## UDataflowSchema::TryCreateConnection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 833 · function

```
bool UDataflowSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 833–854

```
835 Вызывает check(PinA && PinB)
836 Объявляет — UDataflowEdNode* const DataflowEdNodeA = CastChecked<UDataflowEdNode>(PinA->GetOwningNodeUnchecked());
837 Объявляет — UDataflowEdNode* const DataflowEdNodeB = CastChecked<UDataflowEdNode>(PinB->GetOwningNodeUnchecked());
838 Если (ensure(DataflowEdNodeA->IsBound() && DataflowEdNodeB->IsBound()))
840   Объявляет — const TSharedPtr<FDataflowNode> DataflowNodeA = DataflowEdNodeA->GetDataflowNode();
841   Объявляет — const TSharedPtr<FDataflowNode> DataflowNodeB = DataflowEdNodeB->GetDataflowNode();
842   Если (ensure(DataflowNodeA && DataflowNodeB))
845     Вызывает DataflowNodeA->PauseInvalidations()
846     Вызывает DataflowNodeB->PauseInvalidations()
847     Объявляет — const bool bModified = Super::TryCreateConnection(PinA, PinB);
848     Вызывает DataflowNodeA->ResumeInvalidations()
849     Вызывает DataflowNodeB->ResumeInvalidations()
850     Возвращает bModified
853 Возвращает Super::TryCreateConnection(PinA, PinB)
```

<a id="sym-132313"></a>

## UDataflowSchema::GetPinColorOverride

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 856 · function

```
TOptional<FLinearColor> UDataflowSchema::GetPinColorOverride(TSharedPtr<FDataflowNode> DataflowNode,UEdGraphPin * Pin) const
```

AST · строки 856–879

```
858 Объявляет — TOptional<FLinearColor> OutColor;
860 Если (DataflowNode)
862   Если (const UScriptStruct* ScriptStruct = DataflowNode->TypedScriptStruct())
864     Объявляет — FProperty* PinProperty = ScriptStruct->FindPropertyByName(Pin->GetFName());
865     Если (PinProperty && PinProperty->HasMetaData("PinColor"))
867       Объявляет — FLinearColor WireColor;
869       Объявляет — const FString& ColorString = PinProperty->GetMetaData("PinColor");
870       Если (WireColor.InitFromString(ColorString))
872         Записывает в OutColor значение WireColor
878 Возвращает OutColor
```

<a id="sym-132314"></a>

## UDataflowSchema::CreateConnectionDrawingPolicy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 881 · function

```
FConnectionDrawingPolicy * UDataflowSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 881–884

```
883 Возвращает new FDataflowConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-132315"></a>

## UDataflowSchema::IsCacheVisualizationOutOfDate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 887 · function

```
bool UDataflowSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

Результат определяет оператор != для левого операнда CurrentCacheRefreshID и правого операнда InVisualizationCacheID.

AST · строки 887–890

```
889 Возвращает CurrentCacheRefreshID != InVisualizationCacheID
```

<a id="sym-132316"></a>

## UDataflowSchema::GetCurrentVisualizationCacheID

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 892 · function

```
int32 UDataflowSchema::GetCurrentVisualizationCacheID() const
```

AST · строки 892–895

```
894 Возвращает CurrentCacheRefreshID
```

<a id="sym-132317"></a>

## UDataflowSchema::ForceVisualizationCacheClear

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 897 · function

```
void UDataflowSchema::ForceVisualizationCacheClear() const
```

AST · строки 897–900

```
899 Операция — ++CurrentCacheRefreshID
```

<a id="sym-132318"></a>

## FDataflowConnectionDrawingPolicy::FDataflowConnectionDrawingPolicy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 904 · function

```
FDataflowConnectionDrawingPolicy::FDataflowConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph)
```

AST · строки 904–910

```
905 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements) , Schema((UDataflowSchema*)(InGraph->GetSchema()))
908 Записывает в ArrowImage значение nullptr
909 Записывает в ArrowRadius значение FVector2D::ZeroVector
```

<a id="sym-132319"></a>

## FDataflowConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 912 · function

```
void FDataflowConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 912–952

```
914 Вызывает FConnectionDrawingPolicy::DetermineWiringStyle(OutputPin, InputPin, Params)
915 Если (HoveredPins.Contains(InputPin) && HoveredPins.Contains(OutputPin))
917   Записывает в Params.WireThickness значение Params.WireThickness * 5
920 Объявляет — const UDataflowSchema* DataflowSchema = GetSchema();
921 Если (DataflowSchema && OutputPin)
923   Записывает в Params.WireColor значение DataflowSchema->GetPinTypeColor(OutputPin->PinType)
926   Объявляет — UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(OutputPin->GetOwningNode());
927   Если (EdNode)
929     Объявляет — TSharedPtr<FDataflowNode> DataflowNode = EdNode->GetDataflowNode();
930     Если (DataflowNode)
932       Объявляет — TOptional<FLinearColor> OverrideColor = DataflowSchema->GetPinColorOverride(DataflowNode, OutputPin);
933       Если (OverrideColor.IsSet())
935         Записывает в Params.WireColor значение OverrideColor.GetValue()
940   Объявляет — float WireThickness = DataflowSchema->GetPinTypeWireThickness(OutputPin->PinType.PinCategory);
941   Записывает в WireThickness значение WireThickness < CDefaultWireThickness ? CDefaultWireThickness : WireThickness
942   Записывает в Params.WireThickness значение WireThickness
945 Если (OutputPin && InputPin)
947   Если (OutputPin->bOrphanedPin || InputPin->bOrphanedPin)
949     Записывает в Params.WireColor значение FLinearColor::Red
```

<a id="sym-132320"></a>

## FDataflowConnectionDrawingPolicy::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSchema.cpp, строка 954 · function

```
void FDataflowConnectionDrawingPolicy::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Schema. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает Collector.AddReferencedObject(Schema)
```

<a id="sym-132321"></a>

## FDataflowSelectionView::FDataflowSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.cpp, строка 18 · function

```
FDataflowSelectionView::FDataflowSelectionView(TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 18–22

```
19 Инициализирует — : FDataflowNodeView(InContent)
20 Пустое тело функции.
```

<a id="sym-132322"></a>

## FDataflowSelectionView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.cpp, строка 24 · function

```
void FDataflowSelectionView::SetSupportedOutputTypes()
```

AST · строки 24–31

```
26 Вызывает GetSupportedOutputTypes().Empty()
28 Вызывает GetSupportedOutputTypes().Add("FDataflowTransformSelection")
29 Вызывает GetSupportedOutputTypes().Add("FDataflowVertexSelection")
30 Вызывает GetSupportedOutputTypes().Add("FDataflowFaceSelection")
```

<a id="sym-132323"></a>

## FDataflowSelectionView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.cpp, строка 33 · function

```
void FDataflowSelectionView::UpdateViewData()
```

AST · строки 33–92

```
35 Если (SelectionView)
37   Вызывает SelectionView->GetSelectionTable()->GetSelectionInfoMap().Empty()
39   Если (GetSelectedNode())
41     Если (GetSelectedNode()->IsBound())
43       Если (TSharedPtr<FDataflowNode> DataflowNode = GetSelectedNode()->DataflowGraph->FindBaseNode(GetSelectedNode()->DataflowNodeGuid))
45         Если (const TObjectPtr<UDataflowBaseContent> Content = GetEditorContent())
47           Если (TSharedPtr<UE::Dataflow::FEngineContext> Context = Content->GetDataflowContext())
49             Объявляет — TArray<FDataflowOutput*> Outputs = DataflowNode->GetOutputs();
51             Перебор — for (FDataflowOutput* Output : Outputs)
53               Объявляет — FName Name = Output->GetName();
54               Объявляет — FName Type = Output->GetType();
56               Если (Output->GetType() == "FDataflowTransformSelection")
58                 Объявляет — const FDataflowTransformSelection DefaultTransformSelection;
59                 Объявляет — const FDataflowTransformSelection& Value = Output->ReadValue(*Context, DefaultTransformSelection);
61                 Вызывает SelectionView->GetSelectionTable()->GetSelectionInfoMap().Add(Name.ToString(), { Type.ToString(), TBitArray<>(Value.GetBitArray()) })
63               Иначе
63                 Если (Output->GetType() == "FDataflowVertexSelection")
65                   Объявляет — const FDataflowVertexSelection DefaultVertexSelection;
66                   Объявляет — const FDataflowVertexSelection& Value = Output->ReadValue(*Context, DefaultVertexSelection);
68                   Вызывает SelectionView->GetSelectionTable()->GetSelectionInfoMap().Add(Name.ToString(), { Type.ToString(), TBitArray<>(Value.GetBitArray()) })
70                 Иначе
70                   Если (Output->GetType() == "FDataflowFaceSelection")
72                     Объявляет — const FDataflowFaceSelection DefaultFaceSelection;
73                     Объявляет — const FDataflowFaceSelection& Value = Output->ReadValue(*Context, DefaultFaceSelection);
75                     Вызывает SelectionView->GetSelectionTable()->GetSelectionInfoMap().Add(Name.ToString(), { Type.ToString(), TBitArray<>(Value.GetBitArray()) })
83     Вызывает SelectionView->SetData(GetSelectedNode()->GetName())
85   Иначе
87     Вызывает SelectionView->SetData(FString())
90   Вызывает SelectionView->RefreshWidget()
```

<a id="sym-132324"></a>

## FDataflowSelectionView::SetSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.cpp, строка 95 · function

```
void FDataflowSelectionView::SetSelectionView(TSharedPtr<SSelectionViewWidget> & InSelectionView)
```

AST · строки 95–106

```
97 Вызывает ensure(!SelectionView)
99 Записывает в SelectionView значение InSelectionView
101 Если (SelectionView)
103   Записывает в OnPinnedDownChangedDelegateHandle значение SelectionView->GetOnPinnedDownChangedDelegate().AddRaw(this, &FDataflowSelectionView::OnPinnedDownChanged)
104   Записывает в OnRefreshLockedChangedDelegateHandle значение SelectionView->GetOnRefreshLockedChangedDelegate().AddRaw(this, &FDataflowSelectionView::OnRefreshLockedChanged)
```

<a id="sym-132325"></a>

## FDataflowSelectionView::~FDataflowSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.cpp, строка 109 · function

```
FDataflowSelectionView::~FDataflowSelectionView()
```

AST · строки 109–115

```
111 Если (SelectionView)
113   Вызывает SelectionView->GetOnPinnedDownChangedDelegate().Remove(OnPinnedDownChangedDelegateHandle)
```

<a id="sym-132326"></a>

## FDataflowSelectionView::FDataflowSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 20 · prototype

```
FDataflowSelectionView::FDataflowSelectionView(TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132321)

<a id="sym-132327"></a>

## FDataflowSelectionView::~FDataflowSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 21 · prototype

```
FDataflowSelectionView::~FDataflowSelectionView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132325)

<a id="sym-132328"></a>

## FDataflowSelectionView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 23 · prototype

```
void FDataflowSelectionView::SetSupportedOutputTypes()
```

[Разбор связанной реализации](symbols-0133.md#sym-132322)

<a id="sym-132329"></a>

## FDataflowSelectionView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 24 · prototype

```
void FDataflowSelectionView::UpdateViewData()
```

[Разбор связанной реализации](symbols-0133.md#sym-132323)

<a id="sym-132330"></a>

## FDataflowSelectionView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 25 · function

```
void FDataflowSelectionView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-132331"></a>

## FDataflowSelectionView::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 26 · function

```
void FDataflowSelectionView::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-132332"></a>

## FDataflowSelectionView::SetSelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSelectionView.h, строка 28 · prototype

```
void FDataflowSelectionView::SetSelectionView(TSharedPtr<SSelectionViewWidget> & InSelectionView)
```

[Разбор связанной реализации](symbols-0133.md#sym-132324)

<a id="sym-132333"></a>

## UE::Dataflow::ShouldResetWorld

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 25 · function

```
bool UE::Dataflow::ShouldResetWorld(const TObjectPtr<UDataflow> & SimulationGraph,const TObjectPtr<UWorld> & SimulationWorld,UE::Dataflow::FTimestamp & LastTimeStamp)
```

AST · строки 25–41

```
27 Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = SimulationGraph->GetDataflow())
29   Объявляет — UE::Dataflow::FTimestamp MaxTimeStamp = UE::Dataflow::FTimestamp::Invalid;
30   Перебор — for(const TSharedPtr<FDataflowNode>& TerminalNode : DataflowGraph->GetFilteredNodes(FDataflowTerminalNode::StaticType()))
32     Записывает в MaxTimeStamp.Value значение FMath::Max(MaxTimeStamp.Value, TerminalNode->GetTimestamp().Value)
34   Если (MaxTimeStamp.Value > LastTimeStamp.Value)
36     Записывает в LastTimeStamp значение MaxTimeStamp.Value
37     Возвращает true
40 Возвращает false
```

<a id="sym-132334"></a>

## UE::Dataflow::SpawnSimulatedActor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 43 · function

```
TObjectPtr<AActor> UE::Dataflow::SpawnSimulatedActor(const TSubclassOf<AActor> & ActorClass,const TObjectPtr<AChaosCacheManager> & CacheManager,const TObjectPtr<UChaosCacheCollection> & CacheCollection,const bool bIsRecording,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & ActorTransform,const FInstancedPropertyBag & BlueprintVariables)
```

AST · строки 43–122

```
48 Если (CacheManager)
50   Объявляет — const FString BaseName = CacheCollection ? CacheCollection->GetName() : TEXT("CacheActor");
51   Объявляет — const uint32 CacheCollectionPathHash = CacheCollection ? GetTypeHash(CacheCollection->GetPathName()) : 0;
52   Объявляет — const uint32 TerminalAssetPathHash = (DataflowContent && DataflowContent->GetTerminalAsset()) ? GetTypeHash(DataflowContent->GetTerminalAsset()->GetPathName()) : 0;
53   Объявляет — const uint32 CacheActorHash = HashCombineFast(CacheCollectionPathHash, TerminalAssetPathHash);
54   Объявляет — const FString CacheActorName = FString::Printf(TEXT("%s_%08X"), *BaseName, CacheActorHash);
56   Объявляет — FActorSpawnParameters SpawnParameters;
57   Записывает в SpawnParameters.Name значение FName(CacheActorName)
58   Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
59   Записывает в SpawnParameters.Owner значение CacheManager.Get()
60   Записывает в SpawnParameters.bDeferConstruction значение true
62   Объявляет — TObjectPtr<AActor> PreviewActor = CacheManager->GetWorld()->SpawnActor<AActor>(ActorClass, SpawnParameters);
63   Если (PreviewActor)
66     Если (UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(PreviewActor->GetClass()))
68       Если (UBlueprint* const Blueprint = Cast<UBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy))
70         Перебор — for (FBPVariableDescription& BPVariableDescription : Blueprint->NewVariables)
72           Если (const FProperty* const BlueprintProperty = BlueprintGeneratedClass->FindPropertyByName(BPVariableDescription.VarName))
74             Объявляет — const FName VarGuidAsName(BPVariableDescription.VarGuid.ToString());
75             Если (const FPropertyBagPropertyDesc* const PropertyBagPropertyDesc = BlueprintVariables.FindPropertyDescByName(VarGuidAsName))
77               Объявляет — const FProperty* PropertyBagProperty = PropertyBagPropertyDesc->CachedProperty;
78               Если (BlueprintProperty->SameType(PropertyBagProperty))
80                 Объявляет — const uint8* const SourceMemory = BlueprintVariables.GetValue().GetMemory() + PropertyBagProperty->GetOffset_ForInternal();
81                 Объявляет — uint8* const TargetMemory = BlueprintProperty->ContainerPtrToValuePtr<uint8>(PreviewActor);
82                 Вызывает BlueprintProperty->CopyCompleteValue(TargetMemory, SourceMemory)
91     Вызывает DataflowContent->SetActorProperties(PreviewActor)
94     Вызывает PreviewActor->FinishSpawning(ActorTransform, true)
97   Записывает в CacheManager->CacheCollection значение CacheCollection
98   Записывает в CacheManager->StartMode значение EStartMode::Timed
99   Записывает в CacheManager->CacheMode значение bIsRecording ? ECacheMode::Record : ECacheMode::None
102   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
103   Объявляет — TArray<Chaos::FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<Chaos::FComponentCacheAdapter>(Chaos::FComponentCacheAdapter::FeatureName);
105   Если (PreviewActor)
107     Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
108     Вызывает PreviewActor->GetComponents(PrimComponents)
110     Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
112       Если (Chaos::FAdapterUtil::GetBestAdapterForClass(PrimComponent->GetClass(), false))
114         Объявляет — const FName ChannelName(PrimComponent->GetName());
115         Вызывает CacheManager->FindOrAddObservedComponent(PrimComponent, ChannelName, true)
119   Возвращает PreviewActor
121 Возвращает nullptr
```

<a id="sym-132335"></a>

## UE::Dataflow::SpawnSimulatedActor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 125 · function

```
TObjectPtr<AActor> UE::Dataflow::SpawnSimulatedActor(const TSubclassOf<AActor> & ActorClass,const TObjectPtr<AChaosCacheManager> & CacheManager,const TObjectPtr<UChaosCacheCollection> & CacheCollection,const bool bIsRecording,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & ActorTransform)
```

AST · строки 125–133

```
129 Возвращает SpawnSimulatedActor(ActorClass, CacheManager, CacheCollection, bIsRecording, DataflowContent, ActorTransform, FInstancedPropertyBag())
```

<a id="sym-132336"></a>

## UE::Dataflow::SetupSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 135 · function

```
bool UE::Dataflow::SetupSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const bool bSkeletalMeshVisibility)
```

AST · строки 135–191

```
137 Объявляет — bool bAnimationWasSet = false;
139 Если (PreviewActor)
141   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
142   Вызывает PreviewActor->GetComponents(PrimComponents)
144   Объявляет — TArray<IDataflowGeometryCachable*> GeometryCachables;
145   Перебор — for (UPrimitiveComponent* PrimComponent : PrimComponents)
147     Если (IDataflowGeometryCachable* SkeletalMeshComponent = Cast<IDataflowGeometryCachable>(PrimComponent))
149       Вызывает GeometryCachables.Add(SkeletalMeshComponent)
153   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
155     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
157       Вызывает SkeletalMeshComponent->SetVisibility(bSkeletalMeshVisibility)
158       Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
159       Вызывает SkeletalMeshComponent->InitAnim(true)
161       Если (UAnimSingleNodeInstance* AnimNodeInstance = SkeletalMeshComponent->GetSingleNodeInstance())
163         Перебор — for (IDataflowGeometryCachable* GeometryCachable : GeometryCachables)
165           Если (!GeometryCachable->IsSkeletalMeshAnimationCompatible(SkeletalMeshComponent))
167             Вызывает UE_LOGF(LogChaosSimulation, Warning, "Asset is not compatible with the skeletal mesh [%ls] for animation updates, check if Skeletons match", *SkeletalMeshComponent->GetSkeletalMeshAsset()->GetName())
171         Вызывает AnimNodeInstance->SetAnimationAsset(SkeletalMeshComponent->AnimationData.AnimToPlay)
172         Вызывает AnimNodeInstance->InitializeAnimation()
175         Вызывает SkeletalMeshComponent->AnimationData.PopulateFrom(AnimNodeInstance)
176         Ветка препроцессора — #if WITH_EDITOR
177           Вызывает SkeletalMeshComponent->ValidateAnimation()
181         Вызывает AnimNodeInstance->SetLooping(true)
182         Вызывает AnimNodeInstance->SetPlaying(false)
184         Записывает в bAnimationWasSet значение true
190 Возвращает bAnimationWasSet
```

<a id="sym-132337"></a>

## UE::Dataflow::FillAnimationDatas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 193 · function

```
void UE::Dataflow::FillAnimationDatas(const UAnimSequenceBase * AnimSequence,const float CurrentTime,USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 193–233

```
195 Объявляет — const USkeletalMesh* InSkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
196 Объявляет — const FAnimExtractContext ExtractionContext(FMath::Clamp(CurrentTime, 0., AnimSequence->GetPlayLength()));
198 Если (const FReferenceSkeleton* ReferenceSkeleton = &InSkeletalMesh->GetRefSkeleton())
200   Объявляет — TArray<FTransform> ComponentSpaceTransforms = SkeletalMeshComponent->GetComponentSpaceTransforms();
201   Объявляет — const int32 NumBones = ReferenceSkeleton->GetNum();
203   Объявляет — TArray<FBoneIndexType> BoneIndices;
204   Вызывает BoneIndices.SetNumUninitialized(NumBones)
205   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
207     Объявляет — int32 SkeletonBoneIndex = InSkeletalMesh->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(ReferenceSkeleton->GetBoneName(Index));
208     Записывает в BoneIndices[Index] значение StaticCast<FBoneIndexType>(SkeletonBoneIndex)
211   Объявляет — FBoneContainer BoneContainer;
212   Вызывает BoneContainer.SetUseRAWData(true)
213   Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(), *InSkeletalMesh->GetSkeleton())
215   Объявляет — FCompactPose CompactPose;
216   Вызывает CompactPose.SetBoneContainer(&BoneContainer)
218   Объявляет — FBlendedCurve BlendedCurve;
219   Вызывает BlendedCurve.InitFrom(BoneContainer)
221   Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
222   Объявляет — FAnimationPoseData AnimationPoseData(CompactPose, BlendedCurve, TempAttributes);
223   Вызывает AnimSequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
225   Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(*ReferenceSkeleton, AnimationPoseData.GetPose().GetBones(), ComponentSpaceTransforms)
226   Записывает в SkeletalMeshComponent->GetEditableComponentSpaceTransforms() значение ComponentSpaceTransforms
228   Объявляет — FBlendedHeapCurve BlendedHeapCurve;
229   Вызывает BlendedHeapCurve.CopyFrom(AnimationPoseData.GetCurve())
230   Записывает в SkeletalMeshComponent->GetEditableAnimationCurves() значение BlendedHeapCurve
231   Вызывает SkeletalMeshComponent->ApplyEditedComponentSpaceTransforms()
```

<a id="sym-132338"></a>

## UE::Dataflow::ComputeSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 235 · function

```
void UE::Dataflow::ComputeSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const float SimulationTime)
```

AST · строки 235–256

```
237 Если (PreviewActor)
239   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
240   Вызывает PreviewActor->GetComponents(PrimComponents)
242   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
244     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
246       Если (UAnimSingleNodeInstance* SingleNodeInstance = Cast<UAnimSingleNodeInstance>(SkeletalMeshComponent->GetAnimInstance()))
248         Если (const UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(SingleNodeInstance->GetAnimationAsset()))
250           Вызывает FillAnimationDatas(AnimSequence, SimulationTime, SkeletalMeshComponent)
```

<a id="sym-132339"></a>

## UE::Dataflow::UpdateSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 258 · function

```
void UE::Dataflow::UpdateSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const float SimulationTime)
```

AST · строки 258–290

```
260 Если (PreviewActor)
262   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
263   Вызывает PreviewActor->GetComponents(PrimComponents)
266   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
268     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
274       Записывает в SkeletalMeshComponent->bEnableAnimation значение true
276       Вызывает SkeletalMeshComponent->SetPosition(SimulationTime)
277       Вызывает SkeletalMeshComponent->TickAnimation(0.f, false /*bNeedsValidRootMotion*/)
278       Вызывает SkeletalMeshComponent->RefreshBoneTransforms(nullptr /*TickFunction*/)
280       Вызывает SkeletalMeshComponent->RefreshFollowerComponents()
281       Вызывает SkeletalMeshComponent->UpdateComponentToWorld()
282       Вызывает SkeletalMeshComponent->FinalizeBoneTransform()
283       Вызывает SkeletalMeshComponent->MarkRenderTransformDirty()
284       Вызывает SkeletalMeshComponent->MarkRenderDynamicDataDirty()
286       Записывает в SkeletalMeshComponent->bEnableAnimation значение false
```

<a id="sym-132340"></a>

## UE::Dataflow::StartSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 292 · function

```
void UE::Dataflow::StartSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

AST · строки 292–310

```
294 Если (PreviewActor)
296   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
297   Вызывает PreviewActor->GetComponents(PrimComponents)
299   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
301     Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
303       Если (UAnimSingleNodeInstance* AnimNodeInstance = SkeletalMeshComponent->GetSingleNodeInstance())
305         Вызывает AnimNodeInstance->SetPlaying(true)
```

<a id="sym-132341"></a>

## UE::Dataflow::PauseSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 312 · function

```
void UE::Dataflow::PauseSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

AST · строки 312–330

```
314 Если (PreviewActor)
316   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
317   Вызывает PreviewActor->GetComponents(PrimComponents)
319   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
321     Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
323       Если (UAnimSingleNodeInstance* AnimNodeInstance = SkeletalMeshComponent->GetSingleNodeInstance())
325         Вызывает AnimNodeInstance->SetPlaying(false)
```

<a id="sym-132342"></a>

## UE::Dataflow::StepSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.cpp, строка 332 · function

```
void UE::Dataflow::StepSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

AST · строки 332–351

```
334 Если (PreviewActor)
336   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
337   Вызывает PreviewActor->GetComponents(PrimComponents)
339   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
341     Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimComponent))
343       Если (UAnimSingleNodeInstance* AnimNodeInstance = SkeletalMeshComponent->GetSingleNodeInstance())
345         Вызывает AnimNodeInstance->SetPlaying(false)
346         Вызывает AnimNodeInstance->StepForward()
```

<a id="sym-132343"></a>

## UE::Dataflow::ShouldResetWorld

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 17 · prototype

```
bool UE::Dataflow::ShouldResetWorld(const TObjectPtr<UDataflow> & SimulationGraph,const TObjectPtr<UWorld> & SimulationWorld,UE::Dataflow::FTimestamp & LastTimeStamp)
```

[Разбор связанной реализации](symbols-0133.md#sym-132333)

Комментарий исходника

```
Check if the simulation cache nodes have changed to trigger a reset
```

<a id="sym-132344"></a>

## UE::Dataflow::SpawnSimulatedActor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 21 · prototype

```
TObjectPtr<AActor> UE::Dataflow::SpawnSimulatedActor(const TSubclassOf<AActor> & ActorClass,const TObjectPtr<AChaosCacheManager> & CacheManager,const TObjectPtr<UChaosCacheCollection> & CacheCollection,const bool bIsRecording,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & ActorTransform,const FInstancedPropertyBag & BlueprintVariables)
```

[Разбор связанной реализации](symbols-0133.md#sym-132334)

Комментарий исходника

```
Spawn an actor given a class type and attach it to the cache manager
```

<a id="sym-132345"></a>

## UE::Dataflow::SpawnSimulatedActor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 27 · prototype

```
TObjectPtr<AActor> UE::Dataflow::SpawnSimulatedActor(const TSubclassOf<AActor> & ActorClass,const TObjectPtr<AChaosCacheManager> & CacheManager,const TObjectPtr<UChaosCacheCollection> & CacheCollection,const bool bIsRecording,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & ActorTransform)
```

[Разбор связанной реализации](symbols-0133.md#sym-132335)

<a id="sym-132346"></a>

## UE::Dataflow::SetupSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 35 · prototype

```
bool UE::Dataflow::SetupSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const bool bSkeletalMeshVisibility=true)
```

[Разбор связанной реализации](symbols-0133.md#sym-132336)

Комментарий исходника

```
Setup the skelmesh animations to be used in the scene/generator 
return true if the animatiuon was properly set
```

<a id="sym-132347"></a>

## UE::Dataflow::UpdateSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 38 · prototype

```
void UE::Dataflow::UpdateSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const float SimulationTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132339)

Комментарий исходника

```
Update the skelmesh animation at some point in time (GT)
```

<a id="sym-132348"></a>

## UE::Dataflow::ComputeSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 41 · prototype

```
void UE::Dataflow::ComputeSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor,const float SimulationTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132338)

Комментарий исходника

```
Compute the skelmesh animation at some point in time (PT)
```

<a id="sym-132349"></a>

## UE::Dataflow::StartSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 44 · prototype

```
void UE::Dataflow::StartSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

[Разбор связанной реализации](symbols-0133.md#sym-132340)

Комментарий исходника

```
Start the skelmesh animation
```

<a id="sym-132350"></a>

## UE::Dataflow::PauseSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 47 · prototype

```
void UE::Dataflow::PauseSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

[Разбор связанной реализации](symbols-0133.md#sym-132341)

Комментарий исходника

```
Pause the skelmesh animation
```

<a id="sym-132351"></a>

## UE::Dataflow::StepSkeletonAnimation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationControls.h, строка 50 · prototype

```
void UE::Dataflow::StepSkeletonAnimation(const TObjectPtr<AActor> & PreviewActor)
```

[Разбор связанной реализации](symbols-0133.md#sym-132342)

Комментарий исходника

```
Step the skelmesh animation
```

<a id="sym-132352"></a>

## DEFINE_LOG_CATEGORY

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogDataflowSimulationGenerator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-132353"></a>

## UE::Dataflow::FDataflowSimulationTask::DoWork

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 21 · function

```
void UE::Dataflow::FDataflowSimulationTask::DoWork()
```

AST · строки 21–66

```
23 Объявляет — const int32 NumFrames = (MaxTime-MinTime+ UE_KINDA_SMALL_NUMBER) / DeltaTime;
25 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
27   Если (!TaskManager->bCancelled.load())
30     Объявляет — const float SimulationTime = MinTime + (FrameIndex+1) * DeltaTime;
32     Если (bAsyncCaching)
35       Вызывает UE::Dataflow::ComputeSkeletonAnimation(TaskManager->PreviewActor, SimulationTime)
38       Объявляет — UDataflowSimulationManager* DataflowManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>();
41       Вызывает DataflowManager->ReadSimulationInterfaces(DeltaTime, true)
44       Вызывает DataflowManager->AdvanceSimulationProxies(DeltaTime, SimulationTime)
47       Вызывает DataflowManager->WriteSimulationInterfaces(DeltaTime, true)
49     Иначе
52       Вызывает UE::Dataflow::UpdateSkeletonAnimation(TaskManager->PreviewActor, SimulationTime)
55       Вызывает SimulationWorld->Tick(ELevelTick::LEVELTICK_All, DeltaTime)
59     Вызывает TaskManager->SimulationResource->FinishFrame()
61   Иначе
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-132354"></a>

## UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 68 · function

```
bool UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource(const FVector2f & TimeRange,const int32 FrameRate,const TObjectPtr<UChaosCacheCollection> & CacheAsset,const TSubclassOf<AActor> & ActorClass,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & BlueprintTransform,const FInstancedPropertyBag & BlueprintVariables,const bool bSkeletalMeshVisibility,float DeltaTime)
```

AST · строки 68–137

```
73 Записывает в SimulationWorld значение UWorld::CreateWorld(EWorldType::Editor, false)
74 Записывает в SimulationWorld->bPostTickComponentUpdate значение false
76 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext( SimulationWorld->WorldType );
77 Вызывает WorldContext.SetCurrentWorld(SimulationWorld)
79 Записывает в CacheManager значение SimulationWorld->SpawnActor<AChaosCacheManager>()
80 Объявляет — UDataflowSimulationManager* DataflowManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>();
82 Записывает в PreviewActor значение UE::Dataflow::SpawnSimulatedActor(ActorClass, CacheManager, CacheAsset, true, DataflowContent, BlueprintTransform, BlueprintVariables)
83 Вызывает UE::Dataflow::SetupSkeletonAnimation(PreviewActor, bSkeletalMeshVisibility)
86 Если (SimulationTask->GetTask().bRestartSimulation)
88   Вызывает CacheManager->SetRestartSimulation(SimulationTask->GetTask().bRestartSimulation)
89   Вызывает CacheManager->SetRestartTimeRange(TimeRange[0], TimeRange[1])
91   Вызывает CacheManager->ReadRestartData()
92   Вызывает DataflowManager->ReadRestartData()
94 Вызывает CacheManager->SetObservedComponentProperties(CacheManager->CacheMode)
96 Вызывает CacheManager->BeginEvaluate()
98 Записывает в SimulationResource значение MakeShared<FDataflowSimulationResource>()
99 Записывает в SimulationResource->NumSimulatedFrames значение &NumSimulatedFrames
100 Записывает в SimulationResource->RecentDateTimeTicks значение &RecentDateTimeTicks
101 Записывает в SimulationResource->bCancelled значение &bCancelled
103 Записывает в NumFrames значение FMath::Floor((TimeRange[1] - TimeRange[0] + UE_KINDA_SMALL_NUMBER) * FrameRate)
104 Если (SimulationTask.IsValid())
106   Записывает в SimulationTask->GetTask().SimulationWorld значение SimulationWorld
107   Записывает в SimulationTask->GetTask().MinTime значение TimeRange[0]
108   Записывает в SimulationTask->GetTask().MaxTime значение TimeRange[1]
109   Записывает в SimulationTask->GetTask().DeltaTime значение DeltaTime
111   Если (SimulationTask->GetTask().bAsyncCaching)
114     Вызывает UE::Dataflow::UpdateSkeletonAnimation(PreviewActor, SimulationTask->GetTask().MinTime)
118     Вызывает SimulationWorld->Tick(ELevelTick::LEVELTICK_All, 0 /*DeltaSeconds*/)
121     Вызывает DataflowManager->InitSimulationInterfaces()
123   Вызывает RecentDateTimeTicks.store(FDateTime::UtcNow().GetTicks())
124   Вызывает DataflowManager->SetSimulationEnabled(!SimulationTask->GetTask().bAsyncCaching)
127 Если (PreviewActor)
131   Вызывает PreviewActor->ForEachComponent<UPrimitiveComponent>(true, [](UPrimitiveComponent* Component) { Component->DestroyRenderState_Concurrent(); })
136 Возвращает true
```

<a id="sym-132355"></a>

## UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource::__anonff92c4990102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 132 · function

```
UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource::__anonff92c4990102(UPrimitiveComponent* Component)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Вызывает Component->DestroyRenderState_Concurrent()
```

<a id="sym-132356"></a>

## UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 140 · function

```
bool UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource(const FVector2f & TimeRange,const int32 FrameRate,const TObjectPtr<UChaosCacheCollection> & CacheAsset,const TSubclassOf<AActor> & ActorClass,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & BlueprintTransform,const bool bSkeletalMeshVisibility,float DeltaTime)
```

AST · строки 140–149

```
145 Возвращает AllocateSimulationResource(TimeRange, FrameRate, CacheAsset, ActorClass, DataflowContent, BlueprintTransform, FInstancedPropertyBag(), bSkeletalMeshVisibility, DeltaTime)
```

<a id="sym-132357"></a>

## UE::Dataflow::FDataflowTaskManager::FreeSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 151 · function

```
void UE::Dataflow::FDataflowTaskManager::FreeSimulationResource()
```

AST · строки 151–178

```
153 Если (SimulationTask.IsValid())
155   Вызывает SimulationTask->EnsureCompletion()
157   Если (SimulationTask->GetTask().bAsyncCaching)
159     Объявляет — UDataflowSimulationManager* DataflowManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>();
160     Вызывает DataflowManager->ResetSimulationInterfaces()
164 Если (CacheManager)
167   Вызывает CacheManager->EndEvaluate()
170   Вызывает CacheManager->ClearObservedComponents()
171   Вызывает SimulationWorld->DestroyActor(CacheManager)
174 Вызывает SimulationResource.Reset()
176 Вызывает GEngine->DestroyWorldContext(SimulationWorld)
177 Вызывает SimulationWorld->DestroyWorld(false)
```

<a id="sym-132358"></a>

## UE::Dataflow::FDataflowTaskManager::CancelSimulationGeneration

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 180 · function

```
void UE::Dataflow::FDataflowTaskManager::CancelSimulationGeneration()
```

AST · строки 180–184

```
182 Вызывает bCancelled.store(true)
183 Вызывает SimulationTask->TryAbandonTask()
```

<a id="sym-132359"></a>

## UE::Dataflow::FDataflowSimulationGenerator::FDataflowSimulationGenerator

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 186 · function

```
UE::Dataflow::FDataflowSimulationGenerator::FDataflowSimulationGenerator()
```

AST · строки 186–187

```
187 Пустое тело функции.
```

<a id="sym-132360"></a>

## UE::Dataflow::FDataflowSimulationGenerator::~FDataflowSimulationGenerator

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 189 · function

```
UE::Dataflow::FDataflowSimulationGenerator::~FDataflowSimulationGenerator()
```

AST · строки 189–195

```
191 Если (TaskManager != nullptr)
193   Вызывает TaskManager->FreeSimulationResource()
```

<a id="sym-132361"></a>

## UE::Dataflow::FDataflowSimulationGenerator::Tick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 197 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::Tick(float DeltaTime)
```

AST · строки 197–207

```
199 Если (PendingAction == EDataflowGeneratorActions::StartGenerate)
201   Вызывает StartGenerateSimulation()
203 Иначе
203   Если (PendingAction == EDataflowGeneratorActions::TickGenerate)
205     Вызывает TickGenerateSimulation()
```

<a id="sym-132362"></a>

## UE::Dataflow::FDataflowSimulationGenerator::GetStatId

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 209 · function

```
TStatId UE::Dataflow::FDataflowSimulationGenerator::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDataflowSimulationGenerator, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDataflowSimulationGenerator, STATGROUP_Tickables)
```

<a id="sym-132363"></a>

## UE::Dataflow::FDataflowSimulationGenerator::StartGenerateSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 214 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::StartGenerateSimulation()
```

AST · строки 214–256

```
216 Вызывает check(PendingAction == EDataflowGeneratorActions::StartGenerate)
218 Если (TaskManager != nullptr)
220   Вызывает UE_LOGF(LogDataflowSimulationGenerator, Error, "Previous generation is still running.")
221   Записывает в PendingAction значение EDataflowGeneratorActions::NoAction
222   Завершает вызов без значения
224 Записывает в TaskManager значение TSharedPtr<FDataflowTaskManager>(new FDataflowTaskManager)
226 Записывает в TaskManager->SimulationTask значение MakeUnique<FAsyncTask<FDataflowSimulationTask>>()
227 Записывает в TaskManager->SimulationTask->GetTask().TaskManager значение TaskManager
228 Записывает в TaskManager->SimulationTask->GetTask().bAsyncCaching значение CacheParams.bAsyncCaching
229 Записывает в TaskManager->SimulationTask->GetTask().bRestartSimulation значение CacheParams.bRestartSimulation
230 Объявляет — FVector2f TimeRange = CacheParams.bRestartSimulation ? CacheParams.RestartTimeRange : CacheParams.TimeRange;
231 Записывает в TaskManager->StartTime значение FDateTime::UtcNow()
232 Вызывает TaskManager->AllocateSimulationResource(TimeRange, CacheParams.FrameRate, CacheAsset, BlueprintClass, DataflowContent, BlueprintTransform, BlueprintVariables, bSkeletalMeshVisibility, GeneratorDeltaTime)
237 Если (CacheParams.bAsyncCaching)
239   Вызывает TaskManager->SimulationTask->StartBackgroundTask()
241 Иначе
243   Вызывает TaskManager->SimulationTask->StartSynchronousTask()
246 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
247 Записывает в NotificationConfig.TitleText значение LOCTEXT("SimulateDataflow", "Simulating Dataflow Content")
248 Записывает в NotificationConfig.ProgressText значение FText::FromString(TEXT("0%"))
249 Записывает в NotificationConfig.bCanCancel значение true
250 Записывает в NotificationConfig.bKeepOpenOnSuccess значение true
251 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
252 Записывает в TaskManager->AsyncNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
253 Записывает в TaskManager->LastUpdateTime значение TaskManager->StartTime
255 Записывает в PendingAction значение EDataflowGeneratorActions::TickGenerate
```

<a id="sym-132364"></a>

## UE::Dataflow::FDataflowSimulationGenerator::TickGenerateSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 258 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::TickGenerateSimulation()
```

AST · строки 258–298

```
260 Вызывает check(PendingAction == EDataflowGeneratorActions::TickGenerate && TaskManager != nullptr)
262 Объявляет — bool bFinished = false;
263 Объявляет — const bool bCancelled = TaskManager->AsyncNotification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel;
264 Если (TaskManager->SimulationTask->IsDone())
266   Записывает в bFinished значение true
268 Иначе
268   Если (bCancelled)
270     Вызывает TaskManager->CancelSimulationGeneration()
271     Записывает в bFinished значение true
274 Если (!bFinished)
276   Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
277   Объявляет — const double SinceLastUpdate = (CurrentTime - TaskManager->LastUpdateTime).GetTotalSeconds();
278   Если (SinceLastUpdate < 0.2)
280     Завершает вызов без значения
283   Объявляет — const int32 NumSimulatedFrames = TaskManager->NumSimulatedFrames.load() + 1;
284   Объявляет — const int32 NumTotalFrames = TaskManager->NumFrames + 1;
285   Объявляет — const FDateTime RecentFrameTime = FDateTime(TaskManager->RecentDateTimeTicks.load());
286   Объявляет — const double AverageFrameTime = (RecentFrameTime - TaskManager->StartTime).GetTotalSeconds() / NumSimulatedFrames;
287   Объявляет — const double EstimatedTime = FMath::Max(0, AverageFrameTime * (NumTotalFrames - NumSimulatedFrames) - (CurrentTime - RecentFrameTime).GetTotalSeconds());
288   Объявляет — FString ProgressMessage = FString::Printf(TEXT("Finished %d/%d, %.1f%%\nAverage time: %.1f seconds/frame\nEstimated finish time: %s"), NumSimulatedFrames, NumTotalFrames, 100.0 * NumSimulatedFrames / NumTotalFrames, AverageFrameTime, *FText::AsTimespan(FTimespan::FromSeconds(EstimatedTime)).ToString());
290   Вызывает TaskManager->AsyncNotification->SetProgressText(FText::FromString(ProgressMessage))
291   Записывает в TaskManager->LastUpdateTime значение CurrentTime
293 Иначе
295   Вызывает FreeTaskResource(bCancelled)
296   Записывает в PendingAction значение EDataflowGeneratorActions::NoAction
```

<a id="sym-132365"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetCacheParams

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 300 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetCacheParams(const FDataflowPreviewCacheParams & InCacheParams)
```

Выполняет присваивание CacheParams из InCacheParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в CacheParams значение InCacheParams
```

<a id="sym-132366"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetCacheAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 305 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetCacheAsset(const TObjectPtr<UChaosCacheCollection> & InCacheAsset)
```

Выполняет присваивание CacheAsset из InCacheAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в CacheAsset значение InCacheAsset
```

<a id="sym-132367"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 310 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintClass(const TSubclassOf<AActor> & InBlueprintClass)
```

Выполняет присваивание BlueprintClass из InBlueprintClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в BlueprintClass значение InBlueprintClass
```

<a id="sym-132368"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintTransform

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 315 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintTransform(const FTransform & InBlueprintTransform)
```

Выполняет присваивание BlueprintTransform из InBlueprintTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в BlueprintTransform значение InBlueprintTransform
```

<a id="sym-132369"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintVariables

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 320 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintVariables(const FInstancedPropertyBag & InBlueprintVariables)
```

Выполняет присваивание BlueprintVariables из InBlueprintVariables. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в BlueprintVariables значение InBlueprintVariables
```

<a id="sym-132370"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetDataflowContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 325 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetDataflowContent(const TObjectPtr<UDataflowBaseContent> & InDataflowContent)
```

Выполняет присваивание DataflowContent из InDataflowContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в DataflowContent значение InDataflowContent
```

<a id="sym-132371"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetSkeletalMeshVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 330 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetSkeletalMeshVisibility(const bool bInSkeletalMeshVisibility)
```

Выполняет присваивание bSkeletalMeshVisibility из bInSkeletalMeshVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в bSkeletalMeshVisibility значение bInSkeletalMeshVisibility
```

<a id="sym-132372"></a>

## UE::Dataflow::FDataflowSimulationGenerator::RequestGeneratorAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 335 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::RequestGeneratorAction(EDataflowGeneratorActions ActionType)
```

AST · строки 335–342

```
337 Если (PendingAction != EDataflowGeneratorActions::NoAction)
339   Завершает вызов без значения
341 Записывает в PendingAction значение ActionType
```

<a id="sym-132373"></a>

## UE::Dataflow::FDataflowSimulationGenerator::FreeTaskResource

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGenerator.cpp, строка 344 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::FreeTaskResource(bool bCancelled)
```

AST · строки 344–366

```
346 Вызывает TaskManager->AsyncNotification->SetProgressText(LOCTEXT("Finishing", "Finishing, please wait"))
347 Вызывает TaskManager->FreeSimulationResource()
348 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
349 Вызывает UE_LOGF(LogDataflowSimulationGenerator, Log, "Simulation finished in %f seconds", (CurrentTime - TaskManager->StartTime).GetTotalSeconds())
354 Если (bCancelled)
356   Вызывает TaskManager->AsyncNotification->SetProgressText(LOCTEXT("Cancelled", "Cancelled"))
357   Вызывает TaskManager->AsyncNotification->SetComplete(false)
359 Иначе
361   Вызывает TaskManager->AsyncNotification->SetProgressText(LOCTEXT("Finished", "Finished"))
362   Вызывает TaskManager->AsyncNotification->SetComplete(true)
364 Вызывает TaskManager.Reset()
365 Вызывает CacheAsset->MarkPackageDirty()
```

<a id="sym-132374"></a>

## DEFINE_LOG_CATEGORY

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDataflowSimulationGeometryCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-132375"></a>

## UE::DataflowSimulationGeometryCache::GetNumVertices

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 24 · function

```
int32 UE::DataflowSimulationGeometryCache::GetNumVertices(const FSkeletalMeshLODRenderData & LODData)
```

AST · строки 24–32

```
26 Объявляет — int32 NumVertices = 0;
27 Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
29   Обновляет NumVertices операцией += с Section.NumVertices
31 Возвращает NumVertices
```

<a id="sym-132376"></a>

## UE::DataflowSimulationGeometryCache::ShrinkToValidFrames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 34 · function

```
TArrayView<TArray<FVector3f>> UE::DataflowSimulationGeometryCache::ShrinkToValidFrames(TArrayView<TArray<FVector3f>> Positions,int32 NumVertices)
```

AST · строки 34–46

```
36 Объявляет — int32 NumValidFrames = 0;
37 Перебор — for (const TArray<FVector3f>& Frame : Positions)
39   Если (Frame.Num() != NumVertices)
41     Выходит из ближайшего цикла или switch — break;
43   Операция — ++NumValidFrames
45 Возвращает TArrayView<TArray<FVector3f>>(Positions.GetData(), NumValidFrames)
```

<a id="sym-132377"></a>

## UE::DataflowSimulationGeometryCache::SaveGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 48 · function

```
void UE::DataflowSimulationGeometryCache::SaveGeometryCache(UGeometryCache & GeometryCache,float FrameRate,const USkinnedAsset & Asset,TConstArrayView<uint32> ImportedVertexNumbers,TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

AST · строки 48–75

```
50 Ветка препроцессора — #if WITH_EDITOR
51   Объявляет — const FSkeletalMeshRenderData* RenderData = Asset.GetResourceForRendering();
52   Объявляет — constexpr int32 LODIndex = 0;
53   Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex))
55     Завершает вызов без значения
57   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
58   Объявляет — const int32 NumVertices = GetNumVertices(LODData);
59   Записывает в PositionsToMoveFrom значение ShrinkToValidFrames(PositionsToMoveFrom, NumVertices)
61   Объявляет — using UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter;
62   Объявляет — using UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset;
63   Объявляет — FGeometryCacheConstantTopologyWriter::FConfig Config;
63   Записывает в Config.FPS значение FrameRate
64   Операция — using FTrackWriter = FGeometryCacheConstantTopologyWriter::FTrackWriter;
65   Объявляет — FGeometryCacheConstantTopologyWriter Writer(GeometryCache, Config);
66   Объявляет — const int32 Index = AddTrackWriterFromSkinnedAsset(Writer, Asset);
67   Если (Index == INDEX_NONE)
69     Завершает вызов без значения
71   Объявляет — FTrackWriter& TrackWriter = Writer.GetTrackWriter(Index);
72   Записывает в TrackWriter.ImportedVertexNumbers значение ImportedVertexNumbers
73   Вызывает TrackWriter.WriteAndClose(PositionsToMoveFrom)
```

<a id="sym-132378"></a>

## UE::DataflowSimulationGeometryCache::SaveGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 77 · function

```
void UE::DataflowSimulationGeometryCache::SaveGeometryCache(UGeometryCache & GeometryCache,float FrameRate,const UStaticMesh & StaticMesh,TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

AST · строки 77–93

```
79 Ветка препроцессора — #if WITH_EDITOR
80   Объявляет — using UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter;
81   Объявляет — using UE::GeometryCacheHelpers::AddTrackWriterFromStaticMesh;
82   Объявляет — FGeometryCacheConstantTopologyWriter::FConfig Config;
82   Записывает в Config.FPS значение FrameRate
83   Операция — using FTrackWriter = FGeometryCacheConstantTopologyWriter::FTrackWriter;
84   Объявляет — FGeometryCacheConstantTopologyWriter Writer(GeometryCache, Config);
85   Объявляет — const int32 Index = AddTrackWriterFromStaticMesh(Writer, StaticMesh);
86   Если (Index == INDEX_NONE)
88     Завершает вызов без значения
90   Объявляет — FTrackWriter& TrackWriter = Writer.GetTrackWriter(Index);
91   Вызывает TrackWriter.WriteAndClose(PositionsToMoveFrom)
```

<a id="sym-132379"></a>

## UE::DataflowSimulationGeometryCache::SavePackage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationGeometryCache.cpp, строка 95 · function

```
void UE::DataflowSimulationGeometryCache::SavePackage(UObject & Object)
```

AST · строки 95–103

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Объявляет — TArray<UPackage*> PackagesToSave = { Object.GetOutermost() };
99   Объявляет — constexpr bool bCheckDirty = false;
100   Объявляет — constexpr bool bPromptToSave = false;
101   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-132380"></a>

## SDataflowSimulationPanel::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 19 · function

```
void SDataflowSimulationPanel::Construct(const SDataflowSimulationPanel::FArguments & InArgs,TWeakPtr<FDataflowSimulationScene> InPreviewScene)
```

AST · строки 19–85

```
21 Записывает в SimulationScene значение InPreviewScene
24 Объявляет — TArray<FTransportControlWidget> TransportControlWidgets;
25 Перебор — for (const ETransportControlWidgetType Type : TEnumRange<ETransportControlWidgetType>())
27   Если ((Type != ETransportControlWidgetType::Custom) && (Type != ETransportControlWidgetType::Loop))
29     Вызывает TransportControlWidgets.Add(FTransportControlWidget(Type))
32 Объявляет — const FTransportControlWidget NewWidget(FOnMakeTransportWidget::CreateSP(this, &SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget));
33 Вызывает TransportControlWidgets.Add(NewWidget)
34 Записывает в FrameIndexWidget значение SNew(SEditableTextBox) .OnTextCommitted(this, &SDataflowSimulationPanel::SetFrameIndex) .IsEnabled(true)
37 Вызывает FrameIndexWidget->SetText(FText::AsNumber(0))
38 Операция — this->ChildSlot [ SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(TEXT("DataflowSimulationScrub.Scrub")) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() .Padding(0,0,8,0) [ SNew(SBox) .WidthOverride(60.f) [ FrameIndexWidget.ToSharedRef() ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1) .Padding(0.0f) [ SAssignNew(ScrubControlPanel, SScrubControlPanel) .IsEnabled(true) .Value(this, &SDataflowSimulationPanel::GetScrubValue) .NumOfKeys(this, &SDataflowSimulationPanel::GetNumberOfKeys) .SequenceLength(this, &SDataflowSimulationPanel::GetSequenceLength) .DisplayDrag(this, &SDataflowSimulationPanel::GetDisplayDrag) .OnValueChanged(this, &SDataflowSimulationPanel::OnValueChanged) .OnBeginSliderMovement(this, &SDataflowSimulationPanel::OnBeginSliderMovement) .OnClickedRecord(this, &SDataflowSimulationPanel::OnClick_Record) .OnClickedForwardPlay(this, &SDataflowSimulationPanel::OnClick_Forward) .OnClickedForwardStep(this, &SDataflowSimulationPanel::OnClick_Forward_Step) .OnClickedForwardEnd(this, &SDataflowSimulationPanel::OnClick_Forward_End) .OnClickedBackwardPlay(this, &SDataflowSimulationPanel::OnClick_Backward) .OnClickedBackwardStep(this, &SDataflowSimulationPanel::OnClick_Backward_Step) .OnClickedBackwardEnd(this, &SDataflowSimulationPanel::OnClick_Backward_End) .OnTickPlayback(this, &SDataflowSimulationPanel::OnTickPlayback) .OnGetPlaybackMode(this, &SDataflowSimulationPanel::GetPlaybackMode) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .bDisplayAnimScrubBarEditing(false) .bAllowZoom(false) .IsRealtimeStreamingMode(false) .TransportControlWidgetsToCreate(TransportControlWidgets) ] ]
```

<a id="sym-132381"></a>

## SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 87 · function

```
TSharedRef<SWidget> SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget()
```

AST · строки 87–139

```
89 Записывает в PreviewPlaybackModeButton значение SNew(SButton) .OnClicked(this, &SDataflowSimulationPanel::OnClick_PreviewPlaybackMode) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .IsFocusable(false) .ToolTipText_Lambda([&]() { if (PreviewPlaybackMode == EDataflowPlaybackMode::Default) { return LOCTEXT("PlaybackModeDefaultTooltip", "Linear playback"); } else if (PreviewPlaybackMode == EDataflowPlaybackMode::Looping) { return LOCTEXT("PlaybackModeLoopingTooltip", "Looping playback"); } else { return LOCTEXT("PlaybackModePingPongTooltip", "Ping pong playback"); } }) .ContentPadding(0.0f)
110 Объявляет — TWeakPtr<SButton> WeakButton = PreviewPlaybackModeButton;
112 Вызывает PreviewPlaybackModeButton->SetContent(SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image_Lambda([&, WeakButton]() { if (PreviewPlaybackMode == EDataflowPlaybackMode::Default) { return FAppStyle::Get().GetBrush("Animation.Loop.Disabled"); } else if (PreviewPlaybackMode == EDataflowPlaybackMode::Looping) { return FAppStyle::Get().GetBrush("Animation.Loop.Enabled"); } else { return FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange"); // TODO: Replace with a back and forth type icon } }) )
131 Объявляет — TSharedRef<SHorizontalBox> PreviewPlaybackModeBox = SNew(SHorizontalBox);
132 Операция — PreviewPlaybackModeBox->AddSlot() .AutoWidth() [ PreviewPlaybackModeButton.ToSharedRef() ]
138 Возвращает PreviewPlaybackModeBox
```

<a id="sym-132382"></a>

## SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget::__anon23ea56220102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 94 · function

```
SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget::__anon23ea56220102()
```

Лямбда AST · строки 94–107

```
93 Захват лямбды — [&]
95 Если (PreviewPlaybackMode == EDataflowPlaybackMode::Default)
97   Возвращает LOCTEXT("PlaybackModeDefaultTooltip", "Linear playback")
99 Иначе
99   Если (PreviewPlaybackMode == EDataflowPlaybackMode::Looping)
101     Возвращает LOCTEXT("PlaybackModeLoopingTooltip", "Looping playback")
103   Иначе
105     Возвращает LOCTEXT("PlaybackModePingPongTooltip", "Ping pong playback")
```

<a id="sym-132383"></a>

## SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget::__anon23ea56220202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 115 · function

```
SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget::__anon23ea56220202()
```

Лямбда AST · строки 115–128

```
114 Захват лямбды — [&, WeakButton]
116 Если (PreviewPlaybackMode == EDataflowPlaybackMode::Default)
118   Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Disabled")
120 Иначе
120   Если (PreviewPlaybackMode == EDataflowPlaybackMode::Looping)
122     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Enabled")
124   Иначе
126     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange")
```

<a id="sym-132384"></a>

## SDataflowSimulationPanel::OnClick_Forward_Step

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 141 · function

```
FReply SDataflowSimulationPanel::OnClick_Forward_Step()
```

AST · строки 141–149

```
143 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
145   Вызывает UpdateSimulationTimeFromScrubValue(GetScrubValue() + PreviewScene->GetDeltaTime())
148 Возвращает FReply::Handled()
```

<a id="sym-132385"></a>

## SDataflowSimulationPanel::OnClick_Forward_End

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 151 · function

```
FReply SDataflowSimulationPanel::OnClick_Forward_End()
```

AST · строки 151–156

```
153 Вызывает UpdateSimulationTimeFromScrubValue(GetSequenceLength())
155 Возвращает FReply::Handled()
```

<a id="sym-132386"></a>

## SDataflowSimulationPanel::OnClick_Backward_Step

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 158 · function

```
FReply SDataflowSimulationPanel::OnClick_Backward_Step()
```

AST · строки 158–166

```
160 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
162   Вызывает UpdateSimulationTimeFromScrubValue(GetScrubValue() - PreviewScene->GetDeltaTime())
165 Возвращает FReply::Handled()
```

<a id="sym-132387"></a>

## SDataflowSimulationPanel::OnClick_Backward_End

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 168 · function

```
FReply SDataflowSimulationPanel::OnClick_Backward_End()
```

AST · строки 168–176

```
170 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
172   Вызывает UpdateSimulationTimeFromScrubValue(0.f)
175 Возвращает FReply::Handled()
```

<a id="sym-132388"></a>

## SDataflowSimulationPanel::OnClick_Record

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 178 · function

```
FReply SDataflowSimulationPanel::OnClick_Record()
```

AST · строки 178–185

```
180 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
182   Вызывает PreviewScene->RecordSimulationCache()
184 Возвращает FReply::Handled()
```

<a id="sym-132389"></a>

## SDataflowSimulationPanel::OnClick_Forward

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 187 · function

```
FReply SDataflowSimulationPanel::OnClick_Forward()
```

AST · строки 187–199

```
189 Если (PlaybackMode == EPlaybackMode::PlayingForward)
191   Записывает в PlaybackMode значение EPlaybackMode::Stopped
193 Иначе
195   Записывает в PlaybackMode значение EPlaybackMode::PlayingForward
198 Возвращает FReply::Handled()
```

<a id="sym-132390"></a>

## SDataflowSimulationPanel::OnClick_Backward

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 201 · function

```
FReply SDataflowSimulationPanel::OnClick_Backward()
```

AST · строки 201–213

```
203 Если (PlaybackMode == EPlaybackMode::PlayingReverse)
205   Записывает в PlaybackMode значение EPlaybackMode::Stopped
207 Иначе
209   Записывает в PlaybackMode значение EPlaybackMode::PlayingReverse
212 Возвращает FReply::Handled()
```

<a id="sym-132391"></a>

## SDataflowSimulationPanel::OnClick_PreviewPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 215 · function

```
FReply SDataflowSimulationPanel::OnClick_PreviewPlaybackMode()
```

AST · строки 215–231

```
217 Если (PreviewPlaybackMode == EDataflowPlaybackMode::Default)
219   Записывает в PreviewPlaybackMode значение EDataflowPlaybackMode::Looping
221 Иначе
221   Если (PreviewPlaybackMode == EDataflowPlaybackMode::Looping)
223     Записывает в PreviewPlaybackMode значение EDataflowPlaybackMode::PingPong
225   Иначе
227     Записывает в PreviewPlaybackMode значение EDataflowPlaybackMode::Default
230 Возвращает FReply::Handled()
```

<a id="sym-132392"></a>

## SDataflowSimulationPanel::OnTickPlayback

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 233 · function

```
void SDataflowSimulationPanel::OnTickPlayback(double InCurrentTime,float InDeltaTime)
```

AST · строки 233–262

```
235 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
237   Объявляет — const float SequenceLength = GetSequenceLength();
238   Объявляет — const float ScrubValue = (PlaybackMode == EPlaybackMode::PlayingForward) ? GetScrubValue() + InDeltaTime : GetScrubValue() - InDeltaTime;
241   Если (PreviewPlaybackMode == EDataflowPlaybackMode::Looping)
243     Вызывает UpdateSimulationTimeFromScrubValue(ScrubValue - SequenceLength * FMath::Floor(ScrubValue / SequenceLength), false)
245   Иначе
247     Если (PreviewPlaybackMode == EDataflowPlaybackMode::PingPong)
249       Если ((PlaybackMode == EPlaybackMode::PlayingForward) && (ScrubValue >= SequenceLength))
251         Записывает в PlaybackMode значение EPlaybackMode::PlayingReverse
254       Если ((PlaybackMode == EPlaybackMode::PlayingReverse) && (ScrubValue <= 0))
256         Записывает в PlaybackMode значение EPlaybackMode::PlayingForward
259     Вызывает UpdateSimulationTimeFromScrubValue(FMath::Clamp(ScrubValue, 0.f, SequenceLength), false)
```

<a id="sym-132393"></a>

## SDataflowSimulationPanel::GetPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 264 · function

```
EPlaybackMode::Type SDataflowSimulationPanel::GetPlaybackMode() const
```

AST · строки 264–267

```
266 Возвращает PlaybackMode
```

<a id="sym-132394"></a>

## SDataflowSimulationPanel::UpdateSimulationTimeFromScrubValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 269 · function

```
void SDataflowSimulationPanel::UpdateSimulationTimeFromScrubValue(float ScrubValue,const bool bRoundedFrame)
```

AST · строки 269–279

```
271 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
273   Объявляет — const int32 TotalFrameRate = PreviewScene->GetFrameRate() * PreviewScene->GetSubframeRate();
274   Объявляет — const float RoundedFrameTime = bRoundedFrame ? FMath::RoundToFloat(ScrubValue * TotalFrameRate) / TotalFrameRate : ScrubValue;
276   Записывает в PreviewScene->SimulationTime значение RoundedFrameTime + PreviewScene->GetTimeRange()[0]
277   Вызывает FrameIndexWidget->SetText(FText::AsNumber(RoundedFrameTime * PreviewScene->GetFrameRate()))
```

<a id="sym-132395"></a>

## SDataflowSimulationPanel::OnValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 281 · function

```
void SDataflowSimulationPanel::OnValueChanged(float NewValue)
```

Передаёт управление UpdateSimulationTimeFromScrubValue с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает UpdateSimulationTimeFromScrubValue(NewValue)
```

<a id="sym-132396"></a>

## SDataflowSimulationPanel::SetFrameIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 286 · function

```
void SDataflowSimulationPanel::SetFrameIndex(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 286–297

```
288 Если (InNewText.IsNumeric())
290   Объявляет — float FrameIndex = 0.f;
291   Вызывает LexFromString(FrameIndex, *InNewText.ToString())
292   Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
294     Вызывает UpdateSimulationTimeFromScrubValue(FrameIndex / float(PreviewScene->GetFrameRate()))
```

<a id="sym-132397"></a>

## SDataflowSimulationPanel::OnBeginSliderMovement

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 299 · function

```
void SDataflowSimulationPanel::OnBeginSliderMovement()
```

AST · строки 299–300

```
300 Пустое тело функции.
```

<a id="sym-132398"></a>

## SDataflowSimulationPanel::GetNumberOfKeys

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 302 · function

```
uint32 SDataflowSimulationPanel::GetNumberOfKeys() const
```

AST · строки 302–310

```
304 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
306   Возвращает PreviewScene->GetNumFrames()
309 Возвращает 1
```

<a id="sym-132399"></a>

## SDataflowSimulationPanel::GetSequenceLength

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 312 · function

```
float SDataflowSimulationPanel::GetSequenceLength() const
```

AST · строки 312–319

```
314 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
316   Возвращает PreviewScene->GetTimeRange()[1]-PreviewScene->GetTimeRange()[0]
318 Возвращает 0.0f
```

<a id="sym-132400"></a>

## SDataflowSimulationPanel::GetScrubValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 321 · function

```
float SDataflowSimulationPanel::GetScrubValue() const
```

AST · строки 321–329

```
323 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
325   Возвращает PreviewScene->SimulationTime-PreviewScene->GetTimeRange()[0]
328 Возвращает 0.0f
```

<a id="sym-132401"></a>

## SDataflowSimulationPanel::GetDisplayDrag

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.cpp, строка 331 · function

```
bool SDataflowSimulationPanel::GetDisplayDrag() const
```

AST · строки 331–338

```
333 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
335   Возвращает true
337 Возвращает false
```

<a id="sym-132402"></a>

## SDataflowSimulationPanel::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 28 · function

```
SDataflowSimulationPanel::SLATE_BEGIN_ARGS(SDataflowSimulationPanel)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-132403"></a>

## SDataflowSimulationPanel::SLATE_ATTRIBUTE

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 29 · prototype

```
SDataflowSimulationPanel::SLATE_ATTRIBUTE(float,ViewInputMin)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-132404"></a>

## SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> SDataflowSimulationPanel::OnCreatePreviewPlaybackModeWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132381)

Комментарий исходника

```
Delegate when the playback mode is changed
```

<a id="sym-132405"></a>

## SDataflowSimulationPanel::OnClick_Forward_Step

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 40 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-0133.md#sym-132384)

Комментарий исходника

```
Delegate when the simulation controls are pressed
```

<a id="sym-132406"></a>

## SDataflowSimulationPanel::OnClick_Forward_End

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 41 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-0133.md#sym-132385)

<a id="sym-132407"></a>

## SDataflowSimulationPanel::OnClick_Backward_Step

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 42 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-0133.md#sym-132386)

<a id="sym-132408"></a>

## SDataflowSimulationPanel::OnClick_Backward_End

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 43 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-0133.md#sym-132387)

<a id="sym-132409"></a>

## SDataflowSimulationPanel::OnClick_Forward

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 44 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Forward()
```

[Разбор связанной реализации](symbols-0133.md#sym-132389)

<a id="sym-132410"></a>

## SDataflowSimulationPanel::OnClick_Backward

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 45 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Backward()
```

[Разбор связанной реализации](symbols-0133.md#sym-132390)

<a id="sym-132411"></a>

## SDataflowSimulationPanel::OnClick_PreviewPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 46 · prototype

```
FReply SDataflowSimulationPanel::OnClick_PreviewPlaybackMode()
```

[Разбор связанной реализации](symbols-0133.md#sym-132391)

<a id="sym-132412"></a>

## SDataflowSimulationPanel::OnClick_Record

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 47 · prototype

```
FReply SDataflowSimulationPanel::OnClick_Record()
```

[Разбор связанной реализации](symbols-0133.md#sym-132388)

<a id="sym-132413"></a>

## SDataflowSimulationPanel::OnTickPlayback

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 50 · prototype

```
void SDataflowSimulationPanel::OnTickPlayback(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132392)

Комментарий исходника

```
Main simulation delegates
```

<a id="sym-132414"></a>

## SDataflowSimulationPanel::UpdateSimulationTimeFromScrubValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 51 · prototype

```
void SDataflowSimulationPanel::UpdateSimulationTimeFromScrubValue(float ScrubValue,const bool bRoundedFrame=true)
```

[Разбор связанной реализации](symbols-0133.md#sym-132394)

<a id="sym-132415"></a>

## SDataflowSimulationPanel::OnValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 52 · prototype

```
void SDataflowSimulationPanel::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0133.md#sym-132395)

<a id="sym-132416"></a>

## SDataflowSimulationPanel::SetFrameIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 53 · prototype

```
void SDataflowSimulationPanel::SetFrameIndex(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132396)

<a id="sym-132417"></a>

## SDataflowSimulationPanel::OnBeginSliderMovement

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 54 · prototype

```
void SDataflowSimulationPanel::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0133.md#sym-132397)

<a id="sym-132418"></a>

## SDataflowSimulationPanel::GetPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 57 · prototype

```
EPlaybackMode::Type SDataflowSimulationPanel::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132393)

Комментарий исходника

```
Get the playback mode used in the widget
```

<a id="sym-132419"></a>

## SDataflowSimulationPanel::GetScrubValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 60 · prototype

```
float SDataflowSimulationPanel::GetScrubValue() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132400)

Комментарий исходника

```
Get ethe current scrub value
```

<a id="sym-132420"></a>

## SDataflowSimulationPanel::GetNumberOfKeys

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 63 · prototype

```
uint32 SDataflowSimulationPanel::GetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132398)

Комментарий исходника

```
Get the number of keys
```

<a id="sym-132421"></a>

## SDataflowSimulationPanel::GetSequenceLength

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 66 · prototype

```
float SDataflowSimulationPanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132399)

Комментарий исходника

```
Get the sequence length
```

<a id="sym-132422"></a>

## SDataflowSimulationPanel::GetDisplayDrag

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationPanel.h, строка 69 · prototype

```
bool SDataflowSimulationPanel::GetDisplayDrag() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132401)

Комментарий исходника

```
Get the display drag
```

<a id="sym-132423"></a>

## DataflowSimulationScene::Private::ShowErrorToastMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 43 · function

```
void DataflowSimulationScene::Private::ShowErrorToastMessage(const FText & Text,const FText & SubText,const float Duration)
```

AST · строки 43–56

```
45 Объявляет — FNotificationInfo ToastInfo(Text);
46 Записывает в ToastInfo.ExpireDuration значение Duration
47 Записывает в ToastInfo.bFireAndForget значение true
48 Записывает в ToastInfo.SubText значение SubText
49 Записывает в ToastInfo.bUseLargeFont значение true
51 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(ToastInfo);
52 Если (Notification.IsValid())
54   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail)
```

<a id="sym-132424"></a>

## DataflowSimulationScene::Private::GetTransientCacheCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 58 · function

```
UChaosCacheCollection * DataflowSimulationScene::Private::GetTransientCacheCollection()
```

AST · строки 58–68

```
60 Объявляет — static const FName BaseName = TEXT("TempDataflowCacheCache");
62 Объявляет — const UChaosCacheCollection* DefaultCacheAsset = LoadObject<UChaosCacheCollection>(nullptr, TEXT("/Dataflow/CC_DefaultChaosCache.CC_DefaultChaosCache"));
63 Если (DefaultCacheAsset)
65   Возвращает Cast<UChaosCacheCollection>(StaticDuplicateObject(DefaultCacheAsset, GetTransientPackage(), BaseName))
67 Возвращает NewObject<UChaosCacheCollection>(GetTransientPackage(), BaseName)
```

<a id="sym-132425"></a>

## DataflowSimulationScene::Private::OverrideBlueprintBoolProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 70 · function

```
void DataflowSimulationScene::Private::OverrideBlueprintBoolProperty(AActor * PreviewActor,FName PropertyName,bool bValue)
```

AST · строки 70–82

```
72 Если (PreviewActor)
74   Если (const FProperty* Property = PreviewActor->GetClass()->FindPropertyByName(PropertyName))
76     Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
78       Вызывает BoolProperty->SetPropertyValue_InContainer(PreviewActor, bValue)
```

<a id="sym-132426"></a>

## FDataflowSimulationScene::FDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 88 · function

```
FDataflowSimulationScene::FDataflowSimulationScene(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * InEditor)
```

AST · строки 88–156

```
89 Инициализирует — : FDataflowPreviewSceneBase(ConstructionValues, InEditor, FName("RootActor"))
91 Записывает в SceneDescription значение NewObject<UDataflowSimulationSceneDescription>()
92 Вызывает SceneDescription->SetSimulationScene(this)
94 Записывает в SimulationGenerator значение MakeShared<UE::Dataflow::FDataflowSimulationGenerator>()
96 Объявляет — FActorSpawnParameters SpawnParameters;
97 Записывает в SpawnParameters.Name значение FName("Simulation Components")
99 Объявляет — AChaosCacheManager* const CacheManager = GetWorld()->SpawnActor<AChaosCacheManager>(SpawnParameters);
100 Вызывает CacheManager->SetEditorIconVisibility(false)
101 Записывает в RootSceneActor значение CacheManager
103 Если (GetEditorContent())
105   Ветка препроцессора — #if WITH_EDITORONLY_DATA
106     Если (const UDataflow* DataflowAsset = GetEditorContent()->GetDataflowAsset())
108       Записывает в SceneDescription->CacheParams значение DataflowAsset->PreviewCacheParams
109       Записывает в SceneDescription->CacheAsset значение Cast<UChaosCacheCollection>(DataflowAsset->PreviewCacheAsset.LoadSynchronous())
110       Если (SceneDescription->CacheAsset == nullptr)
112         Записывает в SceneDescription->CacheAsset значение DataflowSimulationScene::Private::GetTransientCacheCollection()
114       Вызывает SceneDescription->SetBlueprintClass(DataflowAsset->PreviewBlueprintClass)
115       Записывает в SceneDescription->BlueprintTransform значение DataflowAsset->PreviewBlueprintTransform
116       Записывает в SceneDescription->GeometryCacheAsset значение Cast<UGeometryCache>(DataflowAsset->PreviewGeometryCacheAsset.LoadSynchronous())
117       Записывает в SceneDescription->EmbeddedSkeletalMesh значение Cast<USkeletalMesh>(DataflowAsset->PreviewEmbeddedSkeletalMesh.LoadSynchronous())
118       Записывает в SceneDescription->EmbeddedStaticMesh значение Cast<UStaticMesh>(DataflowAsset->PreviewEmbeddedStaticMesh.LoadSynchronous())
120     Если (SceneDescription->GetBlueprintClass() == nullptr)
122       Вызывает SceneDescription->SetBlueprintClass(GetEditorContent()->GetPreviewClass())
127 Ветка препроцессора — #if WITH_EDITOR
128   Записывает в OnObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddRaw(this, &FDataflowSimulationScene::OnObjectsReinstanced)
129   Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDataflowSimulationScene::OnEditorContentPropertyChanged)
132 Вызывает CreateSimulationScene()
137 Вызывает UpdateTimelinedataFromAnimations()
140 Если (const UDataflowSimulationSettings* Settings = InEditor->FindEditorSettings<UDataflowSimulationSettings>())
142   Вызывает SetSimulationEnabled(Settings->bIsSimulationPlayingByDefault)
144   Записывает в SceneDescription->CacheParams.bEnableAsyncCaching значение Settings->bIsAsyncCachingSupported
145   Если (Settings->bIsAsyncCachingSupported)
147     Записывает в SceneDescription->CacheParams.bAsyncCaching значение Settings->bIsAsyncCachingEnabledByDefault
149   Иначе
151     Записывает в SceneDescription->CacheParams.bAsyncCaching значение false
154   Записывает в SceneDescription->bIsGeometryCacheOutputSupported значение Settings->bIsGeometryCacheOutputSupported
```

<a id="sym-132427"></a>

## FDataflowSimulationScene::OnObjectsReinstanced

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 158 · function

```
void FDataflowSimulationScene::OnObjectsReinstanced(const TMap<UObject *,UObject * > & ObjectsMap)
```

AST · строки 158–167

```
160 Если (UObject* const* InstancedActor = ObjectsMap.Find(PreviewActor))
162   Если (*InstancedActor)
164     Записывает в PreviewActor значение Cast<AActor>(*InstancedActor)
```

<a id="sym-132428"></a>

## FDataflowSimulationScene::~FDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 169 · function

```
FDataflowSimulationScene::~FDataflowSimulationScene()
```

AST · строки 169–185

```
171 Вызывает ResetSimulationScene()
176 Если (IsValid(SceneDescription))
178   Вызывает SceneDescription->SetSimulationScene(nullptr)
181 Ветка препроцессора — #if WITH_EDITOR
182   Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
183   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
```

<a id="sym-132429"></a>

## FDataflowSimulationScene::OnEditorContentPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 187 · function

```
void FDataflowSimulationScene::OnEditorContentPropertyChanged(UObject * Object,FPropertyChangedEvent & Event)
```

AST · строки 187–207

```
191 Если (!Object || Object != GetEditorContent())
193   Завершает вызов без значения
198 Объявляет — static const FName AnimationAssetPropertyName(TEXT("AnimationAsset"));
199 Если (Event.GetPropertyName() == AnimationAssetPropertyName)
203   Вызывает ResetSimulationScene()
204   Вызывает CreateSimulationScene()
205   Вызывает UpdateTimelinedataFromAnimations()
```

<a id="sym-132430"></a>

## FDataflowSimulationScene::UnbindSceneSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 209 · function

```
void FDataflowSimulationScene::UnbindSceneSelection()
```

AST · строки 209–221

```
211 Если (PreviewActor)
213   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
214   Вызывает PreviewActor->GetComponents(PrimComponents)
216   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
218     Вызывает PrimComponent->SelectionOverrideDelegate.Unbind()
```

<a id="sym-132431"></a>

## FDataflowSimulationScene::ResetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 223 · function

```
void FDataflowSimulationScene::ResetSimulationScene()
```

AST · строки 223–255

```
226 Если (const TSharedPtr<FAssetEditorModeManager> ModeManager = GetDataflowModeManager())
228   Если (USelection* const SelectedComponents = ModeManager->GetSelectedComponents())
230     Вызывает SelectedComponents->DeselectAll()
235 Если (PreviewActor && GetWorld())
237   Вызывает PreviewActor->ForEachComponent<UActorComponent>(true, [this](UActorComponent* ActorComponent) { RemoveSceneObject(ActorComponent); })
241   Вызывает RemoveSceneObject(PreviewActor)
243   Вызывает GetWorld()->EditorDestroyActor(PreviewActor, true)
247   Вызывает PreviewActor->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
249 Вызывает RemoveSceneObject(RootSceneActor)
251 Записывает в bPreviewSceneDirty значение true
254 Вызывает UnbindSceneSelection()
```

<a id="sym-132432"></a>

## FDataflowSimulationScene::ResetSimulationScene::__anonb996f2400102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 238 · function

```
FDataflowSimulationScene::ResetSimulationScene::__anonb996f2400102(UActorComponent* ActorComponent)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [this]
239 Вызывает RemoveSceneObject(ActorComponent)
```

<a id="sym-132433"></a>

## FDataflowSimulationScene::SetSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 257 · function

```
void FDataflowSimulationScene::SetSimulationLocked(const bool bSimulationLocked,const bool bIsPlaying)
```

AST · строки 257–276

```
259 Записывает в bIsSimulationLocked значение bSimulationLocked
261 Если (IsValid(PreviewActor))
264   Объявляет — const FName IsInCacheModeName("IsInCacheMode");
265   Вызывает DataflowSimulationScene::Private::OverrideBlueprintBoolProperty(PreviewActor, IsInCacheModeName, bIsSimulationLocked)
268   Если (PreviewWorld)
270     Если (const UDataflowSimulationManager* const SimulationManager = PreviewWorld->GetSubsystem<UDataflowSimulationManager>())
272       Вызывает SimulationManager->NotifyActorOfCurrentSimulationEnabled(PreviewActor)
```

<a id="sym-132434"></a>

## FDataflowSimulationScene::PauseSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 278 · function

```
void FDataflowSimulationScene::PauseSimulationScene() const
```

AST · строки 278–285

```
280 Если (!bIsSimulationLocked)
282   Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(false)
283   Вызывает UE::Dataflow::PauseSkeletonAnimation(PreviewActor)
```

<a id="sym-132435"></a>

## FDataflowSimulationScene::StartSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 287 · function

```
void FDataflowSimulationScene::StartSimulationScene() const
```

AST · строки 287–294

```
289 Если (!bIsSimulationLocked)
291   Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(true)
292   Вызывает UE::Dataflow::StartSkeletonAnimation(PreviewActor)
```

<a id="sym-132436"></a>

## FDataflowSimulationScene::StepSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 296 · function

```
void FDataflowSimulationScene::StepSimulationScene() const
```

AST · строки 296–304

```
298 Если (!bIsSimulationLocked)
300   Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(true)
301   Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationStepping(true)
302   Вызывает UE::Dataflow::StepSkeletonAnimation(PreviewActor)
```

<a id="sym-132437"></a>

## FDataflowSimulationScene::HasCachingEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 306 · function

```
bool FDataflowSimulationScene::HasCachingEnabled() const
```

AST · строки 306–309

```
308 Возвращает (SceneDescription && (SceneDescription->CacheAsset != nullptr))
```

<a id="sym-132438"></a>

## FDataflowSimulationScene::IsSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 311 · function

```
bool FDataflowSimulationScene::IsSimulationEnabled() const
```

AST · строки 311–318

```
313 Если (!bIsSimulationLocked)
315   Возвращает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->GetSimulationEnabled()
317 Возвращает false
```

<a id="sym-132439"></a>

## FDataflowSimulationScene::SetSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 320 · function

```
void FDataflowSimulationScene::SetSimulationEnabled(bool bEnable) const
```

AST · строки 320–323

```
322 Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(bEnable)
```

<a id="sym-132440"></a>

## FDataflowSimulationScene::RebuildSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 325 · function

```
void FDataflowSimulationScene::RebuildSimulationScene()
```

AST · строки 325–350

```
328 Вызывает ResetSimulationScene()
331 Вызывает CreateSimulationScene()
334 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
336   Вызывает EditorContent->SetSimulationDirty(false)
340 Вызывает SetSimulationLocked(!IsSimulationEnabled(), false)
343 Перебор — for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowSimulationVisualization>>& Visualization : UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations())
345   Если (Visualization.Value.IsValid())
347     Вызывает Visualization.Value->SimulationSceneUpdated(this)
```

<a id="sym-132441"></a>

## FDataflowSimulationScene::BindSceneSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 352 · function

```
void FDataflowSimulationScene::BindSceneSelection()
```

AST · строки 352–365

```
354 Если (PreviewActor)
356   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
357   Вызывает PreviewActor->GetComponents(PrimComponents)
359   Перебор — for(UPrimitiveComponent* PrimComponent : PrimComponents)
361     Записывает в PrimComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FDataflowPreviewSceneBase::IsComponentSelected)
```

<a id="sym-132442"></a>

## FDataflowSimulationScene::UpdateTimelinedataFromAnimations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 367 · function

```
void FDataflowSimulationScene::UpdateTimelinedataFromAnimations()
```

AST · строки 367–396

```
369 Объявляет — float MaxAnimLength = 0.0f;
370 Если (PreviewActor)
372   Вызывает PreviewActor->ForEachComponent<USkeletalMeshComponent>(true, [&MaxAnimLength](USkeletalMeshComponent* SkeletalMeshComponent) { if (UAnimSingleNodeInstance* AnimInstance = SkeletalMeshComponent->GetSingleNodeInstance()) { MaxAnimLength = FMath::Max(MaxAnimLength, AnimInstance->GetLength()); } })
382 Если (MaxAnimLength > 0.0f)
387   Вызывает SetTimeRange(FVector2f(0.0f, FMath::Max(MaxAnimLength, DeltaTime)))
389 Иначе
392   Вызывает SetTimeRange(SceneDescription->CacheParams.TimeRange)
395 Вызывает BroadcastTimeRangeUpdated()
```

<a id="sym-132443"></a>

## FDataflowSimulationScene::UpdateTimelinedataFromAnimations::__anonb996f2400202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 374 · function

```
FDataflowSimulationScene::UpdateTimelinedataFromAnimations::__anonb996f2400202(USkeletalMeshComponent* SkeletalMeshComponent)
```

Лямбда AST · строки 374–379

```
373 Захват лямбды — [&MaxAnimLength]
375 Если (UAnimSingleNodeInstance* AnimInstance = SkeletalMeshComponent->GetSingleNodeInstance())
377   Записывает в MaxAnimLength значение FMath::Max(MaxAnimLength, AnimInstance->GetLength())
```

<a id="sym-132444"></a>

## FDataflowSimulationScene::BroadcastTimeRangeUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 398 · function

```
void FDataflowSimulationScene::BroadcastTimeRangeUpdated()
```

AST · строки 398–406

```
400 Объявляет — const float ActualLength = TimeRange[1] - TimeRange[0];
401 Записывает в NumFrames значение FMath::Max(1, (ActualLength > 0) ? FMath::Floor((ActualLength + UE_SMALL_NUMBER) * SceneDescription->CacheParams.FrameRate) + 1 : 1)
402 Если (OnTimeRangeUpdated.IsBound())
404   Вызывает OnTimeRangeUpdated.Broadcast(*this)
```

<a id="sym-132445"></a>

## FDataflowSimulationScene::CreateSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 408 · function

```
void FDataflowSimulationScene::CreateSimulationScene()
```

AST · строки 408–466

```
410 Объявляет — const int32 PreviewLOD = GetPreviewLOD();
412 Если (SimulationGenerator && SceneDescription && GetWorld())
414   Вызывает SimulationGenerator->SetCacheParams(SceneDescription->CacheParams)
415   Вызывает SimulationGenerator->SetCacheAsset(SceneDescription->CacheAsset)
416   Вызывает SimulationGenerator->SetBlueprintClass(SceneDescription->GetBlueprintClass())
417   Вызывает SimulationGenerator->SetBlueprintTransform(SceneDescription->BlueprintTransform)
418   Вызывает SimulationGenerator->SetBlueprintVariables(SceneDescription->BlueprintVariables)
419   Вызывает SimulationGenerator->SetDataflowContent(GetEditorContent())
421   Записывает в TimeRange значение SceneDescription->CacheParams.TimeRange
422   Записывает в NumFrames значение (TimeRange[1] > TimeRange[0]) ? FMath::Floor((TimeRange[1] - TimeRange[0] + UE_SMALL_NUMBER) * SceneDescription->CacheParams.FrameRate) + 1 : 1
424   Записывает в DeltaTime значение (SceneDescription->CacheParams.FrameRate > 0) ? 1.f / SceneDescription->CacheParams.FrameRate: 0.f
425   Записывает в PreviewActor значение UE::Dataflow::SpawnSimulatedActor(SceneDescription->GetBlueprintClass(), Cast<AChaosCacheManager>(RootSceneActor), SceneDescription->CacheAsset, false, GetEditorContent(), SceneDescription->BlueprintTransform, SceneDescription->BlueprintVariables)
427   Вызывает SimulationGenerator->SetDeltaTime(DeltaTime)
429   Вызывает UE::Dataflow::SetupSkeletonAnimation(PreviewActor, SceneDescription->bSkeletalMeshVisibility)
431   Если (PreviewActor)
433     Вызывает PreviewActor->ForEachComponent<UActorComponent>(true, [this](UActorComponent* ActorComponent) { AddSceneObject(ActorComponent, false); })
437     Вызывает AddSceneObject(PreviewActor, false)
440     Если (PreviewWorld)
442       Если (const UDataflowSimulationManager* const SimulationManager = PreviewWorld->GetSubsystem<UDataflowSimulationManager>())
444         Вызывает SimulationManager->NotifyActorOfCurrentSimulationEnabled(PreviewActor)
448   Вызывает AddSceneObject(RootSceneActor, false)
457   Вызывает UE::Dataflow::PauseSkeletonAnimation(PreviewActor)
460 Записывает в bPreviewSceneDirty значение true
463 Вызывает BindSceneSelection()
465 Вызывает SetPreviewLOD(PreviewLOD)
```

<a id="sym-132446"></a>

## FDataflowSimulationScene::CreateSimulationScene::__anonb996f2400302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 434 · function

```
FDataflowSimulationScene::CreateSimulationScene::__anonb996f2400302(UActorComponent* ActorComponent)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Вызывает AddSceneObject(ActorComponent, false)
```

<a id="sym-132447"></a>

## FDataflowSimulationScene::RecordSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 468 · function

```
void FDataflowSimulationScene::RecordSimulationCache()
```

AST · строки 468–493

```
470 Если (AChaosCacheManager* CacheManager = Cast<AChaosCacheManager>(RootSceneActor))
472   Если (SceneDescription->CacheParams.bAsyncCaching)
474     Если (SimulationGenerator.IsValid())
476       Вызывает SimulationGenerator->RequestGeneratorAction(UE::Dataflow::EDataflowGeneratorActions::StartGenerate)
477       Вызывает SetSimulationLocked(true, false)
480   Иначе
482     Записывает в bIsRecordingCache значение true
483     Вызывает SetSimulationLocked(false, false)
485     Записывает в SimulationTime значение TimeRange[0] - DeltaTime
486     Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(true)
488     Записывает в CacheManager->CacheMode значение ECacheMode::Record
489     Вызывает CacheManager->SetObservedComponentProperties(CacheManager->CacheMode)
490     Вызывает CacheManager->BeginEvaluate()
```

<a id="sym-132448"></a>

## FDataflowSimulationScene::UpdateSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 495 · function

```
void FDataflowSimulationScene::UpdateSimulationCache()
```

AST · строки 495–531

```
497 Если (AChaosCacheManager* CacheManager = Cast<AChaosCacheManager>(RootSceneActor))
499   Если (!bIsRecordingCache)
501     Если (bIsSimulationLocked)
507       Объявляет — const float ScrollBarTime = SimulationTime - TimeRange[0] + DeltaTime;
508       Если (ScrollBarTime != CacheManager->StartTime)
510         Вызывает CacheManager->SetStartTime(ScrollBarTime)
514   Иначе
516     Обновляет SimulationTime операцией += с DeltaTime
517     Если (SimulationTime >= TimeRange[1]+UE_SMALL_NUMBER)
519       Записывает в bIsRecordingCache значение false
520       Вызывает SetSimulationLocked(true, false)
522       Вызывает CacheManager->EndEvaluate()
523       Вызывает GetWorld()->GetSubsystem<UDataflowSimulationManager>()->SetSimulationEnabled(false)
525       Записывает в CacheManager->CacheMode значение ECacheMode::None
526       Вызывает CacheManager->SetObservedComponentProperties(CacheManager->CacheMode)
527       Вызывает CacheManager->BeginEvaluate()
```

<a id="sym-132449"></a>

## FDataflowSimulationScene::SetTimeRange

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 533 · function

```
void FDataflowSimulationScene::SetTimeRange(const FVector2f & NewTimeRange)
```

AST · строки 533–540

```
535 Записывает в TimeRange значение NewTimeRange
536 Если (SceneDescription)
538   Записывает в SceneDescription->CacheParams.TimeRange значение NewTimeRange
```

<a id="sym-132450"></a>

## FDataflowSimulationScene::SetPreviewLOD

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 542 · function

```
void FDataflowSimulationScene::SetPreviewLOD(int32 InLOD)
```

AST · строки 542–557

```
544 Записывает в CurrentPreviewLOD значение InLOD
546 Если (PreviewActor)
548   Вызывает PreviewActor->ForEachComponent<UActorComponent>(true, [this](UActorComponent* Component) { if (ILODSyncInterface* const LODInterface = Cast<ILODSyncInterface>(Component)) { LODInterface->SetForceStreamedLOD(CurrentPreviewLOD); LODInterface->SetForceRenderedLOD(CurrentPreviewLOD); } })
```

<a id="sym-132451"></a>

## FDataflowSimulationScene::SetPreviewLOD::__anonb996f2400402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 549 · function

```
FDataflowSimulationScene::SetPreviewLOD::__anonb996f2400402(UActorComponent* Component)
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [this]
550 Если (ILODSyncInterface* const LODInterface = Cast<ILODSyncInterface>(Component))
552   Вызывает LODInterface->SetForceStreamedLOD(CurrentPreviewLOD)
553   Вызывает LODInterface->SetForceRenderedLOD(CurrentPreviewLOD)
```

<a id="sym-132452"></a>

## FDataflowSimulationScene::GetPreviewLOD

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 559 · function

```
int32 FDataflowSimulationScene::GetPreviewLOD() const
```

AST · строки 559–562

```
561 Возвращает CurrentPreviewLOD
```

<a id="sym-132453"></a>

## FDataflowSimulationScene::GetBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 564 · function

```
FBox FDataflowSimulationScene::GetBoundingBox() const
```

AST · строки 564–609

```
566 Объявляет — FBox SceneBounds(ForceInitToZero);
567 Если (DataflowModeManager.IsValid())
569   Объявляет — USelection* const SelectedComponents = DataflowModeManager->GetSelectedComponents();
571   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
572   Объявляет — const int32 NumSelected = SelectedComponents? SelectedComponents->GetSelectedObjects(SelectedObjects): 0;
574   Если (NumSelected > 0)
576     Перебор — for (const TWeakObjectPtr<const UObject> SelectedObject : SelectedObjects)
578       Если (const UPrimitiveComponent* const SelectedComponent = Cast<const UPrimitiveComponent>(SelectedObject))
581         Объявляет — const UBillboardComponent* BillboardComponent = Cast<UBillboardComponent>(SelectedComponent);
582         Если (BillboardComponent == nullptr)
584           Обновляет SceneBounds операцией += с SelectedComponent->Bounds.GetBox()
591   Объявляет — const bool bInvalidBounds = SceneBounds.GetExtent().IsNearlyZero(UE_SMALL_NUMBER);
592   Если (bInvalidBounds && PreviewActor)
594     Если (PreviewActor)
596       Вызывает PreviewActor->ForEachComponent<UPrimitiveComponent>(true, [this, &SceneBounds](UPrimitiveComponent* PrimComponent) { // Ignore billboard ones as they have a very large bounds (-256, 256) const UBillboardComponent* BillboardComponent = Cast<UBillboardComponent>(PrimComponent); if (BillboardComponent == nullptr) { SceneBounds += PrimComponent->Bounds.GetBox(); } })
608 Возвращает SceneBounds
```

<a id="sym-132454"></a>

## FDataflowSimulationScene::GetBoundingBox::__anonb996f2400502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 597 · function

```
FDataflowSimulationScene::GetBoundingBox::__anonb996f2400502(UPrimitiveComponent* PrimComponent)
```

Лямбда AST · строки 597–604

```
596 Захват лямбды — [this, &SceneBounds]
599 Объявляет — const UBillboardComponent* BillboardComponent = Cast<UBillboardComponent>(PrimComponent);
600 Если (BillboardComponent == nullptr)
602   Обновляет SceneBounds операцией += с PrimComponent->Bounds.GetBox()
```

<a id="sym-132455"></a>

## FDataflowSimulationScene::TickDataflowScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 611 · function

```
void FDataflowSimulationScene::TickDataflowScene(const float DeltaSeconds)
```

AST · строки 611–638

```
613 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
615   Если (const TObjectPtr<UDataflow> DataflowGraph = EditorContent->GetDataflowAsset())
617     Если (!bIsSimulationLocked && (UE::Dataflow::ShouldResetWorld(DataflowGraph, GetWorld(), LastTimeStamp) || EditorContent->IsSimulationDirty()))
619       Вызывает EditorContent->OnContentDataChanged.Broadcast(PreviewActor)
624   Вызывает UpdateSimulationCache()
627   Вызывает UE::Dataflow::UpdateSkeletonAnimation(PreviewActor, SimulationTime)
630   Объявляет — const float ElapsedTime = bIsRecordingCache ? DeltaTime : DeltaSeconds;
633   Если (ElapsedTime > 0.0f)
635     Вызывает GetWorld()->Tick(ELevelTick::LEVELTICK_All, ElapsedTime)
```

<a id="sym-132456"></a>

## FDataflowSimulationScene::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 640 · function

```
void FDataflowSimulationScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 640–646

```
642 Вызывает FDataflowPreviewSceneBase::AddReferencedObjects(Collector)
644 Вызывает Collector.AddReferencedObject(SceneDescription)
645 Вызывает Collector.AddReferencedObject(PreviewActor)
```

<a id="sym-132457"></a>

## FDataflowSimulationScene::SceneDescriptionPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 648 · function

```
void FDataflowSimulationScene::SceneDescriptionPropertyChanged(const FName & PropertyName)
```

AST с фрагментами · строки 648–729

```
650 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSimulationSceneDescription, CacheParams))
652   Если (SimulationGenerator)
654     Вызывает SimulationGenerator->SetCacheParams(SceneDescription->CacheParams)
657 Иначе
657   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSimulationSceneDescription, CacheAsset))
659     Если (SimulationGenerator)
661       Вызывает SimulationGenerator->SetCacheAsset(SceneDescription->CacheAsset)
664 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
674 Объявляет — else if(PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSimulationSceneDescription, BlueprintTransform))
676 Если (SimulationGenerator)
678   Вызывает SimulationGenerator->SetBlueprintTransform(SceneDescription->BlueprintTransform)
681 Объявляет — else if(PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSimulationSceneDescription, BlueprintVariables))
683 Вызывает WritePreviewPropertiesToDataflowOwner()
684 Если (SimulationGenerator)
686   Вызывает SimulationGenerator->SetBlueprintVariables(SceneDescription->BlueprintVariables)
689 Если (GetEditorContent())
691   Если (UDataflow* DataflowAsset = GetEditorContent()->GetDataflowAsset())
693     Ветка препроцессора — #if WITH_EDITORONLY_DATA
694       Записывает в DataflowAsset->PreviewCacheParams значение SceneDescription->CacheParams
695       Записывает в DataflowAsset->PreviewCacheAsset значение {}
696       Если (SceneDescription->CacheAsset && SceneDescription->CacheAsset->IsAsset())
698         Записывает в DataflowAsset->PreviewCacheAsset значение SceneDescription->CacheAsset
700       Записывает в DataflowAsset->PreviewBlueprintClass значение SceneDescription->GetBlueprintClass()
701       Записывает в DataflowAsset->PreviewBlueprintTransform значение SceneDescription->BlueprintTransform
702       Записывает в DataflowAsset->PreviewGeometryCacheAsset значение SceneDescription->GeometryCacheAsset
703       Записывает в DataflowAsset->PreviewEmbeddedSkeletalMesh значение SceneDescription->EmbeddedSkeletalMesh
704       Записывает в DataflowAsset->PreviewEmbeddedStaticMesh значение SceneDescription->EmbeddedStaticMesh
705       Вызывает DataflowAsset->MarkPackageDirty()
711 Вызывает ResetSimulationScene()
714 Вызывает CreateSimulationScene()
716 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSimulationSceneDescription, CacheParams))
721   Вызывает BroadcastTimeRangeUpdated()
723 Иначе
727   Вызывает UpdateTimelinedataFromAnimations()
```

<a id="sym-132458"></a>

## FDataflowSimulationScene::ReadPreviewPropertiesFromDataflowOwner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 731 · function

```
void FDataflowSimulationScene::ReadPreviewPropertiesFromDataflowOwner()
```

AST · строки 731–744

```
733 Если (SceneDescription)
735   Если (const UDataflowBaseContent* const EditorContent = GetEditorContent())
737     Если (const IDataflowInstanceInterface* const DataflowInstanceInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(EditorContent->GetDataflowOwner()))
739       Объявляет — const FDataflowInstance& DataflowInstance = DataflowInstanceInterface->GetDataflowInstance();
740       Вызывает SceneDescription->BlueprintVariables.CopyMatchingValuesByName(DataflowInstance.GetPreviewBlueprintVariableOverrides())
```

<a id="sym-132459"></a>

## FDataflowSimulationScene::WritePreviewPropertiesToDataflowOwner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 746 · function

```
void FDataflowSimulationScene::WritePreviewPropertiesToDataflowOwner() const
```

AST · строки 746–761

```
748 Если (SceneDescription)
750   Если (const UDataflowBaseContent* const EditorContent = GetEditorContent())
752     Объявляет — UObject* const DataflowOwner = EditorContent->GetDataflowOwner();
753     Если (IDataflowInstanceInterface* const DataflowInstanceInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(DataflowOwner))
755       Объявляет — FDataflowInstance& DataflowInstance = DataflowInstanceInterface->GetDataflowInstance();
756       Записывает в DataflowInstance.GetPreviewBlueprintVariableOverrides() значение SceneDescription->BlueprintVariables
757       Вызывает DataflowOwner->MarkPackageDirty()
```

<a id="sym-132460"></a>

## UDataflowSimulationSceneDescription::GenerateGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 763 · function

```
void UDataflowSimulationSceneDescription::GenerateGeometryCache()
```

AST · строки 763–835

```
765 Если (!bIsGeometryCacheOutputSupported)
767   Объявляет — const FText Title = LOCTEXT("DataflowEditor_GenerateGeometryCache_Title", "Dataflow Editor");
768   Объявляет — const FText Message = LOCTEXT("DataflowEditor_GenerateGeometryCache_Message", "Writing to a geometry cache is not supported for this type of asset");
769   Объявляет — constexpr float MessageDuration = 5.f;
770   Вызывает DataflowSimulationScene::Private::ShowErrorToastMessage(Title, Message, MessageDuration)
772   Завершает вызов без значения
775 Вызывает SimulationScene->ResetSimulationScene()
776 Вызывает SimulationScene->CreateSimulationScene()
777 Объявляет — const int32 NumFrames = SimulationScene->GetNumFrames();
778 Объявляет — float Time = 0;
779 Объявляет — TObjectPtr<AActor> GetRootActor = SimulationScene->GetRootActor();
780 Объявляет — TObjectPtr<AActor> PreviewActor = SimulationScene->GetPreviewActor();
781 Объявляет — const bool UseSkeletalMesh = EmbeddedSkeletalMesh != nullptr;
782 Объявляет — const bool UseStaticMesh = EmbeddedStaticMesh != nullptr;
783 Если (CacheAsset && GeometryCacheAsset && GetRootActor && (UseSkeletalMesh || UseStaticMesh))
785   Объявляет — IDataflowGeometryCachable* GeometryCachable = nullptr;
787   Вызывает RenderPositions.SetNum(NumFrames)
788   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
789   Вызывает PreviewActor->GetComponents(PrimComponents)
790   Перебор — for (UPrimitiveComponent* PrimComponent : PrimComponents)
792     Записывает в GeometryCachable значение Cast<IDataflowGeometryCachable>(PrimComponent)
793     Если (GeometryCachable)
795       Выходит из ближайшего цикла или switch — break;
798   Если (!GeometryCachable)
800     Вызывает UE_LOGF(LogDataflowSimulationGeometryCache, Error, "No GeometryCachable Component in the Preview Actor")
801     Завершает вызов без значения
803   Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
805     Вызывает Cast<AChaosCacheManager>(GetRootActor)->SetStartTime(Time)
806     Если (UseSkeletalMesh)
808       Записывает в RenderPositions[Frame] значение GeometryCachable->GetGeometryCachePositions(EmbeddedSkeletalMesh)
810     Иначе
812       Записывает в RenderPositions[Frame] значение GeometryCachable->GetGeometryCachePositions(EmbeddedStaticMesh)
814     Обновляет Time операцией += с SimulationScene->GetDeltaTime()
816   Если (UseSkeletalMesh)
818     Объявляет — TOptional<TArray<int32>> OptionalMap = GeometryCachable->GetMeshImportVertexMap(*EmbeddedSkeletalMesh);
819     Если (!OptionalMap)
821       Вызывает UE_LOGF(LogDataflowSimulationGeometryCache, Error, "Failed to get MeshImportVertexMap for the skeletal mesh. See the log for more info.")
822       Завершает вызов без значения
824     Объявляет — const TArray<int32>& Map = OptionalMap.GetValue();
825     Объявляет — TArray<uint32> ImportedVertexNumbers = TArray<uint32>(reinterpret_cast<const uint32*>(Map.GetData()), Map.Num());
826     Вызывает UE::DataflowSimulationGeometryCache::SaveGeometryCache(*GeometryCacheAsset, float(CacheParams.FrameRate), *EmbeddedSkeletalMesh, ImportedVertexNumbers, RenderPositions)
828   Иначе
830     Вызывает UE::DataflowSimulationGeometryCache::SaveGeometryCache(*GeometryCacheAsset, float(CacheParams.FrameRate), *EmbeddedStaticMesh, RenderPositions)
833   Вызывает UE::DataflowSimulationGeometryCache::SavePackage(*GeometryCacheAsset)
```

<a id="sym-132461"></a>

## UE::Dataflow::Private::CreateOrLoad

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 840 · function

```
T * UE::Dataflow::Private::CreateOrLoad(const FString & PackageName)
```

AST · строки 840–856

```
842 Объявляет — const FName AssetName(FPackageName::GetLongPackageAssetName(PackageName));
843 Если (UPackage* const Package = CreatePackage(*PackageName))
845   Вызывает LoadPackage(nullptr, *PackageName, LOAD_Quiet | LOAD_EditorOnly)
846   Объявляет — T* Asset = FindObject<T>(Package, *AssetName.ToString());
847   Если (!Asset)
849     Записывает в Asset значение NewObject<T>(Package, *AssetName.ToString(), RF_Public | RF_Standalone | RF_Transactional)
850     Вызывает Asset->MarkPackageDirty()
851     Вызывает FAssetRegistryModule::AssetCreated(Asset)
853   Возвращает Asset
855 Возвращает nullptr
```

<a id="sym-132462"></a>

## UE::Dataflow::Private::NewGeometryCacheDialog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 858 · function

```
TObjectPtr<UGeometryCache> UE::Dataflow::Private::NewGeometryCacheDialog(const UObject * NamingAsset=nullptr)
```

AST · строки 858–891

```
860 Объявляет — FSaveAssetDialogConfig Config;
862 Если (NamingAsset)
864   Объявляет — const FString PackageName = NamingAsset->GetOutermost()->GetName();
865   Записывает в Config.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
866   Записывает в Config.DefaultAssetName значение FString::Printf(TEXT("GeometryCache_%s"), *NamingAsset->GetName())
868 Вызывает Config.AssetClassNames.Add(UGeometryCache::StaticClass()->GetClassPathName())
869 Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
870 Записывает в Config.DialogTitleOverride значение LOCTEXT("ExportGeometryCacheDialogTitle", "Export Geometry Cache As")
873 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
875 Ветка препроцессора — #if WITH_EDITOR
876   Объявляет — FString NewPackageName;
877   Объявляет — FText OutError;
878   Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
880     Объявляет — const FString AssetPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(Config);
881     Если (AssetPath.IsEmpty())
883       Возвращает nullptr
885     Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetPath)
887   Возвращает CreateOrLoad<UGeometryCache>(NewPackageName)
888   Ветка препроцессора — #else
889     Возвращает nullptr
```

<a id="sym-132463"></a>

## UDataflowSimulationSceneDescription::NewGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 894 · function

```
void UDataflowSimulationSceneDescription::NewGeometryCache()
```

AST · строки 894–908

```
896 Если (!bIsGeometryCacheOutputSupported)
898   Объявляет — const FText Title = LOCTEXT("DataflowEditor_NewGeometryCache_Title", "Dataflow Editor");
899   Объявляет — const FText Message = LOCTEXT("DataflowEditor_NewGeometryCache_Message", "Writing to a geometry cache is not supported for this type of asset");
900   Объявляет — constexpr float MessageDuration = 5.f;
901   Вызывает DataflowSimulationScene::Private::ShowErrorToastMessage(Title, Message, MessageDuration)
903   Завершает вызов без значения
906 Объявляет — const UObject* const NamingAsset = CacheAsset? CacheAsset.Get() : nullptr;
907 Записывает в GeometryCacheAsset значение UE::Dataflow::Private::NewGeometryCacheDialog(NamingAsset)
```

<a id="sym-132464"></a>

## UDataflowSimulationSceneDescription::SetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 910 · function

```
void UDataflowSimulationSceneDescription::SetSimulationScene(FDataflowSimulationScene * InSimulationScene)
```

Выполняет присваивание SimulationScene из InSimulationScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 910–913

```
912 Записывает в SimulationScene значение InSimulationScene
```

<a id="sym-132465"></a>

## UDataflowSimulationSceneDescription::SetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 915 · function

```
void UDataflowSimulationSceneDescription::SetBlueprintClass(TSubclassOf<AActor> InBlueprintClass)
```

AST с фрагментами · строки 915–925

```
917 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (BlueprintClass != InBlueprintClass)
920 Вызывает OnBlueprintClassPreChanged()
921 Записывает в BlueprintClass значение InBlueprintClass
922 Вызывает OnBlueprintClassPostChanged()
924 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-132466"></a>

## UDataflowSimulationSceneDescription::GetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 927 · function

```
const TSubclassOf<AActor> & UDataflowSimulationSceneDescription::GetBlueprintClass() const
```

Границы Ctags с фрагментами · строки 927–932

```
929 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BlueprintClass;
931 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-132467"></a>

## UDataflowSimulationSceneDescription::PreEditChange

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 934 · function

```
void UDataflowSimulationSceneDescription::PreEditChange(FProperty * PropertyAboutToChange)
```

AST с фрагментами · строки 934–944

```
936 Вызывает Super::PreEditChange(PropertyAboutToChange)
938 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-132468"></a>

## UDataflowSimulationSceneDescription::PostEditChangeProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 946 · function

```
void UDataflowSimulationSceneDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 946–963

```
948 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
950 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
957 Если (SimulationScene)
959   Вызывает SimulationScene->SceneDescriptionPropertyChanged(PropertyChangedEvent.GetMemberPropertyName())
962 Вызывает DataflowSimulationSceneDescriptionChanged.Broadcast()
```

<a id="sym-132469"></a>

## UDataflowSimulationSceneDescription::PostTransacted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 965 · function

```
void UDataflowSimulationSceneDescription::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 965–978

```
967 Вызывает Super::PostTransacted(TransactionEvent)
970 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionEvent.HasPropertyChanges())
972   Объявляет — const TArray<FName>& PropertyNames = TransactionEvent.GetChangedProperties();
973   Перебор — for (const FName& PropertyName : PropertyNames)
975     Вызывает SimulationScene->SceneDescriptionPropertyChanged(PropertyName)
```

<a id="sym-132470"></a>

## UDataflowSimulationSceneDescription::BeginDestroy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 980 · function

```
void UDataflowSimulationSceneDescription::BeginDestroy()
```

AST · строки 980–984

```
982 Вызывает Super::BeginDestroy()
983 Вызывает UnregisterOnBlueprintCompiledDelegate()
```

<a id="sym-132471"></a>

## UDataflowSimulationSceneDescription::OnBlueprintClassPreChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 986 · function

```
void UDataflowSimulationSceneDescription::OnBlueprintClassPreChanged()
```

Передаёт управление UnregisterOnBlueprintCompiledDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 986–989

```
988 Вызывает UnregisterOnBlueprintCompiledDelegate()
```

<a id="sym-132472"></a>

## UDataflowSimulationSceneDescription::OnBlueprintClassPostChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 991 · function

```
void UDataflowSimulationSceneDescription::OnBlueprintClassPostChanged()
```

AST · строки 991–997

```
993 Объявляет — const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetBlueprintClass());
994 Объявляет — UBlueprint* const Blueprint = BlueprintGeneratedClass ? Cast<UBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy) : nullptr;
995 Вызывает UpdateBlueprintVariables(Blueprint)
996 Вызывает RegisterOnBlueprintCompiledDelegate()
```

<a id="sym-132473"></a>

## UDataflowSimulationSceneDescription::UpdateBlueprintVariables

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 999 · function

```
void UDataflowSimulationSceneDescription::UpdateBlueprintVariables(UBlueprint * Blueprint)
```

AST · строки 999–1030

```
1001 Вызывает BlueprintVariables.Reset()
1002 Если (const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Blueprint ? Cast<UBlueprintGeneratedClass>(Blueprint->GeneratedClass) : nullptr)
1004   Объявляет — const UObject* const ClassDefaultObject = BlueprintGeneratedClass->GetDefaultObject();
1005   Перебор — for (const FBPVariableDescription& BPVariableDescription : Blueprint->NewVariables)
1007     Если (BPVariableDescription.HasMetaData("BlueprintPrivate") && BPVariableDescription.GetMetaData("BlueprintPrivate") == TEXT("true"))
1010       Переходит к следующей итерации — continue;
1013     Если (const FProperty* const Property = BlueprintGeneratedClass->FindPropertyByName(BPVariableDescription.VarName))
1015       Объявляет — const FName VarGuidAsName(BPVariableDescription.VarGuid.ToString());
1016       Вызывает BlueprintVariables.AddProperty(VarGuidAsName, Property)
1018       Если (ClassDefaultObject)
1020         Вызывает BlueprintVariables.SetValue(VarGuidAsName, Property, ClassDefaultObject)
1026 Если (SimulationScene)
1028   Вызывает SimulationScene->ReadPreviewPropertiesFromDataflowOwner()
```

<a id="sym-132474"></a>

## UDataflowSimulationSceneDescription::RegisterOnBlueprintCompiledDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 1032 · function

```
void UDataflowSimulationSceneDescription::RegisterOnBlueprintCompiledDelegate()
```

AST · строки 1032–1042

```
1034 Если (const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetBlueprintClass()))
1036   Если (UBlueprint* const Blueprint = Cast<UBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy))
1038     Вызывает Blueprint->OnCompiled().RemoveAll(this)
1039     Вызывает Blueprint->OnCompiled().AddUObject(this, &UDataflowSimulationSceneDescription::UpdateBlueprintVariables)
```

<a id="sym-132475"></a>

## UDataflowSimulationSceneDescription::UnregisterOnBlueprintCompiledDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationScene.cpp, строка 1044 · function

```
void UDataflowSimulationSceneDescription::UnregisterOnBlueprintCompiledDelegate()
```

AST · строки 1044–1053

```
1046 Если (const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetBlueprintClass()))
1048   Если (UBlueprint* const Blueprint = Cast<UBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy))
1050     Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-132476"></a>

## SDataflowSimulationViewport::SDataflowSimulationViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 26 · function

```
SDataflowSimulationViewport::SDataflowSimulationViewport()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-132477"></a>

## SDataflowSimulationViewport::GetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 30 · function

```
const TSharedPtr<FDataflowSimulationScene> & SDataflowSimulationViewport::GetSimulationScene() const
```

Границы Ctags · строки 30–34

```
32 Объявляет — const TSharedPtr<FDataflowSimulationViewportClient> DataflowClient = StaticCastSharedPtr<FDataflowSimulationViewportClient>(Client);
33 Возвращает DataflowClient->GetDataflowEditorToolkit().Pin()->GetSimulationScene()
```

<a id="sym-132478"></a>

## SDataflowSimulationViewport::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 36 · function

```
void SDataflowSimulationViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 36–65

```
38 Объявляет — SAssetEditorViewport::FArguments ParentArgs;
39 Записывает в ParentArgs._EditorViewportClient значение InArgs._ViewportClient
40 Вызывает SAssetEditorViewport::Construct(ParentArgs, InViewportConstructionArgs)
41 Вызывает Client->VisibilityDelegate.BindSP(this, &SDataflowSimulationViewport::IsVisible)
43 Если (static_cast<FDataflowSimulationScene*>(Client->GetPreviewScene())->CanRunSimulation())
45   Объявляет — TWeakPtr<FDataflowSimulationScene> SimulationScene = GetSimulationScene();
47   Операция — ViewportOverlay->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .FillWidth(1) .Padding(10.0f, 40.0f) [ // Display text SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text(this, &SDataflowSimulationViewport::GetDisplayString) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimViewport.MessageText")) ] ]
```

<a id="sym-132479"></a>

## SDataflowSimulationViewport::GetDisplayString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 67 · function

```
FText SDataflowSimulationViewport::GetDisplayString() const
```

AST · строки 67–90

```
69 Объявляет — using namespace UE::Dataflow;
71 Объявляет — auto ConcatenateLine = [](const FText& InText, const FText& InNewLine)->FText { if (InText.IsEmpty()) { return InNewLine; } return FText::Format(LOCTEXT("ViewportTextNewlineFormatter", "{0}\n{1}"), InText, InNewLine); };
80 Объявляет — FText DisplayText;
82 Объявляет — const TMap<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualizations = FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations();
83 Перебор — for (const TPair<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualization : Visualizations)
85   Объявляет — FText Text = Visualization.Value->GetDisplayString(GetSimulationScene().Get());
86   Записывает в DisplayText значение ConcatenateLine(DisplayText, Text)
89 Возвращает DisplayText
```

<a id="sym-132480"></a>

## SDataflowSimulationViewport::GetDisplayString::__anon7f93f4120102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 72 · function

```
FText SDataflowSimulationViewport::GetDisplayString::__anon7f93f4120102(const FText& InText, const FText& InNewLine)
```

Лямбда AST · строки 72–78

```
71 Захват лямбды — []
73 Если (InText.IsEmpty())
75   Возвращает InNewLine
77 Возвращает FText::Format(LOCTEXT("ViewportTextNewlineFormatter", "{0}\n{1}"), InText, InNewLine)
```

<a id="sym-132481"></a>

## SDataflowSimulationViewport::BuildViewportToolbar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 92 · function

```
TSharedPtr<SWidget> SDataflowSimulationViewport::BuildViewportToolbar()
```

AST · строки 92–146

```
94 Объявляет — const FName ToolbarName = "Dataflow.SimulationViewportToolbar";
96 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
98   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
99   Записывает в Menu->StyleName значение "ViewportToolbar"
101   Вызывает Menu->AddSection("Left")
104   Объявляет — FToolMenuSection& RightSection = Menu->AddSection("Right");
105   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
107   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu( UE::UnrealEd::FViewportCameraMenuOptions() .ShowCameraMovement() .ShowLensControls() ))
112   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
113   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
114   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
116   Вызывает RightSection.AddDynamicEntry("ViewAndVisualization", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& Section) { BuildVisualizationMenu(Section); }))
124   Вызывает RightSection.AddDynamicEntry("DynamicLOD", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>()) { TWeakPtr<SDataflowSimulationViewport> SimulationViewport = StaticCastWeakPtr<SDataflowSimulationViewport>(Context->Viewport); Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(SimulationViewport)); } }))
136 Объявляет — FToolMenuContext Context;
138 Вызывает Context.AppendCommandList(GetCommandList())
139 Вызывает Context.AddExtender(GetExtenders())
141 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
142 Вызывает Context.AddObject(ContextObject)
145 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-132482"></a>

## SDataflowSimulationViewport::BuildViewportToolbar::__anon7f93f4120202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 117 · function

```
SDataflowSimulationViewport::BuildViewportToolbar::__anon7f93f4120202(FToolMenuSection& Section)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Вызывает BuildVisualizationMenu(Section)
```

<a id="sym-132483"></a>

## SDataflowSimulationViewport::BuildViewportToolbar::__anon7f93f4120302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 125 · function

```
SDataflowSimulationViewport::BuildViewportToolbar::__anon7f93f4120302(FToolMenuSection& Section)
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — []
126 Если (UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>())
128   Объявляет — TWeakPtr<SDataflowSimulationViewport> SimulationViewport = StaticCastWeakPtr<SDataflowSimulationViewport>(Context->Viewport);
129   Вызывает Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(SimulationViewport))
```

<a id="sym-132484"></a>

## SDataflowSimulationViewport::BuildVisualizationMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 148 · function

```
void SDataflowSimulationViewport::BuildVisualizationMenu(FToolMenuSection & MenuSection)
```

AST · строки 148–174

```
150 Если (UUnrealEdViewportToolbarContext* Context = MenuSection.FindContext<UUnrealEdViewportToolbarContext>())
152   Вызывает MenuSection.AddSubMenu( "Visualization", LOCTEXT("VisualizationSubmenuLabel", "Visualization"), LOCTEXT("VisualizationSubmenuTooltip", "Controls visualization options"), FNewMenuDelegate::CreateLambda([WeakViewport = Context->Viewport](FMenuBuilder& Menu) { if (const TSharedPtr<SDataflowSimulationViewport> Viewport = StaticCastSharedPtr<SDataflowSimulationViewport>(WeakViewport.Pin())) { if (const TSharedPtr<FEditorViewportClient> ViewportClient = Viewport->GetViewportClient()) { for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowSimulationVisualization>>& Visualization : UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations()) { Visualization.Value->ExtendSimulationVisualizationMenu(StaticCastSharedPtr<FDataflowSimulationViewportClient>(ViewportClient), Menu); } } } }), /*bInopenSubMenuOnClick*/ false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "DetailsView.ViewOptions"), /*bShouldCloseWindowAfterMenuSelection*/ false )
```

<a id="sym-132485"></a>

## SDataflowSimulationViewport::BuildVisualizationMenu::__anon7f93f4120402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 157 · function

```
SDataflowSimulationViewport::BuildVisualizationMenu::__anon7f93f4120402(FMenuBuilder& Menu)
```

Лямбда AST · строки 157–168

```
156 Захват лямбды — [WeakViewport = Context->Viewport]
158 Если (const TSharedPtr<SDataflowSimulationViewport> Viewport = StaticCastSharedPtr<SDataflowSimulationViewport>(WeakViewport.Pin()))
160   Если (const TSharedPtr<FEditorViewportClient> ViewportClient = Viewport->GetViewportClient())
162     Перебор — for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowSimulationVisualization>>& Visualization : UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations())
164       Вызывает Visualization.Value->ExtendSimulationVisualizationMenu(StaticCastSharedPtr<FDataflowSimulationViewportClient>(ViewportClient), Menu)
```

<a id="sym-132486"></a>

## SDataflowSimulationViewport::CreatePreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 177 · function

```
TSharedPtr<IPreviewProfileController> SDataflowSimulationViewport::CreatePreviewProfileController()
```

AST · строки 177–198

```
179 Объявляет — TSharedPtr<FDataflowSimulationSceneProfileIndexStorage> ProfileIndexStorage;
181 Если (const TSharedPtr<FDataflowSimulationViewportClient> ViewportClient = StaticCastSharedPtr<FDataflowSimulationViewportClient>(GetViewportClient()))
183   Если (ViewportClient->GetDataflowEditorToolkit().IsValid())
185     Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = ViewportClient->GetDataflowEditorToolkit().Pin())
187       Записывает в ProfileIndexStorage значение Toolkit->GetSimulationSceneProfileIndexStorage()
192 Если (!ProfileIndexStorage)
194   Записывает в ProfileIndexStorage значение MakeShared<FDataflowSimulationSceneProfileIndexStorage>(GetSimulationScene())
197 Возвращает MakeShared<FDataflowPreviewProfileController>(ProfileIndexStorage)
```

<a id="sym-132487"></a>

## SDataflowSimulationViewport::OnFocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 200 · function

```
void SDataflowSimulationViewport::OnFocusViewportToSelection()
```

AST · строки 200–207

```
202 Если (const FDataflowPreviewSceneBase* PreviewScene = static_cast<FDataflowPreviewSceneBase*>(Client->GetPreviewScene()))
204   Объявляет — const FBox SceneBoundingBox = PreviewScene->GetBoundingBox();
205   Вызывает Client->FocusViewportOnBox(SceneBoundingBox)
```

<a id="sym-132488"></a>

## SDataflowSimulationViewport::GetEdMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 209 · function

```
UDataflowEditorMode * SDataflowSimulationViewport::GetEdMode() const
```

AST · строки 209–219

```
211 Если (const FEditorModeTools* const EditorModeTools = Client->GetModeTools())
213   Если (UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(EditorModeTools->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
215     Возвращает DataflowEdMode
218 Возвращает nullptr
```

<a id="sym-132489"></a>

## SDataflowSimulationViewport::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 221 · function

```
void SDataflowSimulationViewport::BindCommands()
```

Передаёт управление SAssetEditorViewport::BindCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает SAssetEditorViewport::BindCommands()
```

<a id="sym-132490"></a>

## SDataflowSimulationViewport::IsVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 226 · function

```
bool SDataflowSimulationViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–230

```
229 Возвращает ViewportWidget.IsValid()
```

<a id="sym-132491"></a>

## SDataflowSimulationViewport::GetViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 232 · function

```
TSharedRef<class SEditorViewport> SDataflowSimulationViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает SharedThis(this)
```

<a id="sym-132492"></a>

## SDataflowSimulationViewport::GetExtenders

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 237 · function

```
TSharedPtr<FExtender> SDataflowSimulationViewport::GetExtenders() const
```

AST · строки 237–241

```
239 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
240 Возвращает Result
```

<a id="sym-132493"></a>

## SDataflowSimulationViewport::OnFloatingButtonClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 243 · function

```
void SDataflowSimulationViewport::OnFloatingButtonClicked()
```

AST · строки 243–245

```
244 Пустое тело функции.
```

<a id="sym-132494"></a>

## SDataflowSimulationViewport::GetCurrentLOD

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 247 · function

```
int32 SDataflowSimulationViewport::GetCurrentLOD() const
```

AST · строки 247–254

```
249 Если (TSharedPtr<FDataflowSimulationScene> SimScene = GetSimulationScene())
251   Возвращает SimScene->GetPreviewLOD()
253 Возвращает -1
```

<a id="sym-132495"></a>

## SDataflowSimulationViewport::GetLODCount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 256 · function

```
int32 SDataflowSimulationViewport::GetLODCount() const
```

AST · строки 256–273

```
258 Объявляет — int32 MaxNumLODs = 0;
259 Если (const TSharedPtr<const FDataflowSimulationScene>& SimScene = GetSimulationScene())
261   Если (const AActor* const PreviewActor = SimScene->GetPreviewActor())
263     Вызывает PreviewActor->ForEachComponent<UActorComponent>(true, [&MaxNumLODs](UActorComponent* Component) { if (const ILODSyncInterface* const LODInterface = Cast<ILODSyncInterface>(Component)) { MaxNumLODs = FMath::Max(MaxNumLODs, LODInterface->GetNumSyncLODs()); } })
272 Возвращает MaxNumLODs
```

<a id="sym-132496"></a>

## SDataflowSimulationViewport::GetLODCount::__anon7f93f4120502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 264 · function

```
SDataflowSimulationViewport::GetLODCount::__anon7f93f4120502(UActorComponent* Component)
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [&MaxNumLODs]
265 Если (const ILODSyncInterface* const LODInterface = Cast<ILODSyncInterface>(Component))
267   Записывает в MaxNumLODs значение FMath::Max(MaxNumLODs, LODInterface->GetNumSyncLODs())
```

<a id="sym-132497"></a>

## SDataflowSimulationViewport::IsLODSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 275 · function

```
bool SDataflowSimulationViewport::IsLODSelected(int32 LODIndex) const
```

AST · строки 275–282

```
277 Если (TSharedPtr<FDataflowSimulationScene> SimScene = GetSimulationScene())
279   Возвращает SimScene->GetPreviewLOD() == LODIndex
281 Возвращает false
```

<a id="sym-132498"></a>

## SDataflowSimulationViewport::SetLODLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 284 · function

```
void SDataflowSimulationViewport::SetLODLevel(int32 LODIndex)
```

AST · строки 284–290

```
286 Если (TSharedPtr<FDataflowSimulationScene> SimScene = GetSimulationScene())
288   Возвращает SimScene->SetPreviewLOD(LODIndex)
```

<a id="sym-132499"></a>

## SDataflowSimulationViewport::GetViewMinInput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 292 · function

```
float SDataflowSimulationViewport::GetViewMinInput() const
```

AST · строки 292–295

```
294 Возвращает 0.0f
```

<a id="sym-132500"></a>

## SDataflowSimulationViewport::GetViewMaxInput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.cpp, строка 297 · function

```
float SDataflowSimulationViewport::GetViewMaxInput() const
```

AST · строки 297–300

```
299 Возвращает GetSimulationScene()->GetTimeRange()[1]-GetSimulationScene()->GetTimeRange()[0]
```

<a id="sym-132501"></a>

## SDataflowSimulationViewport::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 20 · function

```
SDataflowSimulationViewport::SLATE_BEGIN_ARGS(SDataflowSimulationViewport)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-132502"></a>

## SDataflowSimulationViewport::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 21 · prototype

```
SDataflowSimulationViewport::SLATE_ARGUMENT(TSharedPtr<FEditorViewportClient>,ViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-132503"></a>

## SDataflowSimulationViewport::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 27 · prototype

```
void SDataflowSimulationViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

[Разбор связанной реализации](symbols-0133.md#sym-132478)

<a id="sym-132504"></a>

## SDataflowSimulationViewport::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 30 · prototype

```
void SDataflowSimulationViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0133.md#sym-132489)

Комментарий исходника

```
SEditorViewport
```

<a id="sym-132505"></a>

## SDataflowSimulationViewport::IsVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 31 · prototype

```
bool SDataflowSimulationViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132490)

<a id="sym-132506"></a>

## SDataflowSimulationViewport::BuildViewportToolbar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 32 · prototype

```
TSharedPtr<SWidget> SDataflowSimulationViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0133.md#sym-132481)

<a id="sym-132507"></a>

## SDataflowSimulationViewport::CreatePreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 33 · prototype

```
TSharedPtr<IPreviewProfileController> SDataflowSimulationViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0133.md#sym-132486)

<a id="sym-132508"></a>

## SDataflowSimulationViewport::OnFocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 34 · prototype

```
void SDataflowSimulationViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132487)

<a id="sym-132509"></a>

## SDataflowSimulationViewport::GetViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 37 · prototype

```
TSharedRef<class SEditorViewport> SDataflowSimulationViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132491)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider
```

<a id="sym-132510"></a>

## SDataflowSimulationViewport::GetExtenders

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 38 · prototype

```
TSharedPtr<FExtender> SDataflowSimulationViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132492)

<a id="sym-132511"></a>

## SDataflowSimulationViewport::OnFloatingButtonClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 39 · prototype

```
void SDataflowSimulationViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0133.md#sym-132493)

<a id="sym-132512"></a>

## SDataflowSimulationViewport::GetCurrentLOD

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 42 · prototype

```
int32 SDataflowSimulationViewport::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132494)

Комментарий исходника

```
IPreviewLODController
```

<a id="sym-132513"></a>

## SDataflowSimulationViewport::GetLODCount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 43 · prototype

```
int32 SDataflowSimulationViewport::GetLODCount() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132495)

<a id="sym-132514"></a>

## SDataflowSimulationViewport::IsLODSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 44 · prototype

```
bool SDataflowSimulationViewport::IsLODSelected(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132497)

<a id="sym-132515"></a>

## SDataflowSimulationViewport::SetLODLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 45 · prototype

```
void SDataflowSimulationViewport::SetLODLevel(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0133.md#sym-132498)

<a id="sym-132516"></a>

## SDataflowSimulationViewport::GetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 48 · prototype

```
const TSharedPtr<class FDataflowSimulationScene> & SDataflowSimulationViewport::GetSimulationScene() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132477)

Комментарий исходника

```
Get the simulation scene
```

<a id="sym-132517"></a>

## SDataflowSimulationViewport::BuildVisualizationMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 51 · prototype

```
void SDataflowSimulationViewport::BuildVisualizationMenu(FToolMenuSection & MenuSection)
```

[Разбор связанной реализации](symbols-0133.md#sym-132484)

Комментарий исходника

```
Build visualisation menu
```

<a id="sym-132518"></a>

## SDataflowSimulationViewport::GetViewMinInput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 54 · prototype

```
float SDataflowSimulationViewport::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132499)

<a id="sym-132519"></a>

## SDataflowSimulationViewport::GetViewMaxInput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 55 · prototype

```
float SDataflowSimulationViewport::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132500)

<a id="sym-132520"></a>

## SDataflowSimulationViewport::GetDisplayString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 57 · prototype

```
FText SDataflowSimulationViewport::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132479)

<a id="sym-132521"></a>

## SDataflowSimulationViewport::GetEdMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewport.h, строка 59 · prototype

```
UDataflowEditorMode * SDataflowSimulationViewport::GetEdMode() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132488)

<a id="sym-132522"></a>

## FDataflowSimulationViewportClient::FDataflowSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 24 · function

```
FDataflowSimulationViewportClient::FDataflowSimulationViewportClient(FEditorModeTools * InModeTools,TWeakPtr<FDataflowSimulationScene> InDataflowSimulationScene,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget)
```

AST · строки 24–45

```
27 Инициализирует — : FDataflowEditorViewportClientBase(InModeTools, InDataflowSimulationScene, bCouldTickScene, InEditorViewportWidget) , DataflowSimulationScenePtr(InDataflowSimulationScene)
31 Вызывает OverrideNearClipPlane(KINDA_SMALL_NUMBER)
33 Вызывает EngineShowFlags.SetSelectionOutline(true)
34 Вызывает EngineShowFlags.EnableAdvancedFeatures()
36 Записывает в bEnableSceneTicking значение bCouldTickScene
38 Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
40   Записывает в FOVAngle значение Options->SimulationViewFOV
41   Записывает в ViewFOV значение FOVAngle
42   Записывает в ExposureSettings.bFixed значение Options->bSimulationViewFixedExposure
43   Вызывает SetCameraSpeedSettings(Options->SimulationCameraSpeedSettings)
```

<a id="sym-132523"></a>

## FDataflowSimulationViewportClient::~FDataflowSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 47 · function

```
FDataflowSimulationViewportClient::~FDataflowSimulationViewportClient()
```

AST · строки 47–56

```
49 Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
51   Записывает в Options->SimulationViewFOV значение FOVAngle
52   Записывает в Options->bSimulationViewFixedExposure значение ExposureSettings.bFixed
53   Записывает в Options->SimulationCameraSpeedSettings значение GetCameraSpeedSettings()
54   Вызывает Options->SaveConfig()
```

<a id="sym-132524"></a>

## FDataflowSimulationViewportClient::SetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 58 · function

```
void FDataflowSimulationViewportClient::SetDataflowEditorToolkit(TWeakPtr<FDataflowEditorToolkit> InDataflowEditorToolkitPtr)
```

Выполняет присваивание DataflowEditorToolkitPtr из InDataflowEditorToolkitPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в DataflowEditorToolkitPtr значение InDataflowEditorToolkitPtr
```

<a id="sym-132525"></a>

## FDataflowSimulationViewportClient::SetToolCommandList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 63 · function

```
void FDataflowSimulationViewportClient::SetToolCommandList(TWeakPtr<FUICommandList> InToolCommandList)
```

Выполняет присваивание ToolCommandList из InToolCommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в ToolCommandList значение InToolCommandList
```

<a id="sym-132526"></a>

## FDataflowSimulationViewportClient::IsDataflowEditorTabActive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 68 · function

```
bool FDataflowSimulationViewportClient::IsDataflowEditorTabActive() const
```

AST · строки 68–88

```
70 Если (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
72   Если (TSharedPtr<FTabManager> TabManager = DataflowEditorToolkit->GetTabManager())
74     Если (TSharedPtr<SDockTab> DataflowEditorTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(TabManager.ToSharedRef()))
76       Объявляет — bool bIsTabInSamePanelAsActiveOne = false;
77       Если (TSharedPtr<class SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
79         Объявляет — TSharedPtr<FTabManager> ActiveTabManager = ActiveTab->GetTabManagerPtr();
80         Записывает в bIsTabInSamePanelAsActiveOne значение (ActiveTabManager == TabManager)
82       Объявляет — const bool bIsTabInForecround = DataflowEditorTab->IsForeground();
83       Возвращает (bIsTabInSamePanelAsActiveOne && bIsTabInForecround)
87 Возвращает false
```

<a id="sym-132527"></a>

## FDataflowSimulationViewportClient::Tick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 90 · function

```
void FDataflowSimulationViewportClient::Tick(float DeltaSeconds)
```

AST · строки 90–113

```
92 Вызывает Super::Tick(DeltaSeconds)
93 Если (const TSharedPtr<FDataflowSimulationScene> DataflowSimulationScene = DataflowSimulationScenePtr.Pin())
95   Объявляет — bool bPauseInPIE = true;
96   Объявляет — bool bPauseWhenNotFocused = true;
97   Если (UDataflowSimulationSceneDescription* SceneDescription = DataflowSimulationScene->GetPreviewSceneDescription())
99     Записывает в bPauseInPIE значение SceneDescription->bPauseSimulationViewportWhenPlayingInEditor
100     Записывает в bPauseWhenNotFocused значение SceneDescription->bPauseSimulationViewportWhenNotFocused
103   Объявляет — const bool bIsTabActive = IsDataflowEditorTabActive();
104   Объявляет — const bool bIsInPIEOrSIE = GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor;
105   Объявляет — const bool bShouldPause = (bPauseInPIE && bIsInPIEOrSIE) || (bPauseWhenNotFocused && !bIsTabActive);
106   Если (bShouldPause)
108     Завершает вызов без значения
111   Вызывает DataflowSimulationScene->TickDataflowScene(DeltaSeconds)
```

<a id="sym-132528"></a>

## FDataflowSimulationViewportClient::ProcessClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 115 · function

```
void FDataflowSimulationViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 115–119

```
117 Вызывает Super::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
118 Вызывает OnViewportClicked(HitProxy)
```

<a id="sym-132529"></a>

## FDataflowSimulationViewportClient::OnViewportClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 121 · function

```
void FDataflowSimulationViewportClient::OnViewportClicked(HHitProxy * HitProxy)
```

AST · строки 121–158

```
123 Объявляет — USelection* SelectedComponents = ModeTools->GetSelectedComponents();
125 Объявляет — TArray<UPrimitiveComponent*> PreviouslySelectedComponents;
126 Вызывает SelectedComponents->GetSelectedObjects<UPrimitiveComponent>(PreviouslySelectedComponents)
128 Вызывает SelectedComponents->Modify()
129 Вызывает SelectedComponents->BeginBatchSelectOperation()
131 Вызывает SelectedComponents->DeselectAll()
133 Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
135   Объявляет — const HActor* ActorProxy = static_cast<HActor*>(HitProxy);
136   Если (ActorProxy && ActorProxy->PrimComponent && ActorProxy->Actor)
138     Объявляет — UPrimitiveComponent* Component = const_cast<UPrimitiveComponent*>(ActorProxy->PrimComponent.Get());
139     Вызывает SelectedComponents->Select(Component)
140     Вызывает Component->PushSelectionToProxy()
143 Вызывает SelectedComponents->EndBatchSelectOperation()
145 Перебор — for (UPrimitiveComponent* const Component : PreviouslySelectedComponents)
147   Вызывает Component->PushSelectionToProxy()
150 Объявляет — TArray<UPrimitiveComponent*> CurrentlySelectedComponents;
151 Вызывает SelectedComponents->GetSelectedObjects<UPrimitiveComponent>(CurrentlySelectedComponents)
154 Объявляет — TArray<FDataflowBaseElement*> DataflowElements;
155 Вызывает GetSelectedElements(HitProxy, DataflowElements)
157 Вызывает OnSelectionChangedMulticast.Broadcast(CurrentlySelectedComponents, DataflowElements)
```

<a id="sym-132530"></a>

## FDataflowSimulationViewportClient::Draw

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 161 · function

```
void FDataflowSimulationViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 161–174

```
163 Вызывает FDataflowEditorViewportClientBase::Draw(View, PDI)
165 Объявляет — using namespace UE::Dataflow;
166 Объявляет — const TMap<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualizations = FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations();
167 Перебор — for (const TPair<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualization : Visualizations)
169   Если (PreviewScene)
171     Вызывает Visualization.Value->Draw(static_cast<FDataflowSimulationScene*>(PreviewScene), PDI)
```

<a id="sym-132531"></a>

## FDataflowSimulationViewportClient::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationViewportClient.cpp, строка 176 · function

```
void FDataflowSimulationViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 176–189

```
178 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
180 Объявляет — using namespace UE::Dataflow;
181 Объявляет — const TMap<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualizations = FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations();
182 Перебор — for (const TPair<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualization : Visualizations)
184   Если (PreviewScene)
186     Вызывает Visualization.Value->DrawCanvas(static_cast<FDataflowSimulationScene*>(PreviewScene), &Canvas, &View)
```

<a id="sym-132532"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 11 · function

```
FDataflowSimulationVisualizationRegistry & UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance()
```

Границы Ctags · строки 11–14

```
13 Возвращает TLazySingleton<FDataflowSimulationVisualizationRegistry>::Get()
```

<a id="sym-132533"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 16 · function

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::TearDown()
```

AST · строки 16–19

```
18 Возвращает TLazySingleton<FDataflowSimulationVisualizationRegistry>::TearDown()
```

<a id="sym-132534"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::RegisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 21 · function

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::RegisterVisualization(TUniquePtr<IDataflowSimulationVisualization> && Visualization)
```

AST · строки 21–32

```
23 Объявляет — const FName NewVisualizationName = Visualization->GetName();
24 Если (VisualizationMap.Contains(NewVisualizationName))
26   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow simulation visualization registration conflicts with existing visualization: %ls", *NewVisualizationName.ToString())
28 Иначе
30   Вызывает VisualizationMap.Add(NewVisualizationName, MoveTemp(Visualization))
```

<a id="sym-132535"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::DeregisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 34 · function

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::DeregisterVisualization(const FName & VisualizationName)
```

AST · строки 34–44

```
36 Если (!VisualizationMap.Contains(VisualizationName))
38   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow visualization deregistration -- visualization not registered : %ls", *VisualizationName.ToString())
40 Иначе
42   Вызывает VisualizationMap.Remove(VisualizationName)
```

<a id="sym-132536"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 46 · function

```
const TMap<FName,TUniquePtr<IDataflowSimulationVisualization>> & UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualizations() const
```

Границы Ctags · строки 46–49

```
48 Возвращает VisualizationMap
```

<a id="sym-132537"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSimulationVisualization.cpp, строка 51 · function

```
const IDataflowSimulationVisualization * UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualization(const FName & Name) const
```

AST · строки 51–58

```
53 Если (VisualizationMap.Contains(Name))
55   Возвращает VisualizationMap[Name].Get()
57 Возвращает nullptr
```

<a id="sym-132538"></a>

## FDataflowSkeletonView::FDataflowSkeletonView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 17 · function

```
FDataflowSkeletonView::FDataflowSkeletonView(TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 17–25

```
18 Инициализирует — : FDataflowNodeView(InContent) , SkeletonEditor(nullptr) , SkeletalMesh(NewObject<USkeletalMesh>()) , CollectionIndexRemap(TArray<int32>())
23 Вызывает check(InContent)
24 Вызывает UpdateSkeleton()
```

<a id="sym-132539"></a>

## FDataflowSkeletonView::~FDataflowSkeletonView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 27 · function

```
FDataflowSkeletonView::~FDataflowSkeletonView()
```

AST · строки 27–33

```
29 Если (SkeletonEditor)
```

<a id="sym-132540"></a>

## FDataflowSkeletonView::CreateEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 35 · function

```
TSharedPtr<ISkeletonTree> FDataflowSkeletonView::CreateEditor(FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 35–42

```
37 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
38 Записывает в SkeletonEditor значение SkeletonEditorModule.CreateSkeletonTree(Skeleton, InSkeletonTreeArgs)
39 Вызывает SkeletonEditor->Refresh()
41 Возвращает SkeletonEditor
```

<a id="sym-132541"></a>

## FDataflowSkeletonView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 44 · function

```
void FDataflowSkeletonView::SetSupportedOutputTypes()
```

AST · строки 44–49

```
46 Вызывает GetSupportedOutputTypes().Empty()
48 Вызывает GetSupportedOutputTypes().Add("FManagedArrayCollection")
```

<a id="sym-132542"></a>

## FDataflowSkeletonView::UpdateSkeleton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 51 · function

```
void FDataflowSkeletonView::UpdateSkeleton()
```

AST · строки 51–66

```
53 Если (!Skeleton)
55   Записывает в Skeleton значение NewObject<USkeleton>(SkeletalMesh, SkeletonName)
57 Вызывает SkeletalMesh->SetSkeleton(Skeleton)
58 Вызывает SkeletalMesh->SetRefSkeleton(Skeleton->GetReferenceSkeleton())
60 Если (SkeletonEditor)
62   Вызывает SkeletonEditor->GetEditableSkeleton()->RecreateBoneTree(SkeletalMesh)
63   Вызывает SkeletonEditor->SetSkeletalMesh(SkeletalMesh)
64   Вызывает SkeletonEditor->Refresh()
```

<a id="sym-132543"></a>

## FDataflowSkeletonView::GetSkeleton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 68 · function

```
USkeleton * FDataflowSkeletonView::GetSkeleton()
```

AST · строки 68–75

```
70 Если (SkeletalMesh)
72   Возвращает SkeletalMesh->GetSkeleton()
74 Возвращает nullptr
```

<a id="sym-132544"></a>

## FDataflowSkeletonView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 77 · function

```
void FDataflowSkeletonView::UpdateViewData()
```

AST · строки 77–105

```
79 Объявляет — bool bClearSkeleton = true;
80 Записывает в Skeleton значение NewObject<USkeleton>(SkeletalMesh, SkeletonName)
81 Если (TObjectPtr<UDataflowEdNode> EdNode = GetSelectedNode())
83   Если (EdNode->IsBound())
85     Если (TSharedPtr<FDataflowNode> Node = EdNode->DataflowGraph->FindBaseNode(EdNode->DataflowNodeGuid))
87       Если (FDataflowOutput* Output = Node->FindOutput(FName("Collection")))
89         Если (const TObjectPtr<UDataflowSkeletalContent> SkeletalContent = Cast<UDataflowSkeletalContent>(GetEditorContent()))
91           Если (TSharedPtr<UE::Dataflow::FEngineContext> Context = SkeletalContent->GetDataflowContext())
93             Объявляет — const FManagedArrayCollection DefaultCollection;
94             Объявляет — const FManagedArrayCollection& Result = Output->ReadValue(*Context, DefaultCollection);
96             Вызывает FGeometryCollectionEngineConversion::ConvertCollectionToSkeleton(Result, Skeleton, CollectionIndexRemap)
104 Вызывает UpdateSkeleton()
```

<a id="sym-132545"></a>

## FDataflowSkeletonView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 107 · function

```
void FDataflowSkeletonView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & InSelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

AST · строки 107–118

```
109 Если (ensure(SkeletonEditor))
111   Вызывает SkeletonEditor->DeselectAll()
112   Перебор — for (UPrimitiveComponent* Component : InSelectedComponents)
114     Вызывает SkeletonEditor->SetSelectedBone(FName(Component->GetName()), ESelectInfo::Type::Direct)
116   Вызывает SkeletonEditor->Refresh()
```

<a id="sym-132546"></a>

## FDataflowSkeletonView::SkeletonViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 121 · function

```
void FDataflowSkeletonView::SkeletonViewSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 121–131

```
123 Если (SkeletonEditor)
```

<a id="sym-132547"></a>

## FDataflowSkeletonView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.cpp, строка 133 · function

```
void FDataflowSkeletonView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 133–138

```
135 Вызывает FDataflowNodeView::AddReferencedObjects(Collector)
136 Вызывает Collector.AddReferencedObject(Skeleton)
137 Вызывает Collector.AddReferencedObject(SkeletalMesh)
```

<a id="sym-132548"></a>

## FDataflowSkeletonView::FDataflowSkeletonView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 23 · prototype

```
FDataflowSkeletonView::FDataflowSkeletonView(TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132538)

<a id="sym-132549"></a>

## FDataflowSkeletonView::~FDataflowSkeletonView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 24 · prototype

```
FDataflowSkeletonView::~FDataflowSkeletonView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132539)

<a id="sym-132550"></a>

## FDataflowSkeletonView::CreateEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 27 · prototype

```
TSharedPtr<ISkeletonTree> FDataflowSkeletonView::CreateEditor(FSkeletonTreeArgs & InSkeletonTreeArgs)
```

[Разбор связанной реализации](symbols-0133.md#sym-132540)

Комментарий исходника

```
Create the Skeleton Tree Editor
```

<a id="sym-132551"></a>

## FDataflowSkeletonView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 30 · prototype

```
void FDataflowSkeletonView::SetSupportedOutputTypes()
```

[Разбор связанной реализации](symbols-0133.md#sym-132541)

Комментарий исходника

```
Set selection types
```

<a id="sym-132552"></a>

## FDataflowSkeletonView::GetSkeleton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 33 · prototype

```
USkeleton * FDataflowSkeletonView::GetSkeleton()
```

[Разбор связанной реализации](symbols-0133.md#sym-132543)

Комментарий исходника

```
Skeleton Access
```

<a id="sym-132553"></a>

## FDataflowSkeletonView::UpdateSkeleton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 36 · prototype

```
void FDataflowSkeletonView::UpdateSkeleton()
```

[Разбор связанной реализации](symbols-0133.md#sym-132542)

Комментарий исходника

```
Update Data
```

<a id="sym-132554"></a>

## FDataflowSkeletonView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 39 · prototype

```
void FDataflowSkeletonView::UpdateViewData()
```

[Разбор связанной реализации](symbols-0133.md#sym-132544)

Комментарий исходника

```
Update the view
```

<a id="sym-132555"></a>

## FDataflowSkeletonView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 42 · prototype

```
void FDataflowSkeletonView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0133.md#sym-132545)

Комментарий исходника

```
Update the view based on changes in the construction view
```

<a id="sym-132556"></a>

## FDataflowSkeletonView::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 45 · function

```
void FDataflowSkeletonView::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-132557"></a>

## FDataflowSkeletonView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 48 · prototype

```
void FDataflowSkeletonView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132547)

Комментарий исходника

```
Add GC managed objects
```

<a id="sym-132558"></a>

## FDataflowSkeletonView::SkeletonViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSkeletonView.h, строка 51 · prototype

```
void FDataflowSkeletonView::SkeletonViewSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132546)

Комментарий исходника

```
Selection View Callbacks
```

<a id="sym-132559"></a>

## SDataflowSubGraphPaletteItem::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.cpp, строка 9 · function

```
void SDataflowSubGraphPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,TSharedPtr<SDataflowGraphEditor> InEditor)
```

AST · строки 9–19

```
11 Если (InCreateData)
13   Если (InCreateData->Action || InCreateData->Action->GetTypeId() == FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId())
15     Записывает в SubGraphAction значение StaticCastSharedPtr<FEdGraphSchemaAction_DataflowSubGraph>(InCreateData->Action)
18 Вызывает SGraphPaletteItem::Construct(SGraphPaletteItem::FArguments(), InCreateData)
```

<a id="sym-132560"></a>

## SDataflowSubGraphPaletteItem::CreateTextSlotWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.cpp, строка 21 · function

```
TSharedRef<SWidget> SDataflowSubGraphPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnlyIn)
```

AST · строки 21–59

```
23 Если (SubGraphAction == nullptr)
25   Возвращает SNullWidget::NullWidget
28 Объявляет — const FText SubGraphName = FText::FromString(SubGraphAction->GetSubGraphName().ToString());
30 Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableTextElement;
33 Объявляет — TSharedPtr<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4,0)) [ SNew(SImage) .Image(this,&SDataflowSubGraphPaletteItem::GetSubGraphIcon) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SAssignNew(EditableTextElement, SInlineEditableTextBlock) .Text(SubGraphName) .OnTextCommitted(this, &SDataflowSubGraphPaletteItem::OnNameTextCommitted) .OnVerifyTextChanged(this, &SDataflowSubGraphPaletteItem::OnNameTextVerifyChanged) ] ;
55 Записывает в InlineRenameWidget значение EditableTextElement.ToSharedRef()
56 Вызывает InCreateData->OnRenameRequest->BindSP(InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
58 Возвращает Widget.ToSharedRef()
```

<a id="sym-132561"></a>

## SDataflowSubGraphPaletteItem::OnNameTextVerifyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.cpp, строка 61 · function

```
bool SDataflowSubGraphPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 61–73

```
63 Если (SubGraphAction)
65   Объявляет — const bool bCanRename = SubGraphAction->CanRenameItem(InNewText);
66   Если (!bCanRename)
68     Записывает в OutErrorMessage значение FText::FromString(TEXT("Invalid or existing subgraph name"))
70   Возвращает bCanRename
72 Возвращает false
```

<a id="sym-132562"></a>

## SDataflowSubGraphPaletteItem::OnNameTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.cpp, строка 75 · function

```
void SDataflowSubGraphPaletteItem::OnNameTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 75–81

```
77 Если (SubGraphAction)
79   Вызывает SubGraphAction->RenameItem(InNewText)
```

<a id="sym-132563"></a>

## SDataflowSubGraphPaletteItem::GetSubGraphIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.cpp, строка 83 · function

```
const FSlateBrush * SDataflowSubGraphPaletteItem::GetSubGraphIcon() const
```

AST · строки 83–90

```
85 Если (SubGraphAction && SubGraphAction->IsForEachSubGraph())
87   Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.Macro.Loop_16x"))
89 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
```

<a id="sym-132564"></a>

## SDataflowSubGraphPaletteItem::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 16 · function

```
SDataflowSubGraphPaletteItem::SLATE_BEGIN_ARGS(SDataflowSubGraphPaletteItem)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-132565"></a>

## SDataflowSubGraphPaletteItem::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 17 · prototype

```
SDataflowSubGraphPaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-132566"></a>

## SDataflowSubGraphPaletteItem::CreateTextSlotWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 23 · prototype

```
TSharedRef<SWidget> SDataflowSubGraphPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

[Разбор связанной реализации](symbols-0133.md#sym-132560)

Комментарий исходника

```
SGraphPaletteItem Interface
```

<a id="sym-132567"></a>

## SDataflowSubGraphPaletteItem::OnNameTextVerifyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 24 · prototype

```
bool SDataflowSubGraphPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132561)

<a id="sym-132568"></a>

## SDataflowSubGraphPaletteItem::OnNameTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 25 · prototype

```
void SDataflowSubGraphPaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0133.md#sym-132562)

<a id="sym-132569"></a>

## SDataflowSubGraphPaletteItem::GetSubGraphIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowSubGraphPaletteItem.h, строка 28 · prototype

```
const FSlateBrush * SDataflowSubGraphPaletteItem::GetSubGraphIcon() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132563)

<a id="sym-132570"></a>

## FDataflowTemplateRegistry::Get

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 12 · function

```
FDataflowTemplateRegistry & FDataflowTemplateRegistry::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FDataflowTemplateRegistry Instance;
15 Возвращает Instance
```

<a id="sym-132571"></a>

## FDataflowTemplateRegistry::RegisterTemplateAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 18 · function

```
void FDataflowTemplateRegistry::RegisterTemplateAsset(const UClass * AssetClass,FDataflowTemplateAssetRegistration Registration)
```

AST · строки 18–27

```
21 Если (!ensureMsgf(AssetClass, TEXT("FDataflowTemplateRegistry::RegisterTemplateAsset: null AssetClass")) || !ensureMsgf(Registration.AssetPath.IsValid(), TEXT("FDataflowTemplateRegistry::RegisterTemplateAsset: invalid AssetPath")))
24   Завершает вызов без значения
26 Вызывает AssetRegistrations.FindOrAdd(AssetClass->GetClassPathName()).Add(MoveTemp(Registration))
```

<a id="sym-132572"></a>

## FDataflowTemplateRegistry::RegisterTemplateFolder

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 29 · function

```
void FDataflowTemplateRegistry::RegisterTemplateFolder(const UClass * AssetClass,FDataflowTemplateFolderRegistration Registration)
```

AST · строки 29–37

```
32 Если (!ensureMsgf(AssetClass, TEXT("FDataflowTemplateRegistry::RegisterTemplateFolder: null AssetClass")))
34   Завершает вызов без значения
36 Вызывает Registrations.FindOrAdd(AssetClass->GetClassPathName()).Add(MoveTemp(Registration))
```

<a id="sym-132573"></a>

## FDataflowTemplateRegistry::GetTemplateOptions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 39 · function

```
TArray<FDataflowTemplateOption> FDataflowTemplateRegistry::GetTemplateOptions(const UClass * AssetClass,bool bAddDefaultBlankOption) const
```

AST · строки 39–207

```
42 Объявляет — TArray<FDataflowTemplateOption> Result;
44 Объявляет — const FSlateIcon DataflowDefaultIcon(FName("DataflowEditorStyle"), "ClassIcon.Dataflow");
47 Если (bAddDefaultBlankOption)
49   Объявляет — FDataflowTemplateOption& Blank = Result.AddDefaulted_GetRef();
50   Записывает в Blank.DisplayName значение LOCTEXT("Blank_Name", "Blank")
51   Записывает в Blank.Tooltip значение LOCTEXT("Blank_Tip", "Start from an empty Dataflow graph")
52   Записывает в Blank.Icon значение DataflowDefaultIcon.GetIcon()
53   Записывает в Blank.TemplateId значение NAME_None
57 Объявляет — TSet<FName> AddedTemplateIds;
58 Цикл — for (const UClass* Class = AssetClass; Class; Class = Class->GetSuperClass())
60   Объявляет — const TArray<FDataflowTemplateAssetRegistration>* AssetRegs = AssetRegistrations.Find(Class->GetClassPathName());
62   Если (!AssetRegs)
64     Переходит к следующей итерации — continue;
66   Перебор — for (const FDataflowTemplateAssetRegistration& Reg : *AssetRegs)
68     Объявляет — const FName TemplateId = FName(Reg.AssetPath.ToString());
69     Если (AddedTemplateIds.Contains(TemplateId))
71       Переходит к следующей итерации — continue;
73     Вызывает AddedTemplateIds.Add(TemplateId)
76     Объявляет — FText DisplayName = Reg.DisplayName;
77     Если (DisplayName.IsEmpty())
79       Объявляет — FString Derived = Reg.AssetPath.GetAssetName();
80       Вызывает Derived.RemoveFromStart(TEXT("DF_"))
81       Записывает в Derived значение Derived.Replace(TEXT("_"), TEXT(" "))
82       Записывает в DisplayName значение FText::FromString(Derived)
86     Объявляет — FText Tooltip = Reg.Tooltip;
87     Если (Tooltip.IsEmpty())
89       Записывает в Tooltip значение FText::FromString(Reg.AssetPath.ToString())
93     Объявляет — const FSlateBrush* Icon = (Reg.Icon.IsSet()) ? Reg.Icon.GetIcon() : DataflowDefaultIcon.GetIcon();
97     Объявляет — FDataflowTemplateOption& Option = Result.AddDefaulted_GetRef();
98     Записывает в Option.DisplayName значение DisplayName
99     Записывает в Option.Tooltip значение Tooltip
100     Записывает в Option.Icon значение Icon
101     Записывает в Option.TemplateId значение TemplateId
107 Объявляет — TArray<FString> OrderedFolders;
108 Объявляет — TMap<FString, FSlateIcon> FolderToIcon;
110 Цикл — for (const UClass* Class = AssetClass; Class; Class = Class->GetSuperClass())
112   Объявляет — const TArray<FDataflowTemplateFolderRegistration>* Regs = Registrations.Find(Class->GetClassPathName());
114   Если (!Regs)
116     Переходит к следующей итерации — continue;
118   Перебор — for (const FDataflowTemplateFolderRegistration& Reg : *Regs)
120     Если (!FolderToIcon.Contains(Reg.ContentFolder))
123       Записывает в FolderToIcon.Add(Reg.ContentFolder) значение Reg.Icon
124       Вызывает OrderedFolders.Add(Reg.ContentFolder)
129 Если (OrderedFolders.IsEmpty())
131   Возвращает Result
135 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
138 Объявляет — FARFilter Filter;
139 Вызывает Filter.ClassPaths.Add(UDataflow::StaticClass()->GetClassPathName())
140 Записывает в Filter.bRecursiveClasses значение false
141 Записывает в Filter.bRecursivePaths значение true
142 Перебор — for (const FString& Folder : OrderedFolders)
144   Вызывает Filter.PackagePaths.Add(FName(*Folder))
147 Объявляет — TArray<FAssetData> FoundAssets;
148 Вызывает AssetRegistry.GetAssets(Filter, FoundAssets)
152 Вызывает FoundAssets.Sort([&OrderedFolders](const FAssetData& A, const FAssetData& B) { const FString PathA = A.PackagePath.ToString(); const FString PathB = B.PackagePath.ToString(); const int32 FolderA = OrderedFolders.IndexOfByPredicate( [&PathA](const FString& F){ return PathA.StartsWith(F); }); const int32 FolderB = OrderedFolders.IndexOfByPredicate( [&PathB](const FString& F){ return PathB.StartsWith(F); }); if (FolderA != FolderB) { return FolderA < FolderB; } return A.AssetName.LexicalLess(B.AssetName); })
167 Перебор — for (const FAssetData& AssetData : FoundAssets)
170   Объявляет — const FName TemplateId = FName(AssetData.GetObjectPathString());
171   Если (AddedTemplateIds.Contains(TemplateId))
173     Переходит к следующей итерации — continue;
175   Вызывает AddedTemplateIds.Add(TemplateId)
178   Объявляет — const FString AssetPackagePath = AssetData.PackagePath.ToString();
179   Объявляет — const FSlateIcon* FoundIcon = nullptr;
180   Перебор — for (const FString& Folder : OrderedFolders)
182     Если (AssetPackagePath.StartsWith(Folder))
184       Записывает в FoundIcon значение FolderToIcon.Find(Folder)
185       Выходит из ближайшего цикла или switch — break;
189   Объявляет — const FSlateBrush* Icon = (FoundIcon && FoundIcon->IsSet()) ? FoundIcon->GetIcon() : DataflowDefaultIcon.GetIcon();
194   Объявляет — FString DisplayName = AssetData.AssetName.ToString();
195   Вызывает DisplayName.RemoveFromStart(TEXT("DF_"))
196   Записывает в DisplayName значение DisplayName.Replace(TEXT("_"), TEXT(" "))
198   Объявляет — FDataflowTemplateOption& Option = Result.AddDefaulted_GetRef();
199   Записывает в Option.DisplayName значение FText::FromString(DisplayName)
200   Записывает в Option.Tooltip значение FText::FromString(AssetData.GetObjectPathString())
201   Записывает в Option.Icon значение Icon
203   Записывает в Option.TemplateId значение TemplateId
206 Возвращает Result
```

<a id="sym-132574"></a>

## FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 153 · function

```
FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 153–165

```
152 Захват лямбды — [&OrderedFolders]
154 Объявляет — const FString PathA = A.PackagePath.ToString();
155 Объявляет — const FString PathB = B.PackagePath.ToString();
156 Объявляет — const int32 FolderA = OrderedFolders.IndexOfByPredicate( [&PathA](const FString& F){ return PathA.StartsWith(F); });
158 Объявляет — const int32 FolderB = OrderedFolders.IndexOfByPredicate( [&PathB](const FString& F){ return PathB.StartsWith(F); });
160 Если (FolderA != FolderB)
162   Возвращает FolderA < FolderB
164 Возвращает A.AssetName.LexicalLess(B.AssetName)
```

<a id="sym-132575"></a>

## FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102::__anon865950c20202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 157 · function

```
FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102::__anon865950c20202(const FString& F)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&PathA]
157 Возвращает PathA.StartsWith(F)
```

<a id="sym-132576"></a>

## FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102::__anon865950c20302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTemplateRegistry.cpp, строка 159 · function

```
FDataflowTemplateRegistry::GetTemplateOptions::__anon865950c20102::__anon865950c20302(const FString& F)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [&PathB]
159 Возвращает PathB.StartsWith(F)
```

<a id="sym-132577"></a>

## UE::Dataflow::FDataflowToolRegistry::Get

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 11 · function

```
FDataflowToolRegistry & UE::Dataflow::FDataflowToolRegistry::Get()
```

Границы Ctags · строки 11–14

```
13 Возвращает TLazySingleton<FDataflowToolRegistry>::Get()
```

<a id="sym-132578"></a>

## UE::Dataflow::FDataflowToolRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 16 · function

```
void UE::Dataflow::FDataflowToolRegistry::TearDown()
```

AST · строки 16–19

```
18 Вызывает TLazySingleton<FDataflowToolRegistry>::TearDown()
```

<a id="sym-132579"></a>

## UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 21 · function

```
void UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping(const FName & NodeName,TObjectPtr<UInteractiveToolBuilder> ToolBuilder,const TSharedRef<const IDataflowToolActionCommands> & ToolActionCommands,const FSlateIcon & AddNodeButtonIcon,const FText & AddNodeButtonText,const FName & ToolCategory,const FName & AddNodeConnectionType,const FName & AddNodeConnectionName)
```

Передаёт управление NodeTypeToToolMap.Add с аргументами NodeName, FToolInfo{ ToolBuilder, ToolActionCommands, AddNodeButtonIcon, AddNodeButtonText, AddNodeConnectionType, AddNodeConnectionName, nullptr, nullptr, ToolCategory }. Сам вызов записан как отдельная инструкция.

AST · строки 21–31

```
30 Вызывает NodeTypeToToolMap.Add(NodeName, FToolInfo{ ToolBuilder, ToolActionCommands, AddNodeButtonIcon, AddNodeButtonText, AddNodeConnectionType, AddNodeConnectionName, nullptr, nullptr, ToolCategory })
```

<a id="sym-132580"></a>

## UE::Dataflow::FDataflowToolRegistry::RemoveNodeToToolMapping

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 33 · function

```
void UE::Dataflow::FDataflowToolRegistry::RemoveNodeToToolMapping(const FName & NodeName)
```

Передаёт управление NodeTypeToToolMap.Remove с аргументами NodeName. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает NodeTypeToToolMap.Remove(NodeName)
```

<a id="sym-132581"></a>

## UE::Dataflow::FDataflowToolRegistry::GetNodeNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 38 · function

```
TArray<FName> UE::Dataflow::FDataflowToolRegistry::GetNodeNames() const
```

AST · строки 38–43

```
40 Объявляет — TArray<FName> NodeNames;
41 Вызывает NodeTypeToToolMap.GetKeys(NodeNames)
42 Возвращает NodeNames
```

<a id="sym-132582"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeCommandForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 45 · function

```
TSharedPtr<FUICommandInfo> & UE::Dataflow::FDataflowToolRegistry::GetAddNodeCommandForNode(const FName & NodeType)
```

Границы Ctags · строки 45–49

```
47 Вызывает check(NodeTypeToToolMap.Contains(NodeType))
48 Возвращает NodeTypeToToolMap[NodeType].AddNodeCommand
```

<a id="sym-132583"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 51 · function

```
const FSlateIcon & UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonIcon(const FName & NodeType) const
```

Границы Ctags · строки 51–55

```
53 Вызывает check(NodeTypeToToolMap.Contains(NodeType))
54 Возвращает NodeTypeToToolMap[NodeType].AddNodeButtonIcon
```

<a id="sym-132584"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 57 · function

```
const FText & UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonText(const FName & NodeType) const
```

Границы Ctags · строки 57–61

```
59 Вызывает check(NodeTypeToToolMap.Contains(NodeType))
60 Возвращает NodeTypeToToolMap[NodeType].AddNodeButtonText
```

<a id="sym-132585"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolCommandForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 63 · function

```
TSharedPtr<FUICommandInfo> & UE::Dataflow::FDataflowToolRegistry::GetToolCommandForNode(const FName & NodeName)
```

Границы Ctags · строки 63–67

```
65 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
66 Возвращает NodeTypeToToolMap[NodeName].ToolCommand
```

<a id="sym-132586"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolCategoryForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 69 · function

```
const FName & UE::Dataflow::FDataflowToolRegistry::GetToolCategoryForNode(const FName & NodeName) const
```

Границы Ctags · строки 69–73

```
71 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
72 Возвращает NodeTypeToToolMap[NodeName].ToolCategory
```

<a id="sym-132587"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 75 · function

```
const FName & UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionType(const FName & NodeName) const
```

Границы Ctags · строки 75–79

```
77 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
78 Возвращает NodeTypeToToolMap[NodeName].AddNodeConnectionType
```

<a id="sym-132588"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 81 · function

```
const FName & UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionName(const FName & NodeName) const
```

Границы Ctags · строки 81–85

```
83 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
84 Возвращает NodeTypeToToolMap[NodeName].AddNodeConnectionName
```

<a id="sym-132589"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 87 · function

```
UInteractiveToolBuilder * UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode(const FName & NodeName)
```

AST · строки 87–91

```
89 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
90 Возвращает NodeTypeToToolMap[NodeName].ToolBuilder
```

<a id="sym-132590"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 93 · function

```
const UInteractiveToolBuilder * UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode(const FName & NodeName) const
```

AST · строки 93–97

```
95 Вызывает check(NodeTypeToToolMap.Contains(NodeName))
96 Возвращает NodeTypeToToolMap[NodeName].ToolBuilder
```

<a id="sym-132591"></a>

## UE::Dataflow::FDataflowToolRegistry::UnbindActiveCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 99 · function

```
void UE::Dataflow::FDataflowToolRegistry::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

AST · строки 99–105

```
101 Перебор — for (const TPair<FName, FToolInfo>& Entry : NodeTypeToToolMap)
103   Вызывает Entry.Value.ToolActionCommands->UnbindActiveCommands(UICommandList)
```

<a id="sym-132592"></a>

## UE::Dataflow::FDataflowToolRegistry::BindCommandsForCurrentTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolRegistry.cpp, строка 107 · function

```
void UE::Dataflow::FDataflowToolRegistry::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

AST · строки 107–113

```
109 Перебор — for (const TPair<FName, FToolInfo>& Entry : NodeTypeToToolMap)
111   Вызывает Entry.Value.ToolActionCommands->BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-132593"></a>

## UDataflowReadOnlyToolTarget::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 31 · function

```
bool UDataflowReadOnlyToolTarget::IsValid() const
```

AST · строки 31–34

```
33 Возвращает Dataflow != nullptr && Asset != nullptr
```

<a id="sym-132594"></a>

## UDataflowReadOnlyToolTarget::GetNumMaterials

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 36 · function

```
int32 UDataflowReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 36–39

```
38 Возвращает (ensure(IsValid()) && Dataflow->Material) ? 1 : 0
```

<a id="sym-132595"></a>

## UDataflowReadOnlyToolTarget::GetMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 41 · function

```
UMaterialInterface * UDataflowReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 41–44

```
43 Возвращает (ensure(IsValid()) && MaterialIndex == 0)? (UMaterialInterface*)Dataflow->Material : nullptr
```

<a id="sym-132596"></a>

## UDataflowReadOnlyToolTarget::GetMaterialSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 46 · function

```
void UDataflowReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 46–54

```
48 Если (!ensure(IsValid()))
48   Завершает вызов без значения
49 Если (Dataflow->Material)
51   Вызывает MaterialSetOut.Materials.SetNum(1)
52   Записывает в MaterialSetOut.Materials[0] значение (UMaterialInterface*)Dataflow->Material
```

<a id="sym-132597"></a>

## UDataflowReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 56 · function

```
bool UDataflowReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 56–78

```
59 Объявляет — TArray<UMaterialInterface*> FilteredMaterials = MaterialSet.Materials;
60 Цикл — for (int32 k = 0; k < FilteredMaterials.Num(); ++k)
62   Объявляет — FString AssetPath = FilteredMaterials[k]->GetPathName();
63   Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
65     Записывает в FilteredMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
69 Если (IsValid() && FilteredMaterials.Num() > 0)
71   Если (UMaterial* Material = Cast<UMaterial>(FilteredMaterials[0]))
73     Записывает в Dataflow->Material значение Material
75   Возвращает true
77 Возвращает false
```

<a id="sym-132598"></a>

## UDataflowReadOnlyToolTarget::GetMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 80 · function

```
const FMeshDescription * UDataflowReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 80–94

```
82 Если (ensure(IsValid()) && !DataflowMeshDescription.IsValid())
84   Записывает в DataflowMeshDescription значение MakeUnique<FMeshDescription>()
85   Объявляет — FStaticMeshAttributes Attributes(*DataflowMeshDescription);
86   Вызывает Attributes.Register()
88   Объявляет — const FDynamicMesh3 DynamicMesh = GetDynamicMesh();
90   Объявляет — FDynamicMeshToMeshDescription Converter;
91   Вызывает Converter.Convert(&DynamicMesh, *DataflowMeshDescription, true)
93 Возвращает DataflowMeshDescription.Get()
```

<a id="sym-132599"></a>

## UDataflowReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 96 · function

```
FMeshDescription UDataflowReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 96–103

```
98 Объявляет — FMeshDescription EmptyMeshDescription;
99 Объявляет — FStaticMeshAttributes MeshAttributes(EmptyMeshDescription);
100 Вызывает MeshAttributes.Register()
102 Возвращает EmptyMeshDescription
```

<a id="sym-132600"></a>

## UDataflowReadOnlyToolTarget::GetDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 105 · function

```
FDynamicMesh3 UDataflowReadOnlyToolTarget::GetDynamicMesh()
```

AST · строки 105–113

```
107 Объявляет — FDynamicMesh3 DynamicMesh;
108 Если (IsValid())
112 Возвращает DynamicMesh
```

<a id="sym-132601"></a>

## UDataflowToolTarget::CommitMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 119 · function

```
void UDataflowToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 119–141

```
121 Если (ensure(IsValid()) == false)
121   Завершает вызов без значения
124 Если (!DataflowMeshDescription.IsValid())
126   Записывает в DataflowMeshDescription значение MakeUnique<FMeshDescription>()
127   Объявляет — FStaticMeshAttributes Attributes(*DataflowMeshDescription);
128   Вызывает Attributes.Register()
130 Объявляет — FCommitterParams CommitParams;
131 Записывает в CommitParams.MeshDescriptionOut значение DataflowMeshDescription.Get()
132 Вызывает Committer(CommitParams)
136 Объявляет — FDynamicMesh3 DynamicMesh;
137 Объявляет — FMeshDescriptionToDynamicMesh Converter;
138 Вызывает Converter.Convert(DataflowMeshDescription.Get(), DynamicMesh)
140 Вызывает CommitDynamicMesh(DynamicMesh)
```

<a id="sym-132602"></a>

## UDataflowToolTarget::CommitDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 143 · function

```
void UDataflowToolTarget::CommitDynamicMesh(const FDynamicMesh3 & DynamicMesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 143–149

```
145 Если (IsValid())
```

<a id="sym-132603"></a>

## UDataflowReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 153 · function

```
bool UDataflowReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 153–172

```
161 Объявляет — const TObjectPtr<UDataflowBaseContent> BaseContent = Cast<UDataflowBaseContent>(SourceObject);
162 Если (BaseContent)
164   Объявляет — const UDataflow* Dataflow = BaseContent->GetDataflowAsset();
166   Возвращает Dataflow && ExactCast<UDataflow>(Cast<UDataflow>(Dataflow)) && !ExactCast<UDataflow>(Cast<UDataflow>(Dataflow))->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(UDataflowReadOnlyToolTarget::StaticClass())
171 Возвращает false
```

<a id="sym-132604"></a>

## UDataflowReadOnlyToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 174 · function

```
UToolTarget * UDataflowReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 174–192

```
176 Объявляет — const TObjectPtr<UDataflowBaseContent> BaseContent = CastChecked<UDataflowBaseContent>(SourceObject);
178 Если (BaseContent)
180   Объявляет — UDataflowReadOnlyToolTarget* Target = NewObject<UDataflowReadOnlyToolTarget>();
181   Записывает в Target->Asset значение BaseContent->GetDataflowOwner()
182   Записывает в Target->Dataflow значение BaseContent->GetDataflowAsset()
183   Записывает в Target->Context значение UE::Dataflow::GetContext(BaseContent)
188   Возвращает Target
191 Возвращает nullptr
```

<a id="sym-132605"></a>

## UDataflowToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 194 · function

```
bool UDataflowToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 194–214

```
203 Объявляет — const TObjectPtr<UDataflowBaseContent> BaseContent = Cast<UDataflowBaseContent>(SourceObject);
204 Если (BaseContent)
206   Объявляет — const UDataflow* Dataflow = BaseContent->GetDataflowAsset();
208   Возвращает Dataflow && ExactCast<UDataflow>(Cast<UDataflow>(Dataflow)) && !ExactCast<UDataflow>(Cast<UDataflow>(Dataflow))->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(UDataflowToolTarget::StaticClass())
213 Возвращает false
```

<a id="sym-132606"></a>

## UDataflowToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.cpp, строка 216 · function

```
UToolTarget * UDataflowToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 216–231

```
218 Объявляет — const TObjectPtr<UDataflowBaseContent> BaseContent = CastChecked<UDataflowBaseContent>(SourceObject);
220 Если (BaseContent)
222   Объявляет — UDataflowToolTarget* Target = NewObject<UDataflowToolTarget>();
223   Записывает в Target->Asset значение BaseContent->GetDataflowOwner()
224   Записывает в Target->Dataflow значение BaseContent->GetDataflowAsset()
225   Записывает в Target->Context значение UE::Dataflow::GetContext(BaseContent)
228   Возвращает Target
230 Возвращает nullptr
```

<a id="sym-132607"></a>

## UDataflowReadOnlyToolTarget::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 36 · prototype

```
UE_API bool UDataflowReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132593)

Комментарий исходника

```
UToolTarget implementation
```

<a id="sym-132608"></a>

## UDataflowReadOnlyToolTarget::GetMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 39 · prototype

```
UE_API const FMeshDescription * UDataflowReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0133.md#sym-132598)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-132609"></a>

## UDataflowReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 40 · prototype

```
UE_API FMeshDescription UDataflowReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0133.md#sym-132599)

<a id="sym-132610"></a>

## UDataflowReadOnlyToolTarget::GetNumMaterials

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 43 · prototype

```
UE_API int32 UDataflowReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132594)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-132611"></a>

## UDataflowReadOnlyToolTarget::GetMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 44 · prototype

```
UE_API UMaterialInterface * UDataflowReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132595)

<a id="sym-132612"></a>

## UDataflowReadOnlyToolTarget::GetMaterialSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 45 · prototype

```
UE_API void UDataflowReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132596)

<a id="sym-132613"></a>

## UDataflowReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 46 · prototype

```
UE_API bool UDataflowReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0133.md#sym-132597)

<a id="sym-132614"></a>

## UDataflowReadOnlyToolTarget::GetDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 49 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UDataflowReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0133.md#sym-132600)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-132615"></a>

## UDataflowToolTarget::CommitMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 85 · prototype

```
UE_API void UDataflowToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0133.md#sym-132601)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

<a id="sym-132616"></a>

## UDataflowToolTarget::CommitDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 89 · prototype

```
UE_API void UDataflowToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-132617"></a>

## UDataflowReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 107 · prototype

```
UE_API bool UDataflowReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132603)

Комментарий исходника

```
UToolTargetFactory implementation
```

<a id="sym-132618"></a>

## UDataflowReadOnlyToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 108 · prototype

```
UE_API UToolTarget * UDataflowReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132604)

<a id="sym-132619"></a>

## UDataflowToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 121 · prototype

```
UE_API bool UDataflowToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132605)

Комментарий исходника

```
UToolTargetFactory implementation
```

<a id="sym-132620"></a>

## UDataflowToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowToolTarget.h, строка 122 · prototype

```
UE_API UToolTarget * UDataflowToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132606)

<a id="sym-132621"></a>

## FDataflowOutlinerTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 16 · function

```
void FDataflowOutlinerTreeItem::GenerateContextMenu(UToolMenu * Menu,STransformOutliner & Outliner)
```

AST · строки 16–24

```
18 Объявляет — auto SharedOutliner = StaticCastSharedRef<STransformOutliner>(Outliner.AsShared());
20 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
21 Вызывает Section.AddMenuEntry("ExpandAll", LOCTEXT("ExpandAll", "Expand All Levels"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Visible"), FUIAction(FExecuteAction::CreateRaw(&Outliner, &STransformOutliner::ContextMenuExpandAll)))
22 Вызывает Section.AddMenuEntry("PreviousLevel", LOCTEXT("PreviousLevel", "Decrement Display Level"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Minus"), FUIAction(FExecuteAction::CreateRaw(&Outliner, &STransformOutliner::ContextMenuPreviousLevel)))
23 Вызывает Section.AddMenuEntry("NextLevel", LOCTEXT("NextLevel", "Increment Display Level"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateRaw(&Outliner, &STransformOutliner::ContextMenuNextLevel)))
```

<a id="sym-132622"></a>

## GetAttributeValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 30 · function

```
T GetAttributeValue(const TManagedArrayAccessor<T> & Attribute,int32 Index,T Default)
```

AST · строки 30–33

```
32 Возвращает (Attribute.IsValid()) ? Attribute.Get()[Index] : Default
```

<a id="sym-132623"></a>

## FDataflowOutlinerTreeItemCollection::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 37 · function

```
TSharedRef<ITableRow> FDataflowOutlinerTreeItemCollection::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bNoExtraColumn)
```

AST · строки 37–56

```
39 Объявляет — FString Output = OutputName.ToString();
40 Объявляет — FString NumVertsString = "";
41 Объявляет — FString NumFacesString = "";
43 Если (Collection.IsValid())
45   Объявляет — const int32 NumVerts = Collection->NumElements(FGeometryCollection::VerticesGroup);
46   Записывает в NumVertsString значение FString::FormatAsNumber(NumVerts)
47   Объявляет — const int32 NumFaces = Collection->NumElements(FGeometryCollection::FacesGroup);
48   Записывает в NumFacesString значение FString::FormatAsNumber(NumFaces)
51 Возвращает SNew(STableRow<FDataflowOutlinerTreeItemPtr>, InOwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString(Output + "      Faces: " + NumFacesString + "    Verts: " + NumVertsString)) ]
```

<a id="sym-132624"></a>

## FDataflowOutlinerTreeItemCollection::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 58 · function

```
void FDataflowOutlinerTreeItemCollection::GetChildren(FDataflowOutlinerTreeItemList & OutChildren)
```

Выполняет присваивание OutChildren из ChildItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в OutChildren значение ChildItems
```

<a id="sym-132625"></a>

## FDataflowOutlinerTreeItemCollection::GetItemFromBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 63 · function

```
FDataflowOutlinerTreeItemPtr FDataflowOutlinerTreeItemCollection::GetItemFromBoneIndex(int32 BoneIndex) const
```

Возвращает результат ItemsByBoneIndex.FindRef с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ItemsByBoneIndex.FindRef(BoneIndex)
```

<a id="sym-132626"></a>

## FDataflowOutlinerTreeItemCollection::GetChildrenForBone

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 68 · function

```
void FDataflowOutlinerTreeItemCollection::GetChildrenForBone(FDataflowOutlinerTreeItemBone & BoneItem,FDataflowOutlinerTreeItemList & OutChildren) const
```

AST · строки 68–91

```
70 Если (!Collection.IsValid())
72   Завершает вызов без значения
75 Если (Collection->HasAttribute("Children", FGeometryCollection::TransformGroup))
77   Объявляет — const int32 BoneIndex = BoneItem.GetBoneIndex();
78   Если (ensure(BoneIndex >= 0 && BoneIndex < Collection->NumElements(FGeometryCollection::TransformGroup)))
80     Объявляет — const TManagedArray<TSet<int32>>& Children = Collection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
81     Перебор — for (const int32 ChildIndex : Children[BoneIndex])
83       Объявляет — FDataflowOutlinerTreeItemPtr ChildPtr = ItemsByBoneIndex.FindRef(ChildIndex);
84       Если (ChildPtr.IsValid())
86         Вызывает OutChildren.Add(ChildPtr)
```

<a id="sym-132627"></a>

## FDataflowOutlinerTreeItemCollection::HasChildrenForBone

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 93 · function

```
bool FDataflowOutlinerTreeItemCollection::HasChildrenForBone(const FDataflowOutlinerTreeItemBone & BoneItem) const
```

AST · строки 93–111

```
95 Если (!Collection.IsValid())
97   Возвращает false
100 Если (Collection->HasAttribute("Children", FGeometryCollection::TransformGroup))
102   Объявляет — const int32 BoneIndex = BoneItem.GetBoneIndex();
103   Если (ensure(BoneIndex >= 0 && BoneIndex < Collection->NumElements(FGeometryCollection::TransformGroup)))
105     Объявляет — const TManagedArray<TSet<int32>>& Children = Collection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
106     Возвращает Children[(BoneIndex)].Num() > 0
110 Возвращает false
```

<a id="sym-132628"></a>

## FDataflowOutlinerTreeItemCollection::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 113 · function

```
void FDataflowOutlinerTreeItemCollection::ExpandAll()
```

AST · строки 113–121

```
115 Вызывает TreeView->SetItemExpansion(AsShared(), true)
117 Перебор — for (const auto& Elem : ItemsByBoneIndex)
119   Вызывает TreeView->SetItemExpansion(Elem.Value, true)
```

<a id="sym-132629"></a>

## FDataflowOutlinerTreeItemCollection::ExpandByLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 123 · function

```
void FDataflowOutlinerTreeItemCollection::ExpandByLevel(const int32 InLevel)
```

AST · строки 123–145

```
125 Если (Collection->HasAttribute("Level", DataCollectionGroup))
127   Объявляет — const TManagedArray<int32>& Levels = Collection->GetAttribute<int32>("Level", DataCollectionGroup);
129   Вызывает TreeView->SetItemExpansion(AsShared(), true)
131   Перебор — for (const auto& Elem : ItemsByBoneIndex)
133     Объявляет — const int32 BoneIndex = Elem.Key;
135     Если (Levels[BoneIndex] < InLevel)
137       Вызывает TreeView->SetItemExpansion(Elem.Value, true)
139     Иначе
141       Вызывает TreeView->SetItemExpansion(Elem.Value, false)
```

<a id="sym-132630"></a>

## FDataflowOutlinerTreeItemCollection::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 147 · function

```
void FDataflowOutlinerTreeItemCollection::RegenerateChildren()
```

AST · строки 147–181

```
149 Если (Collection.IsValid())
151   Вызывает ItemsByBoneIndex.Empty()
152   Вызывает ChildItems.Empty()
154   Если (Collection)
156     Если (Collection->HasAttribute("Parent", FGeometryCollection::TransformGroup))
158       Объявляет — const int32 NumElements = Collection->NumElements(FGeometryCollection::TransformGroup);
159       Объявляет — const TManagedArray<int32>& Parents = Collection->GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
161       Записывает в RootIndex значение FGeometryCollection::Invalid
164       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumElements; BoneIndex++)
166         Если (FilterBoneIndex(BoneIndex))
168           Объявляет — TSharedRef<FDataflowOutlinerTreeItemBone> NewItem = MakeShared<FDataflowOutlinerTreeItemBone>(BoneIndex, this);
169           Если (Parents[BoneIndex] == RootIndex)
172             Вызывает ChildItems.Add(NewItem)
175           Вызывает ItemsByBoneIndex.Add(BoneIndex, NewItem)
```

<a id="sym-132631"></a>

## FDataflowOutlinerTreeItemCollection::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 183 · function

```
void FDataflowOutlinerTreeItemCollection::RequestTreeRefresh()
```

AST · строки 183–189

```
185 Если (TreeView.IsValid())
187   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-132632"></a>

## FDataflowOutlinerTreeItemCollection::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 191 · function

```
bool FDataflowOutlinerTreeItemCollection::FilterBoneIndex(int32 BoneIndex) const
```

AST · строки 191–223

```
193 Если (Collection.IsValid())
195   Если (Collection->HasAttribute("SimulationType", FGeometryCollection::TransformGroup) && Collection->HasAttribute("Children", FGeometryCollection::TransformGroup))
198     Объявляет — const TManagedArray<int32>& SimTypes = Collection->GetAttribute<int32>("SimulationType", FGeometryCollection::TransformGroup);
199     Объявляет — const TManagedArray<TSet<int32>>& Children = Collection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
201     Объявляет — bool bHasChildren = Children[BoneIndex].Num() > 0;
203     Если (SimTypes[BoneIndex] != FGeometryCollection::ESimulationTypes::FST_Clustered)
206       Объявляет — const int32 FractureLevel = -1;
208       Если (FractureLevel >= 0 && Collection->HasAttribute("Level", FTransformCollection::TransformGroup))
210         Объявляет — const TManagedArray<int32>& Level = Collection->GetAttribute<int32>("Level", FTransformCollection::TransformGroup);
211         Объявляет — int32 BoneLevel = Level[BoneIndex];
213         Если (BoneLevel != FractureLevel && (!bHasChildren || BoneLevel + 1 != FractureLevel))
215           Возвращает false
222 Возвращает true
```

<a id="sym-132633"></a>

## FDataflowOutlinerTreeItemCollection::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 225 · function

```
bool FDataflowOutlinerTreeItemCollection::IsValid() const
```

AST · строки 225–238

```
227 Если (bInvalidated)
229   Возвращает false
232 Если (Collection)
234   Возвращает true
237 Возвращает false
```

<a id="sym-132634"></a>

## FDataflowOutlinerTreeItemBone::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 243 · function

```
TSharedPtr<const FManagedArrayCollection> FDataflowOutlinerTreeItemBone::GetCollection() const
```

AST · строки 243–247

```
245 Вызывает ensure(ParentCollectionItem)
246 Возвращает ParentCollectionItem->GetCollection()
```

<a id="sym-132635"></a>

## FDataflowOutlinerTreeItemBone::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 249 · function

```
void FDataflowOutlinerTreeItemBone::UpdateItemColorFromCollection()
```

AST · строки 249–252

```
251 Записывает в ItemColor значение UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection(GetCollection(), FGeometryCollection::TransformGroup, GetBoneIndex())
```

<a id="sym-132636"></a>

## FDataflowOutlinerTreeItemBone::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 254 · function

```
TSharedRef<ITableRow> FDataflowOutlinerTreeItemBone::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned)
```

AST · строки 254–287

```
256 Вызывает UpdateItemColorFromCollection()
258 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
261 Если (bIsPinned)
263   Возвращает SNew(STableRow<FDataflowOutlinerTreeItemPtr>, InOwnerTable) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 4.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(BoneIndex)) .ColorAndOpacity(ItemColor) ] + SHorizontalBox::Slot() .Padding(2.0f, 4.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(Collection->GetAttribute<FString>("BoneName", DataCollectionGroup)[BoneIndex])) .ColorAndOpacity(ItemColor) ] ]
286 Возвращает SNew(STransformOutlinerRow, InOwnerTable, SharedThis(this))
```

<a id="sym-132637"></a>

## FDataflowOutlinerTreeItemBone::IsValidBone

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 289 · function

```
bool FDataflowOutlinerTreeItemBone::IsValidBone() const
```

AST · строки 289–298

```
291 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
293 Если (ParentCollectionItem && ParentCollectionItem->IsValid())
295   Возвращает BoneIndex >= 0 && BoneIndex < Collection->NumElements(DataCollectionGroup)
297 Возвращает false
```

<a id="sym-132638"></a>

## FDataflowOutlinerTreeItemBone::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 300 · function

```
TSharedRef<SWidget> FDataflowOutlinerTreeItemBone::MakeIndexColumnWidget() const
```

AST · строки 300–310

```
302 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(BoneIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-132639"></a>

## FDataflowOutlinerTreeItemBone::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 312 · function

```
TSharedRef<SWidget> FDataflowOutlinerTreeItemBone::MakeEmptyColumnWidget() const
```

AST · строки 312–321

```
314 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-132640"></a>

## FDataflowOutlinerTreeItemBone::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 323 · function

```
void FDataflowOutlinerTreeItemBone::GetChildren(FDataflowOutlinerTreeItemList & OutChildren)
```

Передаёт управление ParentCollectionItem->GetChildrenForBone с аргументами *this, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает ParentCollectionItem->GetChildrenForBone(*this, OutChildren)
```

<a id="sym-132641"></a>

## FDataflowOutlinerTreeItemBone::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 328 · function

```
bool FDataflowOutlinerTreeItemBone::HasChildren() const
```

Возвращает результат ParentCollectionItem->HasChildrenForBone с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает ParentCollectionItem->HasChildrenForBone(*this)
```

<a id="sym-132642"></a>

## STransformOutlinerRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 335 · function

```
TSharedRef<SWidget> STransformOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 335–369

```
337 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = Item->GetCollection();
338 Объявляет — FName AttrType = UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(ColumnName, DataCollectionGroup));
341 Если (!Item->IsValidBone())
343   Возвращает Item->MakeEmptyColumnWidget()
346 Если (ColumnName == "Index")
348   Объявляет — const TSharedPtr<SWidget> NameWidget = Item->MakeIndexColumnWidget();
349   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() [ NameWidget.ToSharedRef() ]
364 Возвращает UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget(Collection, FGeometryCollection::TransformGroup, ColumnName, Item->GetBoneIndex(), Item->GetItemColor())
```

<a id="sym-132643"></a>

## STransformOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 373 · function

```
void STransformOutliner::Construct(const FArguments & InArgs)
```

AST · строки 373–408

```
375 Записывает в bPerformingSelection значение false
377 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
381 Вызывает RegenerateHeader()
383 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(TreeView, STreeView<FDataflowOutlinerTreeItemPtr>) .TreeItemsSource(reinterpret_cast<FDataflowOutlinerTreeItemList*>(&RootNodes)) .OnSelectionChanged(this, &STransformOutliner::OnSelectionChanged) .OnGenerateRow(this, &STransformOutliner::MakeTreeRowWidget) .OnGetChildren(this, &STransformOutliner::OnGetChildren) .OnContextMenuOpening(this, &STransformOutliner::OnOpenContextMenu) .AllowInvisibleItemSelection(true) .ShouldStackHierarchyHeaders(true) .OnGeneratePinnedRow(this, &STransformOutliner::OnGeneratePinnedRowWidget, true) .HighlightParentNodesForSelection(true) .OnSetExpansionRecursive(this, &STransformOutliner::ExpandRecursive) .HeaderRow(HeaderRowWidget) .ExternalScrollbar(InArgs._ExternalVerticalScrollBar) ] ] ]
```

<a id="sym-132644"></a>

## STransformOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 410 · function

```
void STransformOutliner::RegenerateHeader()
```

AST · строки 410–469

```
412 Объявляет — constexpr int32 CustomColumnWidth = 120;
413 Объявляет — constexpr int32 CWidthMult = 9;
415 Вызывает HeaderRowWidget->ClearColumns()
417 Если (!Collection.IsValid() || Collection->NumElements(DataCollectionGroup) == 0)
419   Завершает вызов без значения
422 Объявляет — TArray<UE::Dataflow::CollectionSpreadSheetHelpers::FAttrInfo> AttrInfo;
425 Вызывает AttrInfo.Add({ "Index", "int32" })
427 Перебор — for (FName Attr : Collection->AttributeNames(DataCollectionGroup))
429   Вызывает AttrInfo.Add({ Attr, UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(Attr, DataCollectionGroup)).ToString()})
432 Цикл — for (int32 Idx = 0; Idx < AttrInfo.Num(); ++Idx)
434   Объявляет — int32 ColumnWidth = CustomColumnWidth;
435   Объявляет — const FString ColumnNameStr = AttrInfo[Idx].Name.ToString();
437   Если (ColumnNameStr == "Index")
439     Записывает в ColumnWidth значение CustomColumnWidth
441     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
449   Иначе
451     Объявляет — int32 ColumnNameStrLen = ColumnNameStr.Len() * CWidthMult;
453     Если (UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap.Contains(AttrInfo[Idx].Type))
455       Записывает в ColumnWidth значение UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap[AttrInfo[Idx].Type]
458     Записывает в ColumnWidth значение ColumnNameStrLen > ColumnWidth ? ColumnNameStrLen : ColumnWidth
460     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
```

<a id="sym-132645"></a>

## STransformOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 471 · function

```
void STransformOutliner::RegenerateItems()
```

Передаёт управление TreeView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает TreeView->RebuildList()
```

<a id="sym-132646"></a>

## STransformOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 476 · function

```
TSharedRef<ITableRow> STransformOutliner::MakeTreeRowWidget(FDataflowOutlinerTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает InItem->MakeTreeRowWidget(InOwnerTable)
```

<a id="sym-132647"></a>

## STransformOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 481 · function

```
TSharedRef<ITableRow> STransformOutliner::OnGeneratePinnedRowWidget(FDataflowOutlinerTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает InItem->MakeTreeRowWidget(InOwnerTable, true)
```

<a id="sym-132648"></a>

## STransformOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 486 · function

```
void STransformOutliner::OnGetChildren(FDataflowOutlinerTreeItemPtr InItem,TArray<FDataflowOutlinerTreeItemPtr> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-132649"></a>

## STransformOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 491 · function

```
TSharedPtr<SWidget> STransformOutliner::OnOpenContextMenu()
```

AST · строки 491–513

```
493 Объявляет — FDataflowOutlinerTreeItemList SelectedItems;
494 Вызывает TreeView->GetSelectedItems(SelectedItems)
496 Если (SelectedItems.Num())
498   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
499   Объявляет — static const FName MenuName = "STransformOutliner.TransformOutlinerContextMenu";
500   Если (!ToolMenus->IsMenuRegistered(MenuName))
502     Вызывает ToolMenus->RegisterMenu(MenuName)
506   Объявляет — FToolMenuContext Context;
507   Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
508   Вызывает SelectedItems[0]->GenerateContextMenu(Menu, *this)
509   Возвращает ToolMenus->GenerateWidget(Menu)
512 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-132650"></a>

## STransformOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 515 · function

```
void STransformOutliner::UpdateGeometryCollection()
```

AST · строки 515–519

```
517 Вызывает TreeView->RequestTreeRefresh()
518 Вызывает ExpandAll()
```

<a id="sym-132651"></a>

## STransformOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 521 · function

```
void STransformOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection,const FName InOutputName)
```

AST · строки 521–549

```
523 Если (InCollection == Collection)
525   Завершает вызов без значения
530 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
531 Вызывает TreeView->ClearSelection()
534 Перебор — for (TSharedPtr<FDataflowOutlinerTreeItemCollection>& RootNode : RootNodes)
536   Если (RootNode)
538     Вызывает RootNode->Invalidate()
541 Вызывает RootNodes.Empty()
543 Вызывает RootNodes.Add(MakeShared<FDataflowOutlinerTreeItemCollection>(InCollection, InOutputName, TreeView))
545 Вызывает TreeView->RequestTreeRefresh()
546 Вызывает ExpandAll()
548 Записывает в Collection значение InCollection
```

<a id="sym-132652"></a>

## STransformOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 551 · function

```
void STransformOutliner::ExpandAll()
```

AST · строки 551–557

```
553 Перебор — for (TSharedPtr<FDataflowOutlinerTreeItemCollection> ItemPtr : RootNodes)
555   Вызывает ItemPtr->ExpandAll()
```

<a id="sym-132653"></a>

## STransformOutliner::ExpandByLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 559 · function

```
void STransformOutliner::ExpandByLevel(const int32 InLevel)
```

AST · строки 559–565

```
561 Перебор — for (TSharedPtr<FDataflowOutlinerTreeItemCollection> ItemPtr : RootNodes)
563   Вызывает ItemPtr->ExpandByLevel(InLevel)
```

<a id="sym-132654"></a>

## STransformOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 567 · function

```
void STransformOutliner::ExpandRecursive(TSharedPtr<FDataflowOutlinerTreeItem> ItemPtr,bool bInExpansionState) const
```

AST · строки 567–577

```
569 Вызывает TreeView->SetItemExpansion(ItemPtr, bInExpansionState)
571 Объявляет — FDataflowOutlinerTreeItemList ItemChildren;
572 Вызывает ItemPtr->GetChildren(ItemChildren)
573 Перебор — for (auto& Child : ItemChildren)
575   Вызывает ExpandRecursive(Child, bInExpansionState)
```

<a id="sym-132655"></a>

## STransformOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 579 · function

```
int32 STransformOutliner::GetBoneSelectionCount() const
```

AST · строки 579–582

```
581 Возвращает TreeView->GetSelectedItems().Num()
```

<a id="sym-132656"></a>

## STransformOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 584 · function

```
void STransformOutliner::OnSelectionChanged(FDataflowOutlinerTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 584–586

```
585 Пустое тело функции.
```

<a id="sym-132657"></a>

## STransformOutliner::ContextMenuExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 588 · function

```
void STransformOutliner::ContextMenuExpandAll()
```

AST · строки 588–593

```
590 Записывает в DisplayLevel значение -1
592 Вызывает ExpandAll()
```

<a id="sym-132658"></a>

## STransformOutliner::ContextMenuPreviousLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 595 · function

```
void STransformOutliner::ContextMenuPreviousLevel()
```

AST · строки 595–612

```
597 Если (DisplayLevel == -1)
599   Завершает вызов без значения
602 Операция — DisplayLevel--
604 Если (DisplayLevel == -1)
606   Вызывает ExpandAll()
608 Иначе
610   Вызывает ExpandByLevel(DisplayLevel)
```

<a id="sym-132659"></a>

## STransformOutliner::ContextMenuNextLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowTransformOutlinerWidget.cpp, строка 614 · function

```
void STransformOutliner::ContextMenuNextLevel()
```

AST · строки 614–633

```
616 Если (Collection->HasAttribute("Level", DataCollectionGroup))
618   Объявляет — const TManagedArray<int32>& Levels = Collection->GetAttribute<int32>("Level", DataCollectionGroup);
619   Объявляет — int32 MaxLevel = -1000;
620   Цикл — for (int32 Idx = 0; Idx < Levels.Num(); ++Idx)
622     Если (Levels[Idx] > MaxLevel)
624       Записывает в MaxLevel значение Levels[Idx]
628   Если (DisplayLevel < MaxLevel)
630     Вызывает ExpandByLevel(++DisplayLevel)
```

<a id="sym-132660"></a>

## SDataflowVariablePaletteItem::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 14 · function

```
void SDataflowVariablePaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,TSharedPtr<SDataflowGraphEditor> InEditor)
```

AST · строки 14–24

```
16 Если (InCreateData)
18   Если (InCreateData->Action || InCreateData->Action->GetTypeId() == FEdGraphSchemaAction_DataflowVariable::StaticGetTypeId())
20     Записывает в VariableAction значение StaticCastSharedPtr<FEdGraphSchemaAction_DataflowVariable>(InCreateData->Action)
23 Вызывает SGraphPaletteItem::Construct(SGraphPaletteItem::FArguments(), InCreateData)
```

<a id="sym-132661"></a>

## CanHaveMemberVariableOfType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 26 · function

```
bool CanHaveMemberVariableOfType(const FEdGraphPinType & PinType)
```

AST · строки 26–38

```
28 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Exec || PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard || PinType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate || PinType.PinCategory == UEdGraphSchema_K2::PC_Delegate || PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
34   Возвращает false
37 Возвращает true
```

<a id="sym-132662"></a>

## UE::Dataflow::Private::IsSupportedDataflowVariableType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 42 · function

```
bool UE::Dataflow::Private::IsSupportedDataflowVariableType(const FEdGraphPinType & PinType)
```

AST · строки 42–69

```
44 Объявляет — const bool bContainerIsAllowed = (false || PinType.ContainerType == EPinContainerType::None || PinType.ContainerType == EPinContainerType::Array );
49 Объявляет — const bool bCategoryIsAllowed = (false || PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean || PinType.PinCategory == UEdGraphSchema_K2::PC_Class || PinType.PinCategory == UEdGraphSchema_K2::PC_Int || PinType.PinCategory == UEdGraphSchema_K2::PC_Int64 || PinType.PinCategory == UEdGraphSchema_K2::PC_Float || PinType.PinCategory == UEdGraphSchema_K2::PC_Double || PinType.PinCategory == UEdGraphSchema_K2::PC_Real || PinType.PinCategory == UEdGraphSchema_K2::PC_Name || PinType.PinCategory == UEdGraphSchema_K2::PC_Object || PinType.PinCategory == UEdGraphSchema_K2::PC_String || PinType.PinCategory == UEdGraphSchema_K2::PC_Struct || PinType.PinCategory == UEdGraphSchema_K2::AllObjectTypes //|| PinType.PinCategory == UEdGraphSchema_K2::PC_Byte // some enums are using this category (see below ) //|| PinType.PinCategory == UEdGraphSchema_K2::PC_Enum // not yet as we do not support enum properly in dataflow graphs //|| PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject // Graph do not really use this type //|| PinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass // Graph do not really use this type );
68 Возвращает (bContainerIsAllowed && bCategoryIsAllowed)
```

<a id="sym-132663"></a>

## UE::Dataflow::Private::GetFilteredVariableTypeTree

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 71 · function

```
void UE::Dataflow::Private::GetFilteredVariableTypeTree(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & TypeTree,ETypeTreeFilter TypeTreeFilter)
```

AST · строки 71–131

```
74 Вызывает check(GetDefault<UEdGraphSchema_K2>())
75 Объявляет — TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> TempTypeTree;
76 Вызывает GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TempTypeTree, TypeTreeFilter)
79 Объявляет — int32 StructIndex = INDEX_NONE;
80 Цикл — for (int32 Index = 0; Index < TempTypeTree.Num(); ++Index)
82   Если (TempTypeTree[Index])
84     Если (TempTypeTree[Index]->GetPinTypeNoResolve().PinCategory == UEdGraphSchema_K2::PC_Struct && !TempTypeTree[Index]->Children.IsEmpty())
86       Записывает в StructIndex значение Index
87       Выходит из ближайшего цикла или switch — break;
91 Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> CollectionType = MakeShareable(new UEdGraphSchema_K2::FPinTypeTreeInfo(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FManagedArrayCollection>::Get(), LOCTEXT("ManagedArrayCollection", "A collection fo groups and attributes")));
92 Если (StructIndex != INDEX_NONE)
94   Вызывает TempTypeTree.Insert(CollectionType, StructIndex)
96 Иначе
98   Вызывает TempTypeTree.Add(CollectionType)
102 Перебор — for (TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType : TempTypeTree)
104   Если (PinType.IsValid())
106     Если (IsSupportedDataflowVariableType(PinType->GetPinType(false)))
109       Цикл — for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); )
111         Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex];
112         Если (Child.IsValid())
114           Объявляет — const FEdGraphPinType& ChildPinType = Child->GetPinType(/*bForceLoadSubCategoryObject*/false);
116           Если (!CanHaveMemberVariableOfType(ChildPinType))
118             Если (!IsSupportedDataflowVariableType(ChildPinType))
120               Вызывает PinType->Children.RemoveAt(ChildIndex)
121               Переходит к следующей итерации — continue;
125         Операция — ++ChildIndex
127       Вызывает TypeTree.Add(PinType)
```

<a id="sym-132664"></a>

## SDataflowVariablePaletteItem::CreateTextSlotWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 133 · function

```
TSharedRef<SWidget> SDataflowVariablePaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnlyIn)
```

AST · строки 133–180

```
135 Если (VariableAction == nullptr)
137   Возвращает SNullWidget::NullWidget
140 Объявляет — const FText VariableName = FText::FromString(VariableAction->GetVariableName());
142 Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableTextElement;
145 Объявляет — TSharedPtr<SWidget> Widget = SNew(SHorizontalBox) // search bar + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SAssignNew(EditableTextElement, SInlineEditableTextBlock) .Text(VariableName) .OnTextCommitted(this, &SDataflowVariablePaletteItem::OnNameTextCommitted) .OnVerifyTextChanged(this, &SDataflowVariablePaletteItem::OnNameTextVerifyChanged) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(12, 0, 12, 0)) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateStatic(UE::Dataflow::Private::GetFilteredVariableTypeTree)) .TargetPinType(VariableAction->GetVariableType()) .OnPinTypeChanged(this, &SDataflowVariablePaletteItem::OnPinTypeChanged) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(/*bAllowArrays*/true) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ];
176 Записывает в InlineRenameWidget значение EditableTextElement.ToSharedRef()
177 Вызывает InCreateData->OnRenameRequest->BindSP(InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
179 Возвращает Widget.ToSharedRef()
```

<a id="sym-132665"></a>

## SDataflowVariablePaletteItem::OnNameTextVerifyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 182 · function

```
bool SDataflowVariablePaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 182–194

```
184 Если (VariableAction)
186   Объявляет — const bool bCanRename = VariableAction->CanRenameItem(InNewText);
187   Если (!bCanRename)
189     Записывает в OutErrorMessage значение FText::FromString(TEXT("Invalid or existing variable name"))
191   Возвращает bCanRename
193 Возвращает false
```

<a id="sym-132666"></a>

## SDataflowVariablePaletteItem::OnNameTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 196 · function

```
void SDataflowVariablePaletteItem::OnNameTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 196–202

```
198 Если (VariableAction)
200   Вызывает VariableAction->RenameItem(InNewText)
```

<a id="sym-132667"></a>

## SDataflowVariablePaletteItem::OnPinTypeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.cpp, строка 204 · function

```
void SDataflowVariablePaletteItem::OnPinTypeChanged(const FEdGraphPinType & PinType)
```

AST · строки 204–210

```
206 Если (VariableAction)
208   Вызывает VariableAction->SetVariableType(PinType)
```

<a id="sym-132668"></a>

## SDataflowVariablePaletteItem::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 17 · function

```
SDataflowVariablePaletteItem::SLATE_BEGIN_ARGS(SDataflowVariablePaletteItem)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-132669"></a>

## SDataflowVariablePaletteItem::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 18 · prototype

```
SDataflowVariablePaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-132670"></a>

## SDataflowVariablePaletteItem::CreateTextSlotWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 24 · prototype

```
TSharedRef<SWidget> SDataflowVariablePaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

[Разбор связанной реализации](symbols-0133.md#sym-132664)

Комментарий исходника

```
SGraphPaletteItem Interface
```

<a id="sym-132671"></a>

## SDataflowVariablePaletteItem::OnNameTextVerifyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 25 · prototype

```
bool SDataflowVariablePaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132665)

<a id="sym-132672"></a>

## SDataflowVariablePaletteItem::OnNameTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 26 · prototype

```
void SDataflowVariablePaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0133.md#sym-132666)

<a id="sym-132673"></a>

## SDataflowVariablePaletteItem::OnPinTypeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVariablePaletteItem.h, строка 29 · prototype

```
void SDataflowVariablePaletteItem::OnPinTypeChanged(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132667)

<a id="sym-132674"></a>

## FGeometryCollectionVerticesTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 15 · function

```
void FGeometryCollectionVerticesTreeItem::GenerateContextMenu(UToolMenu * Menu,SVerticesOutliner & Outliner)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-132675"></a>

## FGeometryCollectionVerticesTreeItemGeometry::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 21 · function

```
TSharedRef<ITableRow> FGeometryCollectionVerticesTreeItemGeometry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bNoExtraColumn)
```

AST · строки 21–61

```
23 Объявляет — FString NumVertsString = "";
24 Объявляет — FString NumFacesString = "";
25 Объявляет — FString TransformIdxStr = "";
26 Объявляет — FString GeometryIdxStr = "";
27 Объявляет — FString BoneNameStr = "";
29 Если (Collection.IsValid() && Collection->HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("TransformToGeometryIndex", FGeometryCollection::TransformGroup) && Collection->HasAttribute("VertexCount", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("FaceCount", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("BoneName", FGeometryCollection::TransformGroup))
36   Объявляет — const TManagedArray<int32>& TransformIndices = Collection->GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
37   Объявляет — const TManagedArray<int32>& TransformToGeometryIndices = Collection->GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
38   Объявляет — const TManagedArray<int32>& VertexCounts = Collection->GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
39   Объявляет — const TManagedArray<int32>& FaceCounts = Collection->GetAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
40   Объявляет — const TManagedArray<FString>& BoneNames = Collection->GetAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
42   Объявляет — const int32 TransformIdx = TransformIndices[GeometryIdx];
43   Записывает в TransformIdxStr значение FString::FormatAsNumber(TransformIdx)
45   Записывает в GeometryIdxStr значение FString::FormatAsNumber(GeometryIdx)
47   Объявляет — const int32 NumVerts = VertexCounts[GeometryIdx];
48   Записывает в NumVertsString значение FString::FormatAsNumber(NumVerts)
50   Объявляет — const int32 NumFaces = FaceCounts[GeometryIdx];
51   Записывает в NumFacesString значение FString::FormatAsNumber(NumFaces)
53   Записывает в BoneNameStr значение BoneNames[TransformIdx]
56 Возвращает SNew(STableRow<FGeometryCollectionVerticesTreeItemPtr>, InOwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString("Geometry Idx: " + GeometryIdxStr + "     BoneName: " + BoneNameStr + "     Transform Idx: " + TransformIdxStr + "     Faces: " + NumFacesString + "     Verts: " + NumVertsString)) ]
```

<a id="sym-132676"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 63 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::GetChildren(FGeometryCollectionVerticesTreeItemList & OutChildren)
```

Выполняет присваивание OutChildren из ChildItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в OutChildren значение ChildItems
```

<a id="sym-132677"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetItemFromVertexIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 68 · function

```
FGeometryCollectionVerticesTreeItemPtr FGeometryCollectionVerticesTreeItemGeometry::GetItemFromVertexIndex(int32 InVertexIndex) const
```

Возвращает результат ItemsByVertexIndex.FindRef с аргументами InVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ItemsByVertexIndex.FindRef(InVertexIndex)
```

<a id="sym-132678"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetChildrenForVertex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 73 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::GetChildrenForVertex(FGeometryCollectionVerticesTreeItemVertex & VertexItem,FGeometryCollectionVerticesTreeItemList & OutChildren) const
```

AST · строки 73–79

```
75 Если (!Collection.IsValid())
77   Завершает вызов без значения
```

<a id="sym-132679"></a>

## FGeometryCollectionVerticesTreeItemGeometry::HasChildrenForVertex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 81 · function

```
bool FGeometryCollectionVerticesTreeItemGeometry::HasChildrenForVertex(const FGeometryCollectionVerticesTreeItemVertex & VertexItem) const
```

AST · строки 81–89

```
83 Если (!Collection.IsValid())
85   Возвращает false
88 Возвращает false
```

<a id="sym-132680"></a>

## FGeometryCollectionVerticesTreeItemGeometry::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 91 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::ExpandAll()
```

AST · строки 91–99

```
93 Вызывает TreeView->SetItemExpansion(AsShared(), true)
95 Перебор — for (const auto& Elem : ItemsByVertexIndex)
97   Вызывает TreeView->SetItemExpansion(Elem.Value, true)
```

<a id="sym-132681"></a>

## FGeometryCollectionVerticesTreeItemGeometry::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 101 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::RegenerateChildren()
```

AST · строки 101–135

```
103 Если (Collection.IsValid())
105   Вызывает ItemsByVertexIndex.Empty()
106   Вызывает ChildItems.Empty()
108   Если (Collection && Collection->HasAttribute("VertexStart", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("VertexCount", FGeometryCollection::GeometryGroup))
112     Объявляет — const TManagedArray<int32>& VertexStarts = Collection->GetAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup);
113     Объявляет — const TManagedArray<int32>& VertexCounts = Collection->GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
115     Объявляет — const int32 VertexStart = VertexStarts[GeometryIdx];
116     Объявляет — const int32 VertexCount = VertexCounts[GeometryIdx];
118     Записывает в RootIndex значение FGeometryCollection::Invalid
120     Вызывает ItemsByVertexIndex.Reserve(VertexCount)
121     Вызывает ChildItems.Reserve(VertexCount)
124     Цикл — for (int32 Index = 0; Index < VertexCount; ++Index)
126       Объявляет — const int32 VertexIndex = VertexStart + Index;
128       Объявляет — TSharedRef<FGeometryCollectionVerticesTreeItemVertex> NewItem = MakeShared<FGeometryCollectionVerticesTreeItemVertex>(VertexIndex, this);
130       Вызывает ChildItems.Add(NewItem)
131       Вызывает ItemsByVertexIndex.Add(VertexIndex, NewItem)
```

<a id="sym-132682"></a>

## FGeometryCollectionVerticesTreeItemGeometry::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 137 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::RequestTreeRefresh()
```

AST · строки 137–143

```
139 Если (TreeView.IsValid())
141   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-132683"></a>

## FGeometryCollectionVerticesTreeItemGeometry::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 145 · function

```
bool FGeometryCollectionVerticesTreeItemGeometry::FilterBoneIndex(int32 BoneIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–148

```
147 Возвращает true
```

<a id="sym-132684"></a>

## FGeometryCollectionVerticesTreeItemGeometry::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 150 · function

```
bool FGeometryCollectionVerticesTreeItemGeometry::IsValid() const
```

AST · строки 150–163

```
152 Если (bInvalidated)
154   Возвращает false
157 Если (Collection)
159   Возвращает true
162 Возвращает false
```

<a id="sym-132685"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 168 · function

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionVerticesTreeItemVertex::GetCollection() const
```

AST · строки 168–172

```
170 Вызывает ensure(ParentCollectionItem)
171 Возвращает ParentCollectionItem->GetCollection()
```

<a id="sym-132686"></a>

## FGeometryCollectionVerticesTreeItemVertex::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 174 · function

```
void FGeometryCollectionVerticesTreeItemVertex::UpdateItemColorFromCollection()
```

AST · строки 174–177

```
176 Записывает в ItemColor значение UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection(GetCollection(), FGeometryCollection::VerticesGroup, GetVertexIndex())
```

<a id="sym-132687"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 179 · function

```
TSharedRef<ITableRow> FGeometryCollectionVerticesTreeItemVertex::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned)
```

AST · строки 179–186

```
181 Вызывает UpdateItemColorFromCollection()
183 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
185 Возвращает SNew(SVerticesOutlinerRow, InOwnerTable, SharedThis(this))
```

<a id="sym-132688"></a>

## FGeometryCollectionVerticesTreeItemVertex::IsValidVertex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 188 · function

```
bool FGeometryCollectionVerticesTreeItemVertex::IsValidVertex() const
```

AST · строки 188–198

```
190 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
192 Если (ParentCollectionItem && ParentCollectionItem->IsValid())
194   Возвращает VertexIndex >= 0 && VertexIndex < Collection->NumElements(FGeometryCollection::VerticesGroup)
197 Возвращает false
```

<a id="sym-132689"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 200 · function

```
TSharedRef<SWidget> FGeometryCollectionVerticesTreeItemVertex::MakeIndexColumnWidget() const
```

AST · строки 200–210

```
202 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(VertexIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-132690"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 212 · function

```
TSharedRef<SWidget> FGeometryCollectionVerticesTreeItemVertex::MakeEmptyColumnWidget() const
```

AST · строки 212–221

```
214 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-132691"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 223 · function

```
void FGeometryCollectionVerticesTreeItemVertex::GetChildren(FGeometryCollectionVerticesTreeItemList & OutChildren)
```

Передаёт управление ParentCollectionItem->GetChildrenForVertex с аргументами *this, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает ParentCollectionItem->GetChildrenForVertex(*this, OutChildren)
```

<a id="sym-132692"></a>

## FGeometryCollectionVerticesTreeItemVertex::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 228 · function

```
bool FGeometryCollectionVerticesTreeItemVertex::HasChildren() const
```

Возвращает результат ParentCollectionItem->HasChildrenForVertex с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает ParentCollectionItem->HasChildrenForVertex(*this)
```

<a id="sym-132693"></a>

## SVerticesOutlinerRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 235 · function

```
TSharedRef<SWidget> SVerticesOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 235–269

```
237 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = Item->GetCollection();
238 Объявляет — FName AttrType = UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(ColumnName, FGeometryCollection::VerticesGroup));
241 Если (!Item->IsValidVertex())
243   Возвращает Item->MakeEmptyColumnWidget()
246 Если (ColumnName == "Index")
248   Объявляет — const TSharedPtr<SWidget> NameWidget = Item->MakeIndexColumnWidget();
249   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() [ NameWidget.ToSharedRef() ]
264 Возвращает UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget(Collection, FGeometryCollection::VerticesGroup, ColumnName, Item->GetVertexIndex(), Item->GetItemColor())
```

<a id="sym-132694"></a>

## SVerticesOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 273 · function

```
void SVerticesOutliner::Construct(const FArguments & InArgs)
```

AST · строки 273–308

```
275 Записывает в bPerformingSelection значение false
277 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
281 Вызывает RegenerateHeader()
283 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(TreeView, STreeView<FGeometryCollectionVerticesTreeItemPtr>) .TreeItemsSource(reinterpret_cast<FGeometryCollectionVerticesTreeItemList*>(&RootNodes)) .OnSelectionChanged(this, &SVerticesOutliner::OnSelectionChanged) .OnGenerateRow(this, &SVerticesOutliner::MakeTreeRowWidget) .OnGetChildren(this, &SVerticesOutliner::OnGetChildren) .OnContextMenuOpening(this, &SVerticesOutliner::OnOpenContextMenu) .AllowInvisibleItemSelection(true) .ShouldStackHierarchyHeaders(true) .OnGeneratePinnedRow(this, &SVerticesOutliner::OnGeneratePinnedRowWidget, true) .HighlightParentNodesForSelection(true) .OnSetExpansionRecursive(this, &SVerticesOutliner::ExpandRecursive) .HeaderRow(HeaderRowWidget) .ExternalScrollbar(InArgs._ExternalVerticalScrollBar) ] ] ]
```

<a id="sym-132695"></a>

## SVerticesOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 310 · function

```
void SVerticesOutliner::RegenerateHeader()
```

AST · строки 310–369

```
312 Объявляет — constexpr int32 CustomColumnWidth = 120;
313 Объявляет — constexpr int32 CWidthMult = 9;
315 Вызывает HeaderRowWidget->ClearColumns()
317 Если (!Collection.IsValid() || Collection->NumElements(FGeometryCollection::VerticesGroup) == 0)
319   Завершает вызов без значения
322 Объявляет — TArray<UE::Dataflow::CollectionSpreadSheetHelpers::FAttrInfo> AttrInfo;
325 Вызывает AttrInfo.Add({ "Index", "int32" })
327 Перебор — for (FName Attr : Collection->AttributeNames(FGeometryCollection::VerticesGroup))
329   Вызывает AttrInfo.Add({ Attr, UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(Attr, FGeometryCollection::VerticesGroup)).ToString()})
332 Цикл — for (int32 Idx = 0; Idx < AttrInfo.Num(); ++Idx)
334   Объявляет — int32 ColumnWidth = CustomColumnWidth;
335   Объявляет — const FString ColumnNameStr = AttrInfo[Idx].Name.ToString();
337   Если (ColumnNameStr == "Index")
339     Записывает в ColumnWidth значение CustomColumnWidth
341     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
349   Иначе
351     Объявляет — int32 ColumnNameStrLen = ColumnNameStr.Len() * CWidthMult;
353     Если (UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap.Contains(AttrInfo[Idx].Type))
355       Записывает в ColumnWidth значение UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap[AttrInfo[Idx].Type]
358     Записывает в ColumnWidth значение ColumnNameStrLen > ColumnWidth ? ColumnNameStrLen : ColumnWidth
360     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
```

<a id="sym-132696"></a>

## SVerticesOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 371 · function

```
void SVerticesOutliner::RegenerateItems()
```

Передаёт управление TreeView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает TreeView->RebuildList()
```

<a id="sym-132697"></a>

## SVerticesOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 376 · function

```
TSharedRef<ITableRow> SVerticesOutliner::MakeTreeRowWidget(FGeometryCollectionVerticesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает InItem->MakeTreeRowWidget(InOwnerTable)
```

<a id="sym-132698"></a>

## SVerticesOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 381 · function

```
TSharedRef<ITableRow> SVerticesOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionVerticesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает InItem->MakeTreeRowWidget(InOwnerTable, true)
```

<a id="sym-132699"></a>

## SVerticesOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 386 · function

```
void SVerticesOutliner::OnGetChildren(FGeometryCollectionVerticesTreeItemPtr InItem,TArray<FGeometryCollectionVerticesTreeItemPtr> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-132700"></a>

## SVerticesOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 391 · function

```
TSharedPtr<SWidget> SVerticesOutliner::OnOpenContextMenu()
```

AST · строки 391–394

```
393 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-132701"></a>

## SVerticesOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 396 · function

```
void SVerticesOutliner::UpdateGeometryCollection()
```

Передаёт управление TreeView->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–400

```
398 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-132702"></a>

## SVerticesOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 402 · function

```
void SVerticesOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection)
```

AST · строки 402–435

```
404 Если (Collection == InCollection)
406   Завершает вызов без значения
411 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
412 Вызывает TreeView->ClearSelection()
415 Перебор — for (TSharedPtr<FGeometryCollectionVerticesTreeItemGeometry>& RootNode : RootNodes)
417   Если (RootNode)
419     Вызывает RootNode->Invalidate()
422 Вызывает RootNodes.Empty()
424 Объявляет — const int32 NumGeoms = InCollection->NumElements(FGeometryCollection::GeometryGroup);
426 Цикл — for (int32 Idx = 0; Idx < NumGeoms; ++Idx)
428   Вызывает RootNodes.Add(MakeShared<FGeometryCollectionVerticesTreeItemGeometry>(InCollection, Idx, TreeView))
431 Вызывает TreeView->RequestTreeRefresh()
434 Записывает в Collection значение InCollection
```

<a id="sym-132703"></a>

## SVerticesOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 437 · function

```
void SVerticesOutliner::ExpandAll()
```

AST · строки 437–443

```
439 Перебор — for (TSharedPtr<FGeometryCollectionVerticesTreeItemGeometry> ItemPtr : RootNodes)
441   Вызывает ItemPtr->ExpandAll()
```

<a id="sym-132704"></a>

## SVerticesOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 445 · function

```
void SVerticesOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionVerticesTreeItem> ItemPtr,bool bInExpansionState) const
```

AST · строки 445–455

```
447 Вызывает TreeView->SetItemExpansion(ItemPtr, bInExpansionState)
449 Объявляет — FGeometryCollectionVerticesTreeItemList ItemChildren;
450 Вызывает ItemPtr->GetChildren(ItemChildren)
451 Перебор — for (auto& Child : ItemChildren)
453   Вызывает ExpandRecursive(Child, bInExpansionState)
```

<a id="sym-132705"></a>

## SVerticesOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 457 · function

```
int32 SVerticesOutliner::GetBoneSelectionCount() const
```

AST · строки 457–460

```
459 Возвращает TreeView->GetSelectedItems().Num()
```

<a id="sym-132706"></a>

## SVerticesOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowVerticesOutlinerWidget.cpp, строка 462 · function

```
void SVerticesOutliner::OnSelectionChanged(FGeometryCollectionVerticesTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 462–464

```
463 Пустое тело функции.
```

<a id="sym-132707"></a>

## FDataflowNodeView::FDataflowNodeView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 11 · function

```
FDataflowNodeView::FDataflowNodeView(TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 11–15

```
12 Инициализирует — : FGCObject() , EditorContent(InContent)
14 Пустое тело функции.
```

<a id="sym-132708"></a>

## FDataflowNodeView::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 17 · function

```
TObjectPtr<UDataflowBaseContent> FDataflowNodeView::GetEditorContent()
```

AST · строки 17–24

```
19 Если (ensure(EditorContent))
21   Возвращает EditorContent
23 Возвращает nullptr
```

<a id="sym-132709"></a>

## FDataflowNodeView::SelectedNodeHaveSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 26 · function

```
bool FDataflowNodeView::SelectedNodeHaveSupportedOutputTypes(UDataflowEdNode * InNode)
```

AST · строки 26–50

```
28 Вызывает SetSupportedOutputTypes()
30 Если (InNode && InNode->IsBound())
32   Если (TSharedPtr<FDataflowNode> DataflowNode = InNode->DataflowGraph->FindBaseNode(InNode->DataflowNodeGuid))
34     Объявляет — TArray<FDataflowOutput*> Outputs = DataflowNode->GetOutputs();
36     Перебор — for (FDataflowOutput* Output : Outputs)
38       Перебор — for (const FString& OutputType : SupportedOutputTypes)
40         Если (Output->GetType() == FName(*OutputType))
42           Возвращает true
49 Возвращает false
```

<a id="sym-132710"></a>

## FDataflowNodeView::OnConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 52 · function

```
void FDataflowNodeView::OnConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Передаёт управление ConstructionViewSelectionChanged с аргументами SelectedComponents, SelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ConstructionViewSelectionChanged(SelectedComponents, SelectedElements)
```

<a id="sym-132711"></a>

## FDataflowNodeView::OnSimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 57 · function

```
void FDataflowNodeView::OnSimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Передаёт управление SimulationViewSelectionChanged с аргументами SelectedComponents, SelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SimulationViewSelectionChanged(SelectedComponents, SelectedElements)
```

<a id="sym-132712"></a>

## FDataflowNodeView::GetNodeLastModifiedTimeStamp

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 62 · function

```
UE::Dataflow::FTimestamp FDataflowNodeView::GetNodeLastModifiedTimeStamp(UDataflowEdNode * InNode) const
```

AST · строки 62–69

```
64 Если (InNode)
66   Возвращает GetNodeLastModifiedTimeStamp(InNode->GetDataflowNode().Get())
68 Возвращает UE::Dataflow::FTimestamp::Invalid
```

<a id="sym-132713"></a>

## FDataflowNodeView::GetNodeLastModifiedTimeStamp

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 70 · function

```
UE::Dataflow::FTimestamp FDataflowNodeView::GetNodeLastModifiedTimeStamp(FDataflowNode * InNode) const
```

AST · строки 70–77

```
72 Если (InNode)
74   Возвращает InNode->GetTimestamp()
76 Возвращает UE::Dataflow::FTimestamp::Invalid
```

<a id="sym-132714"></a>

## FDataflowNodeView::OnSelectedNodeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 79 · function

```
void FDataflowNodeView::OnSelectedNodeChanged(UDataflowEdNode * InNode)
```

AST · строки 79–104

```
81 Если (!bIsPinnedDown)
83   Объявляет — UDataflowEdNode* ValidNodeToSelect = nullptr;
84   Если (SelectedNodeHaveSupportedOutputTypes(InNode))
86     Записывает в ValidNodeToSelect значение InNode
89   Объявляет — const UE::Dataflow::FTimestamp NodeTimestamp = GetNodeLastModifiedTimeStamp(ValidNodeToSelect);
90   Объявляет — const bool bIsMoreRecentThanRefresh = (LastRefreshTimestamp < NodeTimestamp);
91   Объявляет — const bool bIsDifferentNode = (ValidNodeToSelect != SelectedNode);
93   Если (bIsDifferentNode)
95     Записывает в SelectedNode значение ValidNodeToSelect
98   Если (bIsMoreRecentThanRefresh || bIsDifferentNode)
100     Записывает в LastRefreshTimestamp значение NodeTimestamp
101     Вызывает UpdateViewData()
```

<a id="sym-132715"></a>

## FDataflowNodeView::RefreshView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 106 · function

```
void FDataflowNodeView::RefreshView()
```

AST · строки 106–115

```
108 Объявляет — const UE::Dataflow::FTimestamp NodeTimestamp = GetNodeLastModifiedTimeStamp(SelectedNode);
109 Объявляет — const bool bIsMoreRecentThanRefresh = (LastRefreshTimestamp < NodeTimestamp);
111 Если (!bIsRefreshLocked && SelectedNode && bIsMoreRecentThanRefresh)
113   Вызывает UpdateViewData()
```

<a id="sym-132716"></a>

## FDataflowNodeView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.cpp, строка 117 · function

```
void FDataflowNodeView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 117–124

```
119 Вызывает Collector.AddReferencedObject(SelectedNode)
120 Если (EditorContent)
122   Вызывает Collector.AddReferencedObject(EditorContent)
```

<a id="sym-132717"></a>

## IDataflowViewListener::OnConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 23 · prototype

```
void IDataflowViewListener::OnConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132718"></a>

## IDataflowViewListener::OnSimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 24 · prototype

```
void IDataflowViewListener::OnSimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132719"></a>

## IDataflowViewListener::OnSelectedNodeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 25 · prototype

```
void IDataflowViewListener::OnSelectedNodeChanged(UDataflowEdNode * InNode)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132720"></a>

## IDataflowViewListener::OnNodeInvalidated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 26 · prototype

```
void IDataflowViewListener::OnNodeInvalidated(FDataflowNode * InvalidatedNode)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132721"></a>

## IDataflowViewListener::RefreshView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 27 · prototype

```
void IDataflowViewListener::RefreshView()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132722"></a>

## FDataflowNodeView::FDataflowNodeView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 39 · prototype

```
FDataflowNodeView::FDataflowNodeView(TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132707)

<a id="sym-132723"></a>

## FDataflowNodeView::GetSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 41 · function

```
UDataflowEdNode * FDataflowNodeView::GetSelectedNode() const
```

AST · строки 41–41

```
41 Возвращает SelectedNode
```

<a id="sym-132724"></a>

## FDataflowNodeView::SelectedNodeHaveSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 42 · prototype

```
bool FDataflowNodeView::SelectedNodeHaveSupportedOutputTypes(UDataflowEdNode * InNode)
```

[Разбор связанной реализации](symbols-0133.md#sym-132709)

<a id="sym-132725"></a>

## FDataflowNodeView::GetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 44 · function

```
TArray<FString> & FDataflowNodeView::GetSupportedOutputTypes()
```

Границы Ctags · строки 44–44

```
44 Возвращает SupportedOutputTypes
```

<a id="sym-132726"></a>

## FDataflowNodeView::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 46 · prototype

```
TObjectPtr<UDataflowBaseContent> FDataflowNodeView::GetEditorContent()
```

[Разбор связанной реализации](symbols-0133.md#sym-132708)

<a id="sym-132727"></a>

## FDataflowNodeView::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 51 · prototype

```
void FDataflowNodeView::UpdateViewData()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132728"></a>

## FDataflowNodeView::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 52 · prototype

```
void FDataflowNodeView::SetSupportedOutputTypes()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132729"></a>

## FDataflowNodeView::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 53 · prototype

```
void FDataflowNodeView::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132730"></a>

## FDataflowNodeView::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 54 · prototype

```
void FDataflowNodeView::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-132731"></a>

## FDataflowNodeView::OnPinnedDownChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 58 · function

```
void FDataflowNodeView::OnPinnedDownChanged(const bool State)
```

Выполняет присваивание bIsPinnedDown из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в bIsPinnedDown значение State
```

<a id="sym-132732"></a>

## FDataflowNodeView::OnRefreshLockedChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 63 · function

```
void FDataflowNodeView::OnRefreshLockedChanged(const bool State)
```

Выполняет присваивание bIsRefreshLocked из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в bIsRefreshLocked значение State
```

<a id="sym-132733"></a>

## FDataflowNodeView::OnConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 68 · prototype

```
void FDataflowNodeView::OnConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0133.md#sym-132710)

Комментарий исходника

```
Virtual function overrides from IDataflowViewListener base class
```

<a id="sym-132734"></a>

## FDataflowNodeView::OnSimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 69 · prototype

```
void FDataflowNodeView::OnSimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0133.md#sym-132711)

<a id="sym-132735"></a>

## FDataflowNodeView::OnSelectedNodeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 70 · prototype

```
void FDataflowNodeView::OnSelectedNodeChanged(UDataflowEdNode * InNode)
```

[Разбор связанной реализации](symbols-0133.md#sym-132714)

<a id="sym-132736"></a>

## FDataflowNodeView::OnNodeInvalidated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 71 · function

```
void FDataflowNodeView::OnNodeInvalidated(FDataflowNode * InvalidatedNode)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-132737"></a>

## FDataflowNodeView::RefreshView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 72 · prototype

```
void FDataflowNodeView::RefreshView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132715)

<a id="sym-132738"></a>

## FDataflowNodeView::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 75 · prototype

```
void FDataflowNodeView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132716)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-132739"></a>

## FDataflowNodeView::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 76 · function

```
FString FDataflowNodeView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataflowNodeView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает TEXT("FDataflowNodeView")
```

<a id="sym-132740"></a>

## FDataflowNodeView::GetNodeLastModifiedTimeStamp

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 79 · prototype

```
UE::Dataflow::FTimestamp FDataflowNodeView::GetNodeLastModifiedTimeStamp(UDataflowEdNode * InNode) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132712)

<a id="sym-132741"></a>

## FDataflowNodeView::GetNodeLastModifiedTimeStamp

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowView.h, строка 80 · prototype

```
UE::Dataflow::FTimestamp FDataflowNodeView::GetNodeLastModifiedTimeStamp(FDataflowNode * InNode) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132713)

<a id="sym-132742"></a>

## UE::Dataflow::Private::DrawText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DebugDrawText3dVisualization.cpp, строка 17 · function

```
void UE::Dataflow::Private::DrawText(FCanvas * Canvas,const FSceneView * SceneView,const FVector & Pos,const FString & Text,const FLinearColor & Color,const float Scale=1.f)
```

AST · строки 17–35

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (Canvas && SceneView)
22     Объявляет — FVector2D PixelLocation;
23     Если (SceneView->WorldToPixel(Pos, PixelLocation))
26       Объявляет — const float DPIScale = Canvas->GetDPIScale();
27       Объявляет — FCanvasTextItem TextItem(PixelLocation / DPIScale, FText::FromString(Text), GEngine->GetSmallFont(), Color);
29       Записывает в TextItem.Scale значение FVector2D::UnitVector * Scale * DataflowConstructionFontScale
30       Вызывает TextItem.EnableShadow(FLinearColor::Black)
31       Вызывает TextItem.Draw(Canvas)
```

<a id="sym-132743"></a>

## UE::Dataflow::FDebugDrawText3dVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DebugDrawText3dVisualization.cpp, строка 40 · function

```
void UE::Dataflow::FDebugDrawText3dVisualization::DrawCanvas(const FDataflowConstructionScene * ConstructionScene,FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 40–59

```
42 Если (ConstructionScene)
44   Объявляет — const TArray<TObjectPtr<UDebugDrawComponent>> DebugDrawComponents = ConstructionScene->GetDebugDrawComponents();
45   Перебор — for (const TObjectPtr<UDebugDrawComponent>& DebugDrawComponent : DebugDrawComponents)
47     Если (DebugDrawComponent)
49       Если (const FDebugRenderSceneProxy* SceneProxy = static_cast<FDebugRenderSceneProxy*>(DebugDrawComponent->GetSceneProxy()))
51         Перебор — for (const FDebugRenderSceneProxy::FText3d& Text : SceneProxy->Texts)
53           Вызывает Private::DrawText(Canvas, SceneView, Text.Location, Text.Text, Text.Color)
```

<a id="sym-132744"></a>

## UE::Dataflow::FDebugDrawText3dVisualization::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DebugDrawText3dVisualization.h, строка 15 · function

```
FName UE::Dataflow::FDebugDrawText3dVisualization::GetName() const
```

AST · строки 15–18

```
17 Возвращает Name
```

<a id="sym-132745"></a>

## UE::Dataflow::FDebugDrawText3dVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DebugDrawText3dVisualization.h, строка 19 · prototype

```
void UE::Dataflow::FDebugDrawText3dVisualization::DrawCanvas(const FDataflowConstructionScene * ConstructionScene,FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-0133.md#sym-132743)

<a id="sym-132746"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.cpp, строка 17 · function

```
void UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu(const TSharedPtr<FDataflowConstructionViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

AST · строки 17–44

```
19 Вызывает MenuBuilder.BeginSection(TEXT("MeshStatsVisualization"), LOCTEXT("MeshStatsVisualizationSectionName", "Mesh Stats"))
21 Объявляет — const FUIAction MeshStatsToggleAction( FExecuteAction::CreateLambda([this, ViewportClient]() { bMeshStatsVisualizationEnabled = !bMeshStatsVisualizationEnabled; if (ViewportClient) { ViewportClient->Invalidate(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bMeshStatsVisualizationEnabled; }));
36 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MeshStatsVisualization_MeshStatsEnabled", "Mesh Stats"), LOCTEXT("MeshStatsVisualization_MeshStatsEnabled_TooltipText", "Display mesh stats"), FSlateIcon(), MeshStatsToggleAction, NAME_None, EUserInterfaceActionType::ToggleButton)
43 Вызывает MenuBuilder.EndSection()
```

<a id="sym-132747"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu::__anonb1923ed40102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.cpp, строка 23 · function

```
UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu::__anonb1923ed40102()
```

Лямбда AST · строки 23–29

```
22 Захват лямбды — [this, ViewportClient]
24 Записывает в bMeshStatsVisualizationEnabled значение !bMeshStatsVisualizationEnabled
25 Если (ViewportClient)
27   Вызывает ViewportClient->Invalidate()
```

<a id="sym-132748"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu::__anonb1923ed40202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.cpp, строка 32 · function

```
UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu::__anonb1923ed40202()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Возвращает bMeshStatsVisualizationEnabled
```

<a id="sym-132749"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.cpp, строка 46 · function

```
void UE::Dataflow::FMeshStatsConstructionVisualization::DrawCanvas(const FDataflowConstructionScene * ConstructionScene,FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 46–67

```
48 Если (bMeshStatsVisualizationEnabled && ConstructionScene)
50   Объявляет — int32 TotalTris = 0;
51   Объявляет — int32 TotalVertices = 0;
53   Перебор — for (const UDynamicMeshComponent* const MeshComponent : ConstructionScene->GetDynamicMeshComponents())
55     Если (const UE::Geometry::FDynamicMesh3* const Mesh = MeshComponent->GetMesh())
57       Обновляет TotalTris операцией += с Mesh->TriangleCount()
58       Обновляет TotalVertices операцией += с Mesh->VertexCount()
62   Объявляет — FCanvasTextItem MessageTextItem(FVector2D(10, 40), FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::White);
63   Записывает в MessageTextItem.Text значение FText::Format(LOCTEXT("MeshStatsVisualization_DisplayMessage", "Triangles: {0}   Vertices: {1}"), TotalTris, TotalVertices)
64   Вызывает MessageTextItem.EnableShadow(FLinearColor::Black)
65   Вызывает Canvas->DrawItem(MessageTextItem)
```

<a id="sym-132750"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::GetName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.h, строка 15 · function

```
FName UE::Dataflow::FMeshStatsConstructionVisualization::GetName() const
```

AST · строки 15–18

```
17 Возвращает Name
```

<a id="sym-132751"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.h, строка 19 · prototype

```
void UE::Dataflow::FMeshStatsConstructionVisualization::ExtendViewportShowMenu(const TSharedPtr<FDataflowConstructionViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0133.md#sym-132746)

<a id="sym-132752"></a>

## UE::Dataflow::FMeshStatsConstructionVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/MeshStatsConstructionVisualization.h, строка 20 · prototype

```
void UE::Dataflow::FMeshStatsConstructionVisualization::DrawCanvas(const FDataflowConstructionScene * ConstructionScene,FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-0133.md#sym-132749)

<a id="sym-132753"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeGroupName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyGroupCustomization.cpp, строка 16 · function

```
bool UE::Dataflow::FPropertyGroupCustomization::MakeGroupName(FString & InOutString)
```

AST · строки 16–23

```
18 Объявляет — const FString SourceString = InOutString;
19 Записывает в InOutString значение SlugStringForValidName(InOutString, TEXT("_")).Replace(TEXT("\\"), TEXT("_"))
20 Объявляет — bool bCharsWereRemoved;
21 Тело цикла — do
21   Вызывает InOutString.TrimCharInline(TEXT('_'), &bCharsWereRemoved)
21 Условие продолжения — (bCharsWereRemoved)
22 Возвращает InOutString.Equals(SourceString)
```

<a id="sym-132754"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyGroupCustomization.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FPropertyGroupCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPropertyGroupCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FPropertyGroupCustomization)
```

<a id="sym-132755"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeValidListName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyGroupCustomization.cpp, строка 30 · function

```
bool UE::Dataflow::FPropertyGroupCustomization::MakeValidListName(FString & InOutString,FText & OutErrorMessage) const
```

AST · строки 30–41

```
32 Объявляет — const bool bIsValidGroupName = MakeGroupName(InOutString);
33 Если (!bIsValidGroupName)
35   Записывает в OutErrorMessage значение LOCTEXT("NotAValidGroupName", "To be a valid group name, this text string musn't start by an underscore,\n" "contain whitespaces, or any of the following character: \"',/.:|&!~@#(){}[]=;^%$`")
40 Возвращает bIsValidGroupName
```

<a id="sym-132756"></a>

## UE::Dataflow::FPropertyGroupCustomization::GetListNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyGroupCustomization.cpp, строка 44 · function

```
TArray<FName> UE::Dataflow::FPropertyGroupCustomization::GetListNames(const FManagedArrayCollection & Collection) const
```

AST · строки 44–66

```
47 Объявляет — const TArray<FName> TargetGroupNames = GetTargetGroupNames(Collection);
48 Если (Collection.IsEmpty())
52   Возвращает TargetGroupNames
56 Объявляет — TArray<FName> CollectionGroupNames;
57 Вызывает CollectionGroupNames.Reserve(TargetGroupNames.Num())
58 Перебор — for (const FName& GroupName : Collection.GroupNames())
60   Если (TargetGroupNames.Contains(GroupName))
62     Вызывает CollectionGroupNames.Add(GroupName)
65 Возвращает CollectionGroupNames
```

<a id="sym-132757"></a>

## UE::Dataflow::FPropertyListCustomization::GetPropertyCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 15 · function

```
const FManagedArrayCollection & UE::Dataflow::FPropertyListCustomization::GetPropertyCollection(const TSharedPtr<UE::Dataflow::FContext> & Context,const TSharedPtr<IPropertyHandle> & ChildPropertyHandle,const FName CollectionPropertyName=FName (TEXT ("Collection")))
```

Границы Ctags · строки 15–62

```
20 Объявляет — static const FManagedArrayCollection EmptyCollection;
22 Объявляет — TSharedPtr<IPropertyHandle> OwnerHandle = ChildPropertyHandle;
23 Цикл с условием — while (TSharedPtr<IPropertyHandle> ParentHandle = OwnerHandle->GetParentHandle())
25   Записывает в OwnerHandle значение MoveTemp(ParentHandle)
27 Если (const TSharedPtr<IPropertyHandleStruct> OwnerHandleStruct = OwnerHandle->AsStruct())
29   Если (const TSharedPtr<FStructOnScope> StructOnScope = OwnerHandleStruct->GetStructData())
31     Если (const UStruct* const Struct = StructOnScope->GetStruct())
33       Если (Struct->IsChildOf<FDataflowNode>())
35         Объявляет — const FDataflowNode* const DataflowNode = reinterpret_cast<FDataflowNode*>(StructOnScope->GetStructMemory());
37         Если (const FProperty* const Property = Struct->FindPropertyByName(CollectionPropertyName))
39           Если (const FStructProperty* const StructProperty = CastField<FStructProperty>(Property))
41             Если (StructProperty->GetCPPType(nullptr, CPPF_None) == TEXT("FManagedArrayCollection"))
43               Если (const FDataflowInput* const DataflowInput = DataflowNode->FindInput(StructProperty->ContainerPtrToValuePtr<FManagedArrayCollection*>(DataflowNode)))
46                 Объявляет — UE::Dataflow::FContextThreaded EmptyContext;
47                 Объявляет — UE::Dataflow::FContext& EffectiveContext = Context.IsValid() ? *Context : EmptyContext;
48                 Если (const FDataflowOutput* const ConnectedOutput = DataflowInput->GetConnection())
50                   Возвращает ConnectedOutput->ReadValue(EffectiveContext, EmptyCollection)
52                 Возвращает EmptyCollection
61 Возвращает EmptyCollection
```

<a id="sym-132758"></a>

## UE::Dataflow::FPropertyListCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 64 · function

```
void UE::Dataflow::FPropertyListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 64–102

```
66 Записывает в DataflowGraphEditor значение SDataflowGraphEditor::GetSelectedGraphEditor()
68 Объявляет — uint32 NumChildren;
69 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetNumChildren(NumChildren);
71 Записывает в ChildPropertyHandle значение (Result == FPropertyAccess::Success && NumChildren) ? PropertyHandle->GetChildHandle(0) : nullptr
73 Вызывает ListNames.Reset()
75 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget(PropertyHandle->GetPropertyDisplayName()) ] .ValueContent() .MinDesiredWidth(250) .MaxDesiredWidth(350.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(145.f) [ SAssignNew(ComboButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .OnGetMenuContent(this, &FPropertyListCustomization::OnGetMenuContent) .ButtonContent() [ SNew(SEditableTextBox) .Text(this, &FPropertyListCustomization::GetText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &FPropertyListCustomization::OnTextCommitted) .OnVerifyTextChanged(this, &FPropertyListCustomization::OnVerifyTextChanged) ] ] ]
```

<a id="sym-132759"></a>

## UE::Dataflow::FPropertyListCustomization::GetText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 104 · function

```
FText UE::Dataflow::FPropertyListCustomization::GetText() const
```

AST · строки 104–112

```
106 Объявляет — FText Text;
107 Если (ChildPropertyHandle)
109   Вызывает ChildPropertyHandle->GetValueAsFormattedText(Text)
111 Возвращает Text
```

<a id="sym-132760"></a>

## UE::Dataflow::FPropertyListCustomization::OnTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 114 · function

```
void UE::Dataflow::FPropertyListCustomization::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 114–129

```
116 Если (ChildPropertyHandle)
118   Объявляет — FText CurrentText;
119   Вызывает ChildPropertyHandle->GetValueAsFormattedText(CurrentText)
121   Если (!NewText.ToString().Equals(CurrentText.ToString(), ESearchCase::CaseSensitive))
123     Объявляет — FString String = NewText.ToString();
124     Объявляет — FText UnusedErrorString;
125     Вызывает MakeValidListName(String, UnusedErrorString)
126     Вызывает ChildPropertyHandle->SetValueFromFormattedString(String)
```

<a id="sym-132761"></a>

## UE::Dataflow::FPropertyListCustomization::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 131 · function

```
void UE::Dataflow::FPropertyListCustomization::OnSelectionChanged(TSharedPtr<FText> ItemSelected,ESelectInfo::Type)
```

AST · строки 131–152

```
133 Если (ChildPropertyHandle)
136   Если (ItemSelected)
138     Объявляет — FText CurrentText;
139     Вызывает ChildPropertyHandle->GetValueAsFormattedText(CurrentText)
141     Если (!ItemSelected->EqualTo(CurrentText))
143       Вызывает ChildPropertyHandle->SetValueFromFormattedString(ItemSelected->ToString())
146     Если (TSharedPtr<SComboButton> PinnedComboButton = ComboButton.Pin())
148       Вызывает PinnedComboButton->SetIsOpen(false)
```

<a id="sym-132762"></a>

## UE::Dataflow::FPropertyListCustomization::OnVerifyTextChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 154 · function

```
bool UE::Dataflow::FPropertyListCustomization::OnVerifyTextChanged(const FText & Text,FText & OutErrorMessage)
```

AST · строки 154–158

```
156 Объявляет — FString TextString = Text.ToString();
157 Возвращает MakeValidListName(TextString, OutErrorMessage)
```

<a id="sym-132763"></a>

## UE::Dataflow::FPropertyListCustomization::MakeCategoryViewWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 160 · function

```
TSharedRef<ITableRow> UE::Dataflow::FPropertyListCustomization::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 160–176

```
162 Если (Item)
164   Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(4) [ SNew(STextBlock) .Text(*Item) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
172 Иначе
174   Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable)
```

<a id="sym-132764"></a>

## UE::Dataflow::FPropertyListCustomization::OnGetMenuContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/PropertyListCustomization.cpp, строка 178 · function

```
TSharedRef<SWidget> UE::Dataflow::FPropertyListCustomization::OnGetMenuContent()
```

AST · строки 178–205

```
180 Объявляет — const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin();
181 Объявляет — const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>();
183 Вызывает ListNames.Reset()
186 Объявляет — const FManagedArrayCollection& Collection = GetPropertyCollection(Context, ChildPropertyHandle, GetCollectionPropertyName());
188 Объявляет — const TArray<FName> TargetListNames = OnGetListNames.IsBound() ? OnGetListNames.Execute(Collection) : TArray<FName>();
189 Перебор — for (const FName& ListName : TargetListNames)
191   Вызывает ListNames.Add(MakeShareable(new FText(FText::FromName(ListName))))
194 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SNew(SListView<TSharedPtr<FText>>) .ListItemsSource(&ListNames) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &FPropertyListCustomization::MakeCategoryViewWidget) .OnSelectionChanged(this, &FPropertyListCustomization::OnSelectionChanged) ]
```

<a id="sym-132765"></a>

## SDataflowGraphActionWidget::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowGraphActionWidget.h, строка 14 · function

```
SDataflowGraphActionWidget::SLATE_BEGIN_ARGS(SDataflowGraphActionWidget)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-132766"></a>

## SDataflowGraphActionWidget::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowGraphActionWidget.h, строка 15 · function

```
SDataflowGraphActionWidget::SLATE_ARGUMENT(TSharedPtr<SWidget>,NameWidget)
```

Границы Ctags · строки 15–56

```
20 Вызывает check(InCreateData->Action.IsValid())
21 Записывает в ActionPtr значение InCreateData->Action
22 Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
25 Объявляет — TSharedRef<SWidget> IconWidget = SNullWidget::NullWidget;
26 Если (const FSlateBrush* const PrimaryIcon = InCreateData->Action->GetPaletteIcon())
28   Вызывает SAssignNew(IconWidget, SImage) .DesiredSizeOverride(FVector2D(16)) .Image(PrimaryIcon)
34 Объявляет — const TSharedRef<SWidget> NameWidget = SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InCreateData->Action->GetMenuDescription()) ;
40 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InCreateData->Action->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ NameWidget ] ]
```

<a id="sym-132767"></a>

## SDataflowGraphActionWidget::OnMouseButtonDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowGraphActionWidget.h, строка 58 · function

```
FReply SDataflowGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 58–66

```
60 Если (MouseButtonDownDelegate.Execute(ActionPtr))
62   Возвращает FReply::Handled()
65 Возвращает FReply::Unhandled()
```

<a id="sym-132768"></a>

## SDataflowTemplatePicker::ShowModal

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 28 · function

```
FDataflowPickerResult SDataflowTemplatePicker::ShowModal(const TArray<FDataflowTemplateOption> & Templates,TSharedPtr<SWindow> ParentWindow)
```

AST · строки 28–53

```
32 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("DialogTitle", "Choose Dataflow Setup")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(640.f, 560.f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(true) .MinWidth(480.f) .MinHeight(400.f);
43 Объявляет — TSharedRef<SDataflowTemplatePicker> Picker = SNew(SDataflowTemplatePicker) .Templates(Templates) .ParentWindow(Window);
48 Вызывает Window->SetContent(Picker)
50 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow)
52 Возвращает Picker->GetResult()
```

<a id="sym-132769"></a>

## SDataflowTemplatePicker::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 55 · function

```
void SDataflowTemplatePicker::Construct(const FArguments & InArgs)
```

AST · строки 55–128

```
57 Записывает в Templates значение InArgs._Templates
58 Записывает в OwnerWindow значение InArgs._ParentWindow
60 Операция — ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 14.f, 16.f, 10.f) [ SNew(STextBlock) .Text(LOCTEXT("HeaderLabel", "Choose a Dataflow Graph template")) .TextStyle(FAppStyle::Get(), "LargeText") ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] // Template tiles — fills all space not claimed by the fixed sections below. + SVerticalBox::Slot() .FillHeight(1.f) .Padding(16.f, 12.f, 16.f, 0.f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ BuildTemplateGrid() ] ] // "or pick existing" divider + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 14.f) [ SNew(STextBlock) .Text(LOCTEXT("OrExisting", "Or pick an existing Dataflow Graph")) .TextStyle(FAppStyle::Get(), "LargeText") ] // Embedded asset picker + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 0.f, 16.f, 4.f) [ BuildAssetPickerSection() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) [ SNew(SSeparator) ] // Bottom bar + SVerticalBox::Slot() .AutoHeight() [ BuildBottomBar() ] ] ]
```

<a id="sym-132770"></a>

## SDataflowTemplatePicker::BuildTemplateGrid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 132 · function

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildTemplateGrid()
```

AST · строки 132–148

```
135 Объявляет — TSharedRef<SWrapBox> Grid = SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(8.f, 8.f));
139 Цикл — for (int32 i = 0; i < Templates.Num(); ++i)
141   Операция — Grid->AddSlot() [ MakeTemplateTile(Templates[i], i) ]
147 Возвращает Grid
```

<a id="sym-132771"></a>

## SDataflowTemplatePicker::MakeTemplateTile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 150 · function

```
TSharedRef<SWidget> SDataflowTemplatePicker::MakeTemplateTile(const FDataflowTemplateOption & Option,int32 Index)
```

AST · строки 150–200

```
153 Объявляет — using namespace DataflowTemplatePickerPrivate;
155 Объявляет — const FSlateBrush* IconBrush = Option.Icon ? Option.Icon : FAppStyle::GetBrush("ClassIcon.DataTable");
161 Возвращает SNew(SBox) .WidthOverride(TileSize) .HeightOverride(TileSize) .ToolTipText(Option.Tooltip) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([this, Index]() { return GetTileCheckState(Index); }) .OnCheckStateChanged(this, &SDataflowTemplatePicker::OnTemplateTileChecked, Index) .HAlign(HAlign_Center) .Padding(6.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(IconBrush) .DesiredSizeOverride(FVector2D(TileIconSize, TileIconSize)) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(STextBlock) .Text(Option.DisplayName) .Justification(ETextJustify::Center) .WrapTextAt(TileSize - 12.f) ] ] ]
```

<a id="sym-132772"></a>

## SDataflowTemplatePicker::MakeTemplateTile::__anonea2523da0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 169 · function

```
SDataflowTemplatePicker::MakeTemplateTile::__anonea2523da0102()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this, Index]
170 Возвращает GetTileCheckState(Index)
```

<a id="sym-132773"></a>

## SDataflowTemplatePicker::BuildAssetPickerSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 202 · function

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildAssetPickerSection()
```

AST · строки 202–242

```
204 Возвращает SNew(SHorizontalBox) // Combo button — shows current selection, opens the inline picker as a dropdown. + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SAssignNew(AssetComboButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ContentPadding(FMargin(4.f, 2.f)) .CollapseMenuOnParentFocus(true) .OnGetMenuContent(this, &SDataflowTemplatePicker::MakeAssetPickerMenu) .ButtonContent() [ SNew(STextBlock) .Text(this, &SDataflowTemplatePicker::GetSelectedAssetLabel) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] // Clear button — visible only when an asset is selected. + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Visibility_Lambda([this]() { return HasAssetSelected() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([this]() { OnClearAssetSelection(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("ClearAssetTip", "Clear selected asset")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ]
```

<a id="sym-132774"></a>

## SDataflowTemplatePicker::BuildAssetPickerSection::__anonea2523da0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 233 · function

```
SDataflowTemplatePicker::BuildAssetPickerSection::__anonea2523da0202()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this]
233 Возвращает HasAssetSelected() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-132775"></a>

## SDataflowTemplatePicker::BuildAssetPickerSection::__anonea2523da0302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 234 · function

```
SDataflowTemplatePicker::BuildAssetPickerSection::__anonea2523da0302()
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Вызывает OnClearAssetSelection()
234 Возвращает FReply::Handled()
```

<a id="sym-132776"></a>

## SDataflowTemplatePicker::MakeAssetPickerMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 244 · function

```
TSharedRef<SWidget> SDataflowTemplatePicker::MakeAssetPickerMenu()
```

AST · строки 244–266

```
246 Объявляет — FAssetPickerConfig Config;
247 Вызывает Config.Filter.ClassPaths.Add(UDataflow::StaticClass()->GetClassPathName())
248 Записывает в Config.bAllowNullSelection значение false
249 Записывает в Config.bShowBottomToolbar значение false
250 Записывает в Config.bAutohideSearchBar значение false
251 Записывает в Config.InitialAssetViewType значение EAssetViewType::List
252 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP( this, &SDataflowTemplatePicker::OnAssetSelected)
254 Записывает в Config.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP( this, &SDataflowTemplatePicker::OnAssetDoubleClicked)
257 Объявляет — IContentBrowserSingleton& CB = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
260 Возвращает SNew(SBox) .WidthOverride(350.f) .HeightOverride(300.f) [ CB.CreateAssetPicker(Config) ]
```

<a id="sym-132777"></a>

## SDataflowTemplatePicker::BuildBottomBar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 268 · function

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildBottomBar()
```

AST · строки 268–306

```
270 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) // Spacer + SHorizontalBox::Slot() .FillWidth(1.f) // Right: No Dataflow + OK buttons + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.f, 10.f, 16.f, 10.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("NoneBtn", "No Dataflow")) .ToolTipText(LOCTEXT("NoneTip", "Continue without attaching a Dataflow graph")) .OnClicked(this, &SDataflowTemplatePicker::OnNoDataflowClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OKBtn", "OK")) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .IsEnabled(this, &SDataflowTemplatePicker::IsOKEnabled) .OnClicked(this, &SDataflowTemplatePicker::OnOKClicked) ] ]
```

<a id="sym-132778"></a>

## SDataflowTemplatePicker::OnTemplateTileChecked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 308 · function

```
void SDataflowTemplatePicker::OnTemplateTileChecked(ECheckBoxState NewState,int32 Index)
```

AST · строки 308–325

```
310 Если (NewState == ECheckBoxState::Checked)
312   Записывает в CandidateResult.Type значение EDataflowPickerResult::Template
313   Записывает в CandidateResult.TemplateIndex значение Index
314   Записывает в CandidateResult.TemplateId значение Templates[Index].TemplateId
315   Записывает в CandidateResult.SelectedAsset значение FAssetData()
317 Иначе
320   Если (CandidateResult.TemplateIndex == Index)
322     Записывает в CandidateResult значение FDataflowPickerResult{}
```

<a id="sym-132779"></a>

## SDataflowTemplatePicker::OnAssetSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 327 · function

```
void SDataflowTemplatePicker::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 327–338

```
329 Записывает в CandidateResult.Type значение EDataflowPickerResult::ExistingAsset
330 Записывает в CandidateResult.SelectedAsset значение AssetData
331 Записывает в CandidateResult.TemplateIndex значение INDEX_NONE
332 Записывает в CandidateResult.TemplateId значение NAME_None
334 Если (TSharedPtr<SComboButton> Combo = AssetComboButton.Pin())
336   Вызывает Combo->SetIsOpen(false)
```

<a id="sym-132780"></a>

## SDataflowTemplatePicker::OnAssetDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 340 · function

```
void SDataflowTemplatePicker::OnAssetDoubleClicked(const FAssetData & AssetData)
```

AST · строки 340–344

```
342 Вызывает OnAssetSelected(AssetData)
343 Вызывает OnOKClicked()
```

<a id="sym-132781"></a>

## SDataflowTemplatePicker::OnClearAssetSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 346 · function

```
void SDataflowTemplatePicker::OnClearAssetSelection()
```

AST · строки 346–352

```
348 Если (CandidateResult.Type == EDataflowPickerResult::ExistingAsset)
350   Записывает в CandidateResult значение FDataflowPickerResult{}
```

<a id="sym-132782"></a>

## SDataflowTemplatePicker::GetSelectedAssetLabel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 354 · function

```
FText SDataflowTemplatePicker::GetSelectedAssetLabel() const
```

AST · строки 354–361

```
356 Если (CandidateResult.Type == EDataflowPickerResult::ExistingAsset && CandidateResult.SelectedAsset.IsValid())
358   Возвращает FText::FromName(CandidateResult.SelectedAsset.AssetName)
360 Возвращает LOCTEXT("NoAssetSelected", "None")
```

<a id="sym-132783"></a>

## SDataflowTemplatePicker::HasAssetSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 363 · function

```
bool SDataflowTemplatePicker::HasAssetSelected() const
```

AST · строки 363–366

```
365 Возвращает CandidateResult.Type == EDataflowPickerResult::ExistingAsset && CandidateResult.SelectedAsset.IsValid()
```

<a id="sym-132784"></a>

## SDataflowTemplatePicker::OnNoDataflowClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 368 · function

```
FReply SDataflowTemplatePicker::OnNoDataflowClicked()
```

AST · строки 368–374

```
371 Записывает в Result значение { EDataflowPickerResult::None, INDEX_NONE, NAME_None, FAssetData() }
372 Вызывает CloseOwnerWindow()
373 Возвращает FReply::Handled()
```

<a id="sym-132785"></a>

## SDataflowTemplatePicker::OnOKClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 376 · function

```
FReply SDataflowTemplatePicker::OnOKClicked()
```

AST · строки 376–382

```
379 Записывает в Result значение CandidateResult
380 Вызывает CloseOwnerWindow()
381 Возвращает FReply::Handled()
```

<a id="sym-132786"></a>

## SDataflowTemplatePicker::OnCancelClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 384 · function

```
FReply SDataflowTemplatePicker::OnCancelClicked()
```

AST · строки 384–389

```
386 Записывает в Result значение FDataflowPickerResult{}
387 Вызывает CloseOwnerWindow()
388 Возвращает FReply::Handled()
```

<a id="sym-132787"></a>

## SDataflowTemplatePicker::CloseOwnerWindow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 391 · function

```
void SDataflowTemplatePicker::CloseOwnerWindow()
```

AST · строки 391–397

```
393 Если (TSharedPtr<SWindow> Window = OwnerWindow.Pin())
395   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-132788"></a>

## SDataflowTemplatePicker::GetTileCheckState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 399 · function

```
ECheckBoxState SDataflowTemplatePicker::GetTileCheckState(int32 Index) const
```

AST · строки 399–404

```
401 Возвращает (CandidateResult.Type == EDataflowPickerResult::Template && CandidateResult.TemplateIndex == Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-132789"></a>

## SDataflowTemplatePicker::IsOKEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.cpp, строка 406 · function

```
bool SDataflowTemplatePicker::IsOKEnabled() const
```

AST · строки 406–417

```
408 Выбор ветви — switch (CandidateResult.Type)
410   Ветка EDataflowPickerResult::Template
411     Возвращает Templates.IsValidIndex(CandidateResult.TemplateIndex)
412   Ветка EDataflowPickerResult::ExistingAsset
413     Возвращает CandidateResult.SelectedAsset.IsValid()
414   Ветка default
415     Возвращает false
```

<a id="sym-132790"></a>

## SDataflowTemplatePicker::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 50 · function

```
SDataflowTemplatePicker::SLATE_BEGIN_ARGS(SDataflowTemplatePicker)
```

AST · строки 50–52

```
51 Инициализирует — : _ParentWindow()
52 Пустое тело функции.
```

<a id="sym-132791"></a>

## SDataflowTemplatePicker::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 53 · prototype

```
SDataflowTemplatePicker::SLATE_ARGUMENT(TArray<FDataflowTemplateOption>,Templates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-132792"></a>

## SDataflowTemplatePicker::ShowModal

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 63 · prototype

```
FDataflowPickerResult SDataflowTemplatePicker::ShowModal(const TArray<FDataflowTemplateOption> & Templates,TSharedPtr<SWindow> ParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132768)

Комментарий исходника

```
Creates a modal window, blocks until dismissed, then returns the result.
Pass a valid ParentWindow to centre the dialog; nullptr uses the main window.
```

<a id="sym-132793"></a>

## SDataflowTemplatePicker::GetResult

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 67 · function

```
const FDataflowPickerResult & SDataflowTemplatePicker::GetResult() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Result
```

<a id="sym-132794"></a>

## SDataflowTemplatePicker::BuildTemplateGrid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 71 · prototype

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildTemplateGrid()
```

[Разбор связанной реализации](symbols-0133.md#sym-132770)

Комментарий исходника

```
Build helpers
```

<a id="sym-132795"></a>

## SDataflowTemplatePicker::MakeTemplateTile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 72 · prototype

```
TSharedRef<SWidget> SDataflowTemplatePicker::MakeTemplateTile(const FDataflowTemplateOption & Option,int32 Index)
```

[Разбор связанной реализации](symbols-0133.md#sym-132771)

<a id="sym-132796"></a>

## SDataflowTemplatePicker::BuildAssetPickerSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 73 · prototype

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildAssetPickerSection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132773)

<a id="sym-132797"></a>

## SDataflowTemplatePicker::MakeAssetPickerMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 74 · prototype

```
TSharedRef<SWidget> SDataflowTemplatePicker::MakeAssetPickerMenu()
```

[Разбор связанной реализации](symbols-0133.md#sym-132776)

<a id="sym-132798"></a>

## SDataflowTemplatePicker::BuildBottomBar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 75 · prototype

```
TSharedRef<SWidget> SDataflowTemplatePicker::BuildBottomBar()
```

[Разбор связанной реализации](symbols-0133.md#sym-132777)

<a id="sym-132799"></a>

## SDataflowTemplatePicker::OnTemplateTileChecked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 78 · prototype

```
void SDataflowTemplatePicker::OnTemplateTileChecked(ECheckBoxState NewState,int32 Index)
```

[Разбор связанной реализации](symbols-0133.md#sym-132778)

Комментарий исходника

```
Interaction
```

<a id="sym-132800"></a>

## SDataflowTemplatePicker::OnAssetSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 79 · prototype

```
void SDataflowTemplatePicker::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0133.md#sym-132779)

<a id="sym-132801"></a>

## SDataflowTemplatePicker::OnAssetDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 80 · prototype

```
void SDataflowTemplatePicker::OnAssetDoubleClicked(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0133.md#sym-132780)

<a id="sym-132802"></a>

## SDataflowTemplatePicker::OnClearAssetSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 81 · prototype

```
void SDataflowTemplatePicker::OnClearAssetSelection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132781)

<a id="sym-132803"></a>

## SDataflowTemplatePicker::OnNoDataflowClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 82 · prototype

```
FReply SDataflowTemplatePicker::OnNoDataflowClicked()
```

[Разбор связанной реализации](symbols-0133.md#sym-132784)

<a id="sym-132804"></a>

## SDataflowTemplatePicker::OnOKClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 83 · prototype

```
FReply SDataflowTemplatePicker::OnOKClicked()
```

[Разбор связанной реализации](symbols-0133.md#sym-132785)

<a id="sym-132805"></a>

## SDataflowTemplatePicker::OnCancelClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 84 · prototype

```
FReply SDataflowTemplatePicker::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0133.md#sym-132786)

<a id="sym-132806"></a>

## SDataflowTemplatePicker::CloseOwnerWindow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 85 · prototype

```
void SDataflowTemplatePicker::CloseOwnerWindow()
```

[Разбор связанной реализации](symbols-0133.md#sym-132787)

<a id="sym-132807"></a>

## SDataflowTemplatePicker::GetTileCheckState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 88 · prototype

```
ECheckBoxState SDataflowTemplatePicker::GetTileCheckState(int32 Index) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132788)

Комментарий исходника

```
Attribute getters (used by Slate attribute bindings)
```

<a id="sym-132808"></a>

## SDataflowTemplatePicker::IsOKEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 89 · prototype

```
bool SDataflowTemplatePicker::IsOKEnabled() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132789)

<a id="sym-132809"></a>

## SDataflowTemplatePicker::GetSelectedAssetLabel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 90 · prototype

```
FText SDataflowTemplatePicker::GetSelectedAssetLabel() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132782)

<a id="sym-132810"></a>

## SDataflowTemplatePicker::HasAssetSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SDataflowTemplatePicker.h, строка 91 · prototype

```
bool SDataflowTemplatePicker::HasAssetSelected() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132783)

<a id="sym-132811"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.cpp, строка 8 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FScalarVertexPropertyGroupCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FScalarVertexPropertyGroupCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает MakeShareable(new FScalarVertexPropertyGroupCustomization)
```

<a id="sym-132812"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.cpp, строка 13 · function

```
TArray<FName> UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetTargetGroupNames(const FManagedArrayCollection & Collection) const
```

AST · строки 13–16

```
15 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetTargetGroupNames()
```

<a id="sym-132813"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetCollectionPropertyName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.cpp, строка 18 · function

```
FName UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetCollectionPropertyName() const
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowCollectionAddScalarVertexPropertyNode, Collection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowCollectionAddScalarVertexPropertyNode, Collection)
```

<a id="sym-132814"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FScalarVertexPropertyGroupCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132811)

<a id="sym-132815"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.h, строка 19 · prototype

```
TArray<FName> UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetTargetGroupNames(const FManagedArrayCollection & Collection) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132812)

Комментарий исходника

```
~ Begin FPropertyGroupCustomization interface
```

<a id="sym-132816"></a>

## UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetCollectionPropertyName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/ScalarVertexPropertyGroupCustomization.h, строка 20 · prototype

```
FName UE::Dataflow::FScalarVertexPropertyGroupCustomization::GetCollectionPropertyName() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132813)

<a id="sym-132817"></a>

## SSelectionViewRow::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 19 · function

```
void SSelectionViewRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,const TSharedPtr<const FSelectionViewHeader> & InHeader,const TSharedPtr<const FSelectionViewItem> & InItem)
```

AST · строки 19–28

```
21 Записывает в Header значение InHeader
22 Записывает в Item значение InItem
24 Вызывает SMultiColumnTableRow<TSharedPtr<const FSelectionViewItem>>::Construct( FSuperRowType::FArguments() .Style(&FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")), OwnerTableView)
```

<a id="sym-132818"></a>

## SSelectionViewRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 31 · function

```
TSharedRef<SWidget> SSelectionViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 31–59

```
33 Объявляет — int32 FoundIndex;
34 Если (Header->ColumnNames.Find(ColumnName, FoundIndex))
36   Объявляет — const FString& AttrValue = Item->Values[FoundIndex];
38   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AttrValue)) .ShadowColorAndOpacity(FLinearColor(0.1f, 0.1f, 0.1f, 1.f)) .Visibility(EVisibility::Visible) .Font_Lambda([this]() -> FSlateFontInfo { if (Item->Values[1] == FSelectionViewItem::SelectedName.ToString()) { return FCoreStyle::GetDefaultFontStyle("Bold", 10); } return FCoreStyle::GetDefaultFontStyle("Regular", 10); }) ]
58 Возвращает SNullWidget::NullWidget
```

<a id="sym-132819"></a>

## SSelectionViewRow::GenerateWidgetForColumn::__anond9c5dde00102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 47 · function

```
FSlateFontInfo SSelectionViewRow::GenerateWidgetForColumn::__anond9c5dde00102()
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [this]
48 Если (Item->Values[1] == FSelectionViewItem::SelectedName.ToString())
50   Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
53 Возвращает FCoreStyle::GetDefaultFontStyle("Regular", 10)
```

<a id="sym-132820"></a>

## SSelectionView::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 65 · function

```
void SSelectionView::Construct(const FArguments & InArgs)
```

AST · строки 65–96

```
67 Записывает в SelectedOutput значение InArgs._SelectedOutput
69 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
73 Если (!SelectionInfoMap.IsEmpty())
75   Вызывает RegenerateHeader()
76   Вызывает RepopulateListView()
79 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<const FSelectionViewItem>>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SSelectionView::GenerateRow) .HeaderRow(HeaderRowWidget) ] ] ]
```

<a id="sym-132821"></a>

## SSelectionView::SetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 99 · function

```
void SSelectionView::SetSelectedOutput(const FName & InSelectedOutput)
```

AST · строки 99–105

```
101 Записывает в SelectedOutput значение InSelectedOutput
103 Вызывает RegenerateHeader()
104 Вызывает RepopulateListView()
```

<a id="sym-132822"></a>

## SSelectionView::GetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 108 · function

```
const FName & SSelectionView::GetSelectedOutput() const
```

Границы Ctags · строки 108–111

```
110 Возвращает SelectedOutput
```

<a id="sym-132823"></a>

## SSelectionView::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 114 · function

```
void SSelectionView::RegenerateHeader()
```

AST · строки 114–157

```
116 Вызывает HeaderRowWidget->ClearColumns()
118 Записывает в Header значение MakeShared<FSelectionViewHeader>()
120 Если (SelectionInfoMap.Num() > 0 && !SelectedOutput.IsNone() && SelectedOutput.ToString() != "")
122   Если (SelectionInfoMap[SelectedOutput.ToString()].OutputType == "FDataflowTransformSelection")
124     Вызывает Header->ColumnNames.Add(FSelectionViewHeader::IndexColumnNameTransform)
126   Иначе
126     Если (SelectionInfoMap[SelectedOutput.ToString()].OutputType == "FDataflowVertexSelection")
128       Вызывает Header->ColumnNames.Add(FSelectionViewHeader::IndexColumnNameVertex)
130     Иначе
130       Если (SelectionInfoMap[SelectedOutput.ToString()].OutputType == "FDataflowFaceSelection")
132         Вызывает Header->ColumnNames.Add(FSelectionViewHeader::IndexColumnNameFace)
135 Иначе
137   Вызывает Header->ColumnNames.Add(FName(" "))
140 Вызывает Header->ColumnNames.Add(FSelectionViewHeader::SelectionStatusColumnName)
142 Объявляет — constexpr float CustomFillWidth = 1.0f;
144 Цикл — for (int32 AttributeNameIndex = 0; AttributeNameIndex < Header->ColumnNames.Num(); ++AttributeNameIndex)
146   Объявляет — const FName& ColumnName = Header->ColumnNames[AttributeNameIndex];
148   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(ColumnName) .DefaultLabel(FText::FromName(ColumnName)) .FillWidth(CustomFillWidth) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center) )
```

<a id="sym-132824"></a>

## SSelectionView::RepopulateListView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 160 · function

```
void SSelectionView::RepopulateListView()
```

AST · строки 160–204

```
162 Вызывает ListItems.Empty()
164 Если (SelectionInfoMap.Num() > 0 && !SelectedOutput.IsNone() && SelectedOutput.ToString() != "")
166   Объявляет — const int32 NumElems = SelectionInfoMap[SelectedOutput.ToString()].SelectionArray.Num();
167   Объявляет — int32 NumSelectedElems = 0;
169   Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
171     Объявляет — const TSharedPtr<FSelectionViewItem> NewItem = MakeShared<FSelectionViewItem>();
172     Вызывает NewItem->Values.SetNum(Header->ColumnNames.Num())
174     Цикл — for (int32 ColumnIdx = 0; ColumnIdx < Header->ColumnNames.Num(); ++ColumnIdx)
176       Объявляет — const FName& ColumnName = Header->ColumnNames[ColumnIdx];
177       Если (ColumnName == FSelectionViewHeader::SelectionStatusColumnName)
179         Если (SelectionInfoMap[SelectedOutput.ToString()].SelectionArray[Idx])
181           Записывает в NewItem->Values[ColumnIdx] значение FSelectionViewItem::SelectedName.ToString()
183           Операция — NumSelectedElems++
185         Иначе
187           Записывает в NewItem->Values[ColumnIdx] значение FSelectionViewItem::NotSelectedName.ToString()
190       Иначе
192         Записывает в NewItem->Values[ColumnIdx] значение FString::FromInt(Idx)
196     Вызывает ListItems.Add(NewItem)
199   Записывает в NumItems значение NumElems
200   Записывает в NumSelectedItems значение NumSelectedElems
203 Вызывает ListView->RequestListRefresh()
```

<a id="sym-132825"></a>

## SSelectionView::GenerateRow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 206 · function

```
TSharedRef<ITableRow> SSelectionView::GenerateRow(TSharedPtr<const FSelectionViewItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 206–213

```
208 Объявляет — const FTableRowStyle AlternatingTableRowStyle = FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow");
210 Объявляет — TSharedRef<SSelectionViewRow> NewSelectionViewRow = SNew(SSelectionViewRow, OwnerTable, this->Header, InItem);
212 Возвращает NewSelectionViewRow
```

<a id="sym-132826"></a>

## SSelectionViewWidget::NodeOutputsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 220 · function

```
void SSelectionViewWidget::NodeOutputsComboBoxSelectionChanged(FName InSelectedOutput,ESelectInfo::Type InSelectInfo)
```

AST · строки 220–233

```
222 Если (SelectionTable)
224   Если (SelectionTable->GetSelectedOutput() != InSelectedOutput)
226     Вызывает SelectionTable->SetSelectedOutput(InSelectedOutput)
228     Вызывает NodeOutputsComboBoxLabel->SetText(FText::FromName(SelectionTable->GetSelectedOutput()))
230     Вызывает SetStatusText()
```

<a id="sym-132827"></a>

## SSelectionViewWidget::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 235 · function

```
const FSlateBrush * SSelectionViewWidget::GetPinButtonImage() const
```

AST · строки 235–245

```
237 Если (bIsPinnedDown)
239   Возвращает FAppStyle::Get().GetBrush("Icons.Pinned")
241 Иначе
243   Возвращает FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-132828"></a>

## SSelectionViewWidget::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 247 · function

```
const FSlateBrush * SSelectionViewWidget::GetLockButtonImage() const
```

AST · строки 247–257

```
249 Если (bIsRefreshLocked)
251   Возвращает FAppStyle::Get().GetBrush("Icons.Lock")
253 Иначе
255   Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
```

<a id="sym-132829"></a>

## SSelectionViewWidget::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 259 · function

```
void SSelectionViewWidget::Construct(const FArguments & InArgs)
```

AST · строки 259–403

```
261 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Node: [ MakeBox_0 ] [O] SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 10.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(FText::FromString("Node: ")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(10.0f, 10.0f, 10.0f, 5.0f) [ SAssignNew(NodeNameTextBlock, STextBlock) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 10.0f, 4.0f, 5.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("PinDownButtonToolTip", "The button pins down the panel. When it pinned down it doesn't react to node selection change.")) .IsChecked_Lambda([this]()-> ECheckBoxState { if (bIsPinnedDown) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (!NodeNameTextBlock->GetText().IsEmpty()) { bIsPinnedDown = !bIsPinnedDown; OnPinnedDownChangedDelegate.Broadcast(bIsPinnedDown); } }) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SSelectionViewWidget::GetPinButtonImage) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 10.0f, 10.0f, 5.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("LockRefreshButtonToolTip", "The button locks the refresh of the values in the panel.")) .IsChecked_Lambda([this]()-> ECheckBoxState { if (bIsRefreshLocked) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (!NodeNameTextBlock->GetText().IsEmpty()) { bIsRefreshLocked = !bIsRefreshLocked; OnRefreshLockedChangedDelegate.Broadcast(bIsRefreshLocked); } }) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SSelectionViewWidget::GetLockButtonImage) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ // Output: [ TransformSelection |V|] SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 10.0f) [ SNew(STextBlock) .Text(FText::FromString("Output: ")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(10.0f, 0.0f, 10.0f, 10.0f) [ SAssignNew(NodeOutputsComboBox, SComboBox<FName>) .ToolTipText(LOCTEXT("NodeOutputsToolTip", "Select a node output to see the output's data")) .OptionsSource(&NodeOutputs) .OnGenerateWidget(SComboBox<FName>::FOnGenerateWidget::CreateLambda([](FName Item)->TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromName(Item)); })) .OnSelectionChanged(this, &SSelectionViewWidget::NodeOutputsComboBoxSelectionChanged) [ SAssignNew(NodeOutputsComboBoxLabel, STextBlock) .Text(GetNoOutputText()) ] ] ] + SVerticalBox::Slot() [ SAssignNew(SelectionTable, SSelectionView) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 10.0f, 0.0f, 5.0f) [ SAssignNew(StatusTextBlock, STextBlock) ] ] ]
```

<a id="sym-132830"></a>

## SSelectionViewWidget::Construct::__anond9c5dde00202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 294 · function

```
ECheckBoxState SSelectionViewWidget::Construct::__anond9c5dde00202()
```

Лямбда AST · строки 294–300

```
293 Захват лямбды — [this]
295 Если (bIsPinnedDown)
297   Возвращает ECheckBoxState::Checked
299 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-132831"></a>

## SSelectionViewWidget::Construct::__anond9c5dde00302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 302 · function

```
SSelectionViewWidget::Construct::__anond9c5dde00302(ECheckBoxState State)
```

Лямбда AST · строки 302–308

```
301 Захват лямбды — [this]
303 Если (!NodeNameTextBlock->GetText().IsEmpty())
305   Записывает в bIsPinnedDown значение !bIsPinnedDown
306   Вызывает OnPinnedDownChangedDelegate.Broadcast(bIsPinnedDown)
```

<a id="sym-132832"></a>

## SSelectionViewWidget::Construct::__anond9c5dde00402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 326 · function

```
ECheckBoxState SSelectionViewWidget::Construct::__anond9c5dde00402()
```

Лямбда AST · строки 326–332

```
325 Захват лямбды — [this]
327 Если (bIsRefreshLocked)
329   Возвращает ECheckBoxState::Checked
331 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-132833"></a>

## SSelectionViewWidget::Construct::__anond9c5dde00502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 334 · function

```
SSelectionViewWidget::Construct::__anond9c5dde00502(ECheckBoxState State)
```

Лямбда AST · строки 334–340

```
333 Захват лямбды — [this]
335 Если (!NodeNameTextBlock->GetText().IsEmpty())
337   Записывает в bIsRefreshLocked значение !bIsRefreshLocked
338   Вызывает OnRefreshLockedChangedDelegate.Broadcast(bIsRefreshLocked)
```

<a id="sym-132834"></a>

## SSelectionViewWidget::Construct::__anond9c5dde00602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 373 · function

```
TSharedRef<SWidget> SSelectionViewWidget::Construct::__anond9c5dde00602(FName Item)
```

Лямбда AST · строки 373–376

```
372 Захват лямбды — []
374 Возвращает SNew(STextBlock) .Text(FText::FromName(Item))
```

<a id="sym-132835"></a>

## SSelectionViewWidget::SetData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 406 · function

```
void SSelectionViewWidget::SetData(const FString & InNodeName)
```

AST · строки 406–422

```
408 Записывает в NodeName значение InNodeName
410 Вызывает NodeOutputs.Empty()
412 Если (!NodeName.IsEmpty())
414   Если (SelectionTable->GetSelectionInfoMap().Num() > 0)
416     Перебор — for (auto& Info : SelectionTable->GetSelectionInfoMap())
418       Вызывает NodeOutputs.Add(FName(*Info.Key))
```

<a id="sym-132836"></a>

## SSelectionViewWidget::RefreshWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 425 · function

```
void SSelectionViewWidget::RefreshWidget()
```

AST · строки 425–440

```
427 Вызывает NodeNameTextBlock->SetText(FText::FromString(NodeName))
429 Вызывает NodeOutputsComboBox->RefreshOptions()
430 Вызывает NodeOutputsComboBox->ClearSelection()
432 Если (NodeOutputs.Num() > 0)
434   Вызывает NodeOutputsComboBox->SetSelectedItem(NodeOutputs[0])
436 Иначе
438   Вызывает NodeOutputsComboBoxLabel->SetText(GetNoOutputText())
```

<a id="sym-132837"></a>

## SSelectionViewWidget::SetStatusText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 443 · function

```
void SSelectionViewWidget::SetStatusText()
```

AST · строки 443–454

```
445 Если (!NodeName.IsEmpty())
447   Объявляет — FString Str = FString::Printf(TEXT("Selected %d of %d"), SelectionTable->GetNumSelectedItems(), SelectionTable->GetNumItems());
448   Вызывает StatusTextBlock->SetText(FText::FromString(Str))
450 Иначе
452   Вызывает StatusTextBlock->SetText(FText::FromString(" "))
```

<a id="sym-132838"></a>

## SSelectionViewWidget::GetNoOutputText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.cpp, строка 456 · function

```
FText SSelectionViewWidget::GetNoOutputText()
```

AST · строки 456–459

```
458 Возвращает LOCTEXT("NoOutput", "No Output(s)")
```

<a id="sym-132839"></a>

## SSelectionViewRow::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 58 · function

```
SSelectionViewRow::SLATE_BEGIN_ARGS(SSelectionViewRow)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-132840"></a>

## SSelectionViewRow::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 60 · prototype

```
SSelectionViewRow::SLATE_ARGUMENT(TSharedPtr<const FSelectionViewHeader>,Header)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-132841"></a>

## SSelectionViewRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 66 · prototype

```
TSharedRef<SWidget> SSelectionViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132818)

<a id="sym-132842"></a>

## SSelectionView::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 79 · function

```
SSelectionView::SLATE_BEGIN_ARGS(SSelectionView)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-132843"></a>

## SSelectionView::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 80 · prototype

```
SSelectionView::SLATE_ARGUMENT(FName,SelectedOutput)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-132844"></a>

## SSelectionView::GetSelectionInfoMap

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 85 · function

```
TMap<FString,SSelectionInfo> & SSelectionView::GetSelectionInfoMap()
```

Границы Ctags · строки 85–85

```
85 Возвращает SelectionInfoMap
```

<a id="sym-132845"></a>

## SSelectionView::GetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 87 · prototype

```
const FName & SSelectionView::GetSelectedOutput() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132822)

<a id="sym-132846"></a>

## SSelectionView::SetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 88 · prototype

```
void SSelectionView::SetSelectedOutput(const FName & InSelectedOutput)
```

[Разбор связанной реализации](symbols-0133.md#sym-132821)

<a id="sym-132847"></a>

## SSelectionView::GetNumItems

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 90 · function

```
int32 SSelectionView::GetNumItems() const
```

AST · строки 90–90

```
90 Возвращает NumItems
```

<a id="sym-132848"></a>

## SSelectionView::GetNumSelectedItems

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 91 · function

```
int32 SSelectionView::GetNumSelectedItems() const
```

AST · строки 91–91

```
91 Возвращает NumSelectedItems
```

<a id="sym-132849"></a>

## SSelectionView::GenerateRow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 93 · prototype

```
TSharedRef<ITableRow> SSelectionView::GenerateRow(TSharedPtr<const FSelectionViewItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0133.md#sym-132825)

<a id="sym-132850"></a>

## SSelectionView::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 106 · prototype

```
void SSelectionView::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0133.md#sym-132823)

<a id="sym-132851"></a>

## SSelectionView::RepopulateListView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 107 · prototype

```
void SSelectionView::RepopulateListView()
```

[Разбор связанной реализации](symbols-0133.md#sym-132824)

<a id="sym-132852"></a>

## SSelectionViewWidget::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 116 · function

```
SSelectionViewWidget::SLATE_BEGIN_ARGS(SSelectionViewWidget)
```

AST · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-132853"></a>

## SSelectionViewWidget::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 118 · prototype

```
SSelectionViewWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-132854"></a>

## SSelectionViewWidget::SetData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 128 · prototype

```
void SSelectionViewWidget::SetData(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132835)

<a id="sym-132855"></a>

## SSelectionViewWidget::RefreshWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 129 · prototype

```
void SSelectionViewWidget::RefreshWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132836)

<a id="sym-132856"></a>

## SSelectionViewWidget::GetSelectionTable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 130 · function

```
TSharedPtr<SSelectionView> SSelectionViewWidget::GetSelectionTable()
```

AST · строки 130–130

```
130 Возвращает SelectionTable
```

<a id="sym-132857"></a>

## SSelectionViewWidget::SetStatusText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 131 · prototype

```
void SSelectionViewWidget::SetStatusText()
```

[Разбор связанной реализации](symbols-0133.md#sym-132837)

<a id="sym-132858"></a>

## SSelectionViewWidget::NodeOutputsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 134 · prototype

```
void SSelectionViewWidget::NodeOutputsComboBoxSelectionChanged(FName InSelectedOutput,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132826)

Комментарий исходника

```
UI callbacks
```

<a id="sym-132859"></a>

## SSelectionViewWidget::GetNoOutputText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 135 · prototype

```
FText SSelectionViewWidget::GetNoOutputText()
```

[Разбор связанной реализации](symbols-0133.md#sym-132838)

<a id="sym-132860"></a>

## SSelectionViewWidget::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 138 · prototype

```
SSelectionViewWidget::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinnedDownChanged,const bool)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinnedDownChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-132861"></a>

## SSelectionViewWidget::GetOnPinnedDownChangedDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 139 · function

```
FOnPinnedDownChanged & SSelectionViewWidget::GetOnPinnedDownChangedDelegate()
```

Границы Ctags · строки 139–139

```
139 Возвращает OnPinnedDownChangedDelegate
```

<a id="sym-132862"></a>

## SSelectionViewWidget::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 142 · prototype

```
SSelectionViewWidget::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRefreshLockedChanged,const bool)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefreshLockedChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-132863"></a>

## SSelectionViewWidget::GetOnRefreshLockedChangedDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 143 · function

```
FOnRefreshLockedChanged & SSelectionViewWidget::GetOnRefreshLockedChangedDelegate()
```

Границы Ctags · строки 143–143

```
143 Возвращает OnRefreshLockedChangedDelegate
```

<a id="sym-132864"></a>

## SSelectionViewWidget::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 145 · prototype

```
const FSlateBrush * SSelectionViewWidget::GetPinButtonImage() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132827)

<a id="sym-132865"></a>

## SSelectionViewWidget::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/SelectionViewWidget.h, строка 146 · prototype

```
const FSlateBrush * SSelectionViewWidget::GetLockButtonImage() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132828)

<a id="sym-132866"></a>

## UE::Dataflow::FDynamicMeshMapping::Init

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.cpp, строка 10 · function

```
void UE::Dataflow::FDynamicMeshMapping::Init(const UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 10–65

```
12 Вызывает Reset()
14 Объявляет — const int32 MeshMaxVertexID = Mesh.MaxVertexID();
15 Если (MeshMaxVertexID <= 0)
17   Завершает вызов без значения
20 Объявляет — using namespace UE::Geometry;
21 Объявляет — const FNonManifoldMappingSupport NonManifoldMapping(Mesh);
23 Записывает в bHasNonManifoldMapping значение NonManifoldMapping.IsNonManifoldVertexInSource()
24 Если (bHasNonManifoldMapping)
26   Объявляет — int32 MinSourceVertID = TNumericLimits<int32>::Max();
27   Объявляет — int32 MaxSourceVertID = 0;
28   Вызывает DynamicMeshToSource.SetNumUninitialized(MeshMaxVertexID)
29   Цикл — for (int32 DynamicMeshVertID = 0; DynamicMeshVertID < MeshMaxVertexID; ++DynamicMeshVertID)
31     Если (Mesh.IsVertex(DynamicMeshVertID))
33       Объявляет — const int32 SourceVertID = NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVertID);
34       Записывает в MinSourceVertID значение FMath::Min(MinSourceVertID, SourceVertID)
35       Записывает в MaxSourceVertID значение FMath::Max(MaxSourceVertID, SourceVertID)
36       Записывает в DynamicMeshToSource[DynamicMeshVertID] значение SourceVertID
38     Иначе
40       Записывает в DynamicMeshToSource[DynamicMeshVertID] значение INDEX_NONE
44   Если (MaxSourceVertID >= MinSourceVertID)
47     Объявляет — const int32 NumSourceVerts = MaxSourceVertID - MinSourceVertID + 1;
49     Записывает в SourceVertexIDOffset значение MinSourceVertID
50     Вызывает SourceToDynamicMesh.SetNum(NumSourceVerts)
51     Цикл — for (int32 DynamicMeshVertID = 0; DynamicMeshVertID < MeshMaxVertexID; ++DynamicMeshVertID)
53       Объявляет — const int32 SourceVertID = DynamicMeshToSource[DynamicMeshVertID];
54       Если (SourceVertID != INDEX_NONE)
56         Объявляет — const int32 LocalSourceVertID = (SourceVertID - SourceVertexIDOffset);
57         Если (SourceToDynamicMesh.IsValidIndex(LocalSourceVertID))
59           Вызывает SourceToDynamicMesh[SourceVertID - SourceVertexIDOffset].Add(DynamicMeshVertID)
```

<a id="sym-132867"></a>

## UE::Dataflow::FDynamicMeshMapping::Reset

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.cpp, строка 67 · function

```
void UE::Dataflow::FDynamicMeshMapping::Reset()
```

AST · строки 67–73

```
69 Записывает в bHasNonManifoldMapping значение false
70 Вызывает DynamicMeshToSource.Reset()
71 Вызывает SourceToDynamicMesh.Reset()
72 Записывает в SourceVertexIDOffset значение 0
```

<a id="sym-132868"></a>

## UE::Dataflow::FDynamicMeshMapping::RemapVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.cpp, строка 75 · function

```
void UE::Dataflow::FDynamicMeshMapping::RemapVertices(const TSet<int32> & InVertices,TSet<int32> & OutVertices,ERemapDirection Direction) const
```

AST · строки 75–110

```
77 Вызывает OutVertices.Reset()
78 Если (!bHasNonManifoldMapping)
81   Вызывает OutVertices.Append(InVertices)
82   Завершает вызов без значения
84 Если (Direction == ERemapDirection::DynamicMeshToSource)
86   Вызывает OutVertices.Reserve(InVertices.Num())
87   Перебор — for (const int32 DynamicMeshVertID : InVertices)
89     Если (DynamicMeshToSource.IsValidIndex(DynamicMeshVertID))
91       Если (ensure(DynamicMeshToSource[DynamicMeshVertID] != INDEX_NONE))
93         Вызывает OutVertices.Add(DynamicMeshToSource[DynamicMeshVertID])
98 Иначе
98   Если (Direction == ERemapDirection::SourceToDynamicMesh)
100     Вызывает OutVertices.Reserve(InVertices.Num())
101     Перебор — for (const int32 SourceVertID : InVertices)
103       Объявляет — const int32 Index = (SourceVertID - SourceVertexIDOffset);
104       Если (SourceToDynamicMesh.IsValidIndex(Index))
106         Вызывает OutVertices.Append(SourceToDynamicMesh[Index])
```

<a id="sym-132869"></a>

## UE::Dataflow::FDynamicMeshMapping::Init

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.h, строка 27 · prototype

```
void UE::Dataflow::FDynamicMeshMapping::Init(const UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0133.md#sym-132866)

<a id="sym-132870"></a>

## UE::Dataflow::FDynamicMeshMapping::Reset

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.h, строка 28 · prototype

```
void UE::Dataflow::FDynamicMeshMapping::Reset()
```

[Разбор связанной реализации](symbols-0133.md#sym-132867)

<a id="sym-132871"></a>

## UE::Dataflow::FDynamicMeshMapping::GetMappedSourceVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.h, строка 30 · function

```
const TArray<int32> & UE::Dataflow::FDynamicMeshMapping::GetMappedSourceVertices() const
```

Границы Ctags · строки 30–30

```
30 Возвращает DynamicMeshToSource
```

<a id="sym-132872"></a>

## UE::Dataflow::FDynamicMeshMapping::RemapVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowDynamicMeshMapping.h, строка 32 · prototype

```
void UE::Dataflow::FDynamicMeshMapping::RemapVertices(const TSet<int32> & InVertices,TSet<int32> & OutVertices,ERemapDirection Direction) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132868)

<a id="sym-132873"></a>

## UDataflowBoneManipulator::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 14 · function

```
void UDataflowBoneManipulator::Setup(UInteractiveToolManager * ToolManager,const FReferenceSkeleton & RefSkeleton)
```

AST · строки 14–47

```
16 Вызывает ensure(ToolManager)
17 Если (!ToolManager)
19   Завершает вызов без значения
22 Объявляет — UInteractiveGizmoManager* const GizmoManager = ToolManager->GetPairedGizmoManager();
23 Вызывает ensure(GizmoManager)
24 Если (!GizmoManager)
26   Завершает вызов без значения
29 Записывает в RefSkeletonPoser значение NewObject<URefSkeletonPoser>()
30 Вызывает RefSkeletonPoser->SetRefSkeleton(RefSkeleton)
33 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
34 Вызывает TransformProxy->SetTransform(FTransform::Identity)
35 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UDataflowBoneManipulator::OnStartTransformEdit)
36 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UDataflowBoneManipulator::OnTransformUpdated)
37 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UDataflowBoneManipulator::OnEndTransformEdit)
41 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::FreeRotate | ETransformGizmoSubElements::RotateAllAxes, this)
42 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, ToolManager)
43 Вызывает TransformGizmo->SetVisibility(false)
44 Записывает в TransformGizmo->bUseContextCoordinateSystem значение false
45 Записывает в TransformGizmo->bUseContextGizmoMode значение false
46 Записывает в TransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
```

<a id="sym-132874"></a>

## UDataflowBoneManipulator::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 49 · function

```
void UDataflowBoneManipulator::Shutdown(UInteractiveToolManager * ToolManager)
```

AST · строки 49–63

```
51 Если (TransformProxy)
53   Вызывает TransformProxy->OnBeginTransformEdit.RemoveAll(this)
54   Вызывает TransformProxy->OnTransformChanged.RemoveAll(this)
55   Вызывает TransformProxy->OnEndTransformEdit.RemoveAll(this)
58 Если (ensure(ToolManager))
60   Вызывает ToolManager->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
62 Записывает в TransformGizmo значение nullptr
```

<a id="sym-132875"></a>

## UDataflowBoneManipulator::SetEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 65 · function

```
void UDataflowBoneManipulator::SetEnabled(bool bInEnabled)
```

AST · строки 65–75

```
67 Если (bEnabled == bInEnabled)
69   Завершает вызов без значения
71 Записывает в bEnabled значение bInEnabled
74 Вызывает SetSelectedBoneByIndex(BoneIndex)
```

<a id="sym-132876"></a>

## UDataflowBoneManipulator::SetSelectedBoneByName

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 77 · function

```
void UDataflowBoneManipulator::SetSelectedBoneByName(FName BoneName)
```

AST · строки 77–85

```
79 Если (RefSkeletonPoser)
81   Объявляет — const FReferenceSkeleton& RefSkeleton = RefSkeletonPoser->GetRefSkeleton();
82   Записывает в BoneIndex значение RefSkeleton.FindBoneIndex(BoneName)
83   Вызывает SetSelectedBoneByIndex(BoneIndex)
```

<a id="sym-132877"></a>

## UDataflowBoneManipulator::SetSelectedBoneByIndex

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 87 · function

```
void UDataflowBoneManipulator::SetSelectedBoneByIndex(int32 InBoneIndex)
```

AST · строки 87–105

```
89 Если (RefSkeletonPoser)
91   Объявляет — const FReferenceSkeleton& RefSkeleton = RefSkeletonPoser->GetRefSkeleton();
92   Записывает в BoneIndex значение RefSkeleton.IsValidIndex(InBoneIndex) ? InBoneIndex : INDEX_NONE
94   Если (TransformGizmo && TransformProxy)
96     Объявляет — const bool bValidBone = (BoneIndex != INDEX_NONE);
97     Вызывает TransformGizmo->SetVisibility(bValidBone && bEnabled)
98     Если (bValidBone)
100       Объявляет — const FTransform& BoneTransform = RefSkeletonPoser->GetComponentSpaceTransform(BoneIndex);
101       Вызывает TransformGizmo->ReinitializeGizmoTransform(BoneTransform, /*bKeepGizmoUnscaled*/true)
```

<a id="sym-132878"></a>

## UDataflowBoneManipulator::OnStartTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 107 · function

```
void UDataflowBoneManipulator::OnStartTransformEdit(UTransformProxy *)
```

AST · строки 107–114

```
109 Если (RefSkeletonPoser && BoneIndex != INDEX_NONE)
111   Записывает в StartTransform значение RefSkeletonPoser->GetComponentSpaceTransform(BoneIndex)
112   Вызывает RefSkeletonPoser->BeginPoseChange()
```

<a id="sym-132879"></a>

## UDataflowBoneManipulator::OnTransformUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 116 · function

```
void UDataflowBoneManipulator::OnTransformUpdated(UTransformProxy *,FTransform NewTransform)
```

AST · строки 116–134

```
118 Если (BoneIndex != INDEX_NONE)
120   Если (RefSkeletonPoser && RefSkeletonPoser->IsRecordingPoseChange())
122     Вызывает RefSkeletonPoser->ModifyBoneAdditiveTransform(BoneIndex, [this, &NewTransform](FTransform& InTransform) { InTransform = NewTransform.GetRelativeTransform(StartTransform); })
128     Если (OnReferenceSkeletonUpdated.IsBound())
130       Вызывает OnReferenceSkeletonUpdated.Broadcast(*this)
```

<a id="sym-132880"></a>

## UDataflowBoneManipulator::OnTransformUpdated::__anonaad14bdc0102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 124 · function

```
UDataflowBoneManipulator::OnTransformUpdated::__anonaad14bdc0102(FTransform& InTransform)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [this, &NewTransform]
125 Записывает в InTransform значение NewTransform.GetRelativeTransform(StartTransform)
```

<a id="sym-132881"></a>

## UDataflowBoneManipulator::OnEndTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.cpp, строка 136 · function

```
void UDataflowBoneManipulator::OnEndTransformEdit(UTransformProxy *)
```

AST · строки 136–142

```
138 Если (RefSkeletonPoser && RefSkeletonPoser->IsRecordingPoseChange())
140   Вызывает RefSkeletonPoser->EndPoseChange()
```

<a id="sym-132882"></a>

## UDataflowBoneManipulator::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 24 · prototype

```
void UDataflowBoneManipulator::Setup(UInteractiveToolManager * ToolManager,const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-0133.md#sym-132873)

<a id="sym-132883"></a>

## UDataflowBoneManipulator::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 25 · prototype

```
void UDataflowBoneManipulator::Shutdown(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0133.md#sym-132874)

<a id="sym-132884"></a>

## UDataflowBoneManipulator::SetSelectedBoneByName

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 27 · prototype

```
void UDataflowBoneManipulator::SetSelectedBoneByName(FName BoneName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132876)

<a id="sym-132885"></a>

## UDataflowBoneManipulator::SetSelectedBoneByIndex

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 28 · prototype

```
void UDataflowBoneManipulator::SetSelectedBoneByIndex(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0133.md#sym-132877)

<a id="sym-132886"></a>

## UDataflowBoneManipulator::GetRefSkeletonPoser

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 30 · function

```
URefSkeletonPoser * UDataflowBoneManipulator::GetRefSkeletonPoser() const
```

AST · строки 30–30

```
30 Возвращает RefSkeletonPoser
```

<a id="sym-132887"></a>

## UDataflowBoneManipulator::SetEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 32 · prototype

```
void UDataflowBoneManipulator::SetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0133.md#sym-132875)

<a id="sym-132888"></a>

## UDataflowBoneManipulator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 34 · prototype

```
UDataflowBoneManipulator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReferenceSkeletonUpdated,UDataflowBoneManipulator &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReferenceSkeletonUpdated,UDataflowBoneManipulator &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-132889"></a>

## UDataflowBoneManipulator::OnStartTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 38 · prototype

```
void UDataflowBoneManipulator::OnStartTransformEdit(UTransformProxy *)
```

[Разбор связанной реализации](symbols-0133.md#sym-132878)

<a id="sym-132890"></a>

## UDataflowBoneManipulator::OnTransformUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 39 · prototype

```
void UDataflowBoneManipulator::OnTransformUpdated(UTransformProxy *,FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0133.md#sym-132879)

<a id="sym-132891"></a>

## UDataflowBoneManipulator::OnEndTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorBoneManipulator.h, строка 40 · prototype

```
void UDataflowBoneManipulator::OnEndTransformEdit(UTransformProxy *)
```

[Разбор связанной реализации](symbols-0133.md#sym-132881)

<a id="sym-132892"></a>

## UE::Dataflow::Private::BuildDynamicMeshes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 44 · function

```
void UE::Dataflow::Private::BuildDynamicMeshes(const FDataflowNode * DataflowNode,UE::Dataflow::FContext & Context,TArray<Geometry::FDynamicMesh3> & DynamicMeshes)
```

AST · строки 44–70

```
46 Объявляет — const TArray<UE::Dataflow::FRenderingParameter> RenderParameters = DataflowNode->GetRenderParameters();
47 Если (RenderParameters.Num() == 1)
49   Объявляет — TSharedPtr<FManagedArrayCollection> RenderCollection(new FManagedArrayCollection);
50   Объявляет — GeometryCollection::Facades::FRenderingFacade RenderingFacade(*RenderCollection);
51   Вызывает RenderingFacade.DefineSchema()
53   Если (const IDataflowConstructionViewMode* ViewMode = UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewMode(RenderParameters.Last().ViewMode))
56     Объявляет — FGraphRenderingState RenderingState(FGuid::NewGuid(), DataflowNode, RenderParameters.Last(), Context, *ViewMode, false);
57     Вызывает Dataflow::FRenderingFactory::GetInstance()->RenderNodeOutput(RenderingFacade, RenderingState)
59     Объявляет — const int32 NumGeometry = RenderingFacade.NumGeometry();
60     Цикл — for (int32 MeshIndex = 0; MeshIndex < NumGeometry; ++MeshIndex)
62       Объявляет — UE::Geometry::FDynamicMesh3& DynamicMesh = DynamicMeshes.AddDefaulted_GetRef();
63       Вызывает UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(RenderingFacade, MeshIndex, DynamicMesh, false)
65       Вызывает DynamicMesh.Attributes()->AttachSkinWeightsAttribute(FName("Default"), new UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute(&DynamicMesh))
```

<a id="sym-132893"></a>

## UE::Dataflow::Private::AccumulateSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 72 · function

```
void UE::Dataflow::Private::AccumulateSkinWeights(const float InterpolationWeight,const TArray<int32> & BoneIndices,const TArray<float> & BoneWeights,TMap<int32,float> & SkinWeights,float & TotalWeight)
```

AST · строки 72–89

```
75 Цикл — for (int32 WeightIndex = 0, NumWeights = BoneIndices.Num(); WeightIndex < NumWeights; ++WeightIndex)
77   Объявляет — const float InterpolatedWeight = InterpolationWeight * BoneWeights[WeightIndex];
79   Если (float* WeightValue = SkinWeights.Find(BoneIndices[WeightIndex]))
81     Обновляет *WeightValue операцией += с InterpolatedWeight
83   Иначе
85     Вызывает SkinWeights.Add(BoneIndices[WeightIndex], InterpolatedWeight)
87   Обновляет TotalWeight операцией += с InterpolatedWeight
```

<a id="sym-132894"></a>

## UE::Dataflow::Private::ReportSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 91 · function

```
void UE::Dataflow::Private::ReportSkinWeights(TArray<int32> & BoneIndices,TArray<float> & BoneWeights,const TMap<int32,float> & SkinWeights,const float TotalWeight)
```

AST · строки 91–104

```
93 Если (TotalWeight > 0.0)
95   Вызывает BoneIndices.Reset()
96   Вызывает BoneWeights.Reset()
98   Перебор — for (const TPair<int32, float>& BoneWeight : SkinWeights)
100     Вызывает BoneIndices.Add(BoneWeight.Key)
101     Вызывает BoneWeights.Add(BoneWeight.Value / TotalWeight)
```

<a id="sym-132895"></a>

## UE::Dataflow::Private::FAveragedBoneWeight::FAveragedBoneWeight

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 109 · function

```
UE::Dataflow::Private::FAveragedBoneWeight::FAveragedBoneWeight(const float InWeightValue,const int32 InNumVertices)
```

AST · строки 109–111

```
109 Инициализирует — : WeightValue(InWeightValue), NumVertices(InNumVertices)
111 Пустое тело функции.
```

<a id="sym-132896"></a>

## UE::Dataflow::Private::AverageSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 117 · function

```
bool UE::Dataflow::Private::AverageSkinWeights(const TSet<int32> & NeighborVertices,const int32 VertexOffset,const TArray<TArray<int32>> & FinalIndices,const TArray<TArray<float>> & FinalWeights,TMap<int32,FAveragedBoneWeight> & NeighborWeights)
```

AST · строки 117–156

```
119 Перебор — for (const int32 NeighborVertex : NeighborVertices)
121   Объявляет — const int32 GlobalNeighbor = VertexOffset + NeighborVertex;
122   Вызывает check(FinalIndices[GlobalNeighbor].Num() == FinalWeights[GlobalNeighbor].Num())
123   Цикл — for (int32 WeightIndex = 0, NumWeights = FinalIndices[GlobalNeighbor].Num(); WeightIndex < NumWeights; ++WeightIndex)
125     Если (FinalWeights[GlobalNeighbor][WeightIndex] > 0.0f && FinalWeights[GlobalNeighbor][WeightIndex] <= 1.0f)
127       Если (FAveragedBoneWeight* WeightValue = NeighborWeights.Find(FinalIndices[GlobalNeighbor][WeightIndex]))
129         Обновляет WeightValue->WeightValue операцией += с FinalWeights[GlobalNeighbor][WeightIndex]
130         Обновляет WeightValue->NumVertices операцией += с 1
132       Иначе
134         Вызывает NeighborWeights.Add(FinalIndices[GlobalNeighbor][WeightIndex], {FinalWeights[GlobalNeighbor][WeightIndex], 1})
140 Объявляет — float TotalWeight = 0.0;
141 Перебор — for (TPair<int32, FAveragedBoneWeight>& NeighborWeight : NeighborWeights)
144   Обновляет NeighborWeight.Value.WeightValue операцией /= с NeighborWeight.Value.NumVertices
145   Обновляет TotalWeight операцией += с NeighborWeight.Value.WeightValue
147 Если (!FMath::IsNearlyZero(TotalWeight))
149   Перебор — for (TPair<int32, FAveragedBoneWeight>& NeighborWeight : NeighborWeights)
151     Обновляет NeighborWeight.Value.WeightValue операцией /= с TotalWeight
153   Возвращает true
155 Возвращает false
```

<a id="sym-132897"></a>

## UE::Dataflow::Private::RestrictSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 158 · function

```
void UE::Dataflow::Private::RestrictSkinWeights(const int32 ClampingNumber,TArray<int32> & FinalIndices,TArray<float> & FinalWeights)
```

AST · строки 158–192

```
160 Если (FinalIndices.Num() > ClampingNumber)
162   Объявляет — TArray<TPair<int32, float>> SortedWeights;
163   Вызывает SortedWeights.Reserve(FinalWeights.Num())
164   Цикл — for (int32 WeightIndex = 0, NumWeights = FinalWeights.Num(); WeightIndex < NumWeights; ++WeightIndex)
166     Вызывает SortedWeights.Add({ FinalIndices[WeightIndex], FinalWeights[WeightIndex] })
169   Вызывает Algo::Sort(SortedWeights, [](const TPair<int32, float>& A, const TPair<int32, float>& B) { return A.Value > B.Value; })
174   Вызывает FinalIndices.Reset()
175   Вызывает FinalWeights.Reset()
177   Объявляет — float TotalWeight = 0.0f;
178   Цикл — for (int32 WeightIndex = 0; WeightIndex < ClampingNumber; ++WeightIndex)
180     Вызывает FinalIndices.Add(SortedWeights[WeightIndex].Key)
181     Вызывает FinalWeights.Add(SortedWeights[WeightIndex].Value)
182     Обновляет TotalWeight операцией += с SortedWeights[WeightIndex].Value
184   Если (TotalWeight != 0.0f)
186     Цикл — for (int32 WeightIndex = 0; WeightIndex < ClampingNumber; ++WeightIndex)
188       Обновляет FinalWeights[WeightIndex] операцией /= с TotalWeight
```

<a id="sym-132898"></a>

## UE::Dataflow::Private::RestrictSkinWeights::__anon9e816e740102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 170 · function

```
UE::Dataflow::Private::RestrictSkinWeights::__anon9e816e740102(const TPair<int32, float>& A, const TPair<int32, float>& B)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — []
171 Возвращает A.Value > B.Value
```

<a id="sym-132899"></a>

## UE::Dataflow::Private::BuildCollocatedVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 195 · function

```
void UE::Dataflow::Private::BuildCollocatedVertices(const Geometry::FDynamicMesh3 & DynamicMesh,TArray<TArray<int32>> & CollocatedVertices)
```

AST · строки 195–237

```
197 Вызывает CollocatedVertices.Reset()
199 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
201 Объявляет — TArray<TPair<int32, FVector3d>> BorderVertices;
202 Вызывает BorderVertices.Reserve(NumVertices)
205 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
207   Если (DynamicMesh.IsBoundaryVertex(VertexIndex))
209     Вызывает BorderVertices.Add({VertexIndex, DynamicMesh.GetVertex(VertexIndex) })
213 Вызывает Algo::Sort(BorderVertices, [](const TPair<int32, FVector3d>& A, const TPair<int32, FVector3d>& B) { return (A.Value.X != B.Value.X) ? A.Value.X < B.Value.X : (A.Value.Y != B.Value.Y) ? A.Value.Y < B.Value.Y : A.Value.Z < B.Value.Z; })
217 Объявляет — const int32 NumBorders = BorderVertices.Num();
219 Если (NumBorders > 0)
221   Вызывает CollocatedVertices.Reserve(NumBorders)
224   Вызывает CollocatedVertices.AddDefaulted_GetRef().Add(BorderVertices[0].Key)
225   Цикл — for (int32 BorderIndex = 1; BorderIndex < NumBorders; ++BorderIndex)
227     Если ((BorderVertices[BorderIndex].Value - BorderVertices[BorderIndex -1].Value).SquaredLength() < UE_SMALL_NUMBER)
229       Вызывает CollocatedVertices.Last().Add(BorderVertices[BorderIndex].Key)
231     Иначе
233       Вызывает CollocatedVertices.AddDefaulted_GetRef().Add(BorderVertices[BorderIndex].Key)
```

<a id="sym-132900"></a>

## UE::Dataflow::Private::BuildCollocatedVertices::__anon9e816e740202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 214 · function

```
UE::Dataflow::Private::BuildCollocatedVertices::__anon9e816e740202(const TPair<int32, FVector3d>& A, const TPair<int32, FVector3d>& B)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — []
215 Возвращает (A.Value.X != B.Value.X) ? A.Value.X < B.Value.X : (A.Value.Y != B.Value.Y) ? A.Value.Y < B.Value.Y : A.Value.Z < B.Value.Z
```

<a id="sym-132901"></a>

## UE::Dataflow::Private::MergeSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 240 · function

```
void UE::Dataflow::Private::MergeSkinWeights(const Geometry::FDynamicMesh3 & DynamicMesh,const TArray<TArray<int32>> & CollocatedVertices,const int32 VertexOffset,const TArray<float> & SelectionMap,TArray<TArray<int32>> & FinalIndices,TArray<TArray<float>> & FinalWeights)
```

AST · строки 240–278

```
242 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
243 Если (SelectionMap.Num() <= NumVertices + VertexOffset)
246   Цикл — for (int32 CollocatedIndex = 0; CollocatedIndex < CollocatedVertices.Num(); ++CollocatedIndex)
248     Объявляет — bool bIsSelected = false;
249     Перебор — for (const int32 VertexIndex : CollocatedVertices[CollocatedIndex])
251       Если (SelectionMap[VertexIndex + VertexOffset] > 0.0f)
253         Записывает в bIsSelected значение true
256     Если (bIsSelected)
258       Объявляет — TMap<int32, float> SkinWeights;
259       Объявляет — float TotalWeight = 0.0;
262       Перебор — for (const int32 VertexIndex : CollocatedVertices[CollocatedIndex])
264         Вызывает AccumulateSkinWeights(1.0f, FinalIndices[VertexIndex + VertexOffset], FinalWeights[VertexIndex + VertexOffset], SkinWeights, TotalWeight)
268       Если (TotalWeight > 0.0)
270         Перебор — for (const int32 VertexIndex : CollocatedVertices[CollocatedIndex])
272           Вызывает ReportSkinWeights(FinalIndices[VertexIndex + VertexOffset], FinalWeights[VertexIndex + VertexOffset], SkinWeights, TotalWeight)
```

<a id="sym-132902"></a>

## UE::Dataflow::Private::PruneSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 280 · function

```
void UE::Dataflow::Private::PruneSkinWeights(const float PruningThreshold,const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 280–311

```
282 Объявляет — const int32 NumVertices = Params.Final.Indices.Num();
283 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
285   Если (Params.SelectionMap[VertexIndex] > 0)
287     Объявляет — float TotalWeight = 0.0f;
288     Цикл — for (int32 WeightIndex = 0, NumWeights = Params.Setup.Weights[VertexIndex].Num(); WeightIndex < NumWeights; ++WeightIndex)
290       Если (Params.Setup.Weights[VertexIndex][WeightIndex] >= PruningThreshold)
292         Вызывает Params.Final.Indices[VertexIndex].Add(Params.Setup.Indices[VertexIndex][WeightIndex])
293         Вызывает Params.Final.Weights[VertexIndex].Add(Params.Setup.Weights[VertexIndex][WeightIndex])
294         Обновляет TotalWeight операцией += с Params.Setup.Weights[VertexIndex][WeightIndex]
297     Если (TotalWeight != 0.0f)
299       Цикл — for (int32 WeightIndex = 0, NumWeights = Params.Final.Weights[VertexIndex].Num(); WeightIndex < NumWeights; ++WeightIndex)
301         Обновляет Params.Final.Weights[VertexIndex][WeightIndex] операцией /= с TotalWeight
305   Иначе
307     Записывает в Params.Final.Indices[VertexIndex] значение Params.Setup.Indices[VertexIndex]
308     Записывает в Params.Final.Weights[VertexIndex] значение Params.Setup.Weights[VertexIndex]
```

<a id="sym-132903"></a>

## UE::Dataflow::Private::NormalizeSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 313 · function

```
void UE::Dataflow::Private::NormalizeSkinWeights(const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 313–341

```
315 Объявляет — const int32 NumVertices = Params.Final.Indices.Num();
316 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
318   Если (Params.SelectionMap[VertexIndex] > 0)
320     Объявляет — float TotalWeight = 0.0f;
321     Цикл — for (int32 WeightIndex = 0, NumWeights = Params.Setup.Weights[VertexIndex].Num(); WeightIndex < NumWeights; ++WeightIndex)
323       Вызывает Params.Final.Indices[VertexIndex].Add(Params.Setup.Indices[VertexIndex][WeightIndex])
324       Вызывает Params.Final.Weights[VertexIndex].Add(Params.Setup.Weights[VertexIndex][WeightIndex])
325       Обновляет TotalWeight операцией += с Params.Setup.Weights[VertexIndex][WeightIndex]
327     Если (TotalWeight != 0.0f)
329       Цикл — for(int32 WeightIndex = 0, NumWeights = Params.Final.Weights[VertexIndex].Num(); WeightIndex < NumWeights; ++WeightIndex)
331         Обновляет Params.Final.Weights[VertexIndex][WeightIndex] операцией /= с TotalWeight
335   Иначе
337     Записывает в Params.Final.Indices[VertexIndex] значение Params.Setup.Indices[VertexIndex]
338     Записывает в Params.Final.Weights[VertexIndex] значение Params.Setup.Weights[VertexIndex]
```

<a id="sym-132904"></a>

## UE::Dataflow::Private::ClampSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 343 · function

```
void UE::Dataflow::Private::ClampSkinWeights(const int32 ClampingNumber,const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 343–356

```
345 Объявляет — const int32 NumVertices = Params.Final.Indices.Num();
346 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
348   Записывает в Params.Final.Indices[VertexIndex] значение Params.Setup.Indices[VertexIndex]
349   Записывает в Params.Final.Weights[VertexIndex] значение Params.Setup.Weights[VertexIndex]
351   Если ((Params.SelectionMap[VertexIndex] > 0) && (Params.Setup.Weights[VertexIndex].Num() > ClampingNumber))
353     Вызывает RestrictSkinWeights(ClampingNumber, Params.Final.Indices[VertexIndex], Params.Final.Weights[VertexIndex])
```

<a id="sym-132905"></a>

## UE::Dataflow::Private::SmoothVertexWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 358 · function

```
void UE::Dataflow::Private::SmoothVertexWeights(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const TArray<int32> & CollocatedVertices,const int32 VertexOffset,const float SmoothingFactor,const SkinWeightOperations::FWeightsAndIndicesRef & Final,TConstArrayView<float> PerVertexSmoothFactors)
```

AST · строки 358–421

```
368 Объявляет — TSet<int32> NeighborVertices;
369 Перебор — for(const int32 CollocatedVertex : CollocatedVertices)
371   Вызывает NeighborVertices.Add(CollocatedVertex)
372   Перебор — for (const int32 NeighborVertex : DynamicMesh.VtxVerticesItr(CollocatedVertex))
374     Вызывает NeighborVertices.Add(NeighborVertex)
378 Объявляет — TMap<int32, FAveragedBoneWeight> NeighborWeights;
379 Если (AverageSkinWeights(NeighborVertices, VertexOffset, Final.Indices, Final.Weights, NeighborWeights))
381   Перебор — for (const int32 CollocatedVertex : CollocatedVertices)
383     Объявляет — const int32 GlobalVertex = VertexOffset + CollocatedVertex;
385     Объявляет — TArray<int32> BoneIndices;
386     Объявляет — TArray<float> BoneWeights;
388     Объявляет — float TotalWeight = 0.0;
389     Перебор — for (const TPair<int32, FAveragedBoneWeight>& NeighborWeight : NeighborWeights)
391       Объявляет — const int32 BoneIndex = NeighborWeight.Key;
392       Объявляет — float SmoothWeight = NeighborWeight.Value.WeightValue;
393       Объявляет — float StoredWeight = 0.0f;
395       Цикл — for (int32 WeightIndex = 0, NumWeights = Final.Indices[GlobalVertex].Num(); WeightIndex < NumWeights; ++WeightIndex)
397         Если (BoneIndex == Final.Indices[GlobalVertex][WeightIndex])
399           Записывает в StoredWeight значение Final.Weights[GlobalVertex][WeightIndex]
400           Выходит из ближайшего цикла или switch — break;
403       Объявляет — const float PerVertexSmoothFactor = PerVertexSmoothFactors.IsValidIndex(GlobalVertex)? PerVertexSmoothFactors[GlobalVertex]: 1.0f;
404       Вызывает BoneWeights.Add(FMath::Lerp<float>(StoredWeight, SmoothWeight, SmoothingFactor * PerVertexSmoothFactor))
405       Вызывает BoneIndices.Add(BoneIndex)
407       Обновляет TotalWeight операцией += с BoneWeights.Last()
410     Если (!FMath::IsNearlyZero(TotalWeight))
412       Перебор — for (float& VertexWeight : BoneWeights)
414         Обновляет VertexWeight операцией /= с TotalWeight
416       Записывает в Final.Indices[GlobalVertex] значение BoneIndices
417       Записывает в Final.Weights[GlobalVertex] значение BoneWeights
```

<a id="sym-132906"></a>

## UE::Dataflow::Private::SmoothSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 424 · function

```
void UE::Dataflow::Private::SmoothSkinWeights(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const TArray<TArray<int32>> & CollocatedVertices,const int32 VertexOffset,const float SmoothStrength,const int32 NumIterations,const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 424–482

```
433 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
435 Объявляет — TArray<TArray<int32>> SelectedVertices;
436 Вызывает SelectedVertices.Reserve(NumVertices)
438 Перебор — for(const TArray<int32>& CollocatedVertex : CollocatedVertices)
440   Перебор — for (const int32 VertexIndex : CollocatedVertex)
442     Если (Params.SelectionMap[VertexIndex + VertexOffset] > 0.0f)
445       Вызывает SelectedVertices.Add(CollocatedVertex)
446       Выходит из ближайшего цикла или switch — break;
450 Объявляет — int32 NumCollocated = SelectedVertices.Num();
451 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
453   Объявляет — const int32 GlobalVertex = VertexOffset+VertexIndex;
454   Если (Params.SelectionMap[GlobalVertex] > 0.0f && !DynamicMesh.IsBoundaryVertex(VertexIndex))
456     Вызывает SelectedVertices.Add({VertexIndex})
459   Записывает в Params.Final.Indices[GlobalVertex] значение Params.Setup.Indices[GlobalVertex]
460   Записывает в Params.Final.Weights[GlobalVertex] значение Params.Setup.Weights[GlobalVertex]
463 Объявляет — static constexpr float PercentPerIteration = 0.95f;
464 Объявляет — const float SmoothingFactor = SmoothStrength * PercentPerIteration;
466 Объявляет — const TArray<float> NoPerVertexSmoothingFactors;
467 Объявляет — const TConstArrayView<float> PerVertexSmoothingFactors = Params.bUseSelectionAsPerVertexFactor ? Params.SelectionMap : NoPerVertexSmoothingFactors;
468 Цикл — for (int32 IterationIndex = 0; IterationIndex < NumIterations; ++IterationIndex)
470   Перебор — for (const TArray<int32>& SelectedVertex : SelectedVertices)
472     Вызывает SmoothVertexWeights(DynamicMesh, SelectedVertex, VertexOffset, SmoothingFactor, Params.Final, PerVertexSmoothingFactors)
475 Перебор — for (const TArray<int32>& SelectedVertex : SelectedVertices)
477   Перебор — for (const int32 VertexIndex : SelectedVertex)
479     Вызывает RestrictSkinWeights(MAX_TOTAL_INFLUENCES, Params.Final.Indices[VertexIndex], Params.Final.Weights[VertexIndex])
```

<a id="sym-132907"></a>

## UE::Dataflow::Private::RelaxSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 484 · function

```
void UE::Dataflow::Private::RelaxSkinWeights(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const int32 VertexOffset,const float SmoothStrength,const int32 NumIterations,const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 484–541

```
492 Если (UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = DynamicMesh.Attributes()->GetSkinWeightsAttribute(FName("Default")))
494   Вызывает SkinWeights->Initialize()
495   Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
496   Объявляет — TArray<int32> SelectedVertices;
498   Объявляет — TArray<UE::AnimationCore::FBoneWeight> BoneWeightsBuffer;
499   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
501     Объявляет — const int32 GlobalVertex = VertexOffset+VertexIndex;
502     Вызывает BoneWeightsBuffer.SetNumUninitialized(Params.Setup.Indices[GlobalVertex].Num())
504     Цикл — for(int32 BoneIndex = 0; BoneIndex < Params.Setup.Indices[GlobalVertex].Num(); ++BoneIndex)
506       Вызывает BoneWeightsBuffer[BoneIndex].SetBoneIndex(Params.Setup.Indices[GlobalVertex][BoneIndex])
507       Вызывает BoneWeightsBuffer[BoneIndex].SetWeight(Params.Setup.Weights[GlobalVertex][BoneIndex])
509     Вызывает SkinWeights->SetValue(VertexIndex, UE::AnimationCore::FBoneWeights::Create(BoneWeightsBuffer))
511     Если (Params.SelectionMap[GlobalVertex] > 0.0f)
513       Вызывает SelectedVertices.Add(VertexIndex)
515     Иначе
517       Записывает в Params.Final.Indices[GlobalVertex] значение Params.Setup.Indices[GlobalVertex]
518       Записывает в Params.Final.Weights[GlobalVertex] значение Params.Setup.Weights[GlobalVertex]
522   Объявляет — static constexpr float PercentPerIteration = 0.95f;
523   Объявляет — UE::Geometry::FSmoothDynamicMeshVertexSkinWeights SmoothBoneWeights(&DynamicMesh, FSkeletalMeshAttributes::DefaultSkinWeightProfileName);
524   Если (SmoothBoneWeights.Validate() == UE::Geometry::EOperationValidationResult::Ok)
526     Цикл — for (int32 IterationIndex = 0; IterationIndex < NumIterations; ++IterationIndex)
528       Перебор — for (const int32 SelectedVertex : SelectedVertices)
530         Вызывает SmoothBoneWeights.SmoothWeightsAtVertex(SelectedVertex, SmoothStrength * PercentPerIteration)
535   Перебор — for (const int32 SelectedVertex : SelectedVertices)
537     Объявляет — const int32 GlobalVertex = VertexOffset+SelectedVertex;
538     Вызывает SkinWeights->GetValue(SelectedVertex, Params.Final.Indices[GlobalVertex], Params.Final.Weights[GlobalVertex])
```

<a id="sym-132908"></a>

## UE::Dataflow::Private::HammerSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 543 · function

```
void UE::Dataflow::Private::HammerSkinWeights(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const int32 VertexOffset,const float SelectionThreshold,const SkinWeightOperations::FOperationParams & Params)
```

AST · строки 543–610

```
550 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
552 Объявляет — TSet<int32> NeighborVertices;
553 Объявляет — TArray<int32> SelectedVertices;
555 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
557   Объявляет — const int32 GlobalVertex = VertexOffset+VertexIndex;
558   Если (Params.SelectionMap[GlobalVertex] > SelectionThreshold)
560     Вызывает SelectedVertices.Add(VertexIndex)
561     Перебор — for (const int32 NeighborIndex : DynamicMesh.VtxVerticesItr(VertexIndex))
563       Если (Params.SelectionMap[VertexOffset+NeighborIndex] <= SelectionThreshold)
565         Вызывает NeighborVertices.Add(NeighborIndex)
569   Иначе
571     Записывает в Params.Final.Indices[GlobalVertex] значение Params.Setup.Indices[GlobalVertex]
572     Записывает в Params.Final.Weights[GlobalVertex] значение Params.Setup.Weights[GlobalVertex]
575 Объявляет — UE::Geometry::TMeshDijkstra<UE::Geometry::FDynamicMesh3> PathFinder(&DynamicMesh);
576 Объявляет — TArray<UE::Geometry::TMeshDijkstra<UE::Geometry::FDynamicMesh3>::FSeedPoint> SeedPoints;
577 Перебор — for (const int32 NeighborVertex : NeighborVertices)
579   Вызывает SeedPoints.Add({ NeighborVertex, NeighborVertex, 0 })
581 Вызывает PathFinder.ComputeToMaxDistance(SeedPoints, TNumericLimits<double>::Max())
584 Объявляет — TArray<int32> VertexPath;
585 Перебор — for (const int32 SelectedVertex : SelectedVertices)
588   Объявляет — const int32 ClosestVertex = PathFinder.FindPathToNearestSeed(SelectedVertex, VertexPath) ? VertexPath.Last() : SelectedVertex;
589   Объявляет — const int32 GlobalVertex = VertexOffset+SelectedVertex;
590   Объявляет — const int32 GlobalClosest = VertexOffset+ClosestVertex;
592   Объявляет — TMap<int32, float> SkinWeights;
593   Объявляет — float TotalWeight = 0.0;
595   Объявляет — const float InterpolationWeight = FMath::Clamp((Params.SelectionMap[GlobalVertex]-SelectionThreshold) / (1.0-SelectionThreshold), 0.0f, 1.0f);
597   Вызывает AccumulateSkinWeights(InterpolationWeight, Params.Setup.Indices[GlobalClosest], Params.Setup.Weights[GlobalClosest], SkinWeights, TotalWeight)
598   Вызывает AccumulateSkinWeights(1.0f-InterpolationWeight, Params.Setup.Indices[GlobalVertex], Params.Setup.Weights[GlobalVertex], SkinWeights, TotalWeight)
600   Если (TotalWeight != 0.0f)
602     Вызывает ReportSkinWeights(Params.Final.Indices[GlobalVertex], Params.Final.Weights[GlobalVertex], SkinWeights, TotalWeight)
604   Иначе
606     Записывает в Params.Final.Indices[GlobalVertex] значение Params.Setup.Indices[GlobalVertex]
607     Записывает в Params.Final.Weights[GlobalVertex] значение Params.Setup.Weights[GlobalVertex]
```

<a id="sym-132909"></a>

## UE::Dataflow::Private::SetAttributeValues

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 613 · function

```
bool UE::Dataflow::Private::SetAttributeValues(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & AttributeKey,const TArray<ArrayType> & AttributeValues)
```

AST · строки 613–634

```
616 Если (!AttributeValues.IsEmpty() && !AttributeKey.Attribute.IsEmpty() && !AttributeKey.Group.IsEmpty())
618   Объявляет — const FName AttributeName(AttributeKey.Attribute);
619   Объявляет — const FName AttributeGroup(AttributeKey.Group);
621   Если (TManagedArray<ArrayType>* AttributeArray = SelectedCollection.FindAttributeTyped<ArrayType>(AttributeName, AttributeGroup))
623     Если (AttributeArray->Num() == AttributeValues.Num())
625       Цикл — for(int32 VertexIndex = 0, NumVertices = AttributeArray->Num(); VertexIndex < NumVertices; ++VertexIndex)
627         Записывает в AttributeArray->GetData()[VertexIndex] значение AttributeValues[VertexIndex]
630     Возвращает true
633 Возвращает false
```

<a id="sym-132910"></a>

## UE::Dataflow::Private::GetSkinningSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 636 · function

```
bool UE::Dataflow::Private::GetSkinningSelection(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & AttributeKey,TArray<float> & AttributeValues)
```

AST · строки 636–649

```
639 Если (!AttributeKey.Attribute.IsEmpty() && !AttributeKey.Group.IsEmpty())
641   Объявляет — const FName AttributeName(AttributeKey.Attribute);
642   Объявляет — const FName AttributeGroup(AttributeKey.Group);
644   Объявляет — TManagedArray<float>& AttributeArray = SelectedCollection.AddAttribute<float>(AttributeName, AttributeGroup);
645   Записывает в AttributeValues значение AttributeArray.GetConstArray()
646   Возвращает true
648 Возвращает false
```

<a id="sym-132911"></a>

## FDataflowCorrectSkinWeightsNode::FDataflowCorrectSkinWeightsNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 663 · function

```
FDataflowCorrectSkinWeightsNode::FDataflowCorrectSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 663–687

```
664 Инициализирует — : FDataflowNode(InParam, InGuid)
666 Вызывает RegisterInputConnection(&Collection)
667 Вызывает RegisterInputConnection(&BoneIndicesKey)
668 Вызывает RegisterInputConnection(&BoneWeightsKey)
669 Вызывает RegisterInputConnection(&SelectionMapKey)
671 Вызывает RegisterInputConnection(&SmoothingIterations) .SetCanHidePin(true).SetPinIsHidden(true)
673 Вызывает RegisterInputConnection(&SmoothingFactor) .SetCanHidePin(true).SetPinIsHidden(true)
675 Вызывает RegisterInputConnection(&bUseSelectionAsPerVertexFactor) .SetCanHidePin(true).SetPinIsHidden(true)
677 Вызывает RegisterInputConnection(&PruningThreshold) .SetCanHidePin(true).SetPinIsHidden(true)
679 Вызывает RegisterInputConnection(&ClampingNumber) .SetCanHidePin(true).SetPinIsHidden(true)
681 Вызывает RegisterInputConnection(&SelectionThreshold) .SetCanHidePin(true).SetPinIsHidden(true)
684 Вызывает RegisterOutputConnection(&Collection, &Collection)
685 Вызывает RegisterOutputConnection(&BoneIndicesKey, &BoneIndicesKey)
686 Вызывает RegisterOutputConnection(&BoneWeightsKey, &BoneWeightsKey)
```

<a id="sym-132912"></a>

## FDataflowCorrectSkinWeightsNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 689 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowCorrectSkinWeightsNode::GetRenderParametersImpl() const
```

AST · строки 689–692

```
691 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(VertexGroup.Name)
```

<a id="sym-132913"></a>

## FDataflowCorrectSkinWeightsNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 694 · function

```
void FDataflowCorrectSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 694–792

```
696 Объявляет — using namespace UE::Dataflow;
699 Объявляет — FCollectionAttributeKey BoneIndicesKeyValue = GetBoneIndicesKey(Context);
700 Объявляет — FCollectionAttributeKey BoneWeightsKeyValue = GetBoneWeightsKey(Context);
701 Объявляет — FCollectionAttributeKey SelectionMapKeyValue = GetSelectionMapKey(Context);
703 Если (Out->IsA<FManagedArrayCollection>(&Collection))
706   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
709   Объявляет — FManagedArrayCollection OutCollection = InCollection;
710   Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
712   Если (!BoneIndicesKeyValue.Attribute.IsEmpty() && !BoneWeightsKeyValue.Attribute.IsEmpty() && !SelectionMapKeyValue.Attribute.IsEmpty())
714     Объявляет — TArray<TArray<float>> SetupWeights, FinalWeights;
715     Объявляет — TArray<TArray<int32>> SetupIndices, FinalIndices;
717     Если (FDataflowCollectionEditSkinWeightsNode::FillAttributeWeights(InCollection, BoneIndicesKeyValue, BoneWeightsKeyValue, SetupIndices, SetupWeights))
719       Объявляет — TArray<float> SelectionMap;
720       Если (UE::Dataflow::Private::GetSkinningSelection(InCollection, SelectionMapKeyValue, SelectionMap))
722         Вызывает FinalIndices.SetNum(SetupIndices.Num())
723         Вызывает FinalWeights.SetNum(SetupWeights.Num())
725         Объявляет — const UE::Dataflow::Private::SkinWeightOperations::FOperationParams Params { .Setup = { SetupWeights, SetupIndices }, .SelectionMap = SelectionMap, .Final = { FinalWeights, FinalIndices }, .bUseSelectionAsPerVertexFactor = GetValue(Context, &bUseSelectionAsPerVertexFactor), };
733         Если (CorrectionType == ESkinWeightsCorrectionType::Prune)
735           Объявляет — const float InPruningThreshold = GetValue(Context, &PruningThreshold);
736           Вызывает UE::Dataflow::Private::PruneSkinWeights(InPruningThreshold, Params)
738         Иначе
738           Если (CorrectionType == ESkinWeightsCorrectionType::Clamp)
740             Объявляет — const int32 InClampingNumber = GetValue(Context, &ClampingNumber);
741             Вызывает UE::Dataflow::Private::ClampSkinWeights(InClampingNumber, Params)
743           Иначе
743             Если (CorrectionType == ESkinWeightsCorrectionType::Normalize)
745               Вызывает UE::Dataflow::Private::NormalizeSkinWeights(Params)
747             Иначе
750               Объявляет — TArray<UE::Geometry::FDynamicMesh3> DynamicMeshes;
751               Вызывает UE::Dataflow::Private::BuildDynamicMeshes(this, Context, DynamicMeshes)
753               Объявляет — int32 VertexOffset = 0;
754               Объявляет — TArray<TArray<int32>> CollocatedVertices;
755               Перебор — for(UE::Geometry::FDynamicMesh3& DynamicMesh : DynamicMeshes)
757                 Вызывает UE::Dataflow::Private::BuildCollocatedVertices(DynamicMesh, CollocatedVertices)
759                 Если (CorrectionType == ESkinWeightsCorrectionType::Relax)
761                   Объявляет — const float InSmoothingFactor = GetValue(Context, &SmoothingFactor);
762                   Объявляет — const int32 InSmoothingIterations = GetValue(Context, &SmoothingIterations);
763                   Вызывает UE::Dataflow::Private::SmoothSkinWeights(DynamicMesh, CollocatedVertices, VertexOffset, InSmoothingFactor, InSmoothingIterations, Params)
765                 Иначе
765                   Если (CorrectionType == ESkinWeightsCorrectionType::Hammer)
767                     Объявляет — const float InSelectionThreshold = GetValue(Context, &SelectionThreshold);
768                     Вызывает UE::Dataflow::Private::HammerSkinWeights(DynamicMesh, VertexOffset, InSelectionThreshold, Params)
771                 Вызывает UE::Dataflow::Private::MergeSkinWeights(DynamicMesh, CollocatedVertices, VertexOffset, SelectionMap, FinalIndices, FinalWeights)
773                 Обновляет VertexOffset операцией += с DynamicMesh.VertexCount()
777         Вызывает FDataflowCollectionEditSkinWeightsNode::SetAttributeWeights(InCollection, BoneIndicesKeyValue, BoneWeightsKeyValue, FinalIndices, FinalWeights)
782   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
784 Иначе
784   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
786     Вызывает SetValue(Context, MoveTemp(BoneIndicesKeyValue), &BoneIndicesKey)
788   Иначе
788     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
790       Вызывает SetValue(Context, MoveTemp(BoneWeightsKeyValue), &BoneWeightsKey)
```

<a id="sym-132914"></a>

## FDataflowCorrectSkinWeightsNode::GetBoneIndicesKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 794 · function

```
FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetBoneIndicesKey(UE::Dataflow::FContext & Context) const
```

AST · строки 794–806

```
797 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &BoneIndicesKey, BoneIndicesKey);
800 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
802   Записывает в Key.Group значение VertexGroup.Name.ToString()
803   Записывает в Key.Attribute значение BoneIndicesName
805 Возвращает Key
```

<a id="sym-132915"></a>

## FDataflowCorrectSkinWeightsNode::GetBoneWeightsKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 808 · function

```
FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetBoneWeightsKey(UE::Dataflow::FContext & Context) const
```

AST · строки 808–820

```
811 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &BoneWeightsKey, BoneWeightsKey);
814 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
816   Записывает в Key.Group значение VertexGroup.Name.ToString()
817   Записывает в Key.Attribute значение BoneWeightsName
819 Возвращает Key
```

<a id="sym-132916"></a>

## FDataflowCorrectSkinWeightsNode::GetSelectionMapKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 822 · function

```
FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetSelectionMapKey(UE::Dataflow::FContext & Context) const
```

AST · строки 822–834

```
825 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &SelectionMapKey, SelectionMapKey);
828 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
830   Записывает в Key.Group значение VertexGroup.Name.ToString()
831   Записывает в Key.Attribute значение SelectionMapName
833 Возвращает Key
```

<a id="sym-132917"></a>

## FDataflowSetSkinningSelectionNode::FDataflowSetSkinningSelectionNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 836 · function

```
FDataflowSetSkinningSelectionNode::FDataflowSetSkinningSelectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 836–842

```
837 Инициализирует — : FDataflowNode(InParam, InGuid)
839 Вызывает RegisterInputConnection(&Collection)
840 Вызывает RegisterInputConnection(&SelectionMapKey)
841 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-132918"></a>

## FDataflowSetSkinningSelectionNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 844 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowSetSkinningSelectionNode::GetRenderParametersImpl() const
```

AST · строки 844–847

```
846 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(VertexGroup.Name)
```

<a id="sym-132919"></a>

## FDataflowSetSkinningSelectionNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 849 · function

```
void FDataflowSetSkinningSelectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 849–888

```
851 Объявляет — using namespace UE::Dataflow;
854 Объявляет — FCollectionAttributeKey SelectionMapKeyValue = GetSelectionMapKey(Context);
856 Если (Out->IsA<FManagedArrayCollection>(&Collection))
859   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
860   Объявляет — const TSharedRef<FManagedArrayCollection> OutCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
862   Объявляет — Chaos::Softs::FCollectionPropertyMutableFacade PropertyFacade(OutCollection);
863   Вызывает PropertyFacade.DefineSchema()
865   Если (CorrectionType == ESkinWeightsCorrectionType::Prune)
867     Вызывает PropertyFacade.AddStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::PruneSkinWeightsSelectionName.ToString()), SelectionMapKeyValue.Attribute)
869   Иначе
869     Если (CorrectionType == ESkinWeightsCorrectionType::Relax)
871       Вызывает PropertyFacade.AddStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::RelaxSkinWeightsSelectionName.ToString()), SelectionMapKeyValue.Attribute)
873     Иначе
873       Если (CorrectionType == ESkinWeightsCorrectionType::Hammer)
875         Вызывает PropertyFacade.AddStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::HammerSkinWeightsSelectionName.ToString()), SelectionMapKeyValue.Attribute)
877       Иначе
877         Если (CorrectionType == ESkinWeightsCorrectionType::Clamp)
879           Вызывает PropertyFacade.AddStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::ClampSkinWeightsSelectionName.ToString()), SelectionMapKeyValue.Attribute)
881         Иначе
881           Если (CorrectionType == ESkinWeightsCorrectionType::Normalize)
883             Вызывает PropertyFacade.AddStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::NormalizeSkinWeightsSelectionName.ToString()), SelectionMapKeyValue.Attribute)
886   Вызывает SetValue(Context, MoveTemp(*OutCollection), &Collection)
```

<a id="sym-132920"></a>

## FDataflowSetSkinningSelectionNode::GetSelectionMapKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 890 · function

```
FCollectionAttributeKey FDataflowSetSkinningSelectionNode::GetSelectionMapKey(UE::Dataflow::FContext & Context) const
```

AST · строки 890–902

```
893 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &SelectionMapKey, SelectionMapKey);
896 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
898   Записывает в Key.Group значение VertexGroup.Name.ToString()
899   Записывает в Key.Attribute значение SelectionMapName
901 Возвращает Key
```

<a id="sym-132921"></a>

## FDataflowGetSkinningSelectionNode::FDataflowGetSkinningSelectionNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 905 · function

```
FDataflowGetSkinningSelectionNode::FDataflowGetSkinningSelectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 905–911

```
906 Инициализирует — : FDataflowNode(InParam, InGuid)
908 Вызывает RegisterInputConnection(&Collection)
909 Вызывает RegisterOutputConnection(&Collection, &Collection)
910 Вызывает RegisterOutputConnection(&SelectionMapKey)
```

<a id="sym-132922"></a>

## FDataflowGetSkinningSelectionNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 913 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowGetSkinningSelectionNode::GetRenderParametersImpl() const
```

AST · строки 913–916

```
915 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(VertexGroup.Name)
```

<a id="sym-132923"></a>

## FDataflowGetSkinningSelectionNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.cpp, строка 918 · function

```
void FDataflowGetSkinningSelectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 918–963

```
920 Объявляет — using namespace UE::Dataflow;
922 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<FCollectionAttributeKey>(&SelectionMapKey))
925   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
926   Объявляет — const TSharedRef<FManagedArrayCollection> OutCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
928   Если (Out->IsA<FCollectionAttributeKey>(&SelectionMapKey))
931     Объявляет — FCollectionAttributeKey SelectionMapKeyValue;
932     Записывает в SelectionMapKeyValue.Group значение VertexGroup.Name.ToString()
934     Объявляет — Chaos::Softs::FCollectionPropertyConstFacade PropertyFacade(OutCollection);
936     Если (CorrectionType == ESkinWeightsCorrectionType::Prune)
938       Записывает в SelectionMapKeyValue.Attribute значение PropertyFacade.GetStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::PruneSkinWeightsSelectionName.ToString()))
940     Иначе
940       Если (CorrectionType == ESkinWeightsCorrectionType::Relax)
942         Записывает в SelectionMapKeyValue.Attribute значение PropertyFacade.GetStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::RelaxSkinWeightsSelectionName.ToString()))
944       Иначе
944         Если (CorrectionType == ESkinWeightsCorrectionType::Hammer)
946           Записывает в SelectionMapKeyValue.Attribute значение PropertyFacade.GetStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::HammerSkinWeightsSelectionName.ToString()))
948         Иначе
948           Если (CorrectionType == ESkinWeightsCorrectionType::Clamp)
950             Записывает в SelectionMapKeyValue.Attribute значение PropertyFacade.GetStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::ClampSkinWeightsSelectionName.ToString()))
952           Иначе
952             Если (CorrectionType == ESkinWeightsCorrectionType::Normalize)
954               Записывает в SelectionMapKeyValue.Attribute значение PropertyFacade.GetStringValue(FName(SelectionMapKeyValue.Group + FString("::") + FDataflowCorrectSkinWeightsNode::NormalizeSkinWeightsSelectionName.ToString()))
956     Вызывает SetValue(Context, MoveTemp(SelectionMapKeyValue), &SelectionMapKey)
958   Если (Out->IsA<FManagedArrayCollection>(&Collection))
960     Вызывает SetValue(Context, MoveTemp(*OutCollection), &Collection)
```

<a id="sym-132924"></a>

## FDataflowCorrectSkinWeightsNode::FDataflowCorrectSkinWeightsNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 41 · prototype

```
UE_API FDataflowCorrectSkinWeightsNode::FDataflowCorrectSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0133.md#sym-132911)

<a id="sym-132925"></a>

## FDataflowCorrectSkinWeightsNode::GetBoneIndicesKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 103 · prototype

```
UE_API FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetBoneIndicesKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132914)

Комментарий исходника

```
Get the weights attribute key to retrieve/set the bone indices values
```

<a id="sym-132926"></a>

## FDataflowCorrectSkinWeightsNode::GetBoneWeightsKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 106 · prototype

```
UE_API FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetBoneWeightsKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132915)

Комментарий исходника

```
Get the weights attribute key to retrieve/set the bone weights values
```

<a id="sym-132927"></a>

## FDataflowCorrectSkinWeightsNode::GetSelectionMapKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 109 · prototype

```
UE_API FCollectionAttributeKey FDataflowCorrectSkinWeightsNode::GetSelectionMapKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132916)

Комментарий исходника

```
Get the selection map key to get the vertex selection on which the correction will be applied
```

<a id="sym-132928"></a>

## FDataflowCorrectSkinWeightsNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 114 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowCorrectSkinWeightsNode::GetRenderParametersImpl() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132912)

Комментарий исходника

```
~ Begin FDataflowPrimitiveNode interface
```

<a id="sym-132929"></a>

## FDataflowCorrectSkinWeightsNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 115 · prototype

```
UE_API void FDataflowCorrectSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132913)

<a id="sym-132930"></a>

## FDataflowSetSkinningSelectionNode::FDataflowSetSkinningSelectionNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 128 · prototype

```
UE_API FDataflowSetSkinningSelectionNode::FDataflowSetSkinningSelectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0133.md#sym-132917)

<a id="sym-132931"></a>

## FDataflowSetSkinningSelectionNode::GetSelectionMapKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 150 · prototype

```
UE_API FCollectionAttributeKey FDataflowSetSkinningSelectionNode::GetSelectionMapKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132920)

Комментарий исходника

```
Get the selection map key to get the vertex selection on which the correction will be applied
```

<a id="sym-132932"></a>

## FDataflowSetSkinningSelectionNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 155 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowSetSkinningSelectionNode::GetRenderParametersImpl() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132918)

Комментарий исходника

```
~ Begin FDataflowPrimitiveNode interface
```

<a id="sym-132933"></a>

## FDataflowSetSkinningSelectionNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 156 · prototype

```
UE_API void FDataflowSetSkinningSelectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132919)

<a id="sym-132934"></a>

## FDataflowGetSkinningSelectionNode::FDataflowGetSkinningSelectionNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 171 · prototype

```
UE_API FDataflowGetSkinningSelectionNode::FDataflowGetSkinningSelectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0133.md#sym-132921)

<a id="sym-132935"></a>

## FDataflowGetSkinningSelectionNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 191 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowGetSkinningSelectionNode::GetRenderParametersImpl() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132922)

Комментарий исходника

```
~ Begin FDataflowPrimitiveNode interface
```

<a id="sym-132936"></a>

## FDataflowGetSkinningSelectionNode::Evaluate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorCorrectSkinWeightsNode.h, строка 192 · prototype

```
UE_API void FDataflowGetSkinningSelectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132923)

<a id="sym-132937"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 32 · function

```
void UDataflowEditorEditSkeletonBonesToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-132938"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 35 · function

```
bool UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–70

```
37 Объявляет — auto HasManagedArrayCollection = [](const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context) { if (InDataflowNode && Context) { for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs()) { if (Output->GetType() == FName("FManagedArrayCollection")) { return true; } } } return false; };
53 Если (USkeletonEditingToolBuilder::CanBuildTool(SceneState))
55   Если (SceneState.SelectedComponents.Num() == 1 && SceneState.SelectedComponents[0]->IsA<USkeletalMeshComponent>())
57     Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
59       Если (const TSharedPtr<UE::Dataflow::FEngineContext> EvaluationContext = ContextObject->GetDataflowContext())
61         Если (const FDataflowNode* PrimarySelection = ContextObject->GetSelectedNodeOfType<FDataflowCollectionEditSkeletonBonesNode>())
63           Возвращает HasManagedArrayCollection(PrimarySelection, EvaluationContext)
69 Возвращает false
```

<a id="sym-132939"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool::__anona32ea58c0102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 38 · function

```
UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool::__anona32ea58c0102(const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context)
```

Лямбда AST · строки 38–51

```
37 Захват лямбды — []
39 Если (InDataflowNode && Context)
41   Перебор — for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs())
43     Если (Output->GetType() == FName("FManagedArrayCollection"))
45       Возвращает true
50 Возвращает false
```

<a id="sym-132940"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 72 · function

```
const FToolTargetTypeRequirements & UDataflowEditorEditSkeletonBonesToolBuilder::GetTargetRequirements() const
```

Возвращает результат USkeletonEditingToolBuilder::GetTargetRequirements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает USkeletonEditingToolBuilder::GetTargetRequirements()
```

<a id="sym-132941"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 77 · function

```
UInteractiveTool * UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 77–106

```
79 Объявляет — UDataflowEditorEditSkeletonBonesTool* EditTool = NewObject<UDataflowEditorEditSkeletonBonesTool>(SceneState.ToolManager);
81 Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
83   Если (FDataflowNode* PrimarySelection = ContextObject->GetSelectedNodeOfType<FDataflowCollectionEditSkeletonBonesNode>())
85     Объявляет — FDataflowCollectionEditSkeletonBonesNode* EditSkeletonBonesNode = StaticCast<FDataflowCollectionEditSkeletonBonesNode*>(PrimarySelection);
87     Объявляет — TSharedPtr<FDataflowSkeletalMeshEditorBinding> SkeletalMeshBinding = MakeShared<FDataflowSkeletalMeshEditorBinding>();
89     Записывает в EditTool->EditSkeletonBonesNode значение EditSkeletonBonesNode
91     Вызывает EditSkeletonBonesNode->OnBoneSelectionChanged.AddLambda( [EditTool, SkeletalMeshBinding](const TArray<FName>& BoneNames) { EditTool->GetNotifier()->HandleNotification(BoneNames, ESkeletalMeshNotifyType::BonesSelected); SkeletalMeshBinding->BoneSelection = BoneNames; })
97     Вызывает EditTool->SetDataflowEditorContextObject(ContextObject)
101 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
102 Вызывает EditTool->SetTarget(Target)
103 Вызывает EditTool->Init(SceneState)
105 Возвращает EditTool
```

<a id="sym-132942"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool::__anona32ea58c0202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 93 · function

```
UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool::__anona32ea58c0202(const TArray<FName>& BoneNames)
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [EditTool, SkeletalMeshBinding]
94 Вызывает EditTool->GetNotifier()->HandleNotification(BoneNames, ESkeletalMeshNotifyType::BonesSelected)
95 Записывает в SkeletalMeshBinding->BoneSelection значение BoneNames
```

<a id="sym-132943"></a>

## UDataflowEditorEditSkeletonBonesTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 108 · function

```
void UDataflowEditorEditSkeletonBonesTool::Setup()
```

Передаёт управление USkeletonEditingTool::Setup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает USkeletonEditingTool::Setup()
```

<a id="sym-132944"></a>

## UDataflowEditorEditSkeletonBonesTool::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 113 · function

```
void UDataflowEditorEditSkeletonBonesTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 113–124

```
115 Вызывает USkeletonEditingTool::Shutdown(ShutdownType)
117 Если (Target && ShutdownType == EToolShutdownType::Accept)
119   Вызывает EditSkeletonBonesNode->Invalidate()
122   Вызывает EditSkeletonBonesNode->ValidateSkeletalMeshes()
```

<a id="sym-132945"></a>

## UDataflowEditorEditSkeletonBonesTool::BuildTransformSource

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 126 · function

```
TScriptInterface<ITransformGizmoSource> UDataflowEditorEditSkeletonBonesTool::BuildTransformSource()
```

AST · строки 126–147

```
128 Объявляет — const UEditorTransformGizmoContextObject* ToolGizmoContext = nullptr;
129 Если (GetToolManager() && GetToolManager()->GetPairedGizmoManager())
131   Если (IToolsContextQueriesAPI* QueriesAPI = GetToolManager()->GetPairedGizmoManager()->GetContextQueriesAPI())
133     Если (FViewport* Viewport = QueriesAPI->GetFocusedViewport())
135       Если (FViewportClient* ViewportClient = Viewport->GetClient())
137         Если (FEditorModeTools*EditorModeTools = static_cast<FEditorViewportClient*>(ViewportClient)->GetModeTools())
139           Записывает в ToolGizmoContext значение EditorModeTools->GetGizmoContext()
146 Возвращает UDataflowTransformGizmoSource::CreateNew(this, ToolGizmoContext)
```

<a id="sym-132946"></a>

## FDataflowSkeletalMeshEditorBinding::FDataflowSkeletalMeshEditorBinding

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 149 · function

```
FDataflowSkeletalMeshEditorBinding::FDataflowSkeletalMeshEditorBinding()
```

AST · строки 149–151

```
150 Инициализирует — : ISkeletalMeshEditorBinding()
151 Пустое тело функции.
```

<a id="sym-132947"></a>

## FDataflowSkeletalMeshEditorBinding::GetNotifier

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 153 · function

```
TSharedPtr<ISkeletalMeshNotifier> FDataflowSkeletalMeshEditorBinding::GetNotifier()
```

AST · строки 153–160

```
155 Если (!DataflowNotifier)
157   Записывает в DataflowNotifier значение MakeShared<FDataflowSkeletalMeshEditorNotifier>()
159 Возвращает DataflowNotifier
```

<a id="sym-132948"></a>

## FDataflowSkeletalMeshEditorBinding::GetNameFunction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 162 · function

```
ISkeletalMeshEditorBinding::NameFunction FDataflowSkeletalMeshEditorBinding::GetNameFunction()
```

AST · строки 162–174

```
164 Возвращает [this](HHitProxy* InHitProxy) -> TOptional<FName> { if (const HDataflowElementHitProxy* ElementHitProxy = HitProxyCast<HDataflowElementHitProxy>(InHitProxy)) { return ElementHitProxy->ElementName; } static const TOptional<FName> Dummy; return Dummy; }
```

<a id="sym-132949"></a>

## FDataflowSkeletalMeshEditorBinding::GetNameFunction::__anona32ea58c0302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 165 · function

```
TOptional<FName> FDataflowSkeletalMeshEditorBinding::GetNameFunction::__anona32ea58c0302(HHitProxy* InHitProxy)
```

Лямбда AST · строки 165–173

```
164 Захват лямбды — [this]
166 Если (const HDataflowElementHitProxy* ElementHitProxy = HitProxyCast<HDataflowElementHitProxy>(InHitProxy))
168   Возвращает ElementHitProxy->ElementName
171 Объявляет — static const TOptional<FName> Dummy;
172 Возвращает Dummy
```

<a id="sym-132950"></a>

## FDataflowSkeletalMeshEditorBinding::GetSelectedBones

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 176 · function

```
TArray<FName> FDataflowSkeletalMeshEditorBinding::GetSelectedBones() const
```

AST · строки 176–179

```
178 Возвращает BoneSelection
```

<a id="sym-132951"></a>

## FDataflowSkeletalMeshEditorNotifier::FDataflowSkeletalMeshEditorNotifier

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 181 · function

```
FDataflowSkeletalMeshEditorNotifier::FDataflowSkeletalMeshEditorNotifier()
```

AST · строки 181–183

```
182 Инициализирует — : ISkeletalMeshNotifier()
183 Пустое тело функции.
```

<a id="sym-132952"></a>

## FDataflowSkeletalMeshEditorNotifier::HandleNotification

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 185 · function

```
void FDataflowSkeletalMeshEditorNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-132953"></a>

## UDataflowTransformGizmoSource::GetGizmoMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 188 · function

```
EGizmoTransformMode UDataflowTransformGizmoSource::GetGizmoMode() const
```

AST · строки 188–203

```
190 Если (const FEditorViewportClient* ViewportClient = GetViewportClient())
192   Объявляет — const FDataflowConstructionViewportClient* DataflowClient = static_cast<const FDataflowConstructionViewportClient*>(ViewportClient);
194   Выбор ветви — switch (DataflowClient->GetToolWidgetMode())
196     Ветка UE::Widget::EWidgetMode::WM_Translate
196       Возвращает EGizmoTransformMode::Translate
197     Ветка UE::Widget::EWidgetMode::WM_Rotate
197       Возвращает EGizmoTransformMode::Rotate
198     Ветка UE::Widget::EWidgetMode::WM_Scale
198       Возвращает EGizmoTransformMode::Scale
199     Ветка default
199       Возвращает EGizmoTransformMode::None
202 Возвращает GizmoMode
```

<a id="sym-132954"></a>

## UDataflowTransformGizmoSource::GetVisible

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 204 · function

```
bool UDataflowTransformGizmoSource::GetVisible(const EViewportContext InViewportContext) const
```

Возвращает результат CanInteract с аргументами InViewportContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает CanInteract(InViewportContext)
```

<a id="sym-132955"></a>

## UDataflowTransformGizmoSource::CanInteract

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 209 · function

```
bool UDataflowTransformGizmoSource::CanInteract(const EViewportContext InViewportContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–212

```
211 Возвращает true
```

<a id="sym-132956"></a>

## UDataflowTransformGizmoSource::GetRotationContext

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 214 · function

```
const FRotationContext & UDataflowTransformGizmoSource::GetRotationContext() const
```

Границы Ctags · строки 214–218

```
216 Объявляет — static const FRotationContext DefaultContext;
217 Возвращает WeakContext.IsValid() ? WeakContext->RotationContext : DefaultContext
```

<a id="sym-132957"></a>

## UDataflowTransformGizmoSource::CreateNew

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.cpp, строка 220 · function

```
UDataflowTransformGizmoSource * UDataflowTransformGizmoSource::CreateNew(UObject * Outer,const UEditorTransformGizmoContextObject * ContextObject)
```

AST · строки 220–226

```
223 Объявляет — UDataflowTransformGizmoSource* NewSource = NewObject<UDataflowTransformGizmoSource>(Outer);
224 Записывает в NewSource->WeakContext значение ContextObject
225 Возвращает NewSource
```

<a id="sym-132958"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 29 · prototype

```
UE_API void UDataflowEditorEditSkeletonBonesToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132937)

Комментарий исходника

```
~ Begin IDataflowEditorToolBuilder interface
```

<a id="sym-132959"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 30 · function

```
bool UDataflowEditorEditSkeletonBonesToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-132960"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 34 · prototype

```
UE_API bool UDataflowEditorEditSkeletonBonesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132938)

Комментарий исходника

```
~ Begin USkeletonEditToolBuilder interface
```

<a id="sym-132961"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 35 · prototype

```
UE_API UInteractiveTool * UDataflowEditorEditSkeletonBonesToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132941)

<a id="sym-132962"></a>

## UDataflowEditorEditSkeletonBonesToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 39 · prototype

```
UE_API const FToolTargetTypeRequirements & UDataflowEditorEditSkeletonBonesToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132940)

<a id="sym-132963"></a>

## UDataflowEditorEditSkeletonBonesTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 51 · prototype

```
UE_API void UDataflowEditorEditSkeletonBonesTool::Setup()
```

[Разбор связанной реализации](symbols-0133.md#sym-132943)

Комментарий исходника

```
~ Begin USkeletonEditingTool interface
```

<a id="sym-132964"></a>

## UDataflowEditorEditSkeletonBonesTool::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 52 · prototype

```
UE_API void UDataflowEditorEditSkeletonBonesTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132944)

<a id="sym-132965"></a>

## UDataflowEditorEditSkeletonBonesTool::BuildTransformSource

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 53 · prototype

```
UE_API TScriptInterface<ITransformGizmoSource> UDataflowEditorEditSkeletonBonesTool::BuildTransformSource()
```

[Разбор связанной реализации](symbols-0133.md#sym-132945)

<a id="sym-132966"></a>

## UDataflowEditorEditSkeletonBonesTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 61 · function

```
void UDataflowEditorEditSkeletonBonesTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

Выполняет присваивание DataflowEditorContextObject из InDataflowEditorContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в DataflowEditorContextObject значение InDataflowEditorContextObject
```

<a id="sym-132967"></a>

## FDataflowSkeletalMeshEditorNotifier::FDataflowSkeletalMeshEditorNotifier

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 77 · prototype

```
FDataflowSkeletalMeshEditorNotifier::FDataflowSkeletalMeshEditorNotifier()
```

[Разбор связанной реализации](symbols-0133.md#sym-132951)

<a id="sym-132968"></a>

## FDataflowSkeletalMeshEditorNotifier::HandleNotification

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 80 · prototype

```
void FDataflowSkeletalMeshEditorNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132952)

Комментарий исходника

```
~ Begin ISkeletalMeshEditorBinding interface
```

<a id="sym-132969"></a>

## FDataflowSkeletalMeshEditorBinding::FDataflowSkeletalMeshEditorBinding

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 90 · prototype

```
FDataflowSkeletalMeshEditorBinding::FDataflowSkeletalMeshEditorBinding()
```

[Разбор связанной реализации](symbols-0133.md#sym-132946)

<a id="sym-132970"></a>

## FDataflowSkeletalMeshEditorBinding::GetNotifier

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 93 · prototype

```
TSharedPtr<ISkeletalMeshNotifier> FDataflowSkeletalMeshEditorBinding::GetNotifier()
```

[Разбор связанной реализации](symbols-0133.md#sym-132947)

Комментарий исходника

```
~ Begin ISkeletalMeshEditorBinding interface
```

<a id="sym-132971"></a>

## FDataflowSkeletalMeshEditorBinding::GetNameFunction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 94 · prototype

```
NameFunction FDataflowSkeletalMeshEditorBinding::GetNameFunction()
```

[Разбор связанной реализации](symbols-0133.md#sym-132948)

<a id="sym-132972"></a>

## FDataflowSkeletalMeshEditorBinding::GetSelectedBones

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 95 · prototype

```
TArray<FName> FDataflowSkeletalMeshEditorBinding::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132950)

<a id="sym-132973"></a>

## UDataflowTransformGizmoSource::GetGizmoMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 117 · prototype

```
UE_API EGizmoTransformMode UDataflowTransformGizmoSource::GetGizmoMode() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132953)

Комментарий исходника

```
~ Begin ITransformGizmoSource interface
```

<a id="sym-132974"></a>

## UDataflowTransformGizmoSource::GetGizmoCoordSystemSpace

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 118 · function

```
EToolContextCoordinateSystem UDataflowTransformGizmoSource::GetGizmoCoordSystemSpace() const
```

AST · строки 118–118

```
118 Возвращает EToolContextCoordinateSystem::Local
```

<a id="sym-132975"></a>

## UDataflowTransformGizmoSource::GetGizmoScale

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 119 · function

```
float UDataflowTransformGizmoSource::GetGizmoScale() const
```

AST · строки 119–119

```
119 Возвращает 1.0f
```

<a id="sym-132976"></a>

## UDataflowTransformGizmoSource::GetVisible

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 120 · prototype

```
UE_API bool UDataflowTransformGizmoSource::GetVisible(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132954)

<a id="sym-132977"></a>

## UDataflowTransformGizmoSource::CanInteract

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 121 · prototype

```
UE_API bool UDataflowTransformGizmoSource::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132955)

<a id="sym-132978"></a>

## UDataflowTransformGizmoSource::GetScaleType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 122 · function

```
EGizmoTransformScaleType UDataflowTransformGizmoSource::GetScaleType() const
```

AST · строки 122–122

```
122 Возвращает EGizmoTransformScaleType::Default
```

<a id="sym-132979"></a>

## UDataflowTransformGizmoSource::GetRotationContext

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 123 · prototype

```
UE_API const FRotationContext & UDataflowTransformGizmoSource::GetRotationContext() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132956)

<a id="sym-132980"></a>

## UDataflowTransformGizmoSource::CreateNew

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorEditSkeletonBonesTool.h, строка 127 · prototype

```
UE_API UDataflowTransformGizmoSource * UDataflowTransformGizmoSource::CreateNew(UObject * Outer=(UObject *)GetTransientPackage (),const class UEditorTransformGizmoContextObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132957)

Комментарий исходника

```
Transform source creation
```

<a id="sym-132981"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 35 · function

```
void UDataflowEditorSkinWeightsPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-132982"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 38 · function

```
bool UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–112

```
40 Объявляет — auto HasManagedArrayCollection = [](const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context) { if (InDataflowNode && Context) { for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs()) { if (Output->GetType() == FName("FManagedArrayCollection")) { return true; } } } return false; };
56 Объявляет — auto HasSkinWeightsAndBonesData = [](const UActorComponent* Component) -> bool { if (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component)) { if (const USkinnedAsset* SkinnedAsset = SkeletalMeshComponent->GetSkinnedAsset()) { return (SkinnedAsset->GetRefSkeleton().GetNum() > 0); } } else if (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component)) { if (const FDynamicMesh3* DynamicMesh = DynamicMeshComponent->GetMesh()) { if (const FDynamicMeshAttributeSet* Attributes = DynamicMesh->Attributes()) { const FName DefaultProfileName("Default"); const bool bHasSkinWeights = Attributes->HasSkinWeightsAttribute(DefaultProfileName); const int32 NumBones = Attributes->GetNumBones(); return bHasSkinWeights && (NumBones > 0); } } } return false; };
81 Если (USkinWeightsPaintToolBuilder::CanBuildTool(SceneState))
83   Если (SceneState.SelectedComponents.Num() == 1)
85     Объявляет — const bool bIsASkeletalMesh = SceneState.SelectedComponents[0]->IsA<USkeletalMeshComponent>();
86     Объявляет — const bool bIsADynamicMesh = SceneState.SelectedComponents[0]->IsA<UDynamicMeshComponent>();
87     Если (bIsASkeletalMesh || bIsADynamicMesh)
89       Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
91         Если (const TSharedPtr<UE::Dataflow::FEngineContext> EvaluationContext = ContextObject->GetDataflowContext())
93           Если (const FDataflowNode* SelectedNode = ContextObject->GetSelectedNodeOfType<FDataflowCollectionEditSkinWeightsNode>())
95             Объявляет — const bool bIsCollectionOutput = HasManagedArrayCollection(SelectedNode, EvaluationContext);
96             Объявляет — const bool bHasSkinWeightsAndBoneData = HasSkinWeightsAndBonesData(SceneState.SelectedComponents[0]);
98             Если (!bHasSkinWeightsAndBoneData)
100               Объявляет — const FString Message = FString::Printf(TEXT("Cannot open the Edit Skin Weight Tool, the mesh is missing skin weights / bones data"));
101               Вызывает EvaluationContext->Error(Message, SelectedNode)
104             Возвращает bIsCollectionOutput && bHasSkinWeightsAndBoneData
111 Возвращает false
```

<a id="sym-132983"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool::__anon6fcc01360102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 41 · function

```
UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool::__anon6fcc01360102(const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context)
```

Лямбда AST · строки 41–54

```
40 Захват лямбды — []
42 Если (InDataflowNode && Context)
44   Перебор — for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs())
46     Если (Output->GetType() == FName("FManagedArrayCollection"))
48       Возвращает true
53 Возвращает false
```

<a id="sym-132984"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool::__anon6fcc01360202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 57 · function

```
bool UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool::__anon6fcc01360202(const UActorComponent* Component)
```

Лямбда AST · строки 57–79

```
56 Захват лямбды — []
58 Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
60   Если (const USkinnedAsset* SkinnedAsset = SkeletalMeshComponent->GetSkinnedAsset())
62     Возвращает (SkinnedAsset->GetRefSkeleton().GetNum() > 0)
65 Иначе
65   Если (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
67     Если (const FDynamicMesh3* DynamicMesh = DynamicMeshComponent->GetMesh())
69       Если (const FDynamicMeshAttributeSet* Attributes = DynamicMesh->Attributes())
71         Объявляет — const FName DefaultProfileName("Default");
72         Объявляет — const bool bHasSkinWeights = Attributes->HasSkinWeightsAttribute(DefaultProfileName);
73         Объявляет — const int32 NumBones = Attributes->GetNumBones();
74         Возвращает bHasSkinWeights && (NumBones > 0)
78 Возвращает false
```

<a id="sym-132985"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 114 · function

```
const FToolTargetTypeRequirements & UDataflowEditorSkinWeightsPaintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 114–121

```
116 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), });
120 Возвращает TypeRequirements
```

<a id="sym-132986"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 123 · function

```
UMeshSurfacePointTool * UDataflowEditorSkinWeightsPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 123–138

```
125 Объявляет — UDataflowEditorSkinWeightsPaintTool* PaintTool = NewObject<UDataflowEditorSkinWeightsPaintTool>(SceneState.ToolManager);
126 Вызывает PaintTool->SetTargetManager(SceneState.TargetManager)
128 Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
130   Если (FDataflowNode* PrimarySelection = ContextObject->GetSelectedNodeOfType<FDataflowCollectionEditSkinWeightsNode>())
132     Объявляет — FDataflowCollectionEditSkinWeightsNode* SkinWeightNode = PrimarySelection->AsType<FDataflowCollectionEditSkinWeightsNode>();
133     Вызывает PaintTool->SetSkinWeightNode(SkinWeightNode)
134     Вызывает PaintTool->SetDataflowEditorContextObject(ContextObject)
137 Возвращает PaintTool
```

<a id="sym-132987"></a>

## UDataflowEditorSkinWeightsPaintTool::SetSkinWeightNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 142 · function

```
void UDataflowEditorSkinWeightsPaintTool::SetSkinWeightNode(FDataflowCollectionEditSkinWeightsNode * Node)
```

AST · строки 142–155

```
144 Если (SkinWeightNode)
146   Вызывает SkinWeightNode->OnBoneSelectionChanged.Remove(OnBoneSelectionChangedDelegateHandle)
149 Записывает в SkinWeightNode значение Node
151 Если (SkinWeightNode)
153   Записывает в OnBoneSelectionChangedDelegateHandle значение SkinWeightNode->OnBoneSelectionChanged.AddUObject(this, &UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged)
```

<a id="sym-132988"></a>

## UDataflowEditorSkinWeightsPaintTool::GetComponentSpaceBoneTransforms

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 157 · function

```
const TArray<FTransform> & UDataflowEditorSkinWeightsPaintTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 157–167

```
159 Если (BoneManipulator)
161   Если (URefSkeletonPoser* Poser = BoneManipulator->GetRefSkeletonPoser())
163     Возвращает Poser->GetComponentSpaceTransforms()
166 Возвращает Super::GetComponentSpaceBoneTransforms()
```

<a id="sym-132989"></a>

## UDataflowEditorSkinWeightsPaintTool::ToggleBoneManipulation

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 169 · function

```
void UDataflowEditorSkinWeightsPaintTool::ToggleBoneManipulation(bool bEnable)
```

AST · строки 169–176

```
171 Если (BoneManipulator)
173   Вызывает BoneManipulator->SetEnabled(bEnable)
175 Вызывает Super::ToggleBoneManipulation(bEnable)
```

<a id="sym-132990"></a>

## UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 178 · function

```
void UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged(const TArray<FName> & BoneNames)
```

AST · строки 178–196

```
180 Вызывает GetNotifier()->HandleNotification(BoneNames, ESkeletalMeshNotifyType::BonesSelected)
182 Если (BoneManipulator)
184   Объявляет — TWeakObjectPtr<UDataflowBoneManipulator> WeakManipulator = BoneManipulator;
185   Объявляет — const FName FirstSelectedName = BoneNames.IsEmpty() ? NAME_None : BoneNames[0];
187   Вызывает Async(EAsyncExecution::TaskGraphMainTick, [WeakManipulator, FirstSelectedName] { if (TStrongObjectPtr<UDataflowBoneManipulator> Manipulator = WeakManipulator.Pin()) { Manipulator->SetSelectedBoneByName(FirstSelectedName); } })
```

<a id="sym-132991"></a>

## UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged::__anon6fcc01360302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 189 · function

```
UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged::__anon6fcc01360302
```

Лямбда AST · строки 189–194

```
188 Захват лямбды — [WeakManipulator, FirstSelectedName]
190 Если (TStrongObjectPtr<UDataflowBoneManipulator> Manipulator = WeakManipulator.Pin())
192   Вызывает Manipulator->SetSelectedBoneByName(FirstSelectedName)
```

<a id="sym-132992"></a>

## UDataflowEditorSkinWeightsPaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 198 · function

```
void UDataflowEditorSkinWeightsPaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

Выполняет присваивание DataflowEditorContextObject из InDataflowEditorContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в DataflowEditorContextObject значение InDataflowEditorContextObject
```

<a id="sym-132993"></a>

## UDataflowEditorSkinWeightsPaintTool::GetVertexOffset

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 203 · function

```
int32 UDataflowEditorSkinWeightsPaintTool::GetVertexOffset() const
```

AST · строки 203–224

```
205 Если (const IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target))
207   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(TargetComponent->GetOwnerComponent()))
209     Если (USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
211       Возвращает SkinWeightNode->GetSkeletalMeshOffset(SkeletalMesh)
214   Иначе
214     Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(TargetComponent->GetOwnerComponent()))
216       Если (UDynamicMesh* DynamicMesh = DynamicMeshComponent->GetDynamicMesh())
219         Возвращает 0
223 Возвращает INDEX_NONE
```

<a id="sym-132994"></a>

## UDataflowEditorSkinWeightsPaintTool::ExtractSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 227 · function

```
bool UDataflowEditorSkinWeightsPaintTool::ExtractSkinWeights(TArray<TArray<int32>> & OutCurrentIndices,TArray<TArray<float>> & OutCurrentWeights,TArray<TArray<int32>> & OutSetupIndices,TArray<TArray<float>> & OutSetupWeights)
```

AST · строки 227–253

```
230 Если (DataflowEditorContextObject && SkinWeightNode)
233   Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = DataflowEditorContextObject->GetDataflowContext())
235     Если (DataflowEditorContextObject->GetSelectedCollection().IsValid())
238       Вызывает SkinWeightNode->FillAttributeWeights(*DataflowEditorContextObject->GetSelectedCollection().Get(), SkinWeightNode->GetBoneIndicesKey(*DataflowContext), SkinWeightNode->GetBoneWeightsKey(*DataflowContext), OutSetupIndices, OutSetupWeights)
242       Вызывает OutCurrentWeights.SetNumZeroed(OutSetupWeights.Num())
243       Вызывает OutCurrentIndices.SetNumZeroed(OutSetupIndices.Num())
245       Вызывает SkinWeightNode->ExtractVertexWeights(*DataflowContext, OutSetupIndices, OutSetupWeights, MakeArrayView(OutCurrentIndices), MakeArrayView(OutCurrentWeights))
248       Возвращает true
252 Возвращает false
```

<a id="sym-132995"></a>

## UDataflowEditorSkinWeightsPaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 255 · function

```
void UDataflowEditorSkinWeightsPaintTool::Setup()
```

AST · строки 255–298

```
257 Вызывает USkinWeightsPaintTool::Setup()
259 Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(Target);
260 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletonProvider->GetSkeleton();
262 Вызывает ensure(BoneManipulator == nullptr)
263 Записывает в BoneManipulator значение NewObject<UDataflowBoneManipulator>()
264 Вызывает BoneManipulator->Setup(GetToolManager(), RefSkeleton)
265 Вызывает BoneManipulator->OnReferenceSkeletonUpdated.AddWeakLambda(this, [this](UDataflowBoneManipulator& Manipulator) { if (URefSkeletonPoser* Poser = Manipulator.GetRefSkeletonPoser()) { PoseMesh(Poser); if (SkinWeightNode) { if (TRefCountPtr<FDataflowDebugDrawSkeletonObject> DebugDrawSkeleton = SkinWeightNode->GetDebugDrawSkeleton()) { DebugDrawSkeleton->OverrideBoneTransforms(Poser->GetComponentSpaceTransforms()); } } } })
281 Если (WeightToolProperties)
283   Вызывает ToggleBoneManipulation(WeightToolProperties->EditingMode == EWeightEditMode::Bones)
287 Если (WeightToolProperties)
289   Записывает в WeightToolProperties->bShowHitBackFaces значение true
293 Вызывает OnWeightsChanged.AddWeakLambda(this, [this]() { bWeightsHaveChanged = true; })
```

<a id="sym-132996"></a>

## UDataflowEditorSkinWeightsPaintTool::Setup::__anon6fcc01360402

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 267 · function

```
UDataflowEditorSkinWeightsPaintTool::Setup::__anon6fcc01360402(UDataflowBoneManipulator& Manipulator)
```

Лямбда AST · строки 267–279

```
266 Захват лямбды — [this]
268 Если (URefSkeletonPoser* Poser = Manipulator.GetRefSkeletonPoser())
270   Вызывает PoseMesh(Poser)
271   Если (SkinWeightNode)
273     Если (TRefCountPtr<FDataflowDebugDrawSkeletonObject> DebugDrawSkeleton = SkinWeightNode->GetDebugDrawSkeleton())
275       Вызывает DebugDrawSkeleton->OverrideBoneTransforms(Poser->GetComponentSpaceTransforms())
```

<a id="sym-132997"></a>

## UDataflowEditorSkinWeightsPaintTool::Setup::__anon6fcc01360502

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 295 · function

```
UDataflowEditorSkinWeightsPaintTool::Setup::__anon6fcc01360502()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Записывает в bWeightsHaveChanged значение true
```

<a id="sym-132998"></a>

## UDataflowEditorSkinWeightsPaintTool::OnShutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 300 · function

```
void UDataflowEditorSkinWeightsPaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 300–390

```
302 Вызывает USkinWeightsPaintTool::OnShutdown(ShutdownType)
304 Объявляет — TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = DataflowEditorContextObject->GetDataflowContext();
305 Если (DataflowContext && Target && ShutdownType == EToolShutdownType::Accept)
307   Объявляет — const int32 VertexOffset = GetVertexOffset();
308   Если (VertexOffset != INDEX_NONE)
311     Если (TObjectPtr<UDataflow> Dataflow = DataflowEditorContextObject->GetDataflowAsset())
313       Если (UInteractiveToolManager* ToolManager = GetToolManager())
315         Если (IToolsContextTransactionsAPI* TransactionAPI = ToolManager->GetContextTransactionsAPI())
317           Вызывает TransactionAPI->AppendChange( Dataflow, SkinWeightNode->MakeEditNodeToolChange(), LOCTEXT("UDataflowEditorSkinWeightsPaintTool_ChangeDescription", "Update Skin Weight Node") )
324       Вызывает Dataflow->MarkPackageDirty()
327     Объявляет — TArray<TArray<int32>> CurrentIndices;
328     Объявляет — TArray<TArray<float>> CurrentWeights;
329     Объявляет — TArray<TArray<int32>> SetupIndices;
330     Объявляет — TArray<TArray<float>> SetupWeights;
332     Если (ExtractSkinWeights(CurrentIndices, CurrentWeights, SetupIndices, SetupWeights))
335       Объявляет — const FName ActiveProfile = GetActiveSkinWeightProfileName();
337       Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = EditedMesh.Attributes()->GetSkinWeightsAttribute(ActiveProfile);
339       Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(EditedMesh);
340       Перебор — for (int32 DynaMeshVertexIndex : EditedMesh.VertexIndicesItr())
342         Объявляет — int32 VertexIndex = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(DynaMeshVertexIndex);
344         Объявляет — UE::AnimationCore::FBoneWeights BoneWeights;
345         Вызывает SkinWeights->GetValue(DynaMeshVertexIndex, BoneWeights)
347         Объявляет — const int32 CurrentIndex = VertexOffset + VertexIndex;
349         Если (CurrentIndex < CurrentWeights.Num() && CurrentIndex < CurrentIndices.Num() && CurrentWeights[CurrentIndex].Num() == CurrentIndices[CurrentIndex].Num())
352           Вызывает CurrentIndices[CurrentIndex].Reset(BoneWeights.Num())
353           Вызывает CurrentWeights[CurrentIndex].Reset(BoneWeights.Num())
355           Объявляет — TArray<TPair<int32, float>> SortedWeights;
356           Вызывает SortedWeights.Reserve(BoneWeights.Num())
358           Цикл — for (int32 WeightIndex = 0, NumWeights = BoneWeights.Num(); WeightIndex < NumWeights; ++WeightIndex)
360             Вызывает SortedWeights.Add({ BoneWeights[WeightIndex].GetBoneIndex(), BoneWeights[WeightIndex].GetWeight() })
362           Вызывает Algo::Sort(SortedWeights, [](const TPair<int32, float>& A, const TPair<int32, float>& B) { return A.Value > B.Value; })
367           Цикл — for (int32 WeightIndex = 0, NumWeights = BoneWeights.Num(); WeightIndex < NumWeights; ++WeightIndex)
369             Вызывает CurrentIndices[CurrentIndex].Add(SortedWeights[WeightIndex].Key)
370             Вызывает CurrentWeights[CurrentIndex].Add(SortedWeights[WeightIndex].Value)
375       Вызывает SkinWeightNode->ReportVertexWeights(*DataflowContext, SetupIndices, SetupWeights, CurrentIndices, CurrentWeights)
376       Вызывает SkinWeightNode->Invalidate()
379       Вызывает SkinWeightNode->ValidateSkeletalMeshes()
384 Вызывает SetSkinWeightNode(nullptr)
386 Если (BoneManipulator)
388   Вызывает BoneManipulator->Shutdown(GetToolManager())
```

<a id="sym-132999"></a>

## UDataflowEditorSkinWeightsPaintTool::OnShutdown::__anon6fcc01360602

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 363 · function

```
UDataflowEditorSkinWeightsPaintTool::OnShutdown::__anon6fcc01360602(const TPair<int32, float>& A, const TPair<int32, float>& B)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает A.Value > B.Value
```

<a id="sym-133000"></a>

## UDataflowEditorSkinWeightsPaintTool::PoseMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 392 · function

```
void UDataflowEditorSkinWeightsPaintTool::PoseMesh(URefSkeletonPoser * Poser)
```

AST · строки 392–418

```
394 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = Poser->GetComponentSpaceTransforms();
395 Если (ComponentSpaceTransforms.IsEmpty())
397   Завершает вызов без значения
400 Объявляет — const TArray<FTransform>& ComponentSpaceTransformsRefPose = Poser->GetComponentSpaceTransformsRefPose();
401 Объявляет — TArray<FMatrix> BoneMatrices = SkeletalMeshToolsHelper::ComputeBoneMatrices(ComponentSpaceTransformsRefPose, ComponentSpaceTransforms);
403 Объявляет — auto DeformPreviewMeshFunc = [this, &BoneMatrices](FDynamicMesh3& VisualMesh) { auto WriteFunc = [&VisualMesh](SkeletalMeshToolsHelper::FVertInfo VertInfo, const FVector& PosedVertPos) { VisualMesh.SetVertex(VertInfo.VertID, PosedVertPos); }; const TMap<FName, float> MorphTargetWeights; SkeletalMeshToolsHelper::GetPosedMesh(WriteFunc, EditedMesh, BoneMatrices, NAME_None, MorphTargetWeights); UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh); };
415 Объявляет — constexpr bool bRebuildSpatial = false;
416 Вызывает PreviewMesh->DeferredEditMesh(DeformPreviewMeshFunc, bRebuildSpatial)
417 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals, bRebuildSpatial)
```

