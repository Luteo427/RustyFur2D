# Записи 266001–267000

[По модулям](README.md) · [Предыдущий том](symbols-0266.md) · [Следующий том](symbols-0268.md)

<a id="sym-266001"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 783 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280b02(const TSharedPtr<FMegaMeshEntry>& A, const TSharedPtr<FMegaMeshEntry>& B)
```

Лямбда AST · строки 783–792

```
782 Захват лямбды — []
784 Если (A.IsValid() && B.IsValid())
786   Возвращает A->MegaMeshLabel.Compare(B->MegaMeshLabel) < 0
788 Иначе
790   Возвращает A.IsValid() ? true : false
```

<a id="sym-266002"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 795 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280c02(const TSharedPtr<FMegaMeshEntry>& A, const TSharedPtr<FMegaMeshEntry>& B)
```

Лямбда AST · строки 795–804

```
794 Захват лямбды — []
796 Если (A.IsValid() && B.IsValid())
798   Возвращает A->MegaMeshRow == B->MegaMeshRow
800 Иначе
802   Возвращает false
```

<a id="sym-266003"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 821 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280d02(const TSharedPtr<FMegaMeshEntry>& Entry)
```

Лямбда AST · строки 821–823

```
820 Захват лямбды — [LastSelectedMegaMeshRow]
822 Возвращает Entry->MegaMeshRow == LastSelectedMegaMeshRow
```

<a id="sym-266004"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectorOpening

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 836 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectorOpening()
```

Передаёт управление RebuildMegaMeshSelectionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает RebuildMegaMeshSelectionList()
```

<a id="sym-266005"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveMegaMeshLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 841 · function

```
FText UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveMegaMeshLabel() const
```

AST · строки 841–852

```
843 Если (ActiveMegaMesh)
845   Возвращает FText::FromString(ActiveMegaMesh->MegaMeshLabel)
847 Иначе
849   Возвращает LOCTEXT("MegaMeshSettingsWidget_NoMegaMeshSelected", "No Mesh Partition Selected")
```

<a id="sym-266006"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveDefinitionLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 853 · function

```
FText UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveDefinitionLabel() const
```

AST · строки 853–863

```
855 Если (ActiveMegaMesh)
857   Возвращает SMegaMeshSettingsWidgetLocals::GenerateDefinitionPathString(ActiveMegaMesh->Definition.IsValid() ? ActiveMegaMesh->Definition.Get() : nullptr)
859 Иначе
861   Возвращает LOCTEXT("MegaMeshSettingsWidget_NoMegaMesh", "No Mesh Partition Selected")
```

<a id="sym-266007"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnOutlinerSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 865 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OnOutlinerSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 865–872

```
867 Вызывает UpdateDetailsViewFromOutliner()
868 Если (SelectInfo != ESelectInfo::Direct)
870   Вызывает UpdateLevelSelectionFromOutliner()
```

<a id="sym-266008"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 874 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner()
```

AST · строки 874–930

```
876 Объявляет — TArray<UObject*> Modifiers;
878 Если (Outliner.IsValid())
880   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Outliner->GetSelectedItems();
881   Вызывает Modifiers.Reserve(SelectedItems.Num())
882   Перебор — for (FSceneOutlinerTreeItemPtr& SelectedItem : SelectedItems)
884     Объявляет — UActorComponent* Modifier = SMegaMeshSettingsWidgetLocals::GetModifierFromOutlinerItem(*SelectedItem);
885     Если (Modifier)
887       Вызывает Modifiers.Add(Modifier)
892   Если (Modifiers.Num() > 0)
894     Вызывает DetailsView->SetObjects(Modifiers)
895     Завершает вызов без значения
899 Если (HierarchyViewer)
901   Объявляет — using namespace Editor::DataStorage;
902   Объявляет — ICoreProvider* DataStorage = GetDataStorage();
903   Если (!DataStorage)
905     Завершает вызов без значения
908   Вызывает HierarchyViewer->ForEachSelectedRow([this, DataStorage, &Modifiers](RowHandle SelectedRow) { const FTypedElementUObjectColumn* RawObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(SelectedRow); UActorComponent* Modifier = RawObjectColumn ? Cast<UActorComponent>(RawObjectColumn->Object) : nullptr; if(Modifier != nullptr) { Modifiers.Add(Modifier); } })
921   Если (Modifiers.Num() > 0)
923     Вызывает DetailsView->SetObjects(Modifiers)
924     Завершает вызов без значения
929 Вызывает DetailsView->SetObject(nullptr)
```

<a id="sym-266009"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner::__anon10b2df280e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 909 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner::__anon10b2df280e02(RowHandle SelectedRow)
```

Лямбда AST · строки 909–918

```
908 Захват лямбды — [this, DataStorage, &Modifiers]
910 Объявляет — const FTypedElementUObjectColumn* RawObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(SelectedRow);
911 Объявляет — UActorComponent* Modifier = RawObjectColumn ? Cast<UActorComponent>(RawObjectColumn->Object) : nullptr;
913 Если (Modifier != nullptr)
915   Вызывает Modifiers.Add(Modifier)
```

<a id="sym-266010"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 932 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner()
```

AST · строки 932–990

```
934 Объявляет — TArray<UObject*> Modifiers;
936 Если (Outliner.IsValid())
938   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Outliner->GetSelectedItems();
939   Вызывает Modifiers.Reserve(SelectedItems.Num())
940   Перебор — for (FSceneOutlinerTreeItemPtr& SelectedItem : SelectedItems)
942     Объявляет — UActorComponent* Modifier = SMegaMeshSettingsWidgetLocals::GetModifierFromOutlinerItem(*SelectedItem);
943     Если (Modifier)
945       Вызывает Modifiers.Add(Modifier)
949   Если (Modifiers.Num() > 0)
951     Перебор — for (UObject* Modifier : Modifiers)
953       Вызывает GEditor->SelectComponent(Cast<UActorComponent>(Modifier), true, true)
958 Если (HierarchyViewer)
960   Объявляет — using namespace Editor::DataStorage;
961   Объявляет — ICoreProvider* DataStorage = GetDataStorage();
962   Если (!DataStorage)
964     Завершает вызов без значения
967   Вызывает HierarchyViewer->ForEachSelectedRow([this, DataStorage, &Modifiers](RowHandle SelectedRow) { const FTypedElementUObjectColumn* RawObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(SelectedRow); UActorComponent* Modifier = RawObjectColumn ? Cast<UActorComponent>(RawObjectColumn->Object) : nullptr; if (Modifier != nullptr) { Modifiers.Add(Modifier); } })
980   Если (Modifiers.Num() > 0)
982     Вызывает GEditor->SelectNone(true, true)
983     Перебор — for (UObject* Modifier : Modifiers)
985       Вызывает GEditor->SelectComponent(Cast<UActorComponent>(Modifier), true, true)
```

<a id="sym-266011"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner::__anon10b2df280f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 968 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner::__anon10b2df280f02(RowHandle SelectedRow)
```

Лямбда AST · строки 968–977

```
967 Захват лямбды — [this, DataStorage, &Modifiers]
969 Объявляет — const FTypedElementUObjectColumn* RawObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(SelectedRow);
970 Объявляет — UActorComponent* Modifier = RawObjectColumn ? Cast<UActorComponent>(RawObjectColumn->Object) : nullptr;
972 Если (Modifier != nullptr)
974   Вызывает Modifiers.Add(Modifier)
```

<a id="sym-266012"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 993 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged(UObject * InObject)
```

AST · строки 993–1124

```
995 Объявляет — using namespace UE::Editor::DataStorage;
996 Объявляет — ICoreProvider* DataStorage = GetDataStorage();
998 Если (Outliner.IsValid())
1000   Если (DataStorage)
1002     Объявляет — UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>();
1003     Если (!Factory)
1005       Завершает вызов без значения
1008     Объявляет — TArray<RowHandle> ModifierRows;
1009     Вызывает DataStorage->RunQuery(Factory->MegaMeshModifierQueryRW, Queries::CreateDirectQueryCallbackBinding( [&ModifierRows](IDirectQueryContext& Context, RowHandle Row) { ModifierRows.Add(Row); }))
1014     Перебор — for (RowHandle ModifierRow : ModifierRows)
1016       Вызывает DataStorage->RemoveColumns<FTypedElementSelectionColumn>(ModifierRow)
1019     Объявляет — USelection* Selection = Cast<USelection>(InObject);
1021     Если (!Selection)
1023       Завершает вызов без значения
1025     Объявляет — TArray<USceneComponent*> SelectedComponents;
1026     Объявляет — TArray<UModifierComponent*> SelectedModifiers;
1027     Объявляет — TArray<AActor*> SelectedActors;
1028     Вызывает Selection->GetSelectedObjects<USceneComponent>(SelectedComponents)
1029     Вызывает Selection->GetSelectedObjects<UModifierComponent>(SelectedModifiers)
1030     Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
1032     Если (SelectedComponents.Num() > SelectedModifiers.Num())
1034       Вызывает SelectedModifiers.RemoveAll([&SelectedComponents](UModifierComponent* Modifier) { return SelectedComponents.Contains(Modifier); })
1040     Перебор — for (UModifierComponent* Modifier : SelectedModifiers)
1042       Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier));
1045       Если (Modifier->IsSelected() && ModifierRow != InvalidRowHandle)
1047         Вызывает DataStorage->AddColumn(ModifierRow, FTypedElementSelectionColumn{ .SelectionSet = FName() })
1051     Перебор — for (AActor* Actor : SelectedActors)
1053       Объявляет — TInlineComponentArray< UModifierComponent*, 10> OwnedModifiers;
1054       Вызывает Actor->GetComponents<UModifierComponent>(OwnedModifiers, false)
1056       Перебор — for (UModifierComponent* Modifier : OwnedModifiers)
1058         Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier));
1060         Если (ModifierRow != InvalidRowHandle)
1062           Вызывает DataStorage->AddColumn(ModifierRow, FTypedElementSelectionColumn{ .SelectionSet = FName() })
1069 Если (HierarchyViewer && DataStorage)
1072   Объявляет — USelection* Selection = Cast<USelection>(InObject);
1074   Если (!Selection)
1076     Завершает вызов без значения
1078   Объявляет — TArray<USceneComponent*> SelectedComponents;
1079   Объявляет — TArray<UModifierComponent*> SelectedModifiers;
1080   Объявляет — TArray<AActor*> SelectedActors;
1081   Вызывает Selection->GetSelectedObjects<USceneComponent>(SelectedComponents)
1082   Вызывает Selection->GetSelectedObjects<UModifierComponent>(SelectedModifiers)
1083   Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
1085   Если (SelectedComponents.Num() > SelectedModifiers.Num())
1087     Вызывает SelectedModifiers.RemoveAll([&SelectedComponents](UModifierComponent* Modifier) { return SelectedComponents.Contains(Modifier); })
1093   Вызывает HierarchyViewer->ClearSelection()
1095   Перебор — for (UModifierComponent* Modifier : SelectedModifiers)
1097     Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier));
1100     Если (ModifierRow != InvalidRowHandle)
1102       Вызывает HierarchyViewer->SetSelection(ModifierRow, true, ESelectInfo::Direct)
1106   Перебор — for (AActor* Actor : SelectedActors)
1108     Объявляет — TInlineComponentArray< UModifierComponent*, 10> OwnedModifiers;
1109     Вызывает Actor->GetComponents<UModifierComponent>(OwnedModifiers, false)
1111     Перебор — for (UModifierComponent* Modifier : OwnedModifiers)
1113       Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier));
1115       Если (ModifierRow != InvalidRowHandle)
1117         Вызывает HierarchyViewer->SetSelection(ModifierRow, true, ESelectInfo::Direct)
```

<a id="sym-266013"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1011 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281002(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 1011–1013

```
1010 Захват лямбды — [&ModifierRows]
1012 Вызывает ModifierRows.Add(Row)
```

<a id="sym-266014"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1035 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281102(UModifierComponent* Modifier)
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [&SelectedComponents]
1036 Возвращает SelectedComponents.Contains(Modifier)
```

<a id="sym-266015"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1088 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged::__anon10b2df281202(UModifierComponent* Modifier)
```

Лямбда AST · строки 1088–1090

```
1087 Захват лямбды — [&SelectedComponents]
1089 Возвращает SelectedComponents.Contains(Modifier)
```

<a id="sym-266016"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1127 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser()
```

AST · строки 1127–1136

```
1129 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1130 Если (ActiveMegaMesh.IsValid() && ActiveMegaMesh->Definition.IsValid())
1132   Объявляет — TArray<UObject*> ObjectsToBrowseTo;
1133   Вызывает ObjectsToBrowseTo.Add(ActiveMegaMesh->Definition.Get())
1134   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToBrowseTo)
```

<a id="sym-266017"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1138 · function

```
bool UE::MeshPartition::SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser() const
```

AST · строки 1138–1141

```
1140 Возвращает ActiveMegaMesh.IsValid() && ActiveMegaMesh->Definition.IsValid()
```

<a id="sym-266018"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectClicked

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1143 · function

```
FReply UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectClicked()
```

AST · строки 1143–1152

```
1145 Если (ActiveMegaMesh.IsValid())
1147   Вызывает GEditor->SelectNone(true, true)
1148   Вызывает GEditor->SelectActor(ActiveMegaMesh->MegaMesh.Get(), true, true, true, true)
1151 Возвращает FReply::Handled()
```

<a id="sym-266019"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::IsActiveMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1154 · function

```
bool UE::MeshPartition::SMegaMeshSettingsWidget::IsActiveMegaMesh() const
```

Возвращает результат ActiveMegaMesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает ActiveMegaMesh.IsValid()
```

<a id="sym-266020"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1159 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorage()
```

AST · строки 1159–1163

```
1161 Объявляет — using namespace Editor::DataStorage;
1162 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-266021"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1165 · function

```
Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageUI()
```

AST · строки 1165–1169

```
1167 Объявляет — using namespace Editor::DataStorage;
1168 Возвращает GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
```

<a id="sym-266022"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 1171 · function

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageCompatibility()
```

AST · строки 1171–1175

```
1173 Объявляет — using namespace Editor::DataStorage;
1174 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-266023"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FFilterSettingsModifiedSignature,UObject *,FProperty *)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FFilterSettingsModifiedSignature,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-266024"></a>

## UFilterSettings::GetOnModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 43 · function

```
FFilterSettingsModifiedSignature & UFilterSettings::GetOnModified()
```

Границы Ctags · строки 43–46

```
45 Возвращает OnModified
```

<a id="sym-266025"></a>

## UFilterSettings::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 58 · prototype

```
UE_API void UFilterSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265971)

Комментарий исходника

```
Posts a message to the OnModified delegate with the modified FProperty
@warning Please consider listening to OnModified instead of overriding this function
@warning this function is currently only called in Editor (not at runtime)
```

<a id="sym-266026"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 84 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::SLATE_BEGIN_ARGS(SMegaMeshSettingsWidget)
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-266027"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 87 · prototype

```
UE::MeshPartition::SMegaMeshSettingsWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-266028"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::SMegaMeshSettingsWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 89 · prototype

```
UE_API UE::MeshPartition::SMegaMeshSettingsWidget::SMegaMeshSettingsWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265973)

<a id="sym-266029"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::~SMegaMeshSettingsWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 90 · prototype

```
UE_API UE::MeshPartition::SMegaMeshSettingsWidget::~SMegaMeshSettingsWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265974)

<a id="sym-266030"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 91 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0266.md#sym-265980)

<a id="sym-266031"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 92 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0266.md#sym-265984)

<a id="sym-266032"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::AddReferencedObjects

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0266.md#sym-265979)

<a id="sym-266033"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetReferencerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 94 · function

```
UE_API FString UE::MeshPartition::SMegaMeshSettingsWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMegaMeshSettingsWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает TEXT("SMegaMeshSettingsWidget")
```

<a id="sym-266034"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 117 · prototype

```
UE_API TSharedRef<SSceneOutliner> UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner(const FSceneOutlinerInitializationOptions & InInitOptions,const Editor::Outliner::FTedsOutlinerParams & InInitTedsOptions) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265985)

Комментарий исходника

```
Refresh the rows in the current view by syncing the the items source
```

<a id="sym-266035"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 118 · prototype

```
UE_API TSharedRef<SSceneOutliner> UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265987)

<a id="sym-266036"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 119 · prototype

```
UE_API TSharedRef<UE::Editor::DataStorage::STedsCompositeHierarchyViewer> UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265994)

<a id="sym-266037"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnComboBoxSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 120 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OnComboBoxSelectionChanged(TSharedPtr<FMegaMeshEntry> InNewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0266.md#sym-265997)

<a id="sym-266038"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GenerateMegaMeshEntry

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 121 · prototype

```
UE_API TSharedRef<SWidget> UE::MeshPartition::SMegaMeshSettingsWidget::GenerateMegaMeshEntry(TSharedPtr<FMegaMeshEntry> InItem)
```

[Разбор связанной реализации](symbols-0266.md#sym-265998)

<a id="sym-266039"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectorOpening

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 123 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectorOpening()
```

[Разбор связанной реализации](symbols-0267.md#sym-266004)

<a id="sym-266040"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveMegaMeshLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 124 · prototype

```
UE_API FText UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveMegaMeshLabel() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266005)

<a id="sym-266041"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveDefinitionLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 125 · prototype

```
UE_API FText UE::MeshPartition::SMegaMeshSettingsWidget::GetActiveDefinitionLabel() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266006)

<a id="sym-266042"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 126 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser()
```

[Разбор связанной реализации](symbols-0267.md#sym-266016)

<a id="sym-266043"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 127 · prototype

```
UE_API bool UE::MeshPartition::SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266017)

<a id="sym-266044"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectClicked

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 128 · prototype

```
UE_API FReply UE::MeshPartition::SMegaMeshSettingsWidget::OnMegaMeshSelectClicked()
```

[Разбор связанной реализации](symbols-0267.md#sym-266018)

<a id="sym-266045"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::IsActiveMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 129 · prototype

```
UE_API bool UE::MeshPartition::SMegaMeshSettingsWidget::IsActiveMegaMesh() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266019)

<a id="sym-266046"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 130 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList()
```

[Разбор связанной реализации](symbols-0266.md#sym-265999)

<a id="sym-266047"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnOutlinerSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 131 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OnOutlinerSelectionChanged(ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0267.md#sym-266007)

<a id="sym-266048"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 132 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::UpdateDetailsViewFromOutliner()
```

[Разбор связанной реализации](symbols-0267.md#sym-266008)

<a id="sym-266049"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 133 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::UpdateLevelSelectionFromOutliner()
```

[Разбор связанной реализации](symbols-0267.md#sym-266010)

<a id="sym-266050"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnFilterSettingsModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 135 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OnFilterSettingsModified(UObject *,FProperty *)
```

[Разбор связанной реализации](symbols-0266.md#sym-265983)

<a id="sym-266051"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 136 · prototype

```
UE_API void UE::MeshPartition::SMegaMeshSettingsWidget::OnLevelSelectionChanged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0267.md#sym-266012)

<a id="sym-266052"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 138 · prototype

```
UE_API Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0267.md#sym-266020)

<a id="sym-266053"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 139 · prototype

```
UE_API Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0267.md#sym-266021)

<a id="sym-266054"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.h, строка 140 · prototype

```
UE_API Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshSettingsWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0267.md#sym-266022)

<a id="sym-266055"></a>

## UE::MeshPartition::FParentActorWidgetHeaderConstructor::FParentActorWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 31 · function

```
UE::MeshPartition::FParentActorWidgetHeaderConstructor::FParentActorWidgetHeaderConstructor()
```

AST · строки 31–34

```
32 Инициализирует — : Super(StaticStruct())
33 Пустое тело функции.
```

<a id="sym-266056"></a>

## UE::MeshPartition::FParentActorWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 36 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FParentActorWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 36–48

```
40 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Manual, .Width = 100.0f })
46 Возвращает SNew(STextBlock) .Text(LOCTEXT("ParentActorWidget_Header", "Actor"))
```

<a id="sym-266057"></a>

## UE::MeshPartition::FParentActorWidgetConstructor::FParentActorWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 54 · function

```
UE::MeshPartition::FParentActorWidgetConstructor::FParentActorWidgetConstructor()
```

AST · строки 54–57

```
55 Инициализирует — : Super(StaticStruct())
56 Пустое тело функции.
```

<a id="sym-266058"></a>

## UE::MeshPartition::FParentActorWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 59 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FParentActorWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 59–72

```
64 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SParentActorWidget, TargetRow, WidgetRow) .ToolTipText(LOCTEXT("ParentActorWidget_Tooltip", "Owning actor for this Modifier")) ]
```

<a id="sym-266059"></a>

## UE::MeshPartition::SParentActorWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 78 · function

```
void UE::MeshPartition::SParentActorWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 78–89

```
80 Записывает в TargetRow значение InTargetRow
81 Записывает в WidgetRow значение InWidgetRow
83 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SParentActorWidget::GetParentActorLabel) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-266060"></a>

## UE::MeshPartition::SParentActorWidget::GetParentActorLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 91 · function

```
FText UE::MeshPartition::SParentActorWidget::GetParentActorLabel() const
```

AST · строки 91–108

```
93 Объявляет — Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
94 Если (DataStorage)
96   Объявляет — FParentActorRefColumn* ParentActorRef = DataStorage->GetColumn<FParentActorRefColumn>(TargetRow);
97   Если (ParentActorRef)
99     Объявляет — FTypedElementLabelColumn* Label = DataStorage->GetColumn<FTypedElementLabelColumn>(ParentActorRef->ParentActor);
100     Если (Label)
102       Возвращает FText::FromString(Label->Label)
107 Возвращает LOCTEXT("SParentActorWidget_UnknownActor", "Unknown Actor")
```

<a id="sym-266061"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 110 · function

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SParentActorWidget::GetDataStorage()
```

AST · строки 110–114

```
112 Объявляет — using namespace UE::Editor::DataStorage;
113 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-266062"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 116 · function

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SParentActorWidget::GetDataStorageUI()
```

AST · строки 116–120

```
118 Объявляет — using namespace UE::Editor::DataStorage;
119 Возвращает GetMutableDataStorageFeature<ICoreProvider>(UiFeatureName)
```

<a id="sym-266063"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.cpp, строка 122 · function

```
UE::Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SParentActorWidget::GetDataStorageCompatibility()
```

AST · строки 122–126

```
124 Объявляет — using namespace UE::Editor::DataStorage;
125 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-266064"></a>

## UE::MeshPartition::FParentActorWidgetHeaderConstructor::FParentActorWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 27 · prototype

```
UE::MeshPartition::FParentActorWidgetHeaderConstructor::FParentActorWidgetHeaderConstructor()
```

[Разбор связанной реализации](symbols-0267.md#sym-266055)

<a id="sym-266065"></a>

## UE::MeshPartition::FParentActorWidgetHeaderConstructor::~FParentActorWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 28 · prototype

```
UE::MeshPartition::FParentActorWidgetHeaderConstructor::~FParentActorWidgetHeaderConstructor()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-266066"></a>

## UE::MeshPartition::FParentActorWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 30 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FParentActorWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0267.md#sym-266056)

<a id="sym-266067"></a>

## UE::MeshPartition::FParentActorWidgetConstructor::FParentActorWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 46 · prototype

```
UE::MeshPartition::FParentActorWidgetConstructor::FParentActorWidgetConstructor()
```

[Разбор связанной реализации](symbols-0267.md#sym-266057)

<a id="sym-266068"></a>

## UE::MeshPartition::FParentActorWidgetConstructor::~FParentActorWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 47 · prototype

```
UE::MeshPartition::FParentActorWidgetConstructor::~FParentActorWidgetConstructor()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-266069"></a>

## UE::MeshPartition::FParentActorWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 49 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FParentActorWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0267.md#sym-266058)

<a id="sym-266070"></a>

## UE::MeshPartition::SParentActorWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 66 · function

```
UE::MeshPartition::SParentActorWidget::SLATE_BEGIN_ARGS(SParentActorWidget)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-266071"></a>

## UE::MeshPartition::SParentActorWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 67 · prototype

```
UE::MeshPartition::SParentActorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-266072"></a>

## UE::MeshPartition::SParentActorWidget::GetParentActorLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 80 · prototype

```
FText UE::MeshPartition::SParentActorWidget::GetParentActorLabel() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266060)

<a id="sym-266073"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 82 · prototype

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SParentActorWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0267.md#sym-266061)

<a id="sym-266074"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 83 · prototype

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SParentActorWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0267.md#sym-266062)

<a id="sym-266075"></a>

## UE::MeshPartition::SParentActorWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/ParentActorWidget.h, строка 84 · prototype

```
UE::Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SParentActorWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0267.md#sym-266063)

<a id="sym-266076"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMegaMeshEditorUI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-266077"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::RegisterTabSpawners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 24 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

[Разбор связанной реализации](symbols-0266.md#sym-265624)

<a id="sym-266078"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::UnregisterTabSpawners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 25 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0266.md#sym-265625)

<a id="sym-266079"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 28 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0266.md#sym-265620)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-266080"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 29 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0266.md#sym-265621)

<a id="sym-266081"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::OnPostEngineInit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 32 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0266.md#sym-265622)

<a id="sym-266082"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::RegisterPropertyEditorCategories

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 37 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::RegisterPropertyEditorCategories()
```

[Разбор связанной реализации](symbols-0266.md#sym-265623)

<a id="sym-266083"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::MakeMegaMeshSettingsTab

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 38 · prototype

```
TSharedRef<SDockTab> UE::MeshPartition::FMegaMeshEditorUIModule::MakeMegaMeshSettingsTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-0266.md#sym-265626)

<a id="sym-266084"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::GetMegaMeshSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::GetMegaMeshSettings(const TSharedRef<SDockTab> & InParentTab)
```

[Разбор связанной реализации](symbols-0266.md#sym-265627)

<a id="sym-266085"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::AddScalabilitySubMenu

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 45 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::AddScalabilitySubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265628)

<a id="sym-266086"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::FillScalabilitySubmenu

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 46 · prototype

```
void UE::MeshPartition::FMegaMeshEditorUIModule::FillScalabilitySubmenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265629)

<a id="sym-266087"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265630)

<a id="sym-266088"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265633)

<a id="sym-266089"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionEditorUIModule.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265637)

<a id="sym-266090"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::FMegaMeshProjectSculptLayersModifierDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 22 · prototype

```
UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::FMegaMeshProjectSculptLayersModifierDetails()
```

[Разбор связанной реализации](symbols-0266.md#sym-265656)

<a id="sym-266091"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::~FMegaMeshProjectSculptLayersModifierDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 23 · prototype

```
UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::~FMegaMeshProjectSculptLayersModifierDetails()
```

[Разбор связанной реализации](symbols-0266.md#sym-265658)

<a id="sym-266092"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0266.md#sym-265657)

<a id="sym-266093"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 26 · prototype

```
void UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265659)

<a id="sym-266094"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 37 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FMegaMeshTexturePatchDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0266.md#sym-265661)

<a id="sym-266095"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 39 · prototype

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265662)

<a id="sym-266096"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::ReparentHeightDisplacement

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 42 · prototype

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::ReparentHeightDisplacement(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265663)

<a id="sym-266097"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 44 · prototype

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265664)

<a id="sym-266098"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 46 · prototype

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265668)

<a id="sym-266099"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 57 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FSplineSoftObjectPointerDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0266.md#sym-265673)

<a id="sym-266100"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 58 · prototype

```
void UE::MeshPartition::FSplineSoftObjectPointerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265674)

<a id="sym-266101"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionModifiersCustomizations.h, строка 62 · prototype

```
void UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0266.md#sym-265675)

<a id="sym-266102"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PreRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 28 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::PreRegister(Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0266.md#sym-265681)

<a id="sym-266103"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 29 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-266104"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterTables

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::RegisterTables(Editor::DataStorage::ICoreProvider & DataStorage,Editor::DataStorage::ICompatibilityProvider & CompatibilityDataStorage)
```

[Разбор связанной реализации](symbols-0266.md#sym-265687)

<a id="sym-266105"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 33 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries(Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0266.md#sym-265697)

<a id="sym-266106"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterHierarchies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 34 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0266.md#sym-265688)

<a id="sym-266107"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetConstructors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 36 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetConstructors(Editor::DataStorage::ICoreProvider & DataStorage,Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265718)

<a id="sym-266108"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetPurposes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 38 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetPurposes(Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265719)

<a id="sym-266109"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PreShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 40 · prototype

```
UE_API void UE::MeshPartition::UMegaMeshTedsFactory::PreShutdown(Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0266.md#sym-265720)

<a id="sym-266110"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 56 · prototype

```
void UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows()
```

[Разбор связанной реализации](symbols-0266.md#sym-265728)

<a id="sym-266111"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 57 · prototype

```
void UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys()
```

[Разбор связанной реализации](symbols-0266.md#sym-265722)

<a id="sym-266112"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 58 · prototype

```
void UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering()
```

[Разбор связанной реализации](symbols-0266.md#sym-265724)

<a id="sym-266113"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::CleanMegaMeshRows

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 59 · prototype

```
void UE::MeshPartition::UMegaMeshTedsFactory::CleanMegaMeshRows(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0266.md#sym-265734)

<a id="sym-266114"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::OnMegaMeshChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/MeshPartitionTedsFactory.h, строка 61 · prototype

```
void UE::MeshPartition::UMegaMeshTedsFactory::OnMegaMeshChanged(const FOnChangedEventInfo &)
```

[Разбор связанной реализации](symbols-0266.md#sym-265721)

<a id="sym-266115"></a>

## UE::MeshPartition::FSculptLayersModifiersController::FSculptLayersModifiersController

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 12 · prototype

```
UE::MeshPartition::FSculptLayersModifiersController::FSculptLayersModifiersController()
```

[Разбор связанной реализации](symbols-0266.md#sym-265752)

<a id="sym-266116"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetProperties

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 16 · function

```
MeshPartition::UProjectMeshLayersModifier * UE::MeshPartition::FSculptLayersModifiersController::GetProperties() const
```

AST · строки 16–16

```
16 Возвращает Properties
```

<a id="sym-266117"></a>

## UE::MeshPartition::FSculptLayersModifiersController::SetProperties

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 17 · function

```
void UE::MeshPartition::FSculptLayersModifiersController::SetProperties(MeshPartition::UProjectMeshLayersModifier * InProperties)
```

AST · строки 17–20

```
19 Записывает в Properties значение const_cast<MeshPartition::UProjectMeshLayersModifier*>(InProperties)
```

<a id="sym-266118"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 27 · prototype

```
FName UE::MeshPartition::FSculptLayersModifiersController::GetLayerName(const int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265753)

<a id="sym-266119"></a>

## UE::MeshPartition::FSculptLayersModifiersController::SetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 28 · prototype

```
void UE::MeshPartition::FSculptLayersModifiersController::SetLayerName(const int32 InLayerIndex,const FName InName) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265754)

<a id="sym-266120"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetLayerWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 29 · prototype

```
double UE::MeshPartition::FSculptLayersModifiersController::GetLayerWeight(const int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265755)

<a id="sym-266121"></a>

## UE::MeshPartition::FSculptLayersModifiersController::SetLayerWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 30 · prototype

```
void UE::MeshPartition::FSculptLayersModifiersController::SetLayerWeight(const int32 InLayerIndex,const double InWeight,EPropertyChangeType::Type ChangeType) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265756)

<a id="sym-266122"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetNumMeshLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 31 · prototype

```
int32 UE::MeshPartition::FSculptLayersModifiersController::GetNumMeshLayers() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265757)

<a id="sym-266123"></a>

## UE::MeshPartition::FSculptLayersModifiersController::RefreshLayersStackView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Public/SculptLayersModifierController.h, строка 32 · prototype

```
void UE::MeshPartition::FSculptLayersModifiersController::RefreshLayersStackView() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265758)

<a id="sym-266124"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::FAttributeAdapter

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 35 · function

```
UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::FAttributeAdapter(FDynamicMesh3 * InMesh,Geometry::FDynamicMeshWeightAttribute * InWeightAttribute)
```

AST · строки 35–38

```
36 Инициализирует — : Mesh(InMesh), WeightAttribute(InWeightAttribute)
37 Пустое тело функции.
```

<a id="sym-266125"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::ElementNum

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 40 · function

```
int32 UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::ElementNum() const
```

Возвращает результат Mesh->MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Mesh->MaxVertexID()
```

<a id="sym-266126"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::GetValue

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 45 · function

```
float UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::GetValue(int32 Index) const
```

AST · строки 45–50

```
47 Объявляет — float Wt;
48 Вызывает WeightAttribute->GetValue(Index, &Wt)
49 Возвращает Wt
```

<a id="sym-266127"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::SetValue

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 52 · function

```
void UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::SetValue(int32 Index,float Value)
```

Передаёт управление WeightAttribute->SetScalarValue с аргументами Index, Value. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает WeightAttribute->SetScalarValue(Index, Value)
```

<a id="sym-266128"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::GetValueRange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 57 · function

```
Geometry::FInterval1f UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FAttributeAdapter::GetValueRange()
```

Возвращает результат Geometry::FInterval1f с аргументами 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Geometry::FInterval1f(0.0f, 1.0f)
```

<a id="sym-266129"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FFilteredDynamicMeshVertexAttributeSource

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 66 · function

```
UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::FFilteredDynamicMeshVertexAttributeSource(Geometry::FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Mesh значение MeshIn
```

<a id="sym-266130"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttributeElementNum

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 71 · function

```
int32 UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttributeElementNum()
```

Возвращает результат Mesh->MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Mesh->MaxVertexID()
```

<a id="sym-266131"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttributeList

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 76 · function

```
TArray<FName> UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttributeList()
```

AST · строки 76–94

```
78 Объявляет — TArray<FName> Result;
80 Если (Geometry::FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
82   Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
83   Вызывает Result.Reserve(NumLayers)
84   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
86     Объявляет — FName LayerName = Attributes->GetWeightLayer(LayerIdx)->GetName();
87     Если (AllowedAttributes.Contains(LayerName))
89       Вызывает Result.Add(LayerName)
93 Возвращает Result
```

<a id="sym-266132"></a>

## UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttribute

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 96 · function

```
TUniquePtr<IMeshVertexAttributeAdapter> UE::MeshPartition::MegaMeshAttributePaintToolLocals::FFilteredDynamicMeshVertexAttributeSource::GetAttribute(FName AttributeName)
```

AST · строки 96–111

```
98 Если (Geometry::FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
100   Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
101   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
103     Объявляет — Geometry::FDynamicMeshWeightAttribute* WeightLayer = Attributes->GetWeightLayer(LayerIdx);
104     Если (WeightLayer->GetName() == AttributeName)
106       Возвращает MakeUnique<FAttributeAdapter>(Mesh, WeightLayer)
110 Возвращает nullptr
```

<a id="sym-266133"></a>

## UE::MeshPartition::UAttributePaintTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 116 · function

```
void UE::MeshPartition::UAttributePaintTool::Setup()
```

AST · строки 116–187

```
118 Объявляет — using namespace MegaMeshAttributePaintToolLocals;
120 Записывает в bPreferMeshDescription значение false
122 Вызывает Super::Setup()
125 Записывает в BrushProperties->bSpecifyRadius значение true
126 Записывает в BrushProperties->BrushRadius значение 500.f
127 Вызывает BrushProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
129 Вызывает RecalculateBrushRadius()
132 Записывает в ViewProperties->MaterialMode значение EMeshAttributePaintMaterialMode::ExistingMaterial
133 Вызывает ViewProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
136 Вызывает ensure(EditedDynamicMesh)
137 Записывает в bFilteredAttributeSourceInitialized значение false
142 Если (MeshPartition::UProjectMeshLayersModifier* LayersModifier = Cast<MeshPartition::UProjectMeshLayersModifier>(ToolTarget::GetTargetSceneComponent(Target)))
145   Если (ensure(EditedDynamicMesh))
147     Записывает в AttributeSource значение MakeUnique<FFilteredDynamicMeshVertexAttributeSource>(EditedDynamicMesh.Get())
148     Объявляет — FFilteredDynamicMeshVertexAttributeSource* CastAttributeSource = static_cast<FFilteredDynamicMeshVertexAttributeSource*>(AttributeSource.Get());
149     Записывает в bFilteredAttributeSourceInitialized значение true
151     Перебор — for (const FSculptLayerModifierWeightAttributeEntry& Entry : LayersModifier->GetChannelEntries())
153       Вызывает CastAttributeSource->AllowedAttributes.Add(Entry.ChannelName)
155     Вызывает InitializeAttributes()
156     Записывает в PendingNewSelectedIndex значение AttribProps->Attributes.Num() > 0 ? 0 : -1
161 Записывает в AddChannelProperties значение NewObject<MeshPartition::UAttributePaintToolAddChannelProperties>()
162 Вызывает AddChannelProperties->Initialize(this)
163 Вызывает AddChannelProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
164 Вызывает AddToolPropertySource(AddChannelProperties)
169 Если (!AddChannelProperties->WeightChannelName.IsNone())
171   Вызывает AddChannel(AddChannelProperties->WeightChannelName.GetName())
174 Вызывает WeightChannelNameWatcher.Initialize( [this]() { return AddChannelProperties->WeightChannelName.GetName(); }, [this](FName NewName) { AddChannel(NewName); }, AddChannelProperties->WeightChannelName.GetName())
182 Если (UEditableModifierToolTarget* ModifierTarget = Cast<UEditableModifierToolTarget>(Target))
184   Вызывает ModifierTarget->UpdateRenderTextureForPreview(*EditedDynamicMesh)
185   Вызывает ModifierTarget->ConfigurePreviewForRendering(PreviewMesh->GetRootComponent())
```

<a id="sym-266134"></a>

## UE::MeshPartition::UAttributePaintTool::Setup::__anon899bb0e80102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 175 · function

```
UE::MeshPartition::UAttributePaintTool::Setup::__anon899bb0e80102()
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Возвращает AddChannelProperties->WeightChannelName.GetName()
```

<a id="sym-266135"></a>

## UE::MeshPartition::UAttributePaintTool::Setup::__anon899bb0e80202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 177 · function

```
UE::MeshPartition::UAttributePaintTool::Setup::__anon899bb0e80202(FName NewName)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [this]
178 Вызывает AddChannel(NewName)
```

<a id="sym-266136"></a>

## UE::MeshPartition::UAttributePaintTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 189 · function

```
void UE::MeshPartition::UAttributePaintTool::OnTick(float DeltaTime)
```

AST · строки 189–193

```
191 Вызывает WeightChannelNameWatcher.CheckAndUpdate()
192 Вызывает Super::OnTick(DeltaTime)
```

<a id="sym-266137"></a>

## UE::MeshPartition::UAttributePaintTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 195 · function

```
void UE::MeshPartition::UAttributePaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 195–240

```
197 Объявляет — using namespace MegaMeshAttributePaintToolLocals;
199 Если (ShutdownType == EToolShutdownType::Accept)
201   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshAttributePaintTool", "Paint Channels"))
204   Объявляет — MeshPartition::UProjectMeshLayersModifier* LayersModifier = Cast<MeshPartition::UProjectMeshLayersModifier>(ToolTarget::GetTargetSceneComponent(Target));
206   Если (LayersModifier && ensure(bFilteredAttributeSourceInitialized))
208     Объявляет — TArray<FSculptLayerModifierWeightAttributeEntry> ChannelEntries = LayersModifier->GetChannelEntries();
210     Объявляет — FFilteredDynamicMeshVertexAttributeSource* CastAttributeSource = static_cast<FFilteredDynamicMeshVertexAttributeSource*>(AttributeSource.Get());
211     Объявляет — TSet<FName> ChannelsToAdd = CastAttributeSource->AllowedAttributes;
212     Перебор — for (const FSculptLayerModifierWeightAttributeEntry& Entry : ChannelEntries)
214       Вызывает ChannelsToAdd.Remove(Entry.ChannelName)
216     Если (!ChannelsToAdd.IsEmpty())
218       Перебор — for (FName Channel : ChannelsToAdd)
220         Объявляет — FSculptLayerModifierWeightAttributeEntry Entry;
221         Записывает в Entry.ChannelName значение Channel
222         Вызывает ChannelEntries.Add(Entry)
225     Вызывает LayersModifier->Modify()
226     Вызывает LayersModifier->SetChannelEntries(ChannelEntries)
230 Вызывает Super::OnShutdown(ShutdownType)
232 Если (ShutdownType == EToolShutdownType::Accept)
234   Вызывает GetToolManager()->EndUndoTransaction()
237 Вызывает AddChannelProperties->SaveProperties(this, GetPropertyCacheIdentifier())
238 Записывает в AddChannelProperties значение nullptr
239 Записывает в bFilteredAttributeSourceInitialized значение false
```

<a id="sym-266138"></a>

## UE::MeshPartition::UAttributePaintTool::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 242 · function

```
void UE::MeshPartition::UAttributePaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

AST · строки 242–251

```
244 Вызывает Super::ApplyStamp(Stamp)
246 Если (UEditableModifierToolTarget* ModifierTarget = Cast<UEditableModifierToolTarget>(Target))
248   Вызывает ModifierTarget->UpdateRenderTextureForPreview(*EditedDynamicMesh)
249   Вызывает ModifierTarget->ConfigurePreviewForRendering(PreviewMesh->GetRootComponent())
```

<a id="sym-266139"></a>

## UE::MeshPartition::UAttributePaintTool::ExternalUpdateValues

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 253 · function

```
void UE::MeshPartition::UAttributePaintTool::ExternalUpdateValues(int32 AttribIndex,const TArray<int32> & VertexIndices,const TArray<float> & NewValues)
```

AST · строки 253–262

```
255 Вызывает Super::ExternalUpdateValues(AttribIndex, VertexIndices, NewValues)
257 Если (UEditableModifierToolTarget* ModifierTarget = Cast<UEditableModifierToolTarget>(Target))
259   Вызывает ModifierTarget->UpdateRenderTextureForPreview(*EditedDynamicMesh)
260   Вызывает ModifierTarget->ConfigurePreviewForRendering(PreviewMesh->GetRootComponent())
```

<a id="sym-266140"></a>

## UE::MeshPartition::UAttributePaintTool::GetPropertyCacheIdentifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 264 · function

```
FString UE::MeshPartition::UAttributePaintTool::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "MeshPartition::UAttributePaintTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает TEXT("MeshPartition::UAttributePaintTool")
```

<a id="sym-266141"></a>

## UE::MeshPartition::UAttributePaintTool::AddChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 269 · function

```
void UE::MeshPartition::UAttributePaintTool::AddChannel(FName NewChannel)
```

AST · строки 269–341

```
271 Объявляет — using namespace MegaMeshAttributePaintToolLocals;
272 Объявляет — using namespace Geometry;
274 Если (NewChannel.IsNone())
276   Завершает вызов без значения
279 Если (!ensure(EditedDynamicMesh))
282   Завершает вызов без значения
287 Объявляет — int32 SelectionIndex = AttributeSource->GetAttributeList().IndexOfByKey(NewChannel);
288 Если (SelectionIndex >= 0)
291   Записывает в PendingNewSelectedIndex значение SelectionIndex
292   Завершает вызов без значения
296 Вызывает EditedDynamicMesh->EnableAttributes()
297 Объявляет — FDynamicMeshAttributeSet* AttributeSet = EditedDynamicMesh->Attributes();
300 Объявляет — bool bNeedToAddChannel = true;
301 Если (MeshPartition::UProjectMeshLayersModifier* LayersModifier = Cast<MeshPartition::UProjectMeshLayersModifier>(ToolTarget::GetTargetSceneComponent(Target)))
304   Цикл — for (int32 LayerIndex = 0; LayerIndex < AttributeSet->NumWeightLayers(); ++LayerIndex)
306     Объявляет — FDynamicMeshWeightAttribute* WeightLayer = AttributeSet->GetWeightLayer(LayerIndex);
307     Если (!ensure(WeightLayer))
309       Переходит к следующей итерации — continue;
311     Если (WeightLayer->GetName() == NewChannel)
313       Записывает в bNeedToAddChannel значение false
314       Выходит из ближайшего цикла или switch — break;
319   Если (ensure(bFilteredAttributeSourceInitialized))
321     Объявляет — FFilteredDynamicMeshVertexAttributeSource* CastAttributeSource = static_cast<FFilteredDynamicMeshVertexAttributeSource*>(AttributeSource.Get());
322     Вызывает CastAttributeSource->AllowedAttributes.Add(NewChannel)
327 Если (bNeedToAddChannel)
329   Объявляет — int32 WeightLayerIndex = AttributeSet->NumWeightLayers();
330   Вызывает AttributeSet->SetNumWeightLayers(WeightLayerIndex + 1)
331   Объявляет — FDynamicMeshWeightAttribute* WeightLayer = AttributeSet->GetWeightLayer(WeightLayerIndex);
332   Если (ensure(WeightLayer))
334     Вызывает WeightLayer->SetName(NewChannel)
338 Вызывает InitializeAttributes()
339 Записывает в PendingNewSelectedIndex значение AttributeSource->GetAttributeList().IndexOfByKey(NewChannel)
340 Вызывает SelectedAttributeWatcher.SilentUpdate()
```

<a id="sym-266142"></a>

## UE::MeshPartition::UAttributePaintTool::GetChannelOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 343 · function

```
TArray<FName> UE::MeshPartition::UAttributePaintTool::GetChannelOptions()
```

AST · строки 343–360

```
348 Объявляет — USceneComponent* Component = ToolTarget::GetTargetSceneComponent(Target);
349 Объявляет — MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Component);
350 Если (!Modifier && Component)
353   Записывает в Modifier значение Cast<MeshPartition::UModifierComponent>(Component->GetAttachParent())
355 Если (Modifier)
357   Возвращает Modifier->GetMegaMeshDefinitionChannels()
359 Возвращает {}
```

<a id="sym-266143"></a>

## UE::MeshPartition::UAttributePaintTool::InitializeAttributes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 362 · function

```
void UE::MeshPartition::UAttributePaintTool::InitializeAttributes()
```

AST · строки 362–369

```
364 Вызывает Super::InitializeAttributes()
368 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-266144"></a>

## UE::MeshPartition::UAttributePaintToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 371 · function

```
UMeshSurfacePointTool * UE::MeshPartition::UAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 371–376

```
373 Объявляет — MeshPartition::UAttributePaintTool* Tool = NewObject<MeshPartition::UAttributePaintTool>(SceneState.ToolManager);
374 Вызывает Tool->SetWorld(SceneState.World)
375 Возвращает Tool
```

<a id="sym-266145"></a>

## UE::MeshPartition::UAttributePaintToolAddChannelProperties::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 378 · function

```
void UE::MeshPartition::UAttributePaintToolAddChannelProperties::Initialize(MeshPartition::UAttributePaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-266146"></a>

## UE::MeshPartition::UAttributePaintToolAddChannelProperties::GetChannelOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionAttributePaintTool.cpp, строка 383 · function

```
TArray<FName> UE::MeshPartition::UAttributePaintToolAddChannelProperties::GetChannelOptions() const
```

AST · строки 383–390

```
385 Если (!ParentTool.IsValid())
387   Возвращает TArray<FName>()
389 Возвращает ParentTool->GetChannelOptions()
```

<a id="sym-266147"></a>

## UE::MeshPartition::MeshPartition::UConvertToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 32 · function

```
USingleSelectionMeshEditingTool * UE::MeshPartition::MeshPartition::UConvertToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

Границы Ctags · строки 32–35

```
34 Возвращает NewObject<MeshPartition::UConvertTool>(InSceneState.ToolManager)
```

<a id="sym-266148"></a>

## UE::MeshPartition::MeshPartition::UConvertToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 37 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::MeshPartition::UConvertToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 37–50

```
44 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass()});
49 Возвращает TypeRequirements
```

<a id="sym-266149"></a>

## UE::MeshPartition::UConvertTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 54 · function

```
void UE::MeshPartition::UConvertTool::Setup()
```

AST · строки 54–85

```
56 Вызывает Super::Setup()
58 Записывает в SplitProperties значение NewObject<MeshPartition::USplitProperties>(this)
59 Вызывает AddToolPropertySource(SplitProperties)
60 Вызывает SplitProperties->RestoreProperties(this)
62 Вызывает SplitProperties->WatchProperty(SplitProperties->SectionLayout, [this](FIntVector SectionLayout) { bPreviewGeometryNeedsUpdate = true; })
67 Записывает в CreateProperties значение NewObject<MeshPartition::UCreateProperties>(this)
68 Вызывает AddToolPropertySource(CreateProperties)
69 Вызывает CreateProperties->RestoreProperties(this)
71 Если (!TargetWorld.IsValid() || !TargetWorld->GetWorldPartition())
73   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("MeshPartition_WorldPartitionRequired", "Mesh Partition requires World Partition to be enabled."), EToolMessageLevel::UserError)
78 Если (USceneComponent* TargetComponent = UE::ToolTarget::GetTargetSceneComponent(Target))
80   Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
81   Вызывает PreviewGeometry->CreateInWorld(TargetComponent->GetWorld(), TargetComponent->GetComponentTransform())
82   Записывает в SplitBounds значение FBox(UE::ToolTarget::GetDynamicMeshCopy(Target).GetBounds())
83   Вызывает CreateOrUpdatePreviewGeometry()
```

<a id="sym-266150"></a>

## UE::MeshPartition::UConvertTool::Setup::__anon301182f90102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 63 · function

```
UE::MeshPartition::UConvertTool::Setup::__anon301182f90102(FIntVector SectionLayout)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-266151"></a>

## UE::MeshPartition::UConvertTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 87 · function

```
void UE::MeshPartition::UConvertTool::OnTick(float DeltaTime)
```

AST · строки 87–103

```
89 Если (PreviewGeometry)
91   Если (bPreviewGeometryNeedsUpdate)
93     Вызывает CreateOrUpdatePreviewGeometry()
94     Записывает в bPreviewGeometryNeedsUpdate значение false
98   Если (USceneComponent* TargetComponent = UE::ToolTarget::GetTargetSceneComponent(Target))
100     Вызывает PreviewGeometry->SetTransform(TargetComponent->GetComponentTransform())
```

<a id="sym-266152"></a>

## UE::MeshPartition::UConvertTool::GetClampedSectionLayout

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 105 · function

```
FIntVector UE::MeshPartition::UConvertTool::GetClampedSectionLayout() const
```

AST · строки 105–108

```
107 Возвращает SplitProperties->SectionLayout.ComponentMax(FIntVector(1))
```

<a id="sym-266153"></a>

## UE::MeshPartition::UConvertTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 110 · function

```
void UE::MeshPartition::UConvertTool::CreateOrUpdatePreviewGeometry()
```

AST · строки 110–113

```
112 Вызывает CreatePreviewGridLines(SplitBounds, GetClampedSectionLayout(), TEXT("ConvertSectionLines"), PreviewGeometry)
```

<a id="sym-266154"></a>

## UE::MeshPartition::UConvertTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 115 · function

```
bool UE::MeshPartition::UConvertTool::CanAccept() const
```

AST · строки 115–123

```
117 Если (!TargetWorld.IsValid() || !TargetWorld->GetWorldPartition())
119   Возвращает false
122 Возвращает true
```

<a id="sym-266155"></a>

## UE::MeshPartition::UConvertTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 125 · function

```
void UE::MeshPartition::UConvertTool::Shutdown(EToolShutdownType InShutdownType)
```

AST · строки 125–209

```
127 Если (InShutdownType == EToolShutdownType::Accept)
129   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshPartitionConvertTransaction", "Convert to Mesh Partition"))
131   Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Target);
133   Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
134   Объявляет — TArray<UMaterialInterface*> Materials = MaterialSet.Materials;
136   Объявляет — const FTransform Transform = TargetActor->GetActorTransform();
137   Объявляет — AMeshPartition* MegaMesh = nullptr;
138   Объявляет — UMeshPartitionEditorComponent* MegaMeshEditorComponent = nullptr;
140   Если (CreateProperties->ExistingMegaMesh != nullptr)
142     Записывает в MegaMesh значение CreateProperties->ExistingMegaMesh
143     Записывает в MegaMeshEditorComponent значение Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent())
145     Объявляет — UMaterialInterface* MegaMeshMaterial = MegaMeshEditorComponent->GetDefinitionMaterial();
146     Если (MegaMeshMaterial != nullptr)
148       Вызывает Materials.Empty()
149       Вызывает Materials.Emplace(MegaMeshMaterial)
152   Иначе
154     Записывает в MegaMesh значение TargetWorld->SpawnActor<AMeshPartition>(AMeshPartition::StaticClass(), FTransform::Identity)
155     Записывает в MegaMeshEditorComponent значение NewObject<UMeshPartitionEditorComponent>(MegaMesh, UMeshPartitionEditorComponent::StaticClass(), TEXT("MegaMeshEditorComponent"), RF_Transactional)
156     Вызывает MegaMesh->SetMeshPartitionComponent(MegaMeshEditorComponent)
158     Если (CreateProperties->NewMegaMeshDefinition != nullptr)
160       Вызывает MegaMesh->SetMeshPartitionDefinition(CreateProperties->NewMegaMeshDefinition)
164   Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
165   Если (GetClampedSectionLayout().GetMax() > 1)
167     Записывает в SplitMeshes значение SplitMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
169   Иначе
171     Вызывает SplitMeshes.Add(MakeUnique<FDynamicMesh3>(UE::ToolTarget::GetDynamicMeshCopy(Target)))
174   Объявляет — TArray<FBox> TotalBounds;
175   Перебор — for (TUniquePtr<FDynamicMesh3>& SectionMesh : SplitMeshes)
178     Объявляет — FAxisAlignedBox3d Bounds = SectionMesh->GetBounds();
179     Объявляет — FVector Center = Bounds.Center();
181     Вызывает TotalBounds.Emplace(static_cast<FBox>(Bounds).TransformBy(Transform))
183     Объявляет — FTransform SectionToWorld = FTransform(Center);
184     Вызывает MeshTransforms::ApplyTransformInverse(*SectionMesh, SectionToWorld)
186     Записывает в SectionToWorld значение (CreateProperties->ExistingMegaMesh) ? SectionToWorld * Transform : SectionToWorld
187     Вызывает MegaMeshEditorComponent->SpawnBaseModifier(MoveTemp(*SectionMesh), Materials, SectionToWorld)
190   Если (!CreateProperties->ExistingMegaMesh)
192     Вызывает MegaMesh->SetActorTransform(Transform)
195   Вызывает MegaMeshEditorComponent->OnBoundsChanged(TotalBounds, EChangeType::StateChange)
197   Вызывает TargetWorld->DestroyActor(TargetActor)
199   Вызывает GetToolManager()->EndUndoTransaction()
202 Вызывает SplitProperties->SaveProperties(this)
203 Вызывает CreateProperties->SaveProperties(this)
205 Если (PreviewGeometry)
207   Вызывает PreviewGeometry->Disconnect()
```

<a id="sym-266156"></a>

## UE::MeshPartition::MeshPartition::UConvertTool::SplitMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 211 · function

```
TArray<TUniquePtr<FDynamicMesh3>> UE::MeshPartition::MeshPartition::UConvertTool::SplitMesh(const FDynamicMesh3 & InMesh) const
```

Границы Ctags · строки 211–259

```
213 Объявляет — FDynamicMesh3 EditMesh(InMesh);
215 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
216 Объявляет — int32 MaxSubObjectID = -1;
217 Объявляет — const FBox MeshBounds3d = FBox(EditMesh.GetBounds());
218 Объявляет — const FVector MeshBoundsSize = MeshBounds3d.GetSize();
219 Объявляет — const FIntVector Layout = GetClampedSectionLayout();
222 Вызывает EditMesh.EnableAttributes()
223 Объявляет — TDynamicMeshScalarTriangleAttribute<int32>* SubObjectIDs = new TDynamicMeshScalarTriangleAttribute<int32>(&EditMesh);
224 Вызывает SubObjectIDs->Initialize(0)
225 Вызывает EditMesh.Attributes()->AttachAttribute(TEXT("ObjectIndexAttribute"), SubObjectIDs)
228 Объявляет — const FVector3d AxisNormals[3] = { FVector3d(1.0, 0.0, 0.0), FVector3d(0.0, 1.0, 0.0), FVector3d(0.0, 0.0, 1.0) };
229 Цикл — for (int32 Axis = 0; Axis < 3; ++Axis)
231   Если (Layout[Axis] <= 1 || MeshBoundsSize[Axis] <= UE_DOUBLE_SMALL_NUMBER)
233     Переходит к следующей итерации — continue;
236   Объявляет — FVector3d SliceOffset = FVector3d::ZeroVector;
237   Записывает в SliceOffset[Axis] значение MeshBoundsSize[Axis] / Layout[Axis]
239   Цикл — for (FVector3d SlicePos = MeshBounds3d.Min + SliceOffset; SlicePos[Axis] < MeshBounds3d.Max[Axis]; SlicePos += SliceOffset)
242     Перебор — for (int32 TID : EditMesh.TriangleIndicesItr())
244       Записывает в MaxSubObjectID значение FMath::Max(MaxSubObjectID, SubObjectIDs->GetValue(TID))
247     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, AxisNormals[Axis]);
248     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectIDs, MaxSubObjectID + 1)
252 Объявляет — constexpr bool bSplitIfSingle = true;
253 Объявляет — const bool bWasSplit = FDynamicMeshEditor::SplitMesh(&EditMesh, SplitMeshes, bSplitIfSingle, [SubObjectIDs](int32 TID) { return SubObjectIDs->GetValue(TID); });
258 Возвращает SplitMeshes
```

<a id="sym-266157"></a>

## UE::MeshPartition::MeshPartition::UConvertTool::SplitMesh::__anon301182f90202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionConvertTool.cpp, строка 254 · function

```
UE::MeshPartition::MeshPartition::UConvertTool::SplitMesh::__anon301182f90202(int32 TID)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [SubObjectIDs]
255 Возвращает SubObjectIDs->GetValue(TID)
```

<a id="sym-266158"></a>

## UE::MeshPartition::MegaMeshCreateMeshToolHelpers::RemoveDuplicateSegments

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 59 · function

```
void UE::MeshPartition::MegaMeshCreateMeshToolHelpers::RemoveDuplicateSegments(TArray<FSegment3d> & InOutSegments)
```

AST · строки 59–133

```
61 Если (InOutSegments.Num() == 0)
63   Завершает вызов без значения
66 Объявляет — Geometry::TPointHashGrid3d<TPair<int32, int32>> VertexHashGrid(FMath::Max(0.1 * InOutSegments[0].Length(), 1.0), {-1, -1});
67 Вызывает VertexHashGrid.Reserve(InOutSegments.Num() * 2)
69 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < InOutSegments.Num(); ++SegmentIndex)
71   Вызывает VertexHashGrid.InsertPoint({ SegmentIndex, 0 }, InOutSegments[SegmentIndex].StartPoint())
72   Вызывает VertexHashGrid.InsertPoint({ SegmentIndex, 1 }, InOutSegments[SegmentIndex].EndPoint())
75 Объявляет — TArray<FSegment3d> UniqueSegments;
77 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < InOutSegments.Num(); ++SegmentIndex)
79   Объявляет — bool bFoundDuplicate = false;
81   Перебор — for (const FVector3d& QueryPoint : { InOutSegments[SegmentIndex].StartPoint(), InOutSegments[SegmentIndex].EndPoint() })
83     Объявляет — TArray<TPair<int32, int32>> NearbyVertices;
85     Вызывает VertexHashGrid.FindPointsInBall(QueryPoint, UE_KINDA_SMALL_NUMBER, [&InOutSegments, &QueryPoint](const TPair<int32, int32>& Other) -> double { if (Other.Value == 0) { return FVector3d::DistSquared(InOutSegments[Other.Key].StartPoint(), QueryPoint); } else { return FVector3d::DistSquared(InOutSegments[Other.Key].EndPoint(), QueryPoint); } }, NearbyVertices)
99     Перебор — for (const TPair<int32, int32>& NearbyVertex : NearbyVertices)
101       Если (NearbyVertex.Key == SegmentIndex)
103         Переходит к следующей итерации — continue;
106       Объявляет — const FSegment3d& SegmentA = InOutSegments[SegmentIndex];
108       Объявляет — const int32 OtherSegmentIndex = NearbyVertex.Key;
109       Объявляет — const FSegment3d& SegmentB = InOutSegments[OtherSegmentIndex];
111       Если (SegmentA.Extent == SegmentB.Extent && (SegmentA.Direction.Equals(SegmentB.Direction, UE_SMALL_NUMBER) || SegmentA.Direction.Equals(-SegmentB.Direction, UE_SMALL_NUMBER)) && (SegmentA.Center.Equals(SegmentB.Center, UE_SMALL_NUMBER)))
115         Записывает в bFoundDuplicate значение true
116         Выходит из ближайшего цикла или switch — break;
120     Если (bFoundDuplicate)
122       Выходит из ближайшего цикла или switch — break;
126   Если (!bFoundDuplicate)
128     Вызывает UniqueSegments.Add(InOutSegments[SegmentIndex])
132 Записывает в InOutSegments значение MoveTemp(UniqueSegments)
```

<a id="sym-266159"></a>

## UE::MeshPartition::MegaMeshCreateMeshToolHelpers::RemoveDuplicateSegments::__anone8ce7ef90102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 87 · function

```
double UE::MeshPartition::MegaMeshCreateMeshToolHelpers::RemoveDuplicateSegments::__anone8ce7ef90102(const TPair<int32, int32>& Other)
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [&InOutSegments, &QueryPoint]
88 Если (Other.Value == 0)
90   Возвращает FVector3d::DistSquared(InOutSegments[Other.Key].StartPoint(), QueryPoint)
92 Иначе
94   Возвращает FVector3d::DistSquared(InOutSegments[Other.Key].EndPoint(), QueryPoint)
```

<a id="sym-266160"></a>

## UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 137 · function

```
FInt32Point UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInSections() const
```

AST · строки 137–155

```
139 Объявляет — FInt32Point Resolution(1,1);
141 Если (SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Automatic)
143   Записывает в Resolution значение MeshPartition::FRectangleGeneratorUtils::ComputeSectionResolution(MeshResolution, MaxTrianglesPerSection)
146 Если (SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
148   Если (SectionLayout.X > 0 && SectionLayout.Y > 0)
150     Записывает в Resolution значение SectionLayout
154 Возвращает Resolution
```

<a id="sym-266161"></a>

## UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInQuads

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 157 · function

```
FInt32Point UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInQuads() const
```

AST · строки 157–174

```
159 Объявляет — FInt32Point QuadResolution(0);
161 Если (SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Automatic)
163   Записывает в QuadResolution значение MeshResolution
165 Иначе
165   Если (SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
167     Если (SectionsResolution.X > 0 && SectionsResolution.Y > 0 && SectionLayout.X > 0 && SectionLayout.Y > 0)
169       Записывает в QuadResolution значение FInt32Point(SectionsResolution.X * SectionLayout.X, SectionsResolution.Y * SectionLayout.Y)
173 Возвращает QuadResolution
```

<a id="sym-266162"></a>

## UE::MeshPartition::ULocationVolumesProperties::GetLocationVolumesResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 176 · function

```
FInt32Point UE::MeshPartition::ULocationVolumesProperties::GetLocationVolumesResolution() const
```

AST · строки 176–179

```
178 Возвращает bCreateLocationVolumes ? LocationVolumesResolution : FInt32Point{ 0 }
```

<a id="sym-266163"></a>

## UE::MeshPartition::UCreateMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 184 · function

```
bool UE::MeshPartition::UCreateMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–187

```
186 Возвращает true
```

<a id="sym-266164"></a>

## UE::MeshPartition::UCreateMeshToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 189 · function

```
UInteractiveTool * UE::MeshPartition::UCreateMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 189–202

```
191 Объявляет — MeshPartition::UCreateMeshTool* NewTool = nullptr;
192 Выбор ветви — switch (ShapeType)
194   Ветка EMakeMeshShapeType::Rectangle
195     Записывает в NewTool значение NewObject<MeshPartition::UCreateRectangleMeshTool>(SceneState.ToolManager)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
198     Выходит из ближайшего цикла или switch — break;
200 Вызывает NewTool->SetWorld(SceneState.World)
201 Возвращает NewTool
```

<a id="sym-266165"></a>

## UE::MeshPartition::UCreateMeshTool::SetWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 204 · function

```
void UE::MeshPartition::UCreateMeshTool::SetWorld(UWorld * InWorld)
```

Выполняет присваивание World из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в World значение InWorld
```

<a id="sym-266166"></a>

## UE::MeshPartition::UCreateMeshTool::UCreateMeshTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 209 · function

```
UE::MeshPartition::UCreateMeshTool::UCreateMeshTool(const FObjectInitializer &)
```

AST · строки 209–214

```
211 Записывает в PlacementProperties значение CreateDefaultSubobject<MeshPartition::UPlacementProperties>(TEXT("PlacementProperties"))
213 Вызывает PlacementProperties->ClearFlags(RF_Transactional)
```

<a id="sym-266167"></a>

## UE::MeshPartition::UCreateMeshTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 216 · function

```
bool UE::MeshPartition::UCreateMeshTool::CanAccept() const
```

AST · строки 216–224

```
218 Если (!World || !World->GetWorldPartition())
220   Возвращает false
223 Возвращает CurrentState == EState::AdjustingSettings
```

<a id="sym-266168"></a>

## UE::MeshPartition::UCreateMeshTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 226 · function

```
void UE::MeshPartition::UCreateMeshTool::Setup()
```

AST · строки 226–353

```
228 Вызывает USingleClickTool::Setup()
230 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
231 Вызывает HoverBehavior->Initialize(this)
232 Вызывает AddInputBehavior(HoverBehavior)
234 Записывает в CreateRectangleProperties значение NewObject<MeshPartition::UCreateRectangleToolProperties>(this)
235 Вызывает AddToolPropertySource(CreateRectangleProperties)
236 Вызывает CreateRectangleProperties->RestoreProperties(this)
237 Вызывает CreateRectangleProperties->WatchProperty(CreateRectangleProperties->SectionsGeneration, [this](MeshPartition::ECreateRectangleSectionsGenerationMode Mode) { if (Mode == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit) { CreateRectangleProperties->CachedMeshResolution = CreateRectangleProperties->MeshResolution; CreateRectangleProperties->MeshResolution = CreateRectangleProperties->ComputeMeshResolutionInQuads(); } else if (Mode == MeshPartition::ECreateRectangleSectionsGenerationMode::Automatic) { const FInt32Point& CachedRes = CreateRectangleProperties->CachedMeshResolution; if (CachedRes.X > 0 && CachedRes.Y > 0) { CreateRectangleProperties->MeshResolution = CachedRes; } } UpdatePreview(); })
256 Вызывает CreateRectangleProperties->WatchProperty(CreateRectangleProperties->SectionLayout, [this](FInt32Point) { FInt32Point& Layout = CreateRectangleProperties->SectionLayout; if (Layout.X < 1) Layout.X = 1; if (Layout.Y < 1) Layout.Y = 1; if (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit) { CreateRectangleProperties->MeshResolution = CreateRectangleProperties->ComputeMeshResolutionInQuads(); } UpdatePreview(); })
270 Вызывает CreateRectangleProperties->WatchProperty(CreateRectangleProperties->SectionsResolution, [this](FInt32Point) { FInt32Point& Resolution = CreateRectangleProperties->SectionsResolution; if (Resolution.X < 1) Resolution.X = 1; if (Resolution.Y < 1) Resolution.Y = 1; if (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit) { CreateRectangleProperties->MeshResolution = CreateRectangleProperties->ComputeMeshResolutionInQuads(); } UpdatePreview(); })
285 Вызывает AddToolPropertySource(PlacementProperties)
287 Вызывает PlacementProperties->WatchProperty(PlacementProperties->TargetSurface, [this](MeshPartition::ECreateMeshPlacementType) { UpdateTargetSurface(); })
291 Вызывает PlacementProperties->WatchProperty(PlacementProperties->bSnapToExistingMegaMesh, [this](bool) { UpdatePreview(); InitSnapTarget(); })
296 Вызывает PlacementProperties->WatchProperty(PlacementProperties->CornerThresholdDegrees, [this](float) { UpdatePreview(); InitSnapTarget(); })
303 Вызывает PlacementProperties->RestoreProperties(this)
306 Записывает в MegaMeshCreateProperties значение NewObject<MeshPartition::UCreateProperties>(this)
307 Вызывает MegaMeshCreateProperties->WatchProperty( MegaMeshCreateProperties->ExistingMegaMesh, [this](TObjectPtr<AMeshPartition> NewPtr) { UpdatePreview(); InitSnapTarget(); })
313 Вызывает AddToolPropertySource( MegaMeshCreateProperties)
314 Вызывает MegaMeshCreateProperties->RestoreProperties(this)
318 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
319 Вызывает PreviewMesh->CreateInWorld(World.Get(), FTransform::Identity)
320 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
321 Вызывает PreviewMesh->SetVisible(false)
324 Объявляет — UTransformProxy* TransformProxy = NewObject<UTransformProxy>(this);
325 Вызывает TransformProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform NewTransform) { FTransform SnappedTransform = NewTransform; if ( MegaMeshCreateProperties->ExistingMegaMesh && PlacementProperties->bSnapToExistingMegaMesh) { FVector3d SnapOffsetVector; if (SnapPreviewMeshToExisting(SnappedTransform, SnapOffsetVector)) { SnappedTransform.AddToTranslation(SnapOffsetVector); } } PreviewMesh->SetTransform(SnappedTransform); })
342 Записывает в Gizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
344 Вызывает Gizmo->SetActiveTarget(TransformProxy, GetToolManager())
346 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
347 Вызывает DragAlignmentMechanic->Setup(this)
348 Вызывает DragAlignmentMechanic->AddToGizmo(Gizmo)
350 Вызывает UpdatePreview()
351 Вызывает SetState(EState::PlacingPrimitive)
352 Вызывает UpdateDisplayMessage()
```

<a id="sym-266169"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 238 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90202(MeshPartition::ECreateRectangleSectionsGenerationMode Mode)
```

Лямбда AST · строки 238–254

```
237 Захват лямбды — [this]
239 Если (Mode == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
241   Записывает в CreateRectangleProperties->CachedMeshResolution значение CreateRectangleProperties->MeshResolution
242   Записывает в CreateRectangleProperties->MeshResolution значение CreateRectangleProperties->ComputeMeshResolutionInQuads()
244 Иначе
244   Если (Mode == MeshPartition::ECreateRectangleSectionsGenerationMode::Automatic)
246     Объявляет — const FInt32Point& CachedRes = CreateRectangleProperties->CachedMeshResolution;
247     Если (CachedRes.X > 0 && CachedRes.Y > 0)
249       Записывает в CreateRectangleProperties->MeshResolution значение CachedRes
253 Вызывает UpdatePreview()
```

<a id="sym-266170"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 257 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90302(FInt32Point)
```

Лямбда AST · строки 257–268

```
256 Захват лямбды — [this]
258 Объявляет — FInt32Point& Layout = CreateRectangleProperties->SectionLayout;
260 Если (Layout.X < 1)
260   Записывает в Layout.X значение 1
261 Если (Layout.Y < 1)
261   Записывает в Layout.Y значение 1
263 Если (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
265   Записывает в CreateRectangleProperties->MeshResolution значение CreateRectangleProperties->ComputeMeshResolutionInQuads()
267 Вызывает UpdatePreview()
```

<a id="sym-266171"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 271 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90402(FInt32Point)
```

Лямбда AST · строки 271–282

```
270 Захват лямбды — [this]
272 Объявляет — FInt32Point& Resolution = CreateRectangleProperties->SectionsResolution;
274 Если (Resolution.X < 1)
274   Записывает в Resolution.X значение 1
275 Если (Resolution.Y < 1)
275   Записывает в Resolution.Y значение 1
277 Если (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
279   Записывает в CreateRectangleProperties->MeshResolution значение CreateRectangleProperties->ComputeMeshResolutionInQuads()
281 Вызывает UpdatePreview()
```

<a id="sym-266172"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 288 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90502(MeshPartition::ECreateMeshPlacementType)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [this]
289 Вызывает UpdateTargetSurface()
```

<a id="sym-266173"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 292 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90602(bool)
```

Лямбда AST · строки 292–295

```
291 Захват лямбды — [this]
293 Вызывает UpdatePreview()
294 Вызывает InitSnapTarget()
```

<a id="sym-266174"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90702

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 297 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90702(float)
```

Лямбда AST · строки 297–300

```
296 Захват лямбды — [this]
298 Вызывает UpdatePreview()
299 Вызывает InitSnapTarget()
```

<a id="sym-266175"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90802

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 308 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90802(TObjectPtr<AMeshPartition> NewPtr)
```

Лямбда AST · строки 308–311

```
307 Захват лямбды — [this]
309 Вызывает UpdatePreview()
310 Вызывает InitSnapTarget()
```

<a id="sym-266176"></a>

## UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90902

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 326 · function

```
UE::MeshPartition::UCreateMeshTool::Setup::__anone8ce7ef90902(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 326–338

```
325 Захват лямбды — [this]
327 Объявляет — FTransform SnappedTransform = NewTransform;
328 Если ( MegaMeshCreateProperties->ExistingMegaMesh && PlacementProperties->bSnapToExistingMegaMesh)
330   Объявляет — FVector3d SnapOffsetVector;
331   Если (SnapPreviewMeshToExisting(SnappedTransform, SnapOffsetVector))
333     Вызывает SnappedTransform.AddToTranslation(SnapOffsetVector)
337 Вызывает PreviewMesh->SetTransform(SnappedTransform)
```

<a id="sym-266177"></a>

## UE::MeshPartition::UCreateMeshTool::SetState

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 355 · function

```
void UE::MeshPartition::UCreateMeshTool::SetState(EState NewState)
```

AST · строки 355–379

```
357 Записывает в CurrentState значение NewState
359 Объявляет — bool bGizmoActive = (CurrentState == EState::AdjustingSettings);
360 Вызывает Gizmo->SetVisibility(bGizmoActive && PlacementProperties->bShowGizmo)
361 Записывает в PlacementProperties->bShowGizmoOptions значение bGizmoActive
362 Вызывает NotifyOfPropertyChangeByTool(PlacementProperties)
364 Если (CurrentState == EState::PlacingPrimitive)
366   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAddPrimitiveTool", "This Tool creates new shapes. Click in the scene to choose initial placement of mesh."), EToolMessageLevel::UserNotification)
370 Иначе
373   Вызывает Gizmo->ReinitializeGizmoTransform(PreviewMesh->GetTransform())
375   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAddPrimitiveTool2", "Alter shape settings in the detail panel or modify placement with gizmo, then accept the tool."), EToolMessageLevel::UserNotification)
```

<a id="sym-266178"></a>

## UE::MeshPartition::UCreateMeshTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 382 · function

```
void UE::MeshPartition::UCreateMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 382–408

```
384 Если (ShutdownType == EToolShutdownType::Accept)
386   Вызывает GenerateAsset()
389 Вызывает DragAlignmentMechanic->Shutdown()
390 Записывает в DragAlignmentMechanic значение nullptr
391 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
392 Записывает в Gizmo значение nullptr
394 Вызывает PreviewMesh->SetVisible(false)
395 Вызывает PreviewMesh->Disconnect()
396 Записывает в PreviewMesh значение nullptr
400 Если (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
402   Записывает в CreateRectangleProperties->MeshResolution значение CreateRectangleProperties->CachedMeshResolution
405 Вызывает CreateRectangleProperties->SaveProperties(this)
406 Вызывает PlacementProperties->SaveProperties(this)
407 Вызывает MegaMeshCreateProperties->SaveProperties(this)
```

<a id="sym-266179"></a>

## UE::MeshPartition::UCreateMeshTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 410 · function

```
void UE::MeshPartition::UCreateMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 410–432

```
412 Вызывает DragAlignmentMechanic->Render(RenderAPI)
414 Если (PlacementProperties->bSnapToExistingMegaMesh && PlacementProperties->bDrawSnapTargets)
416   Перебор — for (const FSegment3d& Seg : SnapTargetSegments)
418     Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine(Seg.StartPoint(), Seg.EndPoint(), FLinearColor::Green, SDPG_World)
420   Если (PreviewMesh)
422     Объявляет — const FTransform PreviewTransform = PreviewMesh->GetTransform();
423     Перебор — for (const FSegment3d& Segment : PreviewBoundarySegments)
425       Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine(PreviewTransform.TransformPosition(Segment.StartPoint()), PreviewTransform.TransformPosition(Segment.EndPoint()), FLinearColor::Yellow, SDPG_World)
```

<a id="sym-266180"></a>

## UE::MeshPartition::UCreateMeshTool::InitSnapTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 434 · function

```
void UE::MeshPartition::UCreateMeshTool::InitSnapTarget()
```

AST · строки 434–483

```
436 Вызывает SnapTargetSegments.Reset()
438 Если (PlacementProperties->bSnapToExistingMegaMesh && MegaMeshCreateProperties->ExistingMegaMesh != nullptr)
440   Если (const UMeshPartitionEditorComponent* const EditorComponent = Cast<UMeshPartitionEditorComponent>( MegaMeshCreateProperties->ExistingMegaMesh->GetMeshPartitionComponent()))
443     Объявляет — const TArray<MeshPartition::UModifierComponent*> MeshProviders = EditorComponent->GetModifiersFiltered([](const MeshPartition::UModifierComponent* Component) -> bool { return Component->IsA<MeshPartition::UMeshProviderModifier>(); });
448     Перебор — for (const MeshPartition::UModifierComponent* const Component : MeshProviders)
450       Если (const MeshPartition::UMeshProviderModifier* const MeshProvider = Cast<MeshPartition::UMeshProviderModifier>(Component))
452         Объявляет — const FDynamicMesh3* const SnapTargetMesh = MeshProvider->GetMesh();
453         Объявляет — const FTransform SnapTargetMeshTransform = MeshProvider->GetComponentTransform();
455         Объявляет — constexpr bool bAutoCompute = false;
456         Объявляет — Geometry::FMeshBoundaryLoops BoundaryLoops(SnapTargetMesh, bAutoCompute);
457         Записывает в BoundaryLoops.bOnlyComputeSpans значение true
458         Вызывает BoundaryLoops.Compute()
460         Перебор — for (const FEdgeSpan& Span : BoundaryLoops.Spans)
462           Объявляет — TArray<FEdgeSpan> CurrentNewSpans;
463           Вызывает Span.GetSubspansByAngle(PlacementProperties->CornerThresholdDegrees, 1, CurrentNewSpans)
465           Перебор — for (const FEdgeSpan& NewSpan : CurrentNewSpans)
467             Объявляет — const FSegment3d NewSegment(SnapTargetMeshTransform.TransformPosition(SnapTargetMesh->GetVertex(NewSpan.Vertices[0])), SnapTargetMeshTransform.TransformPosition(SnapTargetMesh->GetVertex(NewSpan.Vertices.Last())));
470             Вызывает SnapTargetSegments.Add(NewSegment)
477     Вызывает MegaMeshCreateMeshToolHelpers::RemoveDuplicateSegments(SnapTargetSegments)
479     Записывает в SnapTargetSegmentSpatial значение MakeUnique<FSegmentTree3>()
480     Вызывает SnapTargetSegmentSpatial->Build(SnapTargetSegments)
```

<a id="sym-266181"></a>

## UE::MeshPartition::UCreateMeshTool::InitSnapTarget::__anone8ce7ef90a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 444 · function

```
bool UE::MeshPartition::UCreateMeshTool::InitSnapTarget::__anone8ce7ef90a02(const MeshPartition::UModifierComponent* Component)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — []
445 Возвращает Component->IsA<MeshPartition::UMeshProviderModifier>()
```

<a id="sym-266182"></a>

## UE::MeshPartition::UCreateMeshTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 486 · function

```
void UE::MeshPartition::UCreateMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 486–510

```
491 Если (PreviewMesh)
493   Вызывает UpdatePreview()
496 Если (Gizmo)
498   Вызывает Gizmo->SetVisibility(CurrentState == EState::AdjustingSettings && PlacementProperties->bShowGizmo)
501 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCreateProperties, ExistingMegaMesh)))
503   Записывает в PlacementProperties->bEnableSnapOptions значение ( MegaMeshCreateProperties->ExistingMegaMesh != nullptr)
504   Вызывает NotifyOfPropertyChangeByTool(PlacementProperties)
506   Вызывает InitSnapTarget()
509 Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-266183"></a>

## UE::MeshPartition::UCreateMeshTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 515 · function

```
FInputRayHit UE::MeshPartition::UCreateMeshTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 515–520

```
517 Объявляет — FInputRayHit Result(0);
518 Записывает в Result.bHit значение (CurrentState == EState::PlacingPrimitive)
519 Возвращает Result
```

<a id="sym-266184"></a>

## UE::MeshPartition::UCreateMeshTool::OnBeginHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 522 · function

```
void UE::MeshPartition::UCreateMeshTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление UpdatePreviewPosition с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает UpdatePreviewPosition(DevicePos)
```

<a id="sym-266185"></a>

## UE::MeshPartition::UCreateMeshTool::OnUpdateHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 527 · function

```
bool UE::MeshPartition::UCreateMeshTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 527–531

```
529 Вызывает UpdatePreviewPosition(DevicePos)
530 Возвращает true
```

<a id="sym-266186"></a>

## UE::MeshPartition::UCreateMeshTool::OnEndHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 533 · function

```
void UE::MeshPartition::UCreateMeshTool::OnEndHover()
```

AST · строки 533–536

```
534 Пустое тело функции.
```

<a id="sym-266187"></a>

## UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 539 · function

```
bool UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting(const FTransform & ShapeTransform,FVector3d & OutSnapOffset) const
```

AST · строки 539–598

```
541 Объявляет — auto SegmentSegmentDistance = [](const FSegment3d& SegmentA, const FSegment3d& SegmentB, FVector3d& OutSeparationVector) -> double { FVector3d ClosestOnA; FVector3d ClosestOnB; FMath::SegmentDistToSegmentSafe(SegmentA.StartPoint(), SegmentA.EndPoint(), SegmentB.StartPoint(), SegmentB.EndPoint(), ClosestOnA, ClosestOnB); OutSeparationVector = ClosestOnA - ClosestOnB; return OutSeparationVector.Length(); };
550 Объявляет — double MinDist = UE_BIG_NUMBER;
551 Объявляет — FVector3d MinSeparationVector = FVector3d::Zero();
556 Цикл — for (int32 PreviewSegmentID = 0; PreviewSegmentID < PreviewBoundarySegments.Num(); ++PreviewSegmentID)
558   Объявляет — const FSegment3d RawPreviewSegment = PreviewBoundarySegments[PreviewSegmentID];
559   Объявляет — const FVector3d PSA = ShapeTransform.TransformPosition(RawPreviewSegment.StartPoint());
560   Объявляет — const FVector3d PSB = ShapeTransform.TransformPosition(RawPreviewSegment.EndPoint());
561   Объявляет — const FSegment3d PreviewSegment(PSA, PSB);
563   Если (SnapTargetSegmentSpatial)
565     Объявляет — const double AlignmentDotProductThreshold = FMath::Cos(FMath::DegreesToRadians(PlacementProperties->AlignmentThreshold));
567     Объявляет — auto EdgeFilter = [&PreviewSegment, AlignmentDotProductThreshold, this](int SegmentIndex) -> bool { const double DotProduct = PreviewSegment.Direction.Dot(SnapTargetSegments[SegmentIndex].Direction); return (FMath::Abs(DotProduct) >= AlignmentDotProductThreshold); };
572     Объявляет — IMeshSpatial::FQueryOptions Options;
573     Записывает в Options.TriangleFilterF значение EdgeFilter
574     Объявляет — FSegmentTree3::FSegment QueryResult;
575     Если (SnapTargetSegmentSpatial->FindNearestSegment(PreviewSegment.Center, QueryResult, Options))
577       Объявляет — FVector3d Separation;
578       Объявляет — const double CurrDist = SegmentSegmentDistance(QueryResult.Segment, PreviewSegment, Separation);
580       Если (CurrDist < MinDist)
582         Записывает в MinDist значение CurrDist
583         Записывает в MinSeparationVector значение Separation
591 Если (MinDist < PlacementProperties->DistanceThreshold)
593   Записывает в OutSnapOffset значение MinSeparationVector
594   Возвращает true
597 Возвращает false
```

<a id="sym-266188"></a>

## UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting::__anone8ce7ef90b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 542 · function

```
double UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting::__anone8ce7ef90b02(const FSegment3d& SegmentA, const FSegment3d& SegmentB, FVector3d& OutSeparationVector)
```

Лямбда AST · строки 542–548

```
541 Захват лямбды — []
543 Объявляет — FVector3d ClosestOnA;
544 Объявляет — FVector3d ClosestOnB;
545 Вызывает FMath::SegmentDistToSegmentSafe(SegmentA.StartPoint(), SegmentA.EndPoint(), SegmentB.StartPoint(), SegmentB.EndPoint(), ClosestOnA, ClosestOnB)
546 Записывает в OutSeparationVector значение ClosestOnA - ClosestOnB
547 Возвращает OutSeparationVector.Length()
```

<a id="sym-266189"></a>

## UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting::__anone8ce7ef90c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 568 · function

```
bool UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting::__anone8ce7ef90c02(int SegmentIndex)
```

Лямбда AST · строки 568–571

```
567 Захват лямбды — [&PreviewSegment, AlignmentDotProductThreshold, this]
569 Объявляет — const double DotProduct = PreviewSegment.Direction.Dot(SnapTargetSegments[SegmentIndex].Direction);
570 Возвращает (FMath::Abs(DotProduct) >= AlignmentDotProductThreshold)
```

<a id="sym-266190"></a>

## UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 601 · function

```
void UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition(const FInputDeviceRay & DeviceClickPos)
```

AST · строки 601–698

```
603 Объявляет — FRay ClickPosWorldRay = DeviceClickPos.WorldRay;
606 Объявляет — bool bHit = false;
608 Объявляет — auto RaycastPlaneWithFallback = [](const FVector3d& Origin, const FVector3d& Direction, const FPlane& Plane, double FallbackDistance = 1000) -> FVector3d { double IntersectTime = FMath::RayPlaneIntersectionParam(Origin, Direction, Plane); if (IntersectTime < 0 || !FMath::IsFinite(IntersectTime)) { IntersectTime = FallbackDistance; } return Origin + Direction * IntersectTime; };
618 Объявляет — FPlane DrawPlane(FVector::ZeroVector, FVector(0, 0, 1));
619 Если (PlacementProperties->TargetSurface == MeshPartition::ECreateMeshPlacementType::GroundPlane)
621   Объявляет — FVector3d DrawPlanePos = RaycastPlaneWithFallback(ClickPosWorldRay.Origin, ClickPosWorldRay.Direction, DrawPlane);
622   Записывает в bHit значение true
623   Записывает в ShapeFrame значение FFrame3d(DrawPlanePos)
625 Иначе
625   Если (PlacementProperties->TargetSurface == MeshPartition::ECreateMeshPlacementType::OnScene)
628     Объявляет — FHitResult Result;
629     Записывает в bHit значение ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, ClickPosWorldRay)
630     Если (bHit)
632       Объявляет — FVector3d Normal = (FVector3d)Result.ImpactNormal;
633       Если (!PlacementProperties->bAlignToNormal)
635         Записывает в Normal значение FVector3d::UnitZ()
637       Записывает в ShapeFrame значение FFrame3d((FVector3d)Result.ImpactPoint, Normal)
638       Вызывает ShapeFrame.ConstrainedAlignPerpAxes()
640     Иначе
643       Объявляет — FVector3d DrawPlanePos = RaycastPlaneWithFallback(ClickPosWorldRay.Origin, ClickPosWorldRay.Direction, DrawPlane);
644       Записывает в bHit значение true
645       Записывает в ShapeFrame значение FFrame3d(DrawPlanePos)
648   Иначе
650     Записывает в bHit значение true
651     Записывает в ShapeFrame значение FFrame3d()
655 Объявляет — bool bSnapped = false;
656 Если (PlacementProperties->bSnapToExistingMegaMesh && MegaMeshCreateProperties->ExistingMegaMesh)
658   Объявляет — FVector3d SnapOffsetVector;
659   Если (SnapPreviewMeshToExisting(ShapeFrame.ToFTransform(), SnapOffsetVector))
661     Записывает в bSnapped значение true
662     Обновляет ShapeFrame.Origin операцией += с SnapOffsetVector
666 Если (!bSnapped)
669   Объявляет — USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GetToolManager());
670   Если (SnapManager)
672     Объявляет — FSceneSnapQueryRequest Request;
673     Записывает в Request.RequestType значение ESceneSnapQueryType::Position
674     Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
675     Записывает в Request.Position значение (FVector)ShapeFrame.Origin
676     Объявляет — TArray<FSceneSnapQueryResult> Results;
677     Если (SnapManager->ExecuteSceneSnapQuery(Request, Results))
679       Записывает в ShapeFrame.Origin значение (FVector3d)Results[0].Position
683   Если (PlacementProperties->Rotation != 0)
685     Вызывает ShapeFrame.Rotate(FQuaterniond(ShapeFrame.Z(), PlacementProperties->Rotation, true))
689 Если (bHit)
691   Вызывает PreviewMesh->SetVisible(true)
692   Вызывает PreviewMesh->SetTransform(ShapeFrame.ToFTransform())
694 Иначе
696   Вызывает PreviewMesh->SetVisible(false)
```

<a id="sym-266191"></a>

## UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition::__anone8ce7ef90d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 609 · function

```
FVector3d UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition::__anone8ce7ef90d02(const FVector3d& Origin, const FVector3d& Direction, const FPlane& Plane, double FallbackDistance = 1000)
```

Лямбда AST · строки 609–616

```
608 Захват лямбды — []
610 Объявляет — double IntersectTime = FMath::RayPlaneIntersectionParam(Origin, Direction, Plane);
611 Если (IntersectTime < 0 || !FMath::IsFinite(IntersectTime))
613   Записывает в IntersectTime значение FallbackDistance
615 Возвращает Origin + Direction * IntersectTime
```

<a id="sym-266192"></a>

## UE::MeshPartition::UCreateMeshTool::UpdatePreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 700 · function

```
void UE::MeshPartition::UCreateMeshTool::UpdatePreview()
```

AST · строки 700–748

```
702 Объявляет — FDynamicMesh3 NewMesh;
703 Вызывает GeneratePreviewMesh(&NewMesh)
705 Вызывает FaceGroupUtil::SetGroupID(NewMesh, 0)
708 Объявляет — const FAxisAlignedBox3d Bounds = NewMesh.GetBounds(true);
709 Объявляет — FVector3d TargetOrigin = ShouldCenterXY() ? Bounds.Center() : FVector3d(0.);
711 Перебор — for (const int Vid : NewMesh.VertexIndicesItr())
713   Объявляет — FVector3d Pos = NewMesh.GetVertex(Vid);
714   Обновляет Pos операцией -= с TargetOrigin
715   Вызывает NewMesh.SetVertex(Vid, Pos)
718 Вызывает PreviewMesh->UpdatePreview(&NewMesh)
720 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
721 Объявляет — const bool CalculateTangentsSuccessful = PreviewMesh->CalculateTangents();
722 Вызывает checkSlow(CalculateTangentsSuccessful)
723 Вызывает PreviewMesh->SetVisible(true)
725 Если (PlacementProperties->bSnapToExistingMegaMesh && MegaMeshCreateProperties->ExistingMegaMesh)
728   Вызывает PreviewBoundarySegments.Reset()
730   Объявляет — constexpr bool bAutoCompute = false;
731   Объявляет — Geometry::FMeshBoundaryLoops BoundaryLoops(PreviewMesh->GetMesh(), bAutoCompute);
732   Записывает в BoundaryLoops.bOnlyComputeSpans значение true
733   Вызывает BoundaryLoops.Compute()
735   Перебор — for (const FEdgeSpan& Span : BoundaryLoops.Spans)
737     Объявляет — TArray<FEdgeSpan> CurrentNewSpans;
738     Вызывает Span.GetSubspansByAngle(PlacementProperties->CornerThresholdDegrees, 4, CurrentNewSpans)
740     Перебор — for (const FEdgeSpan& NewSpan : CurrentNewSpans)
742       Вызывает PreviewBoundarySegments.Add({ PreviewMesh->GetMesh()->GetVertex(NewSpan.Vertices[0]), PreviewMesh->GetMesh()->GetVertex(NewSpan.Vertices.Last()) })
746 Вызывает UpdateDisplayMessage()
```

<a id="sym-266193"></a>

## UE::MeshPartition::UCreateMeshTool::UpdateDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 750 · function

```
void UE::MeshPartition::UCreateMeshTool::UpdateDisplayMessage() const
```

AST · строки 750–767

```
752 Объявляет — UInteractiveToolManager* Manager = GetToolManager();
755 Если (!World || !World->GetWorldPartition())
757   Вызывает Manager->DisplayMessage( LOCTEXT("MeshPartition_WorldPartitionRequired", "Mesh Partition requires World Partition to be enabled."), EToolMessageLevel::UserError)
760   Завершает вызов без значения
763 Объявляет — FText Message;
764 Вызывает BuildDisplayMessage(Message)
766 Вызывает Manager->DisplayMessage(Message, EToolMessageLevel::UserWarning)
```

<a id="sym-266194"></a>

## UE::MeshPartition::UCreateMeshTool::UpdateTargetSurface

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 769 · function

```
void UE::MeshPartition::UCreateMeshTool::UpdateTargetSurface()
```

AST · строки 769–785

```
771 Если (PlacementProperties->TargetSurface == MeshPartition::ECreateMeshPlacementType::AtOrigin)
774   Объявляет — const FInputDeviceRay DefaultRay = FInputDeviceRay();
775   Вызывает UpdatePreviewPosition(DefaultRay)
777   Вызывает SetState(EState::AdjustingSettings)
778   Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FStateChange>(PreviewMesh->GetTransform()), LOCTEXT("PlaceMeshTransaction", "Place Mesh"))
781 Иначе
783   Вызывает SetState(EState::PlacingPrimitive)
```

<a id="sym-266195"></a>

## UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 789 · function

```
bool UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusBox()
```

Результат определяет оператор != для левого операнда PreviewMesh и правого операнда nullptr.

AST · строки 789–792

```
791 Возвращает PreviewMesh != nullptr
```

<a id="sym-266196"></a>

## UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 794 · function

```
FBox UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusBox()
```

AST · строки 794–804

```
796 Если (PreviewMesh)
798   Если (UPrimitiveComponent* Component = PreviewMesh->GetRootComponent())
800     Возвращает Component->Bounds.GetBox()
803 Возвращает FBox()
```

<a id="sym-266197"></a>

## UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusPoint

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 806 · function

```
bool UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusPoint()
```

Результат определяет оператор != для левого операнда PreviewMesh и правого операнда nullptr.

AST · строки 806–810

```
808 Возвращает PreviewMesh != nullptr
```

<a id="sym-266198"></a>

## UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusPoint

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 812 · function

```
bool UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 812–824

```
814 Если (PreviewMesh)
816   Объявляет — FHitResult HitResult;
817   Если (PreviewMesh->FindRayIntersection(WorldRay, HitResult))
819     Записывает в PointOut значение HitResult.ImpactPoint
820     Возвращает true
823 Возвращает false
```

<a id="sym-266199"></a>

## UE::MeshPartition::UCreateMeshTool::IsHitByClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 827 · function

```
FInputRayHit UE::MeshPartition::UCreateMeshTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 827–832

```
829 Объявляет — FInputRayHit Result(0);
830 Записывает в Result.bHit значение (CurrentState == EState::PlacingPrimitive)
831 Возвращает Result
```

<a id="sym-266200"></a>

## UE::MeshPartition::UCreateMeshTool::OnClicked

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 834 · function

```
void UE::MeshPartition::UCreateMeshTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 834–845

```
836 Если (!ensure(CurrentState == EState::PlacingPrimitive))
838   Завершает вызов без значения
841 Вызывает UpdatePreviewPosition(ClickPos)
842 Вызывает SetState(EState::AdjustingSettings)
843 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FStateChange>(PreviewMesh->GetTransform()), LOCTEXT("PlaceMeshTransaction", "Place Mesh"))
```

<a id="sym-266201"></a>

## UE::MeshPartition::UCreateMeshTool::SplitMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 849 · function

```
TArray<TUniquePtr<FDynamicMesh3>> UE::MeshPartition::UCreateMeshTool::SplitMesh(const FDynamicMesh3 & InMesh,const FVector3d SectionsPerSide)
```

AST · строки 849–926

```
851 Объявляет — FDynamicMesh3 EditMesh(InMesh);
853 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
854 Объявляет — int32 MaxSubObjectID = -1;
855 Объявляет — const FBox MeshBounds3d = FBox(EditMesh.GetBounds());
856 Объявляет — const FVector MeshBoundsSize = MeshBounds3d.GetSize();
857 Объявляет — FVector3d SliceNormal(1.0, 0.0, 0.0);
858 Объявляет — FVector3d SliceOffset(MeshBoundsSize.X / SectionsPerSide.X, 0.f, 0.f);
862 Вызывает EditMesh.EnableAttributes()
863 Объявляет — TDynamicMeshScalarTriangleAttribute<int32>* SubObjectIDs = new TDynamicMeshScalarTriangleAttribute<int32>(&EditMesh);
864 Вызывает SubObjectIDs->Initialize(0)
865 Вызывает EditMesh.Attributes()->AttachAttribute(TEXT("ObjectIndexAttribute"), SubObjectIDs)
867 Если (SectionsPerSide.X > 0)
869   Цикл — for (FVector3d SlicePos = MeshBounds3d.Min + SliceOffset; SlicePos.X < MeshBounds3d.Max.X; SlicePos += SliceOffset)
872     Перебор — for (int32 TID : EditMesh.TriangleIndicesItr())
874       Записывает в MaxSubObjectID значение FMath::Max(MaxSubObjectID, SubObjectIDs->GetValue(TID))
877     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, SliceNormal);
878     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectIDs, MaxSubObjectID + 1)
882 Если (SectionsPerSide.Y > 0)
884   Записывает в SliceOffset значение FVector3d(0.f, MeshBoundsSize.Y / SectionsPerSide.Y, 0.f)
885   Записывает в SliceNormal значение FVector3d(0.0, 1.0, 0.0)
887   Цикл — for (FVector3d SlicePos = MeshBounds3d.Min + SliceOffset; SlicePos.Y < MeshBounds3d.Max.Y; SlicePos += SliceOffset)
890     Перебор — for (int32 TID : EditMesh.TriangleIndicesItr())
892       Записывает в MaxSubObjectID значение FMath::Max(MaxSubObjectID, SubObjectIDs->GetValue(TID))
895     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, SliceNormal);
896     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectIDs, MaxSubObjectID + 1)
901 Если (SectionsPerSide.Z > 0)
903   Записывает в SliceOffset значение FVector3d(0.f, 0.f, MeshBoundsSize.Z / SectionsPerSide.Z)
904   Записывает в SliceNormal значение FVector3d(0.0, 0.0, 1.0)
906   Цикл — for (FVector3d SlicePos = MeshBounds3d.Min + SliceOffset; SlicePos.Z < MeshBounds3d.Max.Z; SlicePos += SliceOffset)
909     Перебор — for (int32 TID : EditMesh.TriangleIndicesItr())
911       Записывает в MaxSubObjectID значение FMath::Max(MaxSubObjectID, SubObjectIDs->GetValue(TID))
914     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, SliceNormal);
915     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectIDs, MaxSubObjectID + 1)
919 Объявляет — constexpr bool bSplitIfSingle = true;
920 Объявляет — const bool bWasSplit = FDynamicMeshEditor::SplitMesh(&EditMesh, SplitMeshes, bSplitIfSingle, [SubObjectIDs](int32 TID) { return SubObjectIDs->GetValue(TID); });
925 Возвращает SplitMeshes
```

<a id="sym-266202"></a>

## UE::MeshPartition::UCreateMeshTool::SplitMesh::__anone8ce7ef90e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 921 · function

```
UE::MeshPartition::UCreateMeshTool::SplitMesh::__anone8ce7ef90e02(int32 TID)
```

Лямбда AST · строки 921–923

```
920 Захват лямбды — [SubObjectIDs]
922 Возвращает SubObjectIDs->GetValue(TID)
```

<a id="sym-266203"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::Apply

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 928 · function

```
void UE::MeshPartition::UCreateMeshTool::FStateChange::Apply(UObject * Object)
```

Границы Ctags · строки 928–936

```
930 Объявляет — UCreateMeshTool* Tool = Cast<MeshPartition::UCreateMeshTool>(Object);
933 Вызывает Tool->PreviewMesh->SetTransform(MeshTransform)
935 Вызывает Tool->SetState(EState::AdjustingSettings)
```

<a id="sym-266204"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::Revert

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 938 · function

```
void UE::MeshPartition::UCreateMeshTool::FStateChange::Revert(UObject * Object)
```

Границы Ctags · строки 938–942

```
940 Объявляет — MeshPartition::UCreateMeshTool* Tool = Cast<UCreateMeshTool>(Object);
941 Вызывает Tool->SetState(EState::PlacingPrimitive)
```

<a id="sym-266205"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::UCreateRectangleMeshTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 944 · function

```
UE::MeshPartition::UCreateRectangleMeshTool::UCreateRectangleMeshTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 944–949

```
945 Инициализирует — : Super(ObjectInitializer)
947 Записывает в AssetName значение TEXT("Rectangle")
948 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("MegaMeshRectToolName", "Create Mesh Partition Rectangle"))
```

<a id="sym-266206"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 951 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление Super::OnPropertyModified с аргументами PropertySet, Property. Сам вызов записан как отдельная инструкция.

AST · строки 951–954

```
953 Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-266207"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GeneratePreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 957 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::GeneratePreviewMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 957–972

```
960 Объявляет — FRectangleMeshGenerator RectGen;
962 Записывает в RectGen.Width значение CreateRectangleProperties->MeshSize.X
963 Записывает в RectGen.Height значение CreateRectangleProperties->MeshSize.Y
966 Записывает в RectGen.WidthVertexCount значение 2
967 Записывает в RectGen.HeightVertexCount значение 2
968 Записывает в RectGen.bSinglePolyGroup значение true
970 Вызывает RectGen.Generate()
971 Вызывает OutMesh->Copy(&RectGen)
```

<a id="sym-266208"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::UpdatePreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 974 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::UpdatePreview()
```

AST · строки 974–982

```
976 Вызывает Super::UpdatePreview()
979 Объявляет — const FInt32Point SectionResolution = CreateRectangleProperties->ComputeMeshResolutionInSections();
980 Записывает в SectionInfos значение MeshPartition::FRectangleGeneratorUtils::ComputeSectionInfos(CreateRectangleProperties->MeshResolution, SectionResolution)
```

<a id="sym-266209"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::RenderSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 983 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::RenderSections(IToolsContextRenderAPI * RenderAPI) const
```

AST · строки 983–1023

```
985 Если (!RenderAPI)
985   Завершает вызов без значения
987 Объявляет — const FTransform PreviewTransform = PreviewMesh->GetTransform();
989 Если (SectionInfos.Num() > 0)
991   Объявляет — FPrimitiveDrawInterface* const PDI = RenderAPI->GetPrimitiveDrawInterface();
993   Объявляет — const FVector2d MeshOffset = -CreateRectangleProperties->MeshSize *0.5;
995   Объявляет — auto DrawLine = [PDI, &PreviewTransform, &MeshOffset, &MeshSize = CreateRectangleProperties->MeshSize](const FVector2d& UVStart, const FVector2d& UVEnd) { const FVector3d Start = { MeshOffset.X + UVStart.X * MeshSize.X, MeshOffset.Y + UVStart.Y * MeshSize.Y, 0.0 }; const FVector3d End = { MeshOffset.X + UVEnd.X * MeshSize.X, MeshOffset.Y + UVEnd.Y * MeshSize.Y, 0.0 }; PDI->DrawLine(PreviewTransform.TransformPosition(Start), PreviewTransform.TransformPosition(End), FLinearColor::Yellow, SDPG_World); };
1005   Вызывает DrawLine({ 0.0, 0.0 }, { 1.0, 0.0 })
1006   Вызывает DrawLine({ 0.0, 0.0 }, { 0.0, 1.0 })
1008   Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionInfos.Num(); ++SectionIndex)
1010     Объявляет — const FSectionInfo& SectionInfo = SectionInfos[SectionIndex];
1012     Если (SectionInfo.IndexXY.X == 0)
1014       Вызывает DrawLine({ 0.0, SectionInfo.MaxUV.Y }, { 1.0, SectionInfo.MaxUV.Y })
1017     Если (SectionInfo.IndexXY.Y == 0)
1019       Вызывает DrawLine({ SectionInfo.MaxUV.X, 0.0 }, { SectionInfo.MaxUV.X, 1.0 })
```

<a id="sym-266210"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::RenderSections::__anone8ce7ef90f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 996 · function

```
UE::MeshPartition::UCreateRectangleMeshTool::RenderSections::__anone8ce7ef90f02(const FVector2d& UVStart, const FVector2d& UVEnd)
```

Лямбда AST · строки 996–1001

```
995 Захват лямбды — [PDI, &PreviewTransform, &MeshOffset, &MeshSize = CreateRectangleProperties->MeshSize]
997 Объявляет — const FVector3d Start = { MeshOffset.X + UVStart.X * MeshSize.X, MeshOffset.Y + UVStart.Y * MeshSize.Y, 0.0 };
998 Объявляет — const FVector3d End = { MeshOffset.X + UVEnd.X * MeshSize.X, MeshOffset.Y + UVEnd.Y * MeshSize.Y, 0.0 };
1000 Вызывает PDI->DrawLine(PreviewTransform.TransformPosition(Start), PreviewTransform.TransformPosition(End), FLinearColor::Yellow, SDPG_World)
```

<a id="sym-266211"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1025 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1025–1030

```
1027 Вызывает MeshPartition::UCreateMeshTool::Render(RenderAPI)
1029 Вызывает RenderSections(RenderAPI)
```

<a id="sym-266212"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GenerateAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1032 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::GenerateAsset()
```

AST · строки 1032–1063

```
1036 Объявляет — const bool bSaveAndUnload = CreateRectangleProperties->bSaveAndUnload;
1038 Если (!bSaveAndUnload)
1040   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshPartitionCreateRectangleTransaction", "Create Mesh Partition Rectangle"))
1043 Объявляет — const FTransform PreviewTransform = PreviewMesh->GetTransform();
1045 Объявляет — AMeshPartition* ExistingMegaMesh = MegaMeshCreateProperties->ExistingMegaMesh;
1047 Объявляет — FMegaMeshRectangleGenerator RectangleGenerator(GetGeneratorParams(), *GetWorld(), PreviewTransform, ExistingMegaMesh);
1049 Объявляет — FPackageSourceControlHelper SourceControlHelper;
1050 Если (!RectangleGenerator.Generate(&SourceControlHelper))
1052   Вызывает GetToolManager()->DisplayMessage(RectangleGenerator.GetErrorText(), EToolMessageLevel::UserError)
1055 Если (!bSaveAndUnload)
1057   Вызывает GetToolManager()->EndUndoTransaction()
1059 Иначе
1059   Если (GEditor)
1061     Вызывает GEditor->ResetTransaction(LOCTEXT("MeshPartitionCreateRectangleResetTransaction", "Create Mesh Partition Rectangle (Save and Unload)"))
```

<a id="sym-266213"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::IsConfigurationValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1065 · function

```
bool UE::MeshPartition::UCreateRectangleMeshTool::IsConfigurationValid(FText * OutErrorMessage) const
```

AST · строки 1065–1097

```
1068 Если (CreateRectangleProperties->SectionsGeneration == MeshPartition::ECreateRectangleSectionsGenerationMode::Explicit)
1070   Объявляет — const FInt32Point& SectionsResolution = CreateRectangleProperties->SectionsResolution;
1071   Объявляет — const int64 PerSectionTris = 2LL * static_cast<int64>(SectionsResolution.X) * static_cast<int64>(SectionsResolution.Y);
1072   Объявляет — const int64 MaxAllowed = static_cast<int64>(CreateRectangleProperties->MaxTrianglesPerSection);
1074   Если (PerSectionTris > MaxAllowed)
1076     Если (OutErrorMessage)
1078       Записывает в *OutErrorMessage значение FText::Format(LOCTEXT("PerSectionTooLarge", "Per-section triangle count ({0}) exceeds Max Triangles ({1}). Reduce Resolution or raise Max Triangles."), FText::AsNumber(PerSectionTris), FText::AsNumber(MaxAllowed))
1082     Возвращает false
1086 Если (CreateRectangleProperties->bSaveAndUnload && World && World->GetPackage()->GetLoadedPath().IsEmpty())
1088   Если (OutErrorMessage)
1090     Записывает в *OutErrorMessage значение LOCTEXT("SaveLevelFirst", "The current level must be saved before using \"Save and Unload\". Please save the level and try again.")
1093   Возвращает false
1096 Возвращает true
```

<a id="sym-266214"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1099 · function

```
bool UE::MeshPartition::UCreateRectangleMeshTool::CanAccept() const
```

AST · строки 1099–1102

```
1101 Возвращает Super::CanAccept() && IsConfigurationValid()
```

<a id="sym-266215"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1104 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::Shutdown(EToolShutdownType InShutdownType)
```

Передаёт управление MeshPartition::UCreateMeshTool::Shutdown с аргументами InShutdownType. Сам вызов записан как отдельная инструкция.

AST · строки 1104–1108

```
1107 Вызывает MeshPartition::UCreateMeshTool::Shutdown(InShutdownType)
```

<a id="sym-266216"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::BuildDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1112 · function

```
void UE::MeshPartition::UCreateRectangleMeshTool::BuildDisplayMessage(FText & OutMessage) const
```

AST · строки 1112–1141

```
1115 Если (!IsConfigurationValid(&OutMessage))
1117   Завершает вызов без значения
1120 Объявляет — const int64 Threshold = 2048LL * 2048 * 2;
1121 Объявляет — const int64 ThresholdSaveAndUnload = Threshold * 4 * 4;
1123 Объявляет — const bool bSaveAndUnloadEnabled = CreateRectangleProperties->bSaveAndUnload;
1124 Объявляет — const FInt32Point QuadResolution = CreateRectangleProperties->ComputeMeshResolutionInQuads();
1125 Объявляет — const int64 NumTriangles = 2LL * static_cast<int64>(QuadResolution.X) * static_cast<int64>(QuadResolution.Y);
1127 Если (!bSaveAndUnloadEnabled && NumTriangles >= Threshold)
1129   Записывает в OutMessage значение FText::Format( LOCTEXT("LargeResolution", "Imported mesh will consist of {0} triangles.{1}"), FText::AsNumber(NumTriangles), LOCTEXT("EnableSaveAndUnload", " Consider enabling \"Save and Unload\" to limit memory consumption."))
1135 Если (bSaveAndUnloadEnabled && NumTriangles >= ThresholdSaveAndUnload)
1137   Записывает в OutMessage значение FText::Format( LOCTEXT("LargeResolutionSaveAndUnload", "Imported mesh will consist of {0} triangles."), FText::AsNumber(NumTriangles))
```

<a id="sym-266217"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GetGeneratorParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionCreateMeshTool.cpp, строка 1143 · function

```
FMegaMeshRectangleGeneratorParams UE::MeshPartition::UCreateRectangleMeshTool::GetGeneratorParams() const
```

AST · строки 1143–1153

```
1145 Объявляет — FMegaMeshRectangleGeneratorParams Params;
1146 Записывает в Params.MeshResolution значение CreateRectangleProperties->MeshResolution
1147 Записывает в Params.MeshSize значение CreateRectangleProperties->MeshSize
1148 Записывает в Params.SectionsResolution значение CreateRectangleProperties->ComputeMeshResolutionInSections()
1149 Записывает в Params.bSaveAndUnload значение CreateRectangleProperties->bSaveAndUnload
1150 Записывает в Params.LocationVolumesResolution значение FIntPoint(0,0)
1152 Возвращает Params
```

<a id="sym-266218"></a>

## UE::MeshPartition::MegaMeshExpandToolHelpers::FindAdjacentSpanEndEdges

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 45 · function

```
void UE::MeshPartition::MegaMeshExpandToolHelpers::FindAdjacentSpanEndEdges(const TArray<FEdgeSpan> & Spans,const TArray<int32> & SelectedSpans,int32 & InOutGroupID,TMap<int32,int32> & OutEdgeToGroupMap)
```

AST · строки 45–66

```
47 Объявляет — TMap<int32, TArray<int32>> VertexToIncidentEdges;
48 Перебор — for (const int32 SelectedSpanIndex : SelectedSpans)
50   Объявляет — const FEdgeSpan& Span = Spans[SelectedSpanIndex];
51   Вызывает VertexToIncidentEdges.FindOrAdd(Span.Vertices[0]).Add(Span.Edges[0])
52   Вызывает VertexToIncidentEdges.FindOrAdd(Span.Vertices.Last()).Add(Span.Edges.Last())
55 Перебор — for (const TPair<int32, TArray<int32>>& VertexEdge : VertexToIncidentEdges)
57   Если (VertexEdge.Value.Num() > 1)
59     Перебор — for (const int32 EdgeID : VertexEdge.Value)
61       Вызывает OutEdgeToGroupMap.Add(EdgeID, InOutGroupID)
63     Операция — ++InOutGroupID
```

<a id="sym-266219"></a>

## UE::MeshPartition::UExpandToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 74 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UExpandToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 74–84

```
76 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMeshPartitionComponentBackedTarget::StaticClass(), });
83 Возвращает TypeRequirements
```

<a id="sym-266220"></a>

## UE::MeshPartition::UExpandToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 86 · function

```
bool UE::MeshPartition::UExpandToolBuilder::CanBuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 86–117

```
88 Объявляет — const bool bTargetRequirementsMet = (InSceneState.TargetManager->CountSelectedAndTargetable(InSceneState, GetTargetRequirements()) > 0);
90 Если (!bTargetRequirementsMet)
92   Возвращает false
96 Объявляет — TSet<const AMeshPartition*> SelectedMegaMeshActors;
98 Вызывает InSceneState.TargetManager->EnumerateSelectedAndTargetableComponents(InSceneState, GetTargetRequirements(), [&SelectedMegaMeshActors](UActorComponent* Component) { const AActor* ComponentOwner = Component->GetOwner(); while (ComponentOwner) { if (const AMeshPartition* const MegaMeshActor = Cast<AMeshPartition>(ComponentOwner)) { if (const UMeshPartitionEditorComponent* const MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshActor->GetMeshPartitionComponent())) { SelectedMegaMeshActors.Add(MegaMeshActor); return; } } ComponentOwner = ComponentOwner->GetAttachParentActor(); } SelectedMegaMeshActors.Add(nullptr); // this component not owned by an AMeshPartition })
116 Возвращает SelectedMegaMeshActors.Num() == 1
```

<a id="sym-266221"></a>

## UE::MeshPartition::UExpandToolBuilder::CanBuildTool::__anon16bdcd180102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 99 · function

```
UE::MeshPartition::UExpandToolBuilder::CanBuildTool::__anon16bdcd180102(UActorComponent* Component)
```

Лямбда AST · строки 99–114

```
98 Захват лямбды — [&SelectedMegaMeshActors]
100 Объявляет — const AActor* ComponentOwner = Component->GetOwner();
101 Цикл с условием — while (ComponentOwner)
103   Если (const AMeshPartition* const MegaMeshActor = Cast<AMeshPartition>(ComponentOwner))
105     Если (const UMeshPartitionEditorComponent* const MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshActor->GetMeshPartitionComponent()))
107       Вызывает SelectedMegaMeshActors.Add(MegaMeshActor)
108       Завершает вызов без значения
111   Записывает в ComponentOwner значение ComponentOwner->GetAttachParentActor()
113 Вызывает SelectedMegaMeshActors.Add(nullptr)
```

<a id="sym-266222"></a>

## UE::MeshPartition::UExpandToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 119 · function

```
UMultiSelectionMeshEditingTool * UE::MeshPartition::UExpandToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

AST · строки 119–122

```
121 Возвращает NewObject<MeshPartition::UExpandTool>(InSceneState.ToolManager)
```

<a id="sym-266223"></a>

## UE::MeshPartition::UExpandTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 127 · function

```
void UE::MeshPartition::UExpandTool::Setup()
```

AST · строки 127–272

```
129 Вызывает Super::Setup()
131 Вызывает ensure(Targets.Num() > 0)
133 Записывает в ExpandProperties значение NewObject<MeshPartition::UExpandToolProperties>(this)
134 Вызывает ExpandProperties->RestoreProperties(this)
136 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
138   Если (const IPrimitiveComponentBackedTarget* const TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Targets[TargetIndex]))
140     Объявляет — const int32 NewMeshIndex = OriginalMeshes.Add(MakeUnique<FDynamicMesh3>());
141     Вызывает ensure(NewMeshIndex == TargetIndex)
142     Записывает в *OriginalMeshes[TargetIndex] значение UE::ToolTarget::GetDynamicMeshCopy(Targets[TargetIndex])
144     Объявляет — constexpr bool bAutoCompute = false;
145     Объявляет — const int32 BoundaryLoopsIndex = MeshBoundaryLoops.Add(MakeUnique<Geometry::FMeshBoundaryLoops>(OriginalMeshes[TargetIndex].Get(), bAutoCompute));
146     Вызывает ensure(BoundaryLoopsIndex == TargetIndex)
147     Записывает в MeshBoundaryLoops[TargetIndex]->bOnlyComputeSpans значение true
148     Вызывает MeshBoundaryLoops[TargetIndex]->Compute()
150     Объявляет — const float CornerThresholdDegrees = ExpandProperties->CornerThresholdDegrees;
151     Объявляет — TArray<FEdgeSpan> NewSpans;
152     Перебор — for (const FEdgeSpan& Span : MeshBoundaryLoops[TargetIndex]->Spans)
154       Объявляет — TArray<FEdgeSpan> CurrentNewSpans;
155       Вызывает Span.GetSubspansByAngle(CornerThresholdDegrees, ExpandProperties->MinSpanSize, CurrentNewSpans)
157       Вызывает NewSpans.Append(CurrentNewSpans)
159     Записывает в MeshBoundaryLoops[TargetIndex]->Spans значение MoveTemp(NewSpans)
161     Объявляет — const int32 MeshSpatialIndex = MeshSpatials.Add(MakeUnique<Geometry::FDynamicMeshAABBTree3>());
162     Вызывает ensure(MeshSpatialIndex == TargetIndex)
163     Вызывает MeshSpatials[TargetIndex]->SetMesh(OriginalMeshes[TargetIndex].Get())
165     Объявляет — const int32 SeclectionMechanicIndex = SelectionMechanics.Add(NewObject<UBoundarySelectionMechanic>(this));
166     Вызывает ensure(SeclectionMechanicIndex == TargetIndex)
167     Записывает в SelectionMechanics[TargetIndex]->bAddSelectionFilterPropertiesToParentTool значение false
168     Вызывает SelectionMechanics[TargetIndex]->Setup(this)
169     Записывает в SelectionMechanics[TargetIndex]->Properties->bSelectEdges значение true
170     Записывает в SelectionMechanics[TargetIndex]->Properties->bSelectFaces значение false
171     Записывает в SelectionMechanics[TargetIndex]->Properties->bSelectVertices значение false
173     Вызывает SelectionMechanics[TargetIndex]->Initialize(OriginalMeshes[TargetIndex].Get(), (FTransform3d)TargetComponent->GetWorldTransform(), GetTargetWorld(), MeshBoundaryLoops[TargetIndex].Get(), [this, TargetIndex]() { return MeshSpatials[TargetIndex].Get(); }, UBoundarySelectionMechanic::EBoundarySelectionType::Spans )
185     Вызывает SelectionMechanics[TargetIndex]->SetShouldAddToSelectionFunc([]() { return true; })
186     Вызывает SelectionMechanics[TargetIndex]->SetShouldRemoveFromSelectionFunc([]() { return true; })
187     Вызывает SelectionMechanics[TargetIndex]->OnSelectionChanged.AddUObject(this, &UExpandTool::OnSelectionModified)
189     Вызывает SelectionMechanics[TargetIndex]->SetIsEnabled(true, true)
192     Если (AActor* OwnerActor = TargetComponent->GetOwnerActor())
194       Цикл с условием — while (OwnerActor)
196         Если (AMeshPartition* OwnerMegaMeshActor = Cast<AMeshPartition>(OwnerActor))
198           Вызывает ensure(!MegaMeshActor.IsValid() || MegaMeshActor == OwnerMegaMeshActor)
199           Записывает в MegaMeshActor значение OwnerMegaMeshActor
200           Выходит из ближайшего цикла или switch — break;
202         Записывает в OwnerActor значение OwnerActor->GetAttachParentActor()
205     Вызывает checkf(MegaMeshActor.Get(), TEXT("No AMeshPartition selected, should have been checked in CanBuildTool"))
207     Объявляет — const UMeshPartitionEditorComponent* const MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshActor.Get()->GetMeshPartitionComponent());
208     Вызывает checkf(MeshPartitionEditorComponent, TEXT("No UMeshPartitionEditorComponent selected, should be checked in CanBuildTool"))
213 Объявляет — const double AverageMeshWidth = InputMeshWidth();
214 Объявляет — const double AverageEdgeLength = AverageInputMeshBoundaryEdgeLength();
215 Записывает в ExpandProperties->NumSteps значение FMath::Clamp(FMath::TruncToInt(AverageMeshWidth / AverageEdgeLength), 1, 1000)
216 Записывает в ExpandProperties->StepSize значение AverageEdgeLength
218 Вызывает ExpandProperties->WatchProperty(ExpandProperties->ExpandType, [this](MeshPartition::EExpandType) { GeneratePreviewMeshes(); })
223 Вызывает ExpandProperties->WatchProperty(ExpandProperties->CornerThresholdDegrees, [this](float) { RecomputeBoundaryTopology(); })
228 Вызывает ExpandProperties->WatchProperty(ExpandProperties->MinSpanSize, [this](int32) { RecomputeBoundaryTopology(); })
233 Вызывает ExpandProperties->WatchProperty(ExpandProperties->StepSize, [this](float) { GeneratePreviewMeshes(); })
238 Вызывает ExpandProperties->WatchProperty(ExpandProperties->NumSteps, [this](int32) { GeneratePreviewMeshes(); })
243 Вызывает ExpandProperties->WatchProperty(ExpandProperties->ExtrudeDirection, [this](MeshPartition::EExpandExtrudeEdgeDirectionMode) { GeneratePreviewMeshes(); })
248 Вызывает ExpandProperties->WatchProperty(ExpandProperties->bAdjustToExtrudeEvenly, [this](bool) { GeneratePreviewMeshes(); })
253 Вызывает ExpandProperties->WatchProperty(ExpandProperties->bUseUnselectedForFrames, [this](bool) { GeneratePreviewMeshes(); })
258 Вызывает ExpandProperties->WatchProperty(ExpandProperties->bRenderNewSections, [this](bool) { GeneratePreviewMeshes(); })
263 Вызывает ExpandProperties->WatchProperty(ExpandProperties->bShouldMirrorCorners, [this](bool) { GeneratePreviewMeshes(); })
269 Вызывает AddToolPropertySource(ExpandProperties)
271 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266224"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 178 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180202()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this, TargetIndex]
179 Возвращает MeshSpatials[TargetIndex].Get()
```

<a id="sym-266225"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 185 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180302()
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает true
```

<a id="sym-266226"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 186 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180402()
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает true
```

<a id="sym-266227"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 220 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180502(MeshPartition::EExpandType)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266228"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 225 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180602(float)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [this]
226 Вызывает RecomputeBoundaryTopology()
```

<a id="sym-266229"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180702

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 230 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180702(int32)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [this]
231 Вызывает RecomputeBoundaryTopology()
```

<a id="sym-266230"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180802

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 235 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180802(float)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this]
236 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266231"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180902

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 240 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180902(int32)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266232"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 245 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180a02(MeshPartition::EExpandExtrudeEdgeDirectionMode)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266233"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 250 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180b02(bool)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [this]
251 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266234"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 255 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180c02(bool)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [this]
256 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266235"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 260 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180d02(bool)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [this]
261 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266236"></a>

## UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 265 · function

```
UE::MeshPartition::UExpandTool::Setup::__anon16bdcd180e02(bool)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266237"></a>

## UE::MeshPartition::UExpandTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 274 · function

```
void UE::MeshPartition::UExpandTool::OnShutdown(EToolShutdownType InShutdownType)
```

AST · строки 274–295

```
276 Если (InShutdownType == EToolShutdownType::Accept)
278   Вызывает CreateNewBaseModifiers()
281 Вызывает ExpandProperties->SaveProperties(this)
283 Перебор — for (TObjectPtr<UBoundarySelectionMechanic> SelectionMechanic : SelectionMechanics)
285   Вызывает SelectionMechanic->Shutdown()
288 Перебор — for (UPreviewMesh* const PreviewMesh : PreviewMeshes)
290   Вызывает PreviewMesh->SetVisible(false)
291   Вызывает PreviewMesh->Disconnect()
293 Вызывает PreviewMeshes.Reset()
```

<a id="sym-266238"></a>

## UE::MeshPartition::UExpandTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 297 · function

```
void UE::MeshPartition::UExpandTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 297–303

```
299 Перебор — for (TObjectPtr<UBoundarySelectionMechanic> SelectionMechanic : SelectionMechanics)
301   Вызывает SelectionMechanic->Render(RenderAPI)
```

<a id="sym-266239"></a>

## UE::MeshPartition::UExpandTool::OnSelectionModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 305 · function

```
void UE::MeshPartition::UExpandTool::OnSelectionModified()
```

Передаёт управление GeneratePreviewMeshes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает GeneratePreviewMeshes()
```

<a id="sym-266240"></a>

## UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 310 · function

```
void UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology()
```

AST · строки 310–348

```
312 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
314   Если (const IPrimitiveComponentBackedTarget* const TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Targets[TargetIndex]))
316     Вызывает SelectionMechanics[TargetIndex]->ClearSelection()
320     Записывает в MeshBoundaryLoops[TargetIndex]->bOnlyComputeSpans значение true
321     Вызывает MeshBoundaryLoops[TargetIndex]->Compute()
323     Вызывает ensure(ExpandProperties)
324     Объявляет — const float CornerThresholdDegrees = ExpandProperties->CornerThresholdDegrees;
325     Объявляет — TArray<FEdgeSpan> NewSpans;
326     Перебор — for (FEdgeSpan& Span : MeshBoundaryLoops[TargetIndex]->Spans)
328       Объявляет — TArray<FEdgeSpan> CurrentNewSpans;
329       Вызывает Span.GetSubspansByAngle(CornerThresholdDegrees, ExpandProperties->MinSpanSize, CurrentNewSpans)
330       Вызывает NewSpans.Append(CurrentNewSpans)
332     Записывает в MeshBoundaryLoops[TargetIndex]->Spans значение MoveTemp(NewSpans)
335     Вызывает ensure(TargetComponent)
336     Вызывает SelectionMechanics[TargetIndex]->Initialize(OriginalMeshes[TargetIndex].Get(), (FTransform3d)TargetComponent->GetWorldTransform(), GetTargetWorld(), MeshBoundaryLoops[TargetIndex].Get(), [this, TargetIndex]() { return MeshSpatials[TargetIndex].Get(); }, UBoundarySelectionMechanic::EBoundarySelectionType::Spans )
```

<a id="sym-266241"></a>

## UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology::__anon16bdcd180f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 341 · function

```
UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology::__anon16bdcd180f02()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this, TargetIndex]
342 Возвращает MeshSpatials[TargetIndex].Get()
```

<a id="sym-266242"></a>

## UE::MeshPartition::UExpandTool::GeneratePreviewMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 350 · function

```
void UE::MeshPartition::UExpandTool::GeneratePreviewMeshes()
```

AST · строки 350–388

```
352 Перебор — for (UPreviewMesh* const PreviewMesh : PreviewMeshes)
354   Вызывает PreviewMesh->SetVisible(false)
355   Вызывает PreviewMesh->Disconnect()
357 Вызывает PreviewMeshes.Reset()
359 Выбор ветви — switch (ExpandProperties->ExpandType)
361   Ветка MeshPartition::EExpandType::Extrude
362     Вызывает Extrude()
363     Выходит из ближайшего цикла или switch — break;
364   Ветка MeshPartition::EExpandType::Mirror
365     Вызывает Mirror()
366     Выходит из ближайшего цикла или switch — break;
369 Если (ExpandProperties->bRenderNewSections)
371   Перебор — for (UPreviewMesh* const PreviewMesh : PreviewMeshes)
373     Вызывает PreviewMesh->SetOverrideRenderMaterial(ToolSetupUtil::GetVertexColorMaterial(GetToolManager()))
374     Вызывает PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
380 Иначе
382   Перебор — for (UPreviewMesh* const PreviewMesh : PreviewMeshes)
384     Вызывает PreviewMesh->ClearOverrideRenderMaterial()
385     Вызывает PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
```

<a id="sym-266243"></a>

## UE::MeshPartition::UExpandTool::GeneratePreviewMeshes::__anon16bdcd181002

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 375 · function

```
UE::MeshPartition::UExpandTool::GeneratePreviewMeshes::__anon16bdcd181002(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [this]
376 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-266244"></a>

## UE::MeshPartition::UExpandTool::AverageOutDirection

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 393 · function

```
FVector3d UE::MeshPartition::UExpandTool::AverageOutDirection(int32 TargetIndex,int32 SpanIndex) const
```

AST · строки 393–425

```
395 Объявляет — const FEdgeSpan& Span = MeshBoundaryLoops[TargetIndex]->Spans[SpanIndex];
396 Объявляет — const FDynamicMesh3& OriginalMesh = *OriginalMeshes[TargetIndex];
399 Объявляет — FVector3d EdgePerpAvg(0.0, 0.0, 0.0);
400 Перебор — for (const int32 EdgeIndex : Span.Edges)
402   Объявляет — const FDynamicMesh3::FEdge& Edge = OriginalMesh.GetEdgeRef(EdgeIndex);
403   Вызывает ensure(Edge.Tri[1] == FDynamicMesh3::InvalidID)
405   Объявляет — const FVector3d Normal = OriginalMesh.GetTriNormal(Edge.Tri[0]);
406   Объявляет — FVector3d EdgeVector = OriginalMesh.GetVertex(Edge.Vert[1]) - OriginalMesh.GetVertex(Edge.Vert[0]);
407   Если (EdgeVector.Length() > UE_SMALL_NUMBER)
409     Вызывает EdgeVector.Normalize()
410     Объявляет — FVector3d EdgePerp = Normal.Cross(EdgeVector);
412     Объявляет — const FVector3d TriangleCentroid = OriginalMesh.GetTriCentroid(Edge.Tri[0]);
413     Объявляет — const FVector3d EdgeMidpoint = 0.5 * (OriginalMesh.GetVertex(Edge.Vert[1]) + OriginalMesh.GetVertex(Edge.Vert[0]));
414     Если (EdgePerp.Dot(EdgeMidpoint - TriangleCentroid) < 0.0)
416       Записывает в EdgePerp значение -EdgePerp
419     Обновляет EdgePerpAvg операцией += с EdgePerp
422 Вызывает EdgePerpAvg.Normalize()
424 Возвращает EdgePerpAvg
```

<a id="sym-266245"></a>

## UE::MeshPartition::UExpandTool::InputMeshWidth

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 427 · function

```
double UE::MeshPartition::UExpandTool::InputMeshWidth() const
```

AST · строки 427–438

```
429 Объявляет — double AverageWidth = 0.0;
430 Цикл — for (int32 TargetIndex = 0; TargetIndex < OriginalMeshes.Num(); ++TargetIndex)
432   Объявляет — const FDynamicMesh3& OriginalMesh = *OriginalMeshes[TargetIndex];
433   Объявляет — const FAxisAlignedBox3d AABB = OriginalMesh.GetBounds();
434   Объявляет — const FVector3d Extents = AABB.Extents();
435   Обновляет AverageWidth операцией += с 2.0 * Extents.GetMax()
437 Возвращает AverageWidth / OriginalMeshes.Num()
```

<a id="sym-266246"></a>

## UE::MeshPartition::UExpandTool::AverageInputMeshBoundaryEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 440 · function

```
double UE::MeshPartition::UExpandTool::AverageInputMeshBoundaryEdgeLength() const
```

AST · строки 440–460

```
443 Объявляет — double AverageEdgeLength = 0.0;
444 Объявляет — int32 NumEdgesConsidered = 0;
445 Цикл — for (int32 MeshBoundaryIndex = 0; MeshBoundaryIndex < MeshBoundaryLoops.Num(); ++MeshBoundaryIndex)
447   Объявляет — const Geometry::FMeshBoundaryLoops* const Loops = MeshBoundaryLoops[MeshBoundaryIndex].Get();
448   Перебор — for (const FEdgeSpan& Span : Loops->Spans)
450     Перебор — for (const int32 EdgeIndex : Span.Edges)
452       Объявляет — FVector3d VA, VB;
453       Вызывает OriginalMeshes[MeshBoundaryIndex]->GetEdgeV(EdgeIndex, VA, VB)
454       Обновляет AverageEdgeLength операцией += с FVector3d::Dist(VA, VB)
455       Операция — ++NumEdgesConsidered
459 Возвращает AverageEdgeLength / NumEdgesConsidered
```

<a id="sym-266247"></a>

## UE::MeshPartition::UExpandTool::Extrude

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 462 · function

```
void UE::MeshPartition::UExpandTool::Extrude()
```

AST · строки 462–598

```
464 Объявляет — constexpr double MAX_VERT_MOVEMENT_ADJUSTMENT_SCALE = 4.0;
466 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
468   Объявляет — TObjectPtr<UBoundarySelectionMechanic> SelectionMechanic = SelectionMechanics[TargetIndex];
470   Если (SelectionMechanic->HasSelection())
472     Если (UWorld* const PreviewWorld = GetTargetWorld())
474       Если (const IPrimitiveComponentBackedTarget* const TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Targets[TargetIndex]))
476         Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
477         Объявляет — const TArray<FEdgeSpan>& Spans = MeshBoundaryLoops[TargetIndex]->Spans;
479         Объявляет — int32 GroupID = OriginalMeshes[TargetIndex]->MaxGroupID();
480         Объявляет — const int32 OriginalMaxGroupID = GroupID;
482         Объявляет — TMap<int32, int32> EdgeToGroupMap;
483         Вызывает MegaMeshExpandToolHelpers::FindAdjacentSpanEndEdges(Spans, ActiveSelection.SelectedEdgeIDs.Array(), GroupID, EdgeToGroupMap)
485         Объявляет — FVector3d SingleDirection(0.0, 0.0, 0.0);
486         Объявляет — TArray<int32> SelectedMeshEdges;
487         Объявляет — TArray<int32> EdgeGroupIDs;
488         Перебор — for (const int32 TopologyEdge : ActiveSelection.SelectedEdgeIDs)
492           Обновляет SingleDirection операцией += с AverageOutDirection(TargetIndex, TopologyEdge)
494           Вызывает SelectedMeshEdges.Append(Spans[TopologyEdge].Edges)
496           Цикл — for (int32 EdgeArrayIndex = 0; EdgeArrayIndex < Spans[TopologyEdge].Edges.Num(); ++EdgeArrayIndex)
498             Объявляет — const int32 EID = Spans[TopologyEdge].Edges[EdgeArrayIndex];
499             Если (EdgeToGroupMap.Contains(EID))
501               Вызывает EdgeGroupIDs.Add(EdgeToGroupMap[EID])
503             Иначе
505               Вызывает EdgeGroupIDs.Add(GroupID)
509           Операция — ++GroupID
512         Вызывает ensure(EdgeGroupIDs.Num() == SelectedMeshEdges.Num())
513         Вызывает SingleDirection.Normalize()
515         Объявляет — Geometry::FExtrudeBoundaryEdges::FExtrudeFrame ExtrudeFrame;
517         Объявляет — FDynamicMesh3 EditMesh;
518         Вызывает EditMesh.Copy(*OriginalMeshes[TargetIndex])
520         Объявляет — FExtrudeBoundaryEdges Extruder(&EditMesh);
522         Выбор ветви — switch (ExpandProperties->ExtrudeDirection)
524           Ветка MeshPartition::EExpandExtrudeEdgeDirectionMode::LocalExtrudeFrames
525             Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid) { return ExtrudeFrame.FromFramePoint(FVector3d(ExpandProperties->StepSize, 0.0, 0.0)); }
529             Выходит из ближайшего цикла или switch — break;
530           Ветка MeshPartition::EExpandExtrudeEdgeDirectionMode::SingleDirection
531             Записывает в Extruder.OffsetPositionFunc значение [this, &SingleDirection](const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid) { return Position + ExpandProperties->StepSize * SingleDirection; }
535             Выходит из ближайшего цикла или switch — break;
538         Записывает в Extruder.InputEids значение SelectedMeshEdges
539         Записывает в Extruder.GroupsToSetPerEid значение EdgeGroupIDs
540         Записывает в Extruder.ScalingAdjustmentLimit значение ExpandProperties->bAdjustToExtrudeEvenly ? MAX_VERT_MOVEMENT_ADJUSTMENT_SCALE : 1.0
541         Записывает в Extruder.bUsePerVertexExtrudeFrames значение ExpandProperties->ExtrudeDirection == MeshPartition::EExpandExtrudeEdgeDirectionMode::LocalExtrudeFrames
542         Записывает в Extruder.bAssignAnyBoundaryNeighborToUnmatched значение ExpandProperties->bUseUnselectedForFrames
546         Объявляет — TArray<int32> AllNewTriangles;
547         Цикл — for (int32 Step = 0; Step < ExpandProperties->NumSteps; ++Step)
549           Вызывает Extruder.Apply(nullptr)
551           Вызывает ensure(Extruder.NewExtrudedEids.Num() == Extruder.InputEids.Num())
552           Записывает в Extruder.InputEids значение Extruder.NewExtrudedEids
554           Вызывает AllNewTriangles.Append(Extruder.NewTids)
556           Вызывает Extruder.NewExtrudedEids.Reset()
557           Вызывает Extruder.NewTids.Reset()
560         Если (EditMesh.Attributes() && EditMesh.Attributes()->NumUVLayers() > 0 && EditMesh.Attributes()->NumNormalLayers() > 0)
563           Вызывает FMeshNormals::InitializeOverlayRegionToPerVertexNormals(EditMesh.Attributes()->PrimaryNormals(), AllNewTriangles)
565           Объявляет — FAxisAlignedBox3d Box;
566           Перебор — for (int32 Tid : AllNewTriangles)
568             Объявляет — FVector3d Vert1, Vert2, Vert3;
569             Вызывает EditMesh.GetTriVertices(Tid, Vert1, Vert2, Vert3)
570             Вызывает Box.Contain(Vert1)
571             Вызывает Box.Contain(Vert2)
572             Вызывает Box.Contain(Vert3)
574           Объявляет — FDynamicMeshUVEditor UVEd(&EditMesh, EditMesh.Attributes()->PrimaryUV());
575           Объявляет — const FFrame3d BoxFrame(Box.Center() - Box.Extents());
576           Объявляет — const FVector3d BoxDimensions = Box.Diagonal();
577           Вызывает UVEd.SetTriangleUVsFromBoxProjection(AllNewTriangles, [](FVector3d Position) { return Position; }, BoxFrame, BoxDimensions)
580         Объявляет — Geometry::FDynamicSubmesh3 Submesh(&EditMesh, AllNewTriangles);
583         Объявляет — UPreviewMesh* const PreviewMesh = NewObject<UPreviewMesh>(this);
584         Вызывает PreviewMesh->CreateInWorld(PreviewWorld, TargetComponent->GetWorldTransform())
585         Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
587         Вызывает PreviewMesh->EditMesh([&Submesh](FDynamicMesh3& Mesh) { Mesh = MoveTemp(Submesh.GetSubmesh()); })
591         Вызывает PreviewMeshes.Add(PreviewMesh)
593         Вызывает PreviewMesh->SetVisible(true)
```

<a id="sym-266248"></a>

## UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 526 · function

```
UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181102(const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [this]
527 Возвращает ExtrudeFrame.FromFramePoint(FVector3d(ExpandProperties->StepSize, 0.0, 0.0))
```

<a id="sym-266249"></a>

## UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 532 · function

```
UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181202(const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [this, &SingleDirection]
533 Возвращает Position + ExpandProperties->StepSize * SingleDirection
```

<a id="sym-266250"></a>

## UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 577 · function

```
UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181302(FVector3d Position)
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — []
577 Возвращает Position
```

<a id="sym-266251"></a>

## UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 588 · function

```
UE::MeshPartition::UExpandTool::Extrude::__anon16bdcd181402(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [&Submesh]
589 Записывает в Mesh значение MoveTemp(Submesh.GetSubmesh())
```

<a id="sym-266252"></a>

## UE::MeshPartition::UExpandTool::Mirror

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 600 · function

```
void UE::MeshPartition::UExpandTool::Mirror()
```

AST · строки 600–679

```
602 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
604   Объявляет — TObjectPtr<UBoundarySelectionMechanic> SelectionMechanic = SelectionMechanics[TargetIndex];
606   Если (SelectionMechanic->HasSelection())
608     Если (UWorld* const PreviewWorld = GetTargetWorld())
610       Если (const IPrimitiveComponentBackedTarget* const TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Targets[TargetIndex]))
612         Объявляет — int32 GroupID = OriginalMeshes[TargetIndex]->MaxGroupID();
614         Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
615         Объявляет — const TArray<FEdgeSpan>& Spans = MeshBoundaryLoops[TargetIndex]->Spans;
617         Объявляет — auto DoMirror = [&](const FVector3d& MirrorPlaneOrigin, const FVector3d& MirrorPlaneNormal) { FDynamicMesh3 EditMesh; EditMesh.Copy(*OriginalMeshes[TargetIndex]); FMeshMirror Mirrorer(&EditMesh, MirrorPlaneOrigin, MirrorPlaneNormal); Mirrorer.bWeldAlongPlane = false; Mirrorer.WeldNormalMode = EMeshMirrorNormalMode::MirrorNormals; Mirrorer.bAllowBowtieVertexCreation = false; Mirrorer.PlaneTolerance = FMathf::ZeroTolerance * 10.0; Mirrorer.Mirror(); for (const int32 TriID : EditMesh.TriangleIndicesItr()) { EditMesh.SetTriangleGroup(TriID, GroupID); } // Create new mesh UPreviewMesh* const PreviewMesh = NewObject<UPreviewMesh>(this); PreviewMesh->CreateInWorld(PreviewWorld, TargetComponent->GetWorldTransform()); ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr); PreviewMesh->EditMesh([&EditMesh](FDynamicMesh3& Mesh) { Mesh = MoveTemp(EditMesh); }); PreviewMeshes.Add(PreviewMesh); PreviewMesh->SetVisible(true); ++GroupID; };
650         Перебор — for (const int32 SelectedSpanIndex : ActiveSelection.SelectedEdgeIDs)
652           Объявляет — const FEdgeSpan& Span = Spans[SelectedSpanIndex];
653           Объявляет — const FVector3d OutDirection = AverageOutDirection(TargetIndex, SelectedSpanIndex);
654           Объявляет — const FVector3d Origin = 0.5 * (OriginalMeshes[TargetIndex]->GetVertex(Span.Vertices[0]) + OriginalMeshes[TargetIndex]->GetVertex(Span.Vertices.Last()));
655           Вызывает DoMirror(Origin, OutDirection)
659         Если (ExpandProperties->bShouldMirrorCorners)
661           Цикл — for (int32 SpanIndex = 0; SpanIndex < Spans.Num(); ++SpanIndex)
663             Объявляет — const int32 NextSpanIndex = (SpanIndex + 1) % Spans.Num();
664             Если (ActiveSelection.SelectedEdgeIDs.Contains(SpanIndex) && ActiveSelection.SelectedEdgeIDs.Contains(NextSpanIndex))
666               Объявляет — const FVector3d OutDirectionA = AverageOutDirection(TargetIndex, SpanIndex);
667               Объявляет — const FVector3d OutDirectionB = AverageOutDirection(TargetIndex, NextSpanIndex);
669               Объявляет — const FVector3d Origin = OriginalMeshes[TargetIndex]->GetVertex(Spans[SpanIndex].Vertices.Last());
670               Вызывает DoMirror(Origin, 0.5 * (OutDirectionA + OutDirectionB))
```

<a id="sym-266253"></a>

## UE::MeshPartition::UExpandTool::Mirror::__anon16bdcd181502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 618 · function

```
UE::MeshPartition::UExpandTool::Mirror::__anon16bdcd181502(const FVector3d& MirrorPlaneOrigin, const FVector3d& MirrorPlaneNormal)
```

Лямбда AST · строки 618–648

```
617 Захват лямбды — [&]
619 Объявляет — FDynamicMesh3 EditMesh;
620 Вызывает EditMesh.Copy(*OriginalMeshes[TargetIndex])
622 Объявляет — FMeshMirror Mirrorer(&EditMesh, MirrorPlaneOrigin, MirrorPlaneNormal);
623 Записывает в Mirrorer.bWeldAlongPlane значение false
624 Записывает в Mirrorer.WeldNormalMode значение EMeshMirrorNormalMode::MirrorNormals
625 Записывает в Mirrorer.bAllowBowtieVertexCreation значение false
626 Записывает в Mirrorer.PlaneTolerance значение FMathf::ZeroTolerance * 10.0
628 Вызывает Mirrorer.Mirror()
630 Перебор — for (const int32 TriID : EditMesh.TriangleIndicesItr())
632   Вызывает EditMesh.SetTriangleGroup(TriID, GroupID)
636 Объявляет — UPreviewMesh* const PreviewMesh = NewObject<UPreviewMesh>(this);
637 Вызывает PreviewMesh->CreateInWorld(PreviewWorld, TargetComponent->GetWorldTransform())
638 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
640 Вызывает PreviewMesh->EditMesh([&EditMesh](FDynamicMesh3& Mesh) { Mesh = MoveTemp(EditMesh); })
644 Вызывает PreviewMeshes.Add(PreviewMesh)
645 Вызывает PreviewMesh->SetVisible(true)
647 Операция — ++GroupID
```

<a id="sym-266254"></a>

## UE::MeshPartition::UExpandTool::Mirror::__anon16bdcd181502::__anon16bdcd181602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 641 · function

```
UE::MeshPartition::UExpandTool::Mirror::__anon16bdcd181502::__anon16bdcd181602(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [&EditMesh]
642 Записывает в Mesh значение MoveTemp(EditMesh)
```

<a id="sym-266255"></a>

## UE::MeshPartition::UExpandTool::CreateNewBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionExpandTool.cpp, строка 682 · function

```
void UE::MeshPartition::UExpandTool::CreateNewBaseModifiers()
```

AST · строки 682–744

```
684 Объявляет — AMeshPartition* const ResolvedMegaMeshActor = MegaMeshActor.Get();
685 Если (!ResolvedMegaMeshActor)
688   Вызывает UE_LOG(LogMegaMeshModelingToolset, Warning, TEXT("UExpandTool: target AMeshPartition was destroyed while the tool was open; discarding tool changes."))
690   Завершает вызов без значения
693 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MegaMeshExpandToolTransactionName", "Mesh Partition Expand Tool"))
695 Перебор — for (const UPreviewMesh* const PreviewMesh : PreviewMeshes)
697   Если (const FDynamicMesh3* const PreviewDynamicMesh = PreviewMesh->GetPreviewDynamicMesh())
699     Объявляет — TMap<int32, TArray<int32>> TrianglesByGroup;
700     Перебор — for (const int32 TriangleID : PreviewDynamicMesh->TriangleIndicesItr())
702       Объявляет — const int32 GroupID = PreviewDynamicMesh->GetTriangleGroup(TriangleID);
703       Если (!TrianglesByGroup.Contains(GroupID))
705         Вызывает TrianglesByGroup.Add(GroupID)
707       Вызывает TrianglesByGroup[GroupID].Add(TriangleID)
710     Объявляет — const FTransform PreviewTransform = PreviewMesh->GetTransform();
712     Перебор — for (const TPair<int32, TArray<int32>>& TriangleGroup : TrianglesByGroup)
714       Объявляет — Geometry::FDynamicSubmesh3 Submesh(PreviewDynamicMesh, TriangleGroup.Value);
715       Объявляет — Geometry::FDynamicMesh3 NewComponentMesh = Submesh.GetSubmesh();
717       Объявляет — TArray<UMaterialInterface*> Materials;
718       Если (const UMeshPartitionDefinition* const MeshPartitionDefinition = ResolvedMegaMeshActor->GetMeshPartitionDefinition())
720         Если (UMaterialInterface* const MegaMeshMaterial = MeshPartitionDefinition->GetMaterial())
722           Вызывает Materials.Emplace(MegaMeshMaterial)
727       Объявляет — const FAxisAlignedBox3d Bounds = NewComponentMesh.GetBounds();
728       Объявляет — const FVector Center = Bounds.Center();
729       Объявляет — const FTransform SectionToWorld = FTransform(Center);
730       Вызывает MeshTransforms::ApplyTransformInverse(NewComponentMesh, SectionToWorld)
732       Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(ResolvedMegaMeshActor->GetMeshPartitionComponent());
733       Если (ensure(MeshPartitionEditorComponent != nullptr))
735         Объявляет — const FTransform BaseTransform = SectionToWorld * PreviewTransform;
736         Объявляет — const AActor* const NewActor = MeshPartitionEditorComponent->SpawnBaseModifier(MoveTemp(NewComponentMesh), Materials, BaseTransform);
737         Вызывает ensure(NewActor)
743 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-266256"></a>

## UE::MeshPartition::UHeightSculptToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 16 · function

```
UMeshSurfacePointTool * UE::MeshPartition::UHeightSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 16–22

```
18 Объявляет — MeshPartition::UHeightSculptTool* SculptTool = NewObject<MeshPartition::UHeightSculptTool>(SceneState.ToolManager);
19 Вызывает SculptTool->SetWorld(SceneState.World)
20 Вызывает SculptTool->SetDefaultPrimaryBrushID(DefaultPrimaryBrushID)
21 Возвращает SculptTool
```

<a id="sym-266257"></a>

## UE::MeshPartition::UHeightSculptTool::GetAllowStandardEditorGizmos

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 24 · function

```
bool UE::MeshPartition::UHeightSculptTool::GetAllowStandardEditorGizmos()
```

AST · строки 24–27

```
26 Возвращает ToolSettingsProperties && ToolSettingsProperties->bAllowEditorGizmo
```

<a id="sym-266258"></a>

## UE::MeshPartition::UHeightSculptTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 29 · function

```
void UE::MeshPartition::UHeightSculptTool::Setup()
```

AST · строки 29–81

```
32 Записывает в HeightSculptProperties значение NewObject<MeshPartition::UHeightSculptToolProperties>(this)
33 Вызывает HeightSculptProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
34 Вызывает AddToolPropertySource(HeightSculptProperties)
36 Записывает в ToolSettingsProperties значение NewObject<MeshPartition::UHeightSculptToolSettingsProperties>(this)
37 Вызывает ToolSettingsProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
38 Вызывает AddToolPropertySource(ToolSettingsProperties)
40 Вызывает Super::Setup()
44 Если (SymmetryProperties)
46   Записывает в SymmetryProperties->bEnableSymmetry значение false
48 Вызывает SetToolPropertySourceEnabled(UMeshVertexSculptTool::SymmetryProperties, false)
50 Записывает в bApplySymmetry значение false
53 Если (ensure(GizmoProperties) && HeightSculptProperties->bInitializeReferenceTransformFromTarget && Target)
55   Объявляет — FTransform TransformToUse = UE::ToolTarget::GetLocalToWorldTransform(Target);
56   Записывает в GizmoProperties->Position значение TransformToUse.GetLocation()
57   Записывает в GizmoProperties->Rotation значение TransformToUse.GetRotation()
60 Если (const UEditableModifierToolTarget* ModifierTarget = Cast<UEditableModifierToolTarget>(Target))
62   Вызывает ModifierTarget->ConfigurePreviewForRendering(DynamicMeshComponent)
65 Записывает в SculptProperties->bLockBoundaries значение true
68 Записывает в SculptProperties->StampOpacity значение .5f
71 Записывает в ViewProperties->MaterialMode значение EMeshEditingMaterialModes::ExistingMaterial
72 Вызывает ViewProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
75 Записывает в BrushProperties->BrushSize.SizeType значение EBrushToolSizeType::World
76 Записывает в BrushProperties->BrushSize.WorldRadius значение 500.f
77 Записывает в BrushProperties->StrokeType значение EMeshSculptStrokeType::Airbrush
78 Вызывает BrushProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
80 Вызывает CalculateBrushRadius()
```

<a id="sym-266259"></a>

## UE::MeshPartition::UHeightSculptTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 83 · function

```
void UE::MeshPartition::UHeightSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 83–92

```
85 Вызывает HeightSculptProperties->SaveProperties(this, GetPropertyCacheIdentifier())
86 Записывает в HeightSculptProperties значение nullptr
88 Вызывает ToolSettingsProperties->SaveProperties(this, GetPropertyCacheIdentifier())
89 Записывает в ToolSettingsProperties значение nullptr
91 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-266260"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 95 · function

```
void UE::MeshPartition::UHeightSculptTool::RegisterBrushes()
```

AST · строки 95–119

```
97 Объявляет — using namespace UE::Geometry;
99 Вызывает Super::RegisterBrushes()
101 Вызывает ensure(HeightSculptProperties)
104 Вызывает RegisterBrushType((int32)EBrushType::HeightSculpt, LOCTEXT("HeightBrush", "HeightSculpt"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FHeightSculptBrushOp>(HeightSculptProperties); }), NewObject<UMeshSculptBrushOpProps>(this, UE::Geometry::FHeightSculptBrushOp::GetPropertiesClass()))
107 Вызывает RegisterBrushType((int32)EBrushType::HeightSmooth, LOCTEXT("SmoothHeightBrush", "HeightSmooth"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FHeightSmoothBrushOp>(HeightSculptProperties); }), NewObject<UMeshSculptBrushOpProps>(this, UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass( true)))
110 Вызывает RegisterBrushType((int32)EBrushType::HeightFlatten, LOCTEXT("FlattenHeightBrush", "HeightFlatten"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FHeightFlattenBrushOp>(HeightSculptProperties); }), NewObject<UMeshSculptBrushOpProps>(this, UE::Geometry::FHeightFlattenBrushOp::GetPropertiesClass()))
113 Вызывает RegisterBrushType((int32)EBrushType::SlopeErode, LOCTEXT("SlopeErodeBrush", "SlopeErode"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FSlopeErodeBrushOp>(HeightSculptProperties); }), NewObject<UMeshSculptBrushOpProps>(this, UE::Geometry::FSlopeErodeBrushOp::GetPropertiesClass()))
116 Вызывает RegisterSecondaryBrushType((int32)EBrushType::HeightSmooth, LOCTEXT("SecondarySmoothHeightBrush", "HeightSmooth"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FHeightSmoothBrushOp>(HeightSculptProperties); }), NewObject<UMeshSculptBrushOpProps>(this, UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass( false)))
```

<a id="sym-266261"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 105 · function

```
UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0102()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает MakeUnique<UE::Geometry::FHeightSculptBrushOp>(HeightSculptProperties)
```

<a id="sym-266262"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 108 · function

```
UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0202()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Возвращает MakeUnique<UE::Geometry::FHeightSmoothBrushOp>(HeightSculptProperties)
```

<a id="sym-266263"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 111 · function

```
UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0302()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Возвращает MakeUnique<UE::Geometry::FHeightFlattenBrushOp>(HeightSculptProperties)
```

<a id="sym-266264"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 114 · function

```
UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0402()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Возвращает MakeUnique<UE::Geometry::FSlopeErodeBrushOp>(HeightSculptProperties)
```

<a id="sym-266265"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 117 · function

```
UE::MeshPartition::UHeightSculptTool::RegisterBrushes::__anon080a55cc0502()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает MakeUnique<UE::Geometry::FHeightSmoothBrushOp>(HeightSculptProperties)
```

<a id="sym-266266"></a>

## UE::MeshPartition::UHeightSculptTool::GetPropertyCacheIdentifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 121 · function

```
FString UE::MeshPartition::UHeightSculptTool::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "MeshPartition::UHeightSculptTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает TEXT("MeshPartition::UHeightSculptTool")
```

<a id="sym-266267"></a>

## UE::MeshPartition::UHeightSculptTool::RequireConnectivityToHitPointInStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 126 · function

```
bool UE::MeshPartition::UHeightSculptTool::RequireConnectivityToHitPointInStamp() const
```

AST · строки 126–129

```
128 Возвращает bHaveHeightBrushActive && HeightSculptProperties && HeightSculptProperties->bRequireConnectivity
```

<a id="sym-266268"></a>

## UE::MeshPartition::UHeightSculptTool::UpdateBrushType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 131 · function

```
void UE::MeshPartition::UHeightSculptTool::UpdateBrushType(int32 BrushID)
```

AST · строки 131–143

```
133 Записывает в bHaveHeightBrushActive значение BrushID >= (int32)EMeshVertexSculptBrushType::LastValue
134 Вызывает SetToolPropertySourceEnabled(HeightSculptProperties, bHaveHeightBrushActive)
135 Записывает в bDrawWorkPlaneGridLines значение !bHaveHeightBrushActive || HeightSculptProperties->ReferenceSurface == EHeightSculptReferenceSurface::Plane
136 Вызывает SetActiveSecondaryBrushType(bHaveHeightBrushActive ? // Use our own secondary brush if we're using a height brush (int32)EBrushType::HeightSmooth // Our base class (the vertex sculpt tool) uses 0 for the default secondary brush id : 0)
142 Вызывает Super::UpdateBrushType(BrushID)
```

<a id="sym-266269"></a>

## UE::MeshPartition::UHeightSculptTool::ShowWorkPlane

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightSculptTool.cpp, строка 145 · function

```
bool UE::MeshPartition::UHeightSculptTool::ShowWorkPlane() const
```

AST · строки 145–159

```
147 Если (GizmoProperties && !GizmoProperties->bShowPlane)
149   Возвращает false
151 Если (PrimaryBrushOp && (PrimaryBrushOp->GetReferencePlaneType() == FMeshSculptBrushOp::EReferencePlaneType::WorkPlane || PrimaryBrushOp->GetStampAlignmentType() == FMeshSculptBrushOp::EStampAlignmentType::ReferencePlane || PrimaryBrushOp->GetStampAlignmentType() == FMeshSculptBrushOp::EStampAlignmentType::ReferenceSphere))
156   Возвращает true
158 Возвращает Super::ShowWorkPlane()
```

<a id="sym-266270"></a>

## UE::MeshPartition::UHeightmapImportToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 16 · function

```
UInteractiveTool * UE::MeshPartition::UHeightmapImportToolBuilder::BuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 16–21

```
18 Объявляет — MeshPartition::UHeightmapImportTool* NewTool = NewObject<MeshPartition::UHeightmapImportTool>(InSceneState.ToolManager);
19 Вызывает NewTool->SetWorld(InSceneState.World)
20 Возвращает NewTool
```

<a id="sym-266271"></a>

## UE::MeshPartition::UHeightmapImportPropertySet::GetSectionsResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 23 · function

```
FInt32Point UE::MeshPartition::UHeightmapImportPropertySet::GetSectionsResolution() const
```

AST · строки 23–53

```
25 Объявляет — FInt32Point Resolution(0);
27 Если (SectionsGeneration == MeshPartition::EHeightmapImportSectionsGenerationMode::Automatic)
29   Если (MeshResolution.X > 0 && MeshResolution.Y > 0 && MaxTrianglesPerSection > 0)
31     Объявляет — const int32 MaxQuadsPerSection = FMath::DivideAndRoundDown(MaxTrianglesPerSection, 2);
32     Объявляет — const int32 SquareQuadsPerSectionEdge = FMath::Sqrt(static_cast<float>(MaxQuadsPerSection));
34     Объявляет — const int32 ShortEdgeIndex = MeshResolution[0] <= MeshResolution[1] ? 0 : 1;
35     Объявляет — const int32 ShortEdgeNumSections = FMath::DivideAndRoundUp(MeshResolution[ShortEdgeIndex], SquareQuadsPerSectionEdge);
36     Объявляет — const int32 ShortEdgeQuadsPerSection = FMath::DivideAndRoundUp(MeshResolution[ShortEdgeIndex], ShortEdgeNumSections);
38     Объявляет — const int32 LongEdgeNumSections = FMath::DivideAndRoundUp(MeshResolution[1 - ShortEdgeIndex], MaxQuadsPerSection / ShortEdgeQuadsPerSection);
40     Записывает в Resolution значение ShortEdgeIndex == 0 ? FInt32Point(ShortEdgeNumSections, LongEdgeNumSections) : FInt32Point(LongEdgeNumSections, ShortEdgeNumSections)
44 Если (SectionsGeneration == MeshPartition::EHeightmapImportSectionsGenerationMode::Explicit)
46   Если (SectionsResolution.X > 0 && SectionsResolution.Y > 0)
48     Записывает в Resolution значение SectionsResolution
52 Возвращает Resolution
```

<a id="sym-266272"></a>

## UE::MeshPartition::UHeightmapImportPropertySet::GetLocationVolumesResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 55 · function

```
FInt32Point UE::MeshPartition::UHeightmapImportPropertySet::GetLocationVolumesResolution() const
```

AST · строки 55–58

```
57 Возвращает bCreateLocationVolumes ? LocationVolumesResolution : FInt32Point{0}
```

<a id="sym-266273"></a>

## UE::MeshPartition::UHeightmapImportTool::SetWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 60 · function

```
void UE::MeshPartition::UHeightmapImportTool::SetWorld(UWorld * InWorld)
```

AST · строки 60–68

```
62 Записывает в World значение InWorld
64 Если (Properties)
66   Записывает в Properties->bWorldPartitionIsAvailable значение World && World->GetWorldPartition() != nullptr
```

<a id="sym-266274"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 70 · function

```
void UE::MeshPartition::UHeightmapImportTool::Setup()
```

AST · строки 70–93

```
72 Вызывает Super::Setup()
74 Вызывает SetToolDisplayName(LOCTEXT("MegaMeshImportHeightmap", "Import Heightmap"))
76 Записывает в Properties значение NewObject<MeshPartition::UHeightmapImportPropertySet>(this)
77 Записывает в Properties->bWorldPartitionIsAvailable значение World && World->GetWorldPartition() != nullptr
79 Вызывает Properties->RestoreProperties(this)
81 Вызывает Properties->WatchProperty(Properties->HeightmapFile.FilePath, [this](const FString&) { UpdateDisplayMessage(); })
82 Вызывает Properties->WatchProperty(Properties->MeshResolution, [this](const FInt32Point&) { UpdateDisplayMessage(); })
83 Вызывает Properties->WatchProperty(Properties->MeshSize, [this](const FVector&) { UpdateDisplayMessage(); })
84 Вызывает Properties->WatchProperty(Properties->SectionsGeneration, [this](const MeshPartition::EHeightmapImportSectionsGenerationMode&) { UpdateDisplayMessage(); })
85 Вызывает Properties->WatchProperty(Properties->MaxTrianglesPerSection, [this](const int32&) { UpdateDisplayMessage(); })
86 Вызывает Properties->WatchProperty(Properties->SectionsResolution, [this](const FInt32Point&) { UpdateDisplayMessage(); })
87 Вызывает Properties->WatchProperty(Properties->bSaveAndUnload, [this](const bool&) { UpdateDisplayMessage(); })
88 Вызывает Properties->WatchProperty(Properties->bCreateLocationVolumes, [this](const bool&) { UpdateDisplayMessage(); })
89 Вызывает Properties->WatchProperty(Properties->LocationVolumesResolution, [this](const FInt32Point&) { UpdateDisplayMessage(); })
90 Вызывает UpdateDisplayMessage()
92 Вызывает AddToolPropertySource(Properties)
```

<a id="sym-266275"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 81 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0102(const FString&)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this]
81 Вызывает UpdateDisplayMessage()
```

<a id="sym-266276"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 82 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0202(const FInt32Point&)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [this]
82 Вызывает UpdateDisplayMessage()
```

<a id="sym-266277"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 83 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0302(const FVector&)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Вызывает UpdateDisplayMessage()
```

<a id="sym-266278"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 84 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0402(const MeshPartition::EHeightmapImportSectionsGenerationMode&)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Вызывает UpdateDisplayMessage()
```

<a id="sym-266279"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 85 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0502(const int32&)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает UpdateDisplayMessage()
```

<a id="sym-266280"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 86 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0602(const FInt32Point&)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Вызывает UpdateDisplayMessage()
```

<a id="sym-266281"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0702

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 87 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0702(const bool&)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Вызывает UpdateDisplayMessage()
```

<a id="sym-266282"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0802

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 88 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0802(const bool&)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Вызывает UpdateDisplayMessage()
```

<a id="sym-266283"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0902

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 89 · function

```
UE::MeshPartition::UHeightmapImportTool::Setup::__anon6cbaa98a0902(const FInt32Point&)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Вызывает UpdateDisplayMessage()
```

<a id="sym-266284"></a>

## UE::MeshPartition::UHeightmapImportTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 95 · function

```
void UE::MeshPartition::UHeightmapImportTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 95–99

```
97 Вызывает Super::OnPropertyModified(PropertySet, Property)
98 Вызывает UpdateDisplayMessage()
```

<a id="sym-266285"></a>

## UE::MeshPartition::UHeightmapImportTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 101 · function

```
void UE::MeshPartition::UHeightmapImportTool::Shutdown(EToolShutdownType InShutdownType)
```

AST · строки 101–135

```
103 Если (InShutdownType != EToolShutdownType::Accept)
105   Завершает вызов без значения
108 Вызывает Properties->SaveProperties(this)
112 Объявляет — const bool bSaveAndUnload = Properties->bSaveAndUnload;
114 Если (!bSaveAndUnload)
116   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshPartitionHeightmapImportTransaction", "Import Heightmap to Mesh Partition"))
119 Объявляет — MeshPartition::FHeightmapImporter Importer(GetParams());
121 Объявляет — FPackageSourceControlHelper SourceControlHelper;
122 Если (!Importer.Import(&SourceControlHelper))
124   Вызывает GetToolManager()->DisplayMessage(Importer.GetErrorText(), EToolMessageLevel::UserError)
127 Если (!bSaveAndUnload)
129   Вызывает GetToolManager()->EndUndoTransaction()
131 Иначе
131   Если (GEditor)
133     Вызывает GEditor->ResetTransaction(LOCTEXT("MeshPartitionHeightmapImportResetTransaction", "Import Heightmap to Mesh Partition (Save and Unload)"))
```

<a id="sym-266286"></a>

## UE::MeshPartition::UHeightmapImportTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 137 · function

```
void UE::MeshPartition::UHeightmapImportTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 137–180

```
139 Если (CanAccept())
141   Объявляет — const FHeightmapImportParams Params = GetParams();
143   Объявляет — const TArray<FSectionInfo> SectionInfos = MeshPartition::FHeightmapImporter::GetSectionInfos(Params);
145   Если (SectionInfos.Num() > 0)
147     Объявляет — FPrimitiveDrawInterface *const PDI = RenderAPI->GetPrimitiveDrawInterface();
149     Объявляет — const FVector2d MeshOffset = -FVector2d{ Params.MeshSize} * 0.5;
151     Объявляет — auto DrawLine = [PDI, &MeshOffset, &MeshSize = Params.MeshSize](const FVector2d& UVStart, const FVector2d& UVEnd) { const FVector3d Start = {MeshOffset.X + UVStart.X * MeshSize.X, MeshOffset.Y + UVStart.Y * MeshSize.Y, 0.0}; const FVector3d End = {MeshOffset.X + UVEnd.X * MeshSize.X, MeshOffset.Y + UVEnd.Y * MeshSize.Y, 0.0}; PDI->DrawLine(Start, End, FLinearColor::Yellow, SDPG_World); };
161     Вызывает DrawLine({0.0, 0.0}, {1.0, 0.0})
162     Вызывает DrawLine({0.0, 0.0}, {0.0, 1.0})
164     Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionInfos.Num(); ++SectionIndex)
166       Объявляет — const FSectionInfo& SectionInfo = SectionInfos[SectionIndex];
168       Если (SectionInfo.IndexXY.X == 0)
170         Вызывает DrawLine({0.0, SectionInfo.MaxUV.Y}, {1.0, SectionInfo.MaxUV.Y})
173       Если (SectionInfo.IndexXY.Y == 0)
175         Вызывает DrawLine({SectionInfo.MaxUV.X, 0.0}, {SectionInfo.MaxUV.X, 1.0})
```

<a id="sym-266287"></a>

## UE::MeshPartition::UHeightmapImportTool::Render::__anon6cbaa98a0a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 152 · function

```
UE::MeshPartition::UHeightmapImportTool::Render::__anon6cbaa98a0a02(const FVector2d& UVStart, const FVector2d& UVEnd)
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — [PDI, &MeshOffset, &MeshSize = Params.MeshSize]
153 Объявляет — const FVector3d Start = {MeshOffset.X + UVStart.X * MeshSize.X, MeshOffset.Y + UVStart.Y * MeshSize.Y, 0.0};
154 Объявляет — const FVector3d End = {MeshOffset.X + UVEnd.X * MeshSize.X, MeshOffset.Y + UVEnd.Y * MeshSize.Y, 0.0};
156 Вызывает PDI->DrawLine(Start, End, FLinearColor::Yellow, SDPG_World)
```

<a id="sym-266288"></a>

## UE::MeshPartition::UHeightmapImportTool::IsConfigurationValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 182 · function

```
bool UE::MeshPartition::UHeightmapImportTool::IsConfigurationValid(FText * OutErrorMessage) const
```

AST · строки 182–249

```
184 Если (Properties->bSaveAndUnload && World->GetPackage()->GetLoadedPath().IsEmpty())
186   Если (OutErrorMessage)
188     Записывает в *OutErrorMessage значение LOCTEXT("SaveLevelFirst", "The current level must be saved before using \"Save and Unload\". Please save the level and try again.")
191   Возвращает false
194 Объявляет — const FInt32Point SectionsResolution = Properties->GetSectionsResolution();
195 Объявляет — const FInt32Point LocationVolumesResolution = Properties->GetLocationVolumesResolution();
197 Если (Properties->HeightmapFile.FilePath.IsEmpty())
200   Возвращает false
203 Если (!Properties->HeightmapFile.FilePath.EndsWith(".png"))
205   Если (OutErrorMessage)
207     Записывает в *OutErrorMessage значение LOCTEXT("HeightmapMustBePng", "Heightmap file must be a .png file.")
209   Возвращает false
212 Если (Properties->MeshResolution.X <= 0 || Properties->MeshResolution.Y <= 0)
214   Если (OutErrorMessage)
216     Записывает в *OutErrorMessage значение LOCTEXT("InvalidMeshResolution", "Mesh resolution must be greater than zero.")
218   Возвращает false
221 Если (Properties->MeshSize.X <= 0 || Properties->MeshSize.Y <= 0)
223   Если (OutErrorMessage)
225     Записывает в *OutErrorMessage значение LOCTEXT("InvalidMeshSize", "Mesh size must be greater than zero.")
227   Возвращает false
230 Если (SectionsResolution.X <= 0 || SectionsResolution.Y <= 0)
232   Если (OutErrorMessage)
234     Записывает в *OutErrorMessage значение LOCTEXT("InvalidSectionsResolution", "Sections resolution must be greater than zero.")
236   Возвращает false
239 Если (LocationVolumesResolution.X < 0 || LocationVolumesResolution.Y < 0)
241   Если (OutErrorMessage)
243     Записывает в *OutErrorMessage значение LOCTEXT("InvalidLocationVolumesResolution", "Location volumes resolution must not be negative.")
245   Возвращает false
248 Возвращает true
```

<a id="sym-266289"></a>

## UE::MeshPartition::UHeightmapImportTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 251 · function

```
bool UE::MeshPartition::UHeightmapImportTool::CanAccept() const
```

AST · строки 251–259

```
253 Если (!World || !World->GetWorldPartition())
255   Возвращает false
258 Возвращает IsConfigurationValid()
```

<a id="sym-266290"></a>

## UE::MeshPartition::UHeightmapImportTool::UpdateDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 260 · function

```
void UE::MeshPartition::UHeightmapImportTool::UpdateDisplayMessage() const
```

AST · строки 260–301

```
262 Если (!World || !World->GetWorldPartition())
264   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("MeshPartition_WorldPartitionRequired", "Mesh Partition requires World Partition to be enabled."), EToolMessageLevel::UserError)
267   Завершает вызов без значения
270 Объявляет — FText ConfigErrorMessage;
271 Если (!IsConfigurationValid(&ConfigErrorMessage))
273   Вызывает GetToolManager()->DisplayMessage(ConfigErrorMessage, EToolMessageLevel::UserError)
274   Завершает вызов без значения
277 Объявляет — const int64 Threshold = 2048LL * 2048 * 2;
278 Объявляет — const int64 ThresholdSaveAndUnload = Threshold * 4 * 4;
280 Объявляет — const bool bSaveAndUnloadEnabled = Properties->bSaveAndUnload;
281 Объявляет — const int64 NumTriangles = 2LL * static_cast<int64>(Properties->MeshResolution.X) * static_cast<int64>(Properties->MeshResolution.Y);
283 Объявляет — FText Message;
285 Если (!bSaveAndUnloadEnabled && NumTriangles >= Threshold)
287   Записывает в Message значение FText::Format( LOCTEXT("LargeResolution", "Imported mesh will consist of {0} triangles.{1}"), FText::AsNumber(NumTriangles), LOCTEXT("EnableSaveAndUnload", " Consider enabling \"Save and Unload\" to limit memory consumption."))
293 Если (bSaveAndUnloadEnabled && NumTriangles >= ThresholdSaveAndUnload)
295   Записывает в Message значение FText::Format( LOCTEXT("LargeResolutionSaveAndUnload", "Imported mesh will consist of {0} triangles."), FText::AsNumber(NumTriangles))
300 Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
```

<a id="sym-266291"></a>

## UE::MeshPartition::UHeightmapImportTool::GetParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionHeightmapImportTool.cpp, строка 303 · function

```
FHeightmapImportParams UE::MeshPartition::UHeightmapImportTool::GetParams() const
```

AST · строки 303–315

```
305 Объявляет — FHeightmapImportParams Params;
306 Записывает в Params.World значение World
307 Записывает в Params.HeightmapFilename значение Properties->HeightmapFile.FilePath
308 Записывает в Params.MeshResolution значение Properties->MeshResolution
309 Записывает в Params.MeshSize значение Properties->MeshSize
310 Записывает в Params.SectionsResolution значение Properties->GetSectionsResolution()
311 Записывает в Params.bSaveAndUnload значение Properties->bSaveAndUnload
312 Записывает в Params.LocationVolumesResolution значение Properties->GetLocationVolumesResolution()
314 Возвращает Params
```

<a id="sym-266292"></a>

## UE::MeshPartition::UMergeToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 33 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UMergeToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 33–43

```
35 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMeshPartitionComponentBackedTarget::StaticClass(), });
42 Возвращает TypeRequirements
```

<a id="sym-266293"></a>

## UE::MeshPartition::UMergeToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 45 · function

```
bool UE::MeshPartition::UMergeToolBuilder::CanBuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 45–48

```
47 Возвращает (InSceneState.TargetManager->CountSelectedAndTargetable(InSceneState, GetTargetRequirements()) > 1)
```

<a id="sym-266294"></a>

## UE::MeshPartition::UMergeToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 50 · function

```
UMultiSelectionMeshEditingTool * UE::MeshPartition::UMergeToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

AST · строки 50–53

```
52 Возвращает NewObject<MeshPartition::UMergeTool>(InSceneState.ToolManager)
```

<a id="sym-266295"></a>

## UE::MeshPartition::UMergeTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 57 · function

```
void UE::MeshPartition::UMergeTool::Setup()
```

AST · строки 57–64

```
59 Вызывает Super::Setup()
61 Записывает в MergeProperties значение NewObject<MeshPartition::UMergeToolProperties>(this)
62 Вызывает AddToolPropertySource(MergeProperties)
63 Вызывает MergeProperties->RestoreProperties(this)
```

<a id="sym-266296"></a>

## UE::MeshPartition::UMergeTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 66 · function

```
void UE::MeshPartition::UMergeTool::OnShutdown(EToolShutdownType InShutdownType)
```

AST · строки 66–74

```
68 Вызывает MergeProperties->SaveProperties(this)
70 Если (InShutdownType == EToolShutdownType::Accept)
72   Вызывает Merge()
```

<a id="sym-266297"></a>

## UE::MeshPartition::UMergeTool::Merge

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMergeTool.cpp, строка 76 · function

```
void UE::MeshPartition::UMergeTool::Merge()
```

AST · строки 76–177

```
78 Объявляет — static FGetMeshParameters GetMeshParams;
79 Записывает в GetMeshParams.bWantMeshTangents значение true
81 Объявляет — TArray<FDynamicMesh3> InputMeshes;
82 Вызывает InputMeshes.Reserve(Targets.Num())
83 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
85   Вызывает InputMeshes.Add(ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx], GetMeshParams))
88 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CombineMeshesToolTransactionName", "Merge Meshes"))
90 Объявляет — FDynamicMesh3 AccumulatedMesh;
91 Вызывает AccumulatedMesh.EnableTriangleGroups()
92 Вызывает AccumulatedMesh.EnableAttributes()
93 Вызывает AccumulatedMesh.Attributes()->EnableTangents()
94 Вызывает AccumulatedMesh.Attributes()->EnableMaterialID()
95 Вызывает AccumulatedMesh.Attributes()->EnablePrimaryColors()
97 Объявляет — constexpr int SkipIndex = 0;
98 Объявляет — AActor* SkipActor = ToolTarget::GetTargetActor(Targets[SkipIndex]);
99 Вызывает check(SkipActor)
101 Объявляет — FTransform TargetToWorld = SkipActor->GetRootComponent()->GetComponentTransform();
104 Объявляет — FScopedSlowTask SlowTask(Targets.Num() + 2, LOCTEXT("CombineMeshesBuild", "Building merged mesh ..."));
106 Вызывает SlowTask.MakeDialog()
108 Цикл — for (int32 SectionIdx = 0; SectionIdx < Targets.Num(); SectionIdx++)
110   Вызывает SlowTask.EnterProgressFrame(1)
112   Объявляет — FDynamicMesh3& SectionMesh = InputMeshes[SectionIdx];
114   Если (SectionIdx != SkipIndex)
116     Объявляет — UPrimitiveComponent* SectionComponent = ToolTarget::GetTargetComponent(Targets[SectionIdx]);
117     Объявляет — FTransform ComponentToWorld = SectionComponent->GetComponentTransform();
122     Объявляет — const FTransform3d ComponentToTarget = ComponentToWorld * TargetToWorld.Inverse();
124     Вызывает MeshTransforms::ApplyTransform(SectionMesh, ComponentToTarget, true)
127   Вызывает AccumulatedMesh.AppendWithOffsets(SectionMesh)
130 Вызывает SlowTask.EnterProgressFrame(1)
133 Если (MergeProperties->bWeldEdges)
135   Объявляет — FMergeCoincidentMeshEdges Merger(&AccumulatedMesh);
136   Записывает в Merger.MergeVertexTolerance значение 0.0001
137   Записывает в Merger.MergeSearchTolerance значение 2 * Merger.MergeVertexTolerance
138   Записывает в Merger.OnlyUniquePairs значение false
139   Записывает в Merger.bWeldAttrsOnMergedEdges значение true
142   Вызывает ensure(Merger.Apply())
145 Вызывает SlowTask.EnterProgressFrame(1)
150 Объявляет — MeshPartition::USectionToolTarget* SectionToolTarget = CastChecked<MeshPartition::USectionToolTarget>(Targets[0]);
152 Объявляет — FComponentMaterialSet NewMaterialSet;
153 Записывает в NewMaterialSet.Materials значение ToolTarget::GetMaterialSet(Targets[0]).Materials
154 Вызывает ToolTarget::CommitDynamicMeshUpdate(Targets[0], AccumulatedMesh, true, FConversionToMeshDescriptionOptions(), &NewMaterialSet)
158 Вызывает ToolTarget::CommitMaterialSetUpdate(Targets[0], NewMaterialSet, false)
161 Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), SkipActor)
166 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RemoveSources", "Remove Inputs"))
168 Цикл — for (int Idx = 1; Idx < Targets.Num(); Idx++)
170   Объявляет — AActor* Actor = ToolTarget::GetTargetActor(Targets[Idx]);
171   Вызывает Actor->Destroy()
173 Вызывает GetToolManager()->EndUndoTransaction()
176 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-266298"></a>

## FMegaMeshModelingToolCommands::FMegaMeshModelingToolCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.cpp, строка 10 · function

```
FMegaMeshModelingToolCommands::FMegaMeshModelingToolCommands()
```

AST · строки 10–18

```
11 Инициализирует — : TCommands<FMegaMeshModelingToolCommands>( "MegaMeshModelingToolCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "MegaMeshModelingToolCommands", "Mesh Partition Modeling Tools"), // Localized context name for displaying NAME_None, // Parent FMegaMeshModelingToolsStyle::Get()->GetStyleSetName() // Icon Style Set )
17 Пустое тело функции.
```

<a id="sym-266299"></a>

## FMegaMeshModelingToolCommands::RegisterCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.cpp, строка 20 · function

```
void FMegaMeshModelingToolCommands::RegisterCommands()
```

AST · строки 20–33

```
22 Вызывает UI_COMMAND(MegaMeshToolsTabButton, "MeshPartition", "Mesh Partition Modeling Toolset", EUserInterfaceActionType::RadioButton, FInputChord())
23 Вызывает UI_COMMAND(BeginConvertMeshTool, "Convert", "Convert the target mesh into a new Mesh Partition actor", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(BeginSplitMeshTool, "Split", "Split a mesh into multiple Mesh Partition section actors", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(BeginMergeMeshTool, "Merge", "Merges multiple Mesh Partition sections into a single section actor", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает UI_COMMAND(BeginResectionMeshTool, "Resection", "Merges and then divides selected mesh sections", EUserInterfaceActionType::ToggleButton, FInputChord())
27 Вызывает UI_COMMAND(BeginStitchMeshTool, "Stitch", "Stitch a regular mesh into a Mesh Partition section", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND(BeginHeightmapImport, "Import Heightmap", "Create a new Mesh Partition from a heightmap", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(BeginHeightSculptTool, "Height Sculpt", "Sculpt height based on a reference surface", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(BeginExpandMeshTool, "Expand", "Insert new Mesh Partition sections at section boundaries", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(BeginCreateMegaMeshRectangleTool, "Create Rectangle", "Create a new rectangular Mesh Partition", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(BeginAddModifierTool, "Add Modifier", "Create a new Mesh Partition modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-266300"></a>

## UE::Geometry::FMegaMeshToolActionCommands::FMegaMeshToolActionCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.cpp, строка 36 · function

```
UE::Geometry::FMegaMeshToolActionCommands::FMegaMeshToolActionCommands()
```

Границы Ctags · строки 36–44

```
43 Пустое тело функции.
```

<a id="sym-266301"></a>

## UE::Geometry::FMegaMeshToolActionCommands::RegisterAllToolActions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.cpp, строка 45 · function

```
void UE::Geometry::FMegaMeshToolActionCommands::RegisterAllToolActions()
```

Передаёт управление UE::Geometry::FMegaMeshHeightSculptToolCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 45–48

```
47 Вызывает UE::Geometry::FMegaMeshHeightSculptToolCommands::Register()
```

<a id="sym-266302"></a>

## UE::Geometry::FMegaMeshToolActionCommands::UnregisterAllToolActions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.cpp, строка 49 · function

```
void UE::Geometry::FMegaMeshToolActionCommands::UnregisterAllToolActions()
```

Передаёт управление UE::Geometry::FMegaMeshHeightSculptToolCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 49–52

```
51 Вызывает UE::Geometry::FMegaMeshHeightSculptToolCommands::Unregister()
```

<a id="sym-266303"></a>

## FMegaMeshModelingToolCommands::FMegaMeshModelingToolCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 12 · prototype

```
FMegaMeshModelingToolCommands::FMegaMeshModelingToolCommands()
```

[Разбор связанной реализации](symbols-0267.md#sym-266298)

<a id="sym-266304"></a>

## FMegaMeshModelingToolCommands::RegisterCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 29 · prototype

```
void FMegaMeshModelingToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0267.md#sym-266299)

Комментарий исходника

```
Initialize commands
```

<a id="sym-266305"></a>

## UE::Geometry::FMegaMeshToolActionCommands::FMegaMeshToolActionCommands

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 38 · prototype

```
UE::Geometry::FMegaMeshToolActionCommands::FMegaMeshToolActionCommands()
```

[Разбор связанной реализации](symbols-0267.md#sym-266300)

<a id="sym-266306"></a>

## UE::Geometry::FMegaMeshToolActionCommands::RegisterAllToolActions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 40 · prototype

```
void UE::Geometry::FMegaMeshToolActionCommands::RegisterAllToolActions()
```

[Разбор связанной реализации](symbols-0267.md#sym-266301)

<a id="sym-266307"></a>

## UE::Geometry::FMegaMeshToolActionCommands::UnregisterAllToolActions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 41 · prototype

```
void UE::Geometry::FMegaMeshToolActionCommands::UnregisterAllToolActions()
```

[Разбор связанной реализации](symbols-0267.md#sym-266302)

<a id="sym-266308"></a>

## UE::Geometry::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolCommands.h, строка 60 · prototype

```
UE::Geometry::DECLARE_TOOL_ACTION_COMMANDS(FMegaMeshHeightSculptToolCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-266309"></a>

## FMegaMeshModelingToolsStyle::InContent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.cpp, строка 21 · function

```
FString FMegaMeshModelingToolsStyle::InContent(const FString & InRelativePath,const ANSICHAR * InExtension)
```

AST · строки 21–25

```
23 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MeshPartition"))->GetContentDir();
24 Возвращает (ContentDir / InRelativePath) + InExtension
```

<a id="sym-266310"></a>

## FMegaMeshModelingToolsStyle::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.cpp, строка 28 · function

```
TSharedPtr<class ISlateStyle> FMegaMeshModelingToolsStyle::Get()
```

AST · строки 28–28

```
28 Возвращает StyleSet
```

<a id="sym-266311"></a>

## FMegaMeshModelingToolsStyle::GetStyleSetName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.cpp, строка 30 · function

```
FName FMegaMeshModelingToolsStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName ModelingToolsStyleName(TEXT("MegaMeshModelingToolsStyle"));
33 Возвращает ModelingToolsStyleName
```

<a id="sym-266312"></a>

## FMegaMeshModelingToolsStyle::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMegaMeshModelingToolsStyle::Initialize()
```

AST · строки 37–79

```
40 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
41 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
44 Если (StyleSet.IsValid())
46   Завершает вызов без значения
49 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
50 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("MeshPartition"))->GetContentDir())
51 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
54 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.MegaMeshToolsTabButton", new IMAGE_BRUSH_SVG("Icons/ModelingSphere", Icon40x40))
55 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.MegaMeshToolsTabButton.Small", new IMAGE_BRUSH_SVG("Icons/ModelingSphere", Icon20x20))
56 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginCreateMegaMeshRectangleTool", new IMAGE_PLUGIN_BRUSH( "Icons/ModelingRectangle_x40", Icon40x40))
57 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginCreateMegaMeshRectangleTool.Small", new IMAGE_PLUGIN_BRUSH( "Icons/ModelingRectangle_x40", Icon20x20))
58 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginConvertMeshTool", new IMAGE_BRUSH_SVG("Icons/ConvertMesh", Icon40x40))
59 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginConvertMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/ConvertMesh", Icon20x20))
60 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginSplitMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon40x40))
61 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginSplitMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon20x20))
62 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginMergeMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon40x40))
63 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginMergeMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon20x20))
64 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginResectionMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon40x40))
65 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginResectionMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon20x20))
66 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginExpandMeshTool", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon40x40))
67 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginExpandMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon20x20))
68 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginStitchMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/StitchMesh_40x", Icon40x40))
69 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginStitchMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/StitchMesh_40x", Icon20x20))
70 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginHeightmapImport", new IMAGE_BRUSH_SVG("Icons/HeightmapImport", Icon40x40))
71 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginHeightmapImport.Small", new IMAGE_BRUSH_SVG("Icons/HeightmapImport", Icon20x20))
72 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginHeightSculptTool", new IMAGE_PLUGIN_BRUSH("Icons/HeightSculpt_40x", Icon40x40))
73 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginHeightSculptTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/HeightSculpt_40x", Icon20x20))
74 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginAddModifierTool", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon40x40))
75 Вызывает StyleSet->Set("MegaMeshModelingToolCommands.BeginAddModifierTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon20x20))
78 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-266313"></a>

## FMegaMeshModelingToolsStyle::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.cpp, строка 82 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMegaMeshModelingToolsStyle::Shutdown()
```

AST · строки 82–90

```
84 Если (StyleSet.IsValid())
86   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
87   Вызывает ensure(StyleSet.IsUnique())
88   Вызывает StyleSet.Reset()
```

<a id="sym-266314"></a>

## FMegaMeshModelingToolsStyle::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.h, строка 12 · prototype

```
void FMegaMeshModelingToolsStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-0267.md#sym-266320)

<a id="sym-266315"></a>

## FMegaMeshModelingToolsStyle::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.h, строка 14 · prototype

```
void FMegaMeshModelingToolsStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 56](symbols-0267.md#sym-266321)

<a id="sym-266316"></a>

## FMegaMeshModelingToolsStyle::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.h, строка 16 · prototype

```
TSharedPtr<class ISlateStyle> FMegaMeshModelingToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0267.md#sym-266310)

<a id="sym-266317"></a>

## FMegaMeshModelingToolsStyle::GetStyleSetName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.h, строка 18 · prototype

```
FName FMegaMeshModelingToolsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0267.md#sym-266311)

<a id="sym-266318"></a>

## FMegaMeshModelingToolsStyle::InContent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsStyle.h, строка 20 · prototype

```
FString FMegaMeshModelingToolsStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0267.md#sym-266309)

<a id="sym-266319"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogMegaMeshModelingToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-266320"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 41 · function

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::StartupModule()
```

AST · строки 41–48

```
43 Вызывает FMegaMeshModelingToolsStyle::Initialize()
44 Вызывает FMegaMeshModelingToolCommands::Register()
45 Вызывает Geometry::FMegaMeshToolActionCommands::RegisterAllToolActions()
47 Вызывает IModularFeatures::Get().RegisterModularFeature(IModelingModeToolExtension::GetModularFeatureName(), this)
```

<a id="sym-266321"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 50 · function

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::ShutdownModule()
```

AST · строки 50–57

```
52 Вызывает IModularFeatures::Get().UnregisterModularFeature(IModelingModeToolExtension::GetModularFeatureName(), this)
54 Вызывает Geometry::FMegaMeshToolActionCommands::UnregisterAllToolActions()
55 Вызывает FMegaMeshModelingToolCommands::Unregister()
56 Вызывает FMegaMeshModelingToolsStyle::Shutdown()
```

<a id="sym-266322"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 59 · function

```
FText UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionName()
```

Возвращает результат LOCTEXT с аргументами "MegaMeshTools_ExtensionName", "MeshPartitionTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("MegaMeshTools_ExtensionName", "MeshPartitionTools")
```

<a id="sym-266323"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetToolSectionName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 64 · function

```
FText UE::MeshPartition::FMegaMeshModelingToolsetModule::GetToolSectionName()
```

Возвращает результат LOCTEXT с аргументами "MegaMeshTools_SectionName", "Mesh Partition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("MegaMeshTools_SectionName", "Mesh Partition")
```

<a id="sym-266324"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 69 · function

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools(const FExtensionToolQueryInfo & Info,TArray<FExtensionToolDescription> & OutTools)
```

AST · строки 69–160

```
71 Объявляет — const FMegaMeshModelingToolCommands& Commands = FMegaMeshModelingToolCommands::Get();
73 Объявляет — FExtensionToolDescription ToolDesc;
74 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshConvertTool", "Mesh Partition Convert")
75 Записывает в ToolDesc.ToolCommand значение Commands.BeginConvertMeshTool
76 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UConvertToolBuilder>()
77 Вызывает OutTools.Add(ToolDesc)
81 Объявляет — FExtensionToolDescription ToolDesc;
82 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshSplitTool", "Mesh Partition Split")
83 Записывает в ToolDesc.ToolCommand значение Commands.BeginSplitMeshTool
84 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::USplitToolBuilder>()
85 Вызывает OutTools.Add(ToolDesc)
89 Объявляет — FExtensionToolDescription ToolDesc;
90 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshMergeTool", "Mesh Partition Merge")
91 Записывает в ToolDesc.ToolCommand значение Commands.BeginMergeMeshTool
92 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UMergeToolBuilder>()
93 Вызывает OutTools.Add(ToolDesc)
97 Объявляет — FExtensionToolDescription ToolDesc;
98 Записывает в ToolDesc.ToolName значение LOCTEXT("MeshPartitionResectionTool", "Mesh Partition Resection")
99 Записывает в ToolDesc.ToolCommand значение Commands.BeginResectionMeshTool
100 Записывает в ToolDesc.ToolBuilder значение NewObject<UMeshPartitionResectionToolBuilder>()
101 Вызывает OutTools.Add(ToolDesc)
105 Объявляет — FExtensionToolDescription ToolDesc;
106 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshStitchTool", "Mesh Partition Stitch")
107 Записывает в ToolDesc.ToolCommand значение Commands.BeginStitchMeshTool
108 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UStitchToolBuilder>()
109 Вызывает OutTools.Add(ToolDesc)
113 Объявляет — FExtensionToolDescription ToolDesc;
114 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshHeightmapImport", "Mesh Partition Heightmap Import")
115 Записывает в ToolDesc.ToolCommand значение Commands.BeginHeightmapImport
116 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UHeightmapImportToolBuilder>()
117 Вызывает OutTools.Add(ToolDesc)
121 Объявляет — FExtensionToolDescription ToolDesc;
122 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshHeightSculpt", "Mesh Partition Height Sculpt")
123 Записывает в ToolDesc.ToolCommand значение Commands.BeginHeightSculptTool
124 Объявляет — TObjectPtr<MeshPartition::UHeightSculptToolBuilder> ToolBuilder = NewObject<MeshPartition::UHeightSculptToolBuilder>();
125 Записывает в ToolBuilder->StylusAPI значение Info.StylusAPI
126 Записывает в ToolDesc.ToolBuilder значение ToolBuilder
127 Записывает в ToolDesc.ToolCommandsGetter значение []() -> const UE::IInteractiveToolCommandsInterface& { return Geometry::FMegaMeshHeightSculptToolCommands::Get(); }
131 Вызывает OutTools.Add(ToolDesc)
135 Объявляет — FExtensionToolDescription ToolDesc;
136 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshCreateRectangle", "Mesh Partition Create Rectangle")
137 Записывает в ToolDesc.ToolCommand значение FMegaMeshModelingToolCommands::Get().BeginCreateMegaMeshRectangleTool
138 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UCreateMeshToolBuilder>()
139 Объявляет — MeshPartition::UCreateMeshToolBuilder* Builder = StaticCast< MeshPartition::UCreateMeshToolBuilder*>(ToolDesc.ToolBuilder);
140 Записывает в Builder->ShapeType значение MeshPartition::UCreateMeshToolBuilder::EMakeMeshShapeType::Rectangle
141 Вызывает OutTools.Add(ToolDesc)
145 Объявляет — FExtensionToolDescription ToolDesc;
146 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshAddModifier", "Mesh Partition Add Modifier")
147 Записывает в ToolDesc.ToolCommand значение FMegaMeshModelingToolCommands::Get().BeginAddModifierTool
148 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UPlaceModifierToolBuilder>()
149 Вызывает OutTools.Add(ToolDesc)
153 Объявляет — FExtensionToolDescription ToolDesc;
154 Записывает в ToolDesc.ToolName значение LOCTEXT("MegaMeshExpandTool", "Mesh Partition Expand")
155 Записывает в ToolDesc.ToolCommand значение Commands.BeginExpandMeshTool
156 Записывает в ToolDesc.ToolBuilder значение NewObject<MeshPartition::UExpandToolBuilder>()
157 Вызывает OutTools.Add(ToolDesc)
```

<a id="sym-266325"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools::__anonca2ddfd90102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 128 · function

```
const UE::IInteractiveToolCommandsInterface & UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools::__anonca2ddfd90102()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает Geometry::FMegaMeshHeightSculptToolCommands::Get()
```

<a id="sym-266326"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionExtendedInfo

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 162 · function

```
bool UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & OutInfo)
```

AST · строки 162–166

```
164 Записывает в OutInfo.ExtensionCommand значение FMegaMeshModelingToolCommands::Get().MegaMeshToolsTabButton
165 Возвращает true
```

<a id="sym-266327"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionToolTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModelingToolsetModule.cpp, строка 168 · function

```
bool UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionToolTargets(TArray<TSubclassOf<UToolTargetFactory>> & OutToolTargetFactories)
```

AST · строки 168–176

```
170 Вызывает OutToolTargetFactories.Add(UMultiSectionToolTargetFactory::StaticClass())
171 Вызывает OutToolTargetFactories.Add(MeshPartition::USectionToolTargetFactory::StaticClass())
172 Вызывает OutToolTargetFactories.Add(UMeshPartitionToolTargetFactory::StaticClass())
173 Вызывает OutToolTargetFactories.Add(MeshPartition::UModifierToolTargetFactory::StaticClass())
174 Вызывает OutToolTargetFactories.Add(MeshPartition::UEditableModifierToolTargetFactory::StaticClass())
175 Возвращает true
```

<a id="sym-266328"></a>

## UE::MeshPartition::UModifierToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 30 · function

```
void UE::MeshPartition::UModifierToolTarget::Initialize(MeshPartition::UModifierComponent * ModifierComponent)
```

AST · строки 30–49

```
32 Записывает в TargetModifier значение ModifierComponent
33 Вызывает InitializeComponent(ModifierComponent)
34 Вызывает PreviewSections.Empty()
35 Если (UMeshPartitionEditorComponent* EditorComponent = ModifierComponent->GetMeshPartitionEditorComponent())
37   Объявляет — TArray<MeshPartition::UModifierComponent*> ModifiersToProcess = GetModifiersToProcess();
38   Перебор — for (MeshPartition::UModifierComponent* Modifier : ModifiersToProcess)
40     Если (Modifier->IsBase())
42       Если (MeshPartition::APreviewSection* PreviewSection = Modifier->GetPreviewSection())
44         Вызывает PreviewSections.Add(PreviewSection)
```

<a id="sym-266329"></a>

## UE::MeshPartition::MeshPartition::UModifierToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 51 · function

```
FDynamicMesh3 UE::MeshPartition::MeshPartition::UModifierToolTarget::GetDynamicMesh()
```

Границы Ctags · строки 51–60

```
53 Объявляет — FDynamicMesh3 Mesh;
54 Если (TargetModifier)
56   Вызывает Mesh.EnableAttributes()
57   Вызывает BuildModifiedMeshUpToTarget(Mesh, true)
59 Возвращает Mesh
```

<a id="sym-266330"></a>

## UE::MeshPartition::UModifierToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 62 · function

```
int32 UE::MeshPartition::UModifierToolTarget::GetNumMaterials() const
```

Выбирает возвращаемое выражение по условию MID. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 62–65

```
64 Возвращает MID ? 1 : 0
```

<a id="sym-266331"></a>

## UE::MeshPartition::UModifierToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 67 · function

```
UMaterialInterface * UE::MeshPartition::UModifierToolTarget::GetMaterial(int32 InMaterialIndex) const
```

AST · строки 67–70

```
69 Возвращает MID
```

<a id="sym-266332"></a>

## UE::MeshPartition::UModifierToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 72 · function

```
void UE::MeshPartition::UModifierToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

AST · строки 72–78

```
74 Если (MID)
76   Вызывает OutMaterialSet.Materials.Add(MID)
```

<a id="sym-266333"></a>

## UE::MeshPartition::UModifierToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 80 · function

```
bool UE::MeshPartition::UModifierToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-266334"></a>

## UE::MeshPartition::UModifierToolTarget::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 85 · function

```
UBodySetup * UE::MeshPartition::UModifierToolTarget::GetBodySetup() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 85–88

```
87 Возвращает nullptr
```

<a id="sym-266335"></a>

## UE::MeshPartition::UModifierToolTarget::GetComplexCollisionProvider

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 90 · function

```
IInterface_CollisionDataProvider * UE::MeshPartition::UModifierToolTarget::GetComplexCollisionProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 90–93

```
92 Возвращает nullptr
```

<a id="sym-266336"></a>

## UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 95 · function

```
void UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility(bool bInVisible) const
```

AST · строки 95–224

```
99 Объявляет — auto OnPreviewSectionReassigned = [this, WeakThis = TWeakObjectPtr<const UModifierToolTarget>(this), bInVisible](MeshPartition::UMeshProviderModifier* Modifier, MeshPartition::APreviewSection* PreviewSection) { if (WeakThis.IsValid()) { // When a preview section is reassigned, it by definition means that a prior preview section was destroyed. // Find that (and any other) destroyed preview section and remove it and its preview: for (auto It = PreviewSections.CreateIterator(); It; ++It) { TWeakObjectPtr<MeshPartition::APreviewSection> RegisteredPreview = *It; if (!RegisteredPreview.IsValid()) { if (TWeakObjectPtr<AActor>* WeakPreviewActor = PreviewActors.Find(RegisteredPreview)) { if (AActor* PreviewActor = WeakPreviewActor->Get()) { if (UWorld* World = PreviewActor->GetWorld()) { World->DestroyActor(PreviewActor, false); } } } It.RemoveCurrent(); } } if (PreviewSection && PreviewSection->GetRootComponent()) { PreviewSection->GetRootComponent()->SetVisibility(bInVisible, /*bPropagateToChildren*/ true); // If the new preview section was not already registered to the list of previews, add it now PreviewSections.AddUnique(PreviewSection); MeshPartition::UMeshPartitionEditorComponent* EditorComponent = PreviewSection->GetMegaMeshEditorComponent(); if (!PreviewActors.Contains(PreviewSection)) { if (const MeshPartition::FModifierGroup* Group = EditorComponent->FindGroupInRegistry(PreviewSection->GetGroupRegistryKey())) { TArray<MeshPartition::UModifierComponent*> Modifiers; Algo::Transform(Group->AllResolvedModifierPtrs(), Modifiers, [](const TWeakObjectPtr<UModifierComponent>& Modifier) { return Modifier.Get(); }); MeshPartition::FBuilderSettings BuilderSettings; BuilderSettings.bCacheResult = true; const UMeshPartitionDefinition* Definition = EditorComponent->GetMegaMeshDefinition() ? EditorComponent->GetMegaMeshDefinition() : UMeshPartitionDefinition::GetDefaultMegaMeshDefinition(); BuilderSettings.ModifiersToProcess = MoveTemp(Modifiers); BuilderSettings.Transform = EditorComponent->GetOwner()->GetTransform(); BuilderSettings.ModifierFilter = UE::MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*TargetModifier, true); BuilderSettings.FilterBounds = GetBounds(); BuilderSettings.FilterBoundsMode = MeshPartition::EFilterBoundsMode::Exclusive; // Note: Large max section complexity to get a single contiguous/combined mesh BuilderSettings.MaxSectionComplexity = FMathd::MaxReal; BuilderSettings.TypePriorities = Definition->GetModifierTypePriorities(); BuilderSettings.TexcoordGenerationOptions = FChannelCollectionUVLayoutOptions::GetFromDefinition(Definition); BuilderSettings.bRecomputeNormals = true; FBuilderSettings::FChannelRenderSettings ChannelRenderSettings; ChannelRenderSettings.ChannelMap = Definition->GetChannelMap(); ChannelRenderSettings.TexelSize = Definition->GetChannelTexelSize(); BuilderSettings.ChannelRenderSettings = ChannelRenderSettings; TArray<MeshPartition::FBuildTaskHandle> BuildTaskHandles = UE::MeshPartition::Build::LaunchBuilds(BuilderSettings); check(BuildTaskHandles.Num() == 1); MeshPartition::FBuildTaskHandle& TaskHandle = BuildTaskHandles[0]; TSharedPtr<const FMeshData> BuiltMesh = TaskHandle.GetTask()->GetMesh(); MeshPartition::AToolPreviewMesh* PreviewMesh = EditorComponent->SpawnTransientActor<MeshPartition::AToolPreviewMesh>(EditorComponent->GetOwner()->GetTransform()); PreviewMesh->SetMesh(BuiltMesh.ToSharedRef()); PreviewMesh->SetMaterial(Definition->GetMaterial()); PreviewMesh->SetChannelData(*TaskHandle.GetTask()->GetSectionChannels()); PreviewActors.Add(PreviewSection, PreviewMesh); } } } } };
181 Если (!bInVisible)
185   Перебор — for (TWeakObjectPtr<MeshPartition::APreviewSection> PreviewSection : PreviewSections)
187     Перебор — for (TWeakObjectPtr<MeshPartition::UModifierComponent> UncastBase : PreviewSection->GetBaseModifiers())
189       Если (MeshPartition::UMeshProviderModifier* BaseSection = Cast<MeshPartition::UMeshProviderModifier>(UncastBase.Get()))
191         Вызывает HiddenBaseSections.Add(BaseSection)
192         Вызывает OnPreviewSectionReassigned(BaseSection, BaseSection->GetPreviewSection())
193         Вызывает BaseSection->OnPreviewSectionReassignment().AddWeakLambda(this, OnPreviewSectionReassigned)
198 Иначе
200   Перебор — for (TWeakObjectPtr<MeshPartition::UMeshProviderModifier> HiddenBaseSection : HiddenBaseSections)
202     Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = HiddenBaseSection.Get();
203     Если (!BaseSection)
205       Переходит к следующей итерации — continue;
207     Вызывает OnPreviewSectionReassigned(BaseSection, BaseSection->GetPreviewSection())
208     Вызывает BaseSection->OnPreviewSectionReassignment().RemoveAll(this)
210   Вызывает HiddenBaseSections.Reset()
212   Перебор — for (const TPair<TWeakObjectPtr<MeshPartition::APreviewSection>, TWeakObjectPtr<AActor>>& PreviewPair : PreviewActors)
214     Если (AActor* PreviewActor = PreviewPair.Value.Get())
216       Если (UWorld* World = PreviewActor->GetWorld())
218         Вызывает World->DestroyActor(PreviewActor, false)
222   Вызывает PreviewActors.Empty()
```

<a id="sym-266337"></a>

## UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility::__anon9796034e0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 100 · function

```
UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility::__anon9796034e0102(MeshPartition::UMeshProviderModifier* Modifier, MeshPartition::APreviewSection* PreviewSection)
```

Лямбда AST · строки 100–179

```
99 Захват лямбды — [this, WeakThis = TWeakObjectPtr<const UModifierToolTarget>(this), bInVisible]
101 Если (WeakThis.IsValid())
105   Цикл — for (auto It = PreviewSections.CreateIterator(); It; ++It)
107     Объявляет — TWeakObjectPtr<MeshPartition::APreviewSection> RegisteredPreview = *It;
108     Если (!RegisteredPreview.IsValid())
110       Если (TWeakObjectPtr<AActor>* WeakPreviewActor = PreviewActors.Find(RegisteredPreview))
112         Если (AActor* PreviewActor = WeakPreviewActor->Get())
114           Если (UWorld* World = PreviewActor->GetWorld())
116             Вызывает World->DestroyActor(PreviewActor, false)
120       Вызывает It.RemoveCurrent()
124   Если (PreviewSection && PreviewSection->GetRootComponent())
126     Вызывает PreviewSection->GetRootComponent()->SetVisibility(bInVisible, /*bPropagateToChildren*/ true)
129     Вызывает PreviewSections.AddUnique(PreviewSection)
131     Объявляет — MeshPartition::UMeshPartitionEditorComponent* EditorComponent = PreviewSection->GetMegaMeshEditorComponent();
133     Если (!PreviewActors.Contains(PreviewSection))
135       Если (const MeshPartition::FModifierGroup* Group = EditorComponent->FindGroupInRegistry(PreviewSection->GetGroupRegistryKey()))
137         Объявляет — TArray<MeshPartition::UModifierComponent*> Modifiers;
138         Вызывает Algo::Transform(Group->AllResolvedModifierPtrs(), Modifiers, [](const TWeakObjectPtr<UModifierComponent>& Modifier) { return Modifier.Get(); })
140         Объявляет — MeshPartition::FBuilderSettings BuilderSettings;
141         Записывает в BuilderSettings.bCacheResult значение true
143         Объявляет — const UMeshPartitionDefinition* Definition = EditorComponent->GetMegaMeshDefinition() ? EditorComponent->GetMegaMeshDefinition() : UMeshPartitionDefinition::GetDefaultMegaMeshDefinition();
145         Записывает в BuilderSettings.ModifiersToProcess значение MoveTemp(Modifiers)
146         Записывает в BuilderSettings.Transform значение EditorComponent->GetOwner()->GetTransform()
147         Записывает в BuilderSettings.ModifierFilter значение UE::MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*TargetModifier, true)
148         Записывает в BuilderSettings.FilterBounds значение GetBounds()
149         Записывает в BuilderSettings.FilterBoundsMode значение MeshPartition::EFilterBoundsMode::Exclusive
151         Записывает в BuilderSettings.MaxSectionComplexity значение FMathd::MaxReal
152         Записывает в BuilderSettings.TypePriorities значение Definition->GetModifierTypePriorities()
153         Записывает в BuilderSettings.TexcoordGenerationOptions значение FChannelCollectionUVLayoutOptions::GetFromDefinition(Definition)
154         Записывает в BuilderSettings.bRecomputeNormals значение true
156         Объявляет — FBuilderSettings::FChannelRenderSettings ChannelRenderSettings;
157         Записывает в ChannelRenderSettings.ChannelMap значение Definition->GetChannelMap()
158         Записывает в ChannelRenderSettings.TexelSize значение Definition->GetChannelTexelSize()
159         Записывает в BuilderSettings.ChannelRenderSettings значение ChannelRenderSettings
161         Объявляет — TArray<MeshPartition::FBuildTaskHandle> BuildTaskHandles = UE::MeshPartition::Build::LaunchBuilds(BuilderSettings);
163         Вызывает check(BuildTaskHandles.Num() == 1)
165         Объявляет — MeshPartition::FBuildTaskHandle& TaskHandle = BuildTaskHandles[0];
167         Объявляет — TSharedPtr<const FMeshData> BuiltMesh = TaskHandle.GetTask()->GetMesh();
169         Объявляет — MeshPartition::AToolPreviewMesh* PreviewMesh = EditorComponent->SpawnTransientActor<MeshPartition::AToolPreviewMesh>(EditorComponent->GetOwner()->GetTransform());
170         Вызывает PreviewMesh->SetMesh(BuiltMesh.ToSharedRef())
171         Вызывает PreviewMesh->SetMaterial(Definition->GetMaterial())
172         Вызывает PreviewMesh->SetChannelData(*TaskHandle.GetTask()->GetSectionChannels())
174         Вызывает PreviewActors.Add(PreviewSection, PreviewMesh)
```

<a id="sym-266338"></a>

## UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility::__anon9796034e0102::__anon9796034e0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 138 · function

```
UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility::__anon9796034e0102::__anon9796034e0202(const TWeakObjectPtr<UModifierComponent>& Modifier)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Возвращает Modifier.Get()
```

<a id="sym-266339"></a>

## UE::MeshPartition::UModifierToolTarget::ConfigurePreviewForRendering

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 226 · function

```
void UE::MeshPartition::UModifierToolTarget::ConfigurePreviewForRendering(UPrimitiveComponent * PrimitiveComponent) const
```

Передаёт управление FChannelPacking::SetCustomPrimitiveData с аргументами PrimitiveComponent, ChannelTable, ChannelTexcoordDesc. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает FChannelPacking::SetCustomPrimitiveData(PrimitiveComponent, ChannelTable, ChannelTexcoordDesc)
```

<a id="sym-266340"></a>

## UE::MeshPartition::UModifierToolTarget::UpdateRenderTextureForPreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 231 · function

```
void UE::MeshPartition::UModifierToolTarget::UpdateRenderTextureForPreview(const FDynamicMesh3 & InPreviewMesh)
```

AST · строки 231–265

```
233 Если (UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(TargetModifier->GetMeshPartitionEditorComponent()))
235   Объявляет — const UMeshPartitionDefinition* Definition = EditorComponent->GetMegaMeshDefinition() ? EditorComponent->GetMegaMeshDefinition() : UMeshPartitionDefinition::GetDefaultMegaMeshDefinition();
237   Объявляет — const MeshPartition::FChannelMap ChannelMap = Definition->GetChannelMap();
238   Объявляет — const float ChannelTexelSize = Definition->GetChannelTexelSize();
240   Объявляет — constexpr bool bDownloadToAsset = false;
242   Если (!CachedUVTopology.IsSet())
244     Объявляет — const FTransformSRT3d ModifierTransform = (FTransformSRT3d)GetWorldTransform();
245     Записывает в CachedUVTopology значение FChannelTextureRenderer::GenerateUVMeshTopology(InPreviewMesh, ModifierTransform.GetScale3D(), ChannelTexelSize)
248   Объявляет — Tasks::TTask<MeshPartition::FSectionChannels> RenderSectionChannels = FChannelTextureRenderer::BuildTextureForSectionWithCachedTopology( InPreviewMesh, CachedUVTopology.GetValue(), this, bDownloadToAsset, ChannelMap);
255   Вызывает RenderSectionChannels.Wait()
257   Объявляет — MeshPartition::FSectionChannels SectionChannels = MoveTemp(RenderSectionChannels.GetResult());
258   Записывает в ChannelTable значение MoveTemp(SectionChannels.Table)
259   Записывает в ChannelTexture значение SectionChannels.Texture.Get()
260   Записывает в ChannelTexcoordDesc значение SectionChannels.TexcoordMetrics
262   Записывает в MID значение MeshPartition::EditorUtils::GetOrCreateMaterialInstance(MID, EditorComponent->GetEditorOverrideMaterial(), this, TEXT("ModifierToolTargetMID"), RF_Transient)
263   Вызывает MID->SetTextureParameterValue(UE::MeshPartition::ChannelTextureParameterName, ChannelTexture)
```

<a id="sym-266341"></a>

## UE::MeshPartition::UModifierToolTarget::IsValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 267 · function

```
bool UE::MeshPartition::UModifierToolTarget::IsValid() const
```

AST · строки 267–270

```
269 Возвращает TargetModifier && TargetModifier->GetMeshPartitionEditorComponent()
```

<a id="sym-266342"></a>

## UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 273 · function

```
void UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget(FDynamicMesh3 & OutResultMesh,bool bIncludeTargetModifier)
```

AST · строки 273–332

```
275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UModifierToolTarget::AppendMeshUnderModifier)
277 Вызывает check(TargetModifier)
279 Если (UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(TargetModifier->GetMeshPartitionEditorComponent()))
281   Объявляет — FTransformSRT3d EditorMeshTransform = (FTransformSRT3d)EditorComponent->GetOwner()->GetTransform();
282   Объявляет — FTransformSRT3d ModifierTransform = (FTransformSRT3d)GetWorldTransform();
284   Объявляет — TArray<Geometry::FOrientedBox3d> ModifierBounds = GetBounds();
285   Объявляет — TArray<MeshPartition::UModifierComponent*> ModifiersToProcess = GetModifiersToProcess();
287   Объявляет — MeshPartition::FBuilderSettings BuilderSettings;
288   Записывает в BuilderSettings.bCacheResult значение true
290   Объявляет — const UMeshPartitionDefinition* Definition = EditorComponent->GetMegaMeshDefinition() ? EditorComponent->GetMegaMeshDefinition() : UMeshPartitionDefinition::GetDefaultMegaMeshDefinition();
292   Записывает в BuilderSettings.ModifiersToProcess значение MoveTemp(ModifiersToProcess)
293   Записывает в BuilderSettings.Transform значение EditorComponent->GetOwner()->GetTransform()
294   Записывает в BuilderSettings.ModifierFilter значение UE::MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*TargetModifier, bIncludeTargetModifier)
295   Записывает в BuilderSettings.FilterBounds значение ModifierBounds
297   Записывает в BuilderSettings.MaxSectionComplexity значение FMathd::MaxReal
298   Записывает в BuilderSettings.TypePriorities значение Definition->GetModifierTypePriorities()
299   Записывает в BuilderSettings.TexcoordGenerationOptions значение FChannelCollectionUVLayoutOptions::GetFromDefinition(Definition)
301   Объявляет — TArray<MeshPartition::FBuildTaskHandle> BuildTaskHandles = UE::MeshPartition::Build::LaunchBuilds(BuilderSettings);
305   Если (!ensure(BuildTaskHandles.Num() == 1))
307     Завершает вызов без значения
310   Объявляет — MeshPartition::FBuildTaskHandle& TaskHandle = BuildTaskHandles[0];
312   Объявляет — TSharedPtr<const FMeshData> BuiltMesh = TaskHandle.GetTask()->GetMesh();
314   Вызывает BuiltMesh->ConvertToDynamicMesh(OutResultMesh)
315   Вызывает MeshTransforms::ApplyTransform(OutResultMesh, [&EditorMeshTransform, &ModifierTransform](const FVector3d& Pos) -> FVector3d { return ModifierTransform.InverseTransformPosition(EditorMeshTransform.TransformPosition(Pos)); }, [&EditorMeshTransform, &ModifierTransform](const FVector3f Normal) -> FVector3f { return (FVector3f)ModifierTransform.InverseTransformNormal(EditorMeshTransform.TransformNormal((FVector3d)Normal)); } )
328   Объявляет — FMergeCoincidentMeshEdges Merger(&OutResultMesh);
329   Записывает в Merger.bWeldAttrsOnMergedEdges значение false
330   Вызывает ensure(Merger.Apply())
```

<a id="sym-266343"></a>

## UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget::__anon9796034e0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 317 · function

```
FVector3d UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget::__anon9796034e0302(const FVector3d& Pos)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&EditorMeshTransform, &ModifierTransform]
318 Возвращает ModifierTransform.InverseTransformPosition(EditorMeshTransform.TransformPosition(Pos))
```

<a id="sym-266344"></a>

## UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget::__anon9796034e0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 321 · function

```
FVector3f UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget::__anon9796034e0402(const FVector3f Normal)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [&EditorMeshTransform, &ModifierTransform]
322 Возвращает (FVector3f)ModifierTransform.InverseTransformNormal(EditorMeshTransform.TransformNormal((FVector3d)Normal))
```

<a id="sym-266345"></a>

## UE::MeshPartition::UModifierToolTarget::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 334 · function

```
TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UModifierToolTarget::GetBounds() const
```

AST · строки 334–344

```
336 Объявляет — TArray<FBox> ModifierBounds = TargetModifier->ComputeBounds();
337 Объявляет — TArray<Geometry::FOrientedBox3d> Bounds;
338 Вызывает Algo::Transform(ModifierBounds, Bounds, [Transform = TargetModifier->GetComponentToWorld()](const FBox& LocalBox) { Geometry::FOrientedBox3d OrientedBox(LocalBox); // Boxes returned by ComputeBounds are in world space already and orienting them would cause them to be larger than they should be. return OrientedBox; })
343 Возвращает Bounds
```

<a id="sym-266346"></a>

## UE::MeshPartition::UModifierToolTarget::GetBounds::__anon9796034e0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 339 · function

```
UE::MeshPartition::UModifierToolTarget::GetBounds::__anon9796034e0502(const FBox& LocalBox)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [Transform = TargetModifier->GetComponentToWorld()]
340 Объявляет — Geometry::FOrientedBox3d OrientedBox(LocalBox);
341 Возвращает OrientedBox
```

<a id="sym-266347"></a>

## UE::MeshPartition::UModifierToolTarget::GetModifiersToProcess

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 346 · function

```
TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::UModifierToolTarget::GetModifiersToProcess() const
```

AST · строки 346–355

```
348 Объявляет — TArray<MeshPartition::UModifierComponent*> ModifiersToProcess;
349 Вызывает check(TargetModifier)
350 Если (UMeshPartitionEditorComponent* EditorComponent = TargetModifier->GetMeshPartitionEditorComponent())
352   Вызывает EditorComponent->GetModifiersAffectingModifiers(ModifiersToProcess, { TargetModifier })
354 Возвращает ModifiersToProcess
```

<a id="sym-266348"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 359 · function

```
FDynamicMesh3 UE::MeshPartition::UEditableModifierToolTarget::GetDynamicMesh()
```

AST · строки 359–376

```
361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEditableModifierToolTarget::GetDynamicMesh)
363 Объявляет — FDynamicMesh3 Mesh;
364 Если (TargetModifier)
366   Вызывает Mesh.EnableAttributes()
367   Вызывает BuildModifiedMeshUpToTarget(Mesh, false)
368   Если (MeshPartition::UEditableModifierBase* EditableModifier = Cast<MeshPartition::UEditableModifierBase>(TargetModifier))
370     Вызывает EditableModifier->PrepareForEdit(Mesh)
373   Вызывает UpdateRenderTextureForPreview(Mesh)
375 Возвращает Mesh
```

<a id="sym-266349"></a>

## UE::MeshPartition::UEditableModifierToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 378 · function

```
void UE::MeshPartition::UEditableModifierToolTarget::CommitDynamicMesh(const FDynamicMesh3 & CommitMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

AST · строки 378–386

```
380 Если (MeshPartition::UEditableModifierBase* EditableModifier = Cast<MeshPartition::UEditableModifierBase>(TargetModifier))
384   Вызывает EditableModifier->ApplyEditWithMesh(CommitMesh)
```

<a id="sym-266350"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 388 · function

```
TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UEditableModifierToolTarget::GetBounds() const
```

AST · строки 388–395

```
390 Если (MeshPartition::UEditableModifierBase* EditableModifier = Cast<MeshPartition::UEditableModifierBase>(TargetModifier))
392   Возвращает EditableModifier->GetBoundsForEdit()
394 Возвращает Super::GetBounds()
```

<a id="sym-266351"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 397 · function

```
TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess() const
```

AST · строки 397–415

```
399 Объявляет — TArray<MeshPartition::UModifierComponent*> ModifiersToProcess;
400 Если (UMeshPartitionEditorComponent* EditorComponent = TargetModifier->GetMeshPartitionEditorComponent())
403   Объявляет — MeshPartition::UEditableModifierBase* EditableModifier = Cast<MeshPartition::UEditableModifierBase>(TargetModifier);
404   Если (ensure(EditableModifier))
406     Объявляет — TArray<FBox> AxisAlignedBoxes;
407     Вызывает Algo::Transform(EditableModifier->GetBoundsForEdit(), AxisAlignedBoxes, [](const Geometry::FOrientedBox3d& OrientedBox) { return FBox(OrientedBox); })
411     Вызывает EditorComponent->GetModifiersAffectingBounds(ModifiersToProcess, AxisAlignedBoxes)
414 Возвращает ModifiersToProcess
```

<a id="sym-266352"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess::__anon9796034e0602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 408 · function

```
UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess::__anon9796034e0602(const Geometry::FOrientedBox3d& OrientedBox)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — []
409 Возвращает FBox(OrientedBox)
```

<a id="sym-266353"></a>

## UE::MeshPartition::UModifierToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 419 · function

```
bool UE::MeshPartition::UModifierToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

AST · строки 419–427

```
421 Объявляет — const MeshPartition::UModifierComponent* Component = Cast<MeshPartition::UModifierComponent>(InSourceObject);
422 Возвращает Component && IsValidChecked(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && InRequirements.AreSatisfiedBy(MeshPartition::UModifierToolTarget::StaticClass())
```

<a id="sym-266354"></a>

## UE::MeshPartition::UModifierToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 429 · function

```
UToolTarget * UE::MeshPartition::UModifierToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

AST · строки 429–436

```
431 Объявляет — MeshPartition::UModifierToolTarget* Target = NewObject<MeshPartition::UModifierToolTarget>();
432 Вызывает Target->Initialize(Cast<MeshPartition::UModifierComponent>(InSourceObject))
433 Вызывает checkSlow(Target->IsValid() && InRequirements.AreSatisfiedBy(Target))
435 Возвращает Target
```

<a id="sym-266355"></a>

## UE::MeshPartition::UEditableModifierToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 440 · function

```
bool UE::MeshPartition::UEditableModifierToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

AST · строки 440–449

```
442 Объявляет — const MeshPartition::UEditableModifierBase* Component = Cast<MeshPartition::UEditableModifierBase>(InSourceObject);
443 Возвращает Component && IsValidChecked(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && Component->SupportsToolEditing() && InRequirements.AreSatisfiedBy(MeshPartition::UEditableModifierToolTarget::StaticClass())
```

<a id="sym-266356"></a>

## UE::MeshPartition::UEditableModifierToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionModifierToolTarget.cpp, строка 451 · function

```
UToolTarget * UE::MeshPartition::UEditableModifierToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

AST · строки 451–458

```
453 Объявляет — MeshPartition::UEditableModifierToolTarget* Target = NewObject<MeshPartition::UEditableModifierToolTarget>();
454 Вызывает Target->Initialize(Cast<MeshPartition::UModifierComponent>(InSourceObject))
455 Вызывает checkSlow(Target->IsValid() && InRequirements.AreSatisfiedBy(Target))
457 Возвращает Target
```

<a id="sym-266357"></a>

## UE::MeshPartition::UMultiSectionToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 38 · function

```
void UE::MeshPartition::UMultiSectionToolTarget::Initialize(const TArray<TObjectPtr<MeshPartition::UMeshProviderModifier>> BaseSectionsIn)
```

AST · строки 38–74

```
40 Объявляет — using namespace UE::Geometry;
42 Вызывает BaseSections.Reset(BaseSectionsIn.Num())
43 Вызывает PerSectionChannels.Reset(BaseSectionsIn.Num())
45 Перебор — for (const TObjectPtr<MeshPartition::UMeshProviderModifier>& BaseSection : BaseSectionsIn)
47   Если (!::IsValid(BaseSection))
49     Переходит к следующей итерации — continue;
53   Если (BaseSections.IsEmpty())
55     Записывает в TargetTransform значение BaseSection->GetComponentToWorld()
57   Вызывает BaseSections.Add(BaseSection)
58   Вызывает PerSectionChannels.Emplace()
61   Объявляет — const FDynamicMesh3* SectionMesh = BaseSection->GetMesh();
62   Если (!ensure(SectionMesh && SectionMesh->HasAttributes()))
64     Переходит к следующей итерации — continue;
66   Если (const FDynamicMeshAttributeSet* Attributes = SectionMesh->Attributes())
68     Цикл — for (int32 LayerIndex = 0; LayerIndex < Attributes->NumWeightLayers(); ++LayerIndex)
70       Вызывает PerSectionChannels.Last().Add(Attributes->GetWeightLayer(LayerIndex)->GetName())
```

<a id="sym-266358"></a>

## UE::MeshPartition::UMultiSectionToolTarget::BuildMergedMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 76 · function

```
Geometry::FDynamicMesh3 UE::MeshPartition::UMultiSectionToolTarget::BuildMergedMesh()
```

AST · строки 76–170

```
78 Объявляет — using namespace MegaMeshMultiSectionToolTargetLocals;
79 Объявляет — using namespace Geometry;
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UMultiSectionToolTarget::BuildMergedMesh)
83 Объявляет — FDynamicMesh3 AccumulatedMesh;
85 Если (!IsValid())
87   Возвращает AccumulatedMesh
92 Если (BaseSections.Num() == 1)
94   Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = BaseSections[0].Get();
95   Если (ensure(BaseSection))
97     Вызывает ensure(TargetTransform.Equals(BaseSection->GetComponentToWorld()))
98     Возвращает *BaseSection->GetMesh()
100   Возвращает AccumulatedMesh
103 Объявляет — TDynamicMeshScalarTriangleAttribute<int32>* SectionIDOverlay = new TDynamicMeshScalarTriangleAttribute<int32>(&AccumulatedMesh);
104 Вызывает AccumulatedMesh.EnableAttributes()
105 Объявляет — FDynamicMeshAttributeSet* AccumulatedAttributes = AccumulatedMesh.Attributes();
106 Вызывает AccumulatedAttributes->AttachAttribute(SectionIDOverlayAttributeName, SectionIDOverlay)
107 Вызывает SectionIDOverlay->Initialize(INDEX_NONE)
109 Цикл — for (int32 SectionIndex = 0; SectionIndex < BaseSections.Num(); ++SectionIndex)
111   Объявляет — MeshPartition::UMeshProviderModifier* Section = BaseSections[SectionIndex].Get();
112   Если (!Section)
114     Переходит к следующей итерации — continue;
117   Объявляет — const FDynamicMesh3* ModifierMesh = Section->GetMesh();
118   Если (ModifierMesh == nullptr)
120     Переходит к следующей итерации — continue;
125   Если (const FDynamicMeshAttributeSet* Attributes = ModifierMesh->Attributes())
127     Вызывает AccumulatedAttributes->EnableMatchingWeightLayersByNames(Attributes, /*bDiscardUnmatched*/ false)
130   Объявляет — FDynamicMesh3::FAppendInfo AppendInfo;
131   Вызывает AccumulatedMesh.AppendWithOffsets(*ModifierMesh, &AppendInfo)
134   Цикл — for (int32 Tid = AppendInfo.TriangleOffset; Tid < AccumulatedMesh.MaxTriangleID(); ++Tid)
136     Если (!AccumulatedMesh.IsTriangle(Tid))
138       Переходит к следующей итерации — continue;
140     Вызывает SectionIDOverlay->SetValue(Tid, SectionIndex)
144   Объявляет — const FTransform& SectionToWorld = Section->GetComponentToWorld();
145   Если (!SectionToWorld.Equals(TargetTransform))
147     Цикл — for (int32 Vid = AppendInfo.VertexOffset; Vid < AccumulatedMesh.MaxVertexID(); ++Vid)
149       Если (!AccumulatedMesh.IsVertex(Vid))
151         Переходит к следующей итерации — continue;
153       Вызывает AccumulatedMesh.SetVertex(Vid, TargetTransform.InverseTransformPosition( SectionToWorld.TransformPosition(AccumulatedMesh.GetVertex(Vid))))
161 Объявляет — FMergeCoincidentMeshEdges Merger(&AccumulatedMesh);
162 Записывает в Merger.MergeVertexTolerance значение 0.0001
163 Записывает в Merger.MergeSearchTolerance значение 2 * Merger.MergeVertexTolerance
164 Записывает в Merger.OnlyUniquePairs значение false
165 Записывает в Merger.bWeldAttrsOnMergedEdges значение true
167 Вызывает ensure(Merger.Apply())
169 Возвращает AccumulatedMesh
```

<a id="sym-266359"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 172 · function

```
void UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections(const Geometry::FDynamicMesh3 & AccumulatedMesh)
```

AST · строки 172–306

```
174 Объявляет — using namespace MegaMeshMultiSectionToolTargetLocals;
175 Объявляет — using namespace Geometry;
177 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections)
181 Если (BaseSections.Num() == 1)
183   Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = BaseSections[0].Get();
184   Если (ensure(BaseSection))
186     Вызывает ensure(TargetTransform.Equals(BaseSection->GetComponentToWorld()))
187     Вызывает BaseSection->SetMesh(FDynamicMesh3(AccumulatedMesh), /*bEmitChange*/ true)
189   Завершает вызов без значения
193 Объявляет — const TDynamicMeshScalarTriangleAttribute<int32>* SectionIDs = (AccumulatedMesh.HasAttributes()) ? static_cast<const TDynamicMeshScalarTriangleAttribute<int32>*>(AccumulatedMesh.Attributes()->GetAttachedAttribute(SectionIDOverlayAttributeName)) : nullptr;
197 Объявляет — TArray<int32> FallbackSectionIDs;
198 Если (!SectionIDs)
201   Объявляет — TArray<FAxisAlignedBox3d> SectionBounds;
202   Вызывает SectionBounds.Init(FAxisAlignedBox3d::Empty(), BaseSections.Num())
203   Вызывает ParallelFor(BaseSections.Num(), [&](int32 SectionIndex) { const UMeshProviderModifier* Section = BaseSections[SectionIndex].Get(); if (!Section || !Section->GetMesh()) { return; } const FDynamicMesh3* ModifierMesh = Section->GetMesh(); const FTransform& SectionToWorld = Section->GetComponentToWorld(); for (int32 VID : ModifierMesh->VertexIndicesItr()) { SectionBounds[SectionIndex].Contain( TargetTransform.InverseTransformPosition( SectionToWorld.TransformPosition(FVector(ModifierMesh->GetVertex(VID)) )) ); } })
221   Записывает в FallbackSectionIDs значение AssignMeshTrisToClosestBounds(AccumulatedMesh, SectionBounds)
224 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
225 Объявляет — TArray<int32> SplitIdxToSectionIdx, SectionIdxToSplitIdx;
226 Объявляет — constexpr bool bSplitIfSingle = true;
227 Объявляет — const bool bWasSplit = FDynamicMeshEditor::SplitMesh(&AccumulatedMesh, SplitMeshes, bSplitIfSingle, [SectionIDs, &FallbackSectionIDs](int TID) -> int32 { return SectionIDs ? SectionIDs->GetValue(TID) : FallbackSectionIDs[TID]; }, // DeleteMeshID, not used -1, // Will be 1:1 with SplitMeshes &SplitIdxToSectionIdx);
237 Вызывает ensure(bWasSplit)
240 Вызывает SectionIdxToSplitIdx.Init(INDEX_NONE, BaseSections.Num())
241 Цикл — for (int32 SplitIdx = 0; SplitIdx < SplitIdxToSectionIdx.Num(); ++SplitIdx)
243   Объявляет — int32 SectionIdx = SplitIdxToSectionIdx[SplitIdx];
244   Если (ensure(SectionIdxToSplitIdx.IsValidIndex(SectionIdx)))
246     Записывает в SectionIdxToSplitIdx[SectionIdx] значение SplitIdx
250 Цикл — for (int32 SectionID = 0; SectionID < BaseSections.Num(); ++SectionID)
252   Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = BaseSections[SectionID].Get();
253   Если (!BaseSection)
255     Переходит к следующей итерации — continue;
258   Объявляет — int32 SplitIdx = SectionIdxToSplitIdx[SectionID];
259   Если (SplitIdx == INDEX_NONE)
262     Вызывает UE::ToolTarget::SafeDeleteActor(BaseSection->GetOwner())
263     Записывает в BaseSections[SectionID] значение nullptr
264     Переходит к следующей итерации — continue;
267   Объявляет — FDynamicMesh3& SectionMesh = *SplitMeshes[SplitIdx];
270   Если (!BaseSection->GetComponentToWorld().Equals(TargetTransform))
272     Объявляет — const FTransform3d& SectionToWorld = BaseSection->GetComponentToWorld();
273     Перебор — for (int32 Vid : SectionMesh.VertexIndicesItr())
275       Вызывает SectionMesh.SetVertex(Vid, SectionToWorld.InverseTransformPosition( TargetTransform.TransformPosition(SectionMesh.GetVertex(Vid))))
282   Объявляет — FDynamicMeshAttributeSet* Attributes = SectionMesh.Attributes();
283   Если (ensure(Attributes))
285     Цикл — for (int32 LayerIndex = Attributes->NumWeightLayers() - 1; LayerIndex >= 0; --LayerIndex)
287       Объявляет — const FDynamicMeshWeightAttribute* Layer = Attributes->GetWeightLayer(LayerIndex);
288       Если (!PerSectionChannels[SectionID].Contains(Layer->GetName()))
290         Если (UE::MeshPartition::Utils::IsNonzeroWeightLayer(SectionMesh, LayerIndex))
293           Вызывает PerSectionChannels[SectionID].Add(Layer->GetName())
295         Иначе
298           Вызывает Attributes->RemoveWeightLayer(LayerIndex)
304   Вызывает BaseSection->SetMesh(MoveTemp(SectionMesh), /*bEmitChange*/ true)
```

<a id="sym-266360"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections::__anonb639a47f0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 204 · function

```
UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections::__anonb639a47f0102(int32 SectionIndex)
```

Лямбда AST · строки 204–219

```
203 Захват лямбды — [&]
205 Объявляет — const UMeshProviderModifier* Section = BaseSections[SectionIndex].Get();
206 Если (!Section || !Section->GetMesh())
208   Завершает вызов без значения
210 Объявляет — const FDynamicMesh3* ModifierMesh = Section->GetMesh();
211 Объявляет — const FTransform& SectionToWorld = Section->GetComponentToWorld();
212 Перебор — for (int32 VID : ModifierMesh->VertexIndicesItr())
214   Вызывает SectionBounds[SectionIndex].Contain( TargetTransform.InverseTransformPosition( SectionToWorld.TransformPosition(FVector(ModifierMesh->GetVertex(VID)) )) )
```

<a id="sym-266361"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections::__anonb639a47f0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 229 · function

```
int32 UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections::__anonb639a47f0202(int TID)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [SectionIDs, &FallbackSectionIDs]
230 Возвращает SectionIDs ? SectionIDs->GetValue(TID) : FallbackSectionIDs[TID]
```

<a id="sym-266362"></a>

## UE::MeshPartition::UMultiSectionToolTarget::IsValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 308 · function

```
bool UE::MeshPartition::UMultiSectionToolTarget::IsValid() const
```

AST · строки 308–319

```
310 Перебор — for (const TWeakObjectPtr<MeshPartition::UMeshProviderModifier>& SectionWeak : BaseSections)
312   Если (SectionWeak.IsValid() && SectionWeak->GetMesh())
314     Возвращает true
318 Возвращает false
```

<a id="sym-266363"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 321 · function

```
UPrimitiveComponent * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerComponent() const
```

AST · строки 321–332

```
324 Перебор — for (const TWeakObjectPtr<MeshPartition::UMeshProviderModifier>& SectionWeak : BaseSections)
326   Если (SectionWeak.IsValid())
328     Возвращает SectionWeak.Get()
331 Возвращает nullptr
```

<a id="sym-266364"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerSceneComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 334 · function

```
USceneComponent * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerSceneComponent() const
```

Возвращает результат GetOwnerComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает GetOwnerComponent()
```

<a id="sym-266365"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 339 · function

```
AActor * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerActor() const
```

AST · строки 339–350

```
342 Перебор — for (const TWeakObjectPtr<MeshPartition::UMeshProviderModifier>& SectionWeak : BaseSections)
344   Если (SectionWeak.IsValid())
346     Возвращает SectionWeak->GetOwner()
349 Возвращает nullptr
```

<a id="sym-266366"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 352 · function

```
void UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 352–384

```
356 Объявляет — auto SetPreviewSectionVisibility = [bVisible](MeshPartition::UMeshProviderModifier*, MeshPartition::APreviewSection* PreviewSection) { if (PreviewSection && PreviewSection->GetRootComponent()) { PreviewSection->GetRootComponent()->SetVisibility(bVisible, /*bPropagateToChildren*/ true); } };
364 Перебор — for (const TWeakObjectPtr<MeshPartition::UMeshProviderModifier>& SectionWeak : BaseSections)
366   Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = SectionWeak.Get();
367   Если (!BaseSection)
369     Переходит к следующей итерации — continue;
372   Вызывает SetPreviewSectionVisibility(BaseSection, BaseSection->GetPreviewSection())
374   Если (!bVisible)
377     Вызывает BaseSection->OnPreviewSectionReassignment().AddWeakLambda(this, SetPreviewSectionVisibility)
379   Иначе
381     Вызывает BaseSection->OnPreviewSectionReassignment().RemoveAll(this)
```

<a id="sym-266367"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility::__anonb639a47f0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 357 · function

```
UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility::__anonb639a47f0302(MeshPartition::UMeshProviderModifier*, MeshPartition::APreviewSection* PreviewSection)
```

Лямбда AST · строки 357–362

```
356 Захват лямбды — [bVisible]
358 Если (PreviewSection && PreviewSection->GetRootComponent())
360   Вызывает PreviewSection->GetRootComponent()->SetVisibility(bVisible, /*bPropagateToChildren*/ true)
```

<a id="sym-266368"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetWorldTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 386 · function

```
FTransform UE::MeshPartition::UMultiSectionToolTarget::GetWorldTransform() const
```

AST · строки 386–389

```
388 Возвращает TargetTransform
```

<a id="sym-266369"></a>

## UE::MeshPartition::UMultiSectionToolTarget::HitTestComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 391 · function

```
bool UE::MeshPartition::UMultiSectionToolTarget::HitTestComponent(const FRay & WorldRay,FHitResult & OutHit) const
```

AST · строки 391–412

```
394 Объявляет — FVector End = WorldRay.PointAt(HALF_WORLD_MAX);
395 Объявляет — bool bHit = false;
396 Перебор — for (const TWeakObjectPtr<MeshPartition::UMeshProviderModifier>& SectionWeak : BaseSections)
398   Объявляет — MeshPartition::UMeshProviderModifier* BaseSection = SectionWeak.Get();
399   Если (!BaseSection)
401     Переходит к следующей итерации — continue;
403   Объявляет — FHitResult HitResult;
404   Если (BaseSection->LineTraceComponent(HitResult, WorldRay.Origin, End, FCollisionQueryParams(SCENE_QUERY_STAT(HitTest), true)))
406     Записывает в bHit значение true
407     Записывает в End значение HitResult.Location
411 Возвращает bHit
```

<a id="sym-266370"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 415 · function

```
Geometry::FDynamicMesh3 UE::MeshPartition::UMultiSectionToolTarget::GetDynamicMesh()
```

Возвращает результат BuildMergedMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает BuildMergedMesh()
```

<a id="sym-266371"></a>

## UE::MeshPartition::UMultiSectionToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 420 · function

```
void UE::MeshPartition::UMultiSectionToolTarget::CommitDynamicMesh(const Geometry::FDynamicMesh3 & InMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

Передаёт управление SplitMeshesToSections с аргументами InMesh. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает SplitMeshesToSections(InMesh)
```

<a id="sym-266372"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 427 · function

```
int32 UE::MeshPartition::UMultiSectionToolTarget::GetNumMaterials() const
```

AST · строки 427–430

```
429 Возвращает 0
```

<a id="sym-266373"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 431 · function

```
UMaterialInterface * UE::MeshPartition::UMultiSectionToolTarget::GetMaterial(int32 InMaterialIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 431–434

```
433 Возвращает nullptr
```

<a id="sym-266374"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 435 · function

```
void UE::MeshPartition::UMultiSectionToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-266375"></a>

## UE::MeshPartition::UMultiSectionToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 438 · function

```
bool UE::MeshPartition::UMultiSectionToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 438–441

```
440 Возвращает false
```

<a id="sym-266376"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 445 · function

```
bool UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

AST · строки 445–449

```
447 Объявляет — const MeshPartition::UMeshProviderModifier* Section = Cast<const MeshPartition::UMeshProviderModifier>(SourceObject);
448 Возвращает Section && Section->GetMesh() && MegaMeshMultiSectionToolTargetLocals::bAllowForSingleObject
```

<a id="sym-266377"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 451 · function

```
UToolTarget * UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

AST · строки 451–455

```
453 Объявляет — TArray<bool> WasUsed;
454 Возвращает BuildFirstTarget({ SourceObject }, TargetTypeInfo, WasUsed)
```

<a id="sym-266378"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 457 · function

```
int32 UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WouldBeUsedOut)
```

AST · строки 457–476

```
459 Если (!TargetTypeInfo.AreSatisfiedBy(UMultiSectionToolTarget::StaticClass()))
461   Возвращает 0
464 Объявляет — int32 NumSections = 0;
465 Вызывает WouldBeUsedOut.SetNum(InputObjects.Num())
466 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < InputObjects.Num(); ++ObjectIndex)
468   Объявляет — const MeshPartition::UMeshProviderModifier* Section = Cast<const MeshPartition::UMeshProviderModifier>(InputObjects[ObjectIndex]);
469   Записывает в WouldBeUsedOut[ObjectIndex] значение IsValid(Section) && Section->GetMesh()
470   Обновляет NumSections операцией += с WouldBeUsedOut[ObjectIndex]
473 Возвращает NumSections <= 0 ? 0 : NumSections == 1 ? MegaMeshMultiSectionToolTargetLocals::bAllowForSingleObject : 1
```

<a id="sym-266379"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 478 · function

```
TArray<UToolTarget * > UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

AST · строки 478–486

```
480 Объявляет — UToolTarget* Target = BuildFirstTarget(InputObjects, TargetTypeInfo, WasUsedOut);
481 Если (Target)
483   Возвращает { Target }
485 Возвращает {}
```

<a id="sym-266380"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildFirstTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionMultiSectionToolTarget.cpp, строка 488 · function

```
UToolTarget * UE::MeshPartition::UMultiSectionToolTargetFactory::BuildFirstTarget(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

AST · строки 488–511

```
490 Объявляет — int32 Count = CanBuildTargets(InputObjects, TargetTypeInfo, WasUsedOut);
491 Если (Count == 0)
493   Возвращает nullptr
495 Вызывает ensure(Count == 1)
497 Объявляет — TArray<TObjectPtr<MeshPartition::UMeshProviderModifier>> Sections;
498 Объявляет — UMultiSectionToolTarget* Target = NewObject<UMultiSectionToolTarget>();
499 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < InputObjects.Num(); ++ObjectIndex)
501   Объявляет — MeshPartition::UMeshProviderModifier* Section = Cast<MeshPartition::UMeshProviderModifier>(InputObjects[ObjectIndex]);
502   Если (Section && Section->GetMesh())
504     Вызывает ensure(WasUsedOut[ObjectIndex])
505     Вызывает Sections.Add(Section)
508 Вызывает Target->Initialize(Sections)
510 Возвращает Target
```

<a id="sym-266381"></a>

## UE::MeshPartition::UPlaceModifierToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 58 · function

```
USingleSelectionMeshEditingTool * UE::MeshPartition::UPlaceModifierToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 58–63

```
60 Объявляет — MeshPartition::UPlaceModifierTool* PlaceModifierTool = NewObject<MeshPartition::UPlaceModifierTool>(SceneState.ToolManager);
61 Вызывает PlaceModifierTool->SetDefaultModifierType(DefaultModifierTypeID)
62 Возвращает PlaceModifierTool
```

<a id="sym-266382"></a>

## UE::MeshPartition::UPlaceModifierToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 66 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UPlaceModifierToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 66–76

```
68 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMeshPartitionComponentBackedTarget::StaticClass(), });
75 Возвращает TypeRequirements
```

<a id="sym-266383"></a>

## UE::MeshPartition::UPlaceModifierTool::UPlaceModifierTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 80 · function

```
UE::MeshPartition::UPlaceModifierTool::UPlaceModifierTool()
```

AST · строки 80–83

```
81 Пустое тело функции.
```

<a id="sym-266384"></a>

## UE::MeshPartition::UPlaceModifierTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 85 · function

```
void UE::MeshPartition::UPlaceModifierTool::Setup()
```

AST · строки 85–129

```
87 Вызывает Super::Setup()
89 Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Target);
90 Объявляет — AMeshPartition* MegaMesh = Cast<AMeshPartition>(TargetActor);
91 Если (!MegaMesh)
93   Записывает в MegaMesh значение Cast<AMeshPartition>(TargetActor->GetAttachParentActor())
95 Записывает в TargetMegaMesh значение MegaMesh
97 Записывает в Settings значение NewObject<MeshPartition::UPlaceModifierToolProperties>(this)
98 Вызывает AddToolPropertySource(Settings)
99 Вызывает Settings->RestoreProperties(this)
101 Объявляет — UTransformProxy* TransformProxy = NewObject<UTransformProxy>(this);
102 Вызывает TransformProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform NewTransform) { })
107 Записывает в Gizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::FreeTranslate, this)
109 Вызывает Gizmo->SetActiveTarget(TransformProxy, GetToolManager())
110 Вызывает Gizmo->ReinitializeGizmoTransform(TargetActor->GetActorTransform())
112 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
113 Вызывает DragAlignmentMechanic->Setup(this)
114 Вызывает DragAlignmentMechanic->AddToGizmo(Gizmo)
117 Объявляет — constexpr int NumModifiers = static_cast<int>(MeshPartition::EModifierClassType::LastModifier);
118 Цикл — for (int ModID = 0; ModID < NumModifiers; ModID++)
120   Объявляет — MeshPartition::EModifierClassType Value = static_cast<MeshPartition::EModifierClassType>(ModID);
121   Вызывает ModifierTypes.Add(Value)
125 Если (DefaultModifierTypeID >= 0 && ensure(DefaultModifierTypeID < ModifierTypes.Num()))
127   Записывает в Settings->ModifierType значение ModifierTypes[DefaultModifierTypeID]
```

<a id="sym-266385"></a>

## UE::MeshPartition::UPlaceModifierTool::Setup::__anon70a5116c0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 103 · function

```
UE::MeshPartition::UPlaceModifierTool::Setup::__anon70a5116c0102(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 103–104

```
102 Захват лямбды — [this]
103 Пустое тело функции.
```

<a id="sym-266386"></a>

## UE::MeshPartition::UPlaceModifierTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 131 · function

```
void UE::MeshPartition::UPlaceModifierTool::Shutdown(EToolShutdownType InShutdownType)
```

AST · строки 131–203

```
133 Если (InShutdownType == EToolShutdownType::Accept)
135   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("PlaceMeshModifier", "Place Modifier"))
137   Объявляет — MeshPartition::AModifierActor* TemplateActor = NewObject<MeshPartition::AModifierActor>(this);
139   Объявляет — MeshPartition::AModifierActor* NewActor;
141   Объявляет — FCreateActorParams CreateActorParams;
142   Записывает в CreateActorParams.TargetWorld значение TargetWorld.Get()
143   Записывает в CreateActorParams.BaseName значение StaticEnum<MeshPartition::EModifierClassType>()->GetNameStringByValue(static_cast<int64>(Settings->ModifierType))
144   Записывает в CreateActorParams.Transform значение Gizmo->GetGizmoTransform()
145   Записывает в CreateActorParams.TemplateAsset значение TemplateActor
146   Объявляет — FCreateActorResult Result = UE::Modeling::CreateNewActor(GetToolManager(), MoveTemp(CreateActorParams));
147   Записывает в NewActor значение StaticCast<MeshPartition::AModifierActor*>(Result.NewActor)
149   Если (NewActor != nullptr)
151     Объявляет — FCreateComponentParams Params;
152     Записывает в Params.HostActor значение NewActor
153     Записывает в Params.BaseName значение ""
154     Записывает в Params.bSetAsRoot значение false
155     Записывает в Params.bTransact значение true
156     Записывает в Params.ComponentClass значение GetModifierToCreateClass()
158     Объявляет — FCreateComponentResult Result = UE::Modeling::CreateNewComponentOnActor(GetToolManager(), MoveTemp(Params));
160     Объявляет — MeshPartition::UModifierComponent* ModifierComponent = StaticCast< MeshPartition::UModifierComponent*>(Result.NewComponent);
162     Вызывает SetupNewModifier(NewActor, ModifierComponent)
164     Если (ModifierComponent && TargetMegaMesh.IsValid())
166       Вызывает ModifierComponent->Modify(true)
167       Вызывает ModifierComponent->SetAffectedMeshPartition(TargetMegaMesh.Get())
168       Вызывает ModifierComponent->PostEditChange()
169       Вызывает AssignToActiveLayer(ModifierComponent)
171       Объявляет — UMeshPartitionEditorComponent* EditorComponent = StaticCast<UMeshPartitionEditorComponent*>(TargetMegaMesh->GetMeshPartitionComponent());
172       Если (EditorComponent)
174         Вызывает EditorComponent->OnModifierAssigned()
179     Записывает в NewActor->Modifier значение ModifierComponent
182   Если (NewActor != nullptr)
185     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), NewActor)
188   Вызывает GetToolManager()->EndUndoTransaction()
192 Вызывает Settings->SaveProperties(this)
193 Записывает в Settings значение nullptr
195 Вызывает DragAlignmentMechanic->Shutdown()
196 Записывает в DragAlignmentMechanic значение nullptr
198 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
199 Записывает в Gizmo значение nullptr
201 Вызывает Super::Shutdown(InShutdownType)
```

<a id="sym-266387"></a>

## UE::MeshPartition::UPlaceModifierTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 205 · function

```
void UE::MeshPartition::UPlaceModifierTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление DragAlignmentMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает DragAlignmentMechanic->Render(RenderAPI)
```

<a id="sym-266388"></a>

## UE::MeshPartition::UPlaceModifierTool::SetDefaultModifierType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 210 · function

```
void UE::MeshPartition::UPlaceModifierTool::SetDefaultModifierType(int32 InModifierTypeID)
```

Выполняет присваивание DefaultModifierTypeID из InModifierTypeID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в DefaultModifierTypeID значение InModifierTypeID
```

<a id="sym-266389"></a>

## UE::MeshPartition::UPlaceModifierTool::GetModifierToCreateClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 215 · function

```
TObjectPtr<UClass> UE::MeshPartition::UPlaceModifierTool::GetModifierToCreateClass()
```

AST · строки 215–247

```
217 Выбор ветви — switch (Settings->ModifierType)
219   Ветка MeshPartition::EModifierClassType::Remesh
220     Возвращает MeshPartition::URemeshModifier::StaticClass()
221   Ветка MeshPartition::EModifierClassType::Patch
222     Возвращает MeshPartition::UPatchModifier::StaticClass()
223   Ветка MeshPartition::EModifierClassType::Project
224     Возвращает MeshPartition::UMeshProjectModifier::StaticClass()
225   Ветка MeshPartition::EModifierClassType::InstancedPatch
226     Возвращает MeshPartition::UInstancedPatchModifier::StaticClass()
227   Ветка MeshPartition::EModifierClassType::TexturePatch
228     Возвращает MeshPartition::UTexturePatchModifier::StaticClass()
229   Ветка MeshPartition::EModifierClassType::Spline
230     Возвращает MeshPartition::USplineModifier::StaticClass()
231   Ветка MeshPartition::EModifierClassType::MeshLayer
232     Возвращает MeshPartition::UProjectMeshLayersModifier::StaticClass()
233   Ветка MeshPartition::EModifierClassType::Noise
234     Возвращает MeshPartition::UNoiseModifier::StaticClass()
235   Ветка MeshPartition::EModifierClassType::Boolean
236     Возвращает MeshPartition::UBooleanModifier::StaticClass()
237   Ветка MeshPartition::EModifierClassType::Lattice
238     Возвращает MeshPartition::ULatticeModifier::StaticClass()
239   Ветка MeshPartition::EModifierClassType::SplineRemesh
240     Возвращает MeshPartition::USplineRemeshModifier::StaticClass()
241   Ветка MeshPartition::EModifierClassType::WeightUtility
242     Возвращает MeshPartition::UWeightUtilityModifier::StaticClass()
243   Ветка default
244     Вызывает ensure(false)
245     Возвращает nullptr
```

<a id="sym-266390"></a>

## UE::MeshPartition::UPlaceModifierTool::SetupNewModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 250 · function

```
void UE::MeshPartition::UPlaceModifierTool::SetupNewModifier(AActor * ContainingActor,MeshPartition::UModifierComponent * Component)
```

AST · строки 250–336

```
252 Объявляет — auto SetScaledSpline = [this](USplineComponent & Component) { if (const MeshPartition::USectionToolTarget* const SectionToolTarget = Cast<MeshPartition::USectionToolTarget>(Target)) { if (const USceneComponent* const SC = SectionToolTarget->GetOwnerSceneComponent()) { const double SplineLength = 0.5 * SC->Bounds.BoxExtent.GetMax(); const FVector StartPoint(0.0, 0.0, 0.0); const FVector EndPoint(SplineLength, 0.0, 0.0); constexpr float StartParam = 0.f; constexpr float EndParam = 1.f; Component.ClearSplinePoints(false); Component.AddPoint(FSplinePoint(StartParam, StartPoint), false); Component.AddPoint(FSplinePoint(EndParam, EndPoint), false); Component.UpdateSpline(); } } };
274 Выбор ветви — switch (Settings->ModifierType)
276   Ветка MeshPartition::EModifierClassType::Remesh
278     Выходит из ближайшего цикла или switch — break;
279   Ветка MeshPartition::EModifierClassType::Patch
281     Выходит из ближайшего цикла или switch — break;
282   Ветка MeshPartition::EModifierClassType::Project
283     Выходит из ближайшего цикла или switch — break;
284   Ветка MeshPartition::EModifierClassType::InstancedPatch
286     Выходит из ближайшего цикла или switch — break;
287   Ветка MeshPartition::EModifierClassType::TexturePatch
289     Выходит из ближайшего цикла или switch — break;
290   Ветка MeshPartition::EModifierClassType::Spline
292     Объявляет — FCreateComponentParams Params;
293     Записывает в Params.HostActor значение ContainingActor
294     Записывает в Params.BaseName значение ""
295     Записывает в Params.bSetAsRoot значение false
296     Записывает в Params.bTransact значение false
297     Записывает в Params.ComponentClass значение USplineComponent::StaticClass()
299     Объявляет — FCreateComponentResult Result = UE::Modeling::CreateNewComponentOnActor(GetToolManager(), MoveTemp(Params));
300     Объявляет — USplineComponent* NewSplineComponent = StaticCast<USplineComponent*>(Result.NewComponent);
301     Вызывает SetScaledSpline(*NewSplineComponent)
303     Объявляет — MeshPartition::USplineModifier* SplineModifier = StaticCast<MeshPartition::USplineModifier*>(Component);
304     Вызывает SplineModifier->SetSplineComponent(NewSplineComponent, false /*don't update now*/)
306     Выходит из ближайшего цикла или switch — break;
307   Ветка MeshPartition::EModifierClassType::MeshLayer
308     Выходит из ближайшего цикла или switch — break;
309   Ветка MeshPartition::EModifierClassType::Noise
310     Выходит из ближайшего цикла или switch — break;
311   Ветка MeshPartition::EModifierClassType::Boolean
312     Выходит из ближайшего цикла или switch — break;
313   Ветка MeshPartition::EModifierClassType::Lattice
314     Выходит из ближайшего цикла или switch — break;
315   Ветка MeshPartition::EModifierClassType::SplineRemesh
317     Объявляет — FCreateComponentParams Params;
318     Записывает в Params.HostActor значение ContainingActor
319     Записывает в Params.BaseName значение ""
320     Записывает в Params.bSetAsRoot значение false
321     Записывает в Params.bTransact значение false
322     Записывает в Params.ComponentClass значение USplineComponent::StaticClass()
324     Объявляет — FCreateComponentResult Result = UE::Modeling::CreateNewComponentOnActor(GetToolManager(), MoveTemp(Params));
325     Объявляет — USplineComponent* NewSplineComponent = StaticCast<USplineComponent*>(Result.NewComponent);
326     Вызывает SetScaledSpline(*NewSplineComponent)
328     Объявляет — MeshPartition::USplineRemeshModifier* SplineRemeshModifier = StaticCast<MeshPartition::USplineRemeshModifier*>(Component);
329     Вызывает SplineRemeshModifier->SetSplineComponent(NewSplineComponent, false /*don't update now*/)
331   Ветка MeshPartition::EModifierClassType::WeightUtility
332     Выходит из ближайшего цикла или switch — break;
333   Ветка default
334     Вызывает ensure(false)
```

<a id="sym-266391"></a>

## UE::MeshPartition::UPlaceModifierTool::SetupNewModifier::__anon70a5116c0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 253 · function

```
UE::MeshPartition::UPlaceModifierTool::SetupNewModifier::__anon70a5116c0202(USplineComponent & Component)
```

Лямбда AST · строки 253–271

```
252 Захват лямбды — [this]
254 Если (const MeshPartition::USectionToolTarget* const SectionToolTarget = Cast<MeshPartition::USectionToolTarget>(Target))
256   Если (const USceneComponent* const SC = SectionToolTarget->GetOwnerSceneComponent())
258     Объявляет — const double SplineLength = 0.5 * SC->Bounds.BoxExtent.GetMax();
260     Объявляет — const FVector StartPoint(0.0, 0.0, 0.0);
261     Объявляет — const FVector EndPoint(SplineLength, 0.0, 0.0);
262     Объявляет — constexpr float StartParam = 0.f;
263     Объявляет — constexpr float EndParam = 1.f;
265     Вызывает Component.ClearSplinePoints(false)
266     Вызывает Component.AddPoint(FSplinePoint(StartParam, StartPoint), false)
267     Вызывает Component.AddPoint(FSplinePoint(EndParam, EndPoint), false)
268     Вызывает Component.UpdateSpline()
```

<a id="sym-266392"></a>

## UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 338 · function

```
void UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer(MeshPartition::UModifierComponent * ModifierComponent)
```

AST · строки 338–367

```
340 Объявляет — using namespace UE::Editor::DataStorage;
341 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
343 Объявляет — const UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>();
345 Если (!Factory)
347   Завершает вызов без значения
350 Объявляет — RowHandle ActiveLayer = InvalidRowHandle;
351 Вызывает DataStorage->RunQuery(Factory->ActiveLayerQuery, Queries::CreateDirectQueryCallbackBinding( [&ActiveLayer](IDirectQueryContext& Context, const RowHandle Row) { ensure(ActiveLayer == InvalidRowHandle); ActiveLayer = Row; }))
358 Если (ActiveLayer == InvalidRowHandle)
360   Завершает вызов без значения
363 Если (FMegaMeshLayerNameColumn* NameCol = DataStorage->GetColumn<FMegaMeshLayerNameColumn>(ActiveLayer); NameCol != nullptr)
365   Вызывает ModifierComponent->SetType(NameCol->Name)
```

<a id="sym-266393"></a>

## UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer::__anon70a5116c0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPlaceModifierTool.cpp, строка 353 · function

```
UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer::__anon70a5116c0302(IDirectQueryContext& Context, const RowHandle Row)
```

Лямбда AST · строки 353–356

```
352 Захват лямбды — [&ActiveLayer]
354 Вызывает ensure(ActiveLayer == InvalidRowHandle)
355 Записывает в ActiveLayer значение Row
```

<a id="sym-266394"></a>

## UE::MeshPartition::CreatePreviewGridLines

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPreviewUtils.cpp, строка 9 · function

```
void UE::MeshPartition::CreatePreviewGridLines(const FBox & Box,FIntVector Dims,const FString & LineGroupName,UPreviewGeometry * PreviewGeometry)
```

AST · строки 9–41

```
11 Записывает в Dims значение Dims.ComponentMax(FIntVector(1))
13 Вызывает PreviewGeometry->CreateOrUpdateLineSet(LineGroupName, 1, [&Box, &Dims](int32 Index, TArray<FRenderableLine>& LinesOut) { const float Thickness = 3.f; const FColor LineColor = FColor::Orange; const FIntVector LinesPer = Dims + FIntVector(1); const int32 NumEdges = LinesPer.X * LinesPer.Y + LinesPer.X * LinesPer.Z + LinesPer.Y * LinesPer.Z; LinesOut.Reserve(NumEdges); const FVector BoxDiag = Box.Max - Box.Min; // cycle through dims, drawing a grid of lines across the other dimensions for (int32 A = 0, B = 1, C = 2; A < 3; B = C, C = A++) { FVector StartPt = Box.Min, EndPt = Box.Min; EndPt[A] = Box.Max[A]; const double BStep = BoxDiag[B] / (double)(LinesPer[B] - 1); const double CStep = BoxDiag[C] / (double)(LinesPer[C] - 1); for (int32 BIdx = 0; BIdx < LinesPer[B]; ++BIdx) { EndPt[B] = StartPt[B] = Box.Min[B] + BStep * BIdx; for (int32 CIdx = 0; CIdx < LinesPer[C]; ++CIdx) { EndPt[C] = StartPt[C] = Box.Min[C] + CStep * CIdx; LinesOut.Add(FRenderableLine(StartPt, EndPt, LineColor, Thickness)); } } } } )
```

<a id="sym-266395"></a>

## UE::MeshPartition::CreatePreviewGridLines::__anonf86c866d0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPreviewUtils.cpp, строка 14 · function

```
UE::MeshPartition::CreatePreviewGridLines::__anonf86c866d0102(int32 Index, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 14–39

```
13 Захват лямбды — [&Box, &Dims]
15 Объявляет — const float Thickness = 3.f;
16 Объявляет — const FColor LineColor = FColor::Orange;
18 Объявляет — const FIntVector LinesPer = Dims + FIntVector(1);
19 Объявляет — const int32 NumEdges = LinesPer.X * LinesPer.Y + LinesPer.X * LinesPer.Z + LinesPer.Y * LinesPer.Z;
20 Вызывает LinesOut.Reserve(NumEdges)
21 Объявляет — const FVector BoxDiag = Box.Max - Box.Min;
23 Цикл — for (int32 A = 0, B = 1, C = 2; A < 3; B = C, C = A++)
25   Объявляет — FVector StartPt = Box.Min, EndPt = Box.Min;
26   Записывает в EndPt[A] значение Box.Max[A]
27   Объявляет — const double BStep = BoxDiag[B] / (double)(LinesPer[B] - 1);
28   Объявляет — const double CStep = BoxDiag[C] / (double)(LinesPer[C] - 1);
29   Цикл — for (int32 BIdx = 0; BIdx < LinesPer[B]; ++BIdx)
31     Записывает в EndPt[B] значение StartPt[B] = Box.Min[B] + BStep * BIdx
32     Цикл — for (int32 CIdx = 0; CIdx < LinesPer[C]; ++CIdx)
34       Записывает в EndPt[C] значение StartPt[C] = Box.Min[C] + CStep * CIdx
35       Вызывает LinesOut.Add(FRenderableLine(StartPt, EndPt, LineColor, Thickness))
```

<a id="sym-266396"></a>

## UE::MeshPartition::CreatePreviewGridLines

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionPreviewUtils.h, строка 13 · prototype

```
void UE::MeshPartition::CreatePreviewGridLines(const FBox & Box,FIntVector Dims,const FString & LineGroupName,UPreviewGeometry * PreviewGeometry)
```

[Разбор связанной реализации](symbols-0267.md#sym-266394)

<a id="sym-266397"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 35 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UMeshPartitionResectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 35–45

```
37 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMeshPartitionComponentBackedTarget::StaticClass(), });
44 Возвращает TypeRequirements
```

<a id="sym-266398"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 47 · function

```
bool UE::MeshPartition::UMeshPartitionResectionToolBuilder::CanBuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 47–50

```
49 Возвращает (InSceneState.TargetManager->CountSelectedAndTargetable(InSceneState, GetTargetRequirements()) >= 1)
```

<a id="sym-266399"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 52 · function

```
UMultiSelectionMeshEditingTool * UE::MeshPartition::UMeshPartitionResectionToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

AST · строки 52–55

```
54 Возвращает NewObject<UMeshPartitionResectionTool>(InSceneState.ToolManager)
```

<a id="sym-266400"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 59 · function

```
void UE::MeshPartition::UMeshPartitionResectionTool::Setup()
```

AST · строки 59–92

```
61 Вызывает Super::Setup()
63 Записывает в Properties значение NewObject<UMeshPartitionResectionToolProperties>(this)
64 Вызывает AddToolPropertySource(Properties)
65 Вызывает Properties->RestoreProperties(this)
67 Вызывает Properties->WatchProperty(Properties->SectionLayout, [this](FIntVector SectionLayout) { bPreviewGeometryNeedsUpdate = true; })
72 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
74 Если (!ensure(!Targets.IsEmpty()))
76   Завершает вызов без значения
81 Объявляет — USceneComponent* Target0Component = ToolTarget::GetTargetSceneComponent(Targets[0]);
82 Вызывает PreviewGeometry->CreateInWorld(Target0Component->GetWorld(), FTransform::Identity)
83 Записывает в ResectionBounds значение Target0Component->Bounds.GetBox()
85 Цикл — for (int32 TargetIdx = 1; TargetIdx < Targets.Num(); ++TargetIdx)
87   Объявляет — USceneComponent* SceneComp = ToolTarget::GetTargetSceneComponent(Targets[TargetIdx]);
88   Объявляет — FBox TargetBox = SceneComp->Bounds.GetBox();
89   Обновляет ResectionBounds операцией += с TargetBox
91 Вызывает CreateOrUpdatePreviewGeometry()
```

<a id="sym-266401"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Setup::__anon71390b840102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 68 · function

```
UE::MeshPartition::UMeshPartitionResectionTool::Setup::__anon71390b840102(FIntVector SectionLayout)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-266402"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 94 · function

```
void UE::MeshPartition::UMeshPartitionResectionTool::OnTick(float DeltaTime)
```

AST · строки 94–101

```
96 Если (bPreviewGeometryNeedsUpdate)
98   Вызывает CreateOrUpdatePreviewGeometry()
99   Записывает в bPreviewGeometryNeedsUpdate значение false
```

<a id="sym-266403"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 103 · function

```
void UE::MeshPartition::UMeshPartitionResectionTool::CreateOrUpdatePreviewGeometry()
```

AST · строки 103–106

```
105 Вызывает CreatePreviewGridLines(ResectionBounds, GetClampedSectionLayout(), TEXT("SectionDivisionLines"), PreviewGeometry)
```

<a id="sym-266404"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 108 · function

```
void UE::MeshPartition::UMeshPartitionResectionTool::OnShutdown(EToolShutdownType InShutdownType)
```

AST · строки 108–121

```
110 Вызывает Properties->SaveProperties(this)
112 Если (InShutdownType == EToolShutdownType::Accept)
114   Вызывает Resection()
117 Если (PreviewGeometry)
119   Вызывает PreviewGeometry->Disconnect()
```

<a id="sym-266405"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Resection

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 123 · function

```
void UE::MeshPartition::UMeshPartitionResectionTool::Resection()
```

AST · строки 123–324

```
125 Объявляет — bool bNeedsMerge = Targets.Num() > 1;
126 Объявляет — FIntVector UseSectionLayout = Properties->SectionLayout.ComponentMax(FIntVector(1, 1, 1));
127 Объявляет — bool bNeedsSplit = UseSectionLayout.GetMax() > 1;
128 Если (!bNeedsMerge && !bNeedsSplit)
131   Завершает вызов без значения
134 Объявляет — static FGetMeshParameters GetMeshParams;
135 Записывает в GetMeshParams.bWantMeshTangents значение true
137 Объявляет — TArray<FDynamicMesh3> InputMeshes;
138 Вызывает InputMeshes.Reserve(Targets.Num())
139 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
141   Вызывает InputMeshes.Add(ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx], GetMeshParams))
144 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ResectionMeshesToolTransactionName", "Resection Meshes"))
146 Объявляет — FDynamicMesh3 AccumulatedMesh;
147 Вызывает AccumulatedMesh.EnableTriangleGroups()
148 Вызывает AccumulatedMesh.EnableAttributes()
149 Вызывает AccumulatedMesh.Attributes()->EnableTangents()
150 Вызывает AccumulatedMesh.Attributes()->EnableMaterialID()
151 Вызывает AccumulatedMesh.Attributes()->EnablePrimaryColors()
153 Объявляет — constexpr int SkipIndex = 0;
154 Объявляет — AActor* SkipActor = ToolTarget::GetTargetActor(Targets[SkipIndex]);
155 Вызывает check(SkipActor)
157 Объявляет — FTransform TargetToWorld = SkipActor->GetRootComponent()->GetComponentTransform();
160 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> OutputMeshes;
161 Объявляет — TArray<FIntVector> OutputIDtoCell;
162 Объявляет — TArray<int32> OutputIndexToID;
165 Объявляет — FScopedSlowTask SlowTask(Targets.Num() + 2, LOCTEXT("CombineMeshesBuild", "Merging and processing input meshes ..."));
167 Вызывает SlowTask.MakeDialog()
169 Цикл — for (int32 SectionIdx = 0; SectionIdx < Targets.Num(); SectionIdx++)
171   Вызывает SlowTask.EnterProgressFrame(1)
173   Объявляет — FDynamicMesh3& SectionMesh = InputMeshes[SectionIdx];
175   Если (SectionIdx != SkipIndex)
177     Объявляет — UPrimitiveComponent* SectionComponent = ToolTarget::GetTargetComponent(Targets[SectionIdx]);
178     Объявляет — FTransform ComponentToWorld = SectionComponent->GetComponentTransform();
183     Объявляет — const FTransform3d ComponentToTarget = ComponentToWorld * TargetToWorld.Inverse();
185     Вызывает MeshTransforms::ApplyTransform(SectionMesh, ComponentToTarget, true)
188   Вызывает AccumulatedMesh.AppendWithOffsets(SectionMesh)
191 Вызывает SlowTask.EnterProgressFrame(1)
194 Если (Properties->bWeldEdges)
196   Объявляет — FMergeCoincidentMeshEdges Merger(&AccumulatedMesh);
197   Записывает в Merger.MergeVertexTolerance значение 0.0001
198   Записывает в Merger.MergeSearchTolerance значение 2 * Merger.MergeVertexTolerance
199   Записывает в Merger.OnlyUniquePairs значение false
200   Записывает в Merger.bWeldAttrsOnMergedEdges значение true
202   Вызывает ensure(Merger.Apply())
205 Вызывает SlowTask.EnterProgressFrame(1)
209 Объявляет — FVector CellSize = FVector::Max(FVector(UE_DOUBLE_SMALL_NUMBER), (ResectionBounds.Max - ResectionBounds.Min) / (FVector)GetClampedSectionLayout());
210 Объявляет — auto PointToCell = [this, CellSize](FVector Point) -> FIntVector const { FVector RelativeLocation = Point - ResectionBounds.Min; return FIntVector(RelativeLocation / CellSize); };
218 Объявляет — TArray<FIntVector> TIDtoCell;
219 Вызывает TIDtoCell.SetNumUninitialized(AccumulatedMesh.MaxTriangleID())
220 Вызывает ParallelFor(AccumulatedMesh.MaxTriangleID(), [&AccumulatedMesh, &TargetToWorld, &PointToCell, &TIDtoCell](int32 TID) { if (!AccumulatedMesh.IsTriangle(TID)) { return; } FVector V0, V1, V2; AccumulatedMesh.GetTriVertices(TID, V0, V1, V2); FVector Center = (V0 + V1 + V2) / 3.0; FVector WorldCenter = TargetToWorld.TransformPosition(Center); TIDtoCell[TID] = PointToCell(WorldCenter); } )
235 Объявляет — TMap<FIntVector, int32> CellToOutputID;
236 Перебор — for (int32 TID : AccumulatedMesh.TriangleIndicesItr())
238   Объявляет — FIntVector Cell = TIDtoCell[TID];
239   Объявляет — int32* FoundID = CellToOutputID.Find(Cell);
240   Если (!FoundID)
242     Вызывает CellToOutputID.Add(Cell, OutputIDtoCell.Add(Cell))
246 Если (!FDynamicMeshEditor::SplitMesh(&AccumulatedMesh, OutputMeshes, false, [this, &CellToOutputID, &TIDtoCell](int32 TID) -> int32 { return CellToOutputID[TIDtoCell[TID]]; }, INDEX_NONE, &OutputIndexToID ))
255   Вызывает OutputMeshes.SetNum(1)
256   Записывает в OutputMeshes[0] значение MakeUnique<FDynamicMesh3>(MoveTemp(AccumulatedMesh))
257   Вызывает OutputIndexToID.SetNum(1)
258   Записывает в OutputIndexToID[0] значение 0
260   Вызывает ensure(OutputIDtoCell.Num() == 1)
265 Если (!OutputMeshes.IsEmpty())
268   Объявляет — FComponentMaterialSet MaterialSet = ToolTarget::GetMaterialSet(Targets[0]);
269   Объявляет — TArray<UMaterialInterface*> Materials = MaterialSet.Materials;
274   Объявляет — const AMeshPartition* MeshPartition = Cast<AMeshPartition>(SkipActor);
275   Если (!MeshPartition)
277     Записывает в MeshPartition значение Cast<AMeshPartition>(SkipActor->GetAttachParentActor())
279   Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent());
280   Если (MeshPartitionEditorComponent != nullptr)
282     Объявляет — FScopedSlowTask SlowTask(OutputMeshes.Num(), LOCTEXT("SplitMeshesToSections", "Splitting meshes to sections ..."));
284     Вызывает SlowTask.MakeDialog()
286     Цикл — for (int32 Idx = 0; Idx < OutputMeshes.Num(); ++Idx)
288       Вызывает SlowTask.EnterProgressFrame(1)
290       Объявляет — AActor* NewActor = nullptr;
293       Объявляет — FVector Center = OutputMeshes[Idx]->GetBounds().Center();
294       Объявляет — FVector WorldCenter = TargetToWorld.TransformPosition(Center);
295       Вызывает MeshTransforms::Translate(*OutputMeshes[Idx], -Center)
296       Объявляет — FTransform OutputTransform = FTransform(Center) * TargetToWorld;
298       Записывает в NewActor значение MeshPartitionEditorComponent->SpawnBaseModifier(MoveTemp(*OutputMeshes[Idx]), Materials, OutputTransform)
299       Объявляет — FIntVector Cell = OutputIDtoCell[OutputIndexToID[Idx]];
302       Объявляет — const FString ActorLabel = FString::Format(TEXT("Resection_X{0}-Y{1}-Z{2}"), { Cell.X, Cell.Y, Cell.Z });
303       Вызывает NewActor->SetActorLabel(ActorLabel)
308 Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), SkipActor)
313 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RemoveSources", "Remove Inputs"))
315 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
317   Объявляет — AActor* Actor = ToolTarget::GetTargetActor(Targets[Idx]);
318   Вызывает Actor->Destroy()
320 Вызывает GetToolManager()->EndUndoTransaction()
323 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-266406"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 211 · function

```
FIntVector const UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840202(FVector Point)
```

Лямбда AST · строки 211–215

```
210 Захват лямбды — [this, CellSize]
212 Объявляет — FVector RelativeLocation = Point - ResectionBounds.Min;
214 Возвращает FIntVector(RelativeLocation / CellSize)
```

<a id="sym-266407"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 221 · function

```
UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840302(int32 TID)
```

Лямбда AST · строки 221–231

```
220 Захват лямбды — [&AccumulatedMesh, &TargetToWorld, &PointToCell, &TIDtoCell]
222 Если (!AccumulatedMesh.IsTriangle(TID))
224   Завершает вызов без значения
226 Объявляет — FVector V0, V1, V2;
227 Вызывает AccumulatedMesh.GetTriVertices(TID, V0, V1, V2)
228 Объявляет — FVector Center = (V0 + V1 + V2) / 3.0;
229 Объявляет — FVector WorldCenter = TargetToWorld.TransformPosition(Center);
230 Записывает в TIDtoCell[TID] значение PointToCell(WorldCenter)
```

<a id="sym-266408"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionResectionTool.cpp, строка 248 · function

```
int32 UE::MeshPartition::UMeshPartitionResectionTool::Resection::__anon71390b840402(int32 TID)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this, &CellToOutputID, &TIDtoCell]
249 Возвращает CellToOutputID[TIDtoCell[TID]]
```

<a id="sym-266409"></a>

## UE::MeshPartition::USectionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSectionToolTarget.cpp, строка 15 · function

```
void UE::MeshPartition::USectionToolTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 15–46

```
17 Объявляет — MeshPartition::UMeshProviderModifier* BaseMeshObject = Cast<MeshPartition::UMeshProviderModifier>(Component->GetOuter());
18 Если (!ensure(BaseMeshObject))
20   Завершает вызов без значения
27 Объявляет — auto SetPreviewSectionVisibility = [bVisible](MeshPartition::UMeshProviderModifier* BaseSection, MeshPartition::APreviewSection* PreviewSection) { if (PreviewSection && PreviewSection->GetRootComponent()) { PreviewSection->GetRootComponent()->SetVisibility(bVisible, /*bPropagateToChildren*/ true); } };
35 Вызывает SetPreviewSectionVisibility(BaseMeshObject, BaseMeshObject->GetPreviewSection())
37 Если (!bVisible)
40   Вызывает BaseMeshObject->OnPreviewSectionReassignment().AddWeakLambda(this, SetPreviewSectionVisibility)
42 Иначе
44   Вызывает BaseMeshObject->OnPreviewSectionReassignment().RemoveAll(this)
```

<a id="sym-266410"></a>

## UE::MeshPartition::USectionToolTarget::SetOwnerVisibility::__anone81c0c140102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSectionToolTarget.cpp, строка 28 · function

```
UE::MeshPartition::USectionToolTarget::SetOwnerVisibility::__anone81c0c140102(MeshPartition::UMeshProviderModifier* BaseSection, MeshPartition::APreviewSection* PreviewSection)
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — [bVisible]
29 Если (PreviewSection && PreviewSection->GetRootComponent())
31   Вызывает PreviewSection->GetRootComponent()->SetVisibility(bVisible, /*bPropagateToChildren*/ true)
```

<a id="sym-266411"></a>

## UE::MeshPartition::USectionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSectionToolTarget.cpp, строка 51 · function

```
bool UE::MeshPartition::USectionToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

AST · строки 51–64

```
53 Объявляет — MeshPartition::UMeshProviderModifier* ParentComponent = Cast<MeshPartition::UMeshProviderModifier>(InSourceObject);
54 Если (!IsValid(ParentComponent))
56   Возвращает false
58 Объявляет — UDynamicMeshComponent* MeshComponent = ParentComponent->MeshComponent;
59 Возвращает IsValid(MeshComponent) && !MeshComponent->IsUnreachable() && MeshComponent->IsValidLowLevel() && MeshComponent->GetDynamicMesh() && InRequirements.AreSatisfiedBy(MeshPartition::USectionToolTarget::StaticClass())
```

<a id="sym-266412"></a>

## UE::MeshPartition::USectionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSectionToolTarget.cpp, строка 66 · function

```
UToolTarget * UE::MeshPartition::USectionToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

AST · строки 66–80

```
69 Объявляет — MeshPartition::UMeshProviderModifier* ParentComponent = Cast<MeshPartition::UMeshProviderModifier>(InSourceObject);
70 Если (!ensure(IsValid(ParentComponent)))
72   Возвращает nullptr
75 Объявляет — MeshPartition::USectionToolTarget* Target = NewObject<MeshPartition::USectionToolTarget>();
76 Вызывает Target->InitializeComponent(ParentComponent->MeshComponent)
77 Вызывает checkSlow(Target->IsValid() && InRequirements.AreSatisfiedBy(Target))
79 Возвращает Target
```

<a id="sym-266413"></a>

## UE::MeshPartition::USplitToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 32 · function

```
UMeshSurfacePointTool * UE::MeshPartition::USplitToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

AST · строки 32–35

```
34 Возвращает NewObject<MeshPartition::USplitTool>(InSceneState.ToolManager)
```

<a id="sym-266414"></a>

## UE::MeshPartition::USplitToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 37 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::USplitToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 37–47

```
39 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMeshPartitionComponentBackedTarget::StaticClass(), });
46 Возвращает TypeRequirements
```

<a id="sym-266415"></a>

## UE::MeshPartition::USplitTool::USplitTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 50 · function

```
UE::MeshPartition::USplitTool::USplitTool()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-266416"></a>

## UE::MeshPartition::USplitTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 54 · function

```
void UE::MeshPartition::USplitTool::Setup()
```

AST · строки 54–65

```
56 Вызывает Super::Setup()
59 Вызывает RemoveToolPropertySource(SelectionActions)
60 Вызывает RemoveToolPropertySource(SelectionProps)
61 Вызывает RemoveToolPropertySource(EditActions)
62 Вызывает RemoveToolPropertySource(UVChannelProperties)
63 Вызывает RemoveToolPropertySource(PolygroupLayerProperties)
64 Вызывает RemoveToolPropertySource(MeshStatisticsProperties)
```

<a id="sym-266417"></a>

## UE::MeshPartition::USplitTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 67 · function

```
void UE::MeshPartition::USplitTool::OnShutdown(EToolShutdownType InShutdownType)
```

AST · строки 67–75

```
69 Если (InShutdownType == EToolShutdownType::Accept)
71   Вызывает SeparateSelectedTriangles()
74 Вызывает Super::OnShutdown(InShutdownType)
```

<a id="sym-266418"></a>

## UE::MeshPartition::USplitTool::SeparateSelectedTriangles

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionSplitTool.cpp, строка 77 · function

```
void UE::MeshPartition::USplitTool::SeparateSelectedTriangles()
```

AST · строки 77–134

```
79 Вызывает check(SelectionType == EMeshSelectionElementType::Face)
80 Объявляет — TArray<int32> SelectedFaces = Selection->GetElements(EMeshSelectionElementType::Face);
81 Если (SelectedFaces.Num() == 0)
83   Завершает вызов без значения
86 Объявляет — const FDynamicMesh3* SourceMesh = PreviewMesh->GetPreviewDynamicMesh();
87 Если (SelectedFaces.Num() == SourceMesh->TriangleCount())
90   Завершает вызов без значения
93 Объявляет — FTransform3d Transform(PreviewMesh->GetTransform());
96 Объявляет — FDynamicMesh3 SeparatedMesh;
97 Вызывает SeparatedMesh.EnableTriangleGroups()
98 Вызывает SeparatedMesh.EnableAttributes()
99 Вызывает SeparatedMesh.Attributes()->EnableMatchingAttributes(*SourceMesh->Attributes())
100 Объявляет — FDynamicMeshEditor Editor(&SeparatedMesh);
101 Объявляет — FMeshIndexMappings Mappings;
101 Объявляет — FDynamicMeshEditResult EditResult;
102 Вызывает Editor.AppendTriangles(SourceMesh, SelectedFaces, Mappings, EditResult)
104 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MegaMeshSplitTool_Split", "Split"))
106 Объявляет — FComponentMaterialSet MaterialSet = ToolTarget::GetMaterialSet(Target);
107 Объявляет — TArray<UMaterialInterface*> Materials = MaterialSet.Materials;
109 Объявляет — AActor* TargetActor = ToolTarget::GetTargetActor(Target);
110 Объявляет — const AMeshPartition* MegaMesh = Cast<AMeshPartition>(TargetActor);
111 Если (!MegaMesh)
113   Записывает в MegaMesh значение Cast<AMeshPartition>(TargetActor->GetAttachParentActor())
115 Объявляет — FString AssetName = TargetActor->GetActorNameOrLabel();
117 Объявляет — UMeshPartitionEditorComponent* MegaMeshEditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent());
118 Объявляет — AActor* NewActor = nullptr;
120 Если (MegaMeshEditorComponent != nullptr)
122   Записывает в NewActor значение MegaMeshEditorComponent->SpawnBaseModifier(MoveTemp(SeparatedMesh), Materials, Transform)
125 Вызывает GetToolManager()->EndUndoTransaction()
127 Если (NewActor != nullptr)
129   Вызывает SpawnedActors.Add(NewActor)
130   Вызывает DeleteSelectedTriangles()
132   Записывает в bHaveModifiedMesh значение true
```

<a id="sym-266419"></a>

## UE::MeshPartition::UStitchToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 30 · function

```
UInteractiveTool * UE::MeshPartition::UStitchToolBuilder::BuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 30–62

```
32 Объявляет — UToolTarget* Target = nullptr;
33 Объявляет — UToolTarget* TargetToStitch = nullptr;
36 Вызывает InSceneState.TargetManager->EnumerateSelectedAndTargetableComponents(InSceneState, GetStitchableTargetRequirements(), [&](UActorComponent* Component) { // Find the first MegaMeshComponentBackedTarget which also matches all the other requirements. This will be the base target for the tool. if (InSceneState.TargetManager->CanBuildTarget(Component, GetTargetRequirements())) { Target = InSceneState.TargetManager->BuildTarget(Component, GetTargetRequirements()); } // Then find another non-megamesh target which meet the base requirements. This will be the target mesh to stitch into the megamesh. // Skip components that belong to a MeshPartition (preview sections or the MeshPartition actor itself). else if (TargetToStitch == nullptr && !Component->GetOwner()->IsA<MeshPartition::APreviewSection>() && !Component->GetOwner()->IsA<MeshPartition::AMeshPartition>()) { TargetToStitch = InSceneState.TargetManager->BuildTarget(Component, GetStitchableTargetRequirements()); } })
53 Вызывает check(Target && TargetToStitch)
55 Объявляет — MeshPartition::UStitchTool* Result = NewObject<MeshPartition::UStitchTool>(InSceneState.ToolManager);
56 Вызывает Result->SetWorld(InSceneState.World)
58 Вызывает Result->SetTarget(Target)
59 Вызывает Result->SetTargetToStitch(TargetToStitch)
61 Возвращает Result
```

<a id="sym-266420"></a>

## UE::MeshPartition::UStitchToolBuilder::BuildTool::__anon4b7c3ba70102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 37 · function

```
UE::MeshPartition::UStitchToolBuilder::BuildTool::__anon4b7c3ba70102(UActorComponent* Component)
```

Лямбда AST · строки 37–51

```
36 Захват лямбды — [&]
39 Если (InSceneState.TargetManager->CanBuildTarget(Component, GetTargetRequirements()))
41   Записывает в Target значение InSceneState.TargetManager->BuildTarget(Component, GetTargetRequirements())
45 Иначе
45   Если (TargetToStitch == nullptr && !Component->GetOwner()->IsA<MeshPartition::APreviewSection>() && !Component->GetOwner()->IsA<MeshPartition::AMeshPartition>())
49     Записывает в TargetToStitch значение InSceneState.TargetManager->BuildTarget(Component, GetStitchableTargetRequirements())
```

<a id="sym-266421"></a>

## UE::MeshPartition::UStitchToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 64 · function

```
bool UE::MeshPartition::UStitchToolBuilder::CanBuildTool(const FToolBuilderState & InSceneState) const
```

AST · строки 64–87

```
66 Объявляет — int32 NumMegaMeshTargets = 0;
67 Объявляет — int32 NumStitchableMeshes = 0;
69 Вызывает InSceneState.TargetManager->EnumerateSelectedAndTargetableComponents(InSceneState, GetStitchableTargetRequirements(), [&](UActorComponent* Component) { // Find the first MegaMeshComponentBackedTarget which also matches all the other requirements. This will be the base target for the tool. if (InSceneState.TargetManager->CanBuildTarget(Component, GetTargetRequirements())) { ++NumMegaMeshTargets; } // Then collect all other non-megamesh targets which meet the base requirements. These will be the target meshes to stitch into the megamesh. // Skip components that belong to a MeshPartition (preview sections or the MeshPartition actor itself). else if (!Component->GetOwner()->IsA<MeshPartition::APreviewSection>() && !Component->GetOwner()->IsA<MeshPartition::AMeshPartition>()) { ++NumStitchableMeshes; } })
86 Возвращает NumMegaMeshTargets == 1 && NumStitchableMeshes == 1
```

<a id="sym-266422"></a>

## UE::MeshPartition::UStitchToolBuilder::CanBuildTool::__anon4b7c3ba70202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 70 · function

```
UE::MeshPartition::UStitchToolBuilder::CanBuildTool::__anon4b7c3ba70202(UActorComponent* Component)
```

Лямбда AST · строки 70–83

```
69 Захват лямбды — [&]
72 Если (InSceneState.TargetManager->CanBuildTarget(Component, GetTargetRequirements()))
74   Операция — ++NumMegaMeshTargets
78 Иначе
78   Если (!Component->GetOwner()->IsA<MeshPartition::APreviewSection>() && !Component->GetOwner()->IsA<MeshPartition::AMeshPartition>())
81     Операция — ++NumStitchableMeshes
```

<a id="sym-266423"></a>

## UE::MeshPartition::UStitchToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 89 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UStitchToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 89–99

```
91 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UE::MeshPartition::UMeshPartitionComponentBackedTarget::StaticClass(), });
98 Возвращает TypeRequirements
```

<a id="sym-266424"></a>

## UE::MeshPartition::UStitchToolBuilder::GetStitchableTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 101 · function

```
const FToolTargetTypeRequirements & UE::MeshPartition::UStitchToolBuilder::GetStitchableTargetRequirements() const
```

Границы Ctags · строки 101–110

```
103 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), });
109 Возвращает TypeRequirements
```

<a id="sym-266425"></a>

## UE::MeshPartition::UStitchToolActions::PostAction

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 112 · function

```
void UE::MeshPartition::UStitchToolActions::PostAction(MeshPartition::EStitchToolActions InAction)
```

AST · строки 112–118

```
114 Если (ParentTool.IsValid())
116   Вызывает ParentTool->RequestAction(InAction)
```

<a id="sym-266426"></a>

## UE::MeshPartition::UStitchToolActions::Weld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 120 · function

```
void UE::MeshPartition::UStitchToolActions::Weld()
```

Передаёт управление PostAction с аргументами MeshPartition::EStitchToolActions::WeldEdges. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает PostAction(MeshPartition::EStitchToolActions::WeldEdges)
```

<a id="sym-266427"></a>

## UE::MeshPartition::UStitchToolActions::FillHole

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 125 · function

```
void UE::MeshPartition::UStitchToolActions::FillHole()
```

Передаёт управление PostAction с аргументами MeshPartition::EStitchToolActions::FillHole. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает PostAction(MeshPartition::EStitchToolActions::FillHole)
```

<a id="sym-266428"></a>

## UE::MeshPartition::FStitchToolMeshChange::Apply

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 130 · function

```
void UE::MeshPartition::FStitchToolMeshChange::Apply(UObject * InObject)
```

AST · строки 130–136

```
132 Объявляет — UStitchTool* Tool = Cast<MeshPartition::UStitchTool>(InObject);
134 Вызывает MeshChange->Apply(Tool->CurrentMesh.Get(), /* bRevert = */ false)
135 Вызывает Tool->UpdateFromCurrentMesh(false)
```

<a id="sym-266429"></a>

## UE::MeshPartition::FStitchToolMeshChange::Revert

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 138 · function

```
void UE::MeshPartition::FStitchToolMeshChange::Revert(UObject * InObject)
```

AST · строки 138–144

```
140 Объявляет — UStitchTool* Tool = Cast<MeshPartition::UStitchTool>(InObject);
142 Вызывает MeshChange->Apply(Tool->CurrentMesh.Get(), true)
143 Вызывает Tool->UpdateFromCurrentMesh(false)
```

<a id="sym-266430"></a>

## UE::MeshPartition::UStitchTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 146 · function

```
void UE::MeshPartition::UStitchTool::Setup()
```

AST · строки 146–237

```
148 Записывает в CurrentMesh значение MakeShared<FDynamicMesh3>(UE::ToolTarget::GetDynamicMeshCopy(Target))
150 Объявляет — const FDynamicMesh3 MeshToStitch = UE::ToolTarget::GetDynamicMeshCopy(TargetToStitch);
152 Объявляет — FDynamicMeshEditor Editor(CurrentMesh.Get());
153 Объявляет — FMeshIndexMappings IndexMapping;
155 Записывает в WorldTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
156 Объявляет — const FTransform MeshToStitchTransform = UE::ToolTarget::GetLocalToWorldTransform(TargetToStitch);
159 Объявляет — const FTransform MeshToTargetTransform = MeshToStitchTransform * WorldTransform.Inverse();
160 Вызывает Editor.AppendMesh(&MeshToStitch, IndexMapping, [&MeshToTargetTransform](int VertexID, const FVector3d& Position) { return MeshToTargetTransform.TransformPosition(Position); })
165 Записывает в Topology значение MakeShared<FTriangleGroupTopology, ESPMode::ThreadSafe>(CurrentMesh.Get(), false)
166 Вызывает Topology->RebuildTopology()
168 Записывает в MeshSpatial значение MakeShared<FDynamicMeshAABBTree3>()
169 Вызывает MeshSpatial->SetMesh(CurrentMesh.Get())
171 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>()
172 Вызывает Preview->Setup(GetTargetWorld())
173 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
174 Записывает в Preview->PreviewMesh->bBuildSpatialDataStructure значение true
176 Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
177 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
181 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
182 Вызывает Preview->PreviewMesh->UpdatePreview(CurrentMesh.Get())
183 Вызывает Preview->PreviewMesh->EnableWireframe(true)
184 Вызывает Preview->SetVisibility(true)
186 Вызывает Preview->PreviewMesh->SetTransform(WorldTransform)
188 Записывает в SelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
190 Записывает в SelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
191 Вызывает SelectionMechanic->SetShowSelectableCorners(false)
192 Вызывает SelectionMechanic->Setup(this)
194 Объявляет — UMeshTopologySelectionMechanicProperties* SelectionProps = SelectionMechanic->Properties;
196 Записывает в SelectionProps->bSelectEdges значение true
197 Записывает в SelectionProps->bSelectVertices значение false
198 Записывает в SelectionProps->bSelectFaces значение false
199 Записывает в SelectionProps->bDisplayPolygroupReliantControls значение false
204 Если (UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor::Yellow, GetToolManager()))
206   Записывает в Preview->SecondaryMaterial значение SelectionMaterial
209 Вызывает Preview->PreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
215 Вызывает SelectionMechanic->OnFaceSelectionPreviewChanged.AddWeakLambda(this, [this]() { Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
220 Вызывает SelectionMechanic->OnSelectionChanged.AddUObject(this, &UStitchTool::OnSelectionModifiedEvent)
221 Записывает в SelectionMechanic->PolyEdgesRenderer.LineThickness значение 2.0
222 Вызывает SelectionMechanic->Initialize(CurrentMesh.Get(), (FTransform3d)Preview->PreviewMesh->GetTransform(), GetTargetWorld(), Topology.Get(), [this]() { return &GetSpatial(); } )
229 Вызывает Preview->InvalidateResult()
231 Записывает в EditActions значение NewObject<MeshPartition::UStitchToolActions>()
232 Вызывает EditActions->Initialize(this)
233 Вызывает AddToolPropertySource(EditActions)
235 Вызывает UE::ToolTarget::HideSourceObject(Target)
236 Вызывает UE::ToolTarget::HideSourceObject(TargetToStitch)
```

<a id="sym-266431"></a>

## UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 161 · function

```
UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70302(int VertexID, const FVector3d& Position)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&MeshToTargetTransform]
162 Возвращает MeshToTargetTransform.TransformPosition(Position)
```

<a id="sym-266432"></a>

## UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 211 · function

```
UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70402(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Возвращает SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-266433"></a>

## UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 215 · function

```
UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70502()
```

Лямбда AST · строки 215–217

```
215 Захват лямбды — [this]
216 Вызывает Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-266434"></a>

## UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 226 · function

```
UE::MeshPartition::UStitchTool::Setup::__anon4b7c3ba70602()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает &GetSpatial()
```

<a id="sym-266435"></a>

## UE::MeshPartition::UStitchTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 239 · function

```
void UE::MeshPartition::UStitchTool::OnShutdown(EToolShutdownType InShutdownType)
```

AST · строки 239–263

```
241 Вызывает UE::ToolTarget::ShowSourceObject(Target)
242 Вызывает UE::ToolTarget::ShowSourceObject(TargetToStitch)
244 Если (InShutdownType == EToolShutdownType::Accept)
246   Вызывает check(CurrentMesh.IsValid())
247   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MegaMeshStitchTransactionName", "Stitch Mesh Partition"))
248   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *CurrentMesh.Get(), true)
251   Если (AActor* MeshToStitchActor = UE::ToolTarget::GetTargetActor(TargetToStitch))
253     Вызывает MeshToStitchActor->Destroy()
255   Вызывает GetToolManager()->EndUndoTransaction()
257 Вызывает Preview->Shutdown()
258 Вызывает SelectionMechanic->Shutdown()
260 Вызывает CurrentMesh.Reset()
261 Вызывает Topology.Reset()
262 Вызывает MeshSpatial.Reset()
```

<a id="sym-266436"></a>

## UE::MeshPartition::UStitchTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 265 · function

```
void UE::MeshPartition::UStitchTool::OnTick(float InDeltaTime)
```

AST · строки 265–290

```
267 Вызывает Super::OnTick(InDeltaTime)
269 Если (bSelectionStateDirty)
271   Вызывает Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged()
273   Записывает в bSelectionStateDirty значение false
276 Выбор ветви — switch (PendingAction)
278   Ветка MeshPartition::EStitchToolActions::NoAction
279     Выходит из ближайшего цикла или switch — break;
280   Ветка MeshPartition::EStitchToolActions::WeldEdges
281     Вызывает ApplyWeld()
282     Выходит из ближайшего цикла или switch — break;
283   Ветка MeshPartition::EStitchToolActions::FillHole
284     Вызывает ApplyFillHole()
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
286     Операция — ;
289 Записывает в PendingAction значение MeshPartition::EStitchToolActions::NoAction
```

<a id="sym-266437"></a>

## UE::MeshPartition::UStitchTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 292 · function

```
void UE::MeshPartition::UStitchTool::Render(IToolsContextRenderAPI * InRenderAPI)
```

Передаёт управление SelectionMechanic->Render с аргументами InRenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает SelectionMechanic->Render(InRenderAPI)
```

<a id="sym-266438"></a>

## UE::MeshPartition::UStitchTool::RequestAction

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 297 · function

```
void UE::MeshPartition::UStitchTool::RequestAction(MeshPartition::EStitchToolActions InAction)
```

AST · строки 297–303

```
299 Если (PendingAction == MeshPartition::EStitchToolActions::NoAction)
301   Записывает в PendingAction значение InAction
```

<a id="sym-266439"></a>

## UE::MeshPartition::UStitchTool::GetSpatial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 305 · function

```
FDynamicMeshAABBTree3 & UE::MeshPartition::UStitchTool::GetSpatial()
```

Границы Ctags · строки 305–313

```
307 Если (bSpatialDirty)
309   Вызывает MeshSpatial->Build()
310   Записывает в bSpatialDirty значение false
312 Возвращает *MeshSpatial
```

<a id="sym-266440"></a>

## UE::MeshPartition::UStitchTool::OnSelectionModifiedEvent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 315 · function

```
void UE::MeshPartition::UStitchTool::OnSelectionModifiedEvent()
```

Выполняет присваивание bSelectionStateDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в bSelectionStateDirty значение true
```

<a id="sym-266441"></a>

## UE::MeshPartition::UStitchTool::ApplyWeld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 320 · function

```
void UE::MeshPartition::UStitchTool::ApplyWeld()
```

AST · строки 320–420

```
322 Если (SelectionMechanic->GetActiveSelection().SelectedEdgeIDs.Num() != 2)
324   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedEdgeCount", "Cannot Weld current selection, selection must be exactly 2 edges."), EToolMessageLevel::UserWarning)
327   Завершает вызов без значения
330 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
331 Объявляет — FDynamicMesh3 MeshCopy(*Mesh);
333 Объявляет — FGroupTopologySelection CurrentSelection = SelectionMechanic->GetActiveSelection();
334 Объявляет — TArray<int32> SelectedEdgeIDs = CurrentSelection.SelectedEdgeIDs.Array();
335 Объявляет — FEdgeSpan& SpanA = Topology->Edges[SelectedEdgeIDs[0]].Span;
336 Объявляет — FEdgeSpan& SpanB = Topology->Edges[SelectedEdgeIDs[1]].Span;
338 Если (SpanA.Vertices[0] == SpanA.Vertices.Last() || SpanB.Vertices[0] == SpanB.Vertices.Last())
340   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedEdgesAreLoops", "Cannot Weld current selection, selected edges must not be loops."), EToolMessageLevel::UserWarning)
343   Завершает вызов без значения
346 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
347 Вызывает ChangeTracker.BeginChange()
350 Перебор — for (int Vert : SpanA.Vertices)
352   Вызывает ChangeTracker.SaveVertexOneRingTriangles(Vert, true)
356 Перебор — for (int Vert : SpanB.Vertices)
358   Вызывает ChangeTracker.SaveVertexOneRingTriangles(Vert, true)
361 Объявляет — FWeldEdgeSequence EdgeWelder(&MeshCopy, SpanA, SpanB);
362 Записывает в EdgeWelder.bAllowIntermediateTriangleDeletion значение true
363 Записывает в EdgeWelder.bAllowFailedMerge значение true
365 Объявляет — FWeldEdgeSequence::EWeldResult Result = EdgeWelder.Weld();
366 Если (Result != FWeldEdgeSequence::EWeldResult::Ok)
368   Выбор ветви — switch (Result)
370     Ветка FWeldEdgeSequence::EWeldResult::Failed_EdgesNotBoundaryEdges
371       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedBoundary", "Cannot Weld current selection, selected edges must be boundary edges."), EToolMessageLevel::UserWarning)
374       Выходит из ближайшего цикла или switch — break;
376     Ветка FWeldEdgeSequence::EWeldResult::Failed_CannotSplitEdge
377       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedSplitEdge", "Cannot Weld current selection, failed to insert vertex."), EToolMessageLevel::UserWarning)
380       Выходит из ближайшего цикла или switch — break;
382     Ветка FWeldEdgeSequence::EWeldResult::Failed_TriangleDeletionDisabled
383       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedTriDeleteDisabled", "Cannot Weld current selection, deletion of edges connecting selected edges is disabled."), EToolMessageLevel::UserWarning)
386       Выходит из ближайшего цикла или switch — break;
388     Ветка FWeldEdgeSequence::EWeldResult::Failed_CannotDeleteTriangle
389       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedTriDeleteFailed", "Cannot Weld current selection, failed to delete edge connecting selected edges."), EToolMessageLevel::UserWarning)
392       Выходит из ближайшего цикла или switch — break;
394     Ветка FWeldEdgeSequence::EWeldResult::Failed_Other
395     Ветка default
396       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedOther", "Cannot Weld current selection, bad geometry."), EToolMessageLevel::UserWarning)
399       Выходит из ближайшего цикла или switch — break;
402   Завершает вызов без значения
404 Иначе
407   Записывает в *Mesh значение MeshCopy
409   Если (EdgeWelder.UnmergedEdgePairsOut.Num() != 0)
411     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesCompletedSeamsRemain", "Warning: welding incomplete because it would create " "invalid geometry (attached non manifold edge or duplicate triangle). Seam still exists at weld " "location. Modify attached triangles and retry, or undo."), EToolMessageLevel::UserWarning)
419 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("MegaMeshStitchWeldEdgeChange", "Weld Edges"), ChangeTracker.EndChange())
```

<a id="sym-266442"></a>

## UE::MeshPartition::UStitchTool::ApplyFillHole

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 422 · function

```
void UE::MeshPartition::UStitchTool::ApplyFillHole()
```

AST · строки 422–465

```
424 Если (BeginMeshEdgeEditChange() == false)
426   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnEdgeFillFailed", "Cannot Fill current selection"), EToolMessageLevel::UserWarning)
427   Завершает вызов без значения
430 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
431 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
432 Вызывает ChangeTracker.BeginChange()
433 Перебор — for (FSelectedEdge& FillEdge : ActiveEdgeSelection)
435   Если (Mesh->IsBoundaryEdge(FillEdge.EdgeIDs[0]))
437     Объявляет — FMeshBoundaryLoops BoundaryLoops(Mesh);
438     Объявляет — int32 LoopID = BoundaryLoops.FindLoopContainingEdge(FillEdge.EdgeIDs[0]);
439     Если (LoopID >= 0)
441       Объявляет — FEdgeLoop& Loop = BoundaryLoops.Loops[LoopID];
442       Объявляет — FSimpleHoleFiller Filler(Mesh, Loop);
443       Записывает в Filler.FillType значение FSimpleHoleFiller::EFillType::PolygonEarClipping
444       Объявляет — int32 NewGroupID = Mesh->AllocateTriangleGroup();
445       Вызывает Filler.Fill(NewGroupID)
448       Если (Mesh->HasAttributes())
450         Объявляет — TArray<FVector3d> VertexPositions;
451         Вызывает Loop.GetVertices(VertexPositions)
452         Объявляет — FVector3d PlaneOrigin;
453         Объявляет — FVector3d PlaneNormal;
454         Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
456         Объявляет — FDynamicMeshEditor Editor(Mesh);
457         Вызывает Editor.SetTriangleNormals(Filler.NewTriangles)
464 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("MegaMeshStitchFillHoleChange", "Fill Hole"), ChangeTracker.EndChange())
```

<a id="sym-266443"></a>

## UE::MeshPartition::UStitchTool::BeginMeshFaceEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 467 · function

```
bool UE::MeshPartition::UStitchTool::BeginMeshFaceEditChange()
```

AST · строки 467–492

```
469 Вызывает ActiveTriangleSelection.Reset()
472 Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
473 Вызывает Topology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
474 Если (ActiveSelection.SelectedGroupIDs.Num() == 0 || ActiveTriangleSelection.Num() == 0)
476   Возвращает false
479 Объявляет — const FDynamicMesh3* Mesh = CurrentMesh.Get();
480 Записывает в ActiveSelectionBounds значение FAxisAlignedBox3d::Empty()
481 Перебор — for (int TID : ActiveTriangleSelection)
483   Вызывает ActiveSelectionBounds.Contain(Mesh->GetTriBounds(TID))
487 Записывает в ActiveSelectionFrameLocal значение Topology->GetSelectionFrame(ActiveSelection)
488 Записывает в ActiveSelectionFrameWorld значение ActiveSelectionFrameLocal
489 Вызывает ActiveSelectionFrameWorld.Transform(WorldTransform)
491 Возвращает true
```

<a id="sym-266444"></a>

## UE::MeshPartition::UStitchTool::BeginMeshEdgeEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 494 · function

```
bool UE::MeshPartition::UStitchTool::BeginMeshEdgeEditChange()
```

AST · строки 494–516

```
496 Вызывает ActiveEdgeSelection.Reset()
498 Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
499 Объявляет — const int NumEdges = ActiveSelection.SelectedEdgeIDs.Num();
500 Если (NumEdges == 0)
502   Возвращает false
504 Вызывает ActiveEdgeSelection.Reserve(NumEdges)
505 Перебор — for (const int32 EdgeID : ActiveSelection.SelectedEdgeIDs)
507   Если (Topology->IsBoundaryEdge(EdgeID))
509     Объявляет — FSelectedEdge& Edge = ActiveEdgeSelection.Emplace_GetRef();
510     Записывает в Edge.EdgeTopoID значение EdgeID
511     Записывает в Edge.EdgeIDs значение Topology->GetGroupEdgeEdges(EdgeID)
515 Возвращает ActiveEdgeSelection.Num() > 0
```

<a id="sym-266445"></a>

## UE::MeshPartition::UStitchTool::EmitCurrentMeshChangeAndUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 518 · function

```
void UE::MeshPartition::UStitchTool::EmitCurrentMeshChangeAndUpdate(const FText & InTransactionLabel,TUniquePtr<FDynamicMeshChange> InMeshChange)
```

AST · строки 518–541

```
520 Вызывает GetToolManager()->BeginUndoTransaction(InTransactionLabel)
522 Если (!SelectionMechanic->GetActiveSelection().IsEmpty())
524   Вызывает SelectionMechanic->BeginChange()
525   Вызывает SelectionMechanic->ClearSelection()
526   Вызывает GetToolManager()->EmitObjectChange(SelectionMechanic, SelectionMechanic->EndChange(), LOCTEXT("ClearSelection", "Clear Selection"))
529 Объявляет — TUniquePtr<MeshPartition::FStitchToolMeshChange> ChangeToEmit = MakeUnique<MeshPartition::FStitchToolMeshChange>(MoveTemp(InMeshChange));
531 Вызывает Topology->RebuildTopology()
532 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ChangeToEmit), InTransactionLabel)
537 Вызывает UpdateFromCurrentMesh(false)
538 Вызывает SelectionMechanic->NotifyMeshChanged(true)
540 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-266446"></a>

## UE::MeshPartition::UStitchTool::UpdateFromCurrentMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 543 · function

```
void UE::MeshPartition::UStitchTool::UpdateFromCurrentMesh(bool bInUpdateTopology)
```

AST · строки 543–553

```
545 Вызывает Preview->PreviewMesh->UpdatePreview(CurrentMesh.Get(), UPreviewMesh::ERenderUpdateMode::FullUpdate)
546 Записывает в bSpatialDirty значение true
547 Вызывает SelectionMechanic->NotifyMeshChanged(bInUpdateTopology)
549 Если (bInUpdateTopology)
551   Вызывает Topology->RebuildTopology()
```

<a id="sym-266447"></a>

## UE::MeshPartition::UStitchTool::SetTargetToStitch

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionStitchTool.cpp, строка 555 · function

```
void UE::MeshPartition::UStitchTool::SetTargetToStitch(UToolTarget * InTargetToStitch)
```

AST · строки 555–559

```
557 Вызывает check(InTargetToStitch != nullptr)
558 Записывает в TargetToStitch значение InTargetToStitch
```

<a id="sym-266448"></a>

## UE::MeshPartition::AToolPreviewMesh::AToolPreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.cpp, строка 16 · function

```
UE::MeshPartition::AToolPreviewMesh::AToolPreviewMesh()
```

AST · строки 16–25

```
18 Записывает в bListedInSceneOutliner значение false
20 Записывает в PreviewMeshComponent значение CreateDefaultSubobject<MeshPartition::UPreviewMeshComponent>(TEXT("PreviewMeshComponent"))
21 Записывает в RootComponent значение PreviewMeshComponent
23 Вызывает PreviewMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
24 Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
```

<a id="sym-266449"></a>

## UE::MeshPartition::AToolPreviewMesh::SetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.cpp, строка 27 · function

```
void UE::MeshPartition::AToolPreviewMesh::SetMesh(TSharedRef<const MeshPartition::FMeshData> MeshData)
```

Передаёт управление PreviewMeshComponent->SetMeshData с аргументами MeshData. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает PreviewMeshComponent->SetMeshData(MeshData)
```

<a id="sym-266450"></a>

## UE::MeshPartition::AToolPreviewMesh::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.cpp, строка 32 · function

```
void UE::MeshPartition::AToolPreviewMesh::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 32–36

```
34 Записывает в MID значение MeshPartition::EditorUtils::GetOrCreateMaterialInstance(MID, InMaterial, this, TEXT("ModifierToolTargetMID"), RF_Transient)
35 Вызывает PreviewMeshComponent->SetMaterial(0, MID)
```

<a id="sym-266451"></a>

## UE::MeshPartition::AToolPreviewMesh::SetChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.cpp, строка 38 · function

```
void UE::MeshPartition::AToolPreviewMesh::SetChannelData(const MeshPartition::FSectionChannels & InChannelData)
```

AST · строки 38–47

```
40 Записывает в ChannelTable значение InChannelData.Table
41 Записывает в ChannelTexture значение InChannelData.Texture.Get()
42 Записывает в ChannelTexcoordDesc значение InChannelData.TexcoordMetrics
44 Вызывает MID->SetTextureParameterValue(UE::MeshPartition::ChannelTextureParameterName, ChannelTexture)
46 Вызывает FChannelPacking::SetCustomPrimitiveData(PreviewMeshComponent, ChannelTable, ChannelTexcoordDesc)
```

<a id="sym-266452"></a>

## UE::MeshPartition::AToolPreviewMesh::AToolPreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.h, строка 28 · prototype

```
UE::MeshPartition::AToolPreviewMesh::AToolPreviewMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266448)

<a id="sym-266453"></a>

## UE::MeshPartition::AToolPreviewMesh::SetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.h, строка 30 · prototype

```
UE_API void UE::MeshPartition::AToolPreviewMesh::SetMesh(TSharedRef<const MeshPartition::FMeshData> InMeshData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266449)

<a id="sym-266454"></a>

## UE::MeshPartition::AToolPreviewMesh::SetChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::AToolPreviewMesh::SetChannelData(const MeshPartition::FSectionChannels & InChannelData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266451)

<a id="sym-266455"></a>

## UE::MeshPartition::AToolPreviewMesh::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolPreviewActor.h, строка 32 · prototype

```
UE_API void UE::MeshPartition::AToolPreviewMesh::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0267.md#sym-266450)

<a id="sym-266456"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 31 · function

```
void UE::MeshPartition::UMeshPartitionToolTarget::Initialize(UMeshPartitionEditorComponent * InEditorComponent)
```

AST · строки 31–48

```
33 Вызывает InitializeComponent(InEditorComponent)
35 Вызывает InEditorComponent->ForAllCurrentModifiers([this](MeshPartition::UModifierComponent* InModifier) { if (InModifier && InModifier->IsBase()) { if (UMeshProviderModifier* MeshProvider = Cast<UMeshProviderModifier>(InModifier)) { MeshModifiers.Add(MeshProvider); } } return true; // continue iterating })
47 Записывает в bIsMeshModifiersInitialized значение true
```

<a id="sym-266457"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::Initialize::__anonb9cc6e1f0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 36 · function

```
UE::MeshPartition::UMeshPartitionToolTarget::Initialize::__anonb9cc6e1f0202(MeshPartition::UModifierComponent* InModifier)
```

Лямбда AST · строки 36–45

```
35 Захват лямбды — [this]
37 Если (InModifier && InModifier->IsBase())
39   Если (UMeshProviderModifier* MeshProvider = Cast<UMeshProviderModifier>(InModifier))
41     Вызывает MeshModifiers.Add(MeshProvider)
44 Возвращает true
```

<a id="sym-266458"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetWorldTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 50 · function

```
FTransform UE::MeshPartition::UMeshPartitionToolTarget::GetWorldTransform() const
```

AST · строки 50–65

```
52 Если (!Component.IsValid())
54   Возвращает FTransform::Identity
57 Если (const AActor* Owner = Component->GetOwner())
59   Возвращает Owner->GetActorTransform()
61 Иначе
63   Возвращает Component->GetComponentToWorld()
```

<a id="sym-266459"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 67 · function

```
FDynamicMesh3 UE::MeshPartition::UMeshPartitionToolTarget::GetDynamicMesh()
```

Возвращает результат BuildMergedMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает BuildMergedMesh()
```

<a id="sym-266460"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 72 · function

```
void UE::MeshPartition::UMeshPartitionToolTarget::CommitDynamicMesh(const FDynamicMesh3 & InCombinedMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

Передаёт управление SplitMeshesToSections с аргументами InCombinedMesh. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает SplitMeshesToSections(InCombinedMesh)
```

<a id="sym-266461"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 77 · function

```
int32 UE::MeshPartition::UMeshPartitionToolTarget::GetNumMaterials() const
```

AST · строки 77–81

```
80 Возвращает 0
```

<a id="sym-266462"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 83 · function

```
UMaterialInterface * UE::MeshPartition::UMeshPartitionToolTarget::GetMaterial(int32 InMaterialIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–87

```
86 Возвращает nullptr
```

<a id="sym-266463"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 89 · function

```
void UE::MeshPartition::UMeshPartitionToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-266464"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 94 · function

```
bool UE::MeshPartition::UMeshPartitionToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–98

```
97 Возвращает true
```

<a id="sym-266465"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 100 · function

```
UBodySetup * UE::MeshPartition::UMeshPartitionToolTarget::GetBodySetup() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–104

```
103 Возвращает nullptr
```

<a id="sym-266466"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetComplexCollisionProvider

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 106 · function

```
IInterface_CollisionDataProvider * UE::MeshPartition::UMeshPartitionToolTarget::GetComplexCollisionProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 106–110

```
109 Возвращает nullptr
```

<a id="sym-266467"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 112 · function

```
void UE::MeshPartition::UMeshPartitionToolTarget::SetOwnerVisibility(bool bInVisible) const
```

AST · строки 112–122

```
114 Вызывает check(bIsMeshModifiersInitialized)
115 Перебор — for (MeshPartition::UModifierComponent* Modifier : MeshModifiers)
117   Если (MeshPartition::APreviewSection* PreviewSection = Modifier->GetPreviewSection())
119     Вызывает PreviewSection->SetIsTemporarilyHiddenInEditor(!bInVisible)
```

<a id="sym-266468"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::BuildMergedMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 124 · function

```
FDynamicMesh3 UE::MeshPartition::UMeshPartitionToolTarget::BuildMergedMesh()
```

AST · строки 124–172

```
126 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UMeshPartitionToolTarget::BuildMergedMesh)
128 Объявляет — FDynamicMesh3 AccumulatedMesh;
130 Объявляет — TDynamicMeshScalarTriangleAttribute<int32>* SectionIDOverlay = new TDynamicMeshScalarTriangleAttribute<int32>(&AccumulatedMesh);
131 Вызывает AccumulatedMesh.EnableAttributes()
132 Вызывает AccumulatedMesh.Attributes()->AttachAttribute(SectionIDOverlayAttributeName, SectionIDOverlay)
133 Вызывает SectionIDOverlay->Initialize(INDEX_NONE)
136 Объявляет — const FTransform3d TargetToWorld = GetWorldTransform();
138 Вызывает check(bIsMeshModifiersInitialized)
140 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshModifiers.Num(); ++SectionIndex)
142   Объявляет — const FDynamicMesh3* ModifierMesh = MeshModifiers[SectionIndex]->GetMesh();
144   Если (ModifierMesh == nullptr)
146     Переходит к следующей итерации — continue;
149   Объявляет — FDynamicMesh3 SectionMesh(*ModifierMesh);
150   Объявляет — TDynamicMeshScalarTriangleAttribute<int32>* SectionIDOverlay = new TDynamicMeshScalarTriangleAttribute<int32>(&SectionMesh);
151   Вызывает SectionMesh.Attributes()->AttachAttribute(SectionIDOverlayAttributeName, SectionIDOverlay)
152   Вызывает SectionIDOverlay->Initialize(SectionIndex)
154   Объявляет — const FTransform3d SectionToWorld = MeshModifiers[SectionIndex]->GetComponentTransform();
155   Вызывает MeshTransforms::ApplyTransform(SectionMesh, SectionToWorld, true)
157   Вызывает MeshTransforms::ApplyTransformInverse(SectionMesh, TargetToWorld, true)
159   Вызывает AccumulatedMesh.AppendWithOffsets(SectionMesh)
162 Объявляет — FMergeCoincidentMeshEdges Merger(&AccumulatedMesh);
163 Записывает в Merger.MergeVertexTolerance значение 0.0001
164 Записывает в Merger.MergeSearchTolerance значение 2 * Merger.MergeVertexTolerance
165 Записывает в Merger.OnlyUniquePairs значение false
166 Записывает в Merger.bWeldAttrsOnMergedEdges значение true
169 Вызывает ensure(Merger.Apply())
171 Возвращает AccumulatedMesh
```

<a id="sym-266469"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 174 · function

```
void UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections(const FDynamicMesh3 & InCombinedMesh)
```

AST · строки 174–267

```
176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections)
178 Объявляет — const TDynamicMeshScalarTriangleAttribute<int32>* SectionIDs = (InCombinedMesh.Attributes()) ? static_cast<const TDynamicMeshScalarTriangleAttribute<int32>*>(InCombinedMesh.Attributes()->GetAttachedAttribute(SectionIDOverlayAttributeName)) : nullptr;
182 Вызывает check(Component.IsValid())
183 Вызывает check(bIsMeshModifiersInitialized)
185 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
186 Объявляет — TArray<int32> SplitIdxToSectionIdx, SectionIdxToSplitIdx;
187 Объявляет — constexpr int32 bDeleteID = INDEX_NONE;
188 Объявляет — constexpr bool bSplitSingleMesh = true;
190 Объявляет — TArray<int32> FallbackSectionIDs;
191 Если (!SectionIDs)
194   Объявляет — const FTransform3d TargetToWorld = GetWorldTransform();
195   Объявляет — TArray<FAxisAlignedBox3d> SectionBounds;
196   Вызывает SectionBounds.Init(FAxisAlignedBox3d::Empty(), MeshModifiers.Num())
197   Вызывает ParallelFor(MeshModifiers.Num(), [&](int32 SectionIndex) { if (!MeshModifiers[SectionIndex] || !MeshModifiers[SectionIndex]->GetMesh()) { return; } const FDynamicMesh3* ModifierMesh = MeshModifiers[SectionIndex]->GetMesh(); const FTransform3d SectionToWorld = MeshModifiers[SectionIndex]->GetComponentTransform(); // Match BuildMergedMesh's vertex transform for (int32 VID : ModifierMesh->VertexIndicesItr()) { SectionBounds[SectionIndex].Contain(TargetToWorld.InverseTransformPosition(SectionToWorld.TransformPosition(ModifierMesh->GetVertex(VID)))); } })
212   Записывает в FallbackSectionIDs значение AssignMeshTrisToClosestBounds(InCombinedMesh, SectionBounds)
215 Объявляет — const bool bWasSplit = FDynamicMeshEditor::SplitMesh(&InCombinedMesh, SplitMeshes, bSplitSingleMesh, [SectionIDs, &FallbackSectionIDs](int TID) -> int32 { return SectionIDs ? SectionIDs->GetValue(TID) : FallbackSectionIDs[TID]; }, bDeleteID, &SplitIdxToSectionIdx);
221 Вызывает check(bWasSplit)
223 Вызывает SectionIdxToSplitIdx.Init(INDEX_NONE, MeshModifiers.Num())
224 Цикл — for (int32 SplitIdx = 0; SplitIdx < SplitIdxToSectionIdx.Num(); ++SplitIdx)
226   Объявляет — int32 SectionIdx = SplitIdxToSectionIdx[SplitIdx];
227   Если (ensure(SectionIdxToSplitIdx.IsValidIndex(SectionIdx)))
229     Записывает в SectionIdxToSplitIdx[SectionIdx] значение SplitIdx
234 Объявляет — TArray<FBox> AccumulatedBounds;
235 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshModifiers.Num(); ++SectionIndex)
237   Объявляет — int32 SplitIdx = SectionIdxToSplitIdx[SectionIndex];
238   Если (SplitIdx == INDEX_NONE)
241     Вызывает UE::ToolTarget::SafeDeleteActor(MeshModifiers[SectionIndex]->GetOwner())
242     Записывает в MeshModifiers[SectionIndex] значение nullptr
243     Переходит к следующей итерации — continue;
245   Иначе
247     Объявляет — FDynamicMesh3& SectionMesh = *SplitMeshes[SplitIdx];
250     Объявляет — const FTransform3d TargetToWorld = GetWorldTransform();
251     Объявляет — const FTransform3d SectionToWorld = MeshModifiers[SectionIndex]->GetComponentTransform();
252     Вызывает MeshTransforms::ApplyTransform(SectionMesh, TargetToWorld, true)
254     Вызывает MeshTransforms::ApplyTransformInverse(SectionMesh, SectionToWorld, true)
255     Вызывает MeshModifiers[SectionIndex]->SetIgnoreChanged(true)
256     Вызывает MeshModifiers[SectionIndex]->SetMesh(MoveTemp(SectionMesh), /*bEmitChange*/ true)
257     Вызывает MeshModifiers[SectionIndex]->SetIgnoreChanged(false)
260   Вызывает AccumulatedBounds.Append(MeshModifiers[SectionIndex]->ComputeBounds())
264 Вызывает check(Component.IsValid())
265 Объявляет — UMeshPartitionEditorComponent* MegaMeshEditorComponent = CastChecked<UMeshPartitionEditorComponent>(Component.Get());
266 Вызывает MegaMeshEditorComponent->OnBoundsChanged(AccumulatedBounds, UE::MeshPartition::EChangeType::StateChange)
```

<a id="sym-266470"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections::__anonb9cc6e1f0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 198 · function

```
UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections::__anonb9cc6e1f0302(int32 SectionIndex)
```

Лямбда AST · строки 198–210

```
197 Захват лямбды — [&]
199 Если (!MeshModifiers[SectionIndex] || !MeshModifiers[SectionIndex]->GetMesh())
201   Завершает вызов без значения
203 Объявляет — const FDynamicMesh3* ModifierMesh = MeshModifiers[SectionIndex]->GetMesh();
204 Объявляет — const FTransform3d SectionToWorld = MeshModifiers[SectionIndex]->GetComponentTransform();
206 Перебор — for (int32 VID : ModifierMesh->VertexIndicesItr())
208   Вызывает SectionBounds[SectionIndex].Contain(TargetToWorld.InverseTransformPosition(SectionToWorld.TransformPosition(ModifierMesh->GetVertex(VID))))
```

<a id="sym-266471"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections::__anonb9cc6e1f0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 217 · function

```
int32 UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections::__anonb9cc6e1f0402(int TID)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [SectionIDs, &FallbackSectionIDs]
218 Возвращает SectionIDs ? SectionIDs->GetValue(TID) : FallbackSectionIDs[TID]
```

<a id="sym-266472"></a>

## UE::MeshPartition::UMeshPartitionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 271 · function

```
bool UE::MeshPartition::UMeshPartitionToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

AST · строки 271–279

```
273 Объявляет — const UMeshPartitionComponent* Component = Cast<UMeshPartitionComponent>(InSourceObject);
274 Возвращает Component && IsValidChecked(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && InRequirements.AreSatisfiedBy(MeshPartition::UMeshPartitionToolTarget::StaticClass())
```

<a id="sym-266473"></a>

## UE::MeshPartition::UMeshPartitionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTarget.cpp, строка 281 · function

```
UToolTarget * UE::MeshPartition::UMeshPartitionToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

AST · строки 281–288

```
283 Объявляет — MeshPartition::UMeshPartitionToolTarget* Target = NewObject<MeshPartition::UMeshPartitionToolTarget>();
284 Вызывает Target->Initialize(Cast<UMeshPartitionEditorComponent>(InSourceObject))
285 Вызывает checkSlow(Target->IsValid() && InRequirements.AreSatisfiedBy(Target))
287 Возвращает Target
```

<a id="sym-266474"></a>

## UE::MeshPartition::AssignMeshTrisToClosestBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTargetUtils.cpp, строка 10 · function

```
TArray<int32> UE::MeshPartition::AssignMeshTrisToClosestBounds(const UE::Geometry::FDynamicMesh3 & Mesh,const TArray<UE::Geometry::FAxisAlignedBox3d> & Bounds,int32 DefaultAssignment)
```

AST · строки 10–47

```
15 Объявляет — using namespace UE::Geometry;
17 Объявляет — TArray<int32> SectionIDs;
18 Вызывает SectionIDs.SetNumUninitialized(Mesh.MaxTriangleID())
20 Вызывает ParallelFor(Mesh.MaxTriangleID(), [&](int32 TID) { if (!Mesh.IsTriangle(TID)) { SectionIDs[TID] = INDEX_NONE; return; } const FVector3d Centroid = Mesh.GetTriCentroid(TID); int32 BestSection = DefaultAssignment; double BestDistSq = TNumericLimits<double>::Max(); for (int32 SectionIndex = 0; SectionIndex < Bounds.Num(); ++SectionIndex) { if (!Bounds[SectionIndex].IsEmpty()) { const double DistSq = Bounds[SectionIndex].DistanceSquared(Centroid); if (DistSq < BestDistSq) { BestDistSq = DistSq; BestSection = SectionIndex; } } } SectionIDs[TID] = BestSection; })
46 Возвращает SectionIDs
```

<a id="sym-266475"></a>

## UE::MeshPartition::AssignMeshTrisToClosestBounds::__anonec7517300102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTargetUtils.cpp, строка 21 · function

```
UE::MeshPartition::AssignMeshTrisToClosestBounds::__anonec7517300102(int32 TID)
```

Лямбда AST · строки 21–44

```
20 Захват лямбды — [&]
22 Если (!Mesh.IsTriangle(TID))
24   Записывает в SectionIDs[TID] значение INDEX_NONE
25   Завершает вызов без значения
27 Объявляет — const FVector3d Centroid = Mesh.GetTriCentroid(TID);
29 Объявляет — int32 BestSection = DefaultAssignment;
30 Объявляет — double BestDistSq = TNumericLimits<double>::Max();
31 Цикл — for (int32 SectionIndex = 0; SectionIndex < Bounds.Num(); ++SectionIndex)
33   Если (!Bounds[SectionIndex].IsEmpty())
35     Объявляет — const double DistSq = Bounds[SectionIndex].DistanceSquared(Centroid);
36     Если (DistSq < BestDistSq)
38       Записывает в BestDistSq значение DistSq
39       Записывает в BestSection значение SectionIndex
43 Записывает в SectionIDs[TID] значение BestSection
```

<a id="sym-266476"></a>

## UE::MeshPartition::AssignMeshTrisToClosestBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/MeshPartitionToolTargetUtils.h, строка 17 · prototype

```
TArray<int32> UE::MeshPartition::AssignMeshTrisToClosestBounds(const UE::Geometry::FDynamicMesh3 & Mesh,const TArray<UE::Geometry::FAxisAlignedBox3d> & Bounds,int32 DefaultAssignment=0)
```

[Разбор связанной реализации](symbols-0267.md#sym-266474)

Комментарий исходника

```
Helper method used to split triangles out to sections, via bounding boxes

@param DefaultAssignment If no bounds are valid, all triangles will be assigned this value.
@return Array mapping triangle IDs to the index of the triangle centroid's closest Bounds
```

<a id="sym-266477"></a>

## HeightBrushesLocals::EvaluateFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 13 · function

```
double HeightBrushesLocals::EvaluateFalloff(const FMeshSculptFallofFunc & FalloffWrapper,const FSculptBrushStamp & Stamp,const FVector3d & OrigPos)
```

AST · строки 13–20

```
18 Объявляет — FVector PositionForFalloff = Stamp.LocalFrame.ToPlane(OrigPos, 2);
19 Возвращает FalloffWrapper.Evaluate(Stamp, PositionForFalloff)
```

<a id="sym-266478"></a>

## HeightBrushesLocals::ApplySlopeErodeStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 22 · function

```
void HeightBrushesLocals::ApplySlopeErodeStamp(int Iters,double SlopeThresholdDeg,double ErodeStrength,double SmoothingBlend,TFunctionRef<FVector3d (const FVector3d & OrigPos)> GetMoveDirection,const FMeshSculptFallofFunc & FalloffWrapper,const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 22–110

```
33 Объявляет — TMap<int32, int32> VIDToIdx;
34 Если (Iters > 0)
38   Вызывает VIDToIdx.Reserve(Vertices.Num())
39   Цикл — for (int32 Idx = 0; Idx < Vertices.Num(); ++Idx)
41     Вызывает VIDToIdx.Add(Vertices[Idx], Idx)
45 Объявляет — double UsePower = Stamp.Power;
46 Объявляет — double TargetSlopeRad = FMath::DegreesToRadians(SlopeThresholdDeg);
47 Объявляет — double TargetSlopeTan = FMath::Tan(TargetSlopeRad);
49 Объявляет — double DownBias = FMath::Clamp(ErodeStrength, -1., 1.) * .5 + .5;
50 Объявляет — double UpBias = 1. - DownBias;
52 Цикл — for (int32 Iter = 0; Iter < Iters; ++Iter)
54   Вызывает ParallelFor(Vertices.Num(), [&](int32 VerticesIdx) { int32 VID = Vertices[VerticesIdx]; FVector3d OrigPos = Iter > 0 ? NewPositionsOut[VerticesIdx] : Mesh->GetVertex(VID); FVector3d UpDir = GetMoveDirection(OrigPos); double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos); if (Falloff < FMathd::ZeroTolerance) { NewPositionsOut[VerticesIdx] = OrigPos; return; } double SlopeThresh = TargetSlopeTan / Falloff; // TODO: Smoothing brush optionally uses cotan weights; should we have more triangulation-adaptive weight option here as well? double UniformEdgeWt = 1.0 / (double)Mesh->GetVtxEdgeCount(VID); double ErodeOffset = 0; double SmoothOffset = 0; Mesh->EnumerateVertexVertices(VID, [&](int32 NbrVID) { FVector3d NbrPos; if (Iter > 0) { if (int32* Idx = VIDToIdx.Find(NbrVID)) { NbrPos = NewPositionsOut[*Idx]; } else { NbrPos = Mesh->GetVertex(NbrVID); } } else { NbrPos = Mesh->GetVertex(NbrVID); } FVector3d EdgeVec = NbrPos - OrigPos; double Rise = EdgeVec.Dot(UpDir); SmoothOffset += Rise * UniformEdgeWt; FVector3d RunVec = EdgeVec - Rise * UpDir; double Run = FMath::Max(FMathd::ZeroTolerance, RunVec.Length()); if (FMath::Abs(Rise) > Run * SlopeThresh) // "edge slope" is too high, w/ thresh modulated by falloff { double TargetRise = FMath::CopySign(Run * SlopeThresh, Rise); double DirBias = Rise <= 0 ? DownBias : UpBias; double UnweightedShift = (Rise - TargetRise) * DirBias; ErodeOffset += UnweightedShift * UniformEdgeWt; } }); ErodeOffset = FMath::Lerp(ErodeOffset, SmoothOffset, SmoothingBlend); // Blend in smoothing double OffsetBlend = FMath::Min(Falloff * UsePower, 1.0); FVector3d NewPos = OrigPos + UpDir * ErodeOffset * OffsetBlend; NewPositionsOut[VerticesIdx] = NewPos; // Note: If we add a noise term, for ref, the landscape erode brush only applies noise after the final iteration, not inside the iteration loop })
```

<a id="sym-266479"></a>

## HeightBrushesLocals::ApplySlopeErodeStamp::__anon3eecbad00102

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 55 · function

```
HeightBrushesLocals::ApplySlopeErodeStamp::__anon3eecbad00102(int32 VerticesIdx)
```

Лямбда AST · строки 55–108

```
54 Захват лямбды — [&]
56 Объявляет — int32 VID = Vertices[VerticesIdx];
58 Объявляет — FVector3d OrigPos = Iter > 0 ? NewPositionsOut[VerticesIdx] : Mesh->GetVertex(VID);
59 Объявляет — FVector3d UpDir = GetMoveDirection(OrigPos);
60 Объявляет — double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos);
61 Если (Falloff < FMathd::ZeroTolerance)
63   Записывает в NewPositionsOut[VerticesIdx] значение OrigPos
64   Завершает вызов без значения
66 Объявляет — double SlopeThresh = TargetSlopeTan / Falloff;
68 Объявляет — double UniformEdgeWt = 1.0 / (double)Mesh->GetVtxEdgeCount(VID);
69 Объявляет — double ErodeOffset = 0;
70 Объявляет — double SmoothOffset = 0;
71 Вызывает Mesh->EnumerateVertexVertices(VID, [&](int32 NbrVID) { FVector3d NbrPos; if (Iter > 0) { if (int32* Idx = VIDToIdx.Find(NbrVID)) { NbrPos = NewPositionsOut[*Idx]; } else { NbrPos = Mesh->GetVertex(NbrVID); } } else { NbrPos = Mesh->GetVertex(NbrVID); } FVector3d EdgeVec = NbrPos - OrigPos; double Rise = EdgeVec.Dot(UpDir); SmoothOffset += Rise * UniformEdgeWt; FVector3d RunVec = EdgeVec - Rise * UpDir; double Run = FMath::Max(FMathd::ZeroTolerance, RunVec.Length()); if (FMath::Abs(Rise) > Run * SlopeThresh) // "edge slope" is too high, w/ thresh modulated by falloff { double TargetRise = FMath::CopySign(Run * SlopeThresh, Rise); double DirBias = Rise <= 0 ? DownBias : UpBias; double UnweightedShift = (Rise - TargetRise) * DirBias; ErodeOffset += UnweightedShift * UniformEdgeWt; } })
102 Записывает в ErodeOffset значение FMath::Lerp(ErodeOffset, SmoothOffset, SmoothingBlend)
103 Объявляет — double OffsetBlend = FMath::Min(Falloff * UsePower, 1.0);
104 Объявляет — FVector3d NewPos = OrigPos + UpDir * ErodeOffset * OffsetBlend;
105 Записывает в NewPositionsOut[VerticesIdx] значение NewPos
```

<a id="sym-266480"></a>

## HeightBrushesLocals::ApplySlopeErodeStamp::__anon3eecbad00102::__anon3eecbad00202

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 72 · function

```
HeightBrushesLocals::ApplySlopeErodeStamp::__anon3eecbad00102::__anon3eecbad00202(int32 NbrVID)
```

Лямбда AST · строки 72–101

```
71 Захват лямбды — [&]
73 Объявляет — FVector3d NbrPos;
74 Если (Iter > 0)
76   Если (int32* Idx = VIDToIdx.Find(NbrVID))
78     Записывает в NbrPos значение NewPositionsOut[*Idx]
80   Иначе
82     Записывает в NbrPos значение Mesh->GetVertex(NbrVID)
85 Иначе
87   Записывает в NbrPos значение Mesh->GetVertex(NbrVID)
89 Объявляет — FVector3d EdgeVec = NbrPos - OrigPos;
90 Объявляет — double Rise = EdgeVec.Dot(UpDir);
91 Обновляет SmoothOffset операцией += с Rise * UniformEdgeWt
92 Объявляет — FVector3d RunVec = EdgeVec - Rise * UpDir;
93 Объявляет — double Run = FMath::Max(FMathd::ZeroTolerance, RunVec.Length());
94 Если (FMath::Abs(Rise) > Run * SlopeThresh)
96   Объявляет — double TargetRise = FMath::CopySign(Run * SlopeThresh, Rise);
97   Объявляет — double DirBias = Rise <= 0 ? DownBias : UpBias;
98   Объявляет — double UnweightedShift = (Rise - TargetRise) * DirBias;
99   Обновляет ErodeOffset операцией += с UnweightedShift * UniformEdgeWt
```

<a id="sym-266481"></a>

## HeightBrushesLocals::ApplySculptStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 112 · function

```
void HeightBrushesLocals::ApplySculptStamp(TFunctionRef<FVector3d (const FVector3d & OrigPos)> GetMoveDirection,double BrushSpeedTuning,const FMeshSculptFallofFunc & FalloffWrapper,const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 112–135

```
119 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
120 Объявляет — FVector3d MoveDirection = Stamp.LocalFrame.Z();
122 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
124 Вызывает ParallelFor(Vertices.Num(), [Mesh, &Vertices, bHaveAlpha, &Stamp, UsePower, &NewPositionsOut, &FalloffWrapper, &GetMoveDirection](int32 k) { FVector3d OrigPos = Mesh->GetVertex(Vertices[k]); double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos) * Alpha; FVector3d MoveVector = GetMoveDirection(OrigPos) * UsePower; FVector3d NewPos = OrigPos + Falloff * MoveVector; NewPositionsOut[k] = NewPos; })
```

<a id="sym-266482"></a>

## HeightBrushesLocals::ApplySculptStamp::__anon3eecbad00302

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 125 · function

```
HeightBrushesLocals::ApplySculptStamp::__anon3eecbad00302(int32 k)
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [Mesh, &Vertices, bHaveAlpha, &Stamp, UsePower, &NewPositionsOut, &FalloffWrapper, &GetMoveDirection]
126 Объявляет — FVector3d OrigPos = Mesh->GetVertex(Vertices[k]);
128 Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
129 Объявляет — double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos) * Alpha;
131 Объявляет — FVector3d MoveVector = GetMoveDirection(OrigPos) * UsePower;
132 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVector;
133 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-266483"></a>

## HeightBrushesLocals::ApplySmoothStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 137 · function

```
void HeightBrushesLocals::ApplySmoothStamp(TFunctionRef<FVector3d (const FVector3d & OrigPos)> GetMoveDirection,bool bUseCotanCentroid,double BrushSpeedTuning,int32 NumIters,const FMeshSculptFallofFunc & FalloffWrapper,const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 137–162

```
146 Вызывает FSmoothBrushOp::ApplyIterativeStamp(Mesh, Vertices, NewPositionsOut, NumIters, [&](int32 Iter, FVector3d OrigPos, int32 VID, TFunctionRef<FVector3d(int32)> GetVertexFn)->FVector3d { double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos); FVector3d SmoothedPos = OrigPos; if (bUseCotanCentroid) { SmoothedPos = UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VID, GetVertexFn, 10.0); } else { SmoothedPos = UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VID, GetVertexFn); } FVector3d TargetLocation = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power); return OrigPos + (TargetLocation - OrigPos).ProjectOnToNormal(GetMoveDirection(OrigPos)); })
```

<a id="sym-266484"></a>

## HeightBrushesLocals::ApplySmoothStamp::__anon3eecbad00402

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 148 · function

```
FVector3d HeightBrushesLocals::ApplySmoothStamp::__anon3eecbad00402(int32 Iter, FVector3d OrigPos, int32 VID, TFunctionRef<FVector3d(int32)> GetVertexFn)
```

Лямбда AST · строки 148–161

```
147 Захват лямбды — [&]
149 Объявляет — double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos);
150 Объявляет — FVector3d SmoothedPos = OrigPos;
151 Если (bUseCotanCentroid)
153   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VID, GetVertexFn, 10.0)
155 Иначе
157   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VID, GetVertexFn)
159 Объявляет — FVector3d TargetLocation = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power);
160 Возвращает OrigPos + (TargetLocation - OrigPos).ProjectOnToNormal(GetMoveDirection(OrigPos))
```

<a id="sym-266485"></a>

## HeightBrushesLocals::ApplyFlattenStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 164 · function

```
void HeightBrushesLocals::ApplyFlattenStamp(TFunctionRef<FVector3d (const FVector3d & OrigPos)> GetDestinationPosition,TFunctionRef<FVector3d (const FVector3d & OrigPos)> GetMoveDirection,EPlaneBrushSideMode WhichSide,double BrushSpeedTuning,const FMeshSculptFallofFunc & FalloffWrapper,const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 164–226

```
175 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
176 Объявляет — double PlaneSign = PlaneSigns[(int32)WhichSide];
178 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
179 Объявляет — double UsePower = Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
181 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { FVector3d OrigPos = Mesh->GetVertex(Vertices[k]); FVector3d DestPos = GetDestinationPosition(OrigPos); // We'll end up normalizing this and multiplying by UsePower later, if needed
			FVector3d MoveVector = DestPos - OrigPos;

			double PlaneDot = MoveVector.Dot(GetMoveDirection(OrigPos));
			if (PlaneDot * PlaneSign < 0)
			{
				// We would be moving in the wrong direction, so keep original position.
				NewPositionsOut[k] = OrigPos;
				return;
			}


			double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos);
			// We Lerp DestPos with falloff, in addition to scaling the power by Falloff,
			// so that we get some additional smoothness where the surface approaches the
			// target plane.
			DestPos = UE::Geometry::Lerp(OrigPos, DestPos, Falloff);
			MoveVector = DestPos - OrigPos;
			double CurrentSquaredDistanceToDestination = MoveVector.SquaredLength();

			double DistanceToMoveVertex = UsePower * Falloff;
			
			if (CurrentSquaredDistanceToDestination <= DistanceToMoveVertex * DistanceToMoveVertex)
			{
				// Since we would move further, just move to destination and stop there
				NewPositionsOut[k] = DestPos;
				return;
			}

			// If we got to here, go ahead and move the vertex
			if (!MoveVector.Normalize())
			{
				// Shouldn't really happen but maybe could due to precision issues? // Indicates that we don't really need to move the vertex. Let's go ahead // and use destination position. NewPositionsOut[k] = DestPos; return; } MoveVector *= DistanceToMoveVertex; NewPositionsOut[k] = OrigPos + MoveVector; })
```

<a id="sym-266486"></a>

## HeightBrushesLocals::ApplyFlattenStamp::__anon3eecbad00502

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 182 · function

```
HeightBrushesLocals::ApplyFlattenStamp::__anon3eecbad00502(int32 k)
```

Лямбда AST · строки 182–225

```
181 Захват лямбды — [&]
183 Объявляет — FVector3d OrigPos = Mesh->GetVertex(Vertices[k]);
184 Объявляет — FVector3d DestPos = GetDestinationPosition(OrigPos);
186 Объявляет — FVector3d MoveVector = DestPos - OrigPos;
188 Объявляет — double PlaneDot = MoveVector.Dot(GetMoveDirection(OrigPos));
189 Если (PlaneDot * PlaneSign < 0)
192   Записывает в NewPositionsOut[k] значение OrigPos
193   Завершает вызов без значения
197 Объявляет — double Falloff = EvaluateFalloff(FalloffWrapper, Stamp, OrigPos);
201 Записывает в DestPos значение UE::Geometry::Lerp(OrigPos, DestPos, Falloff)
202 Записывает в MoveVector значение DestPos - OrigPos
203 Объявляет — double CurrentSquaredDistanceToDestination = MoveVector.SquaredLength();
205 Объявляет — double DistanceToMoveVertex = UsePower * Falloff;
207 Если (CurrentSquaredDistanceToDestination <= DistanceToMoveVertex * DistanceToMoveVertex)
210   Записывает в NewPositionsOut[k] значение DestPos
211   Завершает вызов без значения
215 Если (!MoveVector.Normalize())
220   Записывает в NewPositionsOut[k] значение DestPos
221   Завершает вызов без значения
223 Обновляет MoveVector операцией *= с DistanceToMoveVertex
224 Записывает в NewPositionsOut[k] значение OrigPos + MoveVector
```

<a id="sym-266487"></a>

## HeightBrushesLocals::GetSphereMoveVector

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 228 · function

```
FVector3d HeightBrushesLocals::GetSphereMoveVector(const FVector3d & SphereCenter,const FVector3d & OrigPos,const FVector3d & FallbackVector)
```

AST · строки 228–237

```
231 Объявляет — FVector3d MoveVector = OrigPos - SphereCenter;
232 Если (!MoveVector.Normalize())
234   Записывает в MoveVector значение FallbackVector
236 Возвращает MoveVector
```

<a id="sym-266488"></a>

## HeightBrushesLocals::ProjectOntoSphere

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 239 · function

```
FVector3d HeightBrushesLocals::ProjectOntoSphere(const FVector3d & SphereCenter,double SphereRadius,const FVector3d & OrigPos,const FVector3d & FallbackMoveVector)
```

AST · строки 239–244

```
242 Объявляет — FVector3d MoveVector = GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector);
243 Возвращает SphereCenter + SphereRadius * MoveVector
```

<a id="sym-266489"></a>

## UE::Geometry::FHeightBrushOpBase::FHeightBrushOpBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 247 · function

```
UE::Geometry::FHeightBrushOpBase::FHeightBrushOpBase(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

Границы Ctags · строки 247–250

```
249 Пустое тело функции.
```

<a id="sym-266490"></a>

## UE::Geometry::FHeightBrushOpBase::IsSphereBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 252 · function

```
bool UE::Geometry::FHeightBrushOpBase::IsSphereBrush() const
```

Границы Ctags · строки 252–255

```
254 Возвращает HeightSculptProperties.IsValid() && HeightSculptProperties->ReferenceSurface == UE::MeshPartition::EHeightSculptReferenceSurface::Sphere
```

<a id="sym-266491"></a>

## UE::Geometry::FHeightSculptBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 257 · function

```
void UE::Geometry::FHeightSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

Границы Ctags · строки 257–289

```
260 Объявляет — using namespace HeightBrushesLocals;
262 Если (IsSphereBrush())
264   Объявляет — const FVector3d& SphereCenter = SphereFrame.Origin;
265   Объявляет — FVector3d FallbackMoveVector = SphereFrame.Z();
267   Объявляет — static const double BrushSpeedTuning = 2.0;
269   Вызывает ApplySculptStamp( [&SphereCenter, &FallbackMoveVector](const FVector3d& OrigPos) { return GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector); }, BrushSpeedTuning, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
276   Завершает вызов без значения
280 Объявляет — FVector3d MoveDirection = Stamp.LocalFrame.Z();
282 Объявляет — static const double BrushSpeedTuning = 2.0;
284 Вызывает ApplySculptStamp( // Only move along the plane Z [&MoveDirection](const FVector3d& OrigPos) { return MoveDirection; }, BrushSpeedTuning, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
```

<a id="sym-266492"></a>

## UE::Geometry::FHeightSculptBrushOp::ApplyStamp::__anon3eecbad00602

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 271 · function

```
UE::Geometry::FHeightSculptBrushOp::ApplyStamp::__anon3eecbad00602(const FVector3d& OrigPos)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&SphereCenter, &FallbackMoveVector]
272 Возвращает GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector)
```

<a id="sym-266493"></a>

## UE::Geometry::FHeightSculptBrushOp::ApplyStamp::__anon3eecbad00702

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 286 · function

```
UE::Geometry::FHeightSculptBrushOp::ApplyStamp::__anon3eecbad00702(const FVector3d& OrigPos)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&MoveDirection]
286 Возвращает MoveDirection
```

<a id="sym-266494"></a>

## UE::Geometry::FHeightSmoothBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 291 · function

```
void UE::Geometry::FHeightSmoothBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

Границы Ctags · строки 291–325

```
294 Объявляет — using namespace HeightBrushesLocals;
296 Если (IsSphereBrush())
298   Объявляет — const FVector3d& SphereCenter = SphereFrame.Origin;
299   Объявляет — FVector3d FallbackMoveVector = SphereFrame.Z();
301   Объявляет — static const double BrushSpeedTuning = 12.0;
303   Вызывает ApplySmoothStamp( [&SphereCenter, &FallbackMoveVector](const FVector3d& OrigPos) { return GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector); }, GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPreserveUVFlow(), BrushSpeedTuning, GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetIterations(), GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
311   Завершает вызов без значения
315 Объявляет — FVector3d MoveDirection = Stamp.LocalFrame.Z();
317 Объявляет — static const double BrushSpeedTuning = 12.0;
319 Вызывает ApplySmoothStamp( // Only move along the plane Z [&MoveDirection](const FVector3d& OrigPos) { return MoveDirection; }, GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPreserveUVFlow(), BrushSpeedTuning, GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetIterations(), GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
```

<a id="sym-266495"></a>

## UE::Geometry::FHeightSmoothBrushOp::ApplyStamp::__anon3eecbad00802

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 305 · function

```
UE::Geometry::FHeightSmoothBrushOp::ApplyStamp::__anon3eecbad00802(const FVector3d& OrigPos)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [&SphereCenter, &FallbackMoveVector]
306 Возвращает GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector)
```

<a id="sym-266496"></a>

## UE::Geometry::FHeightSmoothBrushOp::ApplyStamp::__anon3eecbad00902

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 321 · function

```
UE::Geometry::FHeightSmoothBrushOp::ApplyStamp::__anon3eecbad00902(const FVector3d& OrigPos)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [&MoveDirection]
321 Возвращает MoveDirection
```

<a id="sym-266497"></a>

## UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 327 · function

```
UClass * UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass(bool bPrimaryBrush)
```

Границы Ctags · строки 327–330

```
329 Возвращает bPrimaryBrush ? UHeightSmoothBrushOpProps::StaticClass() : USecondaryHeightSmoothBrushOpProps::StaticClass()
```

<a id="sym-266498"></a>

## UE::Geometry::FHeightFlattenBrushOp::GetReferencePlaneType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 332 · function

```
FMeshSculptBrushOp::EReferencePlaneType UE::Geometry::FHeightFlattenBrushOp::GetReferencePlaneType() const
```

Границы Ctags · строки 332–342

```
334 Если (const UMeshHeightSculptFlattenBrushOpProps* FlatOpProp = GetPropertySetAs<UMeshHeightSculptFlattenBrushOpProps>())
336   Если (FlatOpProp->bFlattenToTarget)
338     Возвращает EReferencePlaneType::WorkPlane
341 Возвращает FHeightBrushOpBase::GetReferencePlaneType()
```

<a id="sym-266499"></a>

## UE::Geometry::FHeightFlattenBrushOp::BeginStroke

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 344 · function

```
void UE::Geometry::FHeightFlattenBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

Границы Ctags · строки 344–369

```
347 Объявляет — const UMeshHeightSculptFlattenBrushOpProps* FlatOpProp = GetPropertySetAs<UMeshHeightSculptFlattenBrushOpProps>();
349 Если (FlatOpProp && FlatOpProp->bFlattenToTarget)
351   Записывает в StrokePlane значение CurrentOptions.ConstantReferencePlane
352   Записывает в StrokeHeight значение FlatOpProp->SphereRadius
353   Завершает вызов без значения
356 Записывает в StrokePlane значение Stamp.LocalFrame
357 Если (FlatOpProp && FlatOpProp->ZGridSnap > 0)
360   Объявляет — FVector3d WorldZ = Stamp.WorldFrame.GetAxis(2);
361   Объявляет — double ZDist = WorldZ.Dot(Stamp.WorldFrame.Origin);
362   Объявляет — double ZOff = UE::Geometry::SnapToIncrement<double>(ZDist, (double)FlatOpProp->ZGridSnap) - ZDist;
364   Обновляет StrokePlane.Origin операцией += с Stamp.LocalFrame.FromFrameVector(Stamp.WorldFrame.ToFrameVector(WorldZ * ZOff))
367 Объявляет — FVector3d SphereCenter = SphereFrame.Origin;
368 Записывает в StrokeHeight значение (Stamp.LocalFrame.Origin - SphereCenter).Length()
```

<a id="sym-266500"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 371 · function

```
void UE::Geometry::FHeightFlattenBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

Границы Ctags · строки 371–406

```
374 Объявляет — using namespace HeightBrushesLocals;
376 Объявляет — const EPlaneBrushSideMode WhichSide = GetPropertySetAs<UMeshHeightSculptFlattenBrushOpProps>()->WhichSide;
377 Объявляет — static const double BrushSpeedTuning = 2.0;
379 Если (IsSphereBrush())
381   Объявляет — const FVector3d& SphereCenter = SphereFrame.Origin;
382   Объявляет — FVector3d FallbackMoveVector = SphereFrame.Z();
384   Вызывает ApplyFlattenStamp( [this, &SphereCenter, &FallbackMoveVector](const FVector3d& OrigPos) { return ProjectOntoSphere(SphereCenter, StrokeHeight, OrigPos, FallbackMoveVector); }, [&SphereCenter, &FallbackMoveVector](const FVector3d& OrigPos) { return GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector); }, WhichSide, BrushSpeedTuning, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
395   Завершает вызов без значения
399 Объявляет — FVector3d MoveDirection = Stamp.LocalFrame.Z();
401 Вызывает ApplyFlattenStamp( [this](const FVector3d& OrigPos) { return StrokePlane.ToPlane(OrigPos, 2); }, [&MoveDirection](const FVector3d& OrigPos) { return MoveDirection; }, WhichSide, BrushSpeedTuning, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
```

<a id="sym-266501"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 386 · function

```
UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00a02(const FVector3d& OrigPos)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [this, &SphereCenter, &FallbackMoveVector]
387 Возвращает ProjectOntoSphere(SphereCenter, StrokeHeight, OrigPos, FallbackMoveVector)
```

<a id="sym-266502"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 390 · function

```
UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00b02(const FVector3d& OrigPos)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [&SphereCenter, &FallbackMoveVector]
391 Возвращает GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector)
```

<a id="sym-266503"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 402 · function

```
UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00c02(const FVector3d& OrigPos)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [this]
402 Возвращает StrokePlane.ToPlane(OrigPos, 2)
```

<a id="sym-266504"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 403 · function

```
UE::Geometry::FHeightFlattenBrushOp::ApplyStamp::__anon3eecbad00d02(const FVector3d& OrigPos)
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [&MoveDirection]
403 Возвращает MoveDirection
```

<a id="sym-266505"></a>

## UE::Geometry::FSlopeErodeBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 408 · function

```
void UE::Geometry::FSlopeErodeBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

Границы Ctags · строки 408–443

```
411 Объявляет — using namespace HeightBrushesLocals;
413 Если (IsSphereBrush())
415   Объявляет — const FVector3d& SphereCenter = SphereFrame.Origin;
416   Объявляет — FVector3d FallbackMoveVector = SphereFrame.Z();
418   Вызывает ApplySlopeErodeStamp( GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->Iterations, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->SlopeThreshold, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->ErodeStrength, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->SmoothingBlend, [&SphereCenter, &FallbackMoveVector](const FVector3d& OrigPos) { return GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector); }, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
429   Завершает вызов без значения
433 Объявляет — FVector3d MoveDirection = Stamp.LocalFrame.Z();
435 Вызывает ApplySlopeErodeStamp( GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->Iterations, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->SlopeThreshold, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->ErodeStrength, GetPropertySetAs<UMeshHeightSculptSlopeErodeBrushOpProps>()->SmoothingBlend, [&MoveDirection](const FVector3d& OrigPos) { return MoveDirection; }, GetFalloff(), Mesh, Stamp, Vertices, NewPositionsOut)
```

<a id="sym-266506"></a>

## UE::Geometry::FSlopeErodeBrushOp::ApplyStamp::__anon3eecbad00e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 424 · function

```
UE::Geometry::FSlopeErodeBrushOp::ApplyStamp::__anon3eecbad00e02(const FVector3d& OrigPos)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&SphereCenter, &FallbackMoveVector]
425 Возвращает GetSphereMoveVector(SphereCenter, OrigPos, FallbackMoveVector)
```

<a id="sym-266507"></a>

## UE::Geometry::FSlopeErodeBrushOp::ApplyStamp::__anon3eecbad00f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.cpp, строка 440 · function

```
UE::Geometry::FSlopeErodeBrushOp::ApplyStamp::__anon3eecbad00f02(const FVector3d& OrigPos)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [&MoveDirection]
440 Возвращает MoveDirection
```

<a id="sym-266508"></a>

## UMeshHeightSculptBrushOpProps::GetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 30 · function

```
float UMeshHeightSculptBrushOpProps::GetStrength()
```

AST · строки 30–30

```
30 Возвращает Strength
```

<a id="sym-266509"></a>

## UMeshHeightSculptBrushOpProps::GetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 31 · function

```
float UMeshHeightSculptBrushOpProps::GetFalloff()
```

AST · строки 31–31

```
31 Возвращает Falloff
```

<a id="sym-266510"></a>

## UMeshHeightSculptBrushOpProps::SetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 32 · function

```
void UMeshHeightSculptBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Strength значение NewStrength
```

<a id="sym-266511"></a>

## UMeshHeightSculptBrushOpProps::SetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 33 · function

```
void UMeshHeightSculptBrushOpProps::SetFalloff(float NewFalloff)
```

Выполняет присваивание Falloff из NewFalloff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в Falloff значение NewFalloff
```

<a id="sym-266512"></a>

## UMeshHeightSculptBrushOpProps::SupportsStrengthPressure

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 35 · function

```
bool UMeshHeightSculptBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-266513"></a>

## UMeshHeightSculptSlopeErodeBrushOpProps::GetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 94 · function

```
float UMeshHeightSculptSlopeErodeBrushOpProps::GetStrength()
```

AST · строки 94–94

```
94 Возвращает Strength
```

<a id="sym-266514"></a>

## UMeshHeightSculptSlopeErodeBrushOpProps::SetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 95 · function

```
void UMeshHeightSculptSlopeErodeBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 95–95

```
95 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-266515"></a>

## UMeshHeightSculptSlopeErodeBrushOpProps::GetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 96 · function

```
float UMeshHeightSculptSlopeErodeBrushOpProps::GetFalloff()
```

AST · строки 96–96

```
96 Возвращает Falloff
```

<a id="sym-266516"></a>

## UMeshHeightSculptSlopeErodeBrushOpProps::SupportsStrengthPressure

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 97 · function

```
bool UMeshHeightSculptSlopeErodeBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-266517"></a>

## UHeightSmoothBrushOpProps::GetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 121 · function

```
float UHeightSmoothBrushOpProps::GetStrength()
```

AST · строки 121–121

```
121 Возвращает Strength
```

<a id="sym-266518"></a>

## UHeightSmoothBrushOpProps::SetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 122 · function

```
void UHeightSmoothBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 122–122

```
122 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-266519"></a>

## UHeightSmoothBrushOpProps::GetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 123 · function

```
float UHeightSmoothBrushOpProps::GetFalloff()
```

AST · строки 123–123

```
123 Возвращает Falloff
```

<a id="sym-266520"></a>

## UHeightSmoothBrushOpProps::GetPreserveUVFlow

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 124 · function

```
bool UHeightSmoothBrushOpProps::GetPreserveUVFlow()
```

AST · строки 124–124

```
124 Возвращает bPreserveUVFlow
```

<a id="sym-266521"></a>

## UHeightSmoothBrushOpProps::GetIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 125 · function

```
int32 UHeightSmoothBrushOpProps::GetIterations()
```

AST · строки 125–125

```
125 Возвращает Iterations
```

<a id="sym-266522"></a>

## USecondaryHeightSmoothBrushOpProps::GetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 150 · function

```
float USecondaryHeightSmoothBrushOpProps::GetStrength()
```

AST · строки 150–150

```
150 Возвращает Strength
```

<a id="sym-266523"></a>

## USecondaryHeightSmoothBrushOpProps::SetStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 151 · function

```
void USecondaryHeightSmoothBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 151–151

```
151 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-266524"></a>

## USecondaryHeightSmoothBrushOpProps::GetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 152 · function

```
float USecondaryHeightSmoothBrushOpProps::GetFalloff()
```

AST · строки 152–152

```
152 Возвращает Falloff
```

<a id="sym-266525"></a>

## USecondaryHeightSmoothBrushOpProps::GetPreserveUVFlow

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 153 · function

```
bool USecondaryHeightSmoothBrushOpProps::GetPreserveUVFlow()
```

AST · строки 153–153

```
153 Возвращает bPreserveUVFlow
```

<a id="sym-266526"></a>

## USecondaryHeightSmoothBrushOpProps::GetIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 154 · function

```
int32 USecondaryHeightSmoothBrushOpProps::GetIterations()
```

AST · строки 154–154

```
154 Возвращает Iterations
```

<a id="sym-266527"></a>

## UE::Geometry::FHeightBrushOpBase::FHeightBrushOpBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 164 · prototype

```
UE::Geometry::FHeightBrushOpBase::FHeightBrushOpBase(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

[Разбор связанной реализации](symbols-0267.md#sym-266489)

<a id="sym-266528"></a>

## UE::Geometry::FHeightBrushOpBase::GetBrushRegionType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 166 · function

```
EBrushRegionType UE::Geometry::FHeightBrushOpBase::GetBrushRegionType() const
```

AST · строки 166–169

```
168 Возвращает IsSphereBrush() ? EBrushRegionType::CylinderOnSphere : EBrushRegionType::InfiniteCylinder
```

<a id="sym-266529"></a>

## UE::Geometry::FHeightBrushOpBase::GetStampAlignmentType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 173 · function

```
EStampAlignmentType UE::Geometry::FHeightBrushOpBase::GetStampAlignmentType() const
```

AST · строки 173–176

```
175 Возвращает IsSphereBrush() ? EStampAlignmentType::ReferenceSphere : EStampAlignmentType::ReferencePlane
```

<a id="sym-266530"></a>

## UE::Geometry::FHeightBrushOpBase::IgnoreZeroMovements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 178 · function

```
bool UE::Geometry::FHeightBrushOpBase::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–181

```
180 Возвращает false
```

<a id="sym-266531"></a>

## UE::Geometry::FHeightBrushOpBase::UseLastStampFrameOnZeroMovement

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 183 · function

```
bool UE::Geometry::FHeightBrushOpBase::UseLastStampFrameOnZeroMovement() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–186

```
185 Возвращает true
```

<a id="sym-266532"></a>

## UE::Geometry::FHeightBrushOpBase::SupportsVariableSpacing

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 188 · function

```
bool UE::Geometry::FHeightBrushOpBase::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–191

```
190 Возвращает true
```

<a id="sym-266533"></a>

## UE::Geometry::FHeightBrushOpBase::GetReferencePlaneType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 193 · function

```
EReferencePlaneType UE::Geometry::FHeightBrushOpBase::GetReferencePlaneType() const
```

AST · строки 193–196

```
195 Возвращает IsSphereBrush() ? EReferencePlaneType::WorkPlane : EReferencePlaneType::None
```

<a id="sym-266534"></a>

## UE::Geometry::FHeightBrushOpBase::BeginStroke

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 198 · function

```
void UE::Geometry::FHeightBrushOpBase::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

Выполняет присваивание SphereFrame из CurrentOptions.ConstantReferencePlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в SphereFrame значение CurrentOptions.ConstantReferencePlane
```

<a id="sym-266535"></a>

## UE::Geometry::FHeightBrushOpBase::IsSphereBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 204 · prototype

```
bool UE::Geometry::FHeightBrushOpBase::IsSphereBrush() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266490)

<a id="sym-266536"></a>

## UE::Geometry::FHeightSculptBrushOp::FHeightSculptBrushOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 217 · function

```
UE::Geometry::FHeightSculptBrushOp::FHeightSculptBrushOp(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

AST · строки 217–219

```
218 Инициализирует — : FHeightBrushOpBase(HeightSculptPropertiesIn)
219 Пустое тело функции.
```

<a id="sym-266537"></a>

## UE::Geometry::FHeightSculptBrushOp::SupportsStrokeType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 221 · function

```
bool UE::Geometry::FHeightSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 221–232

```
223 Выбор ветви — switch (StrokeType)
225   Ветка EMeshSculptStrokeType::Airbrush
226   Ветка EMeshSculptStrokeType::Dots
227   Ветка EMeshSculptStrokeType::Spacing
228     Возвращает true
229   Ветка default
230     Возвращает false
```

<a id="sym-266538"></a>

## UE::Geometry::FHeightSculptBrushOp::UsesAlpha

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 234 · function

```
bool UE::Geometry::FHeightSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-266539"></a>

## UE::Geometry::FHeightSculptBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 236 · prototype

```
void UE::Geometry::FHeightSculptBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266491)

<a id="sym-266540"></a>

## UE::Geometry::FHeightSculptBrushOp::GetPropertiesClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 239 · function

```
UClass * UE::Geometry::FHeightSculptBrushOp::GetPropertiesClass()
```

Возвращает результат UMeshHeightSculptBrushOpProps::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает UMeshHeightSculptBrushOpProps::StaticClass()
```

<a id="sym-266541"></a>

## UE::Geometry::FHeightSmoothBrushOp::FHeightSmoothBrushOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 245 · function

```
UE::Geometry::FHeightSmoothBrushOp::FHeightSmoothBrushOp(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

AST · строки 245–247

```
246 Инициализирует — : FHeightBrushOpBase(HeightSculptPropertiesIn)
247 Пустое тело функции.
```

<a id="sym-266542"></a>

## UE::Geometry::FHeightSmoothBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 249 · prototype

```
void UE::Geometry::FHeightSmoothBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266494)

<a id="sym-266543"></a>

## UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 252 · prototype

```
UClass * UE::Geometry::FHeightSmoothBrushOp::GetPropertiesClass(bool bPrimaryBrush)
```

[Разбор связанной реализации](symbols-0267.md#sym-266497)

<a id="sym-266544"></a>

## UE::Geometry::FHeightFlattenBrushOp::FHeightFlattenBrushOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 258 · function

```
UE::Geometry::FHeightFlattenBrushOp::FHeightFlattenBrushOp(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

AST · строки 258–260

```
259 Инициализирует — : FHeightBrushOpBase(HeightSculptPropertiesIn)
260 Пустое тело функции.
```

<a id="sym-266545"></a>

## UE::Geometry::FHeightFlattenBrushOp::GetReferencePlaneType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 263 · prototype

```
EReferencePlaneType UE::Geometry::FHeightFlattenBrushOp::GetReferencePlaneType() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266498)

Комментарий исходника

```
Reference plane is required for the To Target flattening mode
```

<a id="sym-266546"></a>

## UE::Geometry::FHeightFlattenBrushOp::BeginStroke

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 265 · prototype

```
void UE::Geometry::FHeightFlattenBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

[Разбор связанной реализации](symbols-0267.md#sym-266499)

<a id="sym-266547"></a>

## UE::Geometry::FHeightFlattenBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 268 · prototype

```
void UE::Geometry::FHeightFlattenBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266500)

<a id="sym-266548"></a>

## UE::Geometry::FHeightFlattenBrushOp::GetPropertiesClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 271 · function

```
UClass * UE::Geometry::FHeightFlattenBrushOp::GetPropertiesClass()
```

Возвращает результат UMeshHeightSculptFlattenBrushOpProps::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает UMeshHeightSculptFlattenBrushOpProps::StaticClass()
```

<a id="sym-266549"></a>

## UE::Geometry::FSlopeErodeBrushOp::FSlopeErodeBrushOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 284 · function

```
UE::Geometry::FSlopeErodeBrushOp::FSlopeErodeBrushOp(UE::MeshPartition::UHeightSculptToolProperties * HeightSculptPropertiesIn)
```

AST · строки 284–287

```
285 Инициализирует — : FHeightBrushOpBase(HeightSculptPropertiesIn)
286 Пустое тело функции.
```

<a id="sym-266550"></a>

## UE::Geometry::FSlopeErodeBrushOp::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 289 · prototype

```
void UE::Geometry::FSlopeErodeBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266505)

<a id="sym-266551"></a>

## UE::Geometry::FSlopeErodeBrushOp::GetPropertiesClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Private/Sculpting/HeightBrushes.h, строка 292 · function

```
UClass * UE::Geometry::FSlopeErodeBrushOp::GetPropertiesClass()
```

Возвращает результат UMeshHeightSculptSlopeErodeBrushOpProps::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает UMeshHeightSculptSlopeErodeBrushOpProps::StaticClass()
```

<a id="sym-266552"></a>

## UE::MeshPartition::UAttributePaintToolAddChannelProperties::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 21 · prototype

```
void UE::MeshPartition::UAttributePaintToolAddChannelProperties::Initialize(MeshPartition::UAttributePaintTool * ParentTool)
```

[Разбор связанной реализации](symbols-0267.md#sym-266145)

<a id="sym-266553"></a>

## UE::MeshPartition::UAttributePaintToolAddChannelProperties::GetChannelOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 29 · prototype

```
TArray<FName> UE::MeshPartition::UAttributePaintToolAddChannelProperties::GetChannelOptions() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266146)

<a id="sym-266554"></a>

## UE::MeshPartition::UAttributePaintTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 39 · prototype

```
void UE::MeshPartition::UAttributePaintTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266133)

<a id="sym-266555"></a>

## UE::MeshPartition::UAttributePaintTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 40 · prototype

```
void UE::MeshPartition::UAttributePaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0267.md#sym-266136)

<a id="sym-266556"></a>

## UE::MeshPartition::UAttributePaintTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 43 · prototype

```
void UE::MeshPartition::UAttributePaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266137)

Комментарий исходника

```
UDynamicMeshBrushTool
```

<a id="sym-266557"></a>

## UE::MeshPartition::UAttributePaintTool::ExternalUpdateValues

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 46 · prototype

```
void UE::MeshPartition::UAttributePaintTool::ExternalUpdateValues(int32 AttribIndex,const TArray<int32> & VertexIndices,const TArray<float> & NewValues)
```

[Разбор связанной реализации](symbols-0267.md#sym-266139)

<a id="sym-266558"></a>

## UE::MeshPartition::UAttributePaintTool::ApplyStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 47 · prototype

```
void UE::MeshPartition::UAttributePaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

[Разбор связанной реализации](symbols-0267.md#sym-266138)

<a id="sym-266559"></a>

## UE::MeshPartition::UAttributePaintTool::GetPropertyCacheIdentifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 49 · prototype

```
FString UE::MeshPartition::UAttributePaintTool::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266140)

<a id="sym-266560"></a>

## UE::MeshPartition::UAttributePaintTool::InitializeAttributes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 51 · prototype

```
void UE::MeshPartition::UAttributePaintTool::InitializeAttributes()
```

[Разбор связанной реализации](symbols-0267.md#sym-266143)

<a id="sym-266561"></a>

## UE::MeshPartition::UAttributePaintTool::AddChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 58 · prototype

```
void UE::MeshPartition::UAttributePaintTool::AddChannel(FName NewChannel)
```

[Разбор связанной реализации](symbols-0267.md#sym-266141)

Комментарий исходника

```
Used by MeshPartition::UAttributePaintToolAddChannelProperties
```

<a id="sym-266562"></a>

## UE::MeshPartition::UAttributePaintTool::GetChannelOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 59 · prototype

```
TArray<FName> UE::MeshPartition::UAttributePaintTool::GetChannelOptions()
```

[Разбор связанной реализации](symbols-0267.md#sym-266142)

<a id="sym-266563"></a>

## UE::MeshPartition::UAttributePaintToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionAttributePaintTool.h, строка 73 · prototype

```
UMeshSurfacePointTool * UE::MeshPartition::UAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266144)

<a id="sym-266564"></a>

## UE::MeshPartition::UConvertToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 32 · prototype

```
UE_API USingleSelectionMeshEditingTool * UE::MeshPartition::UConvertToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-266565"></a>

## UE::MeshPartition::UConvertToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 34 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UConvertToolBuilder::GetTargetRequirements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-266566"></a>

## UE::MeshPartition::UConvertTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 47 · prototype

```
UE_API void UE::MeshPartition::UConvertTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266149)

<a id="sym-266567"></a>

## UE::MeshPartition::UConvertTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 48 · prototype

```
UE_API void UE::MeshPartition::UConvertTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0267.md#sym-266151)

<a id="sym-266568"></a>

## UE::MeshPartition::UConvertTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 50 · function

```
bool UE::MeshPartition::UConvertTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-266569"></a>

## UE::MeshPartition::UConvertTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 51 · function

```
bool UE::MeshPartition::UConvertTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-266570"></a>

## UE::MeshPartition::UConvertTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 52 · prototype

```
UE_API bool UE::MeshPartition::UConvertTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266154)

<a id="sym-266571"></a>

## UE::MeshPartition::UConvertTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 54 · prototype

```
UE_API void UE::MeshPartition::UConvertTool::Shutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266155)

<a id="sym-266572"></a>

## UE::MeshPartition::UConvertTool::SplitMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 57 · prototype

```
UE_API TArray<TUniquePtr<Geometry::FDynamicMesh3>> UE::MeshPartition::UConvertTool::SplitMesh(const Geometry::FDynamicMesh3 & InMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-266573"></a>

## UE::MeshPartition::UConvertTool::GetClampedSectionLayout

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 59 · prototype

```
UE_API FIntVector UE::MeshPartition::UConvertTool::GetClampedSectionLayout() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266152)

<a id="sym-266574"></a>

## UE::MeshPartition::UConvertTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionConvertTool.h, строка 60 · prototype

```
UE_API void UE::MeshPartition::UConvertTool::CreateOrUpdatePreviewGeometry()
```

[Разбор связанной реализации](symbols-0267.md#sym-266153)

<a id="sym-266575"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 20 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-266576"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 21 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FSegmentTree3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-266577"></a>

## UE::MeshPartition::UCreateMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 44 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266163)

<a id="sym-266578"></a>

## UE::MeshPartition::UCreateMeshToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 45 · prototype

```
UE_API UInteractiveTool * UE::MeshPartition::UCreateMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266164)

<a id="sym-266579"></a>

## UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 202 · prototype

```
FInt32Point UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInSections() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266160)

Комментарий исходника

```
Resolution in terms of sections, but not all sections will necessarily contain the same number of quads
```

<a id="sym-266580"></a>

## UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInQuads

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 205 · prototype

```
FInt32Point UE::MeshPartition::UCreateRectangleToolProperties::ComputeMeshResolutionInQuads() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266161)

Комментарий исходника

```
compute mesh resolution in terms of quads
```

<a id="sym-266581"></a>

## UE::MeshPartition::ULocationVolumesProperties::GetLocationVolumesResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 238 · prototype

```
FInt32Point UE::MeshPartition::ULocationVolumesProperties::GetLocationVolumesResolution() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266162)

<a id="sym-266582"></a>

## UE::MeshPartition::UCreateMeshTool::UCreateMeshTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 251 · prototype

```
UE_API UE::MeshPartition::UCreateMeshTool::UCreateMeshTool(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0267.md#sym-266166)

<a id="sym-266583"></a>

## UE::MeshPartition::UCreateMeshTool::SetWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 253 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0267.md#sym-266165)

<a id="sym-266584"></a>

## UE::MeshPartition::UCreateMeshTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 255 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266168)

<a id="sym-266585"></a>

## UE::MeshPartition::UCreateMeshTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 256 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266178)

<a id="sym-266586"></a>

## UE::MeshPartition::UCreateMeshTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 258 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266179)

<a id="sym-266587"></a>

## UE::MeshPartition::UCreateMeshTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 260 · function

```
bool UE::MeshPartition::UCreateMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 260–260

```
260 Возвращает true
```

<a id="sym-266588"></a>

## UE::MeshPartition::UCreateMeshTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 261 · function

```
bool UE::MeshPartition::UCreateMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–261

```
261 Возвращает true
```

<a id="sym-266589"></a>

## UE::MeshPartition::UCreateMeshTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 262 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266167)

<a id="sym-266590"></a>

## UE::MeshPartition::UCreateMeshTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 264 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0267.md#sym-266182)

<a id="sym-266591"></a>

## UE::MeshPartition::UCreateMeshTool::OnClicked

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 267 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266200)

Комментарий исходника

```
USingleClickTool
```

<a id="sym-266592"></a>

## UE::MeshPartition::UCreateMeshTool::IsHitByClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 268 · prototype

```
UE_API FInputRayHit UE::MeshPartition::UCreateMeshTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266199)

<a id="sym-266593"></a>

## UE::MeshPartition::UCreateMeshTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 271 · prototype

```
UE_API FInputRayHit UE::MeshPartition::UCreateMeshTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266183)

Комментарий исходника

```
IHoverBehaviorTarget interface
```

<a id="sym-266594"></a>

## UE::MeshPartition::UCreateMeshTool::OnBeginHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 272 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266184)

<a id="sym-266595"></a>

## UE::MeshPartition::UCreateMeshTool::OnUpdateHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 273 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266185)

<a id="sym-266596"></a>

## UE::MeshPartition::UCreateMeshTool::OnEndHover

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 274 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0267.md#sym-266186)

<a id="sym-266597"></a>

## UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 277 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0267.md#sym-266195)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-266598"></a>

## UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 278 · prototype

```
UE_API FBox UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0267.md#sym-266196)

<a id="sym-266599"></a>

## UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusPoint

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 279 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshTool::SupportsWorldSpaceFocusPoint()
```

[Разбор связанной реализации](symbols-0267.md#sym-266197)

<a id="sym-266600"></a>

## UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusPoint

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 280 · prototype

```
UE_API bool UE::MeshPartition::UCreateMeshTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266198)

<a id="sym-266601"></a>

## UE::MeshPartition::UCreateMeshTool::GetPreferredShutdownType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 283 · function

```
EToolShutdownType UE::MeshPartition::UCreateMeshTool::GetPreferredShutdownType(EToolShutdownReason,EToolShutdownType) const
```

AST · строки 283–283

```
283 Возвращает EToolShutdownType::Cancel
```

<a id="sym-266602"></a>

## UE::MeshPartition::UCreateMeshTool::SetState

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 294 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::SetState(EState NewState)
```

[Разбор связанной реализации](symbols-0267.md#sym-266177)

<a id="sym-266603"></a>

## UE::MeshPartition::UCreateMeshTool::GeneratePreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 296 · function

```
void UE::MeshPartition::UCreateMeshTool::GeneratePreviewMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-266604"></a>

## UE::MeshPartition::UCreateMeshTool::UpdatePreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 298 · prototype

```
void UE::MeshPartition::UCreateMeshTool::UpdatePreview()
```

[Разбор связанной реализации](symbols-0267.md#sym-266192)

<a id="sym-266605"></a>

## UE::MeshPartition::UCreateMeshTool::UpdateDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 301 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::UpdateDisplayMessage() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266193)

Комментарий исходника

```
Refresh the host's display w/ result of BuildDisplayMessage()
```

<a id="sym-266606"></a>

## UE::MeshPartition::UCreateMeshTool::BuildDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 304 · function

```
void UE::MeshPartition::UCreateMeshTool::BuildDisplayMessage(FText & OutMessage) const
```

AST · строки 304–305

```
305 Пустое тело функции.
```

<a id="sym-266607"></a>

## UE::MeshPartition::UCreateMeshTool::GenerateAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 308 · function

```
void UE::MeshPartition::UCreateMeshTool::GenerateAsset()
```

Границы Ctags · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-266608"></a>

## UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 334 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::UpdatePreviewPosition(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0267.md#sym-266190)

<a id="sym-266609"></a>

## UE::MeshPartition::UCreateMeshTool::UpdateTargetSurface

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 339 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::UpdateTargetSurface()
```

[Разбор связанной реализации](symbols-0267.md#sym-266194)

<a id="sym-266610"></a>

## UE::MeshPartition::UCreateMeshTool::ShouldCenterXY

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 342 · function

```
bool UE::MeshPartition::UCreateMeshTool::ShouldCenterXY() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–346

```
345 Возвращает false
```

<a id="sym-266611"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::FStateChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 352 · function

```
UE::MeshPartition::UCreateMeshTool::FStateChange::FStateChange(const FTransform & MeshTransformIn)
```

AST · строки 352–355

```
353 Инициализирует — : MeshTransform(MeshTransformIn)
354 Пустое тело функции.
```

<a id="sym-266612"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::Apply

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 357 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::FStateChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0267.md#sym-266203)

<a id="sym-266613"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::Revert

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 358 · prototype

```
UE_API void UE::MeshPartition::UCreateMeshTool::FStateChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0267.md#sym-266204)

<a id="sym-266614"></a>

## UE::MeshPartition::UCreateMeshTool::FStateChange::ToString

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 359 · function

```
FString UE::MeshPartition::UCreateMeshTool::FStateChange::ToString() const
```

Возвращает результат TEXT с аргументами "MeshPartition::UCreateMeshTool::FStateChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает TEXT("MeshPartition::UCreateMeshTool::FStateChange")
```

<a id="sym-266615"></a>

## UE::MeshPartition::UCreateMeshTool::SplitMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 369 · prototype

```
UE_API TArray<TUniquePtr<FDynamicMesh3>> UE::MeshPartition::UCreateMeshTool::SplitMesh(const FDynamicMesh3 & InMesh,const FVector3d SectionsPerSide)
```

[Разбор связанной реализации](symbols-0267.md#sym-266201)

Комментарий исходника

```
helper that maybe of use in segmenting an existing mesh in a derived class
```

<a id="sym-266616"></a>

## UE::MeshPartition::UCreateMeshTool::InitSnapTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 371 · prototype

```
void UE::MeshPartition::UCreateMeshTool::InitSnapTarget()
```

[Разбор связанной реализации](symbols-0267.md#sym-266180)

<a id="sym-266617"></a>

## UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 372 · prototype

```
bool UE::MeshPartition::UCreateMeshTool::SnapPreviewMeshToExisting(const FTransform & ShapeTransform,FVector3d & OutSnapOffset) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266187)

<a id="sym-266618"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::UCreateRectangleMeshTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 390 · prototype

```
UE_API UE::MeshPartition::UCreateRectangleMeshTool::UCreateRectangleMeshTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0267.md#sym-266205)

<a id="sym-266619"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 391 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0267.md#sym-266206)

<a id="sym-266620"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 394 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266215)

<a id="sym-266621"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 395 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266211)

<a id="sym-266622"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GenerateAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 396 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::GenerateAsset()
```

[Разбор связанной реализации](symbols-0267.md#sym-266212)

<a id="sym-266623"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 397 · prototype

```
UE_API bool UE::MeshPartition::UCreateRectangleMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266214)

<a id="sym-266624"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::UpdatePreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 402 · prototype

```
void UE::MeshPartition::UCreateRectangleMeshTool::UpdatePreview()
```

[Разбор связанной реализации](symbols-0267.md#sym-266208)

<a id="sym-266625"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GeneratePreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 404 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::GeneratePreviewMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266207)

<a id="sym-266626"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::IsConfigurationValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 407 · prototype

```
UE_API bool UE::MeshPartition::UCreateRectangleMeshTool::IsConfigurationValid(FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266213)

Комментарий исходника

```
Validate that the current configuration is buildable / within triangle limits
```

<a id="sym-266627"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::RenderSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 409 · prototype

```
void UE::MeshPartition::UCreateRectangleMeshTool::RenderSections(IToolsContextRenderAPI * RenderAPI) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266209)

<a id="sym-266628"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::BuildDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 411 · prototype

```
UE_API void UE::MeshPartition::UCreateRectangleMeshTool::BuildDisplayMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266216)

<a id="sym-266629"></a>

## UE::MeshPartition::UCreateRectangleMeshTool::GetGeneratorParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionCreateMeshTool.h, строка 412 · prototype

```
FMegaMeshRectangleGeneratorParams UE::MeshPartition::UCreateRectangleMeshTool::GetGeneratorParams() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266217)

<a id="sym-266630"></a>

## UE::MeshPartition::UExpandToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 33 · prototype

```
UE_API bool UE::MeshPartition::UExpandToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266220)

<a id="sym-266631"></a>

## UE::MeshPartition::UExpandToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 34 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UE::MeshPartition::UExpandToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266222)

<a id="sym-266632"></a>

## UE::MeshPartition::UExpandToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 35 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UExpandToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266219)

<a id="sym-266633"></a>

## UE::MeshPartition::UExpandTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 123 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266223)

Комментарий исходника

```
UMultiSelectionMeshEditingTool overrides
```

<a id="sym-266634"></a>

## UE::MeshPartition::UExpandTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 124 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::OnShutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266237)

<a id="sym-266635"></a>

## UE::MeshPartition::UExpandTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 125 · function

```
bool UE::MeshPartition::UExpandTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-266636"></a>

## UE::MeshPartition::UExpandTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 126 · function

```
bool UE::MeshPartition::UExpandTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-266637"></a>

## UE::MeshPartition::UExpandTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 127 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266238)

<a id="sym-266638"></a>

## UE::MeshPartition::UExpandTool::AverageOutDirection

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 150 · prototype

```
UE_API FVector3d UE::MeshPartition::UExpandTool::AverageOutDirection(int32 TargetIndex,int32 SpanIndex) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266244)

Комментарий исходника

```
For a given span, compute the average "perpendicular to span edge" vector
```

<a id="sym-266639"></a>

## UE::MeshPartition::UExpandTool::InputMeshWidth

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 153 · prototype

```
UE_API double UE::MeshPartition::UExpandTool::InputMeshWidth() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266245)

Комментарий исходника

```
For all selected input meshes, find the average largest bounding box dimension
```

<a id="sym-266640"></a>

## UE::MeshPartition::UExpandTool::AverageInputMeshBoundaryEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 156 · prototype

```
UE_API double UE::MeshPartition::UExpandTool::AverageInputMeshBoundaryEdgeLength() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266246)

Комментарий исходника

```
For all selected input meshes, find the average boundary edge length
```

<a id="sym-266641"></a>

## UE::MeshPartition::UExpandTool::OnSelectionModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 159 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0267.md#sym-266239)

Комментарий исходника

```
Respond to UI events
```

<a id="sym-266642"></a>

## UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 160 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::RecomputeBoundaryTopology()
```

[Разбор связанной реализации](symbols-0267.md#sym-266240)

<a id="sym-266643"></a>

## UE::MeshPartition::UExpandTool::GeneratePreviewMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 161 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::GeneratePreviewMeshes()
```

[Разбор связанной реализации](symbols-0267.md#sym-266242)

<a id="sym-266644"></a>

## UE::MeshPartition::UExpandTool::Extrude

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 164 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::Extrude()
```

[Разбор связанной реализации](symbols-0267.md#sym-266247)

Комментарий исходника

```
Generate new geometry
```

<a id="sym-266645"></a>

## UE::MeshPartition::UExpandTool::Mirror

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 165 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::Mirror()
```

[Разбор связанной реализации](symbols-0267.md#sym-266252)

<a id="sym-266646"></a>

## UE::MeshPartition::UExpandTool::CreateNewBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionExpandTool.h, строка 167 · prototype

```
UE_API void UE::MeshPartition::UExpandTool::CreateNewBaseModifiers()
```

[Разбор связанной реализации](symbols-0267.md#sym-266255)

<a id="sym-266647"></a>

## UE::MeshPartition::UHeightSculptToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 66 · prototype

```
UE_API UMeshSurfacePointTool * UE::MeshPartition::UHeightSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266256)

<a id="sym-266648"></a>

## UE::MeshPartition::UHeightSculptTool::GetAllowStandardEditorGizmos

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 77 · prototype

```
bool UE::MeshPartition::UHeightSculptTool::GetAllowStandardEditorGizmos()
```

[Разбор связанной реализации](symbols-0267.md#sym-266257)

Комментарий исходника

```
IInteractiveToolEditorGizmoAPI - allow standard editor gizmo while this tool is active,
so users can reposition reference objects without leaving the tool
```

<a id="sym-266649"></a>

## UE::MeshPartition::UHeightSculptTool::RegisterBrushes

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::UHeightSculptTool::RegisterBrushes()
```

[Разбор связанной реализации](symbols-0267.md#sym-266260)

Комментарий исходника

```
UMeshVertexSculptTool
```

<a id="sym-266650"></a>

## UE::MeshPartition::UHeightSculptTool::GetPropertyCacheIdentifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 91 · prototype

```
UE_API FString UE::MeshPartition::UHeightSculptTool::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266266)

<a id="sym-266651"></a>

## UE::MeshPartition::UHeightSculptTool::RequireConnectivityToHitPointInStamp

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 92 · prototype

```
UE_API bool UE::MeshPartition::UHeightSculptTool::RequireConnectivityToHitPointInStamp() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266267)

<a id="sym-266652"></a>

## UE::MeshPartition::UHeightSculptTool::UpdateBrushType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::UHeightSculptTool::UpdateBrushType(int32 BrushID)
```

[Разбор связанной реализации](symbols-0267.md#sym-266268)

<a id="sym-266653"></a>

## UE::MeshPartition::UHeightSculptTool::ShowWorkPlane

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 96 · prototype

```
UE_API bool UE::MeshPartition::UHeightSculptTool::ShowWorkPlane() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266269)

Комментарий исходника

```
UMeshSculptToolBase
```

<a id="sym-266654"></a>

## UE::MeshPartition::UHeightSculptTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 99 · prototype

```
UE_API void UE::MeshPartition::UHeightSculptTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266258)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-266655"></a>

## UE::MeshPartition::UHeightSculptTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightSculptTool.h, строка 100 · prototype

```
UE_API void UE::MeshPartition::UHeightSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266259)

<a id="sym-266656"></a>

## UE::MeshPartition::UHeightmapImportToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 22 · function

```
bool UE::MeshPartition::UHeightmapImportToolBuilder::CanBuildTool(const FToolBuilderState & InSceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-266657"></a>

## UE::MeshPartition::UHeightmapImportToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 24 · prototype

```
UE_API UInteractiveTool * UE::MeshPartition::UHeightmapImportToolBuilder::BuildTool(const FToolBuilderState & InSceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266270)

<a id="sym-266658"></a>

## UE::MeshPartition::UHeightmapImportPropertySet::GetSectionsResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 105 · prototype

```
FInt32Point UE::MeshPartition::UHeightmapImportPropertySet::GetSectionsResolution() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266271)

<a id="sym-266659"></a>

## UE::MeshPartition::UHeightmapImportPropertySet::GetLocationVolumesResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 106 · prototype

```
FInt32Point UE::MeshPartition::UHeightmapImportPropertySet::GetLocationVolumesResolution() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266272)

<a id="sym-266660"></a>

## UE::MeshPartition::UHeightmapImportTool::SetWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 121 · prototype

```
UE_API void UE::MeshPartition::UHeightmapImportTool::SetWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0267.md#sym-266273)

<a id="sym-266661"></a>

## UE::MeshPartition::UHeightmapImportTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 123 · prototype

```
UE_API void UE::MeshPartition::UHeightmapImportTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266274)

<a id="sym-266662"></a>

## UE::MeshPartition::UHeightmapImportTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 124 · prototype

```
UE_API void UE::MeshPartition::UHeightmapImportTool::Shutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266285)

<a id="sym-266663"></a>

## UE::MeshPartition::UHeightmapImportTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 126 · prototype

```
UE_API void UE::MeshPartition::UHeightmapImportTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266286)

<a id="sym-266664"></a>

## UE::MeshPartition::UHeightmapImportTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 128 · function

```
bool UE::MeshPartition::UHeightmapImportTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-266665"></a>

## UE::MeshPartition::UHeightmapImportTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 129 · function

```
bool UE::MeshPartition::UHeightmapImportTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-266666"></a>

## UE::MeshPartition::UHeightmapImportTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 130 · prototype

```
UE_API bool UE::MeshPartition::UHeightmapImportTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266289)

<a id="sym-266667"></a>

## UE::MeshPartition::UHeightmapImportTool::OnPropertyModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 131 · prototype

```
UE_API void UE::MeshPartition::UHeightmapImportTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0267.md#sym-266284)

<a id="sym-266668"></a>

## UE::MeshPartition::UHeightmapImportTool::GetPreferredShutdownType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 134 · function

```
EToolShutdownType UE::MeshPartition::UHeightmapImportTool::GetPreferredShutdownType(EToolShutdownReason,EToolShutdownType) const
```

AST · строки 134–134

```
134 Возвращает EToolShutdownType::Cancel
```

<a id="sym-266669"></a>

## UE::MeshPartition::UHeightmapImportTool::IsConfigurationValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 143 · prototype

```
bool UE::MeshPartition::UHeightmapImportTool::IsConfigurationValid(FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266288)

<a id="sym-266670"></a>

## UE::MeshPartition::UHeightmapImportTool::UpdateDisplayMessage

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 144 · prototype

```
void UE::MeshPartition::UHeightmapImportTool::UpdateDisplayMessage() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266290)

<a id="sym-266671"></a>

## UE::MeshPartition::UHeightmapImportTool::GetParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionHeightmapImportTool.h, строка 145 · prototype

```
FHeightmapImportParams UE::MeshPartition::UHeightmapImportTool::GetParams() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266291)

<a id="sym-266672"></a>

## UE::MeshPartition::UMergeToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 22 · prototype

```
UE_API bool UE::MeshPartition::UMergeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266293)

<a id="sym-266673"></a>

## UE::MeshPartition::UMergeToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 23 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UE::MeshPartition::UMergeToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266294)

<a id="sym-266674"></a>

## UE::MeshPartition::UMergeToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 24 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UMergeToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266292)

<a id="sym-266675"></a>

## UE::MeshPartition::UMergeTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 49 · prototype

```
UE_API void UE::MeshPartition::UMergeTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266295)

<a id="sym-266676"></a>

## UE::MeshPartition::UMergeTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 50 · prototype

```
UE_API void UE::MeshPartition::UMergeTool::OnShutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266296)

<a id="sym-266677"></a>

## UE::MeshPartition::UMergeTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 52 · function

```
bool UE::MeshPartition::UMergeTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-266678"></a>

## UE::MeshPartition::UMergeTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 53 · function

```
bool UE::MeshPartition::UMergeTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-266679"></a>

## UE::MeshPartition::UMergeTool::Merge

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMergeTool.h, строка 55 · prototype

```
UE_API void UE::MeshPartition::UMergeTool::Merge()
```

[Разбор связанной реализации](symbols-0267.md#sym-266297)

<a id="sym-266680"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMegaMeshModelingToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-266681"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 20 · prototype

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0267.md#sym-266320)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-266682"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 21 · prototype

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0267.md#sym-266321)

<a id="sym-266683"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 24 · prototype

```
FText UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionName()
```

[Разбор связанной реализации](symbols-0267.md#sym-266322)

Комментарий исходника

```
IModelingModeToolExtension implementation
```

<a id="sym-266684"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetToolSectionName

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 25 · prototype

```
FText UE::MeshPartition::FMegaMeshModelingToolsetModule::GetToolSectionName()
```

[Разбор связанной реализации](symbols-0267.md#sym-266323)

<a id="sym-266685"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 26 · prototype

```
void UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionToolDescription> & ToolsOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266324)

<a id="sym-266686"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionExtendedInfo

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 27 · prototype

```
bool UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266326)

<a id="sym-266687"></a>

## UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionToolTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModelingToolsetModule.h, строка 28 · prototype

```
bool UE::MeshPartition::FMegaMeshModelingToolsetModule::GetExtensionToolTargets(TArray<TSubclassOf<UToolTargetFactory>> & ToolTargetFactoriesOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266327)

<a id="sym-266688"></a>

## UE::MeshPartition::UModifierToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 52 · prototype

```
UE_API void UE::MeshPartition::UModifierToolTarget::Initialize(MeshPartition::UModifierComponent * ModifierComponent)
```

[Разбор связанной реализации](symbols-0267.md#sym-266328)

<a id="sym-266689"></a>

## UE::MeshPartition::UModifierToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 55 · prototype

```
UE_API Geometry::FDynamicMesh3 UE::MeshPartition::UModifierToolTarget::GetDynamicMesh()
```

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-266690"></a>

## UE::MeshPartition::UModifierToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 58 · prototype

```
UE_API int32 UE::MeshPartition::UModifierToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266330)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-266691"></a>

## UE::MeshPartition::UModifierToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 59 · prototype

```
UE_API UMaterialInterface * UE::MeshPartition::UModifierToolTarget::GetMaterial(int32 InMaterialIndex) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266331)

<a id="sym-266692"></a>

## UE::MeshPartition::UModifierToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 60 · prototype

```
UE_API void UE::MeshPartition::UModifierToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266332)

<a id="sym-266693"></a>

## UE::MeshPartition::UModifierToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 61 · prototype

```
UE_API bool UE::MeshPartition::UModifierToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

[Разбор связанной реализации](symbols-0267.md#sym-266333)

<a id="sym-266694"></a>

## UE::MeshPartition::UModifierToolTarget::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 64 · prototype

```
UE_API UBodySetup * UE::MeshPartition::UModifierToolTarget::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266334)

Комментарий исходника

```
IPhysicsDataSource implementation
```

<a id="sym-266695"></a>

## UE::MeshPartition::UModifierToolTarget::GetComplexCollisionProvider

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 65 · prototype

```
UE_API IInterface_CollisionDataProvider * UE::MeshPartition::UModifierToolTarget::GetComplexCollisionProvider() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266335)

<a id="sym-266696"></a>

## UE::MeshPartition::UModifierToolTarget::IsValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 68 · prototype

```
UE_API bool UE::MeshPartition::UModifierToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266341)

Комментарий исходника

```
UToolTarget
```

<a id="sym-266697"></a>

## UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 71 · prototype

```
UE_API void UE::MeshPartition::UModifierToolTarget::SetOwnerVisibility(bool bInVisible) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266336)

Комментарий исходника

```
USceneComponentToolTarget
```

<a id="sym-266698"></a>

## UE::MeshPartition::UModifierToolTarget::ConfigurePreviewForRendering

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 73 · prototype

```
void UE::MeshPartition::UModifierToolTarget::ConfigurePreviewForRendering(UPrimitiveComponent * PrimitiveComponent) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266339)

<a id="sym-266699"></a>

## UE::MeshPartition::UModifierToolTarget::UpdateRenderTextureForPreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 75 · prototype

```
void UE::MeshPartition::UModifierToolTarget::UpdateRenderTextureForPreview(const Geometry::FDynamicMesh3 & PreviewMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-266700"></a>

## UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 77 · prototype

```
UE_API void UE::MeshPartition::UModifierToolTarget::BuildModifiedMeshUpToTarget(Geometry::FDynamicMesh3 & OutResultMesh,bool bIncludeTargetModifier=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-266701"></a>

## UE::MeshPartition::UModifierToolTarget::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 79 · prototype

```
UE_API TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UModifierToolTarget::GetBounds() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266345)

<a id="sym-266702"></a>

## UE::MeshPartition::UModifierToolTarget::GetModifiersToProcess

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 80 · prototype

```
UE_API TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::UModifierToolTarget::GetModifiersToProcess() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266347)

<a id="sym-266703"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 122 · prototype

```
UE_API Geometry::FDynamicMesh3 UE::MeshPartition::UEditableModifierToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266348)

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-266704"></a>

## UE::MeshPartition::UEditableModifierToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 125 · prototype

```
UE_API void UE::MeshPartition::UEditableModifierToolTarget::CommitDynamicMesh(const Geometry::FDynamicMesh3 & InMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter implementation
```

<a id="sym-266705"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 129 · prototype

```
UE_API TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UEditableModifierToolTarget::GetBounds() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266350)

<a id="sym-266706"></a>

## UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 130 · prototype

```
UE_API TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::UEditableModifierToolTarget::GetModifiersToProcess() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266351)

<a id="sym-266707"></a>

## UE::MeshPartition::UModifierToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 141 · prototype

```
UE_API bool UE::MeshPartition::UModifierToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266353)

<a id="sym-266708"></a>

## UE::MeshPartition::UModifierToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 143 · prototype

```
UE_API UToolTarget * UE::MeshPartition::UModifierToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

[Разбор связанной реализации](symbols-0267.md#sym-266354)

<a id="sym-266709"></a>

## UE::MeshPartition::UEditableModifierToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 154 · prototype

```
UE_API bool UE::MeshPartition::UEditableModifierToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266355)

<a id="sym-266710"></a>

## UE::MeshPartition::UEditableModifierToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionModifierToolTarget.h, строка 156 · prototype

```
UE_API UToolTarget * UE::MeshPartition::UEditableModifierToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

[Разбор связанной реализации](symbols-0267.md#sym-266356)

<a id="sym-266711"></a>

## UE::MeshPartition::UMultiSectionToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 42 · prototype

```
void UE::MeshPartition::UMultiSectionToolTarget::Initialize(const TArray<TObjectPtr<MeshPartition::UMeshProviderModifier>> BaseSections)
```

[Разбор связанной реализации](symbols-0267.md#sym-266357)

<a id="sym-266712"></a>

## UE::MeshPartition::UMultiSectionToolTarget::IsValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 45 · prototype

```
UE_API bool UE::MeshPartition::UMultiSectionToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266362)

Комментарий исходника

```
UToolTarget
```

<a id="sym-266713"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 48 · prototype

```
UE_API Geometry::FDynamicMesh3 UE::MeshPartition::UMultiSectionToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266370)

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-266714"></a>

## UE::MeshPartition::UMultiSectionToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 51 · prototype

```
UE_API void UE::MeshPartition::UMultiSectionToolTarget::CommitDynamicMesh(const Geometry::FDynamicMesh3 & InMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

[Разбор связанной реализации](symbols-0267.md#sym-266371)

Комментарий исходника

```
IDynamicMeshCommitter implementation
```

<a id="sym-266715"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 55 · prototype

```
UE_API int32 UE::MeshPartition::UMultiSectionToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266372)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-266716"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 56 · prototype

```
UE_API UMaterialInterface * UE::MeshPartition::UMultiSectionToolTarget::GetMaterial(int32 InMaterialIndex) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266373)

<a id="sym-266717"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 57 · prototype

```
UE_API void UE::MeshPartition::UMultiSectionToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266374)

<a id="sym-266718"></a>

## UE::MeshPartition::UMultiSectionToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 58 · prototype

```
UE_API bool UE::MeshPartition::UMultiSectionToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

[Разбор связанной реализации](symbols-0267.md#sym-266375)

<a id="sym-266719"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 61 · prototype

```
UE_API UPrimitiveComponent * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerComponent() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266363)

Комментарий исходника

```
IPrimitiveComponentBackedTarget implementation
```

<a id="sym-266720"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerSceneComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 62 · prototype

```
UE_API USceneComponent * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerSceneComponent() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266364)

<a id="sym-266721"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetOwnerActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 63 · prototype

```
UE_API AActor * UE::MeshPartition::UMultiSectionToolTarget::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266365)

<a id="sym-266722"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 64 · prototype

```
UE_API void UE::MeshPartition::UMultiSectionToolTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266366)

<a id="sym-266723"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetWorldTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 65 · prototype

```
UE_API FTransform UE::MeshPartition::UMultiSectionToolTarget::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266368)

<a id="sym-266724"></a>

## UE::MeshPartition::UMultiSectionToolTarget::HitTestComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 66 · prototype

```
UE_API bool UE::MeshPartition::UMultiSectionToolTarget::HitTestComponent(const FRay & WorldRay,FHitResult & OutHit) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266369)

<a id="sym-266725"></a>

## UE::MeshPartition::UMultiSectionToolTarget::GetBaseSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 68 · function

```
const TArray<TWeakObjectPtr<MeshPartition::UMeshProviderModifier>> & UE::MeshPartition::UMultiSectionToolTarget::GetBaseSections() const
```

Границы Ctags · строки 68–68

```
68 Возвращает BaseSections
```

<a id="sym-266726"></a>

## UE::MeshPartition::UMultiSectionToolTarget::BuildMergedMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 71 · prototype

```
Geometry::FDynamicMesh3 UE::MeshPartition::UMultiSectionToolTarget::BuildMergedMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266358)

<a id="sym-266727"></a>

## UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 72 · prototype

```
void UE::MeshPartition::UMultiSectionToolTarget::SplitMeshesToSections(const Geometry::FDynamicMesh3 & InMesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266359)

<a id="sym-266728"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 87 · prototype

```
bool UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266376)

<a id="sym-266729"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 88 · prototype

```
UToolTarget * UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0267.md#sym-266377)

<a id="sym-266730"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 90 · prototype

```
int32 UE::MeshPartition::UMultiSectionToolTargetFactory::CanBuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WouldBeUsedOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266378)

<a id="sym-266731"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTargets

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 91 · prototype

```
TArray<UToolTarget * > UE::MeshPartition::UMultiSectionToolTargetFactory::BuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266379)

<a id="sym-266732"></a>

## UE::MeshPartition::UMultiSectionToolTargetFactory::BuildFirstTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionMultiSectionToolTarget.h, строка 92 · prototype

```
UToolTarget * UE::MeshPartition::UMultiSectionToolTargetFactory::BuildFirstTarget(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

[Разбор связанной реализации](symbols-0267.md#sym-266380)

<a id="sym-266733"></a>

## UE::MeshPartition::UPlaceModifierToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 48 · prototype

```
UE_API USingleSelectionMeshEditingTool * UE::MeshPartition::UPlaceModifierToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266381)

<a id="sym-266734"></a>

## UE::MeshPartition::UPlaceModifierToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 49 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UPlaceModifierToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266382)

<a id="sym-266735"></a>

## UE::MeshPartition::UPlaceModifierTool::UPlaceModifierTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 77 · prototype

```
UE_API UE::MeshPartition::UPlaceModifierTool::UPlaceModifierTool()
```

[Разбор связанной реализации](symbols-0267.md#sym-266383)

<a id="sym-266736"></a>

## UE::MeshPartition::UPlaceModifierTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 79 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266384)

<a id="sym-266737"></a>

## UE::MeshPartition::UPlaceModifierTool::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 80 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::Shutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266386)

<a id="sym-266738"></a>

## UE::MeshPartition::UPlaceModifierTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 82 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266387)

<a id="sym-266739"></a>

## UE::MeshPartition::UPlaceModifierTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 84 · function

```
bool UE::MeshPartition::UPlaceModifierTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-266740"></a>

## UE::MeshPartition::UPlaceModifierTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 85 · function

```
bool UE::MeshPartition::UPlaceModifierTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-266741"></a>

## UE::MeshPartition::UPlaceModifierTool::CanAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 86 · function

```
bool UE::MeshPartition::UPlaceModifierTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-266742"></a>

## UE::MeshPartition::UPlaceModifierTool::SetDefaultModifierType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 88 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::SetDefaultModifierType(int32 InModifierTypeID)
```

[Разбор связанной реализации](symbols-0267.md#sym-266388)

<a id="sym-266743"></a>

## UE::MeshPartition::UPlaceModifierTool::GetModifierToCreateClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 92 · prototype

```
UE_API TObjectPtr<UClass> UE::MeshPartition::UPlaceModifierTool::GetModifierToCreateClass()
```

[Разбор связанной реализации](symbols-0267.md#sym-266389)

<a id="sym-266744"></a>

## UE::MeshPartition::UPlaceModifierTool::SetupNewModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::SetupNewModifier(AActor *,MeshPartition::UModifierComponent *)
```

[Разбор связанной реализации](symbols-0267.md#sym-266390)

<a id="sym-266745"></a>

## UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionPlaceModifierTool.h, строка 94 · prototype

```
UE_API void UE::MeshPartition::UPlaceModifierTool::AssignToActiveLayer(MeshPartition::UModifierComponent *)
```

[Разбор связанной реализации](symbols-0267.md#sym-266392)

<a id="sym-266746"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 24 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionResectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266398)

<a id="sym-266747"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 25 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UE::MeshPartition::UMeshPartitionResectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266399)

<a id="sym-266748"></a>

## UE::MeshPartition::UMeshPartitionResectionToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 26 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UMeshPartitionResectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266397)

<a id="sym-266749"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 59 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionResectionTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266400)

<a id="sym-266750"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 60 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionResectionTool::OnShutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266404)

<a id="sym-266751"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::GetPreferredShutdownType

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 68 · function

```
EToolShutdownType UE::MeshPartition::UMeshPartitionResectionTool::GetPreferredShutdownType(EToolShutdownReason,EToolShutdownType) const
```

AST · строки 68–68

```
68 Возвращает EToolShutdownType::Cancel
```

<a id="sym-266752"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 70 · function

```
bool UE::MeshPartition::UMeshPartitionResectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-266753"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 71 · function

```
bool UE::MeshPartition::UMeshPartitionResectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-266754"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 72 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionResectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0267.md#sym-266402)

<a id="sym-266755"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::Resection

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 76 · prototype

```
void UE::MeshPartition::UMeshPartitionResectionTool::Resection()
```

[Разбор связанной реализации](symbols-0267.md#sym-266405)

<a id="sym-266756"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 77 · prototype

```
void UE::MeshPartition::UMeshPartitionResectionTool::CreateOrUpdatePreviewGeometry()
```

[Разбор связанной реализации](symbols-0267.md#sym-266403)

<a id="sym-266757"></a>

## UE::MeshPartition::UMeshPartitionResectionTool::GetClampedSectionLayout

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionResectionTool.h, строка 80 · function

```
FIntVector UE::MeshPartition::UMeshPartitionResectionTool::GetClampedSectionLayout() const
```

AST · строки 80–83

```
82 Возвращает Properties->SectionLayout.ComponentMax(FIntVector(1))
```

<a id="sym-266758"></a>

## UE::MeshPartition::USectionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSectionToolTarget.h, строка 30 · prototype

```
UE_API void UE::MeshPartition::USectionToolTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266409)

Комментарий исходника

```
IPrimitiveComponentBackedTarget
```

<a id="sym-266759"></a>

## UE::MeshPartition::USectionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSectionToolTarget.h, строка 45 · prototype

```
UE_API bool UE::MeshPartition::USectionToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InTargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266411)

<a id="sym-266760"></a>

## UE::MeshPartition::USectionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSectionToolTarget.h, строка 47 · prototype

```
UE_API UToolTarget * UE::MeshPartition::USectionToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InTargetTypeInfo)
```

[Разбор связанной реализации](symbols-0267.md#sym-266412)

<a id="sym-266761"></a>

## UE::MeshPartition::USplitToolBuilder::CreateNewTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 22 · prototype

```
UE_API UMeshSurfacePointTool * UE::MeshPartition::USplitToolBuilder::CreateNewTool(const FToolBuilderState & InSceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266413)

<a id="sym-266762"></a>

## UE::MeshPartition::USplitToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 24 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::USplitToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266414)

<a id="sym-266763"></a>

## UE::MeshPartition::USplitTool::USplitTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 36 · prototype

```
UE_API UE::MeshPartition::USplitTool::USplitTool()
```

[Разбор связанной реализации](symbols-0267.md#sym-266415)

<a id="sym-266764"></a>

## UE::MeshPartition::USplitTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 38 · prototype

```
UE_API void UE::MeshPartition::USplitTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266416)

<a id="sym-266765"></a>

## UE::MeshPartition::USplitTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 40 · prototype

```
UE_API void UE::MeshPartition::USplitTool::OnShutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266417)

<a id="sym-266766"></a>

## UE::MeshPartition::USplitTool::ApplyAction

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 42 · function

```
void UE::MeshPartition::USplitTool::ApplyAction(EMeshSelectionToolActions InActionType)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-266767"></a>

## UE::MeshPartition::USplitTool::SeparateSelectedTriangles

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionSplitTool.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::USplitTool::SeparateSelectedTriangles()
```

[Разбор связанной реализации](symbols-0267.md#sym-266418)

<a id="sym-266768"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 15 · prototype

```
PREDECLARE_GEOMETRY(struct FGroupTopologySelection)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-266769"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 16 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-266770"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 17 · prototype

```
PREDECLARE_GEOMETRY(class FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-266771"></a>

## UE::MeshPartition::UStitchToolBuilder::BuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 35 · prototype

```
UE_API UInteractiveTool * UE::MeshPartition::UStitchToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266419)

<a id="sym-266772"></a>

## UE::MeshPartition::UStitchToolBuilder::CanBuildTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 36 · prototype

```
UE_API bool UE::MeshPartition::UStitchToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266421)

<a id="sym-266773"></a>

## UE::MeshPartition::UStitchToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 39 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UStitchToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266423)

Комментарий исходника

```
Returns the tool target type requirements for the target MegaMesh for this tool.
```

<a id="sym-266774"></a>

## UE::MeshPartition::UStitchToolBuilder::GetStitchableTargetRequirements

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 41 · prototype

```
UE_API const FToolTargetTypeRequirements & UE::MeshPartition::UStitchToolBuilder::GetStitchableTargetRequirements() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266424)

Комментарий исходника

```
Returns the tool target type requirements for meshes that are stitchable into the target MegaMesh.
```

<a id="sym-266775"></a>

## UE::MeshPartition::UStitchToolActions::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 60 · function

```
void UE::MeshPartition::UStitchToolActions::Initialize(MeshPartition::UStitchTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-266776"></a>

## UE::MeshPartition::UStitchToolActions::PostAction

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 62 · prototype

```
UE_API void UE::MeshPartition::UStitchToolActions::PostAction(MeshPartition::EStitchToolActions InAction)
```

[Разбор связанной реализации](symbols-0267.md#sym-266425)

<a id="sym-266777"></a>

## UE::MeshPartition::UStitchToolActions::Weld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 65 · prototype

```
UE_API void UE::MeshPartition::UStitchToolActions::Weld()
```

[Разбор связанной реализации](symbols-0267.md#sym-266426)

<a id="sym-266778"></a>

## UE::MeshPartition::UStitchToolActions::FillHole

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 68 · prototype

```
UE_API void UE::MeshPartition::UStitchToolActions::FillHole()
```

[Разбор связанной реализации](symbols-0267.md#sym-266427)

<a id="sym-266779"></a>

## UE::MeshPartition::FStitchToolMeshChange::FStitchToolMeshChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 74 · function

```
UE::MeshPartition::FStitchToolMeshChange::FStitchToolMeshChange(TUniquePtr<UE::Geometry::FDynamicMeshChange> MeshChangeIn)
```

AST · строки 74–76

```
75 Инициализирует — : MeshChange(MoveTemp(MeshChangeIn))
76 Пустое тело функции.
```

<a id="sym-266780"></a>

## UE::MeshPartition::FStitchToolMeshChange::Apply

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 78 · prototype

```
UE_API void UE::MeshPartition::FStitchToolMeshChange::Apply(UObject * InObject)
```

[Разбор связанной реализации](symbols-0267.md#sym-266428)

<a id="sym-266781"></a>

## UE::MeshPartition::FStitchToolMeshChange::Revert

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 79 · prototype

```
UE_API void UE::MeshPartition::FStitchToolMeshChange::Revert(UObject * InObject)
```

[Разбор связанной реализации](symbols-0267.md#sym-266429)

<a id="sym-266782"></a>

## UE::MeshPartition::FStitchToolMeshChange::ToString

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 80 · function

```
FString UE::MeshPartition::FStitchToolMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "MeshPartition::FStitchToolMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает TEXT("MeshPartition::FStitchToolMeshChange")
```

<a id="sym-266783"></a>

## UE::MeshPartition::UStitchTool::Setup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::Setup()
```

[Разбор связанной реализации](symbols-0267.md#sym-266430)

<a id="sym-266784"></a>

## UE::MeshPartition::UStitchTool::OnShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 91 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::OnShutdown(EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0267.md#sym-266435)

<a id="sym-266785"></a>

## UE::MeshPartition::UStitchTool::OnTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 92 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::OnTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0267.md#sym-266436)

<a id="sym-266786"></a>

## UE::MeshPartition::UStitchTool::Render

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::Render(IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-0267.md#sym-266437)

<a id="sym-266787"></a>

## UE::MeshPartition::UStitchTool::HasCancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 95 · function

```
bool UE::MeshPartition::UStitchTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-266788"></a>

## UE::MeshPartition::UStitchTool::HasAccept

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 96 · function

```
bool UE::MeshPartition::UStitchTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-266789"></a>

## UE::MeshPartition::UStitchTool::RequestAction

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 98 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::RequestAction(MeshPartition::EStitchToolActions InAction)
```

[Разбор связанной реализации](symbols-0267.md#sym-266438)

<a id="sym-266790"></a>

## UE::MeshPartition::UStitchTool::GetSpatial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 100 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 & UE::MeshPartition::UStitchTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0267.md#sym-266439)

<a id="sym-266791"></a>

## UE::MeshPartition::UStitchTool::OnSelectionModifiedEvent

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 102 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::OnSelectionModifiedEvent()
```

[Разбор связанной реализации](symbols-0267.md#sym-266440)

<a id="sym-266792"></a>

## UE::MeshPartition::UStitchTool::UpdateFromCurrentMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 104 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::UpdateFromCurrentMesh(bool bUpdateTopology)
```

[Разбор связанной реализации](symbols-0267.md#sym-266446)

<a id="sym-266793"></a>

## UE::MeshPartition::UStitchTool::SetTargetToStitch

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 106 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::SetTargetToStitch(UToolTarget * InTargetToStitch)
```

[Разбор связанной реализации](symbols-0267.md#sym-266447)

<a id="sym-266794"></a>

## UE::MeshPartition::UStitchTool::ApplyWeld

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 109 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::ApplyWeld()
```

[Разбор связанной реализации](symbols-0267.md#sym-266441)

<a id="sym-266795"></a>

## UE::MeshPartition::UStitchTool::ApplyFillHole

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 110 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::ApplyFillHole()
```

[Разбор связанной реализации](symbols-0267.md#sym-266442)

<a id="sym-266796"></a>

## UE::MeshPartition::UStitchTool::BeginMeshFaceEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 112 · prototype

```
UE_API bool UE::MeshPartition::UStitchTool::BeginMeshFaceEditChange()
```

[Разбор связанной реализации](symbols-0267.md#sym-266443)

<a id="sym-266797"></a>

## UE::MeshPartition::UStitchTool::BeginMeshEdgeEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 113 · prototype

```
UE_API bool UE::MeshPartition::UStitchTool::BeginMeshEdgeEditChange()
```

[Разбор связанной реализации](symbols-0267.md#sym-266444)

<a id="sym-266798"></a>

## UE::MeshPartition::UStitchTool::EmitCurrentMeshChangeAndUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionStitchTool.h, строка 114 · prototype

```
UE_API void UE::MeshPartition::UStitchTool::EmitCurrentMeshChangeAndUpdate(const FText & InTransactionLabel,TUniquePtr<UE::Geometry::FDynamicMeshChange> InMeshChange)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 419](symbols-0267.md#sym-266441) · [строка 464](symbols-0267.md#sym-266442)

<a id="sym-266799"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 38 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionToolTarget::Initialize(UMeshPartitionEditorComponent * InEditorComponent)
```

[Разбор связанной реализации](symbols-0267.md#sym-266456)

<a id="sym-266800"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 41 · prototype

```
UE_API Geometry::FDynamicMesh3 UE::MeshPartition::UMeshPartitionToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266459)

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-266801"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::CommitDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionToolTarget::CommitDynamicMesh(const Geometry::FDynamicMesh3 & InMesh,const FDynamicMeshCommitInfo & InCommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter implementation
```

<a id="sym-266802"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 48 · prototype

```
UE_API int32 UE::MeshPartition::UMeshPartitionToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266461)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-266803"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 49 · prototype

```
UE_API UMaterialInterface * UE::MeshPartition::UMeshPartitionToolTarget::GetMaterial(int32 InMaterialIndex) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266462)

<a id="sym-266804"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetMaterialSet

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 50 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionToolTarget::GetMaterialSet(FComponentMaterialSet & OutMaterialSet,bool bInPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266463)

<a id="sym-266805"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::CommitMaterialSetUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 51 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & InMaterialSet,bool bInApplyToAsset)
```

[Разбор связанной реализации](symbols-0267.md#sym-266464)

<a id="sym-266806"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 54 · prototype

```
UE_API UBodySetup * UE::MeshPartition::UMeshPartitionToolTarget::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266465)

Комментарий исходника

```
IPhysicsDataSource implementation
```

<a id="sym-266807"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetComplexCollisionProvider

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 55 · prototype

```
UE_API IInterface_CollisionDataProvider * UE::MeshPartition::UMeshPartitionToolTarget::GetComplexCollisionProvider() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266466)

<a id="sym-266808"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SetOwnerVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 58 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionToolTarget::SetOwnerVisibility(bool bInVisible) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266467)

Комментарий исходника

```
UPrimitiveComponentToolTarget
```

<a id="sym-266809"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::GetWorldTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 59 · prototype

```
UE_API FTransform UE::MeshPartition::UMeshPartitionToolTarget::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266458)

<a id="sym-266810"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::BuildMergedMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 62 · prototype

```
UE_API Geometry::FDynamicMesh3 UE::MeshPartition::UMeshPartitionToolTarget::BuildMergedMesh()
```

[Разбор связанной реализации](symbols-0267.md#sym-266468)

<a id="sym-266811"></a>

## UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 63 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionToolTarget::SplitMeshesToSections(const Geometry::FDynamicMesh3 & InMesh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-0267.md#sym-266460)

<a id="sym-266812"></a>

## UE::MeshPartition::UMeshPartitionToolTargetFactory::CanBuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 80 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionToolTargetFactory::CanBuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266472)

<a id="sym-266813"></a>

## UE::MeshPartition::UMeshPartitionToolTargetFactory::BuildTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionModelingToolset/Public/MeshPartitionToolTarget.h, строка 82 · prototype

```
UE_API UToolTarget * UE::MeshPartition::UMeshPartitionToolTargetFactory::BuildTarget(UObject * InSourceObject,const FToolTargetTypeRequirements & InRequirements)
```

[Разбор связанной реализации](symbols-0267.md#sym-266473)

<a id="sym-266814"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::FBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 20 · function

```
UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::FBackgroundOp(const FName & InOperationName)
```

AST · строки 20–20

```
20 Инициализирует — : MeshPartition::IModifierBackgroundOp(InOperationName)
20 Пустое тело функции.
```

<a id="sym-266815"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 33 · prototype

```
void UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266820)

<a id="sym-266816"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 34 · prototype

```
void UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceDesc) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266821)

<a id="sym-266817"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 38 · function

```
FGuid UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetCodeVersionKey()
```

AST · строки 38–42

```
40 Объявляет — static FGuid VersionKey(TEXT("2472f4fa-a90b-459b-97a4-65f0779dd072"));
41 Возвращает VersionKey
```

<a id="sym-266818"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::DisableDDCWrite

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 46 · function

```
bool UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::DisableDDCWrite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-266819"></a>

## UE::MeshPartition::ULakeModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 51 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::ULakeModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

AST · строки 51–87

```
53 Объявляет — using namespace MegaMeshLakeModifierLocals;
55 Если (!IsEnabled())
57   Возвращает nullptr
60 Объявляет — const UWaterSplineComponent* SplineComp = GetWaterSpline();
61 Если (!ensure(SplineComp != nullptr && SplineComp->GetNumberOfSplineSegments() >= 3))
63   Возвращает nullptr
66 Объявляет — const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent();
68 Объявляет — TSharedPtr<MegaMeshLakeModifierLocals::FBackgroundOp> Op = MakeShared<MegaMeshLakeModifierLocals::FBackgroundOp>(GetFName());
69 Записывает в Op->GlobalBounds значение ComputeCombinedBounds()
70 Записывает в Op->MaxZDistance значение MaxZDistance
72 Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(10.f), Op->LakeVertices)
74 Если (ensure(Op->LakeVertices.Num() > 2 && Op->LakeVertices[0] == Op->LakeVertices.Last()))
76   Вызывает Op->LakeVertices.Pop()
79 Записывает в Op->ChannelDepth значение WaterBodyComponent->GetChannelDepth()
80 Записывает в Op->WaterBodyComponentLocation значение GetWaterBodyComponent()->GetComponentLocation()
81 Записывает в Op->WaterHeightmapSettings значение WaterBodyComponent->WaterHeightmapSettings
82 Записывает в Op->WeightmapSettings значение WaterBodyComponent->GetLayerWeightmapSettings()
83 Вызывает Op->WeightmapSettings.Remove(FName())
84 Записывает в Op->CurveSettings значение WaterBodyComponent->CurveSettings
86 Возвращает Op
```

<a id="sym-266820"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 89 · function

```
void UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

Границы Ctags · строки 89–96

```
91 Вызывает AddDefaultInstanceIfIntersects(GlobalBounds, InBounds, OutInstanceInfos)
92 Если (!OutInstanceInfos.IsEmpty())
94   Вызывает MeshPartition::ULakeModifier::RegisterWaterWeightmaps(WeightmapSettings, OutInstanceInfos.Last())
```

<a id="sym-266821"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 98 · function

```
void UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceDesc) const
```

Границы Ctags · строки 98–146

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::ULakeModifier::ApplyModifications)
102 Объявляет — using namespace Geometry;
105 Объявляет — FPolygon2d LakePolygon;
109 Перебор — for (const FVector3d& Vertex : LakeVertices)
111   Вызывает LakePolygon.AppendVertex(FVector2d(InTransform.InverseTransformPosition(Vertex)))
114 Объявляет — const float LakeHeight = InTransform.InverseTransformPosition(WaterBodyComponentLocation).Z;
116 Вызывает ParallelFor(InMeshView.VertexCount(), [&](int VertexIndex) { FVector3d MeshVertex = InMeshView.GetVertexPos(VertexIndex); const bool bIsInside = LakePolygon.Contains(FVector2d(MeshVertex)); const double Distance = FMath::Sqrt(LakePolygon.DistanceSquared(FVector2d(MeshVertex))); if ((MeshVertex.Z - LakeHeight) > MaxZDistance) { return; } float InternalWaterWeight = InMeshView.GetVertexAttributeWeight(MeshPartition::ULakeModifier::InternalWaterWeightChannelName, VertexIndex); const float NewVertexHeight = MeshPartition::ULakeModifier::CalculateVertexFalloffHeight( InternalWaterWeight, bIsInside, LakeHeight, Distance, ChannelDepth, MeshVertex.Z, WaterHeightmapSettings, CurveSettings); InMeshView.SetVertexAttributeWeight(MeshPartition::ULakeModifier::InternalWaterWeightChannelName, VertexIndex, InternalWaterWeight); for (const TPair<FName, FWaterBodyWeightmapSettings>& NameWt : WeightmapSettings) { const float ExistingWeight = InMeshView.GetVertexAttributeWeight(NameWt.Key, VertexIndex); // Exclusively use max blend for now. This is to alleviate problems with overlapping water bodies overwriting the weight data of others. const float NewWeight = FMath::Max(ExistingWeight, MeshPartition::ULakeModifier::CalculateVertexWeight(bIsInside, Distance, NameWt.Value)); InMeshView.SetVertexAttributeWeight(NameWt.Key, VertexIndex, NewWeight); } MeshVertex.Z = NewVertexHeight; InMeshView.SetVertexPos(VertexIndex, MeshVertex); })
```

<a id="sym-266822"></a>

## UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications::__anon1b1ae2530102

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 117 · function

```
UE::MeshPartition::MegaMeshLakeModifierLocals::FBackgroundOp::ApplyModifications::__anon1b1ae2530102(int VertexIndex)
```

Лямбда AST · строки 117–145

```
116 Захват лямбды — [&]
118 Объявляет — FVector3d MeshVertex = InMeshView.GetVertexPos(VertexIndex);
119 Объявляет — const bool bIsInside = LakePolygon.Contains(FVector2d(MeshVertex));
120 Объявляет — const double Distance = FMath::Sqrt(LakePolygon.DistanceSquared(FVector2d(MeshVertex)));
122 Если ((MeshVertex.Z - LakeHeight) > MaxZDistance)
124   Завершает вызов без значения
127 Объявляет — float InternalWaterWeight = InMeshView.GetVertexAttributeWeight(MeshPartition::ULakeModifier::InternalWaterWeightChannelName, VertexIndex);
129 Объявляет — const float NewVertexHeight = MeshPartition::ULakeModifier::CalculateVertexFalloffHeight( InternalWaterWeight, bIsInside, LakeHeight, Distance, ChannelDepth, MeshVertex.Z, WaterHeightmapSettings, CurveSettings);
133 Вызывает InMeshView.SetVertexAttributeWeight(MeshPartition::ULakeModifier::InternalWaterWeightChannelName, VertexIndex, InternalWaterWeight)
135 Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& NameWt : WeightmapSettings)
137   Объявляет — const float ExistingWeight = InMeshView.GetVertexAttributeWeight(NameWt.Key, VertexIndex);
139   Объявляет — const float NewWeight = FMath::Max(ExistingWeight, MeshPartition::ULakeModifier::CalculateVertexWeight(bIsInside, Distance, NameWt.Value));
140   Вызывает InMeshView.SetVertexAttributeWeight(NameWt.Key, VertexIndex, NewWeight)
143 Записывает в MeshVertex.Z значение NewVertexHeight
144 Вызывает InMeshView.SetVertexPos(VertexIndex, MeshVertex)
```

<a id="sym-266823"></a>

## UE::MeshPartition::ULakeModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.cpp, строка 148 · function

```
FGuid UE::MeshPartition::ULakeModifier::GetCodeVersionKey() const
```

Возвращает результат MegaMeshLakeModifierLocals::FBackgroundOp::GetCodeVersionKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает MegaMeshLakeModifierLocals::FBackgroundOp::GetCodeVersionKey()
```

<a id="sym-266824"></a>

## UE::MeshPartition::ULakeModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.h, строка 31 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::ULakeModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266819)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-266825"></a>

## UE::MeshPartition::ULakeModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionLakeModifier.h, строка 32 · prototype

```
UE_API FGuid UE::MeshPartition::ULakeModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266823)

<a id="sym-266826"></a>

## UE::MeshPartition::UOceanModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionOceanModifier.cpp, строка 8 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UOceanModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 8–11

```
10 Возвращает nullptr
```

<a id="sym-266827"></a>

## UE::MeshPartition::UOceanModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionOceanModifier.h, строка 18 · prototype

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UOceanModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266826)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-266828"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::FBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 20 · function

```
UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::FBackgroundOp(const FName & InOperationName)
```

AST · строки 20–20

```
20 Инициализирует — : MeshPartition::IModifierBackgroundOp(InOperationName)
20 Пустое тело функции.
```

<a id="sym-266829"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 38 · prototype

```
void UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266843)

<a id="sym-266830"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 39 · prototype

```
void UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceDesc) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266844)

<a id="sym-266831"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 43 · function

```
FGuid UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetCodeVersionKey()
```

AST · строки 43–47

```
45 Объявляет — static FGuid VersionKey(TEXT("e766a935-fe59-4997-a2e1-0d33f983ae89"));
46 Возвращает VersionKey
```

<a id="sym-266832"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::DisableDDCWrite

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 51 · function

```
bool UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::DisableDDCWrite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-266833"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetRightVectorAtDistanceAlongSpline

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 55 · function

```
FVector UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetRightVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 55–59

```
57 Объявляет — const float Param = SplineCurves.ReparamTable.Eval(Distance, 0.0f);
58 Возвращает GetRightVectorAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-266834"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetRightVectorAtSplineInputKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 60 · function

```
FVector UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetRightVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 60–71

```
62 Объявляет — const FQuat Quat = GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local);
63 Объявляет — FVector RightVector = Quat.RotateVector(FVector::RightVector);
65 Если (CoordinateSpace == ESplineCoordinateSpace::World)
67   Записывает в RightVector значение SplineComponentTransform.TransformVectorNoScale(RightVector)
70 Возвращает RightVector
```

<a id="sym-266835"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetQuaternionAtSplineInputKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 72 · function

```
FQuat UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 72–88

```
74 Объявляет — FQuat Quat = SplineCurves.Rotation.Eval(InKey, FQuat::Identity);
75 Вызывает Quat.Normalize()
77 Объявляет — const FVector Direction = SplineCurves.Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal();
78 Объявляет — const FVector UpVector = Quat.RotateVector(SplineDefaultUpVector);
80 Объявляет — FQuat Rot = (FRotationMatrix::MakeFromXZ(Direction, UpVector)).ToQuat();
82 Если (CoordinateSpace == ESplineCoordinateSpace::World)
84   Записывает в Rot значение SplineComponentTransform.GetRotation() * Rot
87 Возвращает Rot
```

<a id="sym-266836"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::FindInputKeyClosestToWorldLocation

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 89 · function

```
float UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 89–94

```
91 Объявляет — const FVector LocalLocation = SplineComponentTransform.InverseTransformPosition(WorldLocation);
92 Объявляет — float Dummy;
93 Возвращает SplineCurves.Position.FindNearest(LocalLocation, Dummy)
```

<a id="sym-266837"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetLocationAtSplineInputKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 95 · function

```
FVector UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 95–105

```
97 Объявляет — FVector Location = SplineCurves.Position.Eval(InKey, FVector::ZeroVector);
99 Если (CoordinateSpace == ESplineCoordinateSpace::World)
101   Записывает в Location значение SplineComponentTransform.TransformPosition(Location)
104 Возвращает Location
```

<a id="sym-266838"></a>

## UE::MeshPartition::URiverModifier::URiverModifier

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 109 · function

```
UE::MeshPartition::URiverModifier::URiverModifier()
```

Передаёт управление MeshPartition::UModifierComponent::SetPriority с аргументами 1.. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает MeshPartition::UModifierComponent::SetPriority(1.)
```

<a id="sym-266839"></a>

## UE::MeshPartition::URiverModifier::ComputeBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 114 · function

```
TArray<FBox> UE::MeshPartition::URiverModifier::ComputeBounds() const
```

AST · строки 114–148

```
116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::URiverModifier::ComputeBounds)
118 Объявляет — TArray<FBox> Boxes;
120 Если (const UWaterSplineComponent* SplineComp = GetWaterSpline())
122   Если (const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent())
124     Если (const UWaterSplineMetadata* WaterSplineMetadata = WaterBodyComponent->GetWaterSplineMetadata())
126       Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = WaterBodyComponent->GetWaterHeightmapSettings();
127       Объявляет — const float Falloff = HeightmapSettings.FalloffSettings.FalloffWidth;
128       Объявляет — const float EdgeOffset = HeightmapSettings.FalloffSettings.EdgeOffset;
130       Объявляет — auto GetWidthForDistanceAlongSpline = [&](float DistanceAlongSpline) { const float Key = SplineComp->GetInputKeyValueAtDistanceAlongSpline(DistanceAlongSpline); const float HalfWidth = Falloff + EdgeOffset + WaterSplineMetadata->RiverWidth.Eval(Key); return HalfWidth; };
137       Объявляет — auto GetHeightForDistanceAlongSpline = [this](float) { return MaxZDistance; };
142       Записывает в Boxes значение Utils::CollectBoundingBoxesForSpline(SplineComp, GetWidthForDistanceAlongSpline, GetHeightForDistanceAlongSpline, FMath::Square(500.))
147 Возвращает Boxes
```

<a id="sym-266840"></a>

## UE::MeshPartition::URiverModifier::ComputeBounds::__anona7753e7e0102

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 131 · function

```
UE::MeshPartition::URiverModifier::ComputeBounds::__anona7753e7e0102(float DistanceAlongSpline)
```

Лямбда AST · строки 131–135

```
130 Захват лямбды — [&]
132 Объявляет — const float Key = SplineComp->GetInputKeyValueAtDistanceAlongSpline(DistanceAlongSpline);
133 Объявляет — const float HalfWidth = Falloff + EdgeOffset + WaterSplineMetadata->RiverWidth.Eval(Key);
134 Возвращает HalfWidth
```

<a id="sym-266841"></a>

## UE::MeshPartition::URiverModifier::ComputeBounds::__anona7753e7e0202

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 138 · function

```
UE::MeshPartition::URiverModifier::ComputeBounds::__anona7753e7e0202(float)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Возвращает MaxZDistance
```

<a id="sym-266842"></a>

## UE::MeshPartition::URiverModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 151 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::URiverModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

AST · строки 151–190

```
153 Объявляет — using namespace MegaMeshRiverModifierLocals;
155 Если (!IsEnabled())
157   Возвращает nullptr
160 Объявляет — const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent();
161 Если (!ensure(WaterBodyComponent))
163   Возвращает nullptr
166 Объявляет — const UWaterSplineComponent* SplineComp = GetWaterSpline();
167 Объявляет — const UWaterSplineMetadata* WaterSplineMetadata = WaterBodyComponent->GetWaterSplineMetadata();
169 Если (!ensure(SplineComp != nullptr && WaterSplineMetadata != nullptr && SplineComp->GetNumberOfSplineSegments() >= 1))
171   Возвращает nullptr
174 Объявляет — TSharedPtr<MegaMeshRiverModifierLocals::FBackgroundOp> Op = MakeShared<MegaMeshRiverModifierLocals::FBackgroundOp>(GetFName());
175 Записывает в Op->GlobalBounds значение ComputeCombinedBounds()
176 Записывает в Op->MaxZDistance значение MaxZDistance
177 Записывает в Op->SplineComponentTransform значение SplineComp->GetComponentTransform()
178 Записывает в Op->SplineDefaultUpVector значение SplineComp->DefaultUpVector
179 Вызывает SplineComp->ConvertSplineToPolyLineWithDistances(ESplineCoordinateSpace::Local, FMath::Square(10.f), Op->RiverSplinePoints, Op->Distances)
180 Записывает в Op->SplineCurves значение SplineComp->GetSplineCurves()
182 Записывает в Op->WeightmapSettings значение WaterBodyComponent->GetLayerWeightmapSettings()
183 Вызывает Op->WeightmapSettings.Remove(FName())
184 Записывает в Op->WaterHeightmapSettings значение WaterBodyComponent->WaterHeightmapSettings
185 Записывает в Op->CurveSettings значение WaterBodyComponent->CurveSettings
186 Записывает в Op->RiverWidth значение WaterSplineMetadata->RiverWidth
187 Записывает в Op->Depth значение WaterSplineMetadata->Depth
189 Возвращает Op
```

<a id="sym-266843"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 192 · function

```
void UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

Границы Ctags · строки 192–199

```
194 Вызывает AddDefaultInstanceIfIntersects(GlobalBounds, InBounds, OutInstanceInfos)
195 Если (!OutInstanceInfos.IsEmpty())
197   Вызывает URiverModifier::RegisterWaterWeightmaps(WeightmapSettings, OutInstanceInfos.Last())
```

<a id="sym-266844"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 201 · function

```
void UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceDesc) const
```

Границы Ctags · строки 201–279

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::URiverModifier::ApplyModifications)
205 Объявляет — using namespace Geometry;
208 Объявляет — FPolygon2d RiverPolygon;
210 Объявляет — const FTransform3d SplineToMeshLocal = InTransform.Inverse() * SplineComponentTransform;
212 Операция — enum class EDirectionToAdd : int32 { Left = 1, Right = -1, }
218 Объявляет — auto AddVertexForIndex = [&](int SplinePointIndex, EDirectionToAdd DirectionToAdd) { const float DistanceAlongSpline = Distances[SplinePointIndex]; const FVector3d Pos = RiverSplinePoints[SplinePointIndex]; const FVector Normal = GetRightVectorAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local); const float Key = SplineCurves.ReparamTable.Eval(DistanceAlongSpline, 0.f); const float HalfWidth = RiverWidth.Eval(Key) / 2.; const FVector3d Vertex = SplineToMeshLocal.TransformPosition(Pos + Normal * HalfWidth * static_cast<int32>(DirectionToAdd)); RiverPolygon.AppendVertex(FVector2d(Vertex)); };
234 Цикл — for (int SplinePointIndex = 0; SplinePointIndex < Distances.Num(); ++SplinePointIndex)
236   Вызывает AddVertexForIndex(SplinePointIndex, EDirectionToAdd::Left)
238 Цикл — for (int SplinePointIndex = Distances.Num() - 1; SplinePointIndex >= 0; --SplinePointIndex)
240   Вызывает AddVertexForIndex(SplinePointIndex, EDirectionToAdd::Right)
245 Вызывает ParallelFor(InMeshView.VertexCount(), [&](int VertexIndex) { FVector3d MeshVertex = InMeshView.GetVertexPos(VertexIndex); const bool bIsInside = RiverPolygon.Contains(FVector2d(MeshVertex)); const double Distance = FMath::Sqrt(RiverPolygon.DistanceSquared(FVector2d(MeshVertex))); const float SplineInputKey = FindInputKeyClosestToWorldLocation(InTransform.TransformPosition(MeshVertex)); const float RiverHeight = InTransform.InverseTransformPosition(GetLocationAtSplineInputKey(SplineInputKey, ESplineCoordinateSpace::World)).Z; const float TargetDepth = Depth.Eval(SplineInputKey); if ((MeshVertex.Z - RiverHeight) > MaxZDistance) { return; } float InternalWaterWeight = InMeshView.GetVertexAttributeWeight(MeshPartition::URiverModifier::InternalWaterWeightChannelName, VertexIndex); const float NewVertexHeight = URiverModifier::CalculateVertexFalloffHeight( InternalWaterWeight, bIsInside, RiverHeight, Distance, TargetDepth, MeshVertex.Z, WaterHeightmapSettings, CurveSettings); InMeshView.SetVertexAttributeWeight(MeshPartition::URiverModifier::InternalWaterWeightChannelName, VertexIndex, InternalWaterWeight); for (const TPair<FName, FWaterBodyWeightmapSettings>& NameWt : WeightmapSettings) { const float ExistingWeight = InMeshView.GetVertexAttributeWeight(NameWt.Key, VertexIndex); // Exclusively use max blend for now. This is to alleviate problems with overlapping water bodies overwriting the weight data of others. const float NewWeight = FMath::Max(ExistingWeight, MeshPartition::URiverModifier::CalculateVertexWeight(bIsInside, Distance, NameWt.Value)); InMeshView.SetVertexAttributeWeight(NameWt.Key, VertexIndex, NewWeight); } MeshVertex.Z = NewVertexHeight; InMeshView.SetVertexPos(VertexIndex, MeshVertex); })
```

<a id="sym-266845"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications::__anona7753e7e0302

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 219 · function

```
UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications::__anona7753e7e0302(int SplinePointIndex, EDirectionToAdd DirectionToAdd)
```

Лямбда AST · строки 219–230

```
218 Захват лямбды — [&]
220 Объявляет — const float DistanceAlongSpline = Distances[SplinePointIndex];
221 Объявляет — const FVector3d Pos = RiverSplinePoints[SplinePointIndex];
223 Объявляет — const FVector Normal = GetRightVectorAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local);
225 Объявляет — const float Key = SplineCurves.ReparamTable.Eval(DistanceAlongSpline, 0.f);
226 Объявляет — const float HalfWidth = RiverWidth.Eval(Key) / 2.;
228 Объявляет — const FVector3d Vertex = SplineToMeshLocal.TransformPosition(Pos + Normal * HalfWidth * static_cast<int32>(DirectionToAdd));
229 Вызывает RiverPolygon.AppendVertex(FVector2d(Vertex))
```

<a id="sym-266846"></a>

## UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications::__anona7753e7e0402

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 246 · function

```
UE::MeshPartition::MegaMeshRiverModifierLocals::FBackgroundOp::ApplyModifications::__anona7753e7e0402(int VertexIndex)
```

Лямбда AST · строки 246–278

```
245 Захват лямбды — [&]
247 Объявляет — FVector3d MeshVertex = InMeshView.GetVertexPos(VertexIndex);
248 Объявляет — const bool bIsInside = RiverPolygon.Contains(FVector2d(MeshVertex));
249 Объявляет — const double Distance = FMath::Sqrt(RiverPolygon.DistanceSquared(FVector2d(MeshVertex)));
251 Объявляет — const float SplineInputKey = FindInputKeyClosestToWorldLocation(InTransform.TransformPosition(MeshVertex));
252 Объявляет — const float RiverHeight = InTransform.InverseTransformPosition(GetLocationAtSplineInputKey(SplineInputKey, ESplineCoordinateSpace::World)).Z;
253 Объявляет — const float TargetDepth = Depth.Eval(SplineInputKey);
255 Если ((MeshVertex.Z - RiverHeight) > MaxZDistance)
257   Завершает вызов без значения
260 Объявляет — float InternalWaterWeight = InMeshView.GetVertexAttributeWeight(MeshPartition::URiverModifier::InternalWaterWeightChannelName, VertexIndex);
262 Объявляет — const float NewVertexHeight = URiverModifier::CalculateVertexFalloffHeight( InternalWaterWeight, bIsInside, RiverHeight, Distance, TargetDepth, MeshVertex.Z, WaterHeightmapSettings, CurveSettings);
266 Вызывает InMeshView.SetVertexAttributeWeight(MeshPartition::URiverModifier::InternalWaterWeightChannelName, VertexIndex, InternalWaterWeight)
268 Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& NameWt : WeightmapSettings)
270   Объявляет — const float ExistingWeight = InMeshView.GetVertexAttributeWeight(NameWt.Key, VertexIndex);
272   Объявляет — const float NewWeight = FMath::Max(ExistingWeight, MeshPartition::URiverModifier::CalculateVertexWeight(bIsInside, Distance, NameWt.Value));
273   Вызывает InMeshView.SetVertexAttributeWeight(NameWt.Key, VertexIndex, NewWeight)
276 Записывает в MeshVertex.Z значение NewVertexHeight
277 Вызывает InMeshView.SetVertexPos(VertexIndex, MeshVertex)
```

<a id="sym-266847"></a>

## UE::MeshPartition::URiverModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.cpp, строка 281 · function

```
FGuid UE::MeshPartition::URiverModifier::GetCodeVersionKey() const
```

Возвращает результат MegaMeshRiverModifierLocals::FBackgroundOp::GetCodeVersionKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает MegaMeshRiverModifierLocals::FBackgroundOp::GetCodeVersionKey()
```

<a id="sym-266848"></a>

## UE::MeshPartition::URiverModifier::URiverModifier

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.h, строка 27 · prototype

```
UE_API UE::MeshPartition::URiverModifier::URiverModifier()
```

[Разбор связанной реализации](symbols-0267.md#sym-266838)

<a id="sym-266849"></a>

## UE::MeshPartition::URiverModifier::ComputeBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.h, строка 30 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::URiverModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266839)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-266850"></a>

## UE::MeshPartition::URiverModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.h, строка 31 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::URiverModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266842)

<a id="sym-266851"></a>

## UE::MeshPartition::URiverModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionRiverModifier.h, строка 32 · prototype

```
UE_API FGuid UE::MeshPartition::URiverModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266847)

<a id="sym-266852"></a>

## UE::MeshPartition::UWaterModifier::UWaterModifier

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 22 · function

```
UE::MeshPartition::UWaterModifier::UWaterModifier()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-266853"></a>

## UE::MeshPartition::UWaterModifier::Serialize

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 26 · function

```
void UE::MeshPartition::UWaterModifier::Serialize(FArchive & Ar)
```

AST · строки 26–38

```
28 Вызывает Super::Serialize(Ar)
30 Объявляет — const FName ParentPreviousDefaultType = TEXT("Misc");
31 Если (Ar.IsLoading() && GetLinkerCustomVersion(UE::MeshPartition::FCustomVersion::GUID) < UE::MeshPartition::FCustomVersion::DefaultPriorityLayerSetToNone && GetType() == ParentPreviousDefaultType)
35   Объявляет — const FName PreviousModifierDefaultType = TEXT("WaterBody");
36   Вызывает SetType(PreviousModifierDefaultType)
```

<a id="sym-266854"></a>

## UE::MeshPartition::UWaterModifier::OnRegister

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 40 · function

```
void UE::MeshPartition::UWaterModifier::OnRegister()
```

AST · строки 40–48

```
42 Вызывает Super::OnRegister()
44 Если (AWaterBody* WaterBodyActor = GetWaterBodyActor())
46   Вызывает WaterBodyActor->GetOnWaterBrushActorChangedEvent().AddUObject(this, &MeshPartition::UWaterModifier::OnWaterBodyChanged)
```

<a id="sym-266855"></a>

## UE::MeshPartition::UWaterModifier::OnUnregister

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 50 · function

```
void UE::MeshPartition::UWaterModifier::OnUnregister()
```

AST · строки 50–57

```
52 Если (AWaterBody* WaterBodyActor = GetWaterBodyActor())
54   Вызывает WaterBodyActor->GetOnWaterBrushActorChangedEvent().RemoveAll(this)
56 Вызывает Super::OnUnregister()
```

<a id="sym-266856"></a>

## UE::MeshPartition::UWaterModifier::ComputeBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 60 · function

```
TArray<FBox> UE::MeshPartition::UWaterModifier::ComputeBounds() const
```

AST · строки 60–80

```
62 Объявляет — FBox Box(ForceInitToZero);
64 Если (const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent())
66   Объявляет — float FalloffDistance = 0.f;
67   Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = WaterBodyComponent->GetWaterHeightmapSettings();
68   Если (HeightmapSettings.FalloffSettings.FalloffMode == EWaterBrushFalloffMode::Width)
70     Записывает в FalloffDistance значение HeightmapSettings.FalloffSettings.FalloffWidth + HeightmapSettings.FalloffSettings.EdgeOffset
72   Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& WeightmapSetting : WaterBodyComponent->GetLayerWeightmapSettings())
74     Записывает в FalloffDistance значение FMath::Max(FalloffDistance, WeightmapSetting.Value.FalloffWidth + WeightmapSetting.Value.EdgeOffset)
76   Объявляет — FBox AffectedBounds = WaterBodyComponent->CalcBounds(WaterBodyComponent->GetComponentTransform()).GetBox().ExpandBy(FalloffDistance);
77   Записывает в Box значение AffectedBounds.ExpandBy(FVector(0.f, 0.f, MaxZDistance))
79 Возвращает { Box }
```

<a id="sym-266857"></a>

## UE::MeshPartition::UWaterModifier::PostProcessSection

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 82 · function

```
void UE::MeshPartition::UWaterModifier::PostProcessSection(AActor * InSection)
```

AST · строки 82–92

```
84 Если (InSection->GetComponentByClass(UWaterTerrainComponent::StaticClass()) == nullptr)
86   Объявляет — UWaterTerrainComponent* TerrainComponent = NewObject<UWaterTerrainComponent>(InSection, UWaterTerrainComponent::StaticClass(), TEXT("WaterTerrainComponent"));
88   Вызывает InSection->AddInstanceComponent(TerrainComponent)
89   Вызывает TerrainComponent->OnComponentCreated()
90   Вызывает TerrainComponent->RegisterComponent()
```

<a id="sym-266858"></a>

## UE::MeshPartition::UWaterModifier::IsEnabled

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 94 · function

```
bool UE::MeshPartition::UWaterModifier::IsEnabled() const
```

AST · строки 94–97

```
96 Возвращает GetWaterBodyComponent() ? GetWaterBodyComponent()->AffectsLandscape() : false
```

<a id="sym-266859"></a>

## UE::MeshPartition::UWaterModifier::CheckForErrors

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 99 · function

```
void UE::MeshPartition::UWaterModifier::CheckForErrors()
```

AST · строки 99–110

```
101 Объявляет — const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent();
102 Если (WaterBodyComponent == nullptr)
104   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_MegaMeshWaterModifier_MissingComponent", "Mega Mesh Water Modifier could not find the affecting Water Body Component!")))
109 Вызывает Super::CheckForErrors()
```

<a id="sym-266860"></a>

## UE::MeshPartition::UWaterModifier::GetWaterBodyComponent

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 112 · function

```
UWaterBodyComponent * UE::MeshPartition::UWaterModifier::GetWaterBodyComponent() const
```

AST · строки 112–119

```
114 Если (AWaterBody* WaterBodyActor = GetWaterBodyActor())
116   Возвращает WaterBodyActor->GetWaterBodyComponent()
118 Возвращает nullptr
```

<a id="sym-266861"></a>

## UE::MeshPartition::UWaterModifier::GetWaterBodyActor

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 121 · function

```
AWaterBody * UE::MeshPartition::UWaterModifier::GetWaterBodyActor() const
```

AST · строки 121–124

```
123 Возвращает GetOwner<AWaterBody>()
```

<a id="sym-266862"></a>

## UE::MeshPartition::UWaterModifier::GetWaterSpline

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 126 · function

```
UWaterSplineComponent * UE::MeshPartition::UWaterModifier::GetWaterSpline() const
```

AST · строки 126–133

```
128 Если (const UWaterBodyComponent* WaterBodyComponent = GetWaterBodyComponent())
130   Возвращает WaterBodyComponent->GetWaterSpline()
132 Возвращает nullptr
```

<a id="sym-266863"></a>

## UE::MeshPartition::UWaterModifier::OnWaterBodyChanged

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 135 · function

```
void UE::MeshPartition::UWaterModifier::OnWaterBodyChanged(const IWaterBrushActorInterface::FWaterBrushActorChangedEventParams & OnBrushActorChanged)
```

AST · строки 135–150

```
137 Если (!IsEnabled())
139   Завершает вызов без значения
141 Если (OnBrushActorChanged.WaterBrushActor != GetWaterBodyActor())
143   Завершает вызов без значения
146 Если (OnBrushActorChanged.PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
148   Вызывает OnChanged(ComputeBounds(), UE::MeshPartition::EChangeType::StateChange)
```

<a id="sym-266864"></a>

## UE::MeshPartition::UWaterModifier::CalculateVertexFalloffHeight

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 152 · function

```
float UE::MeshPartition::UWaterModifier::CalculateVertexFalloffHeight(float & InOutInternalBlendWeight,bool bIsInside,float WaterHeight,float DistanceFromSpline,float TargetDepth,float MeshZ,const FWaterBodyHeightmapSettings & HeightmapSettings,const FWaterCurveSettings & CurveSettings)
```

AST · строки 152–202

```
154 Объявляет — float TargetHeight = 0;
155 Объявляет — float TargetInternalWeight = 0;
156 Объявляет — float SourceInternalWeight = InOutInternalBlendWeight;
159 Если (bIsInside)
161   Объявляет — const double Alpha = FMath::Clamp((DistanceFromSpline - CurveSettings.ChannelEdgeOffset) / CurveSettings.CurveRampWidth, 0., 1.0);
163   Записывает в TargetHeight значение FMath::Lerp(WaterHeight, WaterHeight - TargetDepth, Alpha)
165   Записывает в TargetInternalWeight значение 1.f + Alpha
167 Иначе
169   Объявляет — float FalloffDistance = 0.f;
170   Если (HeightmapSettings.FalloffSettings.FalloffMode == EWaterBrushFalloffMode::Angle)
172     Записывает в FalloffDistance значение FMath::Abs((WaterHeight - MeshZ) / FMath::Tan(FMath::DegreesToRadians(HeightmapSettings.FalloffSettings.FalloffAngle)))
174   Иначе
176     Записывает в FalloffDistance значение HeightmapSettings.FalloffSettings.FalloffWidth
179   Объявляет — const double Alpha = FMath::Clamp((DistanceFromSpline - HeightmapSettings.FalloffSettings.EdgeOffset) / FalloffDistance, 0., 1.0);
181   Записывает в TargetHeight значение WaterHeight
183   Записывает в TargetInternalWeight значение 1.f-Alpha
187 Объявляет — float ResultHeight = FMath::Min(TargetHeight, MeshZ);
190 Если (SourceInternalWeight < 1.f)
192   Записывает в ResultHeight значение FMath::Lerp(ResultHeight, TargetHeight, 1.f - SourceInternalWeight)
195 Если (TargetInternalWeight < 1.f)
197   Записывает в ResultHeight значение FMath::Lerp(ResultHeight, MeshZ, 1.f - TargetInternalWeight)
200 Записывает в InOutInternalBlendWeight значение FMath::Max(SourceInternalWeight, TargetInternalWeight)
201 Возвращает ResultHeight
```

<a id="sym-266865"></a>

## UE::MeshPartition::UWaterModifier::CalculateVertexWeight

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 204 · function

```
float UE::MeshPartition::UWaterModifier::CalculateVertexWeight(bool bIsInside,float DistanceFromSpline,const FWaterBodyWeightmapSettings & WeightmapSettings)
```

AST · строки 204–208

```
207 Возвращает (bIsInside ? 1.f : 1.f - FMath::Clamp((DistanceFromSpline - WeightmapSettings.EdgeOffset) / WeightmapSettings.FalloffWidth, 0.f, 1.f))
```

<a id="sym-266866"></a>

## UE::MeshPartition::UWaterModifier::RegisterWaterWeightmaps

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModifier.cpp, строка 210 · function

```
void UE::MeshPartition::UWaterModifier::RegisterWaterWeightmaps(const TMap<FName,FWaterBodyWeightmapSettings> & WeightMaps,FInstanceInfo & Instance)
```

AST · строки 210–223

```
212 Вызывает Instance.UsedChannels.Emplace(InternalWaterWeightChannelName)
213 Обновляет Instance.ReadViewComponents операцией |= с EMeshViewComponents::VertexAttributeWeight
214 Обновляет Instance.WriteViewComponents операцией |= с EMeshViewComponents::VertexAttributeWeight
216 Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& WeightChannelEntry : WeightMaps)
218   Если (!WeightChannelEntry.Key.IsNone())
220     Вызывает Instance.UsedChannels.Emplace(WeightChannelEntry.Key)
```

<a id="sym-266867"></a>

## FMegaMeshWaterModule::StartupModule

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModule.cpp, строка 5 · function

```
void FMegaMeshWaterModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-266868"></a>

## FMegaMeshWaterModule::ShutdownModule

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModule.cpp, строка 9 · function

```
void FMegaMeshWaterModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-266869"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMegaMeshWater,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-266870"></a>

## FMegaMeshWaterModule::StartupModule

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModule.h, строка 14 · prototype

```
void FMegaMeshWaterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0267.md#sym-266867)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-266871"></a>

## FMegaMeshWaterModule::ShutdownModule

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/MeshPartitionWaterModule.h, строка 15 · prototype

```
void FMegaMeshWaterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0267.md#sym-266868)

<a id="sym-266872"></a>

## GetGroundTruthAsset

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 73 · function

```
const TMap<EWaterTestType,const FString> & GetGroundTruthAsset()
```

Границы Ctags · строки 73–94

```
75 Объявляет — static TMap<EWaterTestType, const FString> GroundTruthPaths;
77 Если (GroundTruthPaths.Num() == 0)
79   Вызывает GroundTruthPaths.Add( EWaterTestType::Lake, TEXT("Lake_PreviewSection") )
83   Вызывает GroundTruthPaths.Add( EWaterTestType::River, TEXT("River_PreviewSection") )
87   Вызывает GroundTruthPaths.Add( EWaterTestType::LakeAndRiver, TEXT("CombinedLakeAndRiverModifierGroundTruth") )
93 Возвращает GroundTruthPaths
```

<a id="sym-266873"></a>

## BEFORE_EACH

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 96 · function

```
BEFORE_EACH()
```

AST · строки 96–122

```
99 Объявляет — FWorldInitializationValues InitializationValues;
100 Вызывает InitializationValues.RequiresHitProxies(false)
101 Вызывает InitializationValues.ShouldSimulatePhysics(false)
102 Вызывает InitializationValues.EnableTraceCollision(false)
103 Вызывает InitializationValues.CreateNavigation(false)
104 Вызывает InitializationValues.CreateAISystem(false)
105 Вызывает InitializationValues.AllowAudioPlayback(false)
106 Вызывает InitializationValues.CreatePhysicsScene(true)
108 Ветка препроцессора — #if AUTOMATED_TESTING_EXECUTE_IN_EDITOR_WORLD
109   Записывает в World значение GEditor->GetEditorWorldContext().World()
110   Ветка препроцессора — #else
112     Записывает в ScopedEditorWorld значение FAutomationEditorCommonUtils::CreateScopedEditorWorld(LevelPath, InitializationValues)
113     Вызывает ASSERT_THAT(IsNotNull(ScopedEditorWorld.Get(), TEXT("Failed to create scoped editor world")))
115     Записывает в World значение ScopedEditorWorld->GetWorld()
117 Вызывает ASSERT_THAT(IsNotNull(World, TEXT("World is not valid")))
120 Вызывает DisableDDCWrite.Emplace(TEXT("MegaMesh.Preview.EnableDDCWrite"), TEXT("0"))
121 Вызывает DisableDDCRead.Emplace(TEXT("MegaMesh.Preview.EnableDDCRead"), TEXT("0"))
```

<a id="sym-266874"></a>

## AFTER_EACH

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 124 · function

```
AFTER_EACH()
```

AST · строки 124–128

```
126 Вызывает ScopedEditorWorld.Reset()
127 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-266875"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 130 · function

```
TEST_METHOD(Verify_LakeModifier_Generates_Correct_Mesh)
```

Передаёт управление RunWaterModifierTestForWaterType с аргументами EWaterTestType::Lake. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает RunWaterModifierTestForWaterType(EWaterTestType::Lake)
```

<a id="sym-266876"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 135 · function

```
TEST_METHOD(Verify_RiverModifier_Generates_Correct_Mesh)
```

Передаёт управление RunWaterModifierTestForWaterType с аргументами EWaterTestType::River. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает RunWaterModifierTestForWaterType(EWaterTestType::River)
```

<a id="sym-266877"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 140 · function

```
TEST_METHOD(Verify_CombinedLakeAndRiverModifier_Generates_Correct_Mesh)
```

Передаёт управление RunWaterModifierTestForWaterType с аргументами EWaterTestType::LakeAndRiver. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает RunWaterModifierTestForWaterType(EWaterTestType::LakeAndRiver)
```

<a id="sym-266878"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 145 · function

```
TEST_METHOD(Verify_RiverModifier_MaxZDistance_Updates_Mesh)
```

AST · строки 145–219

```
147 Вызывает TestCommandBuilder .Do(TEXT("Create MeshTerrain"), [this]() { // Create sectioned MegaMesh for testing MegaMesh = TestUtils::CreateTestMeshSectioned(World, 2, 2, 10000, 10000, 50, 50); ASSERT_THAT(IsNotNull(MegaMesh, TEXT("Failed to create MegaMesh"))); MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent()); }) .Then(TEXT("Create river modifier"), [this]() { const FWaterBodyConfig DefaultRiverConfig{ {0., 0., 0. }, { -500, 4500, 5000. }, 2048., EWaterBrushFalloffMode::Width }; RiverModifier = CreateWaterBodyWithModifier<AWaterBodyRiver, URiverModifier>( EWaterTestType::River, DefaultRiverConfig ); MeshPartitionEditorComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview section build"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate initial mesh"), [this]() { APreviewSection* PreviewSection = nullptr; int32 PreviewSectionCount = 0; MeshPartitionEditorComponent->ForAllPreviewSections([&](APreviewSection* InPreviewSection) { PreviewSection = InPreviewSection; ++PreviewSectionCount; return true; }); ASSERT_THAT(AreEqual(PreviewSectionCount, 1, TEXT("PreviewSection count should be 1"))); ASSERT_THAT(IsNotNull(PreviewSection, TEXT("PreviewSection should not be null"))); const FString GroundTruthAsset = TEXT("RiverModifierDefaultZHeightGroundTruth"); CompareToReferenceAsset(GroundTruthAsset, MeshPartitionEditorComponent); // Update MaxZDistance parameter RiverModifier->SetMaxZDistance(1.f); RiverModifier->OnChanged({ FBox(FVector3d(-HALF_WORLD_MAX, -HALF_WORLD_MAX, -HALF_WORLD_MAX), FVector3d(HALF_WORLD_MAX, HALF_WORLD_MAX, HALF_WORLD_MAX)) }, EChangeType::StateChange); MeshPartitionEditorComponent->Update(); }) .Until(TEXT("Wait for preview section build"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate updated mesh with MaxZDistance"), [this]() { APreviewSection* PreviewSection = nullptr; int32 PreviewSectionCount = 0; MeshPartitionEditorComponent->ForAllPreviewSections([&](APreviewSection* InPreviewSection) { PreviewSection = InPreviewSection; ++PreviewSectionCount; return true; }); ASSERT_THAT(AreEqual(PreviewSectionCount, 1, TEXT("PreviewSectionCount should be 1"))); ASSERT_THAT(IsNotNull(PreviewSection, TEXT("PreviewSection should not be null"))); const FString GroundTruthAsset = TEXT("RiverModifierModifiedZHeightGroundTruth"); CompareToReferenceAsset(GroundTruthAsset, MeshPartitionEditorComponent); })
```

<a id="sym-266879"></a>

## TEST_METHOD::__anonc93b1d9b0902

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 149 · function

```
TEST_METHOD::__anonc93b1d9b0902()
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — [this]
151 Записывает в MegaMesh значение TestUtils::CreateTestMeshSectioned(World, 2, 2, 10000, 10000, 50, 50)
152 Вызывает ASSERT_THAT(IsNotNull(MegaMesh, TEXT("Failed to create MegaMesh")))
154 Записывает в MeshPartitionEditorComponent значение Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent())
```

<a id="sym-266880"></a>

## TEST_METHOD::__anonc93b1d9b0a02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 157 · function

```
TEST_METHOD::__anonc93b1d9b0a02()
```

Лямбда AST · строки 157–169

```
156 Захват лямбды — [this]
158 Объявляет — const FWaterBodyConfig DefaultRiverConfig{ {0., 0., 0. }, { -500, 4500, 5000. }, 2048., EWaterBrushFalloffMode::Width };
164 Записывает в RiverModifier значение CreateWaterBodyWithModifier<AWaterBodyRiver, URiverModifier>( EWaterTestType::River, DefaultRiverConfig )
168 Вызывает MeshPartitionEditorComponent->OnModifierAssigned()
```

<a id="sym-266881"></a>

## TEST_METHOD::__anonc93b1d9b0b02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 171 · function

```
TEST_METHOD::__anonc93b1d9b0b02()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-266882"></a>

## TEST_METHOD::__anonc93b1d9b0c02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 175 · function

```
TEST_METHOD::__anonc93b1d9b0c02()
```

Лямбда AST · строки 175–198

```
174 Захват лямбды — [this]
176 Объявляет — APreviewSection* PreviewSection = nullptr;
177 Объявляет — int32 PreviewSectionCount = 0;
179 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](APreviewSection* InPreviewSection) { PreviewSection = InPreviewSection; ++PreviewSectionCount; return true; })
185 Вызывает ASSERT_THAT(AreEqual(PreviewSectionCount, 1, TEXT("PreviewSection count should be 1")))
186 Вызывает ASSERT_THAT(IsNotNull(PreviewSection, TEXT("PreviewSection should not be null")))
188 Объявляет — const FString GroundTruthAsset = TEXT("RiverModifierDefaultZHeightGroundTruth");
189 Вызывает CompareToReferenceAsset(GroundTruthAsset, MeshPartitionEditorComponent)
192 Вызывает RiverModifier->SetMaxZDistance(1.f)
193 Вызывает RiverModifier->OnChanged({ FBox(FVector3d(-HALF_WORLD_MAX, -HALF_WORLD_MAX, -HALF_WORLD_MAX), FVector3d(HALF_WORLD_MAX, HALF_WORLD_MAX, HALF_WORLD_MAX)) }, EChangeType::StateChange)
197 Вызывает MeshPartitionEditorComponent->Update()
```

<a id="sym-266883"></a>

## TEST_METHOD::__anonc93b1d9b0c02::__anonc93b1d9b0d02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 180 · function

```
TEST_METHOD::__anonc93b1d9b0c02::__anonc93b1d9b0d02(APreviewSection* InPreviewSection)
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [&]
181 Записывает в PreviewSection значение InPreviewSection
182 Операция — ++PreviewSectionCount
183 Возвращает true
```

<a id="sym-266884"></a>

## TEST_METHOD::__anonc93b1d9b0e02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 200 · function

```
TEST_METHOD::__anonc93b1d9b0e02()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this]
201 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-266885"></a>

## TEST_METHOD::__anonc93b1d9b0f02

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 204 · function

```
TEST_METHOD::__anonc93b1d9b0f02()
```

Лямбда AST · строки 204–218

```
203 Захват лямбды — [this]
205 Объявляет — APreviewSection* PreviewSection = nullptr;
206 Объявляет — int32 PreviewSectionCount = 0;
207 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](APreviewSection* InPreviewSection) { PreviewSection = InPreviewSection; ++PreviewSectionCount; return true; })
213 Вызывает ASSERT_THAT(AreEqual(PreviewSectionCount, 1, TEXT("PreviewSectionCount should be 1")))
214 Вызывает ASSERT_THAT(IsNotNull(PreviewSection, TEXT("PreviewSection should not be null")))
216 Объявляет — const FString GroundTruthAsset = TEXT("RiverModifierModifiedZHeightGroundTruth");
217 Вызывает CompareToReferenceAsset(GroundTruthAsset, MeshPartitionEditorComponent)
```

<a id="sym-266886"></a>

## TEST_METHOD::__anonc93b1d9b0f02::__anonc93b1d9b1002

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Private/Test/MeshPartitionWaterModifierTests.cpp, строка 208 · function

```
TEST_METHOD::__anonc93b1d9b0f02::__anonc93b1d9b1002(APreviewSection* InPreviewSection)
```

Лямбда AST · строки 208–212

```
207 Захват лямбды — [&]
209 Записывает в PreviewSection значение InPreviewSection
210 Операция — ++PreviewSectionCount
211 Возвращает true
```

<a id="sym-266887"></a>

## UE::MeshPartition::UWaterModifier::UWaterModifier

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 27 · prototype

```
UE_API UE::MeshPartition::UWaterModifier::UWaterModifier()
```

[Разбор связанной реализации](symbols-0267.md#sym-266852)

<a id="sym-266888"></a>

## UE::MeshPartition::UWaterModifier::Serialize

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 30 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0267.md#sym-266853)

Комментарий исходника

```
UObject
```

<a id="sym-266889"></a>

## UE::MeshPartition::UWaterModifier::OnRegister

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 33 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::OnRegister()
```

[Разбор связанной реализации](symbols-0267.md#sym-266854)

Комментарий исходника

```
USceneComponent Implementation
```

<a id="sym-266890"></a>

## UE::MeshPartition::UWaterModifier::OnUnregister

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 34 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::OnUnregister()
```

[Разбор связанной реализации](symbols-0267.md#sym-266855)

<a id="sym-266891"></a>

## UE::MeshPartition::UWaterModifier::CheckForErrors

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 35 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::CheckForErrors()
```

[Разбор связанной реализации](symbols-0267.md#sym-266859)

<a id="sym-266892"></a>

## UE::MeshPartition::UWaterModifier::ComputeBounds

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 39 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UWaterModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266856)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-266893"></a>

## UE::MeshPartition::UWaterModifier::PostProcessSection

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 40 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::PostProcessSection(AActor * InSection)
```

[Разбор связанной реализации](symbols-0267.md#sym-266857)

<a id="sym-266894"></a>

## UE::MeshPartition::UWaterModifier::IsEnabled

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 43 · prototype

```
UE_API bool UE::MeshPartition::UWaterModifier::IsEnabled() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266858)

<a id="sym-266895"></a>

## UE::MeshPartition::UWaterModifier::SetMaxZDistance

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 45 · function

```
void UE::MeshPartition::UWaterModifier::SetMaxZDistance(const double InMaxZDistance)
```

Выполняет присваивание MaxZDistance из InMaxZDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в MaxZDistance значение InMaxZDistance
```

<a id="sym-266896"></a>

## UE::MeshPartition::UWaterModifier::OnWaterBodyChanged

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 49 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::OnWaterBodyChanged(const IWaterBrushActorInterface::FWaterBrushActorChangedEventParams & OnBrushActorChanged)
```

[Разбор связанной реализации](symbols-0267.md#sym-266863)

<a id="sym-266897"></a>

## UE::MeshPartition::UWaterModifier::CalculateVertexFalloffHeight

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 51 · prototype

```
UE_API float UE::MeshPartition::UWaterModifier::CalculateVertexFalloffHeight(float & InOutInternalBlendWeight,bool bIsInside,float WaterHeight,float DistanceFromSpline,float TargetHeight,float MeshZ,const FWaterBodyHeightmapSettings & HeightmapSettings,const FWaterCurveSettings & CurveSettings)
```

[Разбор связанной реализации](symbols-0267.md#sym-266864)

<a id="sym-266898"></a>

## UE::MeshPartition::UWaterModifier::CalculateVertexWeight

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 53 · prototype

```
UE_API float UE::MeshPartition::UWaterModifier::CalculateVertexWeight(bool bIsInside,float DistanceFromSpline,const FWaterBodyWeightmapSettings & WeightmapSettings)
```

[Разбор связанной реализации](symbols-0267.md#sym-266865)

Комментарий исходника

```
helper to calculate basic weightmap alpha (not accounting for ModulationTexture)
```

<a id="sym-266899"></a>

## UE::MeshPartition::UWaterModifier::RegisterWaterWeightmaps

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 55 · prototype

```
UE_API void UE::MeshPartition::UWaterModifier::RegisterWaterWeightmaps(const TMap<FName,FWaterBodyWeightmapSettings> & WeightMaps,FInstanceInfo & Instance)
```

[Разбор связанной реализации](symbols-0267.md#sym-266866)

Комментарий исходника

```
helper to register water weightmaps
```

<a id="sym-266900"></a>

## UE::MeshPartition::UWaterModifier::GetWaterBodyActor

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 58 · prototype

```
UE_API AWaterBody * UE::MeshPartition::UWaterModifier::GetWaterBodyActor() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266861)

Комментарий исходника

```
Utilities functions to retrieve water components from the parent water body actor
```

<a id="sym-266901"></a>

## UE::MeshPartition::UWaterModifier::GetWaterBodyComponent

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 59 · prototype

```
UE_API UWaterBodyComponent * UE::MeshPartition::UWaterModifier::GetWaterBodyComponent() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266860)

<a id="sym-266902"></a>

## UE::MeshPartition::UWaterModifier::GetWaterSpline

Plugins/Experimental/MeshPartitionWater/Source/MeshPartitionWater/Public/MeshPartitionWaterModifier.h, строка 60 · prototype

```
UE_API UWaterSplineComponent * UE::MeshPartition::UWaterModifier::GetWaterSpline() const
```

[Разбор связанной реализации](symbols-0267.md#sym-266862)

<a id="sym-266903"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::FVertexMappingAttribute

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 19 · prototype

```
UE::MeshResizing::Private::FVertexMappingAttribute::FVertexMappingAttribute()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-266904"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::FVertexMappingAttribute

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 21 · function

```
UE::MeshResizing::Private::FVertexMappingAttribute::FVertexMappingAttribute(UE::Geometry::FDynamicMesh3 * InParent)
```

AST · строки 21–24

```
22 Инициализирует — : Base(InParent, false)
23 Пустое тело функции.
```

<a id="sym-266905"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::~FVertexMappingAttribute

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 26 · prototype

```
UE::MeshResizing::Private::FVertexMappingAttribute::~FVertexMappingAttribute()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-266906"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::GetDefaultAttributeValue

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 28 · function

```
int32 UE::MeshResizing::Private::FVertexMappingAttribute::GetDefaultAttributeValue()
```

AST · строки 28–31

```
30 Возвращает INDEX_NONE
```

<a id="sym-266907"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::InitializeFromArray

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 33 · function

```
void UE::MeshResizing::Private::FVertexMappingAttribute::InitializeFromArray(TConstArrayView<int32> VertexIDMap)
```

AST · строки 33–42

```
35 Вызывает check(VertexIDMap.Num() == Parent->MaxVertexID())
36 Вызывает AttribValues.Resize(Parent->MaxVertexID())
38 Перебор — for (int32 VertexID : Parent->VertexIndicesItr())
40   Вызывает SetMappedValue(VertexID, VertexIDMap[VertexID])
```

<a id="sym-266908"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::SetMappedValue

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 44 · function

```
void UE::MeshResizing::Private::FVertexMappingAttribute::SetMappedValue(int32 VertexID,int32 Value)
```

AST · строки 44–47

```
46 Записывает в AttribValues[VertexID] значение Value
```

<a id="sym-266909"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::GetMappedValue

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 49 · function

```
int32 UE::MeshResizing::Private::FVertexMappingAttribute::GetMappedValue(int32 VertexID) const
```

Возвращает результат индексирования AttribValues значением VertexID. Проверка допустимости индекса внутри оператора [] зависит от типа AttribValues.

AST · строки 49–52

```
51 Возвращает AttribValues[VertexID]
```

<a id="sym-266910"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::SetAttributeFromLerp

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 55 · function

```
void UE::MeshResizing::Private::FVertexMappingAttribute::SetAttributeFromLerp(int SetAttribute,int AttributeA,int AttributeB,double Alpha)
```

AST · строки 55–59

```
58 Записывает в AttribValues[SetAttribute] значение INDEX_NONE
```

<a id="sym-266911"></a>

## UE::MeshResizing::Private::FVertexMappingAttribute::SetAttributeFromBary

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 61 · function

```
void UE::MeshResizing::Private::FVertexMappingAttribute::SetAttributeFromBary(int SetAttribute,int AttributeA,int AttributeB,int AttributeC,const FVector3d & BaryCoords)
```

AST · строки 61–65

```
64 Записывает в AttribValues[SetAttribute] значение INDEX_NONE
```

<a id="sym-266912"></a>

## UE::MeshResizing::Private::GetVertexMappingAttribute

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 68 · function

```
const FVertexMappingAttribute * UE::MeshResizing::Private::GetVertexMappingAttribute(const UE::Geometry::FDynamicMesh3 & Mesh,const FName & AttrName)
```

AST · строки 68–77

```
70 Объявляет — using namespace UE::Geometry;
71 Объявляет — const FDynamicMeshAttributeSet* const Attributes = Mesh.Attributes();
72 Если (Attributes && Attributes->HasAttachedAttribute(AttrName))
74   Возвращает static_cast<const FVertexMappingAttribute*>(Attributes->GetAttachedAttribute(AttrName))
76 Возвращает nullptr
```

<a id="sym-266913"></a>

## UE::MeshResizing::Private::TransferNormalOverlayValues

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 79 · function

```
void UE::MeshResizing::Private::TransferNormalOverlayValues(const UE::Geometry::FDynamicMeshNormalOverlay & TargetOverlay,UE::Geometry::FDynamicMeshNormalOverlay & ProxyOverlay,const FVertexMappingAttribute & SourceAttr,const TMap<int32,int32> & MappedTargetToMeshTarget)
```

AST · строки 79–117

```
81 Объявляет — const int32 NumElements = ProxyOverlay.MaxElementID();
82 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads(), NumElements), 1);
83 Объявляет — constexpr int32 MinElementsByTask = 20;
84 Объявляет — const int32 ElementsByTask = FMath::Max(FMath::DivideAndRoundUp(NumElements, NumTasks), MinElementsByTask);
85 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(NumElements, ElementsByTask);
86 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
87 Вызывает PendingTasks.Reserve(NumBatches)
88 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
90   Объявляет — const int32 StartIndex = BatchIndex * ElementsByTask;
91   Объявляет — int32 EndIndex = (BatchIndex + 1) * ElementsByTask;
92   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(NumElements, EndIndex) : EndIndex
93   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&ProxyOverlay, &SourceAttr, &TargetOverlay, &MappedTargetToMeshTarget, StartIndex, EndIndex]() { TArray<int32> TargetVertexElements; // Reused array for (int32 ProxyElementID = StartIndex; ProxyElementID < EndIndex; ProxyElementID++) { if (ProxyOverlay.IsElement(ProxyElementID)) { const int32 ProxyVID = ProxyOverlay.GetParentVertex(ProxyElementID); const int32 MappedVID = SourceAttr.GetMappedValue(ProxyVID); if (const int32* const TargetVID = MappedTargetToMeshTarget.Find(MappedVID)) { TargetOverlay.GetVertexElements(*TargetVID, TargetVertexElements); if (ensure(TargetVertexElements.Num() > 0)) { ensure(TargetVertexElements.Num() == 1); ProxyOverlay.SetElement(ProxyElementID, TargetOverlay.GetElement(TargetVertexElements[0])); } } } } });
114   Вызывает PendingTasks.Add(PendingTask)
116 Вызывает UE::Tasks::Wait(PendingTasks)
```

<a id="sym-266914"></a>

## UE::MeshResizing::Private::TransferNormalOverlayValues::__anonf5030de60102

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 94 · function

```
UE::MeshResizing::Private::TransferNormalOverlayValues::__anonf5030de60102()
```

Лямбда AST · строки 94–113

```
93 Захват лямбды — [&ProxyOverlay, &SourceAttr, &TargetOverlay, &MappedTargetToMeshTarget, StartIndex, EndIndex]
95 Объявляет — TArray<int32> TargetVertexElements;
96 Цикл — for (int32 ProxyElementID = StartIndex; ProxyElementID < EndIndex; ProxyElementID++)
98   Если (ProxyOverlay.IsElement(ProxyElementID))
100     Объявляет — const int32 ProxyVID = ProxyOverlay.GetParentVertex(ProxyElementID);
101     Объявляет — const int32 MappedVID = SourceAttr.GetMappedValue(ProxyVID);
102     Если (const int32* const TargetVID = MappedTargetToMeshTarget.Find(MappedVID))
104       Вызывает TargetOverlay.GetVertexElements(*TargetVID, TargetVertexElements)
105       Если (ensure(TargetVertexElements.Num() > 0))
107         Вызывает ensure(TargetVertexElements.Num() == 1)
108         Вызывает ProxyOverlay.SetElement(ProxyElementID, TargetOverlay.GetElement(TargetVertexElements[0]))
```

<a id="sym-266915"></a>

## UE::MeshResizing::Private::InterpolateNormalOverlayValues

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 118 · function

```
void UE::MeshResizing::Private::InterpolateNormalOverlayValues(const UE::Geometry::FDynamicMeshNormalOverlay & SourceOverlay,const UE::Geometry::FDynamicMeshNormalOverlay & TargetOverlay,float BlendAlpha,UE::Geometry::FDynamicMeshNormalOverlay & ProxyOverlay)
```

AST · строки 118–127

```
120 Вызывает check(SourceOverlay.ElementCount() == TargetOverlay.ElementCount())
121 Вызывает check(SourceOverlay.ElementCount() == ProxyOverlay.ElementCount())
122 Объявляет — const float OneMinusAlpha = 1.f - BlendAlpha;
123 Перебор — for (int32 ProxyElementID : ProxyOverlay.ElementIndicesItr())
125   Вызывает ProxyOverlay.SetElement(ProxyElementID, OneMinusAlpha * SourceOverlay.GetElement(ProxyElementID) + BlendAlpha * TargetOverlay.GetElement(ProxyElementID))
```

<a id="sym-266916"></a>

## UE::MeshResizing::FBaseBodyTools::AttachVertexMappingData

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 133 · function

```
bool UE::MeshResizing::FBaseBodyTools::AttachVertexMappingData(const FName & AttrName,const TArray<int32> & Data,UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 133–154

```
136 Объявляет — using namespace UE::Geometry;
137 Объявляет — const int32 MaxVID = Mesh.MaxVertexID();
138 Объявляет — FDynamicMeshAttributeSet* const Attributes = Mesh.Attributes();
139 Если (Data.Num() < MaxVID || !Attributes)
141   Возвращает false
145 Если (Attributes->HasAttachedAttribute(AttrName))
147   Вызывает Attributes->RemoveAttribute(AttrName)
149 Объявляет — Private::FVertexMappingAttribute* SrcMeshVIDAttr = new Private::FVertexMappingAttribute(&Mesh);
150 Вызывает SrcMeshVIDAttr->SetName(AttrName)
151 Вызывает Mesh.Attributes()->AttachAttribute(AttrName, SrcMeshVIDAttr)
152 Вызывает SrcMeshVIDAttr->InitializeFromArray(Data)
153 Возвращает true
```

<a id="sym-266917"></a>

## UE::MeshResizing::FBaseBodyTools::GenerateResizableProxyFromVertexMappingData

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 156 · function

```
bool UE::MeshResizing::FBaseBodyTools::GenerateResizableProxyFromVertexMappingData(const UE::Geometry::FDynamicMesh3 & SourceMesh,const FName & SourceMappingName,const UE::Geometry::FDynamicMesh3 & TargetMesh,const FName & TargetMappingName,UE::Geometry::FDynamicMesh3 & ProxyMesh)
```

AST · строки 156–214

```
158 Объявляет — using namespace UE::Geometry;
159 Объявляет — const Private::FVertexMappingAttribute* const SourceAttr = Private::GetVertexMappingAttribute(SourceMesh, SourceMappingName);
160 Объявляет — const Private::FVertexMappingAttribute* const TargetAttr = Private::GetVertexMappingAttribute(TargetMesh, TargetMappingName);
161 Если (!SourceAttr || !TargetAttr)
163   Возвращает false
166 Объявляет — TMap<int32, int32> MappedTargetToMeshTarget;
168 Перебор — for (int32 VertexID : TargetMesh.VertexIndicesItr())
170   Объявляет — const int32 TargetValue = TargetAttr->GetMappedValue(VertexID);
173   Вызывает MappedTargetToMeshTarget.Add(TargetValue, VertexID)
177 Записывает в ProxyMesh значение SourceMesh
180 Перебор — for (int32 SourceVertexID : SourceMesh.VertexIndicesItr())
182   Объявляет — const int32 MappedValue = SourceAttr->GetMappedValue(SourceVertexID);
184   Если (const int32* const TargetVertexID = MappedTargetToMeshTarget.Find(MappedValue))
186     Вызывает ProxyMesh.SetVertex(SourceVertexID, TargetMesh.GetVertexRef(*TargetVertexID))
192 Объявляет — const FDynamicMeshNormalOverlay* const TargetNormalOverlay = TargetMesh.Attributes()->PrimaryNormals();
193 Объявляет — const FDynamicMeshNormalOverlay* const TargetTangentOverlay = TargetMesh.Attributes()->PrimaryTangents();
194 Объявляет — const FDynamicMeshNormalOverlay* const TargetBiTangentOverlay = TargetMesh.Attributes()->PrimaryBiTangents();
196 Объявляет — FDynamicMeshNormalOverlay* const ProxyNormalOverlay = ProxyMesh.Attributes()->PrimaryNormals();
197 Объявляет — FDynamicMeshNormalOverlay* const ProxyTangentOverlay = ProxyMesh.Attributes()->PrimaryTangents();
198 Объявляет — FDynamicMeshNormalOverlay* const ProxyBiTangentOverlay = ProxyMesh.Attributes()->PrimaryBiTangents();
200 Если (TargetNormalOverlay && ProxyNormalOverlay)
202   Вызывает Private::TransferNormalOverlayValues(*TargetNormalOverlay, *ProxyNormalOverlay, *SourceAttr, MappedTargetToMeshTarget)
204 Если (TargetTangentOverlay && ProxyTangentOverlay)
206   Вызывает Private::TransferNormalOverlayValues(*TargetTangentOverlay, *ProxyTangentOverlay, *SourceAttr, MappedTargetToMeshTarget)
208 Если (TargetBiTangentOverlay && ProxyBiTangentOverlay)
210   Вызывает Private::TransferNormalOverlayValues(*TargetBiTangentOverlay, *ProxyBiTangentOverlay, *SourceAttr, MappedTargetToMeshTarget)
213 Возвращает true
```

<a id="sym-266918"></a>

## UE::MeshResizing::FBaseBodyTools::InterpolateResizableProxy

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/BaseBodyTools.cpp, строка 216 · function

```
bool UE::MeshResizing::FBaseBodyTools::InterpolateResizableProxy(const UE::Geometry::FDynamicMesh3 & SourceMesh,const UE::Geometry::FDynamicMesh3 & TargetMesh,float BlendAlpha,UE::Geometry::FDynamicMesh3 & ProxyMesh)
```

AST · строки 216–262

```
218 Объявляет — using namespace UE::Geometry;
219 Если (SourceMesh.VertexCount() != TargetMesh.VertexCount())
221   Возвращает false
225 Записывает в ProxyMesh значение BlendAlpha < 0.5f ? SourceMesh : TargetMesh
227 Объявляет — const float OneMinusAlpha = 1.f - BlendAlpha;
228 Перебор — for (int32 VertexID : ProxyMesh.VertexIndicesItr())
230   Вызывает ProxyMesh.SetVertex(VertexID, OneMinusAlpha * SourceMesh.GetVertexRef(VertexID) + BlendAlpha * TargetMesh.GetVertexRef(VertexID))
234 Объявляет — const FDynamicMeshNormalOverlay* const SourceNormalOverlay = SourceMesh.Attributes()->PrimaryNormals();
235 Объявляет — const FDynamicMeshNormalOverlay* const SourceTangentOverlay = SourceMesh.Attributes()->PrimaryTangents();
236 Объявляет — const FDynamicMeshNormalOverlay* const SourceBiTangentOverlay = SourceMesh.Attributes()->PrimaryBiTangents();
238 Объявляет — const FDynamicMeshNormalOverlay* const TargetNormalOverlay = TargetMesh.Attributes()->PrimaryNormals();
239 Объявляет — const FDynamicMeshNormalOverlay* const TargetTangentOverlay = TargetMesh.Attributes()->PrimaryTangents();
240 Объявляет — const FDynamicMeshNormalOverlay* const TargetBiTangentOverlay = TargetMesh.Attributes()->PrimaryBiTangents();
242 Объявляет — FDynamicMeshNormalOverlay* const ProxyNormalOverlay = ProxyMesh.Attributes()->PrimaryNormals();
243 Объявляет — FDynamicMeshNormalOverlay* const ProxyTangentOverlay = ProxyMesh.Attributes()->PrimaryTangents();
244 Объявляет — FDynamicMeshNormalOverlay* const ProxyBiTangentOverlay = ProxyMesh.Attributes()->PrimaryBiTangents();
246 Если (SourceNormalOverlay && TargetNormalOverlay && SourceNormalOverlay->ElementCount() == TargetNormalOverlay->ElementCount())
248   Вызывает check(ProxyNormalOverlay)
249   Вызывает Private::InterpolateNormalOverlayValues(*SourceNormalOverlay, *TargetNormalOverlay, BlendAlpha, *ProxyNormalOverlay)
251 Если (SourceTangentOverlay && TargetTangentOverlay && SourceTangentOverlay->ElementCount() == TargetTangentOverlay->ElementCount())
253   Вызывает check(ProxyTangentOverlay)
254   Вызывает Private::InterpolateNormalOverlayValues(*SourceTangentOverlay, *TargetTangentOverlay, BlendAlpha, *ProxyTangentOverlay)
256 Если (SourceBiTangentOverlay && TargetBiTangentOverlay && SourceBiTangentOverlay->ElementCount() == TargetBiTangentOverlay->ElementCount())
258   Вызывает check(ProxyBiTangentOverlay)
259   Вызывает Private::InterpolateNormalOverlayValues(*SourceBiTangentOverlay, *TargetBiTangentOverlay, BlendAlpha, *ProxyBiTangentOverlay)
261 Возвращает true
```

<a id="sym-266919"></a>

## UE::MeshResizing::Private::CalculateTriangleFrameNoAttributes

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 15 · function

```
bool UE::MeshResizing::Private::CalculateTriangleFrameNoAttributes(const UE::Geometry::FTriangle3d & Triangle,FVector3f & OutTangentU,FVector3f & OutTangentV,FVector3f & OutNormal)
```

AST · строки 15–21

```
17 Записывает в OutTangentU значение FVector3f(Triangle.V[1] - Triangle.V[0]).GetSafeNormal()
18 Записывает в OutNormal значение OutTangentU.Cross(FVector3f(Triangle.V[2] - Triangle.V[0])).GetSafeNormal()
19 Записывает в OutTangentV значение OutNormal.Cross(OutTangentU)
20 Возвращает !OutTangentU.IsZero() && !OutTangentV.IsZero() && !OutNormal.IsZero()
```

<a id="sym-266920"></a>

## UE::MeshResizing::Private::CalculateFrameFromAttributes

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 23 · function

```
bool UE::MeshResizing::Private::CalculateFrameFromAttributes(const UE::Geometry::FDynamicMesh3 & SourceMesh,const int32 FaceIndex,const FVector3f & Barys,FVector3f & OutTangentU,FVector3f & OutTangentV,FVector3f & OutNormal)
```

AST · строки 23–39

```
25 Вызывает check(SourceMesh.HasAttributes() && SourceMesh.Attributes()->NumNormalLayers() >= 2)
27 Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = SourceMesh.Attributes()->PrimaryNormals();
28 Вызывает check(NormalOverlay)
29 Вызывает NormalOverlay->GetTriBaryInterpolate(FaceIndex, &Barys.X, &OutNormal.X)
30 Записывает в OutNormal значение OutNormal.GetSafeNormal()
32 Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const TangentOverlay = SourceMesh.Attributes()->PrimaryTangents();
33 Вызывает check(TangentOverlay)
34 Вызывает TangentOverlay->GetTriBaryInterpolate(FaceIndex, &Barys.X, &OutTangentU.X)
35 Записывает в OutTangentU значение OutTangentU.GetSafeNormal()
36 Записывает в OutTangentU значение (OutTangentU - (OutTangentU | OutNormal) * OutNormal).GetSafeNormal()
37 Записывает в OutTangentV значение OutNormal.Cross(OutTangentU)
38 Возвращает !OutTangentU.IsZero() && !OutTangentV.IsZero() && !OutNormal.IsZero()
```

<a id="sym-266921"></a>

## UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 42 · function

```
void UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion(const TConstArrayView<FVector3f> & BoundPositions,const UE::Geometry::FDynamicMesh3 & SourceMesh,const TSet<int32> & RegionVertices,FMeshResizingCustomRegion & OutData)
```

AST · строки 42–145

```
45 Вызывает OutData.Reset()
46 Вызывает OutData.RegionVertices.Reserve(RegionVertices.Num())
48 Объявляет — FVector3d Centroid(0.);
49 Перебор — for (int32 RigidBoundVertex : RegionVertices)
51   Если (BoundPositions.IsValidIndex(RigidBoundVertex))
53     Вызывает OutData.RegionVertices.Add(RigidBoundVertex)
54     Обновляет Centroid операцией += с FVector3d(BoundPositions[RigidBoundVertex])
57 Если (OutData.RegionVertices.Num() == 0)
59   Завершает вызов без значения
62 Обновляет Centroid операцией /= с OutData.RegionVertices.Num()
64 Объявляет — const bool bHasValidNormalAndTangentLayers = SourceMesh.HasAttributes() && SourceMesh.Attributes()->NumNormalLayers() >= 2;
66 Объявляет — UE::Geometry::IMeshSpatial::FQueryOptions QueryOptions;
68 Если (bHasValidNormalAndTangentLayers)
70   Записывает в QueryOptions.TriangleFilterF значение [&SourceMesh, &Centroid](int32 FaceIndex) { UE::Geometry::FDistPoint3Triangle3d DistQuery = UE::Geometry::TMeshQueries<UE::Geometry::FDynamicMesh3>::TriangleDistance(SourceMesh, FaceIndex, Centroid); FVector3f TangentU, TangentV, Normal; return Private::CalculateFrameFromAttributes(SourceMesh, FaceIndex, FVector3f(DistQuery.TriangleBaryCoords), TangentU, TangentV, Normal); }
78 Иначе
80   Записывает в QueryOptions.TriangleFilterF значение [&SourceMesh](int32 FaceIndex) { UE::Geometry::FTriangle3d Tri; SourceMesh.GetTriVertices(FaceIndex, Tri.V[0], Tri.V[1], Tri.V[2]); FVector3f TangentU, TangentV, Normal; return Private::CalculateTriangleFrameNoAttributes(Tri, TangentU, TangentV, Normal); }
90 Объявляет — UE::Geometry::FDynamicMeshAABBTree3 AABBTree(&SourceMesh);
91 Объявляет — double DistSq;
92 Записывает в OutData.SourceFaceIndex значение AABBTree.FindNearestTriangle(Centroid, DistSq, QueryOptions)
93 Операция — static_assert(IndexConstants::InvalidID == INDEX_NONE);
94 Если (OutData.SourceFaceIndex == INDEX_NONE)
96   Завершает вызов без значения
99 Объявляет — UE::Geometry::FDistPoint3Triangle3d DistQuery = UE::Geometry::TMeshQueries<UE::Geometry::FDynamicMesh3>::TriangleDistance(SourceMesh, OutData.SourceFaceIndex, Centroid);
100 Объявляет — const float Distance = FMath::Sqrt(DistQuery.ComputeResult());
101 Записывает в OutData.SourceBaryCoords значение FVector3f(DistQuery.TriangleBaryCoords)
102 Записывает в OutData.SourceOrigin значение DistQuery.ClosestTrianglePoint
105 Если (bHasValidNormalAndTangentLayers)
107   Если (!ensure(Private::CalculateFrameFromAttributes(SourceMesh, OutData.SourceFaceIndex, OutData.SourceBaryCoords, OutData.SourceAxis0, OutData.SourceAxis1, OutData.SourceAxis2)))
109     Вызывает OutData.Reset()
110     Завершает вызов без значения
113 Иначе
115   Если (!ensure(Private::CalculateTriangleFrameNoAttributes(DistQuery.Triangle, OutData.SourceAxis0, OutData.SourceAxis1, OutData.SourceAxis2)))
117     Вызывает OutData.Reset()
118     Завершает вызов без значения
121 Объявляет — const FMatrix TriangleMatrix(FVector3d(OutData.SourceAxis0), FVector3d(OutData.SourceAxis1), FVector3d(OutData.SourceAxis2), OutData.SourceOrigin);
122 Записывает в OutData.RegionBoundsCentroid значение FVector3f(TriangleMatrix.InverseTransformPosition(Centroid))
125 Записывает в OutData.RegionBoundsExtents значение FVector3f(0.f)
126 Перебор — for (int32 RigidBoundVertex : OutData.RegionVertices)
128   Объявляет — const FVector3f TransformedPoint = FVector3f(TriangleMatrix.InverseTransformPosition(FVector3d(BoundPositions[RigidBoundVertex])));
129   Объявляет — const FVector3f TransformedDelta = (TransformedPoint - OutData.RegionBoundsCentroid).GetAbs();
130   Записывает в OutData.RegionBoundsExtents значение OutData.RegionBoundsExtents.ComponentMax(TransformedDelta)
132 Объявляет — const FVector3f MinBounds = OutData.RegionBoundsCentroid - OutData.RegionBoundsExtents;
133 Объявляет — FVector3f RecipBoundsSize;
134 Записывает в RecipBoundsSize.X значение OutData.RegionBoundsExtents.X > UE_SMALL_NUMBER ? .5f / OutData.RegionBoundsExtents.X : 0.f
135 Записывает в RecipBoundsSize.Y значение OutData.RegionBoundsExtents.Y > UE_SMALL_NUMBER ? .5f / OutData.RegionBoundsExtents.Y : 0.f
136 Записывает в RecipBoundsSize.Z значение OutData.RegionBoundsExtents.Z > UE_SMALL_NUMBER ? .5f / OutData.RegionBoundsExtents.Z : 0.f
138 Вызывает OutData.RegionVertexCoords.Reset(OutData.RegionVertices.Num())
139 Перебор — for (int32 RigidBoundVertex : OutData.RegionVertices)
142   Объявляет — const FVector3f TransformedPoint = FVector3f(TriangleMatrix.InverseTransformPosition(FVector3d(BoundPositions[RigidBoundVertex])));
143   Вызывает OutData.RegionVertexCoords.Emplace((TransformedPoint - MinBounds) * RecipBoundsSize)
```

<a id="sym-266922"></a>

## UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion::__anondd0f33f60102

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 71 · function

```
UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion::__anondd0f33f60102(int32 FaceIndex)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [&SourceMesh, &Centroid]
72 Объявляет — UE::Geometry::FDistPoint3Triangle3d DistQuery = UE::Geometry::TMeshQueries<UE::Geometry::FDynamicMesh3>::TriangleDistance(SourceMesh, FaceIndex, Centroid);
74 Объявляет — FVector3f TangentU, TangentV, Normal;
75 Возвращает Private::CalculateFrameFromAttributes(SourceMesh, FaceIndex, FVector3f(DistQuery.TriangleBaryCoords), TangentU, TangentV, Normal)
```

<a id="sym-266923"></a>

## UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion::__anondd0f33f60202

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 81 · function

```
UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion::__anondd0f33f60202(int32 FaceIndex)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [&SourceMesh]
82 Объявляет — UE::Geometry::FTriangle3d Tri;
83 Вызывает SourceMesh.GetTriVertices(FaceIndex, Tri.V[0], Tri.V[1], Tri.V[2])
85 Объявляет — FVector3f TangentU, TangentV, Normal;
86 Возвращает Private::CalculateTriangleFrameNoAttributes(Tri, TangentU, TangentV, Normal)
```

<a id="sym-266924"></a>

## UE::MeshResizing::FCustomRegionResizing::CalculateFrameForCustomRegion

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 147 · function

```
bool UE::MeshResizing::FCustomRegionResizing::CalculateFrameForCustomRegion(const UE::Geometry::FDynamicMesh3 & SourceMesh,const FMeshResizingCustomRegion & BindingGroup,FVector3d & OutOrigin,FVector3f & OutTangentU,FVector3f & OutTangentV,FVector3f & OutNormal)
```

AST · строки 147–164

```
150 Объявляет — UE::Geometry::FTriangle3d Triangle;
151 Вызывает SourceMesh.GetTriVertices(BindingGroup.SourceFaceIndex, Triangle.V[0], Triangle.V[1], Triangle.V[2])
153 Записывает в OutOrigin значение Triangle.BarycentricPoint(FVector(BindingGroup.SourceBaryCoords))
155 Объявляет — const bool bHasValidNormalAndTangentLayers = SourceMesh.HasAttributes() && SourceMesh.Attributes()->NumNormalLayers() >= 2;
156 Если (bHasValidNormalAndTangentLayers)
158   Возвращает Private::CalculateFrameFromAttributes(SourceMesh, BindingGroup.SourceFaceIndex, BindingGroup.SourceBaryCoords, OutTangentU, OutTangentV, OutNormal)
160 Иначе
162   Возвращает Private::CalculateTriangleFrameNoAttributes(Triangle, OutTangentU, OutTangentV, OutNormal)
```

<a id="sym-266925"></a>

## UE::MeshResizing::FCustomRegionResizing::InterpolateCustomRegionPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/CustomRegionResizing.cpp, строка 166 · function

```
void UE::MeshResizing::FCustomRegionResizing::InterpolateCustomRegionPoints(const FMeshResizingCustomRegion & BindingGroup,const TConstArrayView<FVector3d> & BoundsCorners,TArrayView<FVector3f> BoundPositions)
```

AST · строки 166–196

```
168 Вызывает check(BoundsCorners.Num() == 8)
169 Цикл — for (int32 Index = 0; Index < BindingGroup.RegionVertices.Num(); ++Index)
171   Если (BoundPositions.IsValidIndex(BindingGroup.RegionVertices[Index]))
183     Объявляет — const FVector3d X00 = BoundsCorners[0] * (1. - BindingGroup.RegionVertexCoords[Index].X) + BoundsCorners[4] * BindingGroup.RegionVertexCoords[Index].X;
184     Объявляет — const FVector3d X01 = BoundsCorners[1] * (1. - BindingGroup.RegionVertexCoords[Index].X) + BoundsCorners[5] * BindingGroup.RegionVertexCoords[Index].X;
185     Объявляет — const FVector3d X10 = BoundsCorners[2] * (1. - BindingGroup.RegionVertexCoords[Index].X) + BoundsCorners[6] * BindingGroup.RegionVertexCoords[Index].X;
186     Объявляет — const FVector3d X11 = BoundsCorners[3] * (1. - BindingGroup.RegionVertexCoords[Index].X) + BoundsCorners[7] * BindingGroup.RegionVertexCoords[Index].X;
188     Объявляет — const FVector X0 = X00 * (1. - BindingGroup.RegionVertexCoords[Index].Y) + X10 * BindingGroup.RegionVertexCoords[Index].Y;
189     Объявляет — const FVector X1 = X01 * (1. - BindingGroup.RegionVertexCoords[Index].Y) + X11 * BindingGroup.RegionVertexCoords[Index].Y;
191     Объявляет — const FVector X = X0 * (1. - BindingGroup.RegionVertexCoords[Index].Z) + X1 * BindingGroup.RegionVertexCoords[Index].Z;
193     Записывает в BoundPositions[BindingGroup.RegionVertices[Index]] значение FVector3f(X)
```

<a id="sym-266926"></a>

## UE::MeshResizing::FShearConstraint::FShearConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 13 · function

```
UE::MeshResizing::FShearConstraint::FShearConstraint(float ShearConstraintStrength,const TArray<float> & ShearConstraintWeights,const int32 InNumParticles)
```

AST · строки 13–22

```
14 Инициализирует — : NumParticles(InNumParticles) , ShearWeightMap(Chaos::Softs::FSolverVec2(0.f, ShearConstraintStrength), ShearConstraintWeights, NumParticles)
17 Если (!ShearWeightMap.HasWeightMap())
20   Вызывает ShearWeightMap.SetWeightedValue(Chaos::Softs::FSolverVec2(ShearConstraintStrength, ShearConstraintStrength))
```

<a id="sym-266927"></a>

## UE::MeshResizing::FShearConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 24 · function

```
void UE::MeshResizing::FShearConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh) const
```

AST · строки 24–123

```
26 Вызывает check(ResizedMesh.MaxVertexID() <= NumParticles)
27 Объявляет — using namespace UE::Geometry;
28 Объявляет — using namespace Chaos::Softs;
31 Объявляет — UE::Geometry::FDynamicMesh3 ResizedMesh0;
32 Вызывает ResizedMesh0.Copy(ResizedMesh)
34 Перебор — for (int32 TriIndex : ResizedMesh.TriangleIndicesItr())
36   Объявляет — const FIndex3i& Tri = ResizedMesh.GetTriangleRef(TriIndex);
37   Если (!ensure(BaseMesh.IsVertex(Tri[0]) && BaseMesh.IsVertex(Tri[1]) && BaseMesh.IsVertex(Tri[2])))
39     Переходит к следующей итерации — continue;
41   Объявляет — const float Shear0 = ShearWeightMap.GetValue(Tri[0]);
42   Объявляет — const float Shear1 = ShearWeightMap.GetValue(Tri[1]);
43   Объявляет — const float Shear2 = ShearWeightMap.GetValue(Tri[2]);
44   Если (Shear0 == 0.f && Shear1 == 0.f && Shear2 == 0.f)
46     Переходит к следующей итерации — continue;
51   Объявляет — const FVector3d& X0 = BaseMesh.GetVertexRef(Tri[0]);
52   Объявляет — const FVector3d& X1 = BaseMesh.GetVertexRef(Tri[1]);
53   Объявляет — const FVector3d& X2 = BaseMesh.GetVertexRef(Tri[2]);
55   Объявляет — const FVector3d X10 = X1 - X0;
56   Объявляет — const FVector3d X20 = X2 - X0;
57   Объявляет — const FVector3d X10xX20 = FVector3d::CrossProduct(X10, X20).GetSafeNormal(UE_SMALL_NUMBER);
60   Если (X10xX20.IsNearlyZero())
62     Переходит к следующей итерации — continue;
65   Объявляет — const FVector3d P0 = ResizedMesh0.GetVertex(Tri[0]);
66   Объявляет — const FVector3d P1 = ResizedMesh0.GetVertex(Tri[1]);
67   Объявляет — const FVector3d P2 = ResizedMesh0.GetVertex(Tri[2]);
68   Объявляет — const FVector3d P10 = P1 - P0;
69   Объявляет — const FVector3d P20 = P2 - P0;
70   Объявляет — const FVector3d P10xP20 = FVector3d::CrossProduct(P10, P20).GetSafeNormal(UE_SMALL_NUMBER);
71   Если (P10xP20.IsNearlyZero())
73     Переходит к следующей итерации — continue;
75   Объявляет — const FMatrix3d PMat(P10, P20, P10xP20, false);
76   Объявляет — const FMatrix3d XMat(X10, X20, X10xX20, false);
77   Объявляет — const FMatrix3d XMatInv = XMat.Inverse();
78   Объявляет — const FMatrix3d TransformMat = PMat * XMatInv;
79   Объявляет — const FMatrix3d TransformMatT = TransformMat.Transpose();
81   Объявляет — TMatrix<double> TransformMat44(TransformMatT.Row0, TransformMatT.Row1, TransformMatT.Row2, FVector3d::ZeroVector);
83   Вызывает check(TransformMat44.TransformPosition(X10).Equals(P10))
84   Вызывает check(TransformMat44.TransformPosition(X20).Equals(P20))
85   Вызывает check(TransformMat44.TransformPosition(X10xX20).Equals(P10xP20))
87   Объявляет — TVector<double> Scale = TransformMat44.ExtractScaling();
88   Если (TransformMat44.Determinant() < 0.f)
92     Обновляет Scale.X операцией *= с -1.f
93     Вызывает TransformMat44.SetAxis(0, -TransformMat44.GetScaledAxis(EAxis::X))
96   Объявляет — TQuat<double> InRotation = TQuat<double>(TransformMat44);
99   Объявляет — const FVector3d PInit0 = InitialResizedMesh.GetVertex(Tri[0]);
100   Объявляет — const FVector3d PInit1 = InitialResizedMesh.GetVertex(Tri[1]);
101   Объявляет — const FVector3d PInit2 = InitialResizedMesh.GetVertex(Tri[2]);
103   Объявляет — FVector3d P10New = X10.GetSafeNormal() * (PInit1 - PInit0).Length();
104   Записывает в P10New значение InRotation.RotateVector(P10New)
105   Вызывает check(!DO_NAN_CHECK || !P10New.ContainsNaN())
107   Объявляет — FVector3d P20New = X20.GetSafeNormal() * (PInit2 - PInit0).Length();
108   Записывает в P20New значение InRotation.RotateVector(P20New)
109   Вызывает check(!DO_NAN_CHECK || !P20New.ContainsNaN())
110   Объявляет — const FVector3d Delta20 = P20New - P20;
111   Объявляет — const FVector3d Delta10 = P10New - P10;
115   Объявляет — const FVector3d P1New = ResizedMesh.GetVertex(Tri[1]) + Shear1 * Delta10;
116   Объявляет — const FVector3d P2New = ResizedMesh.GetVertex(Tri[2]) + Shear2 * Delta20;
117   Объявляет — const FVector3d P0New = ResizedMesh.GetVertex(Tri[0]) - Shear0 * (Delta10 + Delta20);
119   Вызывает ResizedMesh.SetVertex(Tri[0], P0New)
120   Вызывает ResizedMesh.SetVertex(Tri[1], P1New)
121   Вызывает ResizedMesh.SetVertex(Tri[2], P2New)
```

<a id="sym-266928"></a>

## UE::MeshResizing::FShearConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 125 · function

```
void UE::MeshResizing::FShearConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh,const TArray<float> & InvMass) const
```

AST · строки 125–229

```
127 Если (!ensure(InvMass.Num() == NumParticles))
129   Завершает вызов без значения
131 Вызывает check(ResizedMesh.MaxVertexID() <= NumParticles)
132 Объявляет — using namespace UE::Geometry;
133 Объявляет — using namespace Chaos::Softs;
137 Перебор — for (int32 TriIndex : ResizedMesh.TriangleIndicesItr())
139   Объявляет — const FIndex3i& Tri = ResizedMesh.GetTriangleRef(TriIndex);
140   Если (!ensure(BaseMesh.IsVertex(Tri[0]) && BaseMesh.IsVertex(Tri[1]) && BaseMesh.IsVertex(Tri[2])))
142     Переходит к следующей итерации — continue;
144   Объявляет — const float Shear0 = ShearWeightMap.GetValue(Tri[0]);
145   Объявляет — const float Shear1 = ShearWeightMap.GetValue(Tri[1]);
146   Объявляет — const float Shear2 = ShearWeightMap.GetValue(Tri[2]);
147   Если (Shear0 == 0.f && Shear1 == 0.f && Shear2 == 0.f)
149     Переходит к следующей итерации — continue;
154   Объявляет — const FVector3d& X0 = BaseMesh.GetVertexRef(Tri[0]);
155   Объявляет — const FVector3d& X1 = BaseMesh.GetVertexRef(Tri[1]);
156   Объявляет — const FVector3d& X2 = BaseMesh.GetVertexRef(Tri[2]);
158   Объявляет — const FVector3d X10 = X1 - X0;
159   Объявляет — const FVector3d X20 = X2 - X0;
160   Объявляет — const FVector3d X10xX20 = FVector3d::CrossProduct(X10, X20).GetSafeNormal(UE_SMALL_NUMBER);
163   Если (X10xX20.IsNearlyZero())
165     Переходит к следующей итерации — continue;
168   Объявляет — const FVector3d P0 = ResizedMesh.GetVertex(Tri[0]);
169   Объявляет — const FVector3d P1 = ResizedMesh.GetVertex(Tri[1]);
170   Объявляет — const FVector3d P2 = ResizedMesh.GetVertex(Tri[2]);
171   Объявляет — const FVector3d P10 = P1 - P0;
172   Объявляет — const FVector3d P20 = P2 - P0;
173   Объявляет — const FVector3d P10xP20 = FVector3d::CrossProduct(P10, P20).GetSafeNormal(UE_SMALL_NUMBER);
174   Если (P10xP20.IsNearlyZero())
176     Переходит к следующей итерации — continue;
178   Объявляет — const FMatrix3d PMat(P10, P20, P10xP20, false);
179   Объявляет — const FMatrix3d XMat(X10, X20, X10xX20, false);
180   Объявляет — const FMatrix3d XMatInv = XMat.Inverse();
181   Объявляет — const FMatrix3d TransformMat = PMat * XMatInv;
182   Объявляет — const FMatrix3d TransformMatT = TransformMat.Transpose();
184   Объявляет — TMatrix<double> TransformMat44(TransformMatT.Row0, TransformMatT.Row1, TransformMatT.Row2, FVector3d::ZeroVector);
186   Вызывает check(TransformMat44.TransformPosition(X10).Equals(P10))
187   Вызывает check(TransformMat44.TransformPosition(X20).Equals(P20))
188   Вызывает check(TransformMat44.TransformPosition(X10xX20).Equals(P10xP20))
190   Объявляет — TVector<double> Scale = TransformMat44.ExtractScaling();
191   Если (TransformMat44.Determinant() < 0.f)
195     Обновляет Scale.X операцией *= с -1.f
196     Вызывает TransformMat44.SetAxis(0, -TransformMat44.GetScaledAxis(EAxis::X))
199   Объявляет — TQuat<double> InRotation = TQuat<double>(TransformMat44);
202   Объявляет — const FVector3d PInit0 = InitialResizedMesh.GetVertex(Tri[0]);
203   Объявляет — const FVector3d PInit1 = InitialResizedMesh.GetVertex(Tri[1]);
204   Объявляет — const FVector3d PInit2 = InitialResizedMesh.GetVertex(Tri[2]);
206   Объявляет — FVector3d P10New = X10.GetSafeNormal() * (PInit1 - PInit0).Length();
207   Записывает в P10New значение InRotation.RotateVector(P10New)
208   Вызывает check(!DO_NAN_CHECK || !P10New.ContainsNaN())
210   Объявляет — FVector3d P20New = X20.GetSafeNormal() * (PInit2 - PInit0).Length();
211   Записывает в P20New значение InRotation.RotateVector(P20New)
212   Вызывает check(!DO_NAN_CHECK || !P20New.ContainsNaN())
213   Объявляет — const FSolverReal InvM0 = InvMass[Tri[0]];
214   Объявляет — const FSolverReal InvM1 = InvMass[Tri[1]];
215   Объявляет — const FSolverReal InvM2 = InvMass[Tri[2]];
216   Если (InvM2 != (FSolverReal)0. || InvM0 != (FSolverReal)0.)
218     Объявляет — const FVector3d Delta20 = (P20New - P20) / (InvM2 + InvM0);
219     Вызывает ResizedMesh.SetVertex(Tri[0], ResizedMesh.GetVertex(Tri[0]) - Shear0 * Delta20 * InvM0)
220     Вызывает ResizedMesh.SetVertex(Tri[2], ResizedMesh.GetVertex(Tri[2]) + Shear2 * Delta20 * InvM2)
222   Если (InvM1 != (FSolverReal)0. || InvM0 != (FSolverReal)0.)
224     Объявляет — const FVector3d Delta10 = (P10New - P10) / (InvM1 + InvM0);
225     Вызывает ResizedMesh.SetVertex(Tri[0], ResizedMesh.GetVertex(Tri[0]) - Shear0 * Delta10 * InvM0)
226     Вызывает ResizedMesh.SetVertex(Tri[1], ResizedMesh.GetVertex(Tri[1]) + Shear1 * Delta10 * InvM1)
```

<a id="sym-266929"></a>

## UE::MeshResizing::FEdgeConstraint::FEdgeConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 231 · function

```
UE::MeshResizing::FEdgeConstraint::FEdgeConstraint(float EdgeConstraintStrength,const TArray<float> & EdgeConstraintWeights,const int32 InNumParticles)
```

AST · строки 231–240

```
232 Инициализирует — : NumParticles(InNumParticles) , EdgeWeightMap(Chaos::Softs::FSolverVec2(0.f, EdgeConstraintStrength), EdgeConstraintWeights, NumParticles)
235 Если (!EdgeWeightMap.HasWeightMap())
238   Вызывает EdgeWeightMap.SetWeightedValue(Chaos::Softs::FSolverVec2(EdgeConstraintStrength, EdgeConstraintStrength))
```

<a id="sym-266930"></a>

## UE::MeshResizing::FEdgeConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 242 · function

```
void UE::MeshResizing::FEdgeConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh,const TArray<float> & InvMass) const
```

AST · строки 242–288

```
244 Если (!ensure(InvMass.Num() == NumParticles))
246   Завершает вызов без значения
248 Вызывает check(ResizedMesh.MaxVertexID() <= NumParticles)
249 Объявляет — using namespace UE::Geometry;
253 Перебор — for (int32 EdgeIndex : ResizedMesh.EdgeIndicesItr())
255   Объявляет — const FDynamicMesh3::FEdge& Edge = ResizedMesh.GetEdgeRef(EdgeIndex);
256   Объявляет — int VertIndex0 = Edge.Vert[0];
257   Объявляет — int VertIndex1 = Edge.Vert[1];
258   Если (!ensure(ResizedMesh.IsVertex(VertIndex0) && ResizedMesh.IsVertex(VertIndex1) && InvMass.IsValidIndex(VertIndex0) && InvMass.IsValidIndex(VertIndex1)))
261     Переходит к следующей итерации — continue;
263   Объявляет — const FSolverReal EdgeWeight0 = EdgeWeightMap.GetValue(VertIndex0);
264   Объявляет — const FSolverReal EdgeWeight1 = EdgeWeightMap.GetValue(VertIndex1);
265   Если (EdgeWeight0 == 0.f && EdgeWeight1 == 0.f)
267     Переходит к следующей итерации — continue;
270   Объявляет — const FVector3d P0 = ResizedMesh.GetVertex(VertIndex0);
271   Объявляет — const FVector3d P1 = ResizedMesh.GetVertex(VertIndex1);
272   Объявляет — const FSolverReal InvM0 = InvMass[VertIndex0];
273   Объявляет — const FSolverReal InvM1 = InvMass[VertIndex1];
275   Если (InvM0 == (FSolverReal)0. && InvM1 == (FSolverReal)0.)
277     Переходит к следующей итерации — continue;
279   Объявляет — const FSolverReal CombinedInvMass = InvM0 + InvM1;
280   Объявляет — const float InitialResizedLength = (InitialResizedMesh.GetVertex(VertIndex0) - InitialResizedMesh.GetVertex(VertIndex1)).Size();
281   Объявляет — const FVector3d Direction = (P0 - P1).GetSafeNormal();
282   Объявляет — const double Distance = (P0 - P1).Size();
284   Объявляет — const FVector3d Delta = (Distance - InitialResizedLength) * Direction / CombinedInvMass;
285   Вызывает ResizedMesh.SetVertex(VertIndex0, P0 - InvM0 * Delta * EdgeWeight0)
286   Вызывает ResizedMesh.SetVertex(VertIndex1, P1 + InvM1 * Delta * EdgeWeight1)
```

<a id="sym-266931"></a>

## UE::MeshResizing::SafeDivide

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 291 · function

```
TNum UE::MeshResizing::SafeDivide(const TNum & Numerator,const FSolverReal & Denominator)
```

AST · строки 291–296

```
293 Если (Denominator > SMALL_NUMBER)
294   Возвращает Numerator / Denominator
295 Возвращает TNum(0)
```

<a id="sym-266932"></a>

## UE::MeshResizing::GetGradients

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 298 · function

```
TStaticArray<FVector3d,4> UE::MeshResizing::GetGradients(const UE::Geometry::FDynamicMesh3 & Mesh,const Chaos::TVec4<int32> & Constraint)
```

AST · строки 298–335

```
300 Объявляет — const FVector3d P1 = Mesh.GetVertex(Constraint[0]);
301 Объявляет — const FVector3d P2 = Mesh.GetVertex(Constraint[1]);
302 Объявляет — const FVector3d P3 = Mesh.GetVertex(Constraint[2]);
303 Объявляет — const FVector3d P4 = Mesh.GetVertex(Constraint[3]);
305 Объявляет — TStaticArray<FVector3d, 4> Grads;
309 Объявляет — const FVector3d SharedEdgeNormalized = (P2 - P1).GetSafeNormal();
310 Объявляет — const FVector3d P13CrossP23 = FVector3d::CrossProduct(P1 - P3, P2 - P3);
311 Объявляет — const FSolverReal Normal1Len = P13CrossP23.Size();
312 Объявляет — const FVector3d Normal1 = P13CrossP23.GetSafeNormal();
313 Объявляет — const FVector3d P24CrossP14 = FVector3d::CrossProduct(P2 - P4, P1 - P4);
314 Объявляет — const FSolverReal Normal2Len = P24CrossP14.Size();
315 Объявляет — const FVector3d Normal2 = P24CrossP14.GetSafeNormal();
317 Объявляет — const FVector3d N2CrossN1 = FVector3d::CrossProduct(Normal2, Normal1);
319 Объявляет — const FSolverReal CosPhi = FMath::Clamp(FVector3d::DotProduct(Normal1, Normal2), (FSolverReal)-1, (FSolverReal)1);
320 Объявляет — const FSolverReal SinPhi = FMath::Clamp(FVector3d::DotProduct(N2CrossN1, SharedEdgeNormalized), (FSolverReal)-1, (FSolverReal)1);
322 Объявляет — const FVector3d DPhiDN1_OverNormal1Len = SafeDivide(CosPhi * FVector3d::CrossProduct(SharedEdgeNormalized, Normal2) - SinPhi * Normal2, Normal1Len);
323 Объявляет — const FVector3d DPhiDN2_OverNormal2Len = SafeDivide(CosPhi * FVector3d::CrossProduct(Normal1, SharedEdgeNormalized) - SinPhi * Normal1, Normal2Len);
325 Объявляет — const FVector3d DPhiDP13 = FVector3d::CrossProduct(P2 - P3, DPhiDN1_OverNormal1Len);
326 Объявляет — const FVector3d DPhiDP23 = FVector3d::CrossProduct(DPhiDN1_OverNormal1Len, P1 - P3);
327 Объявляет — const FVector3d DPhiDP24 = FVector3d::CrossProduct(P1 - P4, DPhiDN2_OverNormal2Len);
328 Объявляет — const FVector3d DPhiDP14 = FVector3d::CrossProduct(DPhiDN2_OverNormal2Len, P2 - P4);
330 Записывает в Grads[0] значение DPhiDP13 + DPhiDP14
331 Записывает в Grads[1] значение DPhiDP23 + DPhiDP24
332 Записывает в Grads[2] значение -DPhiDP13 - DPhiDP23
333 Записывает в Grads[3] значение -DPhiDP14 - DPhiDP24
334 Возвращает Grads
```

<a id="sym-266933"></a>

## UE::MeshResizing::CalcAngle

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 337 · function

```
FSolverReal UE::MeshResizing::CalcAngle(const FVector3d & P1,const FVector3d & P2,const FVector3d & P3,const FVector3d & P4)
```

AST · строки 337–347

```
339 Объявляет — const FVector3d Normal1 = FVector3d::CrossProduct(P1 - P3, P2 - P3).GetSafeNormal();
340 Объявляет — const FVector3d Normal2 = FVector3d::CrossProduct(P2 - P4, P1 - P4).GetSafeNormal();
342 Объявляет — const FVector3d SharedEdge = (P2 - P1).GetSafeNormal();
344 Объявляет — const FSolverReal CosPhi = FMath::Clamp(FVector3d::DotProduct(Normal1, Normal2), (FSolverReal)-1, (FSolverReal)1);
345 Объявляет — const FSolverReal SinPhi = FMath::Clamp(FVector3d::DotProduct(FVector3d::CrossProduct(Normal2, Normal1), SharedEdge), (FSolverReal)-1, (FSolverReal)1);
346 Возвращает FMath::Atan2(SinPhi, CosPhi)
```

<a id="sym-266934"></a>

## UE::MeshResizing::FBendingConstraint::FBendingConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 349 · function

```
UE::MeshResizing::FBendingConstraint::FBendingConstraint(const UE::Geometry::FDynamicMesh3 & BaseMesh,float BendingConstraintStrength,const TArray<float> & BendingConstraintWeights,const int32 InNumParticles)
```

AST · строки 349–383

```
350 Инициализирует — : NumParticles(InNumParticles) , BendingConstraintWeightMap(Chaos::Softs::FSolverVec2(0.f, BendingConstraintStrength), BendingConstraintWeights, NumParticles)
353 Если (!BendingConstraintWeightMap.HasWeightMap())
356   Вызывает BendingConstraintWeightMap.SetWeightedValue(Chaos::Softs::FSolverVec2(BendingConstraintStrength, BendingConstraintStrength))
359 Объявляет — Chaos::FTriangleMesh TriangleMesh;
360 Объявляет — TArray<Chaos::TVec3<int32>> Elements;
361 Перебор — for (int32 TriIndex : BaseMesh.TriangleIndicesItr())
363   Вызывает Elements.Add( { BaseMesh.GetTriangleRef(TriIndex)[0], BaseMesh.GetTriangleRef(TriIndex)[1], BaseMesh.GetTriangleRef(TriIndex)[2]})
369 Вызывает TriangleMesh.Init(MoveTemp(Elements), 0, NumParticles - 1)
370 Записывает в Constraints значение TriangleMesh.GetUniqueAdjacentElements()
373 Вызывает RestAngles.Reset(Constraints.Num())
374 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
376   Объявляет — const Chaos::TVec4<int32>& Constraint = Constraints[ConstraintIndex];
377   Объявляет — const FVector3d& P1 = BaseMesh.GetVertex(Constraint[0]);
378   Объявляет — const FVector3d& P2 = BaseMesh.GetVertex(Constraint[1]);
379   Объявляет — const FVector3d& P3 = BaseMesh.GetVertex(Constraint[2]);
380   Объявляет — const FVector3d& P4 = BaseMesh.GetVertex(Constraint[3]);
381   Вызывает RestAngles.Add(FMath::Clamp(CalcAngle(P1, P2, P3, P4), -UE_PI, UE_PI))
```

<a id="sym-266935"></a>

## UE::MeshResizing::FBendingConstraint::GetScalingFactor

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 385 · function

```
FSolverReal UE::MeshResizing::FBendingConstraint::GetScalingFactor(const UE::Geometry::FDynamicMesh3 & Mesh,int32 ConstraintIndex,const TStaticArray<FVector3d,4> & Grads,const FSolverReal ExpStiffnessValue,const TArray<float> & InvMass) const
```

AST · строки 385–398

```
387 Объявляет — const Chaos::TVec4<int32>& Constraint = Constraints[ConstraintIndex];
388 Объявляет — const FVector3d P1 = Mesh.GetVertex(Constraint[0]);
389 Объявляет — const FVector3d P2 = Mesh.GetVertex(Constraint[1]);
390 Объявляет — const FVector3d P3 = Mesh.GetVertex(Constraint[2]);
391 Объявляет — const FVector3d P4 = Mesh.GetVertex(Constraint[3]);
392 Объявляет — const FSolverReal Angle = CalcAngle(P1, P2, P3, P4);
393 Объявляет — const FSolverReal Denom = (InvMass[Constraint[0]] * Grads[0].SizeSquared() + InvMass[Constraint[1]] * Grads[1].SizeSquared() + InvMass[Constraint[2]] * Grads[2].SizeSquared() + InvMass[Constraint[3]] * Grads[3].SizeSquared());
395 Объявляет — constexpr FSolverReal SingleStepAngleLimit = (FSolverReal)(UE_PI * .25f);
396 Объявляет — const FSolverReal Delta = FMath::Clamp(ExpStiffnessValue * (Angle - RestAngles[ConstraintIndex]), -SingleStepAngleLimit, SingleStepAngleLimit);
397 Возвращает SafeDivide(Delta, Denom)
```

<a id="sym-266936"></a>

## UE::MeshResizing::FBendingConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 400 · function

```
void UE::MeshResizing::FBendingConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const TArray<float> & InvMass) const
```

AST · строки 400–426

```
402 Если (!ensure(InvMass.Num() == NumParticles))
404   Завершает вызов без значения
406 Вызывает check(ResizedMesh.MaxVertexID() <= NumParticles)
407 Объявляет — using namespace UE::Geometry;
410 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
412   Объявляет — const Chaos::TVec4<int32>& Constraint = Constraints[ConstraintIndex];
413   Объявляет — const int32 i1 = Constraint[0];
414   Объявляет — const int32 i2 = Constraint[1];
415   Объявляет — const int32 i3 = Constraint[2];
416   Объявляет — const int32 i4 = Constraint[3];
417   Объявляет — const TStaticArray<FVector3d, 4> Grads = GetGradients(ResizedMesh, Constraint);
418   Объявляет — const FSolverReal StiffnessValue = (BendingConstraintWeightMap.GetValue(i1) + BendingConstraintWeightMap.GetValue(i2) + BendingConstraintWeightMap.GetValue(i3) + BendingConstraintWeightMap.GetValue(i4)) / 4;
419   Объявляет — const FSolverReal S = GetScalingFactor(ResizedMesh, ConstraintIndex, Grads, StiffnessValue, InvMass);
421   Вызывает ResizedMesh.SetVertex(i1, ResizedMesh.GetVertex(i1) - S * InvMass[i1] * Grads[0])
422   Вызывает ResizedMesh.SetVertex(i2, ResizedMesh.GetVertex(i2) - S * InvMass[i2] * Grads[1])
423   Вызывает ResizedMesh.SetVertex(i3, ResizedMesh.GetVertex(i3) - S * InvMass[i3] * Grads[2])
424   Вызывает ResizedMesh.SetVertex(i4, ResizedMesh.GetVertex(i4) - S * InvMass[i4] * Grads[3])
```

<a id="sym-266937"></a>

## UE::MeshResizing::FExternalForceConstraint::FExternalForceConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 428 · function

```
UE::MeshResizing::FExternalForceConstraint::FExternalForceConstraint(const TArray<FVector3d> & InParticleExternalForce,const int32 InNumParticles)
```

AST · строки 428–430

```
429 Инициализирует — : NumParticles(InNumParticles) , ParticleExternalForce(InParticleExternalForce)
430 Пустое тело функции.
```

<a id="sym-266938"></a>

## UE::MeshResizing::FExternalForceConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/Mesh3DConstraints.cpp, строка 432 · function

```
void UE::MeshResizing::FExternalForceConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const TArray<float> & InvMass) const
```

AST · строки 432–453

```
434 Если (!ensure(InvMass.Num() == NumParticles))
436   Завершает вызов без значения
438 Вызывает check(ResizedMesh.MaxVertexID() <= NumParticles)
439 Объявляет — using namespace UE::Geometry;
441 Перебор — for (int32 VertexIndex : ResizedMesh.VertexIndicesItr())
443   Если (!ensure(ResizedMesh.IsVertex(VertexIndex) && InvMass.IsValidIndex(VertexIndex) && ParticleExternalForce.IsValidIndex(VertexIndex)))
445     Переходит к следующей итерации — continue;
448   Объявляет — const FVector3d P0 = ResizedMesh.GetVertex(VertexIndex);
449   Объявляет — const FSolverReal InvM0 = InvMass[VertexIndex];
451   Вызывает ResizedMesh.SetVertex(VertexIndex, P0 + InvM0 * ParticleExternalForce[VertexIndex])
```

<a id="sym-266939"></a>

## UE::MeshResizing::FMeshResizingCoreModule::StartupModule

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/MeshResizingCoreModule.cpp, строка 10 · function

```
void UE::MeshResizing::FMeshResizingCoreModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-266940"></a>

## UE::MeshResizing::FMeshResizingCoreModule::ShutdownModule

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/MeshResizingCoreModule.cpp, строка 14 · function

```
void UE::MeshResizing::FMeshResizingCoreModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-266941"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/MeshResizingCoreModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(UE::MeshResizing::FMeshResizingCoreModule,MeshResizingCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-266942"></a>

## UE::MeshResizing::Private::UpdateInterpolationData

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 16 · function

```
void UE::MeshResizing::Private::UpdateInterpolationData(const GroomBinding_RBFWeighting::FPointsSampler & PointsSampler,const GroomBinding_RBFWeighting::FWeightsBuilder & InterpolationWeights,FMeshResizingRBFInterpolationData & OutData)
```

AST · строки 16–26

```
18 Вызывает OutData.SampleIndices.SetNumUninitialized(PointsSampler.SampleIndices.Num())
19 Цикл — for (int32 Index = 0; Index < PointsSampler.SampleIndices.Num(); ++Index)
21   Записывает в OutData.SampleIndices[Index] значение (int32)PointsSampler.SampleIndices[Index]
24 Записывает в OutData.SampleRestPositions значение PointsSampler.SamplePositions
25 Записывает в OutData.InterpolationWeights значение InterpolationWeights.InverseEntries
```

<a id="sym-266943"></a>

## UE::MeshResizing::Private::DeformPoint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 28 · function

```
FVector3f UE::MeshResizing::Private::DeformPoint(const FMeshResizingRBFInterpolationData & InterpolationData,const TArray<FVector3f> & SampleDeformations,const FVector3f & RestControlPoint)
```

AST · строки 28–46

```
30 Объявляет — const int32 SampleCount = InterpolationData.SampleRestPositions.Num();
31 Вызывает check(SampleCount + 4 == SampleDeformations.Num())
33 Объявляет — FVector3f ControlPoint = RestControlPoint;
34 Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleCount; ++SampleIndex)
36   Объявляет — const FVector3f PositionDelta = RestControlPoint - InterpolationData.SampleRestPositions[SampleIndex];
37   Объявляет — const float FunctionValue = FMath::Sqrt(FVector3f::DotProduct(PositionDelta, PositionDelta) + 1);
38   Обновляет ControlPoint операцией += с FunctionValue * SampleDeformations[SampleIndex]
40 Обновляет ControlPoint операцией += с SampleDeformations[SampleCount]
41 Обновляет ControlPoint операцией += с SampleDeformations[SampleCount + 1] * RestControlPoint.X
42 Обновляет ControlPoint операцией += с SampleDeformations[SampleCount + 2] * RestControlPoint.Y
43 Обновляет ControlPoint операцией += с SampleDeformations[SampleCount + 3] * RestControlPoint.Z
45 Возвращает ControlPoint
```

<a id="sym-266944"></a>

## UE::MeshResizing::Private::UpdateMeshSamples

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 49 · function

```
void UE::MeshResizing::Private::UpdateMeshSamples(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,TArray<FVector3f> & OutSampleDeformations)
```

AST · строки 49–87

```
51 Объявляет — const int32 MaxSampleCount = TargetPositions.Num();
52 Вызывает check(MaxSampleCount == InterpolationData.SampleIndices.Num())
53 Вызывает check(MaxSampleCount == InterpolationData.SampleRestPositions.Num())
55 Объявляет — const int32 EntryCount = FGroomRBFDeformer::GetEntryCount(MaxSampleCount);
56 Вызывает OutSampleDeformations.SetNum(EntryCount)
58 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(int32(FTaskGraphInterface::Get().GetNumWorkerThreads()), EntryCount), 1);
59 Объявляет — constexpr int32 MinEntryByTask = 10;
60 Объявляет — const int32 EntryByTask = FMath::Max(FMath::DivideAndRoundUp(EntryCount, NumTasks), MinEntryByTask);
61 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(EntryCount, EntryByTask);
62 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
63 Вызывает PendingTasks.Reserve(NumBatches)
65 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
67   Объявляет — const int32 StartIndex = BatchIndex * EntryByTask;
68   Объявляет — int32 EndIndex = (BatchIndex + 1) * EntryByTask;
69   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(EntryCount, EndIndex) : EndIndex
71   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, EntryCount, MaxSampleCount, &OutSampleDeformations, &InterpolationData, &TargetPositions] { for (int32 SampleIndex = StartIndex; SampleIndex < EndIndex; ++SampleIndex) { int32 WeightsOffset = SampleIndex * EntryCount; FVector3f SampleDeformation(FVector3f::ZeroVector); for (int32 Index = 0; Index < MaxSampleCount; ++Index, ++WeightsOffset) { SampleDeformation += InterpolationData.InterpolationWeights[WeightsOffset] * (TargetPositions[Index] - InterpolationData.SampleRestPositions[Index]); } OutSampleDeformations[SampleIndex] = SampleDeformation; } });
84   Вызывает PendingTasks.Add(PendingTask)
86 Вызывает UE::Tasks::Wait(PendingTasks)
```

<a id="sym-266945"></a>

## UE::MeshResizing::Private::UpdateMeshSamples::__anon5c032e0e0102

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 72 · function

```
UE::MeshResizing::Private::UpdateMeshSamples::__anon5c032e0e0102
```

Лямбда AST · строки 72–83

```
71 Захват лямбды — [StartIndex, EndIndex, EntryCount, MaxSampleCount, &OutSampleDeformations, &InterpolationData, &TargetPositions]
73 Цикл — for (int32 SampleIndex = StartIndex; SampleIndex < EndIndex; ++SampleIndex)
75   Объявляет — int32 WeightsOffset = SampleIndex * EntryCount;
76   Объявляет — FVector3f SampleDeformation(FVector3f::ZeroVector);
77   Цикл — for (int32 Index = 0; Index < MaxSampleCount; ++Index, ++WeightsOffset)
79     Обновляет SampleDeformation операцией += с InterpolationData.InterpolationWeights[WeightsOffset] * (TargetPositions[Index] - InterpolationData.SampleRestPositions[Index])
81   Записывает в OutSampleDeformations[SampleIndex] значение SampleDeformation
```

<a id="sym-266946"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 90 · function

```
void UE::MeshResizing::Private::ApplyRBFDeformation(const FMeshResizingRBFInterpolationData & InterpolationData,const TArray<FVector3f> & SampleDeformations,bool bInterpolateNormals,UE::Geometry::FDynamicMesh3 & DeformingMesh)
```

AST · строки 90–157

```
92 Объявляет — const int32 SampleCount = InterpolationData.SampleRestPositions.Num();
93 Вызывает check(SampleCount + 4 == SampleDeformations.Num())
95 Объявляет — TArray<UE::Geometry::FDynamicMeshNormalOverlay*> NormalOverlays;
96 Если (bInterpolateNormals)
98   Объявляет — const int32 NumNormalLayers = DeformingMesh.Attributes() ? DeformingMesh.Attributes()->NumNormalLayers() : 0;
99   Вызывает NormalOverlays.Reserve(NumNormalLayers)
101   Цикл — for (int32 NormalLayerId = 0; NormalLayerId < NumNormalLayers; ++NormalLayerId)
103     Если (UE::Geometry::FDynamicMeshNormalOverlay* const Overlay = DeformingMesh.Attributes()->GetNormalLayer(NormalLayerId))
105       Вызывает NormalOverlays.Emplace(Overlay)
110 Объявляет — auto DeformPointLambda = [&SampleDeformations, &InterpolationData](const FVector3f& RestControlPoint) { return DeformPoint(InterpolationData, SampleDeformations, RestControlPoint); };
115 Объявляет — const int32 NumVertexIndices = DeformingMesh.VertexCount();
116 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads(), NumVertexIndices), 1);
117 Объявляет — constexpr int32 MinVerticesByTask = 10;
118 Объявляет — const int32 VerticesByTask = FMath::Max(FMath::Max(FMath::DivideAndRoundUp(NumVertexIndices, NumTasks), MinVerticesByTask), 1);
119 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(NumVertexIndices, VerticesByTask);
120 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
121 Вызывает PendingTasks.Reserve(NumBatches)
123 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
125   Объявляет — const int32 StartIndex = BatchIndex * VerticesByTask;
126   Объявляет — int32 EndIndex = (BatchIndex + 1) * VerticesByTask;
127   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(NumVertexIndices, EndIndex) : EndIndex
129   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&DeformingMesh, StartIndex, EndIndex, BatchIndex, DeformPointLambda, &NormalOverlays] { for (int32 VertexIndex = StartIndex; VertexIndex < EndIndex; VertexIndex++) { check(DeformingMesh.GetVerticesRefCounts().IsValid(VertexIndex)); const FVector3f RestPoint(FVector3f(DeformingMesh.GetVertexRef(VertexIndex))); const FVector3f DeformedPoint = DeformPointLambda(RestPoint); DeformingMesh.SetVertex(VertexIndex, FVector3d(DeformedPoint)); for (UE::Geometry::FDynamicMeshNormalOverlay* const Overlay : NormalOverlays) { Overlay->EnumerateVertexElements(VertexIndex, [&RestPoint, &DeformedPoint, &DeformPointLambda, Overlay](int32 TriangleID, int32 ElementID, const FVector3f& Normal) { const FVector3f RestNormalEnd = RestPoint + Normal; const FVector3f DeformedNormalEnd = DeformPointLambda(RestNormalEnd); const FVector3f DeformedNorml = (DeformedNormalEnd - DeformedPoint).GetSafeNormal(); Overlay->SetElement(ElementID, DeformedNorml); return true; } ); } } });
154   Вызывает PendingTasks.Add(PendingTask)
156 Вызывает UE::Tasks::Wait(PendingTasks)
```

<a id="sym-266947"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0202

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 111 · function

```
UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0202(const FVector3f& RestControlPoint)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&SampleDeformations, &InterpolationData]
112 Возвращает DeformPoint(InterpolationData, SampleDeformations, RestControlPoint)
```

<a id="sym-266948"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0302

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 130 · function

```
UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0302
```

Лямбда AST · строки 130–153

```
129 Захват лямбды — [&DeformingMesh, StartIndex, EndIndex, BatchIndex, DeformPointLambda, &NormalOverlays]
131 Цикл — for (int32 VertexIndex = StartIndex; VertexIndex < EndIndex; VertexIndex++)
133   Вызывает check(DeformingMesh.GetVerticesRefCounts().IsValid(VertexIndex))
134   Объявляет — const FVector3f RestPoint(FVector3f(DeformingMesh.GetVertexRef(VertexIndex)));
135   Объявляет — const FVector3f DeformedPoint = DeformPointLambda(RestPoint);
137   Вызывает DeformingMesh.SetVertex(VertexIndex, FVector3d(DeformedPoint))
139   Перебор — for (UE::Geometry::FDynamicMeshNormalOverlay* const Overlay : NormalOverlays)
141     Вызывает Overlay->EnumerateVertexElements(VertexIndex, [&RestPoint, &DeformedPoint, &DeformPointLambda, Overlay](int32 TriangleID, int32 ElementID, const FVector3f& Normal) { const FVector3f RestNormalEnd = RestPoint + Normal; const FVector3f DeformedNormalEnd = DeformPointLambda(RestNormalEnd); const FVector3f DeformedNorml = (DeformedNormalEnd - DeformedPoint).GetSafeNormal(); Overlay->SetElement(ElementID, DeformedNorml); return true; } )
```

<a id="sym-266949"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0302::__anon5c032e0e0402

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 143 · function

```
UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0302::__anon5c032e0e0402(int32 TriangleID, int32 ElementID, const FVector3f& Normal)
```

Лямбда AST · строки 143–149

```
142 Захват лямбды — [&RestPoint, &DeformedPoint, &DeformPointLambda, Overlay]
144 Объявляет — const FVector3f RestNormalEnd = RestPoint + Normal;
145 Объявляет — const FVector3f DeformedNormalEnd = DeformPointLambda(RestNormalEnd);
146 Объявляет — const FVector3f DeformedNorml = (DeformedNormalEnd - DeformedPoint).GetSafeNormal();
147 Вызывает Overlay->SetElement(ElementID, DeformedNorml)
148 Возвращает true
```

<a id="sym-266950"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 160 · function

```
void UE::MeshResizing::Private::ApplyRBFDeformation(const FMeshResizingRBFInterpolationData & InterpolationData,const TArray<FVector3f> & SampleDeformations,TArrayView<FVector3f> & Positions,TArray<TArrayView<FVector3f>> NormalsArray)
```

AST · строки 160–204

```
162 Объявляет — const int32 SampleCount = InterpolationData.SampleRestPositions.Num();
163 Вызывает check(SampleCount + 4 == SampleDeformations.Num())
165 Объявляет — auto DeformPointLambda = [&SampleDeformations, &InterpolationData](const FVector3f& RestControlPoint) { return DeformPoint(InterpolationData, SampleDeformations, RestControlPoint); };
170 Объявляет — const int32 NumVertexIndices = Positions.Num();
171 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads(), NumVertexIndices), 1);
172 Объявляет — constexpr int32 MinVerticesByTask = 10;
173 Объявляет — const int32 VerticesByTask = FMath::Max(FMath::Min(FMath::DivideAndRoundUp(NumVertexIndices, NumTasks), MinVerticesByTask), 1);
174 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(NumVertexIndices, VerticesByTask);
175 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
176 Вызывает PendingTasks.Reserve(NumBatches)
178 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
180   Объявляет — const int32 StartIndex = BatchIndex * VerticesByTask;
181   Объявляет — int32 EndIndex = (BatchIndex + 1) * VerticesByTask;
182   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(NumVertexIndices, EndIndex) : EndIndex
184   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Positions, StartIndex, EndIndex, BatchIndex, DeformPointLambda, &NormalsArray] { for (int32 VertexIndex = StartIndex; VertexIndex < EndIndex; VertexIndex++) { const FVector3f RestPoint(Positions[VertexIndex]); const FVector3f DeformedPoint = DeformPointLambda(RestPoint); Positions[VertexIndex] = DeformedPoint; for (TArrayView<FVector3f>& Normals : NormalsArray) { const FVector3f RestNormalEnd = RestPoint + Normals[VertexIndex]; const FVector3f DeformedNormalEnd = DeformPointLambda(RestNormalEnd); Normals[VertexIndex] = (DeformedNormalEnd - DeformedPoint).GetSafeNormal(); } } });
201   Вызывает PendingTasks.Add(PendingTask)
203 Вызывает UE::Tasks::Wait(PendingTasks)
```

<a id="sym-266951"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0502

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 166 · function

```
UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0502(const FVector3f& RestControlPoint)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [&SampleDeformations, &InterpolationData]
167 Возвращает DeformPoint(InterpolationData, SampleDeformations, RestControlPoint)
```

<a id="sym-266952"></a>

## UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0602

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 185 · function

```
UE::MeshResizing::Private::ApplyRBFDeformation::__anon5c032e0e0602
```

Лямбда AST · строки 185–200

```
184 Захват лямбды — [&Positions, StartIndex, EndIndex, BatchIndex, DeformPointLambda, &NormalsArray]
186 Цикл — for (int32 VertexIndex = StartIndex; VertexIndex < EndIndex; VertexIndex++)
188   Объявляет — const FVector3f RestPoint(Positions[VertexIndex]);
189   Объявляет — const FVector3f DeformedPoint = DeformPointLambda(RestPoint);
191   Записывает в Positions[VertexIndex] значение DeformedPoint
193   Перебор — for (TArrayView<FVector3f>& Normals : NormalsArray)
195     Объявляет — const FVector3f RestNormalEnd = RestPoint + Normals[VertexIndex];
196     Объявляет — const FVector3f DeformedNormalEnd = DeformPointLambda(RestNormalEnd);
197     Записывает в Normals[VertexIndex] значение (DeformedNormalEnd - DeformedPoint).GetSafeNormal()
```

<a id="sym-266953"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 207 · function

```
void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const UE::Geometry::FDynamicMesh3 & BaseMesh,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

AST · строки 207–218

```
210 Объявляет — TArray<FVector3f> Positions;
211 Вызывает Positions.Reserve(BaseMesh.VertexCount())
212 Перебор — for (const int32 VertexIndex : BaseMesh.VertexIndicesItr())
214   Вызывает Positions.Emplace(FVector3f(BaseMesh.GetVertexRef(VertexIndex)))
217 Вызывает GenerateWeights(TConstArrayView<FVector3f>(Positions), NumInterpolationPoints, OutData)
```

<a id="sym-266954"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 220 · function

```
void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const FMeshDescription & BaseMesh,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

AST · строки 220–244

```
223 Объявляет — TArray<FVector3f> Positions;
224 Объявляет — TArray<int32> CompactToVertID;
225 Вызывает Positions.Reserve(BaseMesh.Vertices().Num())
226 Вызывает CompactToVertID.Reserve(BaseMesh.Vertices().Num())
227 Объявляет — bool bCompactMatchesVertID = true;
228 Перебор — for (const int32 VertexIndex : BaseMesh.Vertices().GetElementIDs())
230   Вызывает Positions.Emplace(BaseMesh.GetVertexPosition(VertexIndex))
231   Объявляет — const int32 CompactIndex = CompactToVertID.Emplace(VertexIndex);
232   Записывает в bCompactMatchesVertID значение bCompactMatchesVertID && (CompactIndex == VertexIndex)
235 Вызывает GenerateWeights(TConstArrayView<FVector3f>(Positions), NumInterpolationPoints, OutData)
236 Если (!bCompactMatchesVertID)
239   Перебор — for (int32& SampleIndex : OutData.SampleIndices)
241     Записывает в SampleIndex значение CompactToVertID[SampleIndex]
```

<a id="sym-266955"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 246 · function

```
void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const TConstArrayView<FVector3f> & SourcePositions,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

AST · строки 246–256

```
249 Объявляет — TArray<bool> ValidPoints;
250 Вызывает ValidPoints.Init(true, SourcePositions.Num())
252 Объявляет — GroomBinding_RBFWeighting::FPointsSampler PointsSampler(ValidPoints, SourcePositions.GetData(), NumInterpolationPoints);
253 Объявляет — const int32 SampleCount = PointsSampler.SamplePositions.Num();
254 Объявляет — GroomBinding_RBFWeighting::FWeightsBuilder InterpolationWeights(SampleCount, SampleCount, PointsSampler.SamplePositions.GetData(), PointsSampler.SamplePositions.GetData());
255 Вызывает Private::UpdateInterpolationData(PointsSampler, InterpolationWeights, OutData)
```

<a id="sym-266956"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateMeshSamples

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 258 · function

```
void UE::MeshResizing::FRBFInterpolation::GenerateMeshSamples(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,TArray<FVector3f> & SampleDeformations)
```

Передаёт управление Private::UpdateMeshSamples с аргументами TargetPositions, InterpolationData, SampleDeformations. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
```

<a id="sym-266957"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 263 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformPoints(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,bool bInterpolateNormals,UE::Geometry::FDynamicMesh3 & DeformingMesh)
```

AST · строки 263–268

```
265 Объявляет — TArray<FVector3f> SampleDeformations;
266 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
267 Вызывает Private::ApplyRBFDeformation(InterpolationData, SampleDeformations, bInterpolateNormals, DeformingMesh)
```

<a id="sym-266958"></a>

## UE::MeshResizing::FRBFInterpolation::DeformCoordinateFrames

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 270 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformCoordinateFrames(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,bool bNormalize,bool bOrthogonalize,TArray<FMatrix44f> & Coordinates)
```

AST · строки 270–320

```
272 Объявляет — TArray<FVector3f> SampleDeformations;
273 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
275 Перебор — for (FMatrix44f& Coord : Coordinates)
277   Объявляет — FVector3f Origin = Coord.GetOrigin();
278   Объявляет — FVector3f TangentU, TangentV, Normal;
279   Вызывает Coord.GetScaledAxes(TangentU, TangentV, Normal)
281   Объявляет — FVector3f TangentUEnd = Origin + TangentU;
282   Объявляет — FVector3f TangentVEnd = Origin + TangentV;
283   Объявляет — FVector3f NormalEnd = Origin + Normal;
284   Записывает в Origin значение Private::DeformPoint(InterpolationData, SampleDeformations, Origin)
285   Записывает в TangentUEnd значение Private::DeformPoint(InterpolationData, SampleDeformations, TangentUEnd)
286   Записывает в TangentVEnd значение Private::DeformPoint(InterpolationData, SampleDeformations, TangentVEnd)
287   Записывает в NormalEnd значение Private::DeformPoint(InterpolationData, SampleDeformations, NormalEnd)
289   Записывает в TangentU значение TangentUEnd - Origin
290   Записывает в TangentV значение TangentVEnd - Origin
291   Записывает в Normal значение NormalEnd - Origin
293   Если (bOrthogonalize)
295     Если (bNormalize)
297       Записывает в Normal значение Normal.GetSafeNormal()
298       Записывает в TangentU значение (TangentU - (TangentU | Normal) * Normal).GetSafeNormal()
299       Записывает в TangentV значение Normal.Cross(TangentU)
301     Иначе
303       Объявляет — const float NormalLenSq = Normal.SquaredLength();
304       Если (NormalLenSq > UE_SMALL_NUMBER)
306         Записывает в TangentU значение (TangentU - (TangentU | Normal) * Normal / NormalLenSq)
308       Записывает в TangentV значение (TangentV.Length() / (FMath::Sqrt(NormalLenSq) * TangentU.Length())) * Normal.Cross(TangentU)
311   Иначе
311     Если (bNormalize)
313       Записывает в Normal значение Normal.GetSafeNormal()
314       Записывает в TangentU значение TangentU.GetSafeNormal()
315       Записывает в TangentV значение TangentV.GetSafeNormal()
318   Вызывает Coord.SetAxes(&TangentU, &TangentV, &Normal, &Origin)
```

<a id="sym-266959"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 322 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArray<FVector3d> & Points)
```

AST · строки 322–346

```
324 Объявляет — TArray<FVector3f> TargetPositions;
325 Вызывает TargetPositions.Reserve(InterpolationData.SampleIndices.Num())
326 Цикл — for (int32 Index = 0; Index < InterpolationData.SampleIndices.Num(); ++Index)
328   Объявляет — const int32 SampleIndex = InterpolationData.SampleIndices[Index];
329   Если (ensure(TargetMesh.IsVertexValid(SampleIndex)))
331     Вызывает TargetPositions.Emplace(TargetMesh.GetVertexPosition(SampleIndex))
333   Иначе
336     Вызывает TargetPositions.Emplace(InterpolationData.SampleRestPositions[Index])
340 Объявляет — TArray<FVector3f> SampleDeformations;
341 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
342 Перебор — for (FVector3d& Point : Points)
344   Записывает в Point значение FVector3d(Private::DeformPoint(InterpolationData, SampleDeformations, FVector3f(Point)))
```

<a id="sym-266960"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 348 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,bool bInterpolateNormals,UE::Geometry::FDynamicMesh3 & DeformingMesh)
```

AST · строки 348–367

```
350 Объявляет — TArray<FVector3f> TargetPositions;
351 Вызывает TargetPositions.Reserve(InterpolationData.SampleIndices.Num())
352 Цикл — for(int32 Index = 0; Index < InterpolationData.SampleIndices.Num(); ++Index)
354   Объявляет — const int32 SampleIndex = InterpolationData.SampleIndices[Index];
355   Если (ensure(TargetMesh.IsVertexValid(SampleIndex)))
357     Вызывает TargetPositions.Emplace(TargetMesh.GetVertexPosition(SampleIndex))
359   Иначе
362     Вызывает TargetPositions.Emplace(InterpolationData.SampleRestPositions[Index])
366 Вызывает DeformPoints(TargetPositions, InterpolationData, bInterpolateNormals, DeformingMesh)
```

<a id="sym-266961"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 369 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArrayView<FVector3f> Points,TArrayView<FVector3f> Normals)
```

AST · строки 369–390

```
371 Объявляет — TArray<FVector3f> TargetPositions;
372 Вызывает TargetPositions.Reserve(InterpolationData.SampleIndices.Num())
373 Цикл — for (int32 Index = 0; Index < InterpolationData.SampleIndices.Num(); ++Index)
375   Объявляет — const int32 SampleIndex = InterpolationData.SampleIndices[Index];
376   Если (ensure(TargetMesh.IsVertexValid(SampleIndex)))
378     Вызывает TargetPositions.Emplace(TargetMesh.GetVertexPosition(SampleIndex))
380   Иначе
383     Вызывает TargetPositions.Emplace(InterpolationData.SampleRestPositions[Index])
387 Объявляет — TArray<FVector3f> SampleDeformations;
388 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
389 Вызывает Private::ApplyRBFDeformation(InterpolationData, SampleDeformations, Points, { Normals })
```

<a id="sym-266962"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Private/MeshResizing/RBFInterpolation.cpp, строка 392 · function

```
void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArrayView<FVector3f> Points,TArrayView<FVector3f> Normals,TArrayView<FVector3f> TangentUs,TArrayView<FVector3f> TangentVs)
```

AST · строки 392–413

```
394 Объявляет — TArray<FVector3f> TargetPositions;
395 Вызывает TargetPositions.Reserve(InterpolationData.SampleIndices.Num())
396 Цикл — for (int32 Index = 0; Index < InterpolationData.SampleIndices.Num(); ++Index)
398   Объявляет — const int32 SampleIndex = InterpolationData.SampleIndices[Index];
399   Если (ensure(TargetMesh.IsVertexValid(SampleIndex)))
401     Вызывает TargetPositions.Emplace(TargetMesh.GetVertexPosition(SampleIndex))
403   Иначе
406     Вызывает TargetPositions.Emplace(InterpolationData.SampleRestPositions[Index])
410 Объявляет — TArray<FVector3f> SampleDeformations;
411 Вызывает Private::UpdateMeshSamples(TargetPositions, InterpolationData, SampleDeformations)
412 Вызывает Private::ApplyRBFDeformation(InterpolationData, SampleDeformations, Points, { Normals, TangentUs, TangentVs })
```

<a id="sym-266963"></a>

## UE::MeshResizing::FBaseBodyTools::AttachVertexMappingData

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/BaseBodyTools.h, строка 21 · prototype

```
UE_API bool UE::MeshResizing::FBaseBodyTools::AttachVertexMappingData(const FName & AttrName,const TArray<int32> & Data,UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266916)

Комментарий исходника

```
@return success
```

<a id="sym-266964"></a>

## UE::MeshResizing::FBaseBodyTools::GenerateResizableProxyFromVertexMappingData

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/BaseBodyTools.h, строка 24 · prototype

```
UE_API bool UE::MeshResizing::FBaseBodyTools::GenerateResizableProxyFromVertexMappingData(const UE::Geometry::FDynamicMesh3 & SourceMesh,const FName & SourceMappingName,const UE::Geometry::FDynamicMesh3 & TargetMesh,const FName & TargetMappingName,UE::Geometry::FDynamicMesh3 & ProxyMesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266917)

Комментарий исходника

```
@return success
```

<a id="sym-266965"></a>

## UE::MeshResizing::FBaseBodyTools::InterpolateResizableProxy

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/BaseBodyTools.h, строка 27 · prototype

```
UE_API bool UE::MeshResizing::FBaseBodyTools::InterpolateResizableProxy(const UE::Geometry::FDynamicMesh3 & SourceMesh,const UE::Geometry::FDynamicMesh3 & TargetMesh,float BlendAlpha,UE::Geometry::FDynamicMesh3 & ProxyMesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266918)

Комментарий исходника

```
@return success
```

<a id="sym-266966"></a>

## FMeshResizingCustomRegion::Reset

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/CustomRegionResizing.h, строка 60 · function

```
void FMeshResizingCustomRegion::Reset()
```

AST · строки 60–67

```
62 Вызывает RegionVertices.Reset()
63 Вызывает RegionVertexCoords.Reset()
64 Записывает в SourceFaceIndex значение INDEX_NONE
65 Записывает в RegionBoundsCentroid значение FVector3f(0.f)
66 Записывает в RegionBoundsExtents значение FVector3f(0.f)
```

<a id="sym-266967"></a>

## FMeshResizingCustomRegion::IsValid

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/CustomRegionResizing.h, строка 69 · function

```
bool FMeshResizingCustomRegion::IsValid() const
```

AST · строки 69–72

```
71 Возвращает SourceFaceIndex != INDEX_NONE && RegionVertices.Num() > 0
```

<a id="sym-266968"></a>

## UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/CustomRegionResizing.h, строка 79 · prototype

```
UE_API void UE::MeshResizing::FCustomRegionResizing::GenerateCustomRegion(const TConstArrayView<FVector3f> & BoundPositions,const UE::Geometry::FDynamicMesh3 & SourceMesh,const TSet<int32> & BoundVertices,FMeshResizingCustomRegion & OutData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266921)

<a id="sym-266969"></a>

## UE::MeshResizing::FCustomRegionResizing::CalculateFrameForCustomRegion

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/CustomRegionResizing.h, строка 80 · prototype

```
UE_API bool UE::MeshResizing::FCustomRegionResizing::CalculateFrameForCustomRegion(const UE::Geometry::FDynamicMesh3 & SourceMesh,const FMeshResizingCustomRegion & BindingGroup,FVector3d & OutOrigin,FVector3f & OutTangentU,FVector3f & OutTangentV,FVector3f & OutNormal)
```

[Разбор связанной реализации](symbols-0267.md#sym-266924)

<a id="sym-266970"></a>

## UE::MeshResizing::FCustomRegionResizing::InterpolateCustomRegionPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/CustomRegionResizing.h, строка 81 · prototype

```
UE_API void UE::MeshResizing::FCustomRegionResizing::InterpolateCustomRegionPoints(const FMeshResizingCustomRegion & BindingGroup,const TConstArrayView<FVector3d> & BoundsCorners,TArrayView<FVector3f> BoundPositions)
```

[Разбор связанной реализации](symbols-0267.md#sym-266925)

<a id="sym-266971"></a>

## UE::MeshResizing::FShearConstraint::FShearConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 19 · prototype

```
UE::MeshResizing::FShearConstraint::FShearConstraint(float ShearConstraintStrength,const TArray<float> & ShearConstraintWeights,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0267.md#sym-266926)

<a id="sym-266972"></a>

## UE::MeshResizing::FShearConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 20 · prototype

```
void UE::MeshResizing::FShearConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266927)

<a id="sym-266973"></a>

## UE::MeshResizing::FShearConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 21 · prototype

```
void UE::MeshResizing::FShearConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh,const TArray<float> & InvMass) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266928)

<a id="sym-266974"></a>

## UE::MeshResizing::FEdgeConstraint::FEdgeConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 31 · prototype

```
UE::MeshResizing::FEdgeConstraint::FEdgeConstraint(float EdgeConstraintStrength,const TArray<float> & EdgeConstraintWeights,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0267.md#sym-266929)

<a id="sym-266975"></a>

## UE::MeshResizing::FEdgeConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 32 · prototype

```
void UE::MeshResizing::FEdgeConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh,const TArray<float> & InvMass) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266930)

<a id="sym-266976"></a>

## UE::MeshResizing::FBendingConstraint::FBendingConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 42 · prototype

```
UE::MeshResizing::FBendingConstraint::FBendingConstraint(const UE::Geometry::FDynamicMesh3 & BaseMesh,float BendingConstraintStrength,const TArray<float> & BendingConstraintWeights,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0267.md#sym-266934)

<a id="sym-266977"></a>

## UE::MeshResizing::FBendingConstraint::GetScalingFactor

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 43 · prototype

```
Chaos::Softs::FSolverReal UE::MeshResizing::FBendingConstraint::GetScalingFactor(const UE::Geometry::FDynamicMesh3 & Mesh,int32 ConstraintIndex,const TStaticArray<FVector3d,4> & Grads,const Chaos::Softs::FSolverReal ExpStiffnessValue,const TArray<float> & InvMass) const
```

Реализация для этой записи пока не установлена.

<a id="sym-266978"></a>

## UE::MeshResizing::FBendingConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 44 · prototype

```
void UE::MeshResizing::FBendingConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const TArray<float> & InvMass) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266936)

<a id="sym-266979"></a>

## UE::MeshResizing::FExternalForceConstraint::FExternalForceConstraint

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 56 · prototype

```
UE::MeshResizing::FExternalForceConstraint::FExternalForceConstraint(const TArray<FVector3d> & InParticleExternalForce,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0267.md#sym-266937)

<a id="sym-266980"></a>

## UE::MeshResizing::FExternalForceConstraint::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/Mesh3DConstraints.h, строка 57 · prototype

```
void UE::MeshResizing::FExternalForceConstraint::Apply(UE::Geometry::FDynamicMesh3 & ResizedMesh,const TArray<float> & InvMass) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266938)

<a id="sym-266981"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 33 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const TConstArrayView<FVector3f> & SourcePositions,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266955)

<a id="sym-266982"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 34 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const UE::Geometry::FDynamicMesh3 & BaseMesh,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266953)

<a id="sym-266983"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateMeshSamples

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 35 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::GenerateMeshSamples(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,TArray<FVector3f> & SampleDeformations)
```

[Разбор связанной реализации](symbols-0267.md#sym-266956)

<a id="sym-266984"></a>

## UE::MeshResizing::FRBFInterpolation::GenerateWeights

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 36 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::GenerateWeights(const FMeshDescription & BaseMesh,int32 NumInterpolationPoints,FMeshResizingRBFInterpolationData & OutData)
```

[Разбор связанной реализации](symbols-0267.md#sym-266954)

<a id="sym-266985"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 37 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformPoints(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,bool bInterpolateNormals,UE::Geometry::FDynamicMesh3 & DeformingMesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266957)

<a id="sym-266986"></a>

## UE::MeshResizing::FRBFInterpolation::DeformCoordinateFrames

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 38 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformCoordinateFrames(const TArray<FVector3f> & TargetPositions,const FMeshResizingRBFInterpolationData & InterpolationData,bool bNormalize,bool bOrthogonalize,TArray<FMatrix44f> & Coordinates)
```

[Разбор связанной реализации](symbols-0267.md#sym-266958)

<a id="sym-266987"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 39 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArray<FVector3d> & Points)
```

[Разбор связанной реализации](symbols-0267.md#sym-266959)

<a id="sym-266988"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 40 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,bool bInterpolateNormals,UE::Geometry::FDynamicMesh3 & DeformingMesh)
```

[Разбор связанной реализации](symbols-0267.md#sym-266960)

<a id="sym-266989"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 41 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArrayView<FVector3f> Points,TArrayView<FVector3f> Normals)
```

[Разбор связанной реализации](symbols-0267.md#sym-266961)

<a id="sym-266990"></a>

## UE::MeshResizing::FRBFInterpolation::DeformPoints

Plugins/Experimental/MeshResizing/Source/MeshResizingCore/Public/MeshResizing/RBFInterpolation.h, строка 42 · prototype

```
UE_API void UE::MeshResizing::FRBFInterpolation::DeformPoints(const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,TArrayView<FVector3f> Points,TArrayView<FVector3f> Normals,TArrayView<FVector3f> TangentUs,TArrayView<FVector3f> TangentVs)
```

[Разбор связанной реализации](symbols-0267.md#sym-266962)

<a id="sym-266991"></a>

## UE::MeshResizing::FMeshResizingEditorTools::StartupModule

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingEditorToolsModule.cpp, строка 16 · function

```
void UE::MeshResizing::FMeshResizingEditorTools::StartupModule()
```

AST · строки 16–30

```
18 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
20 Объявляет — const TSharedRef<const FMeshResizingToolActionCommandBindings> MeshResizingToolActions = MakeShared<FMeshResizingToolActionCommandBindings>();
22 Вызывает ToolRegistry.AddNodeToToolMapping(FMeshWrapLandmarksNode::StaticType(), // Node type NewObject<UMeshWrapLandmarkSelectionToolBuilder>(), // Tool builder MeshResizingToolActions, // Tool action bindings FSlateIcon(), // Button icon LOCTEXT("AddMeshWrapLandmarksNodeButtonText", "Mesh Resizing Landmarks"), // Button text FName("General"), // Tool category FName("TObjectPtr<UDataflowMesh>"), // AddNodeConnectionType FName("Mesh"))
```

<a id="sym-266992"></a>

## UE::MeshResizing::FMeshResizingEditorTools::ShutdownModule

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingEditorToolsModule.cpp, строка 32 · function

```
void UE::MeshResizing::FMeshResizingEditorTools::ShutdownModule()
```

AST · строки 32–36

```
34 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
35 Вызывает ToolRegistry.RemoveNodeToToolMapping(FMeshWrapLandmarksNode::StaticType())
```

<a id="sym-266993"></a>

## FMeshWrapLandmarkSelectionToolActionCommands::FMeshWrapLandmarkSelectionToolActionCommands

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.cpp, строка 7 · function

```
FMeshWrapLandmarkSelectionToolActionCommands::FMeshWrapLandmarkSelectionToolActionCommands()
```

AST · строки 7–9

```
7 Инициализирует — : FMeshResizingToolActionCommands<FMeshWrapLandmarkSelectionToolActionCommands, UMeshWrapLandmarkSelectionTool>( TEXT("MeshWrapLandmarkSelectionToolContext"), LOCTEXT("MeshWrapLandmarkSelectionToolContext", "Mesh Wrap Landmarks Selection Tool Context"))
9 Пустое тело функции.
```

<a id="sym-266994"></a>

## FMeshResizingToolActionCommandBindings::FMeshResizingToolActionCommandBindings

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.cpp, строка 11 · function

```
FMeshResizingToolActionCommandBindings::FMeshResizingToolActionCommandBindings()
```

Передаёт управление FMeshWrapLandmarkSelectionToolActionCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–17

```
16 Вызывает FMeshWrapLandmarkSelectionToolActionCommands::Register()
```

<a id="sym-266995"></a>

## FMeshResizingToolActionCommandBindings::UnbindActiveCommands

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.cpp, строка 19 · function

```
void FMeshResizingToolActionCommandBindings::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

AST · строки 19–25

```
21 Если (FMeshWrapLandmarkSelectionToolActionCommands::IsRegistered())
23   Вызывает FMeshWrapLandmarkSelectionToolActionCommands::Get().UnbindActiveCommands(UICommandList)
```

<a id="sym-266996"></a>

## FMeshResizingToolActionCommandBindings::BindCommandsForCurrentTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.cpp, строка 27 · function

```
void FMeshResizingToolActionCommandBindings::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

AST · строки 27–33

```
29 Если (ExactCast<UMeshWrapLandmarkSelectionTool>(Tool) && FMeshWrapLandmarkSelectionToolActionCommands::IsRegistered())
31   Вызывает FMeshWrapLandmarkSelectionToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-266997"></a>

## FMeshResizingToolActionCommands::FMeshResizingToolActionCommands

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 24 · function

```
FMeshResizingToolActionCommands::FMeshResizingToolActionCommands(const FName InContextName,const FText & InContextDesc)
```

AST · строки 24–25

```
24 Инициализирует — : TInteractiveToolCommands<T>(InContextName, InContextDesc, NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-266998"></a>

## FMeshResizingToolActionCommands::GetToolDefaultObjectList

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 27 · function

```
void FMeshResizingToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 27–30

```
29 Вызывает ToolCDOs.Add(GetMutableDefault<ToolClass>())
```

<a id="sym-266999"></a>

## FMeshWrapLandmarkSelectionToolActionCommands::FMeshWrapLandmarkSelectionToolActionCommands

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 38 · prototype

```
FMeshWrapLandmarkSelectionToolActionCommands::FMeshWrapLandmarkSelectionToolActionCommands()
```

[Разбор связанной реализации](symbols-0267.md#sym-266993)

<a id="sym-267000"></a>

## FMeshResizingToolActionCommandBindings::FMeshResizingToolActionCommandBindings

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 47 · prototype

```
FMeshResizingToolActionCommandBindings::FMeshResizingToolActionCommandBindings()
```

[Разбор связанной реализации](symbols-0267.md#sym-266994)

