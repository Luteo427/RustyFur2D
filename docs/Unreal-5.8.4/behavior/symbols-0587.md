# Записи 586001–587000

[По модулям](README.md) · [Предыдущий том](symbols-0586.md) · [Следующий том](symbols-0588.md)

<a id="sym-586001"></a>

## SPCGEditorGraphDebugObjectTree::GetMainGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 338 · prototype

```
UPCGGraph * SPCGEditorGraphDebugObjectTree::GetMainGraph() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585890)

<a id="sym-586002"></a>

## SPCGEditorGraphDebugObjectTree::IsMainOrEmbeddedGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 339 · prototype

```
bool SPCGEditorGraphDebugObjectTree::IsMainOrEmbeddedGraph(const UPCGGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585896)

<a id="sym-586003"></a>

## SPCGEditorGraphDebugObjectTree::MakeTreeRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 341 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphDebugObjectTree::MakeTreeRowWidget(FPCGEditorGraphDebugObjectItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0586.md#sym-585891)

<a id="sym-586004"></a>

## SPCGEditorGraphDebugObjectTree::OnGetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 342 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnGetChildren(FPCGEditorGraphDebugObjectItemPtr InItem,TArray<FPCGEditorGraphDebugObjectItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585892)

<a id="sym-586005"></a>

## SPCGEditorGraphDebugObjectTree::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 343 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnSelectionChanged(FPCGEditorGraphDebugObjectItemPtr InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585893)

<a id="sym-586006"></a>

## SPCGEditorGraphDebugObjectTree::OnExpansionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 344 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnExpansionChanged(FPCGEditorGraphDebugObjectItemPtr InItem,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0586.md#sym-585894)

<a id="sym-586007"></a>

## SPCGEditorGraphDebugObjectTree::OnSetExpansionRecursive

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 345 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnSetExpansionRecursive(FPCGEditorGraphDebugObjectItemPtr InItem,bool bInExpand) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585895)

<a id="sym-586008"></a>

## SPCGEditorGraphDebugObjectTree::GetItemFromStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 348 · prototype

```
FPCGEditorGraphDebugObjectItemPtr SPCGEditorGraphDebugObjectTree::GetItemFromStack(const FPCGStack & InStack) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585870)

Комментарий исходника

```
Returns the matching item from the AllGraphItems array if any.
```

<a id="sym-586009"></a>

## SPCGEditorGraphDebugObjectTree::ExpandAndSelectDebugObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 350 · prototype

```
void SPCGEditorGraphDebugObjectTree::ExpandAndSelectDebugObject(const FPCGEditorGraphDebugObjectItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0586.md#sym-585869)

Комментарий исходника

```
Expands the tree view to make an item visible and select it.
```

<a id="sym-586010"></a>

## SPCGEditorGraphDebugObjectTree::ExpandAndSelectFirstGraphDebugObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 353 · prototype

```
void SPCGEditorGraphDebugObjectTree::ExpandAndSelectFirstGraphDebugObject(const FPCGEditorGraphDebugObjectItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0586.md#sym-585897)

Комментарий исходника

```
Expand the given row and select the next occurrence of the current graph.
```

<a id="sym-586011"></a>

## SPCGEditorGraphDebugObjectTree::OpenFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 355 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphDebugObjectTree::OpenFilterMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585899)

<a id="sym-586012"></a>

## SPCGEditorGraphDebugObjectTree::GetFilterBadgeIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 356 · prototype

```
const FSlateBrush * SPCGEditorGraphDebugObjectTree::GetFilterBadgeIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585898)

<a id="sym-586013"></a>

## SPCGEditorGraphDebugObjectTree::OpenContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 358 · prototype

```
TSharedPtr<SWidget> SPCGEditorGraphDebugObjectTree::OpenContextMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585900)

<a id="sym-586014"></a>

## SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 361 · prototype

```
void SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree()
```

[Разбор связанной реализации](symbols-0586.md#sym-585901)

Комментарий исходника

```
Jump-to context menu command.
```

<a id="sym-586015"></a>

## SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree_CanExecute

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 362 · prototype

```
bool SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree_CanExecute() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585903)

<a id="sym-586016"></a>

## SPCGEditorGraphDebugObjectTree::JumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 364 · prototype

```
void SPCGEditorGraphDebugObjectTree::JumpToGraphInTree(const FPCGEditorGraphDebugObjectItemPtr & Item)
```

[Разбор связанной реализации](symbols-0586.md#sym-585902)

<a id="sym-586017"></a>

## SPCGEditorGraphDebugObjectTree::CanJumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 365 · prototype

```
bool SPCGEditorGraphDebugObjectTree::CanJumpToGraphInTree(const FPCGEditorGraphDebugObjectItemPtr & Item) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585904)

<a id="sym-586018"></a>

## SPCGEditorGraphDebugObjectTree::FocusOnItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 366 · prototype

```
void SPCGEditorGraphDebugObjectTree::FocusOnItem(const FPCGEditorGraphDebugObjectItemPtr & Item)
```

[Разбор связанной реализации](symbols-0586.md#sym-585905)

<a id="sym-586019"></a>

## SPCGEditorGraphDebugObjectTree::CanFocusOnItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 367 · prototype

```
bool SPCGEditorGraphDebugObjectTree::CanFocusOnItem(const FPCGEditorGraphDebugObjectItemPtr & Item) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585906)

<a id="sym-586020"></a>

## SPCGEditorGraphDebugObjectTree::ToggleShowOnlyErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 369 · prototype

```
void SPCGEditorGraphDebugObjectTree::ToggleShowOnlyErrorsAndWarnings()
```

[Разбор связанной реализации](symbols-0586.md#sym-585907)

<a id="sym-586021"></a>

## SPCGEditorGraphDebugObjectTree::IsShowingOnlyErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 370 · prototype

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsShowingOnlyErrorsAndWarnings() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585908)

<a id="sym-586022"></a>

## SPCGEditorGraphDebugObjectTree::ToggleShowDownstream

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 371 · prototype

```
void SPCGEditorGraphDebugObjectTree::ToggleShowDownstream()
```

[Разбор связанной реализации](symbols-0586.md#sym-585909)

<a id="sym-586023"></a>

## SPCGEditorGraphDebugObjectTree::IsShowingDownstream

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 372 · prototype

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsShowingDownstream() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585910)

<a id="sym-586024"></a>

## SPCGEditorGraphDebugObjectTree::ToggleHierarchicalView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 373 · prototype

```
void SPCGEditorGraphDebugObjectTree::ToggleHierarchicalView()
```

[Разбор связанной реализации](symbols-0586.md#sym-585911)

<a id="sym-586025"></a>

## SPCGEditorGraphDebugObjectTree::IsUsingHierarchicalView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 374 · prototype

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsUsingHierarchicalView() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585912)

<a id="sym-586026"></a>

## FPCGDebugDetailsExtension::IsPropertyExtendable

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 50 · function

```
bool FPCGDebugDetailsExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 50–60

```
52 Если (const FProperty* Property = PropertyHandle.GetProperty())
54   Возвращает Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGDebugVisualizationSettings, MaterialOverride)
56 Иначе
58   Возвращает false
```

<a id="sym-586027"></a>

## FPCGDebugDetailsExtension::ExtendWidgetRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 62 · function

```
void FPCGDebugDetailsExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 62–124

```
64 Объявляет — using namespace PCGEditorGraphDetailsView;
65 Если (PropertyHandle.IsValid())
67   Вызывает check(IsPropertyExtendable(InObjectClass, *PropertyHandle))
69   Операция — InWidgetRow.ExtensionContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(0) .MaxWidth(80) .HAlign(HAlign_Right) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(Constants::DebugMaterialDensityButtonText) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([PropertyHandle] { FString CurrentString; PropertyHandle->GetValueAsFormattedString(CurrentString); return CurrentString != Constants::DefaultDebugDensityMaterialPath; }) .OnClicked_Lambda([PropertyHandle] { PropertyHandle->SetValueFromFormattedString(Constants::DefaultDebugDensityMaterialPath); FPCGEditorCommon::Helpers::DispatchEditorToast(Constants::DebugMaterialButtonToastText, Constants::DebugMaterialDensityButtonToastSubText); return FReply::Handled(); }) .ToolTipText(Constants::DefaultDebugMaterialDensityButtonTooltip) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(Constants::DebugMaterialColorButtonText) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([PropertyHandle] { FString CurrentString; PropertyHandle->GetValueAsFormattedString(CurrentString); return CurrentString != Constants::DefaultDebugMaterialColorPath; }) .OnClicked_Lambda([PropertyHandle] { PropertyHandle->SetValueFromFormattedString(Constants::DefaultDebugMaterialColorPath); FPCGEditorCommon::Helpers::DispatchEditorToast(Constants::DebugMaterialButtonToastText, Constants::DebugMaterialColorButtonToastSubText); return FReply::Handled(); }) .ToolTipText(Constants::DefaultDebugMaterialColorButtonTooltip) ] ] ]
```

<a id="sym-586028"></a>

## FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 86 · function

```
FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70102
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [PropertyHandle]
87 Объявляет — FString CurrentString;
88 Вызывает PropertyHandle->GetValueAsFormattedString(CurrentString)
89 Возвращает CurrentString != Constants::DefaultDebugDensityMaterialPath
```

<a id="sym-586029"></a>

## FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 92 · function

```
FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70202
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — [PropertyHandle]
93 Вызывает PropertyHandle->SetValueFromFormattedString(Constants::DefaultDebugDensityMaterialPath)
94 Вызывает FPCGEditorCommon::Helpers::DispatchEditorToast(Constants::DebugMaterialButtonToastText, Constants::DebugMaterialDensityButtonToastSubText)
95 Возвращает FReply::Handled()
```

<a id="sym-586030"></a>

## FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 107 · function

```
FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70302
```

Лямбда AST · строки 107–111

```
106 Захват лямбды — [PropertyHandle]
108 Объявляет — FString CurrentString;
109 Вызывает PropertyHandle->GetValueAsFormattedString(CurrentString)
110 Возвращает CurrentString != Constants::DefaultDebugMaterialColorPath
```

<a id="sym-586031"></a>

## FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 113 · function

```
FPCGDebugDetailsExtension::ExtendWidgetRow::__anondf7b68d70402
```

Лямбда AST · строки 113–118

```
112 Захват лямбды — [PropertyHandle]
114 Вызывает PropertyHandle->SetValueFromFormattedString(Constants::DefaultDebugMaterialColorPath)
115 Вызывает FPCGEditorCommon::Helpers::DispatchEditorToast(Constants::DebugMaterialButtonToastText, Constants::DebugMaterialColorButtonToastSubText)
117 Возвращает FReply::Handled()
```

<a id="sym-586032"></a>

## SPCGEditorGraphDetailsView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 127 · function

```
void SPCGEditorGraphDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 127–207

```
129 Объявляет — FDetailsViewArgs DetailsViewArgs;
130 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
131 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
132 Записывает в DetailsViewArgs.bHideSelectionTip значение true
133 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
135 Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda( [](const TSharedRef<IPropertyHandle>& PropertyNode) { if (const FProperty* Property = PropertyNode->GetProperty()) { if (const FStructProperty* PropertyStruct = CastField<FStructProperty>(Property)) { // Explicit because FInstancedPropertyBag holds the Custom DetailsView for the graphs. return PropertyStruct->Struct == FInstancedPropertyBag::StaticStruct() && PropertyStruct->GetOwnerClass() == UPCGGraph::StaticClass(); } } return false; })
150 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
151 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
153 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SPCGEditorGraphDetailsView::IsReadOnlyProperty))
154 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SPCGEditorGraphDetailsView::IsVisibleProperty))
156 Объявляет — const TSharedRef<FPCGDebugDetailsExtension> DebugDetailsExtension = MakeShared<FPCGDebugDetailsExtension>();
157 Вызывает DetailsView->SetExtensionHandler(DebugDetailsExtension)
159 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphDetailsView::OnLockButtonClicked) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("LockSelectionButton_ToolTip", "Locks the current attribute list view to this selection")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SPCGEditorGraphDetailsView::GetLockIcon) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphDetailsView::OnNameClicked) .Visibility(this, &SPCGEditorGraphDetailsView::GetNameVisibility) [ SNew(STextBlock) .Text(this, &SPCGEditorGraphDetailsView::GetName) ] ] +SHorizontalBox::Slot() [ DetailsView->GetFilterAreaWidget().ToSharedRef() ] ] +SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-586033"></a>

## SPCGEditorGraphDetailsView::Construct::__anondf7b68d70502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 137 · function

```
SPCGEditorGraphDetailsView::Construct::__anondf7b68d70502(const TSharedRef<IPropertyHandle>& PropertyNode)
```

Лямбда AST · строки 137–148

```
136 Захват лямбды — []
138 Если (const FProperty* Property = PropertyNode->GetProperty())
140   Если (const FStructProperty* PropertyStruct = CastField<FStructProperty>(Property))
143     Возвращает PropertyStruct->Struct == FInstancedPropertyBag::StaticStruct() && PropertyStruct->GetOwnerClass() == UPCGGraph::StaticClass()
147 Возвращает false
```

<a id="sym-586034"></a>

## SPCGEditorGraphDetailsView::SetObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 209 · function

```
void SPCGEditorGraphDetailsView::SetObject(UObject * InObject,bool bForceRefresh)
```

AST · строки 209–215

```
211 Объявляет — TArray<TWeakObjectPtr<UObject>> InObjects;
212 Вызывает InObjects.Add(InObject)
214 Вызывает SetObjects(InObjects, bForceRefresh)
```

<a id="sym-586035"></a>

## SPCGEditorGraphDetailsView::SetObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 217 · function

```
void SPCGEditorGraphDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh,bool bOverrideLock)
```

AST · строки 217–261

```
219 Если (bOverrideLock || !bIsLocked)
221   Записывает в SelectedObjects значение InObjects
224   Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsToView;
225   Вызывает ObjectsToView.Reserve(InObjects.Num())
227   Перебор — for (const TWeakObjectPtr<UObject>& InObject : InObjects)
229     Если (!InObject.IsValid())
231       Переходит к следующей итерации — continue;
234     Если (UPCGEditorGraphNodeBase* PCGGraphNode = Cast<UPCGEditorGraphNodeBase>(InObject.Get()))
236       Если (UPCGNode* PCGNode = PCGGraphNode->GetPCGNode())
238         Если (PCGNode->IsInstance())
240           Вызывает ObjectsToView.Add(PCGNode->GetSettingsInterface())
242         Иначе
244           Вызывает ObjectsToView.Add(PCGNode->GetSettings())
247         Переходит к следующей итерации — continue;
251     Вызывает ObjectsToView.Add(InObject)
254   Вызывает DetailsView->SetObjects(ObjectsToView)
256   Если (InObjects.IsEmpty())
258     Записывает в bIsLocked значение false
```

<a id="sym-586036"></a>

## SPCGEditorGraphDetailsView::GetSelectedObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 263 · function

```
const TArray<TWeakObjectPtr<UObject>> & SPCGEditorGraphDetailsView::GetSelectedObjects() const
```

Границы Ctags · строки 263–266

```
265 Возвращает SelectedObjects
```

<a id="sym-586037"></a>

## SPCGEditorGraphDetailsView::OnLockButtonClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 268 · function

```
FReply SPCGEditorGraphDetailsView::OnLockButtonClicked()
```

AST · строки 268–272

```
270 Записывает в bIsLocked значение !bIsLocked
271 Возвращает FReply::Handled()
```

<a id="sym-586038"></a>

## SPCGEditorGraphDetailsView::OnNameClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 274 · function

```
FReply SPCGEditorGraphDetailsView::OnNameClicked()
```

AST · строки 274–290

```
276 Если (SelectedObjects.Num() != 1)
278   Возвращает FReply::Handled()
281 Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(SelectedObjects[0].Get()))
283   Если (FPCGEditor* Editor = EditorPtr.Pin().Get())
285     Вызывает Editor->JumpToNode(GraphNode)
289 Возвращает FReply::Handled()
```

<a id="sym-586039"></a>

## SPCGEditorGraphDetailsView::GetLockIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 292 · function

```
const FSlateBrush * SPCGEditorGraphDetailsView::GetLockIcon() const
```

AST · строки 292–295

```
294 Возвращает FAppStyle::GetBrush(bIsLocked ? TEXT("PropertyWindow.Locked") : TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-586040"></a>

## SPCGEditorGraphDetailsView::GetNameVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 297 · function

```
EVisibility SPCGEditorGraphDetailsView::GetNameVisibility() const
```

Выбирает возвращаемое выражение по условию bIsLocked. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 297–300

```
299 Возвращает bIsLocked ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586041"></a>

## SPCGEditorGraphDetailsView::GetName

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 302 · function

```
FText SPCGEditorGraphDetailsView::GetName() const
```

AST · строки 302–337

```
304 Объявляет — const TArray<TWeakObjectPtr<UObject>>& DetailsSelectedObjects = DetailsView->GetSelectedObjects();
305 Если (DetailsSelectedObjects.IsEmpty())
308   Возвращает LOCTEXT("NoObjectsSelected", "Empty selection")
310 Иначе
310   Если (DetailsSelectedObjects.Num() == 1)
312     Объявляет — UObject* SelectedObject = DetailsSelectedObjects[0].Get();
313     Объявляет — UPCGNode* OwnerNode = nullptr;
315     Если (Cast<UPCGSettings>(SelectedObject) != nullptr || Cast<UPCGSettingsInstance>(SelectedObject) != nullptr)
317       Записывает в OwnerNode значение Cast<UPCGNode>(SelectedObject->GetOuter())
320     Если (OwnerNode)
322       Возвращает OwnerNode->GetNodeTitle(EPCGNodeTitleType::ListView)
324     Иначе
324       Если (UPCGGraph* Graph = Cast<UPCGGraph>(SelectedObject))
326         Возвращает LOCTEXT("GraphSettingsSelected", "Graph Settings")
328       Иначе
330         Возвращает FText::FromName(SelectedObject->GetFName())
333   Иначе
335     Возвращает FText::Format(LOCTEXT("MultipleObjectsSelectedFmt", "{0} nodes"), FText::AsNumber(DetailsSelectedObjects.Num()))
```

<a id="sym-586042"></a>

## SPCGEditorGraphDetailsView::IsReadOnlyProperty

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 339 · function

```
bool SPCGEditorGraphDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 339–364

```
342 Если (!DetailsView || InPropertyAndParent.ParentProperties.IsEmpty() || InPropertyAndParent.ParentProperties.Last()->GetFName() != GET_MEMBER_NAME_CHECKED(UPCGSettingsInstance, Settings))
346   Возвращает false
349 Объявляет — const TArray<TWeakObjectPtr<UObject>>& DetailsSelectedObjects = DetailsView->GetSelectedObjects();
350 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : DetailsSelectedObjects)
352   Если (!SelectedObject.IsValid())
354     Переходит к следующей итерации — continue;
357   Если (UPCGSettingsInstance* Instance = Cast<UPCGSettingsInstance>(SelectedObject.Get()))
359     Возвращает true
363 Возвращает false
```

<a id="sym-586043"></a>

## SPCGEditorGraphDetailsView::IsVisibleProperty

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.cpp, строка 366 · function

```
bool SPCGEditorGraphDetailsView::IsVisibleProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 366–403

```
368 Если (!DetailsView)
370   Возвращает true
374 Если (InPropertyAndParent.Objects.Num() == 1 && Cast<UPCGGraph>(InPropertyAndParent.Objects[0]))
376   Возвращает true
380 Если (InPropertyAndParent.Property.HasMetaData(TEXT("Category")) && InPropertyAndParent.Property.GetMetaData(TEXT("Category")) == TEXT("AssetInfo"))
383   Возвращает false
387 Если (InPropertyAndParent.ParentProperties.IsEmpty() || InPropertyAndParent.ParentProperties.Last()->GetFName() != GET_MEMBER_NAME_CHECKED(UPCGSettingsInstance, Settings))
390   Возвращает true
394 Если (InPropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, bEnabled) || InPropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, bDebug) || (InPropertyAndParent.ParentProperties.Num() >= 2 && InPropertyAndParent.ParentProperties[InPropertyAndParent.ParentProperties.Num() - 2]->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, DebugSettings)))
399   Возвращает false
402 Возвращает true
```

<a id="sym-586044"></a>

## SPCGEditorGraphDetailsView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 16 · function

```
SPCGEditorGraphDetailsView::SLATE_BEGIN_ARGS(SPCGEditorGraphDetailsView)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-586045"></a>

## SPCGEditorGraphDetailsView::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 18 · prototype

```
SPCGEditorGraphDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586046"></a>

## SPCGEditorGraphDetailsView::SetEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 24 · function

```
void SPCGEditorGraphDetailsView::SetEditor(TWeakPtr<FPCGEditor> InEditorPtr)
```

Выполняет присваивание EditorPtr из InEditorPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в EditorPtr значение InEditorPtr
```

<a id="sym-586047"></a>

## SPCGEditorGraphDetailsView::GetDetailsView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 27 · function

```
TSharedPtr<IDetailsView> SPCGEditorGraphDetailsView::GetDetailsView() const
```

AST · строки 27–27

```
27 Возвращает DetailsView
```

<a id="sym-586048"></a>

## SPCGEditorGraphDetailsView::IsLocked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 31 · function

```
bool SPCGEditorGraphDetailsView::IsLocked() const
```

AST · строки 31–31

```
31 Возвращает bIsLocked
```

<a id="sym-586049"></a>

## SPCGEditorGraphDetailsView::SetObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 34 · prototype

```
void SPCGEditorGraphDetailsView::SetObject(UObject * InObject,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0587.md#sym-586034)

Комментарий исходника

```
Changes the selected objects in the details view. Will unlock automatically.
```

<a id="sym-586050"></a>

## SPCGEditorGraphDetailsView::SetObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 37 · prototype

```
void SPCGEditorGraphDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

[Разбор связанной реализации](symbols-0587.md#sym-586035)

Комментарий исходника

```
Changes the selected objects in the details view. Will unlock automatically.
```

<a id="sym-586051"></a>

## SPCGEditorGraphDetailsView::GetSelectedObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 40 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & SPCGEditorGraphDetailsView::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586036)

Комментарий исходника

```
Retrieves the list of objects currently shown in the details view
```

<a id="sym-586052"></a>

## SPCGEditorGraphDetailsView::SetIsLocked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 44 · function

```
void SPCGEditorGraphDetailsView::SetIsLocked(bool bInIsLocked)
```

Выполняет присваивание bIsLocked из bInIsLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bIsLocked значение bInIsLocked
```

<a id="sym-586053"></a>

## SPCGEditorGraphDetailsView::IsReadOnlyProperty

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 48 · prototype

```
bool SPCGEditorGraphDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586042)

Комментарий исходника

```
Returns whether a property should be readonly (used for instances)
```

<a id="sym-586054"></a>

## SPCGEditorGraphDetailsView::IsVisibleProperty

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 50 · prototype

```
bool SPCGEditorGraphDetailsView::IsVisibleProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586043)

Комментарий исходника

```
Returns whether a property should be visible (used for instance vs. settings properties)
```

<a id="sym-586055"></a>

## SPCGEditorGraphDetailsView::OnLockButtonClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 52 · prototype

```
FReply SPCGEditorGraphDetailsView::OnLockButtonClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586037)

<a id="sym-586056"></a>

## SPCGEditorGraphDetailsView::OnNameClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 53 · prototype

```
FReply SPCGEditorGraphDetailsView::OnNameClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586038)

<a id="sym-586057"></a>

## SPCGEditorGraphDetailsView::GetLockIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 54 · prototype

```
const FSlateBrush * SPCGEditorGraphDetailsView::GetLockIcon() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586039)

<a id="sym-586058"></a>

## SPCGEditorGraphDetailsView::GetNameVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 57 · prototype

```
EVisibility SPCGEditorGraphDetailsView::GetNameVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586040)

Комментарий исходника

```
Gets the current visibility state of the name section, which is related to whether the details view is locked.
```

<a id="sym-586059"></a>

## SPCGEditorGraphDetailsView::GetName

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDetailsView.h, строка 59 · prototype

```
FText SPCGEditorGraphDetailsView::GetName() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586041)

Комментарий исходника

```
Returns the name to show in the details-view name section, e.g. the settings title most of the time.
```

<a id="sym-586060"></a>

## SPCGEditorGraphDeterminismRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 38 · function

```
void SPCGEditorGraphDeterminismRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const FPCGNodeTestResultPtr & Item,int32 ItemIndex)
```

AST · строки 38–42

```
40 Записывает в CurrentItem значение Item
41 Вызывает SMultiColumnTableRow<FPCGNodeTestResultPtr>::Construct(SMultiColumnTableRow::FArguments(), InOwnerTableView)
```

<a id="sym-586061"></a>

## SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 44 · function

```
TSharedRef<SWidget> SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 44–115

```
46 Вызывает check(CurrentItem)
48 Объявляет — FText CellText;
50 Объявляет — auto ReturnColorCodedResultBlock = [this](const FText& OutCellText) { return SNew(STextBlock) .Text(OutCellText) .ColorAndOpacity(CurrentItem->bFlagRaised ? FColor::Red : FColor::Green); };
58 Если (ColumnId == NAME_Index)
60   Возвращает ReturnColorCodedResultBlock(FText::FromString(FString::FromInt(CurrentItem->Index)))
62 Иначе
62   Если (ColumnId == NAME_NodeTitle)
64     Возвращает ReturnColorCodedResultBlock(FText::FromName(CurrentItem->TestResultTitle))
66   Иначе
66     Если (ColumnId == NAME_NodeName)
68       Записывает в CellText значение FText::FromString(CurrentItem->TestResultName)
70     Иначе
70       Если (ColumnId == NAME_Seed)
72         Записывает в CellText значение FText::AsNumber(CurrentItem->Seed)
74       Иначе
74         Если (ColumnId == NAME_DataTypesTested)
76           Записывает в CellText значение FText::FromString(CurrentItem->DataTypesTested.ToString())
78         Иначе
78           Если (ColumnId == NAME_AdditionalDetails)
81             Объявляет — FString FullDetails = CurrentItem->AdditionalDetails.Num() > 0 ? CurrentItem->AdditionalDetails[0] : "";
82             Записывает в CellText значение FText::FromString(FullDetails)
85           Иначе
85             Если (EDeterminismLevel* DeterminismLevel = CurrentItem->TestResults.Find(ColumnId))
87               Выбор ветви — switch (*DeterminismLevel)
89                 Ветка EDeterminismLevel::OrderOrthogonal
90                   Возвращает SNew(STextBlock) .Text(TEXT_Orthogonal) .ColorAndOpacity(FColor::Orange)
93                 Ветка EDeterminismLevel::OrderConsistent
94                   Возвращает SNew(STextBlock) .Text(TEXT_Consistent) .ColorAndOpacity(FColor::Yellow)
97                 Ветка EDeterminismLevel::OrderIndependent
98                   Возвращает SNew(STextBlock) .Text(TEXT_Independent) .ColorAndOpacity(FColor::Green)
101                 Ветка EDeterminismLevel::Basic
102                   Возвращает SNew(STextBlock) .Text(TEXT_Basic) .ColorAndOpacity(FColor::Turquoise)
105                 Ветка EDeterminismLevel::NoDeterminism
106                 Ветка default
107                   Возвращает SNew(STextBlock) .Text(TEXT_NotDeterministic) .ColorAndOpacity(FColor::Red)
113 Возвращает SNew(STextBlock) .Text(CellText)
```

<a id="sym-586062"></a>

## SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn::__anon10d89d970202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 51 · function

```
SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn::__anon10d89d970202(const FText& OutCellText)
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [this]
52 Возвращает SNew(STextBlock) .Text(OutCellText) .ColorAndOpacity(CurrentItem->bFlagRaised ? FColor::Red : FColor::Green)
```

<a id="sym-586063"></a>

## SPCGEditorGraphDeterminismListView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 117 · function

```
void SPCGEditorGraphDeterminismListView::Construct(const FArguments & InArgs,TWeakPtr<FPCGEditor> InPCGEditor)
```

AST · строки 117–137

```
119 Вызывает check(InPCGEditor.IsValid() && !bIsConstructed)
120 Записывает в PCGEditorPtr значение InPCGEditor
122 Записывает в GeneratedHeaderRow значение SNew(SHeaderRow)
123 Записывает в SortMode значение EColumnSortMode::None
124 Записывает в SortingColumn значение NAME_None
126 Вызывает SAssignNew(ListView, SListView<FPCGNodeTestResultPtr>) .ListItemsSource(&ListViewItems) .OnGenerateRow(this, &SPCGEditorGraphDeterminismListView::OnGenerateRow) .HeaderRow(GeneratedHeaderRow)
131 Операция — ChildSlot [ ListView->AsShared() ]
136 Записывает в bIsConstructed значение true
```

<a id="sym-586064"></a>

## SPCGEditorGraphDeterminismListView::AddItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 139 · function

```
void SPCGEditorGraphDeterminismListView::AddItem(const FPCGNodeTestResultPtr & Item)
```

AST · строки 139–143

```
141 Вызывает check(Item.IsValid())
142 Вызывает ListViewItems.Emplace(Item)
```

<a id="sym-586065"></a>

## SPCGEditorGraphDeterminismListView::ClearItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 145 · function

```
void SPCGEditorGraphDeterminismListView::ClearItems()
```

AST · строки 145–150

```
147 Записывает в ItemIndexCounter значение -1
148 Вызывает ListViewItems.Empty()
149 Вызывает RefreshItems()
```

<a id="sym-586066"></a>

## SPCGEditorGraphDeterminismListView::RefreshItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 152 · function

```
void SPCGEditorGraphDeterminismListView::RefreshItems()
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает ListView->RequestListRefresh()
```

<a id="sym-586067"></a>

## SPCGEditorGraphDeterminismListView::AddColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 157 · function

```
void SPCGEditorGraphDeterminismListView::AddColumn(const FTestColumnInfo & ColumnInfo)
```

AST · строки 157–171

```
159 Объявляет — SHeaderRow::FColumn::FArguments Arguments;
160 Вызывает Arguments.ColumnId(ColumnInfo.ColumnID)
161 Вызывает Arguments.DefaultLabel(ColumnInfo.ColumnLabel)
162 Если (ColumnInfo.Width > 0.f)
164   Вызывает Arguments.ManualWidth(ColumnInfo.Width)
166 Вызывает Arguments.HAlignHeader(ColumnInfo.HAlign)
167 Вызывает Arguments.HAlignCell(ColumnInfo.HAlign)
168 Вызывает Arguments.SortMode(this, &SPCGEditorGraphDeterminismListView::GetColumnSortMode, ColumnInfo.ColumnID)
169 Вызывает Arguments.OnSort(this, &SPCGEditorGraphDeterminismListView::OnSortColumnHeader)
170 Вызывает GeneratedHeaderRow->AddColumn(Arguments)
```

<a id="sym-586068"></a>

## SPCGEditorGraphDeterminismListView::BuildBaseColumns

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 173 · function

```
void SPCGEditorGraphDeterminismListView::BuildBaseColumns()
```

AST · строки 173–182

```
175 Вызывает ClearColumns()
177 Вызывает AddColumn({NAME_Index, TEXT_Index, SmallManualWidth, HAlign_Center})
178 Вызывает AddColumn({NAME_NodeTitle, TEXT_NodeTitle, LargeManualWidth, HAlign_Left})
179 Вызывает AddColumn({NAME_NodeName, TEXT_NodeName, LargeManualWidth, HAlign_Left})
180 Вызывает AddColumn({NAME_Seed, TEXT_Seed, MediumManualWidth, HAlign_Center})
181 Вызывает AddColumn({NAME_DataTypesTested, TEXT_DataTypesTested, MediumManualWidth, HAlign_Center})
```

<a id="sym-586069"></a>

## SPCGEditorGraphDeterminismListView::AddDetailsColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 184 · function

```
void SPCGEditorGraphDeterminismListView::AddDetailsColumn()
```

Передаёт управление AddColumn с аргументами {NAME_AdditionalDetails, TEXT_AdditionalDetails, 0.f, HAlign_Left}. Сам вызов записан как отдельная инструкция.

AST · строки 184–188

```
187 Вызывает AddColumn({NAME_AdditionalDetails, TEXT_AdditionalDetails, 0.f, HAlign_Left})
```

<a id="sym-586070"></a>

## SPCGEditorGraphDeterminismListView::WidgetIsConstructed

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 190 · function

```
bool SPCGEditorGraphDeterminismListView::WidgetIsConstructed() const
```

AST · строки 190–193

```
192 Возвращает bIsConstructed
```

<a id="sym-586071"></a>

## SPCGEditorGraphDeterminismListView::ClearColumns

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 195 · function

```
void SPCGEditorGraphDeterminismListView::ClearColumns()
```

Передаёт управление GeneratedHeaderRow->ClearColumns без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает GeneratedHeaderRow->ClearColumns()
```

<a id="sym-586072"></a>

## SPCGEditorGraphDeterminismListView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 200 · function

```
TSharedRef<ITableRow> SPCGEditorGraphDeterminismListView::OnGenerateRow(const FPCGNodeTestResultPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

Возвращает результат SNew с аргументами SPCGEditorGraphDeterminismRow, OwnerTable, Item, ++ItemIndexCounter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает SNew(SPCGEditorGraphDeterminismRow, OwnerTable, Item, ++ItemIndexCounter)
```

<a id="sym-586073"></a>

## SPCGEditorGraphDeterminismListView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 205 · function

```
void SPCGEditorGraphDeterminismListView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 205–261

```
207 Если (SortingColumn == ColumnId)
210   Записывает в SortMode значение static_cast<EColumnSortMode::Type>((SortMode + 1) % 3)
212 Иначе
214   Записывает в SortingColumn значение ColumnId
215   Записывает в SortMode значение NewSortMode
218 Если (SortingColumn != NAME_None && SortMode != EColumnSortMode::None)
220   Вызывает Algo::Sort(ListViewItems, [this, ColumnId](const FPCGNodeTestResultPtr& A, const FPCGNodeTestResultPtr& B) { bool bIsLess = false; if (SortingColumn == NAME_Index) { bIsLess = A->Index < B->Index; } else if (SortingColumn == NAME_NodeTitle) { bIsLess = A->TestResultTitle.ToString() < B->TestResultTitle.ToString(); } else if (SortingColumn == NAME_NodeName) { bIsLess = A->TestResultName < B->TestResultName; } else if (SortingColumn == NAME_Seed) { bIsLess = A->Seed < B->Seed; } else if (SortingColumn == NAME_DataTypesTested) { bIsLess = A->DataTypesTested.ToString() < B->DataTypesTested.ToString(); } else if (SortingColumn == NAME_AdditionalDetails) { bIsLess = (A->AdditionalDetails.IsEmpty() && !B->AdditionalDetails.IsEmpty()) || (!A->AdditionalDetails.IsEmpty() && !B->AdditionalDetails.IsEmpty() && A->AdditionalDetails[0] < B->AdditionalDetails[0]); } else { const EDeterminismLevel* DeterminismLevelA = A->TestResults.Find(ColumnId); const EDeterminismLevel* DeterminismLevelB = B->TestResults.Find(ColumnId); bIsLess = (DeterminismLevelA && !DeterminismLevelB) || (DeterminismLevelA && DeterminismLevelB && *DeterminismLevelA < *DeterminismLevelB); } return SortMode == EColumnSortMode::Ascending ? bIsLess : !bIsLess; })
260 Вызывает RefreshItems()
```

<a id="sym-586074"></a>

## SPCGEditorGraphDeterminismListView::OnSortColumnHeader::__anon10d89d970302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 221 · function

```
SPCGEditorGraphDeterminismListView::OnSortColumnHeader::__anon10d89d970302(const FPCGNodeTestResultPtr& A, const FPCGNodeTestResultPtr& B)
```

Лямбда AST · строки 221–257

```
220 Захват лямбды — [this, ColumnId]
222 Объявляет — bool bIsLess = false;
223 Если (SortingColumn == NAME_Index)
225   Записывает в bIsLess значение A->Index < B->Index
227 Иначе
227   Если (SortingColumn == NAME_NodeTitle)
229     Записывает в bIsLess значение A->TestResultTitle.ToString() < B->TestResultTitle.ToString()
231   Иначе
231     Если (SortingColumn == NAME_NodeName)
233       Записывает в bIsLess значение A->TestResultName < B->TestResultName
235     Иначе
235       Если (SortingColumn == NAME_Seed)
237         Записывает в bIsLess значение A->Seed < B->Seed
239       Иначе
239         Если (SortingColumn == NAME_DataTypesTested)
241           Записывает в bIsLess значение A->DataTypesTested.ToString() < B->DataTypesTested.ToString()
243         Иначе
243           Если (SortingColumn == NAME_AdditionalDetails)
245             Записывает в bIsLess значение (A->AdditionalDetails.IsEmpty() && !B->AdditionalDetails.IsEmpty()) || (!A->AdditionalDetails.IsEmpty() && !B->AdditionalDetails.IsEmpty() && A->AdditionalDetails[0] < B->AdditionalDetails[0])
248           Иначе
250             Объявляет — const EDeterminismLevel* DeterminismLevelA = A->TestResults.Find(ColumnId);
251             Объявляет — const EDeterminismLevel* DeterminismLevelB = B->TestResults.Find(ColumnId);
252             Записывает в bIsLess значение (DeterminismLevelA && !DeterminismLevelB) || (DeterminismLevelA && DeterminismLevelB && *DeterminismLevelA < *DeterminismLevelB)
256 Возвращает SortMode == EColumnSortMode::Ascending ? bIsLess : !bIsLess
```

<a id="sym-586075"></a>

## SPCGEditorGraphDeterminismListView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.cpp, строка 263 · function

```
EColumnSortMode::Type SPCGEditorGraphDeterminismListView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 263–271

```
265 Если (SortingColumn != ColumnId)
267   Возвращает EColumnSortMode::None
270 Возвращает SortMode
```

<a id="sym-586076"></a>

## FTestColumnInfo::FTestColumnInfo

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 18 · function

```
FTestColumnInfo::FTestColumnInfo(FName ColumnID,FText ColumnLabel,float Width=0.f,EHorizontalAlignment HAlign=HAlign_Left)
```

AST · строки 18–22

```
18 Инициализирует — : ColumnID(ColumnID), ColumnLabel(ColumnLabel), Width(Width), HAlign(HAlign)
22 Пустое тело функции.
```

<a id="sym-586077"></a>

## SPCGEditorGraphDeterminismRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 32 · function

```
SPCGEditorGraphDeterminismRow::SLATE_BEGIN_ARGS(SPCGEditorGraphDeterminismRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-586078"></a>

## SPCGEditorGraphDeterminismRow::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 33 · prototype

```
SPCGEditorGraphDeterminismRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586079"></a>

## SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 39 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphDeterminismRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0587.md#sym-586061)

Комментарий исходника

```
Generates a column, given the column's ID
```

<a id="sym-586080"></a>

## SPCGEditorGraphDeterminismListView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 48 · function

```
SPCGEditorGraphDeterminismListView::SLATE_BEGIN_ARGS(SPCGEditorGraphDeterminismListView)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-586081"></a>

## SPCGEditorGraphDeterminismListView::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 49 · prototype

```
SPCGEditorGraphDeterminismListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586082"></a>

## SPCGEditorGraphDeterminismListView::AddItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 54 · prototype

```
void SPCGEditorGraphDeterminismListView::AddItem(const FPCGNodeTestResultPtr & Item)
```

[Разбор связанной реализации](symbols-0587.md#sym-586064)

Комментарий исходника

```
Add an item to the ListView
```

<a id="sym-586083"></a>

## SPCGEditorGraphDeterminismListView::ClearItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 56 · prototype

```
void SPCGEditorGraphDeterminismListView::ClearItems()
```

[Разбор связанной реализации](symbols-0587.md#sym-586065)

Комментарий исходника

```
Clear all items from the ListView
```

<a id="sym-586084"></a>

## SPCGEditorGraphDeterminismListView::RefreshItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 58 · prototype

```
void SPCGEditorGraphDeterminismListView::RefreshItems()
```

[Разбор связанной реализации](symbols-0587.md#sym-586066)

Комментарий исходника

```
Refreshes the ListView
```

<a id="sym-586085"></a>

## SPCGEditorGraphDeterminismListView::AddColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 60 · prototype

```
void SPCGEditorGraphDeterminismListView::AddColumn(const FTestColumnInfo & ColumnInfo)
```

[Разбор связанной реализации](symbols-0587.md#sym-586067)

Комментарий исходника

```
Adds a test column to the ListView
```

<a id="sym-586086"></a>

## SPCGEditorGraphDeterminismListView::BuildBaseColumns

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 62 · prototype

```
void SPCGEditorGraphDeterminismListView::BuildBaseColumns()
```

[Разбор связанной реализации](symbols-0587.md#sym-586068)

Комментарий исходника

```
Builds the default columns for the widget
```

<a id="sym-586087"></a>

## SPCGEditorGraphDeterminismListView::AddDetailsColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 64 · prototype

```
void SPCGEditorGraphDeterminismListView::AddDetailsColumn()
```

[Разбор связанной реализации](symbols-0587.md#sym-586069)

Комментарий исходника

```
Adds the additional details column
```

<a id="sym-586088"></a>

## SPCGEditorGraphDeterminismListView::WidgetIsConstructed

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 67 · prototype

```
bool SPCGEditorGraphDeterminismListView::WidgetIsConstructed() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586070)

Комментарий исходника

```
Validates if the ListView has been constructed
```

<a id="sym-586089"></a>

## SPCGEditorGraphDeterminismListView::ClearColumns

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 71 · prototype

```
void SPCGEditorGraphDeterminismListView::ClearColumns()
```

[Разбор связанной реализации](symbols-0587.md#sym-586071)

Комментарий исходника

```
Clears the columns of the widget
```

<a id="sym-586090"></a>

## SPCGEditorGraphDeterminismListView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 73 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphDeterminismListView::OnGenerateRow(const FPCGNodeTestResultPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586072)

Комментарий исходника

```
Generate the row widget
```

<a id="sym-586091"></a>

## SPCGEditorGraphDeterminismListView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 74 · prototype

```
void SPCGEditorGraphDeterminismListView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586073)

<a id="sym-586092"></a>

## SPCGEditorGraphDeterminismListView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDeterminism.h, строка 75 · prototype

```
EColumnSortMode::Type SPCGEditorGraphDeterminismListView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586075)

<a id="sym-586093"></a>

## FPCGDiffResultItem::GenerateWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 47 · function

```
TSharedRef<SWidget> FPCGDiffResultItem::GenerateWidget() const
```

AST · строки 47–57

```
49 Объявляет — const FText& ToolTip = Result.ToolTip;
50 Объявляет — const FSlateColor Color = Result.GetDisplayColor();
51 Объявляет — const FText& Text = Result.DisplayString;
53 Возвращает SNew(STextBlock) .ToolTipText(Text.IsEmpty() ? LOCTEXT("UnknownDiffTooltip", "There is an unspecified difference") : ToolTip) .ColorAndOpacity(Color) .Text(Text.IsEmpty() ? LOCTEXT("UnknownDiff", "Unknown Diff") : Text)
```

<a id="sym-586094"></a>

## FPCGDiffListCommands::FPCGDiffListCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 65 · function

```
FPCGDiffListCommands::FPCGDiffListCommands()
```

AST · строки 65–68

```
66 Инициализирует — : TCommands<FPCGDiffListCommands>(TEXT("PCGGraphDiffList"), LOCTEXT("PCGDiff", "PCG Graph Diff"), NAME_None, FAppStyle::GetAppStyleSetName())
67 Пустое тело функции.
```

<a id="sym-586095"></a>

## FPCGDiffListCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 70 · function

```
void FPCGDiffListCommands::RegisterCommands()
```

AST · строки 70–74

```
72 Вызывает UI_COMMAND(Previous, "Prev", "Go to previous difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7, EModifierKey::Control))
73 Вызывает UI_COMMAND(Next, "Next", "Go to next difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
```

<a id="sym-586096"></a>

## SPCGEditorGraphDiff::CreateEditorGraphForDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 83 · function

```
UPCGEditorGraph * SPCGEditorGraphDiff::CreateEditorGraphForDiff(UPCGGraph * InPCGGraph)
```

AST · строки 83–95

```
85 Если (!InPCGGraph)
87   Возвращает nullptr
91 Объявляет — UPCGEditorGraph* EditorGraph = NewObject<UPCGEditorGraph>(InPCGGraph, UPCGEditorGraph::StaticClass(), NAME_None, RF_Transient);
92 Записывает в EditorGraph->Schema значение UPCGEditorGraphSchema::StaticClass()
93 Вызывает EditorGraph->InitFromNodeGraph(InPCGGraph)
94 Возвращает EditorGraph
```

<a id="sym-586097"></a>

## SPCGEditorGraphDiff::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 98 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SPCGEditorGraphDiff::Construct(const FArguments & InArgs)
```

AST · строки 98–240

```
100 Записывает в LastPinTarget значение nullptr
101 Записывает в LastOtherPinTarget значение nullptr
102 Записывает в FoundDiffs значение MakeShared<TArray<FDiffSingleResult>>()
104 Вызывает FPCGDiffListCommands::Register()
106 Записывает в PanelOld.Graph значение InArgs._GraphOld
107 Записывает в PanelNew.Graph значение InArgs._GraphNew
109 Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
110 Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
112 Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
113 Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
115 Записывает в OpenInDefaults значение InArgs._OpenInDefaults
118 Если (const UPCGGraph* OldGraph = PanelOld.Graph)
120   Вызывает PanelOld.EditorGraph.Reset(CreateEditorGraphForDiff(const_cast<UPCGGraph*>(OldGraph)))
122 Если (const UPCGGraph* NewGraph = PanelNew.Graph)
124   Вызывает PanelNew.EditorGraph.Reset(CreateEditorGraphForDiff(const_cast<UPCGGraph*>(NewGraph)))
128 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
129 Объявляет — FDetailsViewArgs DetailsViewArgs;
130 Записывает в DetailsViewArgs.bShowDifferingPropertiesOption значение true
131 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
132 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
133 Записывает в DetailsViewArgs.ViewIdentifier значение FPCGGraphDetails::DiffViewIdentifier
135 Объявляет — const auto AlwaysReadOnly = FIsPropertyEditingEnabled::CreateLambda([] { return false; });
140 Записывает в OldDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
141 Вызывает OldDetailsView->SetIsPropertyEditingEnabledDelegate(AlwaysReadOnly)
142 Вызывает OldDetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode))
143 Вызывает OldDetailsView->ShowAllAdvancedProperties()
145 Записывает в NewDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
146 Вызывает NewDetailsView->SetIsPropertyEditingEnabledDelegate(AlwaysReadOnly)
147 Вызывает NewDetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode))
148 Вызывает NewDetailsView->ShowAllAdvancedProperties()
150 Записывает в DetailViewDiff значение MakeShared<FAsyncDetailViewDiff>(OldDetailsView.ToSharedRef(), NewDetailsView.ToSharedRef())
152 Объявляет — const TSharedRef<SHorizontalBox> DefaultEmptyPanel = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectGraphTip", "Select a difference to focus")) ];
161 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SNew(SSplitter) + SSplitter::Slot() .Value(0.2f) [ SNew(SBorder) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked(this, &SPCGEditorGraphDiff::OnOpenInDefaults) .Content() [ SNew(STextBlock) .Text(LOCTEXT("DefaultDiff", "Default Diff")) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ GenerateDiffListWidget() ] ] ] + SSplitter::Slot() .Value(0.8f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.7f) [ SNew(SSplitter) + SSplitter::Slot() .Value(0.5f) [ SAssignNew(PanelOld.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] + SSplitter::Slot() .Value(0.5f) [ SAssignNew(PanelNew.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] ] + SSplitter::Slot() .Value(0.3f) [ SAssignNew(DetailsSplitter, SDetailsSplitter) + SDetailsSplitter::Slot() .DetailsView(OldDetailsView) .DifferencesWithRightPanel_Lambda([this]() { return DetailViewDiff; }) .Value(0.5f) + SDetailsSplitter::Slot() .DetailsView(NewDetailsView) .Value(0.5f) ] ] ] ]
236 Вызывает PanelOld.GeneratePanel(PanelOld.EditorGraph.Get(), FoundDiffs)
237 Вызывает PanelNew.GeneratePanel(PanelNew.EditorGraph.Get(), FoundDiffs)
239 Вызывает ApplyViewLockState()
```

<a id="sym-586098"></a>

## SPCGEditorGraphDiff::Construct::__anon6a001faf0102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 136 · function

```
SPCGEditorGraphDiff::Construct::__anon6a001faf0102
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает false
```

<a id="sym-586099"></a>

## SPCGEditorGraphDiff::Construct::__anon6a001faf0202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 226 · function

```
SPCGEditorGraphDiff::Construct::__anon6a001faf0202()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает DetailViewDiff
```

<a id="sym-586100"></a>

## SPCGEditorGraphDiff::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 243 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SPCGEditorGraphDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 243–252

```
245 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
247 Если (DetailViewDiff)
249   Объявляет — constexpr float MaxTickTimeMs = 0.01f;
250   Вызывает DetailViewDiff->Tick(MaxTickTimeMs)
```

<a id="sym-586101"></a>

## SPCGEditorGraphDiff::CreateDiffWindow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 254 · function

```
TSharedPtr<SWindow> SPCGEditorGraphDiff::CreateDiffWindow(const UPCGGraph * OldGraph,const UPCGGraph * NewGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 254–282

```
257 Объявляет — FText WindowTitle;
258 Объявляет — const bool bIsSingleAsset = !NewGraph || !OldGraph || (NewGraph->GetFName() == OldGraph->GetFName());
259 Если (bIsSingleAsset)
261   Объявляет — const FString GraphName = NewGraph ? NewGraph->GetName() : (OldGraph ? OldGraph->GetName() : TEXT(""));
262   Записывает в WindowTitle значение FText::Format(LOCTEXT("PCGGraphDiffTitle", "{0} - PCG Graph Diff"), FText::FromString(GraphName))
264 Иначе
266   Записывает в WindowTitle значение LOCTEXT("PCGGraphDiffTitleNameless", "PCG Graph Diff")
269 Объявляет — const TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2f(1000.f, 800.f));
273 Вызывает Window->SetContent(SNew(SPCGEditorGraphDiff) .GraphOld(OldGraph) .GraphNew(NewGraph) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset))
280 Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
281 Возвращает Window
```

<a id="sym-586102"></a>

## SPCGEditorGraphDiff::OnOpenInDefaults

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 284 · function

```
FReply SPCGEditorGraphDiff::OnOpenInDefaults()
```

AST · строки 284–288

```
286 Вызывает OpenInDefaults.ExecuteIfBound(PanelOld.Graph, PanelNew.Graph)
287 Возвращает FReply::Handled()
```

<a id="sym-586103"></a>

## SPCGEditorGraphDiff::GenerateDiffListWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 290 · function

```
TSharedRef<SWidget> SPCGEditorGraphDiff::GenerateDiffListWidget()
```

AST · строки 290–363

```
292 Вызывает BuildDiffSourceArray()
294 Если (DiffListSource.Num() > 0)
296   Вызывает Algo::SortBy(DiffListSource, [](const FSharedDiffOnGraph& Data) { return Data->Result.Diff; })
298   Объявляет — const FPCGDiffListCommands& Commands = FPCGDiffListCommands::Get();
299   Записывает в KeyCommands значение MakeShared<FUICommandList>()
301   Вызывает KeyCommands->MapAction(Commands.Previous, FExecuteAction::CreateSP(this, &SPCGEditorGraphDiff::PrevDiff))
302   Вызывает KeyCommands->MapAction(Commands.Next, FExecuteAction::CreateSP(this, &SPCGEditorGraphDiff::NextDiff))
304   Объявляет — FToolBarBuilder ToolbarBuilder(KeyCommands.ToSharedRef(), FMultiBoxCustomization::None);
305   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Previous, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff"))
306   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Next, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff"))
307   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphDiff::OnToggleLockView)), NAME_None, LOCTEXT("LockGraphsLabel", "Lock/Unlock"), LOCTEXT("LockGraphsTooltip", "Pan and zoom both panels together, or scroll/zoom them independently"), TAttribute<FSlateIcon>(this, &SPCGEditorGraphDiff::GetLockViewImage))
314   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ ToolbarBuilder.MakeWidget() ] + SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("PropertyWindow.CategoryBackground")) .Padding(FMargin(2.0f)) .ForegroundColor(FAppStyle::GetColor("PropertyWindow.CategoryForeground")) .ToolTipText(LOCTEXT("DifferencesToolTip", "List of differences found between revisions, click to select")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RevisionDifferences", "Revision Differences")) ] ] + SVerticalBox::Slot() .Padding(1.f) .FillHeight(1.f) [ SAssignNew(DiffList, SDiffListViewType) .ListItemsSource(&DiffListSource) .OnGenerateRow(this, &SPCGEditorGraphDiff::OnGenerateRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SPCGEditorGraphDiff::OnSelectionChanged) ] ]
352 Иначе
354   Возвращает SNew(SBorder) .Padding(FMargin(2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoDifferences", "No differences found")) ]
```

<a id="sym-586104"></a>

## SPCGEditorGraphDiff::GenerateDiffListWidget::__anon6a001faf0302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 296 · function

```
SPCGEditorGraphDiff::GenerateDiffListWidget::__anon6a001faf0302(const FSharedDiffOnGraph& Data)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — []
296 Возвращает Data->Result.Diff
```

<a id="sym-586105"></a>

## SPCGEditorGraphDiff::BuildDiffSourceArray

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 365 · function

```
void SPCGEditorGraphDiff::BuildDiffSourceArray()
```

AST · строки 365–384

```
367 Вызывает FoundDiffs->Empty()
368 Вызывает DiffListSource.Empty()
370 Если (!PanelOld.EditorGraph || !PanelNew.EditorGraph)
372   Завершает вызов без значения
375 Вызывает FGraphDiffControl::DiffGraphs(PanelOld.EditorGraph.Get(), PanelNew.EditorGraph.Get(), *FoundDiffs)
377 Вызывает BuildGraphSettingsDiffs()
378 Вызывает BuildGraphParameterDiffs()
380 Перебор — for (const FDiffSingleResult& Diff : *FoundDiffs)
382   Вызывает DiffListSource.Add(MakeShared<FPCGDiffResultItem>(Diff))
```

<a id="sym-586106"></a>

## SPCGEditorGraphDiff::NextDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 386 · function

```
void SPCGEditorGraphDiff::NextDiff()
```

AST · строки 386–403

```
388 Если (DiffListSource.Num() == 0)
390   Завершает вызов без значения
393 Объявляет — int32 Index = GetCurrentDiffIndex();
394 Если (Index == INDEX_NONE)
397   Вызывает DiffList->SetSelection(DiffListSource[0])
398   Завершает вызов без значения
401 Записывает в Index значение (Index + 1) % DiffListSource.Num()
402 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-586107"></a>

## SPCGEditorGraphDiff::PrevDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 405 · function

```
void SPCGEditorGraphDiff::PrevDiff()
```

AST · строки 405–423

```
407 Если (DiffListSource.Num() == 0)
409   Завершает вызов без значения
412 Объявляет — int32 Index = GetCurrentDiffIndex();
413 Если (Index == INDEX_NONE)
416   Вызывает DiffList->SetSelection(DiffListSource[0])
417   Завершает вызов без значения
420 Записывает в Index значение (Index + DiffListSource.Num() - 1) % DiffListSource.Num()
422 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-586108"></a>

## SPCGEditorGraphDiff::GetCurrentDiffIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 425 · function

```
int32 SPCGEditorGraphDiff::GetCurrentDiffIndex() const
```

AST · строки 425–440

```
427 Объявляет — const TArray<FSharedDiffOnGraph> Selected = DiffList->GetSelectedItems();
428 Если (Selected.Num() == 1)
430   Цикл — for (int32 Index = 0; Index < DiffListSource.Num(); ++Index)
432     Если (DiffListSource[Index] == Selected[0])
434       Возвращает Index
439 Возвращает INDEX_NONE
```

<a id="sym-586109"></a>

## SPCGEditorGraphDiff::OnToggleLockView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 442 · function

```
void SPCGEditorGraphDiff::OnToggleLockView()
```

AST · строки 442–446

```
444 Записывает в bLockViews значение !bLockViews
445 Вызывает ApplyViewLockState()
```

<a id="sym-586110"></a>

## SPCGEditorGraphDiff::GetLockViewImage

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 448 · function

```
FSlateIcon SPCGEditorGraphDiff::GetLockViewImage() const
```

AST · строки 448–451

```
450 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), bLockViews ? "Icons.Lock" : "Icons.Unlock")
```

<a id="sym-586111"></a>

## SPCGEditorGraphDiff::ApplyViewLockState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 453 · function

```
void SPCGEditorGraphDiff::ApplyViewLockState()
```

AST · строки 453–472

```
455 Объявляет — const TSharedPtr<SGraphEditor> OldEditor = PanelOld.GraphEditor.Pin();
456 Объявляет — const TSharedPtr<SGraphEditor> NewEditor = PanelNew.GraphEditor.Pin();
457 Если (!OldEditor || !NewEditor)
459   Завершает вызов без значения
462 Если (bLockViews)
464   Вызывает OldEditor->LockToGraphEditor(PanelNew.GraphEditor)
465   Вызывает NewEditor->LockToGraphEditor(PanelOld.GraphEditor)
467 Иначе
469   Вызывает OldEditor->UnlockFromGraphEditor(PanelNew.GraphEditor)
470   Вызывает NewEditor->UnlockFromGraphEditor(PanelOld.GraphEditor)
```

<a id="sym-586112"></a>

## SPCGEditorGraphDiff::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 474 · function

```
TSharedRef<ITableRow> SPCGEditorGraphDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 474–481

```
476 Возвращает SNew(STableRow<FSharedDiffOnGraph>, OwnerTable) .Content() [ Item->GenerateWidget() ]
```

<a id="sym-586113"></a>

## SPCGEditorGraphDiff::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 483 · function

```
void SPCGEditorGraphDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

AST · строки 483–563

```
485 Если (!Item.IsValid())
487   Завершает вызов без значения
490 Объявляет — const FDiffSingleResult& Result = Item->Result;
492 Если (Result.Pin1)
494   Если (const TSharedPtr<SGraphEditor> OldEditor = PanelOld.GraphEditor.Pin())
496     Вызывает OldEditor->ClearSelectionSet()
498   Если (const TSharedPtr<SGraphEditor> NewEditor = PanelNew.GraphEditor.Pin())
500     Вызывает NewEditor->ClearSelectionSet()
503   Объявляет — auto FocusPin = [this](UEdGraphPin* InPin) { if (InPin) { LastPinTarget = InPin; UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph(); if (SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph)) { NodeGraphEditor->JumpToPin(InPin); } } };
516   Вызывает FocusPin(Result.Pin1)
517   Вызывает FocusPin(Result.Pin2)
519 Иначе
519   Если (Result.Node1)
521     Если (const TSharedPtr<SGraphEditor> OldEditor = PanelOld.GraphEditor.Pin())
523       Вызывает OldEditor->ClearSelectionSet()
525     Если (const TSharedPtr<SGraphEditor> NewEditor = PanelNew.GraphEditor.Pin())
527       Вызывает NewEditor->ClearSelectionSet()
530     Объявляет — auto FocusNode = [this](UEdGraphNode* InNode) { if (InNode) { UEdGraph* NodeGraph = InNode->GetGraph(); if (SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph)) { NodeGraphEditor->JumpToNode(InNode, false); } } };
542     Вызывает FocusNode(Result.Node1)
543     Вызывает FocusNode(Result.Node2)
546     Объявляет — UEdGraphNode* OldNode = Result.Diff == EDiffType::NODE_ADDED ? Result.Node2 : Result.Node1;
547     Объявляет — UEdGraphNode* NewNode = Result.Diff == EDiffType::NODE_ADDED ? Result.Node1 : Result.Node2;
549     Вызывает ShowSettingsForNodes(OldNode, NewNode)
551   Иначе
551     Если (Result.Object1 || Result.Object2)
554       Если (Result.OwningObjectPath == TEXT("PCG.Parameter"))
556         Вызывает ShowGraphParametersDetails()
558       Иначе
560         Вызывает ShowGraphSettingsDetails()
```

<a id="sym-586114"></a>

## SPCGEditorGraphDiff::OnSelectionChanged::__anon6a001faf0402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 504 · function

```
SPCGEditorGraphDiff::OnSelectionChanged::__anon6a001faf0402(UEdGraphPin* InPin)
```

Лямбда AST · строки 504–514

```
503 Захват лямбды — [this]
505 Если (InPin)
507   Записывает в LastPinTarget значение InPin
508   Объявляет — UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph();
509   Если (SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph))
511     Вызывает NodeGraphEditor->JumpToPin(InPin)
```

<a id="sym-586115"></a>

## SPCGEditorGraphDiff::OnSelectionChanged::__anon6a001faf0502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 531 · function

```
SPCGEditorGraphDiff::OnSelectionChanged::__anon6a001faf0502(UEdGraphNode* InNode)
```

Лямбда AST · строки 531–540

```
530 Захват лямбды — [this]
532 Если (InNode)
534   Объявляет — UEdGraph* NodeGraph = InNode->GetGraph();
535   Если (SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph))
537     Вызывает NodeGraphEditor->JumpToNode(InNode, false)
```

<a id="sym-586116"></a>

## SPCGEditorGraphDiff::ShowSettingsForNodes

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 565 · function

```
void SPCGEditorGraphDiff::ShowSettingsForNodes(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

AST · строки 565–589

```
567 Объявляет — UObject* OldSettings = nullptr;
568 Объявляет — UObject* NewSettings = nullptr;
570 Если (const UPCGEditorGraphNodeBase* OldPCGEdNode = Cast<UPCGEditorGraphNodeBase>(OldNode))
572   Если (const UPCGNode* PCGNode = OldPCGEdNode->GetPCGNode())
574     Записывает в OldSettings значение PCGNode->GetSettings()
578 Если (const UPCGEditorGraphNodeBase* NewPCGEdNode = Cast<UPCGEditorGraphNodeBase>(NewNode))
580   Если (const UPCGNode* PCGNode = NewPCGEdNode->GetPCGNode())
582     Записывает в NewSettings значение PCGNode->GetSettings()
586 Записывает в CurrentDetailsMode значение EDetailsMode::Node
587 Вызывает OldDetailsView->SetObject(OldSettings)
588 Вызывает NewDetailsView->SetObject(NewSettings)
```

<a id="sym-586117"></a>

## SPCGEditorGraphDiff::ShowGraphSettingsDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 591 · function

```
void SPCGEditorGraphDiff::ShowGraphSettingsDetails()
```

AST · строки 591–596

```
593 Записывает в CurrentDetailsMode значение EDetailsMode::GraphSettings
594 Вызывает OldDetailsView->SetObject(const_cast<UPCGGraph*>(PanelOld.Graph))
595 Вызывает NewDetailsView->SetObject(const_cast<UPCGGraph*>(PanelNew.Graph))
```

<a id="sym-586118"></a>

## SPCGEditorGraphDiff::ShowGraphParametersDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 598 · function

```
void SPCGEditorGraphDiff::ShowGraphParametersDetails()
```

AST · строки 598–603

```
600 Записывает в CurrentDetailsMode значение EDetailsMode::GraphParameters
601 Вызывает OldDetailsView->SetObject(const_cast<UPCGGraph*>(PanelOld.Graph))
602 Вызывает NewDetailsView->SetObject(const_cast<UPCGGraph*>(PanelNew.Graph))
```

<a id="sym-586119"></a>

## SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 605 · function

```
bool SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 605–641

```
609 Объявляет — auto IsBagProperty = [](const FProperty* Property) { const FStructProperty* StructProp = CastField<FStructProperty>(Property); return StructProp && StructProp->Struct == FInstancedPropertyBag::StaticStruct(); };
615 Объявляет — auto IsInUserParametersBag = [&IsBagProperty](const FPropertyAndParent& InProp) { if (IsBagProperty(&InProp.Property)) { return true; } for (const FProperty* Parent : InProp.ParentProperties) { if (IsBagProperty(Parent)) { return true; } } return false; };
631 Выбор ветви — switch (CurrentDetailsMode)
633   Ветка EDetailsMode::GraphParameters
634     Возвращает IsInUserParametersBag(PropertyAndParent)
635   Ветка EDetailsMode::GraphSettings
636     Возвращает !IsInUserParametersBag(PropertyAndParent)
637   Ветка EDetailsMode::Node
638   Ветка default
639     Возвращает true
```

<a id="sym-586120"></a>

## SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode::__anon6a001faf0602

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 610 · function

```
SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode::__anon6a001faf0602(const FProperty* Property)
```

Лямбда AST · строки 610–613

```
609 Захват лямбды — []
611 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
612 Возвращает StructProp && StructProp->Struct == FInstancedPropertyBag::StaticStruct()
```

<a id="sym-586121"></a>

## SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode::__anon6a001faf0702

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 616 · function

```
SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode::__anon6a001faf0702(const FPropertyAndParent& InProp)
```

Лямбда AST · строки 616–629

```
615 Захват лямбды — [&IsBagProperty]
617 Если (IsBagProperty(&InProp.Property))
619   Возвращает true
621 Перебор — for (const FProperty* Parent : InProp.ParentProperties)
623   Если (IsBagProperty(Parent))
625     Возвращает true
628 Возвращает false
```

<a id="sym-586122"></a>

## SPCGEditorGraphDiff::BuildGraphSettingsDiffs

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 643 · function

```
void SPCGEditorGraphDiff::BuildGraphSettingsDiffs()
```

AST · строки 643–691

```
645 Объявляет — const UPCGGraph* OldGraph = PanelOld.Graph;
646 Объявляет — const UPCGGraph* NewGraph = PanelNew.Graph;
647 Если (!OldGraph || !NewGraph)
649   Завершает вызов без значения
654 Объявляет — static const TSet<FName> SkippedHeadProperties = { // Covered by FGraphDiffControl::DiffGraphs (UEdGraph nodes/pins). TEXT("Nodes"), TEXT("ExtraEditorNodes"), TEXT("InputNode"), TEXT("OutputNode"), // Covered by BuildGraphParameterDiffs. TEXT("UserParameters"), // Editor cosmetics that rarely warrant a diff entry. TEXT("GraphCustomization"), // @todo_pcg: To be supported eventually. TEXT("ToolData"), };
668 Объявляет — TArray<FSingleObjectDiffEntry> PropertyDiffs;
669 Вызывает DiffUtils::CompareUnrelatedObjects(OldGraph, NewGraph, PropertyDiffs)
671 Перебор — for (const FSingleObjectDiffEntry& Entry : PropertyDiffs)
673   Объявляет — const FString HeadName = Entry.Identifier.GetRootProperty(1).ToDisplayName();
674   Если (SkippedHeadProperties.Contains(FName(*HeadName)))
676     Переходит к следующей итерации — continue;
679   Объявляет — FDiffSingleResult Result;
680   Записывает в Result.Object1 значение OldGraph
681   Записывает в Result.Object2 значение NewGraph
683   Объявляет — const FString FullPath = Entry.Identifier.ToDisplayName();
684   Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
685   Записывает в Result.Category значение EDiffType::MODIFICATION
686   Записывает в Result.DisplayString значение FText::Format(LOCTEXT("GraphSettingsChanged", "[Graph Settings] {0}"), FText::FromString(FullPath))
687   Записывает в Result.ToolTip значение Result.DisplayString
688   Записывает в Result.OwningObjectPath значение TEXT("PCG.Settings")
689   Вызывает FoundDiffs->Add(MoveTemp(Result))
```

<a id="sym-586123"></a>

## SPCGEditorGraphDiff::BuildGraphParameterDiffs

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 693 · function

```
void SPCGEditorGraphDiff::BuildGraphParameterDiffs()
```

AST · строки 693–777

```
695 Объявляет — const UPCGGraph* OldGraph = PanelOld.Graph;
696 Объявляет — const UPCGGraph* NewGraph = PanelNew.Graph;
697 Если (!OldGraph || !NewGraph)
699   Завершает вызов без значения
702 Объявляет — const FInstancedPropertyBag* OldBag = OldGraph->GetUserParametersStruct();
703 Объявляет — const FInstancedPropertyBag* NewBag = NewGraph->GetUserParametersStruct();
704 Если (!OldBag || !NewBag)
706   Завершает вызов без значения
709 Объявляет — TArray<UE::StructUtils::FPropertyBagDiffEntry> ParameterDiffs;
710 Вызывает UE::StructUtils::DiffPropertyBags(*OldBag, *NewBag, ParameterDiffs)
712 Перебор — for (const UE::StructUtils::FPropertyBagDiffEntry& Entry : ParameterDiffs)
714   Объявляет — const FText NameForDisplay = FText::FromName(!Entry.NewName.IsNone() ? Entry.NewName : Entry.OldName);
716   Объявляет — FDiffSingleResult Result;
717   Записывает в Result.Object1 значение OldGraph
718   Записывает в Result.Object2 значение NewGraph
720   Выбор ветви — switch (Entry.DiffType)
722     Ветка UE::StructUtils::EPropertyBagDiffType::Added
723       Записывает в Result.Diff значение EDiffType::OBJECT_ADDED
724       Записывает в Result.Category значение EDiffType::ADDITION
725       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamAdded", "[Parameter] Added: {0}"), NameForDisplay)
726       Выходит из ближайшего цикла или switch — break;
727     Ветка UE::StructUtils::EPropertyBagDiffType::Removed
728       Записывает в Result.Diff значение EDiffType::OBJECT_REMOVED
729       Записывает в Result.Category значение EDiffType::SUBTRACTION
730       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamRemoved", "[Parameter] Removed: {0}"), NameForDisplay)
731       Выходит из ближайшего цикла или switch — break;
732     Ветка UE::StructUtils::EPropertyBagDiffType::Renamed
733       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
734       Записывает в Result.Category значение EDiffType::MODIFICATION
735       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamRenamed", "[Parameter] Renamed: {0} -> {1}"), FText::FromName(Entry.OldName), FText::FromName(Entry.NewName))
736       Выходит из ближайшего цикла или switch — break;
737     Ветка UE::StructUtils::EPropertyBagDiffType::TypeChanged
738       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
739       Записывает в Result.Category значение EDiffType::MODIFICATION
740       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamTypeChanged", "[Parameter] Type changed: {0}"), NameForDisplay)
741       Выходит из ближайшего цикла или switch — break;
742     Ветка UE::StructUtils::EPropertyBagDiffType::ValueChanged
743       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
744       Записывает в Result.Category значение EDiffType::MODIFICATION
745       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamValueChanged", "[Parameter] Value changed: {0}"), NameForDisplay)
746       Выходит из ближайшего цикла или switch — break;
747     Ветка UE::StructUtils::EPropertyBagDiffType::CategoryChanged
748       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
749       Записывает в Result.Category значение EDiffType::MODIFICATION
750       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamCategoryChanged", "[Parameter] Category changed: {0}"), NameForDisplay)
751       Выходит из ближайшего цикла или switch — break;
752     Ветка UE::StructUtils::EPropertyBagDiffType::MetaDataChanged
753       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
754       Записывает в Result.Category значение EDiffType::MODIFICATION
755       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamMetaDataChanged", "[Parameter] Metadata changed ({0}): {1}"), FText::FromName(Entry.MetaDataKey), NameForDisplay)
756       Выходит из ближайшего цикла или switch — break;
757     Ветка UE::StructUtils::EPropertyBagDiffType::FlagsChanged
758       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
759       Записывает в Result.Category значение EDiffType::MODIFICATION
760       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamFlagsChanged", "[Parameter] Flags changed: {0}"), NameForDisplay)
761       Выходит из ближайшего цикла или switch — break;
762     Ветка UE::StructUtils::EPropertyBagDiffType::Reordered
763       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
764       Записывает в Result.Category значение EDiffType::MINOR
765       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamReordered", "[Parameter] Reordered: {0}"), NameForDisplay)
766       Выходит из ближайшего цикла или switch — break;
767     Ветка default
768       Записывает в Result.Diff значение EDiffType::OBJECT_PROPERTY
769       Записывает в Result.Category значение EDiffType::MODIFICATION
770       Записывает в Result.DisplayString значение FText::Format(LOCTEXT("ParamChanged", "[Parameter] Changed: {0}"), NameForDisplay)
771       Выходит из ближайшего цикла или switch — break;
773   Записывает в Result.ToolTip значение Result.DisplayString
774   Записывает в Result.OwningObjectPath значение TEXT("PCG.Parameter")
775   Вызывает FoundDiffs->Add(MoveTemp(Result))
```

<a id="sym-586124"></a>

## SPCGEditorGraphDiff::GetGraphEditorForGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 779 · function

```
SGraphEditor * SPCGEditorGraphDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

AST · строки 779–796

```
781 Если (const TSharedPtr<SGraphEditor> OldEditor = PanelOld.GraphEditor.Pin())
783   Если (OldEditor->GetCurrentGraph() == Graph)
785     Возвращает OldEditor.Get()
788 Если (const TSharedPtr<SGraphEditor> NewEditor = PanelNew.GraphEditor.Pin())
790   Если (NewEditor->GetCurrentGraph() == Graph)
792     Возвращает NewEditor.Get()
795 Возвращает nullptr
```

<a id="sym-586125"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::FPCGDiffPanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 801 · function

```
SPCGEditorGraphDiff::FPCGDiffPanel::FPCGDiffPanel()
```

Границы Ctags · строки 801–805

```
804 Пустое тело функции.
```

<a id="sym-586126"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::GeneratePanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 807 · function

```
void SPCGEditorGraphDiff::FPCGDiffPanel::GeneratePanel(UEdGraph * InGraph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults)
```

Границы Ctags · строки 807–839

```
809 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("PCGDiffPanelNoGraph", "Graph does not exist in this revision")) ];
816 Если (InGraph)
818   Объявляет — FGraphAppearanceInfo AppearanceInfo;
819   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "DIFF")
821   Объявляет — TSharedRef<SGraphEditor> Editor = SNew(SGraphEditor) .GraphToEdit(InGraph) .DiffResults(DiffResults) .IsEditable(false) .TitleBar( SNew(SBorder) .HAlign(HAlign_Center) .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(GetTitle()) ]) .Appearance(AppearanceInfo);
834   Записывает в GraphEditor значение Editor
835   Записывает в Widget значение Editor
838 Вызывает GraphEditorBorder->SetContent(Widget.ToSharedRef())
```

<a id="sym-586127"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::GetTitle

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.cpp, строка 841 · function

```
FText SPCGEditorGraphDiff::FPCGDiffPanel::GetTitle() const
```

Границы Ctags · строки 841–881

```
843 Объявляет — FText Title = LOCTEXT("CurrentRevision", "Current Revision");
845 Если (!RevisionInfo.Revision.IsEmpty())
847   Объявляет — const FText DateText = FText::AsDate(RevisionInfo.Date, EDateTimeStyle::Short);
848   Объявляет — const FText RevisionText = FText::FromString(RevisionInfo.Revision);
849   Объявляет — const FText ChangelistText = FText::AsNumber(RevisionInfo.Changelist, &FNumberFormattingOptions::DefaultNoGrouping());
851   Если (bShowAssetName && Graph)
853     Объявляет — const FString AssetName = Graph->GetName();
854     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
856       Записывает в Title значение FText::Format(LOCTEXT("NamedRevisionFmtCL", "{0} - Revision {1}, CL {2}, {3}"), FText::FromString(AssetName), RevisionText, ChangelistText, DateText)
858     Иначе
860       Записывает в Title значение FText::Format(LOCTEXT("NamedRevisionFmt", "{0} - Revision {1}, {2}"), FText::FromString(AssetName), RevisionText, DateText)
863   Иначе
865     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
867       Записывает в Title значение FText::Format(LOCTEXT("PreviousRevisionFmtCL", "Revision {0}, CL {1}, {2}"), RevisionText, ChangelistText, DateText)
869     Иначе
871       Записывает в Title значение FText::Format(LOCTEXT("PreviousRevisionFmt", "Revision {0}, {1}"), RevisionText, DateText)
875 Иначе
875   Если (bShowAssetName && Graph)
877     Записывает в Title значение FText::Format(LOCTEXT("NamedCurrentRevisionFmt", "{0} - Current Revision"), FText::FromString(Graph->GetName()))
880 Возвращает Title
```

<a id="sym-586128"></a>

## FPCGDiffResultItem::FPCGDiffResultItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 28 · function

```
FPCGDiffResultItem::FPCGDiffResultItem(const FDiffSingleResult & InResult)
```

AST · строки 28–31

```
29 Инициализирует — : Result(InResult)
30 Пустое тело функции.
```

<a id="sym-586129"></a>

## FPCGDiffResultItem::GenerateWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 33 · prototype

```
TSharedRef<SWidget> FPCGDiffResultItem::GenerateWidget() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586093)

<a id="sym-586130"></a>

## SPCGEditorGraphDiff::DECLARE_DELEGATE_TwoParams

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 42 · prototype

```
SPCGEditorGraphDiff::DECLARE_DELEGATE_TwoParams(FOpenInDefaults,const UPCGGraph *,const UPCGGraph *)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOpenInDefaults,const UPCGGraph *,const UPCGGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-586131"></a>

## SPCGEditorGraphDiff::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 44 · function

```
SPCGEditorGraphDiff::SLATE_BEGIN_ARGS(SPCGEditorGraphDiff)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-586132"></a>

## SPCGEditorGraphDiff::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 45 · prototype

```
SPCGEditorGraphDiff::SLATE_ARGUMENT(const UPCGGraph *,GraphOld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-586133"></a>

## SPCGEditorGraphDiff::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 54 · prototype

```
void SPCGEditorGraphDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-586134"></a>

## SPCGEditorGraphDiff::CreateDiffWindow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 57 · prototype

```
TSharedPtr<SWindow> SPCGEditorGraphDiff::CreateDiffWindow(const UPCGGraph * OldGraph,const UPCGGraph * NewGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-0587.md#sym-586101)

Комментарий исходника

```
Create a diff window for two PCG graph interfaces.
```

<a id="sym-586135"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::FPCGDiffPanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 67 · prototype

```
SPCGEditorGraphDiff::FPCGDiffPanel::FPCGDiffPanel()
```

[Разбор связанной реализации](symbols-0587.md#sym-586125)

<a id="sym-586136"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::GeneratePanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 70 · prototype

```
void SPCGEditorGraphDiff::FPCGDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults)
```

[Разбор связанной реализации](symbols-0587.md#sym-586126)

Комментарий исходника

```
Generate the graph editor panel with diff highlighting.
```

<a id="sym-586137"></a>

## SPCGEditorGraphDiff::FPCGDiffPanel::GetTitle

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 73 · prototype

```
FText SPCGEditorGraphDiff::FPCGDiffPanel::GetTitle() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586127)

Комментарий исходника

```
Get a title describing this revision.
```

<a id="sym-586138"></a>

## SPCGEditorGraphDiff::CreateEditorGraphForDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 91 · prototype

```
UPCGEditorGraph * SPCGEditorGraphDiff::CreateEditorGraphForDiff(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0587.md#sym-586096)

Комментарий исходника

```
Construct a UPCGEditorGraph from a UPCGGraph for diff purposes.
```

<a id="sym-586139"></a>

## SPCGEditorGraphDiff::ShowSettingsForNodes

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 102 · prototype

```
void SPCGEditorGraphDiff::ShowSettingsForNodes(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586116)

Комментарий исходника

```
Update the details splitter to show settings for the given node pair.
```

<a id="sym-586140"></a>

## SPCGEditorGraphDiff::ShowGraphSettingsDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 105 · prototype

```
void SPCGEditorGraphDiff::ShowGraphSettingsDetails()
```

[Разбор связанной реализации](symbols-0587.md#sym-586117)

Комментарий исходника

```
Point the details splitter at the two UPCGGraph objects with the UserParameters bag hidden.
```

<a id="sym-586141"></a>

## SPCGEditorGraphDiff::ShowGraphParametersDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 108 · prototype

```
void SPCGEditorGraphDiff::ShowGraphParametersDetails()
```

[Разбор связанной реализации](symbols-0587.md#sym-586118)

Комментарий исходника

```
Point the details splitter at the two UPCGGraph objects filtered to the UserParameters bag.
```

<a id="sym-586142"></a>

## SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 111 · prototype

```
bool SPCGEditorGraphDiff::IsPropertyVisibleInCurrentMode(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586119)

Комментарий исходника

```
Visibility filter applied to both details views; driven by CurrentDetailsMode.
```

<a id="sym-586143"></a>

## SPCGEditorGraphDiff::BuildGraphSettingsDiffs

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 114 · prototype

```
void SPCGEditorGraphDiff::BuildGraphSettingsDiffs()
```

[Разбор связанной реализации](symbols-0587.md#sym-586122)

Комментарий исходника

```
Append graph-level UPROPERTY diffs (HiGen, cooking, runtime flags, etc.) to FoundDiffs.
```

<a id="sym-586144"></a>

## SPCGEditorGraphDiff::BuildGraphParameterDiffs

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 117 · prototype

```
void SPCGEditorGraphDiff::BuildGraphParameterDiffs()
```

[Разбор связанной реализации](symbols-0587.md#sym-586123)

Комментарий исходника

```
Append per-parameter diffs from the two graphs' UserParameters property bags to FoundDiffs.
```

<a id="sym-586145"></a>

## SPCGEditorGraphDiff::OnOpenInDefaults

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 119 · prototype

```
FReply SPCGEditorGraphDiff::OnOpenInDefaults()
```

[Разбор связанной реализации](symbols-0587.md#sym-586102)

<a id="sym-586146"></a>

## SPCGEditorGraphDiff::GenerateDiffListWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 120 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphDiff::GenerateDiffListWidget()
```

[Разбор связанной реализации](symbols-0587.md#sym-586103)

<a id="sym-586147"></a>

## SPCGEditorGraphDiff::BuildDiffSourceArray

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 121 · prototype

```
void SPCGEditorGraphDiff::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-0587.md#sym-586105)

<a id="sym-586148"></a>

## SPCGEditorGraphDiff::NextDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 123 · prototype

```
void SPCGEditorGraphDiff::NextDiff()
```

[Разбор связанной реализации](symbols-0587.md#sym-586106)

<a id="sym-586149"></a>

## SPCGEditorGraphDiff::PrevDiff

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 124 · prototype

```
void SPCGEditorGraphDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-0587.md#sym-586107)

<a id="sym-586150"></a>

## SPCGEditorGraphDiff::GetCurrentDiffIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 125 · prototype

```
int32 SPCGEditorGraphDiff::GetCurrentDiffIndex() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586108)

<a id="sym-586151"></a>

## SPCGEditorGraphDiff::OnToggleLockView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 128 · prototype

```
void SPCGEditorGraphDiff::OnToggleLockView()
```

[Разбор связанной реализации](symbols-0587.md#sym-586109)

Комментарий исходника

```
Toggle handler hooked up to the lock toolbar button.
```

<a id="sym-586152"></a>

## SPCGEditorGraphDiff::GetLockViewImage

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 131 · prototype

```
FSlateIcon SPCGEditorGraphDiff::GetLockViewImage() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586110)

Комментарий исходника

```
Icon attribute — Lock when locked, Unlock when unlocked.
```

<a id="sym-586153"></a>

## SPCGEditorGraphDiff::ApplyViewLockState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 134 · prototype

```
void SPCGEditorGraphDiff::ApplyViewLockState()
```

[Разбор связанной реализации](symbols-0587.md#sym-586111)

Комментарий исходника

```
Apply the current bLockViews state to both panels' SGraphEditors.
```

<a id="sym-586154"></a>

## SPCGEditorGraphDiff::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 136 · prototype

```
void SPCGEditorGraphDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0587.md#sym-586113)

<a id="sym-586155"></a>

## SPCGEditorGraphDiff::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 137 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0587.md#sym-586112)

<a id="sym-586156"></a>

## SPCGEditorGraphDiff::GetGraphEditorForGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDiff.h, строка 138 · prototype

```
SGraphEditor * SPCGEditorGraphDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586124)

<a id="sym-586157"></a>

## PCGEditorGraphEmbeddedSubgraphsView::DECLARE_DELEGATE

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 27 · prototype

```
PCGEditorGraphEmbeddedSubgraphsView::DECLARE_DELEGATE(FOnRenameRequest)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-586158"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::Delete

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 33 · prototype

```
void PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::Delete()
```

[Разбор связанной реализации](symbols-0587.md#sym-586175)

<a id="sym-586159"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::RenameRequest

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 34 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::RenameRequest()
```

Передаёт управление OnRenameRequest.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает OnRenameRequest.ExecuteIfBound()
```

<a id="sym-586160"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 42 · function

```
PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::SLATE_BEGIN_ARGS(SEmbeddedSubgraphRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-586161"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 43 · prototype

```
PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::SLATE_ARGUMENT(TSharedPtr<FEmbeddedSubgraphItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-586162"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 47 · prototype

```
FText PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586181)

<a id="sym-586163"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 48 · prototype

```
EVisibility PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586182)

<a id="sym-586164"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 49 · prototype

```
void PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0587.md#sym-586185)

<a id="sym-586165"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnVerifyTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 50 · prototype

```
bool PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnVerifyTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0587.md#sym-586186)

<a id="sym-586166"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDragDetected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 51 · prototype

```
FReply PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDragDetected(const FGeometry &,const FPointerEvent &)
```

[Разбор связанной реализации](symbols-0587.md#sym-586187)

<a id="sym-586167"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDeleteClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 52 · prototype

```
FReply PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDeleteClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586183)

<a id="sym-586168"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnRenameRequest

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 53 · prototype

```
void PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnRenameRequest()
```

[Разбор связанной реализации](symbols-0587.md#sym-586184)

<a id="sym-586169"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DRAG_DROP_OPERATOR_TYPE

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 63 · prototype

```
PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DRAG_DROP_OPERATOR_TYPE(FEmbeddedSubgraphDragDropAction,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-586170"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::New

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 67 · function

```
TSharedRef<FEmbeddedSubgraphDragDropAction> PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::New(TSharedPtr<FEmbeddedSubgraphItem> InItem)
```

AST · строки 67–73

```
69 Объявляет — TSharedRef<FEmbeddedSubgraphDragDropAction> Operation = MakeShareable(new FEmbeddedSubgraphDragDropAction);
70 Записывает в Operation->Item значение InItem
71 Вызывает Operation->Construct()
72 Возвращает Operation
```

<a id="sym-586171"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnPanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 75 · prototype

```
FReply PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> &,const FVector2f &,const FVector2f &,UEdGraph &)
```

[Разбор связанной реализации](symbols-0587.md#sym-586176)

<a id="sym-586172"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnNode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 76 · prototype

```
FReply PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0587.md#sym-586177)

<a id="sym-586173"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::HoverTargetChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 77 · prototype

```
void PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0587.md#sym-586179)

<a id="sym-586174"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::GetHoverText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 78 · prototype

```
FText PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::GetHoverText() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586178)

<a id="sym-586175"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::Delete

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 82 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem::Delete()
```

Границы Ctags · строки 82–130

```
84 Объявляет — UPCGGraph* EmbeddedSubgraph = WeakEmbeddedSubgraph.Get();
85 Если (!EmbeddedSubgraph)
87   Завершает вызов без значения
90 Объявляет — TArray<UObject*> Referencers;
92 Перебор — for (auto Referencer : TFindObjectReferencers<UPCGGraph>({ EmbeddedSubgraph }, /*PackageToCheck =*/EmbeddedSubgraph->GetPackage(), /*bIgnoreTemplates =*/false))
95   Если (Referencer.Key->IsIn(Referencer.Value) || Referencer.Value->IsIn(Referencer.Key))
97     Переходит к следующей итерации — continue;
99   Вызывает Referencers.Add(Referencer.Value)
102 Объявляет — TMap<UPCGGraph*, UPCGGraph*> Redirects;
103 Вызывает Redirects.Add(EmbeddedSubgraph, nullptr)
105 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteEmbeddedSubgraph", "Delete Embedded Subgraph"));
106 Если (!Referencers.IsEmpty())
108   Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("DeleteWithReferencesMsg", "Embedded subgraph is referenced. Deleting the subgraph will invalidate those subgraph nodes. Are you sure?"), LOCTEXT("DeleteWithReferencesTitle", "Delete embedded subgraph with references?"));
111   Если (Ret != EAppReturnType::Yes)
113     Вызывает Transaction.Cancel()
114     Завершает вызов без значения
117   Перебор — for (UObject* Referencer : Referencers)
119     Вызывает Referencer->Modify()
120     Вызывает FArchiveReplaceObjectRef<UPCGGraph>(Referencer, Redirects)
124 Если (TSharedPtr<FPCGEditor> PCGEditor = WeakEditor.Pin())
126   Вызывает PCGEditor->CloseDocument(EmbeddedSubgraph)
129 Вызывает EmbeddedSubgraph->GetTypedOuter<UPCGGraph>()->DeleteEmbeddedSubgraph(EmbeddedSubgraph)
```

<a id="sym-586176"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnPanel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 132 · function

```
FReply PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

Границы Ctags · строки 132–149

```
134 Если (!Graph.GetSchema()->IsA<UPCGEditorGraphSchema>())
136   Возвращает FReply::Unhandled()
139 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(&Graph);
140 Если (!ensure(EditorGraph))
142   Возвращает FReply::Unhandled()
145 Объявляет — FAssetData Asset(Item->WeakEmbeddedSubgraph.Get());
146 Вызывает Graph.GetSchema()->DroppedAssetsOnGraph({ Asset }, GraphPosition, &Graph)
148 Возвращает FReply::Handled()
```

<a id="sym-586177"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnNode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 151 · function

```
FReply PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

Границы Ctags · строки 151–162

```
153 Объявляет — UEdGraphNode* CurrentHoveredNode = GetHoveredNode();
154 Если (!CurrentHoveredNode || !CurrentHoveredNode->GetGraph() || !CurrentHoveredNode->GetGraph()->GetSchema())
156   Возвращает FReply::Unhandled()
159 Объявляет — FAssetData Asset(Item->WeakEmbeddedSubgraph.Get());
160 Вызывает CurrentHoveredNode->GetGraph()->GetSchema()->DroppedAssetsOnNode({ Asset }, GraphPosition, CurrentHoveredNode)
161 Возвращает FReply::Handled()
```

<a id="sym-586178"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::GetHoverText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 164 · function

```
FText PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::GetHoverText() const
```

Границы Ctags · строки 164–167

```
166 Возвращает Item.IsValid() && Item->WeakEmbeddedSubgraph.IsValid() ? Item->WeakEmbeddedSubgraph->Title : LOCTEXT("InvalidHoverText", "Invalid")
```

<a id="sym-586179"></a>

## PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::HoverTargetChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 169 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::HoverTargetChanged()
```

Границы Ctags · строки 169–172

```
171 Вызывает SetSimpleFeedbackMessage(FPCGEditorStyle::Get().GetBrush("ClassIcon.PCGGraph"), FLinearColor::White, GetHoverText())
```

<a id="sym-586180"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 174 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> InOwner)
```

Границы Ctags · строки 174–230

```
176 Записывает в Item значение InArgs._Item
178 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
180 Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FPCGEditorStyle::Get().GetBrush("ClassIcon.PCGGraph")) ]
191 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .Text(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemLabel) .HintText(LOCTEXT("EmbeddedSubgraphLabelHint", "Label")) .OnTextCommitted(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnTextCommitted) .OnVerifyTextChanged(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnVerifyTextChanged) .IsSelected(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::IsSelected) .MultiLine(false) ]
205 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Visibility(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemVisibility) .OnClicked(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDeleteClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ]
221 Вызывает STableRow<TSharedPtr<FEmbeddedSubgraphItem>>::Construct( STableRow::FArguments() [ HorizontalBox ], InOwner )
229 Записывает в Item->OnRenameRequest значение FOnRenameRequest::CreateSP(this, &PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnRenameRequest)
```

<a id="sym-586181"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 232 · function

```
FText PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemLabel() const
```

Границы Ctags · строки 232–242

```
234 Если (UPCGGraph* Graph = Item->WeakEmbeddedSubgraph.Get())
236   Возвращает Graph->Title
238 Иначе
240   Возвращает LOCTEXT("UnknownEmbeddedSubgraphLabel", "Unknown Graph")
```

<a id="sym-586182"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 244 · function

```
EVisibility PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::GetItemVisibility() const
```

Границы Ctags · строки 244–247

```
246 Возвращает IsSelected() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-586183"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDeleteClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 249 · function

```
FReply PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDeleteClicked()
```

Границы Ctags · строки 249–260

```
251 Если (Item.IsValid())
253   Вызывает Item->Delete()
254   Возвращает FReply::Handled()
256 Иначе
258   Возвращает FReply::Unhandled()
```

<a id="sym-586184"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnRenameRequest

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 262 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnRenameRequest()
```

Границы Ctags · строки 262–268

```
264 Если (TextBlock.IsValid())
266   Вызывает TextBlock->EnterEditingMode()
```

<a id="sym-586185"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 270 · function

```
void PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

Границы Ctags · строки 270–278

```
272 Если (UPCGGraph* EmbeddedSubgraph = Item->WeakEmbeddedSubgraph.Get())
274   Объявляет — FScopedTransaction Transaction(PCGEditorGraphEmbeddedSubgraphsView::RenameEmbeddedSubgraphText);
275   Вызывает EmbeddedSubgraph->Modify()
276   Записывает в EmbeddedSubgraph->Title значение InNewText
```

<a id="sym-586186"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnVerifyTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 280 · function

```
bool PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnVerifyTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

Границы Ctags · строки 280–311

```
282 Объявляет — const UPCGGraph* EmbeddedSubgraph = Item->WeakEmbeddedSubgraph.Get();
283 Если (!EmbeddedSubgraph)
285   Возвращает false
288 Если (InNewText.IsEmpty())
290   Записывает в OutErrorMessage значение LOCTEXT("EmbeddedSubgraphLabelInvalidError", "Invalid label")
291   Возвращает false
294 Если (UPCGGraph* OuterGraph = EmbeddedSubgraph->GetTypedOuter<UPCGGraph>())
296   Перебор — for (UPCGGraph* CurrentEmbeddedSubgraph : OuterGraph->GetEmbeddedSubgraphs())
298     Если (CurrentEmbeddedSubgraph != EmbeddedSubgraph && CurrentEmbeddedSubgraph->Title.EqualToCaseIgnored(InNewText))
300       Записывает в OutErrorMessage значение LOCTEXT("EmbeddedSubgraphLabelAlreadyExistsError", "Local graph with same label already exists")
301       Возвращает false
305   Возвращает true
307 Иначе
309   Возвращает false
```

<a id="sym-586187"></a>

## PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDragDetected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 313 · function

```
FReply PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow::OnDragDetected(const FGeometry &,const FPointerEvent &)
```

Границы Ctags · строки 313–324

```
315 Если (Item.IsValid())
317   Если (TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction> DragDropOp = PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphDragDropAction::New(Item))
319     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
323 Возвращает FReply::Unhandled()
```

<a id="sym-586188"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::GetEditorGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 326 · function

```
UPCGGraph * SPCGEditorGraphEmbeddedSubgraphsView::GetEditorGraph() const
```

AST · строки 326–334

```
328 Если (TSharedPtr<FPCGEditor> PinnedEditor = PCGEditorPtr.Pin())
330   Возвращает PinnedEditor.IsValid() ? PinnedEditor->GetMainGraph() : nullptr
333 Возвращает nullptr
```

<a id="sym-586189"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 336 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::Construct(const FArguments & InArgs,const TSharedPtr<FPCGEditor> & InPCGEditor)
```

AST · строки 336–406

```
338 Записывает в PCGEditorPtr значение InPCGEditor
340 Объявляет — UPCGGraph* EditorGraph = GetEditorGraph();
341 Если (!EditorGraph)
343   Завершает вызов без значения
346 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
348 Операция — ChildSlot [ VerticalBox ]
356 Объявляет — TSharedRef<SHorizontalBox> ToolbarBox = SNew(SHorizontalBox);
358 Операция — ToolbarBox->AddSlot() .HAlign(HAlign_Fill) .FillWidth(1.f) [ SNew(SSearchBox) .OnTextChanged(this, &SPCGEditorGraphEmbeddedSubgraphsView::OnFilterTextChanged) ]
366 Операция — ToolbarBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("NewEmbeddedSubgraphToolTip", "New Embedded subgraph")) .OnClicked(this, &SPCGEditorGraphEmbeddedSubgraphsView::NewEmbeddedSubgraphClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ]
383 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(8.f, 8.f, 8.f, 4.f) [ ToolbarBox ]
393 Вызывает RefreshEmbeddedSubgraphsList()
395 Операция — VerticalBox->AddSlot() [ SAssignNew(ListView, SListView<TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem>>) .OnGenerateRow(this, &SPCGEditorGraphEmbeddedSubgraphsView::GenerateEmbeddedSubgraphRow) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&Items) .OnMouseButtonDoubleClick(this, &SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemDoubleClick) .OnKeyDownHandler(this, &SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemKeyDownHandler) .OnContextMenuOpening(this, &SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu) ]
```

<a id="sym-586190"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 408 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 408–417

```
410 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
412 Если (bRefreshRequested)
414   Вызывает RefreshEmbeddedSubgraphsList()
415   Записывает в bRefreshRequested значение false
```

<a id="sym-586191"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::NewEmbeddedSubgraphClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 419 · function

```
FReply SPCGEditorGraphEmbeddedSubgraphsView::NewEmbeddedSubgraphClicked()
```

AST · строки 419–437

```
421 Если (UPCGGraph* EditorGraph = GetEditorGraph())
424   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddEmbeddedSubgraph", "New Embedded subgraph"));
425   Если (UPCGGraph* NewGraph = EditorGraph->AddNewEmbeddedSubgraph())
427     Если (TSharedPtr<FPCGEditor> PinnedEditor = PCGEditorPtr.Pin())
429       Вызывает PinnedEditor->OpenDocument(NewGraph, FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
433   Вызывает RefreshEmbeddedSubgraphsList()
436 Возвращает FReply::Handled()
```

<a id="sym-586192"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnFilterTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 439 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::OnFilterTextChanged(const FText & InText)
```

AST · строки 439–443

```
441 Записывает в FilterText значение InText
442 Вызывает RequestRefresh()
```

<a id="sym-586193"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::RefreshEmbeddedSubgraphsList

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 445 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::RefreshEmbeddedSubgraphsList()
```

AST · строки 445–466

```
447 Вызывает Items.Empty()
449 Если (UPCGGraph* EditorGraph = GetEditorGraph())
451   Объявляет — FString FilterTextStr = FilterText.ToString();
452   Перебор — for (const auto& EmbeddedSubgraph : EditorGraph->GetEmbeddedSubgraphs())
454     Если (FilterText.IsEmpty() || EmbeddedSubgraph->Title.ToString().Contains(FilterTextStr))
456       Вызывает Items.Add(MakeShared<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem>(EmbeddedSubgraph, PCGEditorPtr))
462 Если (ListView.IsValid())
464   Вызывает ListView->RebuildList()
```

<a id="sym-586194"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::GenerateEmbeddedSubgraphRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 468 · function

```
TSharedRef<ITableRow> SPCGEditorGraphEmbeddedSubgraphsView::GenerateEmbeddedSubgraphRow(TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> InItem,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 468–471

```
470 Возвращает SNew(PCGEditorGraphEmbeddedSubgraphsView::SEmbeddedSubgraphRow, InOwner).Item(InItem)
```

<a id="sym-586195"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 473 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemDoubleClick(TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> InItem)
```

AST · строки 473–481

```
475 Если (TSharedPtr<FPCGEditor> PinnedEditor = PCGEditorPtr.Pin())
477   Объявляет — UPCGGraph* EmbeddedSubgraph = InItem->WeakEmbeddedSubgraph.Get();
479   Вызывает PinnedEditor->OpenDocument(EmbeddedSubgraph, FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
```

<a id="sym-586196"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemKeyDownHandler

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 483 · function

```
FReply SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemKeyDownHandler(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

AST · строки 483–505

```
485 Если (ListView->GetNumItemsSelected() != 1)
487   Возвращает FReply::Unhandled()
490 Если (InKeyEvent.GetKey() == EKeys::F2)
492   Объявляет — TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> Item = ListView->GetSelectedItems()[0];
493   Вызывает Item->RenameRequest()
494   Возвращает FReply::Handled()
497 Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
499   Объявляет — TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> Item = ListView->GetSelectedItems()[0];
500   Вызывает Item->Delete()
501   Возвращает FReply::Handled()
504 Возвращает FReply::Unhandled()
```

<a id="sym-586197"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 507 · function

```
TSharedPtr<SWidget> SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu()
```

AST · строки 507–542

```
509 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, /*InCommandList=*/nullptr);
510 Вызывает MenuBuilder.AddMenuEntry( PCGEditorGraphEmbeddedSubgraphsView::RenameEmbeddedSubgraphText, LOCTEXT("RenameEmbeddedSubgraph_Tooltip", "Allows renaming the selected embedded subgraph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { if (ListView->GetNumItemsSelected() == 1) { ListView->GetSelectedItems()[0]->RenameRequest(); } }), FCanExecuteAction::CreateSPLambda(this, [this]() { return ListView->GetNumItemsSelected() == 1; })) )
525 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteEmbeddedSubgraphs", "Delete Embedded Subgraph"), LOCTEXT("DeleteEmbeddedSubgraphs_Tooltip", "Removes the selected embedded subgraphs from the current graph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { TArray<TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem>> SelectedItems = ListView->GetSelectedItems(); for (auto& SelectedItem : SelectedItems) { SelectedItem->Delete(); } }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !ListView->GetSelectedItems().IsEmpty(); })) )
541 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-586198"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 516 · function

```
SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0102()
```

Лямбда AST · строки 516–521

```
515 Захват лямбды — [this]
517 Если (ListView->GetNumItemsSelected() == 1)
519   Вызывает ListView->GetSelectedItems()[0]->RenameRequest()
```

<a id="sym-586199"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 522 · function

```
SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0202()
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [this]
522 Возвращает ListView->GetNumItemsSelected() == 1
```

<a id="sym-586200"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 531 · function

```
SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0302()
```

Лямбда AST · строки 531–537

```
530 Захват лямбды — [this]
532 Объявляет — TArray<TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem>> SelectedItems = ListView->GetSelectedItems();
533 Перебор — for (auto& SelectedItem : SelectedItems)
535   Вызывает SelectedItem->Delete()
```

<a id="sym-586201"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.cpp, строка 538 · function

```
SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu::__anon333bf7aa0402()
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [this]
538 Возвращает !ListView->GetSelectedItems().IsEmpty()
```

<a id="sym-586202"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 27 · function

```
SPCGEditorGraphEmbeddedSubgraphsView::SLATE_BEGIN_ARGS(SPCGEditorGraphEmbeddedSubgraphsView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-586203"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 28 · prototype

```
SPCGEditorGraphEmbeddedSubgraphsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586204"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 31 · prototype

```
void SPCGEditorGraphEmbeddedSubgraphsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0587.md#sym-586190)

<a id="sym-586205"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 32 · function

```
void SPCGEditorGraphEmbeddedSubgraphsView::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bRefreshRequested значение true
```

<a id="sym-586206"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnFilterTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 35 · prototype

```
void SPCGEditorGraphEmbeddedSubgraphsView::OnFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0587.md#sym-586192)

<a id="sym-586207"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::NewEmbeddedSubgraphClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 36 · prototype

```
FReply SPCGEditorGraphEmbeddedSubgraphsView::NewEmbeddedSubgraphClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586191)

<a id="sym-586208"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::GenerateEmbeddedSubgraphRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 37 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphEmbeddedSubgraphsView::GenerateEmbeddedSubgraphRow(TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> InItem,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-0587.md#sym-586194)

<a id="sym-586209"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 38 · prototype

```
void SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemDoubleClick(TSharedPtr<PCGEditorGraphEmbeddedSubgraphsView::FEmbeddedSubgraphItem> InItem)
```

[Разбор связанной реализации](symbols-0587.md#sym-586195)

<a id="sym-586210"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemKeyDownHandler

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 39 · prototype

```
FReply SPCGEditorGraphEmbeddedSubgraphsView::OnEmbeddedSubgraphItemKeyDownHandler(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586196)

<a id="sym-586211"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::GetEditorGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 40 · prototype

```
UPCGGraph * SPCGEditorGraphEmbeddedSubgraphsView::GetEditorGraph() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586188)

<a id="sym-586212"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::RefreshEmbeddedSubgraphsList

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 41 · prototype

```
void SPCGEditorGraphEmbeddedSubgraphsView::RefreshEmbeddedSubgraphsList()
```

[Разбор связанной реализации](symbols-0587.md#sym-586193)

<a id="sym-586213"></a>

## SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphEmbeddedSubgraphsView.h, строка 42 · prototype

```
TSharedPtr<SWidget> SPCGEditorGraphEmbeddedSubgraphsView::OpenContextMenu()
```

[Разбор связанной реализации](symbols-0587.md#sym-586197)

<a id="sym-586214"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 33 · function

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue)
```

AST · строки 33–40

```
34 Инициализирует — : Parent(nullptr) , Value(InValue) , GraphNode(nullptr) , RootGraphNode(nullptr) , Pin()
39 Пустое тело функции.
```

<a id="sym-586215"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 42 · function

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FText & InValue)
```

AST · строки 42–45

```
43 Инициализирует — : FPCGEditorGraphFindResult(InValue.ToString())
44 Пустое тело функции.
```

<a id="sym-586216"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 47 · function

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue,const TSharedPtr<FPCGEditorGraphFindResult> & InParent,UEdGraphNode * InNode)
```

AST · строки 47–54

```
48 Инициализирует — : Parent(InParent) , Value(InValue) , GraphNode(InNode) , Pin()
53 Записывает в RootGraphNode значение (Parent.IsValid() && Parent.Pin()->RootGraphNode.IsValid()) ? Parent.Pin()->RootGraphNode : InNode
```

<a id="sym-586217"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 56 · function

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue,const TSharedPtr<FPCGEditorGraphFindResult> & InParent,UEdGraphPin * InPin)
```

AST · строки 56–63

```
57 Инициализирует — : Parent(InParent) , Value(InValue) , GraphNode(nullptr) , Pin(InPin)
62 Записывает в RootGraphNode значение (Parent.IsValid() && Parent.Pin()->RootGraphNode.IsValid()) ? Parent.Pin()->RootGraphNode : nullptr
```

<a id="sym-586218"></a>

## FPCGEditorGraphFindResult::OnClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 65 · function

```
FReply FPCGEditorGraphFindResult::OnClick(TWeakPtr<FPCGEditor> InPCGEditorPtr)
```

AST · строки 65–85

```
67 Объявляет — TSharedPtr<FPCGEditor> Editor = InPCGEditorPtr.Pin();
69 Если (!Editor)
71   Возвращает FReply::Handled()
74 Объявляет — UEdGraphPin* ResolvedPin = Pin.Get();
75 Если (ResolvedPin && ResolvedPin->GetOwningNode()->GetGraph() == Editor->GetFocusedEditorGraph())
77   Вызывает Editor->JumpToNode(ResolvedPin->GetOwningNode())
79 Иначе
81   Вызывает Editor->JumpToNode(RootGraphNode.Get())
84 Возвращает FReply::Handled()
```

<a id="sym-586219"></a>

## FPCGEditorGraphFindResult::OnDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 87 · function

```
FReply FPCGEditorGraphFindResult::OnDoubleClick(TWeakPtr<FPCGEditor> InPCGEditorPtr)
```

AST · строки 87–120

```
89 Объявляет — TSharedPtr<FPCGEditor> CurrentEditor = InPCGEditorPtr.Pin();
90 Объявляет — TSharedPtr<FPCGEditor> Editor = CurrentEditor;
91 Если (!Editor)
93   Возвращает FReply::Unhandled()
96 Если (ParentGraph)
98   Вызывает Editor->OpenEditorForGraph(ParentGraph->GetPCGGraph())
99   Записывает в Editor значение ParentGraph->GetEditor().Pin()
102 Если (Editor)
104   Если (Editor != CurrentEditor && CurrentEditor->GetStackBeingInspected())
106     Вызывает Editor->SetStackBeingInspectedFromAnotherEditor(*CurrentEditor->GetStackBeingInspected())
109   Если (UEdGraphPin* ResolvedPin = Pin.Get())
111     Вызывает Editor->JumpToNode(ResolvedPin->GetOwningNode())
113   Иначе
113     Если (GraphNode.IsValid())
115       Вызывает Editor->JumpToNode(GraphNode.Get())
119 Возвращает FReply::Handled()
```

<a id="sym-586220"></a>

## FPCGEditorGraphFindResult::GetToolTip

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 122 · function

```
FText FPCGEditorGraphFindResult::GetToolTip() const
```

AST · строки 122–141

```
124 Объявляет — FText ToolTip;
126 Если (UEdGraphPin* ResolvedPin = Pin.Get())
128   Если (UEdGraphNode* OwningNode = ResolvedPin->GetOwningNode())
130     Объявляет — FString ToolTipString;
131     Вызывает OwningNode->GetPinHoverText(*ResolvedPin, ToolTipString)
132     Записывает в ToolTip значение FText::FromString(ToolTipString)
135 Иначе
135   Если (GraphNode.IsValid())
137     Записывает в ToolTip значение GraphNode->GetTooltipText()
140 Возвращает ToolTip
```

<a id="sym-586221"></a>

## FPCGEditorGraphFindResult::GetCategory

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 143 · function

```
FText FPCGEditorGraphFindResult::GetCategory() const
```

AST · строки 143–154

```
145 Если (Pin.Get())
147   Возвращает LOCTEXT("PinCategory", "Pin")
149 Иначе
149   Если (GraphNode.IsValid())
151     Возвращает LOCTEXT("NodeCategory", "Node")
153 Возвращает FText::GetEmpty()
```

<a id="sym-586222"></a>

## FPCGEditorGraphFindResult::GetComment

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 156 · function

```
FText FPCGEditorGraphFindResult::GetComment() const
```

AST · строки 156–168

```
158 Если (GraphNode.IsValid())
160   Объявляет — const FString NodeComment = GraphNode->NodeComment;
161   Если (!NodeComment.IsEmpty())
163     Возвращает FText::Format(LOCTEXT("NodeCommentFmt", "Node Comment:[{0}]"), FText::FromString(NodeComment))
167 Возвращает FText::GetEmpty()
```

<a id="sym-586223"></a>

## FPCGEditorGraphFindResult::CreateIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 170 · function

```
TSharedRef<SWidget> FPCGEditorGraphFindResult::CreateIcon() const
```

AST · строки 170–204

```
172 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
173 Объявляет — const FSlateBrush* Brush = nullptr;
177 Если (UEdGraphPin* ResolvedPin = Pin.Get())
180   Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
181   Объявляет — const UEdGraphSchema* Schema = ResolvedPin->GetSchema();
182   Записывает в IconColor значение Schema->GetPinColor(ResolvedPin)
184 Иначе
184   Если (GraphNode.IsValid())
187     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.NodeGlyph"))
189     Если (const UPCGEditorGraphNodeBase* PCGNode = Cast<UPCGEditorGraphNodeBase>(GraphNode))
191       Если (Cast<UPCGBaseSubgraphNode>(PCGNode->GetPCGNode()))
193         Записывает в Brush значение FPCGEditorStyle::Get().GetBrush(TEXT("ClassIcon.PCGGraphInterface"))
196       Записывает в IconColor значение FSlateColor(PCGNode->GetNodeTitleColor())
200 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(GetCategory())
```

<a id="sym-586224"></a>

## SPCGEditorGraphFind::~SPCGEditorGraphFind

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 206 · function

```
SPCGEditorGraphFind::~SPCGEditorGraphFind()
```

AST · строки 206–212

```
208 Если (PCGEditorPtr.IsValid())
210   Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().OnInspectedStackChangedDelegate.RemoveAll(this)
```

<a id="sym-586225"></a>

## SPCGEditorGraphFind::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 214 · function

```
void SPCGEditorGraphFind::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 214–274

```
216 Записывает в PCGEditorPtr значение InPCGEditor
218 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
220 Если (PCGEditor)
222   Вызывает PCGEditor->GetInspectionDataManager().OnInspectedStackChangedDelegate.AddSP(this, &SPCGEditorGraphFind::OnInspectedStackChanged)
225 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .OnGetMenuContent(this, &SPCGEditorGraphFind::OnFindFilterMenu) .ContentPadding(1) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("PCGGraphSearchHint", "Enter text to find nodes...")) .OnTextChanged(this, &SPCGEditorGraphFind::OnSearchTextChanged) .OnTextCommitted(this, &SPCGEditorGraphFind::OnSearchTextCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SPCGEditorGraphFind::OnGenerateRow) .OnGetChildren(this, &SPCGEditorGraphFind::OnGetChildren) .OnSelectionChanged(this, &SPCGEditorGraphFind::OnTreeSelectionChanged) .OnMouseButtonDoubleClick(this, &SPCGEditorGraphFind::OnTreeDoubleClick) .OnKeyDownHandler(this, &SPCGEditorGraphFind::OnTreeViewKeyDown) .SelectionMode(ESelectionMode::Single) ] ] ]
```

<a id="sym-586226"></a>

## SPCGEditorGraphFind::FocusForUse

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 276 · function

```
void SPCGEditorGraphFind::FocusForUse()
```

AST · строки 276–284

```
279 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
280 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
283 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-586227"></a>

## SPCGEditorGraphFind::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 286 · function

```
void SPCGEditorGraphFind::OnSearchTextChanged(const FText & InText)
```

AST · строки 286–290

```
288 Записывает в SearchValue значение InText.ToString()
289 Вызывает InitiateSearch()
```

<a id="sym-586228"></a>

## SPCGEditorGraphFind::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 292 · function

```
void SPCGEditorGraphFind::OnSearchTextCommitted(const FText &,ETextCommit::Type InCommitType)
```

AST · строки 292–299

```
295 Если (InCommitType != ETextCommit::Type::OnUserMovedFocus)
297   Вызывает InitiateSearch()
```

<a id="sym-586229"></a>

## SPCGEditorGraphFind::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 301 · function

```
void SPCGEditorGraphFind::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

AST · строки 301–307

```
303 Если (!SearchValue.IsEmpty())
305   Вызывает InitiateSearch()
```

<a id="sym-586230"></a>

## SPCGEditorGraphFind::OnGetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 309 · function

```
void SPCGEditorGraphFind::OnGetChildren(FPCGEditorGraphFindResultPtr InItem,TArray<FPCGEditorGraphFindResultPtr> & OutChildren)
```

AST · строки 309–312

```
311 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-586231"></a>

## SPCGEditorGraphFind::OnTreeSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 314 · function

```
void SPCGEditorGraphFind::OnTreeSelectionChanged(FPCGEditorGraphFindResultPtr Item,ESelectInfo::Type)
```

AST · строки 314–320

```
316 Если (Item.IsValid())
318   Вызывает Item->OnClick(PCGEditorPtr)
```

<a id="sym-586232"></a>

## SPCGEditorGraphFind::OnTreeDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 322 · function

```
void SPCGEditorGraphFind::OnTreeDoubleClick(FPCGEditorGraphFindResultPtr Item)
```

AST · строки 322–328

```
324 Если (Item.IsValid())
326   Вызывает Item->OnDoubleClick(PCGEditorPtr)
```

<a id="sym-586233"></a>

## SPCGEditorGraphFind::OnTreeViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 330 · function

```
FReply SPCGEditorGraphFind::OnTreeViewKeyDown(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

AST · строки 330–342

```
332 Если (InKeyEvent.GetKey() == EKeys::Enter)
334   Объявляет — TArray<FPCGEditorGraphFindResultPtr> SelectedItems = TreeView->GetSelectedItems();
335   Если (SelectedItems.Num() == 1 && SelectedItems[0].IsValid())
337     Возвращает SelectedItems[0]->OnDoubleClick(PCGEditorPtr)
341 Возвращает FReply::Unhandled()
```

<a id="sym-586234"></a>

## SPCGEditorGraphFind::SetFindMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 344 · function

```
void SPCGEditorGraphFind::SetFindMode(EPCGGraphFindMode InFindMode)
```

AST · строки 344–351

```
346 Если (InFindMode != FindMode)
348   Записывает в FindMode значение InFindMode
349   Вызывает InitiateSearch()
```

<a id="sym-586235"></a>

## SPCGEditorGraphFind::IsCurrentFindMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 353 · function

```
bool SPCGEditorGraphFind::IsCurrentFindMode(EPCGGraphFindMode InFindMode) const
```

Результат определяет оператор == для левого операнда FindMode и правого операнда InFindMode.

AST · строки 353–356

```
355 Возвращает FindMode == InFindMode
```

<a id="sym-586236"></a>

## SPCGEditorGraphFind::OnFindFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 358 · function

```
TSharedRef<SWidget> SPCGEditorGraphFind::OnFindFilterMenu()
```

AST · строки 358–420

```
360 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
362 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MinimalExpansion", "Show minimum tree"), LOCTEXT("MinimalExpansionTooltip", "Shows minimum subset of visited tree to perform search."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPCGEditorGraphFind::SetFindMode, EPCGGraphFindMode::ShowMinimumTree), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorGraphFind::IsCurrentFindMode, EPCGGraphFindMode::ShowMinimumTree) ), NAME_None, EUserInterfaceActionType::RadioButton)
374 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FullExpansion", "Show full tree"), LOCTEXT("FullExpansionTooltip", "Shows the search results from the fully expanded tree, e.g. will have every occurrence."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPCGEditorGraphFind::SetFindMode, EPCGGraphFindMode::ShowFullTree), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorGraphFind::IsCurrentFindMode, EPCGGraphFindMode::ShowFullTree) ), NAME_None, EUserInterfaceActionType::RadioButton)
386 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FlatList", "Show flat graph list"), LOCTEXT("FlatListTooltip", "Shows the occurrences in all visited graphs but no hierarchy."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPCGEditorGraphFind::SetFindMode, EPCGGraphFindMode::ShowFlatList), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorGraphFind::IsCurrentFindMode, EPCGGraphFindMode::ShowFlatList) ), NAME_None, EUserInterfaceActionType::RadioButton)
398 Вызывает MenuBuilder.AddSeparator()
400 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SearchPins", "Include pin names"), LOCTEXT("SearchPinsTooltip", "TODO"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bShowPinResults = !bShowPinResults; InitiateSearch(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowPinResults; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
419 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-586237"></a>

## SPCGEditorGraphFind::OnFindFilterMenu::__anon5508dd770102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 406 · function

```
SPCGEditorGraphFind::OnFindFilterMenu::__anon5508dd770102()
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — [this]
407 Записывает в bShowPinResults значение !bShowPinResults
408 Вызывает InitiateSearch()
```

<a id="sym-586238"></a>

## SPCGEditorGraphFind::OnFindFilterMenu::__anon5508dd770202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 412 · function

```
SPCGEditorGraphFind::OnFindFilterMenu::__anon5508dd770202()
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [this]
413 Возвращает bShowPinResults
```

<a id="sym-586239"></a>

## SPCGEditorGraphFind::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 422 · function

```
TSharedRef<ITableRow> SPCGEditorGraphFind::OnGenerateRow(FPCGEditorGraphFindResultPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 422–455

```
424 Возвращает SNew(STableRow<TSharedPtr<FPCGEditorGraphFindResult>>, InOwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->Value)) .HighlightText(HighlightText) .ToolTipText(InItem->GetToolTip()) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(InItem->GetComment()) .ColorAndOpacity(FLinearColor::Yellow) .HighlightText(HighlightText) ] ]
```

<a id="sym-586240"></a>

## SPCGEditorGraphFind::InitiateSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 457 · function

```
void SPCGEditorGraphFind::InitiateSearch()
```

AST · строки 457–500

```
459 Объявляет — TArray<FString> Tokens;
460 Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
462 Вызывает ItemsFound.Empty()
463 Если (Tokens.Num() > 0)
465   Записывает в HighlightText значение FText::FromString(SearchValue)
466   Вызывает MatchTokens(Tokens)
470 Если (ItemsFound.Num() == 0)
472   Вызывает ItemsFound.Add(MakeShared<FPCGEditorGraphFindResult>(LOCTEXT("PCGGraphSearchNoResults", "No Results found")))
475 Вызывает TreeView->RequestTreeRefresh()
478 Объявляет — auto ExpandItem = [this](const FPCGEditorGraphFindResultPtr& Item, auto&& RecursiveCall) -> bool { check(Item); bool bShouldExpandItem = Item->bIsMatch; for (const FPCGEditorGraphFindResultPtr& Child : Item->Children) { bShouldExpandItem = RecursiveCall(Child, RecursiveCall); } if (bShouldExpandItem) { TreeView->SetItemExpansion(Item, true); } return bShouldExpandItem; };
496 Перебор — for (const FPCGEditorGraphFindResultPtr& Item : ItemsFound)
498   Вызывает ExpandItem(Item, ExpandItem)
```

<a id="sym-586241"></a>

## SPCGEditorGraphFind::InitiateSearch::__anon5508dd770302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 479 · function

```
bool SPCGEditorGraphFind::InitiateSearch::__anon5508dd770302(const FPCGEditorGraphFindResultPtr& Item, auto&& RecursiveCall)
```

Лямбда AST · строки 479–494

```
478 Захват лямбды — [this]
480 Вызывает check(Item)
481 Объявляет — bool bShouldExpandItem = Item->bIsMatch;
483 Перебор — for (const FPCGEditorGraphFindResultPtr& Child : Item->Children)
485   Записывает в bShouldExpandItem значение RecursiveCall(Child, RecursiveCall)
488 Если (bShouldExpandItem)
490   Вызывает TreeView->SetItemExpansion(Item, true)
493 Возвращает bShouldExpandItem
```

<a id="sym-586242"></a>

## PCGEditorGraphFind::GraphTree::GetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 510 · function

```
const TArray<GraphTree> & PCGEditorGraphFind::GraphTree::GetChildren() const
```

Границы Ctags · строки 510–510

```
510 Возвращает Children
```

<a id="sym-586243"></a>

## PCGEditorGraphFind::GraphTree::GetParent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 511 · function

```
const GraphTree * PCGEditorGraphFind::GraphTree::GetParent() const
```

AST · строки 511–511

```
511 Возвращает Parent
```

<a id="sym-586244"></a>

## PCGEditorGraphFind::GraphTree::HasVisitedGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 513 · function

```
bool PCGEditorGraphFind::GraphTree::HasVisitedGraph(UPCGGraph * InGraph) const
```

AST · строки 513–516

```
515 Возвращает Graph == InGraph || (Parent && Parent->HasVisitedGraph(InGraph))
```

<a id="sym-586245"></a>

## PCGEditorGraphFind::GraphTree::FindOrCreateChild

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 518 · function

```
GraphTree * PCGEditorGraphFind::GraphTree::FindOrCreateChild(UEdGraphNode * InNode,UPCGGraph * InGraph)
```

AST · строки 518–534

```
520 Перебор — for (GraphTree& Child : Children)
522   Если (Child.Node == InNode && Child.Graph == InGraph)
524     Возвращает &Child
529 Объявляет — GraphTree& NewChild = AddChild();
530 Записывает в NewChild.Node значение InNode
531 Записывает в NewChild.Graph значение InGraph
533 Возвращает &NewChild
```

<a id="sym-586246"></a>

## PCGEditorGraphFind::GraphTree::Collapse

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 537 · function

```
bool PCGEditorGraphFind::GraphTree::Collapse()
```

AST · строки 537–568

```
539 Цикл — for (int ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
541   Если (Children[ChildIndex].Collapse())
543     Вызывает Children.RemoveAt(ChildIndex, EAllowShrinking::No)
547 Объявляет — GraphTree* CurrentParent = Parent;
548 Объявляет — GraphTree* TopmostOccurrenceOfThisGraph = nullptr;
549 Цикл с условием — while (CurrentParent)
551   Если (CurrentParent->Graph == Graph)
553     Записывает в TopmostOccurrenceOfThisGraph значение CurrentParent
556   Записывает в CurrentParent значение CurrentParent->Parent
559 Если (TopmostOccurrenceOfThisGraph)
561   Вызывает TopmostOccurrenceOfThisGraph->AppendChildren(Children)
562   Возвращает true
564 Иначе
566   Возвращает false
```

<a id="sym-586247"></a>

## PCGEditorGraphFind::GraphTree::FindFirst

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 570 · function

```
GraphTree * PCGEditorGraphFind::GraphTree::FindFirst(UPCGGraph * InGraph)
```

AST · строки 570–582

```
572 Объявляет — TArray<GraphTree*> BFSExpansion = GetBreadthFirstExpansion();
573 Перебор — for (GraphTree* ExpandedNode : BFSExpansion)
575   Если (ExpandedNode->Graph == InGraph)
577     Возвращает ExpandedNode
581 Возвращает nullptr
```

<a id="sym-586248"></a>

## PCGEditorGraphFind::GraphTree::GetBreadthFirstExpansion

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 588 · function

```
TArray<GraphTree * > PCGEditorGraphFind::GraphTree::GetBreadthFirstExpansion()
```

AST · строки 588–605

```
590 Объявляет — TArray<GraphTree*> Expansion;
591 Вызывает Expansion.Add(this)
592 Объявляет — int ExpansionIndex = 0;
593 Цикл с условием — while (ExpansionIndex < Expansion.Num())
595   Объявляет — GraphTree* Current = Expansion[ExpansionIndex];
596   Перебор — for (GraphTree& Child : Current->Children)
598     Вызывает Expansion.Add(&Child)
601   Операция — ++ExpansionIndex
604 Возвращает Expansion
```

<a id="sym-586249"></a>

## PCGEditorGraphFind::GraphTree::AddChild

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 607 · function

```
GraphTree & PCGEditorGraphFind::GraphTree::AddChild()
```

Границы Ctags · строки 607–619

```
609 Объявляет — SIZE_T PreviouslyAllocatedSize = Children.GetAllocatedSize();
610 Объявляет — GraphTree& NewChild = Children.Emplace_GetRef();
611 Записывает в NewChild.Parent значение this
613 Если (Children.GetAllocatedSize() != PreviouslyAllocatedSize)
615   Вызывает UpdateParentPointers()
618 Возвращает NewChild
```

<a id="sym-586250"></a>

## PCGEditorGraphFind::GraphTree::AppendChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 621 · function

```
void PCGEditorGraphFind::GraphTree::AppendChildren(const TArray<GraphTree> & InChildren)
```

AST · строки 621–626

```
623 Вызывает Children.Append(InChildren)
625 Вызывает UpdateParentPointers()
```

<a id="sym-586251"></a>

## PCGEditorGraphFind::GraphTree::UpdateParentPointers

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 628 · function

```
void PCGEditorGraphFind::GraphTree::UpdateParentPointers()
```

AST · строки 628–635

```
630 Перебор — for (GraphTree& Child : Children)
632   Записывает в Child.Parent значение this
633   Вызывает Child.UpdateParentPointers()
```

<a id="sym-586252"></a>

## SPCGEditorGraphFind::MatchTokens

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 639 · function

```
void SPCGEditorGraphFind::MatchTokens(const TArray<FString> & InTokens)
```

AST · строки 639–888

```
641 Объявляет — TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
642 Объявляет — UPCGEditorGraph* PCGEditorGraph = PCGEditor ? PCGEditor->GetMainEditorGraph() : nullptr;
644 Если (!PCGEditor || !PCGEditorGraph)
646   Завершает вызов без значения
650 Объявляет — TSet<UPCGGraph*> AllGraphs;
651 Объявляет — UPCGGraph* ThisGraph = PCGEditorGraph->GetPCGGraph();
652 Вызывает AllGraphs.Add(ThisGraph)
654 Объявляет — PCGEditorGraphFind::GraphTree GraphRoot;
655 Записывает в GraphRoot.Graph значение ThisGraph
656 Записывает в GraphRoot.Node значение nullptr
658 Объявляет — auto VisitAllNodes = [&AllGraphs, PCGEditor](UPCGEditorGraph* EditorGraph, PCGEditorGraphFind::GraphTree& Parent, auto&& RecursiveCall) { if (!EditorGraph) { return; } for (UEdGraphNode* Node : EditorGraph->Nodes) { if (UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(Node)) { if (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(PCGEditorNode->GetPCGNode())) { if (UPCGGraph* Subgraph = SubgraphNode->GetSubgraph()) { // Check if this subgraph is already present in the hierarchy if (!Parent.HasVisitedGraph(Subgraph)) { AllGraphs.Add(Subgraph); if (PCGEditorGraphFind::GraphTree* Child = Parent.FindOrCreateChild(Node, Subgraph)) { RecursiveCall(PCGEditor->GetOrCreatePCGEditorGraph(Subgraph), *Child, RecursiveCall); } } } } } } };
689 Вызывает VisitAllNodes(PCGEditorGraph, GraphRoot, VisitAllNodes)
692 Объявляет — IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get();
693 Если (PCGEditor->GetStackBeingInspected() && PCGEditorModule)
695   Объявляет — const FPCGStack& CurrentStack = *PCGEditor->GetStackBeingInspected();
696   Объявляет — TArray<FPCGStackSharedPtr> Substacks = PCGEditorModule->GetExecutedStacksPtrs(CurrentStack);
698   Перебор — for (const FPCGStackSharedPtr& SubstackPtr : Substacks)
700     Объявляет — const FPCGStack& Substack = *SubstackPtr;
702     Если (Substack.GetStackFrames().Num() <= CurrentStack.GetStackFrames().Num())
704       Переходит к следующей итерации — continue;
708     Объявляет — PCGEditorGraphFind::GraphTree* Current = &GraphRoot;
709     Объявляет — int FrameIndex = CurrentStack.GetStackFrames().Num();
711     Объявляет — UEdGraphNode* SubgraphEditorNode = nullptr;
712     Объявляет — UPCGGraph* Subgraph = nullptr;
713     Объявляет — UPCGEditorGraph* CurrentEditorGraph = PCGEditorGraph;
718     Объявляет — auto CheckFramePair = [&Substack, &SubgraphEditorNode, &Subgraph, &CurrentEditorGraph](int NodeFrameIndex, int SubgraphFrameIndex) -> bool { if(SubgraphFrameIndex >= Substack.GetStackFrames().Num()) { return false; } const FPCGStackFrame& SubgraphNodeFrame = Substack.GetStackFrames()[NodeFrameIndex]; const UPCGNode* SubgraphNode = SubgraphNodeFrame.GetObject_GameThread<UPCGNode>(); SubgraphEditorNode = (SubgraphNode && CurrentEditorGraph) ? const_cast<UPCGEditorGraphNodeBase*>(CurrentEditorGraph->GetEditorNodeFromPCGNode(SubgraphNode)) : nullptr; const FPCGStackFrame& SubgraphFrame = Substack.GetStackFrames()[SubgraphFrameIndex]; Subgraph = const_cast<UPCGGraph*>(SubgraphFrame.GetObject_GameThread<UPCGGraph>()); return SubgraphEditorNode && Subgraph; };
734     Цикл с условием — while (FrameIndex < Substack.GetStackFrames().Num() && Current)
736       Объявляет — bool bProcessPair = false;
739       Если (CheckFramePair(FrameIndex, FrameIndex + 1))
741         Записывает в bProcessPair значение true
742         Обновляет FrameIndex операцией += с 2
745       Иначе
745         Если (CheckFramePair(FrameIndex, FrameIndex + 2))
747           Записывает в bProcessPair значение true
748           Обновляет FrameIndex операцией += с 3
750         Иначе
752           Операция — ++FrameIndex
755       Если (bProcessPair)
757         Вызывает AllGraphs.Add(Subgraph)
759         Записывает в Current значение Current->FindOrCreateChild(SubgraphEditorNode, Subgraph)
760         Записывает в CurrentEditorGraph значение Current && Subgraph ? PCGEditor->GetOrCreatePCGEditorGraph(Subgraph) : nullptr
762         Если (Current && CurrentEditorGraph)
764           Вызывает VisitAllNodes(CurrentEditorGraph, *Current, VisitAllNodes)
766         Иначе
769           Выходит из ближайшего цикла или switch — break;
779 Если (FindMode == EPCGGraphFindMode::ShowMinimumTree)
782   Вызывает GraphRoot.Collapse()
785 Если (FindMode == EPCGGraphFindMode::ShowMinimumTree || FindMode == EPCGGraphFindMode::ShowFullTree)
787   Объявляет — auto RecurseInGraphTree = [this, &InTokens, PCGEditor](const PCGEditorGraphFind::GraphTree& Node, TFunctionRef<FPCGEditorGraphFindResultPtr()> GetParentFunc, auto&& RecurseCall) -> void { check(Node.Graph); FString NodeString; FPCGEditorGraphFindResultPtr ThisResult; if (Node.Node) { NodeString = FString::Printf(TEXT("%s (%s)"), *FName::NameToDisplayString(Node.Graph->GetName(), /*bIsBool=*/false), *Node.Node->GetNodeTitle(ENodeTitleType::ListView).ToString()); } auto GetOrCreateNodeResult = [this, &Node, &NodeString, &ThisResult, &GetParentFunc, PCGEditor]() { FPCGEditorGraphFindResultPtr Parent = GetParentFunc(); check(Parent); if(!ThisResult.IsValid() && Node.Node) { ThisResult = MakeShared<FPCGEditorGraphFindResult>(NodeString, Parent, Node.Node); ThisResult->ParentGraph = PCGEditor->GetOrCreatePCGEditorGraph(Node.Graph); Parent->Children.Add(ThisResult); } return ThisResult ? ThisResult : Parent; }; // If current node (including dynamic graph name) matches tokens, add it if (StringMatchesSearchTokens(InTokens, NodeString)) { GetOrCreateNodeResult()->bIsMatch = true; } // Create local elements MatchTokensInternal(InTokens, PCGEditor->GetOrCreatePCGEditorGraph(Node.Graph), GetOrCreateNodeResult/*, MatchedTokens*/); // Continue through the tree for (const PCGEditorGraphFind::GraphTree& Child : Node.GetChildren()) { RecurseCall(Child, GetOrCreateNodeResult, RecurseCall); } };
830   Объявляет — FPCGEditorGraphFindResultPtr RootFindResult = MakeShared<FPCGEditorGraphFindResult>(FString("PCGTreeRoot"));
831   Объявляет — auto GetRootPtr = [&RootFindResult]() { return RootFindResult; };
833   Вызывает RecurseInGraphTree(GraphRoot, GetRootPtr, RecurseInGraphTree)
834   Вызывает ItemsFound.Append(RootFindResult->Children)
837 Иначе
837   Если (FindMode == EPCGGraphFindMode::ShowFlatList)
839     Перебор — for(UPCGGraph* Graph : AllGraphs)
841       Объявляет — FPCGEditorGraphFindResultPtr GraphNodePtr;
842       Объявляет — const FString GraphString = FName::NameToDisplayString(Graph->GetName(), /*bIsBool=*/false);
844       Объявляет — auto CreateGraphNode = [Graph, &GraphString, &GraphNodePtr, &GraphRoot, PCGEditor]() { if (!GraphNodePtr.IsValid()) { PCGEditorGraphFind::GraphTree* GraphTreeNode = GraphRoot.FindFirst(Graph); UEdGraphNode* EditorNode = nullptr; UEdGraphNode* RootEditorNode = nullptr; if (GraphTreeNode) { EditorNode = GraphTreeNode->Node; const PCGEditorGraphFind::GraphTree* GraphRootNode = GraphTreeNode; while (GraphRootNode->GetParent() && GraphRootNode->GetParent() != &GraphRoot) { GraphRootNode = GraphRootNode->GetParent(); } RootEditorNode = GraphRootNode->Node; } GraphNodePtr = MakeShared<FPCGEditorGraphFindResult>(GraphString, FPCGEditorGraphFindResultPtr(), EditorNode); GraphNodePtr->ParentGraph = PCGEditor->GetOrCreatePCGEditorGraph(Graph); GraphNodePtr->RootGraphNode = RootEditorNode; } return GraphNodePtr; };
875       Если (StringMatchesSearchTokens(InTokens, GraphString))
877         Записывает в CreateGraphNode()->bIsMatch значение true
880       Вызывает MatchTokensInternal(InTokens, PCGEditor->GetOrCreatePCGEditorGraph(Graph), CreateGraphNode/*, Results*/)
882       Если (GraphNodePtr)
884         Вызывает ItemsFound.Add(GraphNodePtr)
```

<a id="sym-586253"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 659 · function

```
SPCGEditorGraphFind::MatchTokens::__anon5508dd770402(UPCGEditorGraph* EditorGraph, PCGEditorGraphFind::GraphTree& Parent, auto&& RecursiveCall)
```

Лямбда AST · строки 659–686

```
658 Захват лямбды — [&AllGraphs, PCGEditor]
660 Если (!EditorGraph)
662   Завершает вызов без значения
665 Перебор — for (UEdGraphNode* Node : EditorGraph->Nodes)
667   Если (UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(Node))
669     Если (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(PCGEditorNode->GetPCGNode()))
671       Если (UPCGGraph* Subgraph = SubgraphNode->GetSubgraph())
674         Если (!Parent.HasVisitedGraph(Subgraph))
676           Вызывает AllGraphs.Add(Subgraph)
677           Если (PCGEditorGraphFind::GraphTree* Child = Parent.FindOrCreateChild(Node, Subgraph))
679             Вызывает RecursiveCall(PCGEditor->GetOrCreatePCGEditorGraph(Subgraph), *Child, RecursiveCall)
```

<a id="sym-586254"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 719 · function

```
bool SPCGEditorGraphFind::MatchTokens::__anon5508dd770502(int NodeFrameIndex, int SubgraphFrameIndex)
```

Лямбда AST · строки 719–732

```
718 Захват лямбды — [&Substack, &SubgraphEditorNode, &Subgraph, &CurrentEditorGraph]
720 Если (SubgraphFrameIndex >= Substack.GetStackFrames().Num())
722   Возвращает false
725 Объявляет — const FPCGStackFrame& SubgraphNodeFrame = Substack.GetStackFrames()[NodeFrameIndex];
726 Объявляет — const UPCGNode* SubgraphNode = SubgraphNodeFrame.GetObject_GameThread<UPCGNode>();
727 Записывает в SubgraphEditorNode значение (SubgraphNode && CurrentEditorGraph) ? const_cast<UPCGEditorGraphNodeBase*>(CurrentEditorGraph->GetEditorNodeFromPCGNode(SubgraphNode)) : nullptr
728 Объявляет — const FPCGStackFrame& SubgraphFrame = Substack.GetStackFrames()[SubgraphFrameIndex];
729 Записывает в Subgraph значение const_cast<UPCGGraph*>(SubgraphFrame.GetObject_GameThread<UPCGGraph>())
731 Возвращает SubgraphEditorNode && Subgraph
```

<a id="sym-586255"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770602

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 788 · function

```
void SPCGEditorGraphFind::MatchTokens::__anon5508dd770602(const PCGEditorGraphFind::GraphTree& Node, TFunctionRef<FPCGEditorGraphFindResultPtr()> GetParentFunc, auto&& RecurseCall)
```

Лямбда AST · строки 788–828

```
787 Захват лямбды — [this, &InTokens, PCGEditor]
789 Вызывает check(Node.Graph)
791 Объявляет — FString NodeString;
792 Объявляет — FPCGEditorGraphFindResultPtr ThisResult;
794 Если (Node.Node)
796   Записывает в NodeString значение FString::Printf(TEXT("%s (%s)"), *FName::NameToDisplayString(Node.Graph->GetName(), /*bIsBool=*/false), *Node.Node->GetNodeTitle(ENodeTitleType::ListView).ToString())
799 Объявляет — auto GetOrCreateNodeResult = [this, &Node, &NodeString, &ThisResult, &GetParentFunc, PCGEditor]() { FPCGEditorGraphFindResultPtr Parent = GetParentFunc(); check(Parent); if(!ThisResult.IsValid() && Node.Node) { ThisResult = MakeShared<FPCGEditorGraphFindResult>(NodeString, Parent, Node.Node); ThisResult->ParentGraph = PCGEditor->GetOrCreatePCGEditorGraph(Node.Graph); Parent->Children.Add(ThisResult); } return ThisResult ? ThisResult : Parent; };
815 Если (StringMatchesSearchTokens(InTokens, NodeString))
817   Записывает в GetOrCreateNodeResult()->bIsMatch значение true
821 Вызывает MatchTokensInternal(InTokens, PCGEditor->GetOrCreatePCGEditorGraph(Node.Graph), GetOrCreateNodeResult/*, MatchedTokens*/)
824 Перебор — for (const PCGEditorGraphFind::GraphTree& Child : Node.GetChildren())
826   Вызывает RecurseCall(Child, GetOrCreateNodeResult, RecurseCall)
```

<a id="sym-586256"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770602::__anon5508dd770702

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 800 · function

```
SPCGEditorGraphFind::MatchTokens::__anon5508dd770602::__anon5508dd770702()
```

Лямбда AST · строки 800–812

```
799 Захват лямбды — [this, &Node, &NodeString, &ThisResult, &GetParentFunc, PCGEditor]
801 Объявляет — FPCGEditorGraphFindResultPtr Parent = GetParentFunc();
802 Вызывает check(Parent)
804 Если (!ThisResult.IsValid() && Node.Node)
806   Записывает в ThisResult значение MakeShared<FPCGEditorGraphFindResult>(NodeString, Parent, Node.Node)
807   Записывает в ThisResult->ParentGraph значение PCGEditor->GetOrCreatePCGEditorGraph(Node.Graph)
808   Вызывает Parent->Children.Add(ThisResult)
811 Возвращает ThisResult ? ThisResult : Parent
```

<a id="sym-586257"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770802

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 831 · function

```
SPCGEditorGraphFind::MatchTokens::__anon5508dd770802()
```

Лямбда AST · строки 831–831

```
831 Захват лямбды — [&RootFindResult]
831 Возвращает RootFindResult
```

<a id="sym-586258"></a>

## SPCGEditorGraphFind::MatchTokens::__anon5508dd770902

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 845 · function

```
SPCGEditorGraphFind::MatchTokens::__anon5508dd770902()
```

Лямбда AST · строки 845–872

```
844 Захват лямбды — [Graph, &GraphString, &GraphNodePtr, &GraphRoot, PCGEditor]
846 Если (!GraphNodePtr.IsValid())
848   Объявляет — PCGEditorGraphFind::GraphTree* GraphTreeNode = GraphRoot.FindFirst(Graph);
850   Объявляет — UEdGraphNode* EditorNode = nullptr;
851   Объявляет — UEdGraphNode* RootEditorNode = nullptr;
853   Если (GraphTreeNode)
855     Записывает в EditorNode значение GraphTreeNode->Node
857     Объявляет — const PCGEditorGraphFind::GraphTree* GraphRootNode = GraphTreeNode;
858     Цикл с условием — while (GraphRootNode->GetParent() && GraphRootNode->GetParent() != &GraphRoot)
860       Записывает в GraphRootNode значение GraphRootNode->GetParent()
863     Записывает в RootEditorNode значение GraphRootNode->Node
866   Записывает в GraphNodePtr значение MakeShared<FPCGEditorGraphFindResult>(GraphString, FPCGEditorGraphFindResultPtr(), EditorNode)
867   Записывает в GraphNodePtr->ParentGraph значение PCGEditor->GetOrCreatePCGEditorGraph(Graph)
868   Записывает в GraphNodePtr->RootGraphNode значение RootEditorNode
871 Возвращает GraphNodePtr
```

<a id="sym-586259"></a>

## SPCGEditorGraphFind::MatchTokensInternal

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 890 · function

```
void SPCGEditorGraphFind::MatchTokensInternal(const TArray<FString> & InTokens,UPCGEditorGraph * PCGEditorGraph,TFunctionRef<FPCGEditorGraphFindResultPtr ()> GetParentFunc) const
```

AST · строки 890–957

```
892 Если (!PCGEditorGraph)
894   Завершает вызов без значения
897 Перебор — for (UEdGraphNode* Node : PCGEditorGraph->Nodes)
899   Вызывает check(Node)
901   Объявляет — const FString NodeString = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
904   Объявляет — FString NodeSearchString = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString() + Node->NodeComment;
907   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNodeBase = Cast<UPCGEditorGraphNodeBase>(Node);
908   Если (const UPCGNode* PCGNode = PCGEditorGraphNodeBase ? PCGEditorGraphNodeBase->GetPCGNode() : nullptr)
910     Вызывает NodeSearchString.Append(PCGNode->GetName())
913   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
915   Объявляет — FPCGEditorGraphFindResultPtr NodeResult;
916   Объявляет — auto GetOrCreateNodeResult = [&NodeResult, &NodeString, Node, PCGEditorGraph, &GetParentFunc]() -> FPCGEditorGraphFindResultPtr& { if (!NodeResult.IsValid()) { NodeResult = MakeShared<FPCGEditorGraphFindResult>(NodeString, GetParentFunc(), Node); NodeResult->ParentGraph = PCGEditorGraph; GetParentFunc()->Children.Add(NodeResult); } return NodeResult; };
928   Если (StringMatchesSearchTokens(InTokens, NodeSearchString))
930     Записывает в GetOrCreateNodeResult()->bIsMatch значение true
933   Объявляет — const UPCGEditorGraphNodeBase* PCGNode = Cast<const UPCGEditorGraphNodeBase>(Node);
934   Объявляет — const UPCGSettings* NodeSettings = PCGNode ? PCGNode->GetSettings() : nullptr;
935   Объявляет — TSubclassOf<UPCGSettings> NodeSettingsClass(NodeSettings ? NodeSettings->GetClass() : nullptr);
937   Если (bShowPinResults || (NodeSettingsClass && Algo::Contains(PCGEditorGraphFindResult::ExceptionNodesToShowPins, NodeSettingsClass)))
939     Перебор — for (UEdGraphPin* Pin : Node->Pins)
941       Если (Pin && Pin->PinFriendlyName.CompareTo(FText::FromString(TEXT(" "))) != 0)
943         Объявляет — const FText PinName = Pin->GetSchema()->GetPinDisplayName(Pin);
944         Объявляет — FString PinSearchString = Pin->PinName.ToString() + Pin->PinFriendlyName.ToString() + Pin->DefaultValue + Pin->PinType.PinCategory.ToString() + Pin->PinType.PinSubCategory.ToString() + (Pin->PinType.PinSubCategoryObject.IsValid() ? Pin->PinType.PinSubCategoryObject.Get()->GetFullName() : TEXT(""));
945         Записывает в PinSearchString значение PinSearchString.Replace(TEXT(" "), TEXT(""))
946         Если (StringMatchesSearchTokens(InTokens, PinSearchString))
948           Объявляет — FPCGEditorGraphFindResultPtr PinResult(MakeShared<FPCGEditorGraphFindResult>(PinName.ToString(), GetOrCreateNodeResult(), Pin));
949           Записывает в PinResult->ParentGraph значение PCGEditorGraph
950           Записывает в PinResult->bIsMatch значение true
951           Вызывает NodeResult->Children.Add(PinResult)
```

<a id="sym-586260"></a>

## SPCGEditorGraphFind::MatchTokensInternal::__anon5508dd770a02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 917 · function

```
FPCGEditorGraphFindResultPtr & SPCGEditorGraphFind::MatchTokensInternal::__anon5508dd770a02()
```

Лямбда AST · строки 917–926

```
916 Захват лямбды — [&NodeResult, &NodeString, Node, PCGEditorGraph, &GetParentFunc]
918 Если (!NodeResult.IsValid())
920   Записывает в NodeResult значение MakeShared<FPCGEditorGraphFindResult>(NodeString, GetParentFunc(), Node)
921   Записывает в NodeResult->ParentGraph значение PCGEditorGraph
922   Вызывает GetParentFunc()->Children.Add(NodeResult)
925 Возвращает NodeResult
```

<a id="sym-586261"></a>

## SPCGEditorGraphFind::StringMatchesSearchTokens

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.cpp, строка 959 · function

```
bool SPCGEditorGraphFind::StringMatchesSearchTokens(const TArray<FString> & InTokens,const FString & InComparisonString)
```

AST · строки 959–973

```
961 Объявляет — bool bFoundAllTokens = true;
964 Перебор — for (const FString& Token : InTokens)
966   Если (!InComparisonString.Contains(Token))
968     Записывает в bFoundAllTokens значение false
969     Выходит из ближайшего цикла или switch — break;
972 Возвращает bFoundAllTokens
```

<a id="sym-586262"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 24 · prototype

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue)
```

[Разбор связанной реализации](symbols-0587.md#sym-586214)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-586263"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 27 · prototype

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FText & InValue)
```

[Разбор связанной реализации](symbols-0587.md#sym-586215)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-586264"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 30 · prototype

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue,const TSharedPtr<FPCGEditorGraphFindResult> & InParent,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586216)

Комментарий исходника

```
Create a listing for a node result
```

<a id="sym-586265"></a>

## FPCGEditorGraphFindResult::FPCGEditorGraphFindResult

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 33 · prototype

```
FPCGEditorGraphFindResult::FPCGEditorGraphFindResult(const FString & InValue,const TSharedPtr<FPCGEditorGraphFindResult> & InParent,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0587.md#sym-586217)

Комментарий исходника

```
Create a listing for a pin result
```

<a id="sym-586266"></a>

## FPCGEditorGraphFindResult::OnClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 36 · prototype

```
FReply FPCGEditorGraphFindResult::OnClick(TWeakPtr<FPCGEditor> InPCGEditorPtr)
```

[Разбор связанной реализации](symbols-0587.md#sym-586218)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-586267"></a>

## FPCGEditorGraphFindResult::OnDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 39 · prototype

```
FReply FPCGEditorGraphFindResult::OnDoubleClick(TWeakPtr<FPCGEditor> InPCGEditorPtr)
```

[Разбор связанной реализации](symbols-0587.md#sym-586219)

Комментарий исходника

```
Called when user double-clicks on the search item
```

<a id="sym-586268"></a>

## FPCGEditorGraphFindResult::GetToolTip

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 42 · prototype

```
FText FPCGEditorGraphFindResult::GetToolTip() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586220)

Комментарий исходника

```
Get ToolTip for this search result
```

<a id="sym-586269"></a>

## FPCGEditorGraphFindResult::GetCategory

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 45 · prototype

```
FText FPCGEditorGraphFindResult::GetCategory() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586221)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-586270"></a>

## FPCGEditorGraphFindResult::GetComment

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 48 · prototype

```
FText FPCGEditorGraphFindResult::GetComment() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586222)

Комментарий исходника

```
Get Comment for this search result
```

<a id="sym-586271"></a>

## FPCGEditorGraphFindResult::CreateIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 51 · prototype

```
TSharedRef<SWidget> FPCGEditorGraphFindResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586223)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-586272"></a>

## SPCGEditorGraphFind::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 88 · function

```
SPCGEditorGraphFind::SLATE_BEGIN_ARGS(SPCGEditorGraphFind)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-586273"></a>

## SPCGEditorGraphFind::~SPCGEditorGraphFind

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 91 · prototype

```
SLATE_END_ARGS () SPCGEditorGraphFind::~SPCGEditorGraphFind()
```

Реализация для этой записи пока не установлена.

<a id="sym-586274"></a>

## SPCGEditorGraphFind::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 92 · prototype

```
void SPCGEditorGraphFind::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0587.md#sym-586225)

<a id="sym-586275"></a>

## SPCGEditorGraphFind::FocusForUse

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 95 · prototype

```
void SPCGEditorGraphFind::FocusForUse()
```

[Разбор связанной реализации](symbols-0587.md#sym-586226)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-586276"></a>

## SPCGEditorGraphFind::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 102 · prototype

```
void SPCGEditorGraphFind::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0587.md#sym-586227)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-586277"></a>

## SPCGEditorGraphFind::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 105 · prototype

```
void SPCGEditorGraphFind::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0587.md#sym-586228)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-586278"></a>

## SPCGEditorGraphFind::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 108 · prototype

```
void SPCGEditorGraphFind::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0587.md#sym-586229)

Комментарий исходника

```
Called when the debug object selected changes, which should trigger a new search
```

<a id="sym-586279"></a>

## SPCGEditorGraphFind::OnGetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 111 · prototype

```
void SPCGEditorGraphFind::OnGetChildren(FPCGEditorGraphFindResultPtr InItem,TArray<FPCGEditorGraphFindResultPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0587.md#sym-586230)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-586280"></a>

## SPCGEditorGraphFind::OnTreeSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 114 · prototype

```
void SPCGEditorGraphFind::OnTreeSelectionChanged(FPCGEditorGraphFindResultPtr Item,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0587.md#sym-586231)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-586281"></a>

## SPCGEditorGraphFind::OnTreeDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 117 · prototype

```
void SPCGEditorGraphFind::OnTreeDoubleClick(FPCGEditorGraphFindResultPtr InItem)
```

[Разбор связанной реализации](symbols-0587.md#sym-586232)

Комментарий исходника

```
Called when an element is double-clicked
```

<a id="sym-586282"></a>

## SPCGEditorGraphFind::OnTreeViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 120 · prototype

```
FReply SPCGEditorGraphFind::OnTreeViewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586233)

Комментарий исходника

```
Called when keys are entered when in the tree selection
```

<a id="sym-586283"></a>

## SPCGEditorGraphFind::OnFindFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 123 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphFind::OnFindFilterMenu()
```

[Разбор связанной реализации](symbols-0587.md#sym-586236)

Комментарий исходника

```
Called when the user clicks on the filter icon
```

<a id="sym-586284"></a>

## SPCGEditorGraphFind::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 126 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphFind::OnGenerateRow(FPCGEditorGraphFindResultPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0587.md#sym-586239)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-586285"></a>

## SPCGEditorGraphFind::InitiateSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 129 · prototype

```
void SPCGEditorGraphFind::InitiateSearch()
```

[Разбор связанной реализации](symbols-0587.md#sym-586240)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-586286"></a>

## SPCGEditorGraphFind::MatchTokens

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 132 · prototype

```
void SPCGEditorGraphFind::MatchTokens(const TArray<FString> & InTokens)
```

[Разбор связанной реализации](symbols-0587.md#sym-586252)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-586287"></a>

## SPCGEditorGraphFind::MatchTokensInternal

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 135 · prototype

```
void SPCGEditorGraphFind::MatchTokensInternal(const TArray<FString> & InTokens,UPCGEditorGraph * PCGEditorGraph,TFunctionRef<FPCGEditorGraphFindResultPtr ()> GetParentFunc) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586259)

Комментарий исходника

```
Recursive internal implementation of the MatchTokens
```

<a id="sym-586288"></a>

## SPCGEditorGraphFind::StringMatchesSearchTokens

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 138 · prototype

```
bool SPCGEditorGraphFind::StringMatchesSearchTokens(const TArray<FString> & InTokens,const FString & InComparisonString)
```

[Разбор связанной реализации](symbols-0587.md#sym-586261)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-586289"></a>

## SPCGEditorGraphFind::SetFindMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 141 · prototype

```
void SPCGEditorGraphFind::SetFindMode(EPCGGraphFindMode InFindMode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586234)

Комментарий исходника

```
Called when the find mode is changed
```

<a id="sym-586290"></a>

## SPCGEditorGraphFind::IsCurrentFindMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphFind.h, строка 144 · prototype

```
bool SPCGEditorGraphFind::IsCurrentFindMode(EPCGGraphFindMode InFindMode) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586235)

Комментарий исходника

```
Returns true if the current find mode is the same as the one provided
```

<a id="sym-586291"></a>

## SPCGLogListViewItemRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 35 · function

```
void SPCGLogListViewItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const PCGLogListViewItemPtr & Item)
```

AST · строки 35–43

```
37 Записывает в InternalItem значение Item
39 Вызывает SMultiColumnTableRow<PCGLogListViewItemPtr>::Construct( SMultiColumnTableRow::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView)
```

<a id="sym-586292"></a>

## SPCGLogListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 45 · function

```
TSharedRef<SWidget> SPCGLogListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 45–88

```
47 Объявляет — FText ColumnData = LOCTEXT("ColumnError", "Unrecognized Column");
49 Если (InternalItem.IsValid())
51   Если (ColumnId == PCGEditorGraphLogView::NAME_Order)
53     Записывает в ColumnData значение FText::AsNumber(InternalItem->Order)
55   Иначе
55     Если (ColumnId == PCGEditorGraphLogView::NAME_Node)
57       Возвращает SNew(STextBlock) .ColorAndOpacity(InternalItem->EditorNode->GetNodeTitleColor()) .Text(FText::FromName(InternalItem->NodeName))
61     Иначе
61       Если (ColumnId == PCGEditorGraphLogView::NAME_Namespace)
63         Записывает в ColumnData значение FText::FromName(InternalItem->Namespace)
65       Иначе
65         Если (ColumnId == PCGEditorGraphLogView::NAME_Message)
67           Объявляет — EStyleColor Color = EStyleColor::Foreground;
69           Выбор ветви — switch (InternalItem->Verbosity)
71             Ветка ELogVerbosity::Error
72               Записывает в Color значение EStyleColor::Error
73               Выходит из ближайшего цикла или switch — break;
75             Ветка ELogVerbosity::Warning
76               Записывает в Color значение EStyleColor::Warning
77               Выходит из ближайшего цикла или switch — break;
80           Возвращает SNew(STextBlock) .ColorAndOpacity(Color) .Text(FText::FromString(InternalItem->Message))
86 Возвращает SNew(STextBlock) .Text(ColumnData)
```

<a id="sym-586293"></a>

## SPCGEditorGraphLogView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 90 · function

```
void SPCGEditorGraphLogView::OnItemDoubleClicked(PCGLogListViewItemPtr Item)
```

AST · строки 90–104

```
92 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
93 Если (!PCGEditor.IsValid())
95   Завершает вызов без значения
98 Если (!Item.IsValid() || !Item->EditorNode)
100   Завершает вызов без значения
103 Вызывает PCGEditor->JumpToNode(Item->EditorNode)
```

<a id="sym-586294"></a>

## SPCGEditorGraphLogView::~SPCGEditorGraphLogView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 106 · function

```
SPCGEditorGraphLogView::~SPCGEditorGraphLogView()
```

AST · строки 106–112

```
108 Если (PCGEditorPtr.IsValid())
110   Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().OnInspectedStackChangedDelegate.RemoveAll(this)
```

<a id="sym-586295"></a>

## SPCGEditorGraphLogView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 114 · function

```
void SPCGEditorGraphLogView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 114–192

```
116 Записывает в PCGEditorPtr значение InPCGEditor
118 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
119 Если (PCGEditor)
121   Записывает в PCGEditorGraph значение PCGEditor->GetMainEditorGraph()
122   Вызывает PCGEditor->GetInspectionDataManager().OnInspectedStackChangedDelegate.AddSP(this, &SPCGEditorGraphLogView::OnDebugStackChanged)
125 Записывает в ListViewHeader значение CreateHeaderRowWidget()
127 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
131 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
135 Вызывает SAssignNew(ListView, SListView<PCGLogListViewItemPtr>) .ListItemsSource(&ListViewItems) .HeaderRow(ListViewHeader) .OnGenerateRow(this, &SPCGEditorGraphLogView::OnGenerateRow) .OnMouseButtonDoubleClick(this, &SPCGEditorGraphLogView::OnItemDoubleClicked) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always)
144 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearButton", "Clear")) .OnClicked(this, &SPCGEditorGraphLogView::Clear) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() [ ListView->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ HorizontalScrollBar ] ] ]
191 Вызывает Refresh()
```

<a id="sym-586296"></a>

## SPCGEditorGraphLogView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 194 · function

```
void SPCGEditorGraphLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 194–203

```
196 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
198 Если (bNeedsRefresh)
200   Записывает в bNeedsRefresh значение false
201   Вызывает Refresh()
```

<a id="sym-586297"></a>

## SPCGEditorGraphLogView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 205 · function

```
TSharedRef<SHeaderRow> SPCGEditorGraphLogView::CreateHeaderRowWidget()
```

AST · строки 205–238

```
207 Возвращает SNew(SHeaderRow) .ResizeMode(ESplitterResizeMode::FixedPosition) .CanSelectGeneratedColumn(true) + SHeaderRow::Column(PCGEditorGraphLogView::NAME_Order) .ManualWidth(64) .DefaultLabel(PCGEditorGraphLogView::TEXT_OrderLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .SortMode(this, &SPCGEditorGraphLogView::GetColumnSortMode, PCGEditorGraphLogView::NAME_Order) .OnSort(this, &SPCGEditorGraphLogView::OnSortColumnHeader) + SHeaderRow::Column(PCGEditorGraphLogView::NAME_Namespace) .ManualWidth(180) .DefaultLabel(PCGEditorGraphLogView::TEXT_NamespaceLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Left) .SortMode(this, &SPCGEditorGraphLogView::GetColumnSortMode, PCGEditorGraphLogView::NAME_Namespace) .OnSort(this, &SPCGEditorGraphLogView::OnSortColumnHeader) + SHeaderRow::Column(PCGEditorGraphLogView::NAME_Node) .ManualWidth(180) .DefaultLabel(PCGEditorGraphLogView::TEXT_NodeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Left) .SortMode(this, &SPCGEditorGraphLogView::GetColumnSortMode, PCGEditorGraphLogView::NAME_Node) .OnSort(this, &SPCGEditorGraphLogView::OnSortColumnHeader) + SHeaderRow::Column(PCGEditorGraphLogView::NAME_Message) .FillWidth(1.0) .DefaultLabel(PCGEditorGraphLogView::TEXT_MessageLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Left) .SortMode(this, &SPCGEditorGraphLogView::GetColumnSortMode, PCGEditorGraphLogView::NAME_Message) .OnSort(this, &SPCGEditorGraphLogView::OnSortColumnHeader)
```

<a id="sym-586298"></a>

## SPCGEditorGraphLogView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 240 · function

```
void SPCGEditorGraphLogView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 240–254

```
242 Если (SortingColumn == ColumnId)
245   Записывает в SortMode значение EColumnSortMode::Type((SortMode + 1) % 3)
247 Иначе
249   Записывает в SortingColumn значение ColumnId
250   Записывает в SortMode значение NewSortMode
253 Вызывает Refresh()
```

<a id="sym-586299"></a>

## SPCGEditorGraphLogView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 256 · function

```
EColumnSortMode::Type SPCGEditorGraphLogView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 256–264

```
258 Если (SortingColumn != ColumnId)
260   Возвращает EColumnSortMode::None
263 Возвращает SortMode
```

<a id="sym-586300"></a>

## SPCGEditorGraphLogView::Clear

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 266 · function

```
FReply SPCGEditorGraphLogView::Clear()
```

AST · строки 266–286

```
268 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
269 Если (!PCGEditor.IsValid())
271   Возвращает FReply::Handled()
274 Если (!PCGEditorGraph)
276   Возвращает FReply::Handled()
279 Если (IPCGGraphExecutionSource* ExecutionSource = GetExecutionSource())
281   Вызывает ExecutionSource->GetExecutionState().GetExtraCapture().ResetCapturedMessages()
282   Вызывает Refresh()
285 Возвращает FReply::Handled()
```

<a id="sym-586301"></a>

## SPCGEditorGraphLogView::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 288 · function

```
FReply SPCGEditorGraphLogView::Refresh()
```

AST · строки 288–352

```
290 Вызывает ListViewItems.Empty()
291 Вызывает ListView->RequestListRefresh()
293 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
294 Если (!PCGEditor.IsValid())
296   Возвращает FReply::Handled()
299 Если (!PCGEditorGraph)
301   Возвращает FReply::Handled()
304 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = GetExecutionSource();
306 Если (!ExecutionSource)
308   Возвращает FReply::Handled()
311 Объявляет — TArray<UPCGEditorGraphNode*> EditorNodes;
312 Вызывает PCGEditorGraph->GetNodesOfClass<UPCGEditorGraphNode>(EditorNodes)
314 Перебор — for (const UPCGEditorGraphNode* PCGEditorNode : EditorNodes)
316   Объявляет — const UPCGNode* PCGNode = PCGEditorNode ? PCGEditorNode->GetPCGNode() : nullptr;
317   Если (PCGNode)
319     Вызывает CreateAndAddItem(PCGEditorNode, PCGNode, *PCGNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString())
323 Если (SortingColumn != NAME_None && SortMode != EColumnSortMode::None)
325   Вызывает Algo::Sort(ListViewItems, [this](const PCGLogListViewItemPtr& A, const PCGLogListViewItemPtr& B) { bool isLess = false; if (SortingColumn == PCGEditorGraphLogView::NAME_Order) { isLess = A->Order < B->Order; } else if (SortingColumn == PCGEditorGraphLogView::NAME_Namespace) { isLess = A->Namespace.LexicalLess(B->Namespace); } else if (SortingColumn == PCGEditorGraphLogView::NAME_Node) { isLess = A->NodeName.LexicalLess(B->NodeName); } else if (SortingColumn == PCGEditorGraphLogView::NAME_Message) { isLess = A->Message < B->Message; } return SortMode == EColumnSortMode::Ascending ? isLess : !isLess; })
349 Вызывает ListView->SetItemsSource(&ListViewItems)
351 Возвращает FReply::Handled()
```

<a id="sym-586302"></a>

## SPCGEditorGraphLogView::Refresh::__anonf19669530102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 326 · function

```
SPCGEditorGraphLogView::Refresh::__anonf19669530102(const PCGLogListViewItemPtr& A, const PCGLogListViewItemPtr& B)
```

Лямбда AST · строки 326–346

```
325 Захват лямбды — [this]
327 Объявляет — bool isLess = false;
328 Если (SortingColumn == PCGEditorGraphLogView::NAME_Order)
330   Записывает в isLess значение A->Order < B->Order
332 Иначе
332   Если (SortingColumn == PCGEditorGraphLogView::NAME_Namespace)
334     Записывает в isLess значение A->Namespace.LexicalLess(B->Namespace)
336   Иначе
336     Если (SortingColumn == PCGEditorGraphLogView::NAME_Node)
338       Записывает в isLess значение A->NodeName.LexicalLess(B->NodeName)
340     Иначе
340       Если (SortingColumn == PCGEditorGraphLogView::NAME_Message)
342         Записывает в isLess значение A->Message < B->Message
345 Возвращает SortMode == EColumnSortMode::Ascending ? isLess : !isLess
```

<a id="sym-586303"></a>

## SPCGEditorGraphLogView::CreateAndAddItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 354 · function

```
void SPCGEditorGraphLogView::CreateAndAddItem(const UPCGEditorGraphNode * InPCGEditorNode,const UPCGNode * InPCGNode,const FName & InName)
```

AST · строки 354–407

```
356 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
358 Вызывает check(PCGEditor)
360 Объявляет — IPCGGraphExecutionSource* ExecutionSource = GetExecutionSource();
362 Если (!ExecutionSource || !InPCGEditorNode || !InPCGNode)
364   Завершает вызов без значения
367 Объявляет — const TArray<PCGUtils::FCapturedMessage>* CapturedMessagesPtr = ExecutionSource->GetExecutionState().GetExtraCapture().GetCapturedMessages().Find(InPCGNode);
368 Если (!CapturedMessagesPtr)
370   Завершает вызов без значения
373 Перебор — for (const PCGUtils::FCapturedMessage& Message : *CapturedMessagesPtr)
375   Объявляет — PCGLogListViewItemPtr ListViewItem = MakeShared<FPCGLogListViewItem>();
376   Записывает в ListViewItem->EditorNode значение InPCGEditorNode
377   Записывает в ListViewItem->PCGNode значение InPCGNode
378   Записывает в ListViewItem->NodeName значение InName
379   Записывает в ListViewItem->Order значение Message.Index
380   Записывает в ListViewItem->Namespace значение Message.Namespace
381   Записывает в ListViewItem->Message значение Message.Message
382   Записывает в ListViewItem->Verbosity значение Message.Verbosity
384   Вызывает ListViewItems.Add(ListViewItem)
388 Объявляет — const UPCGSettings* Settings = InPCGNode->GetSettings();
389 Если (Settings && Settings->IsA<UPCGBaseSubgraphSettings>())
391   Если (const UPCGGraph* Graph = CastChecked<const UPCGBaseSubgraphSettings>(Settings)->GetSubgraph())
393     Объявляет — const FString Prefix = InName.ToString() + "/";
394     Перебор — for (const UPCGNode* ChildNode : Graph->GetNodes())
396       Если (!ChildNode)
398         Переходит к следующей итерации — continue;
401       Объявляет — const FText ChildTitle = ChildNode->GetNodeTitle(EPCGNodeTitleType::ListView);
403       Вызывает CreateAndAddItem(InPCGEditorNode, ChildNode, FName(Prefix + ChildTitle.ToString()))
```

<a id="sym-586304"></a>

## SPCGEditorGraphLogView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 409 · function

```
IPCGGraphExecutionSource * SPCGEditorGraphLogView::GetExecutionSource() const
```

AST · строки 409–412

```
411 Возвращает PCGEditorPtr.IsValid() ? PCGEditorPtr.Pin()->GetPCGSourceBeingInspected() : nullptr
```

<a id="sym-586305"></a>

## SPCGEditorGraphLogView::OnDebugStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 414 · function

```
void SPCGEditorGraphLogView::OnDebugStackChanged(const FPCGStack & InPCGStack)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает RequestRefresh()
```

<a id="sym-586306"></a>

## SPCGEditorGraphLogView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.cpp, строка 419 · function

```
TSharedRef<ITableRow> SPCGEditorGraphLogView::OnGenerateRow(PCGLogListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

Возвращает результат SNew с аргументами SPCGLogListViewItemRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает SNew(SPCGLogListViewItemRow, OwnerTable, Item)
```

<a id="sym-586307"></a>

## SPCGLogListViewItemRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 42 · function

```
SPCGLogListViewItemRow::SLATE_BEGIN_ARGS(SPCGLogListViewItemRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-586308"></a>

## SPCGLogListViewItemRow::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 43 · prototype

```
SPCGLogListViewItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586309"></a>

## SPCGLogListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 47 · prototype

```
TSharedRef<SWidget> SPCGLogListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0587.md#sym-586292)

<a id="sym-586310"></a>

## SPCGEditorGraphLogView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 56 · function

```
SPCGEditorGraphLogView::SLATE_BEGIN_ARGS(SPCGEditorGraphLogView)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-586311"></a>

## SPCGEditorGraphLogView::~SPCGEditorGraphLogView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 59 · prototype

```
SLATE_END_ARGS () SPCGEditorGraphLogView::~SPCGEditorGraphLogView()
```

Реализация для этой записи пока не установлена.

<a id="sym-586312"></a>

## SPCGEditorGraphLogView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 61 · prototype

```
void SPCGEditorGraphLogView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0587.md#sym-586295)

<a id="sym-586313"></a>

## SPCGEditorGraphLogView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 62 · prototype

```
void SPCGEditorGraphLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0587.md#sym-586296)

<a id="sym-586314"></a>

## SPCGEditorGraphLogView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 63 · function

```
void SPCGEditorGraphLogView::RequestRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в bNeedsRefresh значение true
```

<a id="sym-586315"></a>

## SPCGEditorGraphLogView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 66 · prototype

```
TSharedRef<SHeaderRow> SPCGEditorGraphLogView::CreateHeaderRowWidget()
```

[Разбор связанной реализации](symbols-0587.md#sym-586297)

<a id="sym-586316"></a>

## SPCGEditorGraphLogView::CreateAndAddItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 67 · prototype

```
void SPCGEditorGraphLogView::CreateAndAddItem(const UPCGEditorGraphNode * InPCGEditorNode,const UPCGNode * InPCGNode,const FName & InName)
```

[Разбор связанной реализации](symbols-0587.md#sym-586303)

<a id="sym-586317"></a>

## SPCGEditorGraphLogView::OnDebugStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 69 · prototype

```
void SPCGEditorGraphLogView::OnDebugStackChanged(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0587.md#sym-586305)

<a id="sym-586318"></a>

## SPCGEditorGraphLogView::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 72 · prototype

```
FReply SPCGEditorGraphLogView::Refresh()
```

[Разбор связанной реализации](symbols-0587.md#sym-586301)

Комментарий исходника

```
Callbacks
```

<a id="sym-586319"></a>

## SPCGEditorGraphLogView::Clear

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 73 · prototype

```
FReply SPCGEditorGraphLogView::Clear()
```

[Разбор связанной реализации](symbols-0587.md#sym-586300)

<a id="sym-586320"></a>

## SPCGEditorGraphLogView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 74 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphLogView::OnGenerateRow(PCGLogListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586306)

<a id="sym-586321"></a>

## SPCGEditorGraphLogView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 75 · prototype

```
void SPCGEditorGraphLogView::OnItemDoubleClicked(PCGLogListViewItemPtr Item)
```

[Разбор связанной реализации](symbols-0587.md#sym-586293)

<a id="sym-586322"></a>

## SPCGEditorGraphLogView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 76 · prototype

```
void SPCGEditorGraphLogView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586298)

<a id="sym-586323"></a>

## SPCGEditorGraphLogView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 77 · prototype

```
EColumnSortMode::Type SPCGEditorGraphLogView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586299)

<a id="sym-586324"></a>

## SPCGEditorGraphLogView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphLogView.h, строка 86 · prototype

```
IPCGGraphExecutionSource * SPCGEditorGraphLogView::GetExecutionSource() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586304)

Комментарий исходника

```
Cached PCG Execution source being viewed
```

<a id="sym-586325"></a>

## SPCGEditorGraphNodePaletteItem::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 21 · function

```
void SPCGEditorGraphNodePaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 21–33

```
23 Вызывает check(InCreateData->Action.IsValid())
25 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
26 Записывает в ActionPtr значение InCreateData->Action
28 Операция — this->ChildSlot [ SNew(SPCGGraphActionWidget, InCreateData) .NameWidget(CreateTextSlotWidget(InCreateData, InCreateData->bIsReadOnly).ToSharedPtr()) ]
```

<a id="sym-586326"></a>

## SPCGEditorGraphNodePaletteItem::GetItemTooltip

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 35 · function

```
FText SPCGEditorGraphNodePaletteItem::GetItemTooltip() const
```

AST · строки 35–38

```
37 Возвращает ActionPtr.Pin()->GetTooltipDescription()
```

<a id="sym-586327"></a>

## SPCGEditorGraphNodePalette::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 40 · function

```
void SPCGEditorGraphNodePalette::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 40–86

```
42 Объявляет — const UEnum* PCGElementTypeEnum = StaticEnum<EPCGElementType>();
43 Записывает в PCGEditor значение InPCGEditor
45 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("TypeTextBlock", "Type:")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SEnumComboBox, PCGElementTypeEnum) .ContentPadding(FMargin(4, 0)) .OnEnumSelectionChanged(this, &SPCGEditorGraphNodePalette::OnTypeSelectionChanged) .CurrentValue(this, &SPCGEditorGraphNodePalette::GetTypeValue) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionDragged(this, &SPCGEditorGraphNodePalette::OnActionDragged) .OnCreateWidgetForAction(this, &SPCGEditorGraphNodePalette::OnCreateWidgetForAction) .OnCollectAllActions(this, &SPCGEditorGraphNodePalette::CollectAllActions) .AutoExpandActionMenu(true) ] ]
81 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
82 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SPCGEditorGraphNodePalette::OnAssetChanged)
83 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SPCGEditorGraphNodePalette::OnAssetChanged)
84 Вызывает AssetRegistryModule.Get().OnAssetUpdated().AddSP(this, &SPCGEditorGraphNodePalette::OnAssetChanged)
85 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SPCGEditorGraphNodePalette::OnAssetRenamed)
```

<a id="sym-586328"></a>

## SPCGEditorGraphNodePalette::~SPCGEditorGraphNodePalette

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 88 · function

```
SPCGEditorGraphNodePalette::~SPCGEditorGraphNodePalette()
```

AST · строки 88–101

```
90 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
92   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
93   Если (AssetRegistry)
95     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
96     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
97     Вызывает AssetRegistry->OnAssetUpdated().RemoveAll(this)
98     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
```

<a id="sym-586329"></a>

## SPCGEditorGraphNodePalette::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 103 · function

```
void SPCGEditorGraphNodePalette::RequestRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в bNeedsRefresh значение true
```

<a id="sym-586330"></a>

## SPCGEditorGraphNodePalette::OnCreateWidgetForAction

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 108 · function

```
TSharedRef<SWidget> SPCGEditorGraphNodePalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SPCGEditorGraphNodePaletteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает SNew(SPCGEditorGraphNodePaletteItem, InCreateData)
```

<a id="sym-586331"></a>

## SPCGEditorGraphNodePalette::OnActionDragged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 113 · function

```
FReply SPCGEditorGraphNodePalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 113–126

```
115 Если (InActions.Num() > 0 && InActions[0].IsValid())
117   Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction = InActions[0];
118   Если (InAction->GetTypeId() == FPCGEditorGraphSchemaAction_NewSettingsElement::StaticGetTypeId())
120     Объявляет — FPCGEditorGraphSchemaAction_NewSettingsElement* SettingsAction = static_cast<FPCGEditorGraphSchemaAction_NewSettingsElement*>(InAction.Get());
121     Возвращает FReply::Handled().BeginDragDrop(FPCGSettingsDragDropAction::New(InAction, SettingsAction->SettingsObjectPath))
125 Возвращает SGraphPalette::OnActionDragged(InActions, MouseEvent)
```

<a id="sym-586332"></a>

## SPCGEditorGraphNodePalette::CollectAllActions

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 128 · function

```
void SPCGEditorGraphNodePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 128–139

```
130 Объявляет — const UPCGEditorGraphSchema* PCGSchema = GetDefault<UPCGEditorGraphSchema>();
132 Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
133 Объявляет — FPCGEditor* Editor = PCGEditor.Pin().Get();
134 Вызывает check(Editor)
135 Объявляет — FPCGActionsFilter ActionFilter(Editor->GetMainEditorGraph(), ElementType & PCGSchema->GetElementTypeFiltering(), PCGSchema->GetGraphEditorCustomization(Editor->GetMainEditorGraph()));
137 Вызывает PCGSchema->GetPaletteActions(ActionMenuBuilder, ActionFilter)
138 Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-586333"></a>

## SPCGEditorGraphNodePalette::OnAssetChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 141 · function

```
void SPCGEditorGraphNodePalette::OnAssetChanged(const FAssetData & InAssetData)
```

AST · строки 141–149

```
143 Если (InAssetData.IsInstanceOf<UPCGGraphInterface>() || InAssetData.IsInstanceOf<UPCGSettings>() || PCGEditorUtils::IsAssetPCGBlueprint(InAssetData))
147   Записывает в bNeedsRefresh значение true
```

<a id="sym-586334"></a>

## SPCGEditorGraphNodePalette::OnAssetRenamed

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 151 · function

```
void SPCGEditorGraphNodePalette::OnAssetRenamed(const FAssetData & InAssetData,const FString &)
```

Передаёт управление OnAssetChanged с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает OnAssetChanged(InAssetData)
```

<a id="sym-586335"></a>

## SPCGEditorGraphNodePalette::OnTypeSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 156 · function

```
void SPCGEditorGraphNodePalette::OnTypeSelectionChanged(int32 InValue,ESelectInfo::Type)
```

AST · строки 156–160

```
158 Записывает в ElementType значение static_cast<EPCGElementType>(InValue)
159 Записывает в bNeedsRefresh значение true
```

<a id="sym-586336"></a>

## SPCGEditorGraphNodePalette::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 162 · function

```
void SPCGEditorGraphNodePalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 162–172

```
164 Вызывает SGraphPalette::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
166 Если (bNeedsRefresh)
168   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphNodePalette::RefreshActionsList)
169   Вызывает RefreshActionsList(true)
170   Записывает в bNeedsRefresh значение false
```

<a id="sym-586337"></a>

## SPCGEditorGraphNodePalette::GetTypeValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.cpp, строка 174 · function

```
int32 SPCGEditorGraphNodePalette::GetTypeValue() const
```

AST · строки 174–177

```
176 Возвращает static_cast<int32>(ElementType)
```

<a id="sym-586338"></a>

## SPCGEditorGraphNodePaletteItem::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 14 · function

```
SPCGEditorGraphNodePaletteItem::SLATE_BEGIN_ARGS(SPCGEditorGraphNodePaletteItem)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-586339"></a>

## SPCGEditorGraphNodePaletteItem::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 15 · prototype

```
SPCGEditorGraphNodePaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586340"></a>

## SPCGEditorGraphNodePaletteItem::GetItemTooltip

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 21 · prototype

```
FText SPCGEditorGraphNodePaletteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586326)

Комментарий исходника

```
~ Begin SGraphPaletteItem Interface
```

<a id="sym-586341"></a>

## SPCGEditorGraphNodePalette::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 29 · function

```
SPCGEditorGraphNodePalette::SLATE_BEGIN_ARGS(SPCGEditorGraphNodePalette)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-586342"></a>

## SPCGEditorGraphNodePalette::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 30 · prototype

```
SPCGEditorGraphNodePalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586343"></a>

## SPCGEditorGraphNodePalette::~SPCGEditorGraphNodePalette

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 33 · prototype

```
SPCGEditorGraphNodePalette::~SPCGEditorGraphNodePalette()
```

[Разбор связанной реализации](symbols-0587.md#sym-586328)

<a id="sym-586344"></a>

## SPCGEditorGraphNodePalette::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 35 · prototype

```
void SPCGEditorGraphNodePalette::RequestRefresh()
```

[Разбор связанной реализации](symbols-0587.md#sym-586329)

<a id="sym-586345"></a>

## SPCGEditorGraphNodePalette::OnCreateWidgetForAction

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 39 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNodePalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0587.md#sym-586330)

Комментарий исходника

```
~ Begin SGraphPalette Interface
```

<a id="sym-586346"></a>

## SPCGEditorGraphNodePalette::OnActionDragged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 40 · prototype

```
FReply SPCGEditorGraphNodePalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0587.md#sym-586331)

<a id="sym-586347"></a>

## SPCGEditorGraphNodePalette::CollectAllActions

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 41 · prototype

```
void SPCGEditorGraphNodePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0587.md#sym-586332)

<a id="sym-586348"></a>

## SPCGEditorGraphNodePalette::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 45 · prototype

```
void SPCGEditorGraphNodePalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0587.md#sym-586336)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-586349"></a>

## SPCGEditorGraphNodePalette::OnAssetChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 49 · prototype

```
void SPCGEditorGraphNodePalette::OnAssetChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0587.md#sym-586333)

<a id="sym-586350"></a>

## SPCGEditorGraphNodePalette::OnAssetRenamed

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 50 · prototype

```
void SPCGEditorGraphNodePalette::OnAssetRenamed(const FAssetData & InAssetData,const FString & InNewAssetName)
```

[Разбор связанной реализации](symbols-0587.md#sym-586334)

<a id="sym-586351"></a>

## SPCGEditorGraphNodePalette::OnTypeSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 51 · prototype

```
void SPCGEditorGraphNodePalette::OnTypeSelectionChanged(int32,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0587.md#sym-586335)

<a id="sym-586352"></a>

## SPCGEditorGraphNodePalette::GetTypeValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphNodePalette.h, строка 53 · prototype

```
int32 SPCGEditorGraphNodePalette::GetTypeValue() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586337)

<a id="sym-586353"></a>

## SPCGEditorGraphUserParametersView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.cpp, строка 14 · function

```
void SPCGEditorGraphUserParametersView::Construct(const FArguments & InArgs,const TSharedPtr<FPCGEditor> & InPCGEditor)
```

AST · строки 14–102

```
16 Если (!InPCGEditor.IsValid())
18   Завершает вызов без значения
21 Объявляет — UPCGGraph* PCGGraph = InPCGEditor.IsValid() ? InPCGEditor->GetFocusedGraph() : nullptr;
23 Если (!PCGGraph)
25   Завершает вызов без значения
28 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
30 Объявляет — FDetailsViewArgs DetailsViewArgs;
32 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
33 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
34 Записывает в DetailsViewArgs.bAllowSearch значение true
35 Записывает в DetailsViewArgs.bShowScrollBar значение true
36 Записывает в DetailsViewArgs.bShowOptions значение false
37 Записывает в DetailsViewArgs.bShowObjectLabel значение true
39 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
40 Записывает в DetailsViewArgs.bShowDifferingPropertiesOption значение false
41 Записывает в DetailsViewArgs.bShowHiddenPropertiesWhilePlayingOption значение false
42 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
43 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
44 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
45 Записывает в DetailsViewArgs.bShowSectionSelector значение false
46 Записывает в DetailsViewArgs.bShowLooseProperties значение false
48 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
49 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
50 Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение false
52 Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda( [](const TSharedRef<IPropertyHandle>& PropertyNode) { auto PropertyIsPropertyBag = [](const FProperty* Property) { const FStructProperty* PropertyStruct = CastField<FStructProperty>(Property); // Explicitly check against FInstancedPropertyBag, because that is what holds the Custom DetailsView. return PropertyStruct && PropertyStruct->Struct == FInstancedPropertyBag::StaticStruct(); }; if (const FProperty* Property = PropertyNode->GetProperty()) { const bool bPropertyIsPropertyBag = PropertyIsPropertyBag(Property); bool bPropertyIsInPropertyBag = false; // Traverse the parentage to see if the property is contained within the property bag. for (TSharedPtr<IPropertyHandle> ParentNode = PropertyNode->GetParentHandle(); ParentNode != nullptr; ParentNode = ParentNode->GetParentHandle()) { if (PropertyIsPropertyBag(ParentNode->GetProperty())) { bPropertyIsInPropertyBag = true; break; } } // Filter if the property isn't the property bag and the property is not inside the property bag. return !(bPropertyIsPropertyBag || bPropertyIsInPropertyBag); } return true; })
85 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
89 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UPCGGraph::StaticClass(), DetailsView->GetGenericLayoutDetailsDelegate())
91 Вызывает DetailsView->SetObject(PCGGraph)
93 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-586354"></a>

## SPCGEditorGraphUserParametersView::Construct::__anonf404fcb50102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.cpp, строка 54 · function

```
SPCGEditorGraphUserParametersView::Construct::__anonf404fcb50102(const TSharedRef<IPropertyHandle>& PropertyNode)
```

Лямбда AST · строки 54–81

```
53 Захват лямбды — []
55 Объявляет — auto PropertyIsPropertyBag = [](const FProperty* Property) { const FStructProperty* PropertyStruct = CastField<FStructProperty>(Property); // Explicitly check against FInstancedPropertyBag, because that is what holds the Custom DetailsView. return PropertyStruct && PropertyStruct->Struct == FInstancedPropertyBag::StaticStruct(); };
62 Если (const FProperty* Property = PropertyNode->GetProperty())
64   Объявляет — const bool bPropertyIsPropertyBag = PropertyIsPropertyBag(Property);
65   Объявляет — bool bPropertyIsInPropertyBag = false;
67   Цикл — for (TSharedPtr<IPropertyHandle> ParentNode = PropertyNode->GetParentHandle(); ParentNode != nullptr; ParentNode = ParentNode->GetParentHandle())
69     Если (PropertyIsPropertyBag(ParentNode->GetProperty()))
71       Записывает в bPropertyIsInPropertyBag значение true
72       Выходит из ближайшего цикла или switch — break;
77   Возвращает !(bPropertyIsPropertyBag || bPropertyIsInPropertyBag)
80 Возвращает true
```

<a id="sym-586355"></a>

## SPCGEditorGraphUserParametersView::Construct::__anonf404fcb50102::__anonf404fcb50202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.cpp, строка 56 · function

```
SPCGEditorGraphUserParametersView::Construct::__anonf404fcb50102::__anonf404fcb50202(const FProperty* Property)
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — []
57 Объявляет — const FStructProperty* PropertyStruct = CastField<FStructProperty>(Property);
59 Возвращает PropertyStruct && PropertyStruct->Struct == FInstancedPropertyBag::StaticStruct()
```

<a id="sym-586356"></a>

## SPCGEditorGraphUserParametersView::SetGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.cpp, строка 104 · function

```
void SPCGEditorGraphUserParametersView::SetGraph(UPCGGraph * InGraph)
```

AST · строки 104–110

```
106 Если (DetailsView)
108   Вызывает DetailsView->SetObject(InGraph)
```

<a id="sym-586357"></a>

## SPCGEditorGraphUserParametersView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.h, строка 18 · function

```
SPCGEditorGraphUserParametersView::SLATE_BEGIN_ARGS(SPCGEditorGraphUserParametersView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-586358"></a>

## SPCGEditorGraphUserParametersView::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.h, строка 19 · prototype

```
SPCGEditorGraphUserParametersView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586359"></a>

## SPCGEditorGraphUserParametersView::SetGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphParamsView.h, строка 22 · prototype

```
void SPCGEditorGraphUserParametersView::SetGraph(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0587.md#sym-586356)

<a id="sym-586360"></a>

## FPCGProfilingTotalData::GetTotalTimeLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 79 · function

```
FText FPCGProfilingTotalData::GetTotalTimeLabel() const
```

AST · строки 79–82

```
81 Возвращает FText::Format(LOCTEXT("GraphTotalTimeLabel", "Total Time: {0} s"), TotalTime)
```

<a id="sym-586361"></a>

## FPCGProfilingTotalData::GetTotalWallTimeLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 84 · function

```
FText FPCGProfilingTotalData::GetTotalWallTimeLabel() const
```

AST · строки 84–87

```
86 Возвращает FText::Format(LOCTEXT("GraphTotalWallTimeLabel", "Total Wall Time: {0} s"), TotalWallTime)
```

<a id="sym-586362"></a>

## FPCGProfilingTotalData::GetTotalCPUDataSizeInMBLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 89 · function

```
FText FPCGProfilingTotalData::GetTotalCPUDataSizeInMBLabel() const
```

AST · строки 89–92

```
91 Возвращает FText::Format(LOCTEXT("GraphTotalCPUDataSizeInMBLabel", "Total CPU data (MB): {0} MB"), TotalCPUDataSizeInMB)
```

<a id="sym-586363"></a>

## FPCGProfilingTotalData::GetTotalGPUDataSizeInMBLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 94 · function

```
FText FPCGProfilingTotalData::GetTotalGPUDataSizeInMBLabel() const
```

AST · строки 94–97

```
96 Возвращает FText::Format(LOCTEXT("GraphTotalGPUDataSizeInMBLabel", "Total GPU data (MB): {0} MB"), TotalGPUDataSizeInMB)
```

<a id="sym-586364"></a>

## FPCGProfilingTotalData::GetTotalNumTasksLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 99 · function

```
FText FPCGProfilingTotalData::GetTotalNumTasksLabel() const
```

AST · строки 99–102

```
101 Возвращает FText::Format(LOCTEXT("GraphTotalNumTasksLabel", "Total Num Tasks: {0}"), TotalNumTasks)
```

<a id="sym-586365"></a>

## FPCGProfilingTotalData::MakeOptionsWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 104 · function

```
TSharedRef<SWidget> FPCGProfilingTotalData::MakeOptionsWidget()
```

AST · строки 104–119

```
106 Объявляет — TSharedPtr<SComboButton> OptionsWidget = SNew(SComboButton) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .OnGetMenuContent(FOnGetContent::CreateLambda([this](){ return OnOptionsMenu();})) .ContentPadding(1) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewportToolBar.OptionsDropdown")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
118 Возвращает OptionsWidget.ToSharedRef()
```

<a id="sym-586366"></a>

## FPCGProfilingTotalData::MakeOptionsWidget::__anondb2a9e7b0102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 109 · function

```
FPCGProfilingTotalData::MakeOptionsWidget::__anondb2a9e7b0102()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this]
109 Возвращает OnOptionsMenu()
```

<a id="sym-586367"></a>

## FPCGProfilingTotalData::OnOptionsMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 121 · function

```
TSharedRef<SWidget> FPCGProfilingTotalData::OnOptionsMenu()
```

AST · строки 121–145

```
123 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
125 Объявляет — auto AddEntry = [&MenuBuilder](FText Text, bool* bValue) { MenuBuilder.AddMenuEntry( MoveTemp(Text), FText{}, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([bValue]() { *bValue = !*bValue;}), FCanExecuteAction(), FIsActionChecked::CreateLambda([bValue](){ return *bValue;})), NAME_None, EUserInterfaceActionType::ToggleButton); };
138 Вызывает AddEntry(LOCTEXT("TotalTimeOption", "Show Total Time"), &bShowTotalTime)
139 Вызывает AddEntry(LOCTEXT("TotalWallTimeOption", "Show Total Wall Time"), &bShowTotalWallTime)
140 Вызывает AddEntry(LOCTEXT("TotalCPUDataSizeOption", "Show Total CPU Data Size"), &bShowTotalCPUDataSize)
141 Вызывает AddEntry(LOCTEXT("TotalGPUDataSizeOption", "Show Total GPU Data Size"), &bShowTotalGPUDataSize)
142 Вызывает AddEntry(LOCTEXT("TotalNumTasksOption", "Show Total Num Tasks"), &bShowTotalTasks)
144 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-586368"></a>

## FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 126 · function

```
FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202(FText Text, bool* bValue)
```

Лямбда AST · строки 126–136

```
125 Захват лямбды — [&MenuBuilder]
127 Вызывает MenuBuilder.AddMenuEntry( MoveTemp(Text), FText{}, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([bValue]() { *bValue = !*bValue;}), FCanExecuteAction(), FIsActionChecked::CreateLambda([bValue](){ return *bValue;})), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-586369"></a>

## FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202::__anondb2a9e7b0302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 131 · function

```
FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202::__anondb2a9e7b0302()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [bValue]
131 Записывает в *bValue значение !*bValue
```

<a id="sym-586370"></a>

## FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202::__anondb2a9e7b0402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 133 · function

```
FPCGProfilingTotalData::OnOptionsMenu::__anondb2a9e7b0202::__anondb2a9e7b0402()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [bValue]
133 Возвращает *bValue
```

<a id="sym-586371"></a>

## FPCGProfilingTotalData::Reset

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 147 · function

```
void FPCGProfilingTotalData::Reset()
```

AST · строки 147–154

```
149 Записывает в TotalNumTasks значение 0
150 Записывает в TotalCPUDataSizeInMB значение 0.0
151 Записывает в TotalGPUDataSizeInMB значение 0.0
152 Записывает в TotalTime значение 0
153 Записывает в TotalWallTime значение 0
```

<a id="sym-586372"></a>

## FormatMemoryMB

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 156 · function

```
FText FormatMemoryMB(uint64 Bytes)
```

AST · строки 156–167

```
158 Объявляет — const double ValueMB = Bytes / (1024.0 * 1024.0);
161 Объявляет — const int32 FractionalDigits = (ValueMB == 0.0 || ValueMB >= 1.0) ? 2 : 1 - FMath::FloorToInt(FMath::LogX(10.0, ValueMB));
162 Объявляет — FNumberFormattingOptions Opts;
163 Записывает в Opts.MinimumFractionalDigits значение FractionalDigits
164 Записывает в Opts.MaximumFractionalDigits значение FractionalDigits
166 Возвращает FText::AsNumber(ValueMB, &Opts)
```

<a id="sym-586373"></a>

## SPCGProfilingListViewItemRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 169 · function

```
void SPCGProfilingListViewItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const PCGProfilingListViewItemPtr & Item)
```

AST · строки 169–177

```
171 Записывает в InternalItem значение Item
173 Вызывает SMultiColumnTableRow<PCGProfilingListViewItemPtr>::Construct( SMultiColumnTableRow::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView)
```

<a id="sym-586374"></a>

## FPCGProfilingListViewItem::GetTextForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 179 · function

```
FText FPCGProfilingListViewItem::GetTextForColumn(FName ColumnId,bool bNoGrouping) const
```

AST · строки 179–281

```
181 Объявляет — const FNumberFormattingOptions* NumberFormattingOptions = (bNoGrouping ? &FNumberFormattingOptions::DefaultNoGrouping() : nullptr);
183 Если (ColumnId == PCGEditorGraphProfilingView::NAME_Node)
185   Объявляет — const UPCGSettings* PCGSettings = PCGNode ? PCGNode->GetSettings() : nullptr;
187   Если (PCGSettings)
189     Если (PCGSettings->ShouldExecuteOnGPU())
191       Возвращает FText::FromString(Name + TEXT(" (GPU)"))
193     Иначе
193       Если (!PCGSettings->bEnabled)
195         Возвращает FText::FromString(Name + TEXT(" (disabled)"))
199   Если (bHasCPUTimingData)
201     Возвращает FText::FromString(Name)
203   Иначе
205     Возвращает FText::FromString(Name + TEXT(" (cached)"))
208 Иначе
208   Если (ColumnId == PCGEditorGraphProfilingView::NAME_NbExecutionFrames)
210     Возвращает ((CallTime.ExecutionFrameCount >= 0) ? FText::AsNumber(CallTime.ExecutionFrameCount, NumberFormattingOptions) : FText())
212   Иначе
212     Если (ColumnId == PCGEditorGraphProfilingView::NAME_NbPrepareFrames)
214       Возвращает ((CallTime.PrepareDataFrameCount >= 0) ? FText::AsNumber(CallTime.PrepareDataFrameCount, NumberFormattingOptions) : FText())
216     Иначе
216       Если (ColumnId == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB)
218         Возвращает CallTime.OutputCPUMemorySize.IsSet() ? FormatMemoryMB(CallTime.OutputCPUMemorySize.GetValue()) : PCGEditorGraphProfilingView::NoDataAvailableText
220       Иначе
220         Если (ColumnId == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB)
222           Возвращает CallTime.OutputGPUMemorySize.IsSet() ? FormatMemoryMB(CallTime.OutputGPUMemorySize.GetValue()) : PCGEditorGraphProfilingView::NoDataAvailableText
224         Иначе
224           Если (ColumnId == PCGEditorGraphProfilingView::NAME_GPUTimeMs)
226             Возвращает CallTime.GPUTime.IsSet() ? FText::AsNumber(CallTime.GPUTime.GetValue() * 1000.0, NumberFormattingOptions) : PCGEditorGraphProfilingView::NoDataAvailableText
228           Иначе
228             Если (!bHasCPUTimingData)
230               Возвращает PCGEditorGraphProfilingView::NoDataAvailableText
232             Иначе
232               Если (ColumnId == PCGEditorGraphProfilingView::NAME_MinExecutionFrameTime)
235                 Возвращает ((CallTime.MinExecutionFrameTime >= 0) ? FText::AsNumber(CallTime.MinExecutionFrameTime * 1000.0, NumberFormattingOptions) : FText())
237               Иначе
237                 Если (ColumnId == PCGEditorGraphProfilingView::NAME_MaxExecutionFrameTime)
240                   Возвращает ((CallTime.MaxExecutionFrameTime >= 0) ? FText::AsNumber(CallTime.MaxExecutionFrameTime * 1000.0, NumberFormattingOptions) : FText())
242                 Иначе
242                   Если (ColumnId == PCGEditorGraphProfilingView::NAME_ExecutionTime)
245                     Возвращает FText::AsNumber(CallTime.ExecutionTime * 1000.0, NumberFormattingOptions)
247                   Иначе
247                     Если (ColumnId == PCGEditorGraphProfilingView::NAME_ExecutionWallTime)
250                       Возвращает FText::AsNumber(CallTime.ExecutionWallTime() * 1000.0, NumberFormattingOptions)
252                     Иначе
252                       Если (ColumnId == PCGEditorGraphProfilingView::NAME_PrepareDataTime)
255                         Возвращает FText::AsNumber(CallTime.PrepareDataTime * 1000.0, NumberFormattingOptions)
257                       Иначе
257                         Если (ColumnId == PCGEditorGraphProfilingView::NAME_PrepareDataWallTime)
260                           Возвращает FText::AsNumber(CallTime.PrepareDataWallTime() * 1000.0, NumberFormattingOptions)
262                         Иначе
262                           Если (ColumnId == PCGEditorGraphProfilingView::NAME_TotalTime)
265                             Возвращает FText::AsNumber((CallTime.TotalTime()) * 1000.0, NumberFormattingOptions)
267                           Иначе
267                             Если (ColumnId == PCGEditorGraphProfilingView::NAME_TotalWallTime)
270                               Возвращает FText::AsNumber((CallTime.TotalWallTime()) * 1000.0, NumberFormattingOptions)
272                             Иначе
272                               Если (ColumnId == PCGEditorGraphProfilingView::NAME_NumberOfTasks)
275                                 Возвращает NumberOfTasks > 1 ? FText::AsNumber(NumberOfTasks) : FText{}
277                               Иначе
279                                 Возвращает LOCTEXT("ItemColumnError", "Unrecognized Column")
```

<a id="sym-586375"></a>

## SPCGProfilingListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 283 · function

```
TSharedRef<SWidget> SPCGProfilingListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 283–311

```
285 Объявляет — FText ColumnData = LOCTEXT("ColumnError", "Unrecognized Column");
286 Объявляет — FColor ColumnDataColor = FColor::White;
288 Если (InternalItem.IsValid())
290   Записывает в ColumnData значение InternalItem->GetTextForColumn(ColumnId, /*bNoGrouping=*/false)
292   Если (!InternalItem->bHasCPUTimingData && !InternalItem->CallTime.OutputCPUMemorySize.IsSet() && !InternalItem->CallTime.OutputGPUMemorySize.IsSet() && !InternalItem->CallTime.GPUTime.IsSet())
294     Записывает в ColumnDataColor значение FColor(75, 75, 75)
298 Объявляет — TSharedRef<SWidget> DataWidget = SNew(STextBlock) .Text(ColumnData) .ColorAndOpacity(ColumnDataColor) .OverflowPolicy(ETextOverflowPolicy::Ellipsis);
305 Если (ColumnId == PCGEditorGraphProfilingView::NAME_Node && InternalItem->PCGNode)
307   Вызывает DataWidget->SetToolTipText(FText::FromString(InternalItem->PCGNode->GetName()))
310 Возвращает DataWidget
```

<a id="sym-586376"></a>

## SPCGEditorGraphProfilingView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 313 · function

```
void SPCGEditorGraphProfilingView::OnItemDoubleClicked(PCGProfilingListViewItemPtr Item)
```

AST · строки 313–327

```
315 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
316 Если (!PCGEditor.IsValid())
318   Завершает вызов без значения
321 Если (!Item.IsValid() || !Item->EditorNode)
323   Завершает вызов без значения
326 Вызывает PCGEditor->JumpToNode(Item->EditorNode)
```

<a id="sym-586377"></a>

## SPCGEditorGraphProfilingView::~SPCGEditorGraphProfilingView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 329 · function

```
SPCGEditorGraphProfilingView::~SPCGEditorGraphProfilingView()
```

AST · строки 329–335

```
331 Если (PCGEditorPtr.IsValid())
333   Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().OnInspectedStackChangedDelegate.RemoveAll(this)
```

<a id="sym-586378"></a>

## SPCGEditorGraphProfilingView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 337 · function

```
void SPCGEditorGraphProfilingView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 337–495

```
339 Записывает в PCGEditorPtr значение InPCGEditor
341 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
342 Если (PCGEditor)
344   Записывает в PCGEditorGraph значение PCGEditor->GetMainEditorGraph()
345   Вызывает PCGEditor->GetInspectionDataManager().OnInspectedStackChangedDelegate.AddSP(this, &SPCGEditorGraphProfilingView::OnDebugStackChanged)
348 Записывает в SortingColumn значение PCGEditorGraphProfilingView::NAME_TotalTime
349 Записывает в SortMode значение EColumnSortMode::Descending
350 Записывает в ListViewHeader значение CreateHeaderRowWidget()
352 Записывает в ListViewCommands значение MakeShareable(new FUICommandList)
353 Вызывает ListViewCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SPCGEditorGraphProfilingView::CopySelectionToClipboard), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphProfilingView::CanCopySelectionToClipboard))
357 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
361 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
365 Вызывает SAssignNew(ListView, SListView<PCGProfilingListViewItemPtr>) .ListItemsSource(&ListViewItems) .HeaderRow(ListViewHeader) .OnGenerateRow(this, &SPCGEditorGraphProfilingView::OnGenerateRow) .OnMouseButtonDoubleClick(this, &SPCGEditorGraphProfilingView::OnItemDoubleClicked) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar) .OnKeyDownHandler(this, &SPCGEditorGraphProfilingView::OnListViewKeyDown) .ConsumeMouseWheel(EConsumeMouseWheel::Always)
375 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSearchBox) .HintText(LOCTEXT("PCGGraphSearchHint", "Enter text to find nodes...")) .OnTextChanged(this, &SPCGEditorGraphProfilingView::OnSearchTextChanged) .OnTextCommitted(this, &SPCGEditorGraphProfilingView::OnSearchTextCommitted) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ExpandSubgraphDepth", "Expand Subgraph Depth")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value(this, &SPCGEditorGraphProfilingView::GetSubgraphExpandDepth) .OnValueChanged(this, &SPCGEditorGraphProfilingView::OnSubgraphExpandDepthChanged) .MinValue(0) .MaxValue(20) ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ ProfilingTotalData.MakeOptionsWidget() ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return ProfilingTotalData.GetTotalTimeLabel();}) .Visibility_Lambda([this]() { return ProfilingTotalData.bShowTotalTime ? EVisibility::Visible : EVisibility::Collapsed;}) ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return ProfilingTotalData.GetTotalWallTimeLabel();}) .Visibility_Lambda([this]() { return ProfilingTotalData.bShowTotalWallTime ? EVisibility::Visible : EVisibility::Collapsed;}) ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return ProfilingTotalData.GetTotalCPUDataSizeInMBLabel();}) .Visibility_Lambda([this]() { return ProfilingTotalData.bShowTotalCPUDataSize ? EVisibility::Visible : EVisibility::Collapsed;}) ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return ProfilingTotalData.GetTotalGPUDataSizeInMBLabel();}) .Visibility_Lambda([this]() { return ProfilingTotalData.bShowTotalGPUDataSize ? EVisibility::Visible : EVisibility::Collapsed;}) ] +SHorizontalBox::Slot() .Padding(FMargin(30.0f, 0.0f, 2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return ProfilingTotalData.GetTotalNumTasksLabel();}) .Visibility_Lambda([this]() { return ProfilingTotalData.bShowTotalTasks ? EVisibility::Visible : EVisibility::Collapsed;}) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() [ ListView->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ HorizontalScrollBar ] ] ]
494 Вызывает Refresh()
```

<a id="sym-586379"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 422 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0502()
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [this]
422 Возвращает ProfilingTotalData.GetTotalTimeLabel()
```

<a id="sym-586380"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0602

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 423 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0602()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Возвращает ProfilingTotalData.bShowTotalTime ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586381"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0702

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 431 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0702()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this]
431 Возвращает ProfilingTotalData.GetTotalWallTimeLabel()
```

<a id="sym-586382"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0802

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 432 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0802()
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — [this]
432 Возвращает ProfilingTotalData.bShowTotalWallTime ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586383"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0902

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 440 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0902()
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Возвращает ProfilingTotalData.GetTotalCPUDataSizeInMBLabel()
```

<a id="sym-586384"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0a02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 441 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0a02()
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [this]
441 Возвращает ProfilingTotalData.bShowTotalCPUDataSize ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586385"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0b02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 449 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0b02()
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [this]
449 Возвращает ProfilingTotalData.GetTotalGPUDataSizeInMBLabel()
```

<a id="sym-586386"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0c02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 450 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0c02()
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — [this]
450 Возвращает ProfilingTotalData.bShowTotalGPUDataSize ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586387"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0d02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 458 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0d02()
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [this]
458 Возвращает ProfilingTotalData.GetTotalNumTasksLabel()
```

<a id="sym-586388"></a>

## SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0e02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 459 · function

```
SPCGEditorGraphProfilingView::Construct::__anondb2a9e7b0e02()
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [this]
459 Возвращает ProfilingTotalData.bShowTotalTasks ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-586389"></a>

## SPCGEditorGraphProfilingView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 497 · function

```
void SPCGEditorGraphProfilingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 497–506

```
499 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
501 Если (bNeedsRefresh)
503   Записывает в bNeedsRefresh значение false
504   Вызывает Refresh()
```

<a id="sym-586390"></a>

## SPCGEditorGraphProfilingView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 508 · function

```
TSharedRef<SHeaderRow> SPCGEditorGraphProfilingView::CreateHeaderRowWidget()
```

AST · строки 508–646

```
510 Возвращает SNew(SHeaderRow) .ResizeMode(ESplitterResizeMode::FixedPosition) .CanSelectGeneratedColumn(true) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_Node) .ManualWidth(300.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_NodeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Left) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_Node) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_PrepareDataTime) .ManualWidth(75.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_PrepareDataTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_PrepareDataTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_PrepareDataTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_PrepareDataWallTime) .ManualWidth(110.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_PrepareDataWallTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_PrepareDataWallTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_PrepareDataWallTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_NbPrepareFrames) .ManualWidth(90.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_NbPrepareFramesLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_NbPrepareFrames) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_NbPrepareFramesTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_NbExecutionFrames) .ManualWidth(90.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_NbExecutionFramesLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_NbExecutionFrames) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_NbExecutionFramesTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_MinExecutionFrameTime) .ManualWidth(110.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_MinExecutionFrameTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_MinExecutionFrameTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_MinExecutionFrameTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_MaxExecutionFrameTime) .ManualWidth(110.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_MaxExecutionFrameTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_MaxExecutionFrameTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_MaxExecutionFrameTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_ExecutionTime) .ManualWidth(75.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_ExecutionTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_ExecutionTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_ExecutionTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_ExecutionWallTime) .ManualWidth(100.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_ExecutionWallTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_ExecutionWallTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_ExecutionWallTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_TotalTime) .ManualWidth(75.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_TotalTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_TotalTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_TotalTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_TotalWallTime) .ManualWidth(100.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_TotalWallTimeLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_TotalWallTime) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_TotalWallTimeTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_CPUMemoryInMB) .ManualWidth(100.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_CPUMemoryInMBLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_CPUMemoryInMB) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_CPUMemoryInMBTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_GPUMemoryInMB) .ManualWidth(100.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_GPUMemoryInMBLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_GPUMemoryInMB) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_GPUMemoryInMBTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_GPUTimeMs) .ManualWidth(100.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_GPUTimeMsLabel) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_GPUTimeMs) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_GPUTimeMsTooltip) + SHeaderRow::Column(PCGEditorGraphProfilingView::NAME_NumberOfTasks) .ManualWidth(110.0f) .DefaultLabel(PCGEditorGraphProfilingView::TEXT_NumberOfTasks) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Right) .SortMode(this, &SPCGEditorGraphProfilingView::GetColumnSortMode, PCGEditorGraphProfilingView::NAME_NumberOfTasks) .OnSort(this, &SPCGEditorGraphProfilingView::OnSortColumnHeader) .InitialSortMode(EColumnSortMode::Descending) .DefaultTooltip(PCGEditorGraphProfilingView::TEXT_NumberOfTasksTooltip)
```

<a id="sym-586391"></a>

## SPCGEditorGraphProfilingView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 648 · function

```
void SPCGEditorGraphProfilingView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 648–662

```
650 Если (SortingColumn == ColumnId)
653   Записывает в SortMode значение static_cast<EColumnSortMode::Type>((SortMode + 1) % 3)
655 Иначе
657   Записывает в SortingColumn значение ColumnId
658   Записывает в SortMode значение NewSortMode
661 Вызывает RequestRefresh()
```

<a id="sym-586392"></a>

## SPCGEditorGraphProfilingView::OnSubgraphExpandDepthChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 664 · function

```
void SPCGEditorGraphProfilingView::OnSubgraphExpandDepthChanged(int32 NewValue)
```

AST · строки 664–668

```
666 Записывает в ExpandSubgraphDepth значение NewValue
667 Вызывает RequestRefresh()
```

<a id="sym-586393"></a>

## SPCGEditorGraphProfilingView::OnListViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 670 · function

```
FReply SPCGEditorGraphProfilingView::OnListViewKeyDown(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

AST · строки 670–678

```
672 Если (ListViewCommands->ProcessCommandBindings(InKeyEvent))
674   Возвращает FReply::Handled()
677 Возвращает FReply::Unhandled()
```

<a id="sym-586394"></a>

## SPCGEditorGraphProfilingView::CopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 680 · function

```
void SPCGEditorGraphProfilingView::CopySelectionToClipboard() const
```

AST · строки 680–737

```
682 Объявляет — constexpr TCHAR Delimiter = TEXT(',');
683 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
685 Объявляет — TStringBuilder<2048> CSVExport;
686 Объявляет — TArray<FName> VisibleColumns;
689 Объявляет — bool bHasWrittenAColumn = false;
690 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ListViewHeader->GetColumns();
691 Перебор — for (auto Column : Columns)
693   Если (!Column.bIsVisible)
695     Переходит к следующей итерации — continue;
698   Вызывает VisibleColumns.Add(Column.ColumnId)
699   Объявляет — const FText& ColumnTitle = Column.DefaultText.Get();
701   Если (bHasWrittenAColumn)
703     Обновляет CSVExport операцией += с Delimiter
706   Обновляет CSVExport операцией += с ColumnTitle.ToString()
707   Записывает в bHasWrittenAColumn значение true
711 Объявляет — TArray<PCGProfilingListViewItemPtr> SelectedListViewItems = ListView->GetSelectedItems();
713 Объявляет — TArray<int32> SelectedListViewItemsIndices;
714 Вызывает Algo::Transform(SelectedListViewItems, SelectedListViewItemsIndices, [this](const PCGProfilingListViewItemPtr& InItem) { return ListViewItems.IndexOfByKey(InItem); })
715 Вызывает Algo::Sort(SelectedListViewItemsIndices, [](const int32& A, const int32& B) { return A < B; })
717 Вызывает SelectedListViewItems.Reset()
718 Вызывает Algo::Transform(SelectedListViewItemsIndices, SelectedListViewItems, [this](const int32& InItemIndex) { return ListViewItems[InItemIndex]; })
721 Перебор — for (const PCGProfilingListViewItemPtr& ListViewItem : SelectedListViewItems)
723   Обновляет CSVExport операцией += с LineEnd
725   Цикл — for (int ColumnIndex = 0; ColumnIndex < VisibleColumns.Num(); ++ColumnIndex)
727     Если (ColumnIndex > 0)
729       Обновляет CSVExport операцией += с Delimiter
732     Обновляет CSVExport операцией += с ListViewItem->GetTextForColumn(VisibleColumns[ColumnIndex], /*bNoGrouping=*/true).ToString()
736 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CSVExport)
```

<a id="sym-586395"></a>

## SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b0f02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 714 · function

```
SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b0f02(const PCGProfilingListViewItemPtr& InItem)
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [this]
714 Возвращает ListViewItems.IndexOfByKey(InItem)
```

<a id="sym-586396"></a>

## SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b1002

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 715 · function

```
SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b1002(const int32& A, const int32& B)
```

Лямбда AST · строки 715–715

```
715 Захват лямбды — []
715 Возвращает A < B
```

<a id="sym-586397"></a>

## SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b1102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 718 · function

```
SPCGEditorGraphProfilingView::CopySelectionToClipboard::__anondb2a9e7b1102(const int32& InItemIndex)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — [this]
718 Возвращает ListViewItems[InItemIndex]
```

<a id="sym-586398"></a>

## SPCGEditorGraphProfilingView::CanCopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 739 · function

```
bool SPCGEditorGraphProfilingView::CanCopySelectionToClipboard() const
```

AST · строки 739–742

```
741 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-586399"></a>

## SPCGEditorGraphProfilingView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 744 · function

```
EColumnSortMode::Type SPCGEditorGraphProfilingView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 744–752

```
746 Если (SortingColumn != ColumnId)
748   Возвращает EColumnSortMode::None
751 Возвращает SortMode
```

<a id="sym-586400"></a>

## PCGEditorGraphProfilingView::AddListItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 756 · function

```
void PCGEditorGraphProfilingView::AddListItems(TArray<PCGProfilingListViewItemPtr> & OutListViewItems,const TArray<PCGUtils::FCallTreeInfo> & TreeInfo,const TMap<const UPCGNode *,UPCGEditorGraphNode * > & EditorNodeLookup,int ExpandSubgraphDepth,const FString & FolderName,const FString & SearchString,UPCGEditorGraphNode * CurrentEditorNode=nullptr)
```

AST · строки 756–806

```
765 Перебор — for (const PCGUtils::FCallTreeInfo& Info : TreeInfo)
767   Объявляет — UPCGEditorGraphNode*const* EditorNodeItr = EditorNodeLookup.Find(Info.Node);
768   Объявляет — UPCGEditorGraphNode* EditorNode = EditorNodeItr ? *EditorNodeItr : CurrentEditorNode;
770   Объявляет — FString Fullname = FolderName;
771   Если (!Info.Name.IsEmpty())
773     Обновляет Fullname операцией += с Info.Name
775   Иначе
775     Если (Info.Node)
777       Обновляет Fullname операцией += с Info.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString()
779     Иначе
779       Если (Info.LoopIndex != INDEX_NONE)
781         Обновляет Fullname операцией += с FString::Printf(TEXT("Loop_%d"), Info.LoopIndex)
784   Объявляет — const bool bFilteredIn = SearchString.IsEmpty() || Fullname.Find(SearchString) != INDEX_NONE || (Info.Node && Info.Node->GetName().Find(SearchString) != INDEX_NONE);
786   Если (bFilteredIn && (Info.Children.IsEmpty() || ExpandSubgraphDepth == 0))
788     Объявляет — PCGProfilingListViewItemPtr ListViewItem = MakeShared<FPCGProfilingListViewItem>();
790     Записывает в ListViewItem->PCGNode значение Info.Node
791     Записывает в ListViewItem->EditorNode значение EditorNode
792     Записывает в ListViewItem->Name значение Fullname
793     Записывает в ListViewItem->bHasCPUTimingData значение (Info.CallTime.MaxExecutionFrameTime > 0)
795     Записывает в ListViewItem->CallTime значение Info.CallTime
796     Записывает в ListViewItem->NumberOfTasks значение Info.NumberOfTasks
798     Вызывает OutListViewItems.Add(ListViewItem)
801   Если (ExpandSubgraphDepth > 0 && !Info.Children.IsEmpty())
803     Вызывает AddListItems(OutListViewItems, Info.Children, EditorNodeLookup, ExpandSubgraphDepth - 1, Fullname + "/", SearchString, EditorNode)
```

<a id="sym-586401"></a>

## SPCGEditorGraphProfilingView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 809 · function

```
void SPCGEditorGraphProfilingView::RequestRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в bNeedsRefresh значение true
```

<a id="sym-586402"></a>

## SPCGEditorGraphProfilingView::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 814 · function

```
FReply SPCGEditorGraphProfilingView::Refresh()
```

AST · строки 814–966

```
816 Вызывает ProfilingTotalData.Reset()
818 Вызывает ListViewItems.Empty()
819 Вызывает ListView->RequestListRefresh()
821 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
822 Если (!PCGEditor.IsValid())
824   Возвращает FReply::Handled()
827 Если (!PCGEditorGraph)
829   Возвращает FReply::Handled()
832 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = GetExecutionSource();
833 Если (!ExecutionSource)
835   Возвращает FReply::Handled()
838 Объявляет — TArray<UPCGEditorGraphNode*> EditorNodes;
839 Вызывает PCGEditorGraph->GetNodesOfClass<UPCGEditorGraphNode>(EditorNodes)
841 Объявляет — TMap<const UPCGNode*, UPCGEditorGraphNode*> EditorNodeLookup;
842 Перебор — for (UPCGEditorGraphNode* EditorNode : EditorNodes)
844   Вызывает EditorNodeLookup.Add(EditorNode->GetPCGNode(), EditorNode)
847 Объявляет — PCGUtils::FCallTreeInfo TreeInfo = ExecutionSource->GetExecutionState().GetExtraCapture().CalculateCallTreeInfo(ExecutionSource, PCGStack);
849 Вызывает ListViewItems.Reserve(TreeInfo.Children.Num())
851 Если (TreeInfo.Children.Num() > 0)
853   Записывает в ProfilingTotalData.TotalTime значение TreeInfo.CallTime.TotalTime()
854   Записывает в ProfilingTotalData.TotalWallTime значение TreeInfo.CallTime.TotalWallTime()
855   Записывает в ProfilingTotalData.TotalCPUDataSizeInMB значение TreeInfo.CallTime.OutputCPUMemorySize.Get(0) / (1024.0 * 1024.0)
856   Записывает в ProfilingTotalData.TotalGPUDataSizeInMB значение TreeInfo.CallTime.OutputGPUMemorySize.Get(0) / (1024.0 * 1024.0)
857   Записывает в ProfilingTotalData.TotalNumTasks значение TreeInfo.NumberOfTasks
861 Вызывает PCGEditorGraphProfilingView::AddListItems(ListViewItems, TreeInfo.Children, EditorNodeLookup, ExpandSubgraphDepth, FString(), SearchValue)
863 Если (SortingColumn != NAME_None && SortMode != EColumnSortMode::None)
865   Вызывает Algo::Sort(ListViewItems, [this](const PCGProfilingListViewItemPtr& A, const PCGProfilingListViewItemPtr& B) { bool isLess = false; // N/A always sorts to the bottom. auto IsNA = [](const PCGProfilingListViewItemPtr& Item, FName Column) -> bool { if (Column == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB) { return !Item->CallTime.OutputCPUMemorySize.IsSet(); } else if (Column == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB) { return !Item->CallTime.OutputGPUMemorySize.IsSet(); } else if (Column == PCGEditorGraphProfilingView::NAME_GPUTimeMs) { return !Item->CallTime.GPUTime.IsSet(); } else if (Column != PCGEditorGraphProfilingView::NAME_Node && Column != PCGEditorGraphProfilingView::NAME_NumberOfTasks) { return !Item->bHasCPUTimingData; } return false; }; // Early out if one or both are N/A. const bool bAIsNA = IsNA(A, SortingColumn); if (bAIsNA != IsNA(B, SortingColumn) || bAIsNA) { return !bAIsNA; } if (SortingColumn == PCGEditorGraphProfilingView::NAME_Node) { isLess = A->Name < B->Name; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_PrepareDataTime) { isLess = A->CallTime.PrepareDataTime < B->CallTime.PrepareDataTime; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_PrepareDataWallTime) { isLess = A->CallTime.PrepareDataWallTime() < B->CallTime.PrepareDataWallTime(); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_NbPrepareFrames) { isLess = A->CallTime.PrepareDataFrameCount < B->CallTime.PrepareDataFrameCount; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_MinExecutionFrameTime) { isLess = A->CallTime.MinExecutionFrameTime < B->CallTime.MinExecutionFrameTime; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_MaxExecutionFrameTime) { isLess = A->CallTime.MaxExecutionFrameTime < B->CallTime.MaxExecutionFrameTime; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_ExecutionTime) { isLess = A->CallTime.ExecutionTime < B->CallTime.ExecutionTime; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_ExecutionWallTime) { isLess = A->CallTime.ExecutionWallTime() < B->CallTime.ExecutionWallTime(); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_NbExecutionFrames) { isLess = A->CallTime.ExecutionFrameCount < B->CallTime.ExecutionFrameCount; } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_TotalTime) { isLess = A->CallTime.TotalTime() < B->CallTime.TotalTime(); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_TotalWallTime) { isLess = A->CallTime.TotalWallTime() < B->CallTime.TotalWallTime(); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB) { isLess = A->CallTime.OutputCPUMemorySize.Get(0) < B->CallTime.OutputCPUMemorySize.Get(0); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB) { isLess = A->CallTime.OutputGPUMemorySize.Get(0) < B->CallTime.OutputGPUMemorySize.Get(0); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_GPUTimeMs) { isLess = A->CallTime.GPUTime.Get(0.0) < B->CallTime.GPUTime.Get(0.0); } else if (SortingColumn == PCGEditorGraphProfilingView::NAME_NumberOfTasks) { isLess = A->NumberOfTasks < B->NumberOfTasks; } return SortMode == EColumnSortMode::Ascending ? isLess : !isLess; })
963 Вызывает ListView->SetItemsSource(&ListViewItems)
965 Возвращает FReply::Handled()
```

<a id="sym-586403"></a>

## SPCGEditorGraphProfilingView::Refresh::__anondb2a9e7b1202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 866 · function

```
SPCGEditorGraphProfilingView::Refresh::__anondb2a9e7b1202(const PCGProfilingListViewItemPtr& A, const PCGProfilingListViewItemPtr& B)
```

Лямбда AST · строки 866–960

```
865 Захват лямбды — [this]
867 Объявляет — bool isLess = false;
870 Объявляет — auto IsNA = [](const PCGProfilingListViewItemPtr& Item, FName Column) -> bool { if (Column == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB) { return !Item->CallTime.OutputCPUMemorySize.IsSet(); } else if (Column == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB) { return !Item->CallTime.OutputGPUMemorySize.IsSet(); } else if (Column == PCGEditorGraphProfilingView::NAME_GPUTimeMs) { return !Item->CallTime.GPUTime.IsSet(); } else if (Column != PCGEditorGraphProfilingView::NAME_Node && Column != PCGEditorGraphProfilingView::NAME_NumberOfTasks) { return !Item->bHasCPUTimingData; } return false; };
892 Объявляет — const bool bAIsNA = IsNA(A, SortingColumn);
893 Если (bAIsNA != IsNA(B, SortingColumn) || bAIsNA)
895   Возвращает !bAIsNA
898 Если (SortingColumn == PCGEditorGraphProfilingView::NAME_Node)
900   Записывает в isLess значение A->Name < B->Name
902 Иначе
902   Если (SortingColumn == PCGEditorGraphProfilingView::NAME_PrepareDataTime)
904     Записывает в isLess значение A->CallTime.PrepareDataTime < B->CallTime.PrepareDataTime
906   Иначе
906     Если (SortingColumn == PCGEditorGraphProfilingView::NAME_PrepareDataWallTime)
908       Записывает в isLess значение A->CallTime.PrepareDataWallTime() < B->CallTime.PrepareDataWallTime()
910     Иначе
910       Если (SortingColumn == PCGEditorGraphProfilingView::NAME_NbPrepareFrames)
912         Записывает в isLess значение A->CallTime.PrepareDataFrameCount < B->CallTime.PrepareDataFrameCount
914       Иначе
914         Если (SortingColumn == PCGEditorGraphProfilingView::NAME_MinExecutionFrameTime)
916           Записывает в isLess значение A->CallTime.MinExecutionFrameTime < B->CallTime.MinExecutionFrameTime
918         Иначе
918           Если (SortingColumn == PCGEditorGraphProfilingView::NAME_MaxExecutionFrameTime)
920             Записывает в isLess значение A->CallTime.MaxExecutionFrameTime < B->CallTime.MaxExecutionFrameTime
922           Иначе
922             Если (SortingColumn == PCGEditorGraphProfilingView::NAME_ExecutionTime)
924               Записывает в isLess значение A->CallTime.ExecutionTime < B->CallTime.ExecutionTime
926             Иначе
926               Если (SortingColumn == PCGEditorGraphProfilingView::NAME_ExecutionWallTime)
928                 Записывает в isLess значение A->CallTime.ExecutionWallTime() < B->CallTime.ExecutionWallTime()
930               Иначе
930                 Если (SortingColumn == PCGEditorGraphProfilingView::NAME_NbExecutionFrames)
932                   Записывает в isLess значение A->CallTime.ExecutionFrameCount < B->CallTime.ExecutionFrameCount
934                 Иначе
934                   Если (SortingColumn == PCGEditorGraphProfilingView::NAME_TotalTime)
936                     Записывает в isLess значение A->CallTime.TotalTime() < B->CallTime.TotalTime()
938                   Иначе
938                     Если (SortingColumn == PCGEditorGraphProfilingView::NAME_TotalWallTime)
940                       Записывает в isLess значение A->CallTime.TotalWallTime() < B->CallTime.TotalWallTime()
942                     Иначе
942                       Если (SortingColumn == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB)
944                         Записывает в isLess значение A->CallTime.OutputCPUMemorySize.Get(0) < B->CallTime.OutputCPUMemorySize.Get(0)
946                       Иначе
946                         Если (SortingColumn == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB)
948                           Записывает в isLess значение A->CallTime.OutputGPUMemorySize.Get(0) < B->CallTime.OutputGPUMemorySize.Get(0)
950                         Иначе
950                           Если (SortingColumn == PCGEditorGraphProfilingView::NAME_GPUTimeMs)
952                             Записывает в isLess значение A->CallTime.GPUTime.Get(0.0) < B->CallTime.GPUTime.Get(0.0)
954                           Иначе
954                             Если (SortingColumn == PCGEditorGraphProfilingView::NAME_NumberOfTasks)
956                               Записывает в isLess значение A->NumberOfTasks < B->NumberOfTasks
959 Возвращает SortMode == EColumnSortMode::Ascending ? isLess : !isLess
```

<a id="sym-586404"></a>

## SPCGEditorGraphProfilingView::Refresh::__anondb2a9e7b1202::__anondb2a9e7b1302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 871 · function

```
bool SPCGEditorGraphProfilingView::Refresh::__anondb2a9e7b1202::__anondb2a9e7b1302(const PCGProfilingListViewItemPtr& Item, FName Column)
```

Лямбда AST · строки 871–889

```
870 Захват лямбды — []
872 Если (Column == PCGEditorGraphProfilingView::NAME_CPUMemoryInMB)
874   Возвращает !Item->CallTime.OutputCPUMemorySize.IsSet()
876 Иначе
876   Если (Column == PCGEditorGraphProfilingView::NAME_GPUMemoryInMB)
878     Возвращает !Item->CallTime.OutputGPUMemorySize.IsSet()
880   Иначе
880     Если (Column == PCGEditorGraphProfilingView::NAME_GPUTimeMs)
882       Возвращает !Item->CallTime.GPUTime.IsSet()
884     Иначе
884       Если (Column != PCGEditorGraphProfilingView::NAME_Node && Column != PCGEditorGraphProfilingView::NAME_NumberOfTasks)
886         Возвращает !Item->bHasCPUTimingData
888 Возвращает false
```

<a id="sym-586405"></a>

## SPCGEditorGraphProfilingView::OnDebugStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 968 · function

```
void SPCGEditorGraphProfilingView::OnDebugStackChanged(const FPCGStack & InPCGStack)
```

AST · строки 968–972

```
970 Записывает в PCGStack значение InPCGStack
971 Вызывает RequestRefresh()
```

<a id="sym-586406"></a>

## SPCGEditorGraphProfilingView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 974 · function

```
IPCGGraphExecutionSource * SPCGEditorGraphProfilingView::GetExecutionSource() const
```

AST · строки 974–977

```
976 Возвращает PCGEditorPtr.IsValid() ? PCGEditorPtr.Pin()->GetPCGSourceBeingInspected() : nullptr
```

<a id="sym-586407"></a>

## SPCGEditorGraphProfilingView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 979 · function

```
TSharedRef<ITableRow> SPCGEditorGraphProfilingView::OnGenerateRow(PCGProfilingListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

Возвращает результат SNew с аргументами SPCGProfilingListViewItemRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает SNew(SPCGProfilingListViewItemRow, OwnerTable, Item)
```

<a id="sym-586408"></a>

## SPCGEditorGraphProfilingView::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 984 · function

```
void SPCGEditorGraphProfilingView::OnSearchTextChanged(const FText & InText)
```

AST · строки 984–988

```
986 Записывает в SearchValue значение InText.ToString()
987 Вызывает Refresh()
```

<a id="sym-586409"></a>

## SPCGEditorGraphProfilingView::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.cpp, строка 990 · function

```
void SPCGEditorGraphProfilingView::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

Передаёт управление OnSearchTextChanged с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 990–993

```
992 Вызывает OnSearchTextChanged(InText)
```

<a id="sym-586410"></a>

## FPCGProfilingListViewItem::GetTextForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 21 · prototype

```
FText FPCGProfilingListViewItem::GetTextForColumn(FName ColumnId,bool bNoGrouping) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586374)

<a id="sym-586411"></a>

## FPCGProfilingTotalData::GetTotalTimeLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 48 · prototype

```
FText FPCGProfilingTotalData::GetTotalTimeLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586360)

<a id="sym-586412"></a>

## FPCGProfilingTotalData::GetTotalWallTimeLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 49 · prototype

```
FText FPCGProfilingTotalData::GetTotalWallTimeLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586361)

<a id="sym-586413"></a>

## FPCGProfilingTotalData::GetTotalCPUDataSizeInMBLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 50 · prototype

```
FText FPCGProfilingTotalData::GetTotalCPUDataSizeInMBLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586362)

<a id="sym-586414"></a>

## FPCGProfilingTotalData::GetTotalGPUDataSizeInMBLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 51 · prototype

```
FText FPCGProfilingTotalData::GetTotalGPUDataSizeInMBLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586363)

<a id="sym-586415"></a>

## FPCGProfilingTotalData::GetTotalNumTasksLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 52 · prototype

```
FText FPCGProfilingTotalData::GetTotalNumTasksLabel() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586364)

<a id="sym-586416"></a>

## FPCGProfilingTotalData::MakeOptionsWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 54 · prototype

```
TSharedRef<SWidget> FPCGProfilingTotalData::MakeOptionsWidget()
```

[Разбор связанной реализации](symbols-0587.md#sym-586365)

<a id="sym-586417"></a>

## FPCGProfilingTotalData::OnOptionsMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 55 · prototype

```
TSharedRef<SWidget> FPCGProfilingTotalData::OnOptionsMenu()
```

[Разбор связанной реализации](symbols-0587.md#sym-586367)

<a id="sym-586418"></a>

## FPCGProfilingTotalData::Reset

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 57 · prototype

```
void FPCGProfilingTotalData::Reset()
```

[Разбор связанной реализации](symbols-0587.md#sym-586371)

<a id="sym-586419"></a>

## SPCGProfilingListViewItemRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 65 · function

```
SPCGProfilingListViewItemRow::SLATE_BEGIN_ARGS(SPCGProfilingListViewItemRow)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-586420"></a>

## SPCGProfilingListViewItemRow::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 66 · prototype

```
SPCGProfilingListViewItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586421"></a>

## SPCGProfilingListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 70 · prototype

```
TSharedRef<SWidget> SPCGProfilingListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0587.md#sym-586375)

<a id="sym-586422"></a>

## SPCGEditorGraphProfilingView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 79 · function

```
SPCGEditorGraphProfilingView::SLATE_BEGIN_ARGS(SPCGEditorGraphProfilingView)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-586423"></a>

## SPCGEditorGraphProfilingView::~SPCGEditorGraphProfilingView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 82 · prototype

```
SLATE_END_ARGS () SPCGEditorGraphProfilingView::~SPCGEditorGraphProfilingView()
```

Реализация для этой записи пока не установлена.

<a id="sym-586424"></a>

## SPCGEditorGraphProfilingView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 84 · prototype

```
void SPCGEditorGraphProfilingView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0587.md#sym-586378)

<a id="sym-586425"></a>

## SPCGEditorGraphProfilingView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 85 · prototype

```
void SPCGEditorGraphProfilingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0587.md#sym-586389)

<a id="sym-586426"></a>

## SPCGEditorGraphProfilingView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 88 · prototype

```
TSharedRef<SHeaderRow> SPCGEditorGraphProfilingView::CreateHeaderRowWidget()
```

[Разбор связанной реализации](symbols-0587.md#sym-586390)

<a id="sym-586427"></a>

## SPCGEditorGraphProfilingView::GetSubgraphExpandDepth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 90 · function

```
int32 SPCGEditorGraphProfilingView::GetSubgraphExpandDepth() const
```

AST · строки 90–90

```
90 Возвращает ExpandSubgraphDepth
```

<a id="sym-586428"></a>

## SPCGEditorGraphProfilingView::OnSubgraphExpandDepthChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 91 · prototype

```
void SPCGEditorGraphProfilingView::OnSubgraphExpandDepthChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-0587.md#sym-586392)

<a id="sym-586429"></a>

## SPCGEditorGraphProfilingView::OnDebugStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 93 · prototype

```
void SPCGEditorGraphProfilingView::OnDebugStackChanged(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0587.md#sym-586405)

<a id="sym-586430"></a>

## SPCGEditorGraphProfilingView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 96 · prototype

```
void SPCGEditorGraphProfilingView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0587.md#sym-586401)

Комментарий исходника

```
Callbacks
```

<a id="sym-586431"></a>

## SPCGEditorGraphProfilingView::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 97 · prototype

```
FReply SPCGEditorGraphProfilingView::Refresh()
```

[Разбор связанной реализации](symbols-0587.md#sym-586402)

<a id="sym-586432"></a>

## SPCGEditorGraphProfilingView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 98 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphProfilingView::OnGenerateRow(PCGProfilingListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586407)

<a id="sym-586433"></a>

## SPCGEditorGraphProfilingView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 99 · prototype

```
void SPCGEditorGraphProfilingView::OnItemDoubleClicked(PCGProfilingListViewItemPtr Item)
```

[Разбор связанной реализации](symbols-0587.md#sym-586376)

<a id="sym-586434"></a>

## SPCGEditorGraphProfilingView::OnSortColumnHeader

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 100 · prototype

```
void SPCGEditorGraphProfilingView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0587.md#sym-586391)

<a id="sym-586435"></a>

## SPCGEditorGraphProfilingView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 101 · prototype

```
EColumnSortMode::Type SPCGEditorGraphProfilingView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586399)

<a id="sym-586436"></a>

## SPCGEditorGraphProfilingView::OnListViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 103 · prototype

```
FReply SPCGEditorGraphProfilingView::OnListViewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586393)

<a id="sym-586437"></a>

## SPCGEditorGraphProfilingView::CopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 104 · prototype

```
void SPCGEditorGraphProfilingView::CopySelectionToClipboard() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586394)

<a id="sym-586438"></a>

## SPCGEditorGraphProfilingView::CanCopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 105 · prototype

```
bool SPCGEditorGraphProfilingView::CanCopySelectionToClipboard() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586398)

<a id="sym-586439"></a>

## SPCGEditorGraphProfilingView::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 108 · prototype

```
void SPCGEditorGraphProfilingView::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0587.md#sym-586408)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-586440"></a>

## SPCGEditorGraphProfilingView::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 111 · prototype

```
void SPCGEditorGraphProfilingView::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0587.md#sym-586409)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-586441"></a>

## SPCGEditorGraphProfilingView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphProfilingView.h, строка 114 · prototype

```
IPCGGraphExecutionSource * SPCGEditorGraphProfilingView::GetExecutionSource() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586406)

Комментарий исходника

```
Returns the current PCG execution source
```

<a id="sym-586442"></a>

## SPCGGraphEditorTitleBar::GetTitleForOneCrumb

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.cpp, строка 12 · function

```
FText SPCGGraphEditorTitleBar::GetTitleForOneCrumb(TWeakObjectPtr<const UPCGEditorGraph> InWeakEditorGraph)
```

AST · строки 12–20

```
14 Если (const UPCGEditorGraph* EditorGraph = InWeakEditorGraph.Get())
16   Возвращает EditorGraph->GetDisplayName()
19 Возвращает LOCTEXT("PCGGraphEditorTitleBarInvalidCrumb", "Invalid")
```

<a id="sym-586443"></a>

## SPCGGraphEditorTitleBar::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.cpp, строка 22 · function

```
void SPCGGraphEditorTitleBar::Construct(const FArguments & InArgs)
```

AST · строки 22–92

```
24 Записывает в EditorGraph значение InArgs._Graph
25 Вызывает check(EditorGraph.IsValid())
26 Вызывает check(InArgs._HistoryNavigationWidget.IsValid())
29 Объявляет — FMargin BreadcrumbTrailPadding = FMargin(4.f, 2.f);
30 Объявляет — const FSlateBrush* BreadcrumbButtonImage = FAppStyle::GetBrush("BreadcrumbTrail.Delimiter");
32 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EventGraphTitleBar"))) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() [ InArgs._HistoryNavigationWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Title text/icon + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(BreadcrumbTrailScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .Padding(0.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<SPCGGraphEditorTitleBar::FBreadcrumbItem>) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .TextStyle(FAppStyle::Get(), "GraphBreadcrumbButtonText") .ButtonContentPadding(BreadcrumbTrailPadding) .DelimiterImage(BreadcrumbButtonImage) .PersistentBreadcrumbs(true) .OnCrumbClicked(this, &SPCGGraphEditorTitleBar::OnBreadcrumbClicked) ] ] ] ] ] ]
90 Вызывает RebuildBreadcrumbTrail()
91 Вызывает BreadcrumbTrailScrollBox->ScrollToEnd()
```

<a id="sym-586444"></a>

## SPCGGraphEditorTitleBar::OnBreadcrumbClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.cpp, строка 94 · function

```
void SPCGGraphEditorTitleBar::OnBreadcrumbClicked(const FBreadcrumbItem & Crumb)
```

AST · строки 94–109

```
96 Объявляет — const UPCGEditorGraph* CrumbGraph = Crumb.EditorGraph.Get();
97 Если (!CrumbGraph)
99   Завершает вызов без значения
102 Объявляет — TSharedPtr<FPCGEditor> Editor = CrumbGraph->GetEditor().Pin();
103 Если (!Editor || !CrumbGraph->GetPCGGraph())
105   Завершает вызов без значения
108 Вызывает Editor->OpenDocument(CrumbGraph->GetPCGGraph(), FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
```

<a id="sym-586445"></a>

## SPCGGraphEditorTitleBar::RebuildBreadcrumbTrail

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.cpp, строка 111 · function

```
void SPCGGraphEditorTitleBar::RebuildBreadcrumbTrail()
```

AST · строки 111–135

```
113 Если (!EditorGraph.IsValid() || !EditorGraph->GetPCGGraph())
115   Вызывает BreadcrumbTrail->ClearCrumbs(false)
116   Завершает вызов без значения
119 Объявляет — TArray<TWeakObjectPtr<const UPCGEditorGraph>> Stack;
120 Вызывает Stack.Push(EditorGraph)
122 Если (UPCGGraph* ParentGraph = EditorGraph->GetPCGGraph()->GetEmbeddedParentGraph(); ParentGraph && ParentGraph->GetEditorGraph())
124   Вызывает Stack.Push(ParentGraph->GetEditorGraph())
127 Вызывает BreadcrumbTrail->ClearCrumbs(false)
129 Цикл с условием — while (Stack.Num() > 0)
131   Объявляет — TWeakObjectPtr<const UPCGEditorGraph> WeakGraph(Stack.Pop());
132   Объявляет — TAttribute<FText> CrumbText = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&SPCGGraphEditorTitleBar::GetTitleForOneCrumb, WeakGraph));
133   Вызывает BreadcrumbTrail->PushCrumb(CrumbText, { WeakGraph })
```

<a id="sym-586446"></a>

## SPCGGraphEditorTitleBar::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.h, строка 15 · function

```
SPCGGraphEditorTitleBar::SLATE_BEGIN_ARGS(SPCGGraphEditorTitleBar)
```

AST · строки 15–19

```
16 Инициализирует — : _Graph(nullptr) , _Editor()
18 Пустое тело функции.
```

<a id="sym-586447"></a>

## SPCGGraphEditorTitleBar::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.h, строка 20 · prototype

```
SPCGGraphEditorTitleBar::SLATE_ARGUMENT(UPCGEditorGraph *,Graph)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-586448"></a>

## SPCGGraphEditorTitleBar::RebuildBreadcrumbTrail

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.h, строка 34 · prototype

```
void SPCGGraphEditorTitleBar::RebuildBreadcrumbTrail()
```

[Разбор связанной реализации](symbols-0587.md#sym-586445)

<a id="sym-586449"></a>

## SPCGGraphEditorTitleBar::OnBreadcrumbClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.h, строка 35 · prototype

```
void SPCGGraphEditorTitleBar::OnBreadcrumbClicked(const FBreadcrumbItem & Crumb)
```

[Разбор связанной реализации](symbols-0587.md#sym-586444)

<a id="sym-586450"></a>

## SPCGGraphEditorTitleBar::GetTitleForOneCrumb

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphTitleBar.h, строка 37 · prototype

```
FText SPCGGraphEditorTitleBar::GetTitleForOneCrumb(TWeakObjectPtr<const UPCGEditorGraph> InWeakEditorGraph)
```

[Разбор связанной реализации](symbols-0587.md#sym-586442)

<a id="sym-586451"></a>

## PCGExecutionSourceActionWidget::TriggerSelectionUpdate

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 23 · function

```
void PCGExecutionSourceActionWidget::TriggerSelectionUpdate(IPCGGraphExecutionSource * ExecutionSource,FPCGTaskId TaskId)
```

AST · строки 23–55

```
25 Если (!GEditor || !ExecutionSource || TaskId == InvalidPCGTaskId)
27   Завершает вызов без значения
30 Если (IPCGBaseSubsystem* PCGSubsystem = ExecutionSource->GetExecutionState().GetSubsystem())
32   Объявляет — FPCGScheduleGenericParams Params( /*InOperation=*/ [](FPCGContext*) -> bool { TRACE_CPUPROFILER_EVENT_SCOPE(PCGExecutionSourceActionWidget::TriggerSelectionUpdateTask); if (GEditor && GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()) { // Since we might have been moving things around (component wise) we need to force a selection set change, // Which in turn will trigger a component visualizer update. if (UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet()) { SelectionSet->OnChanged().Broadcast(SelectionSet); } } return true; }, /*InExecutionSource= */ ExecutionSource, /*InExecutionDependencies=*/ { TaskId }, /*InDataDependencies=*/ {}, /*bSupportBasePointDataInput=*/ true);
53   Вызывает PCGSubsystem->ScheduleGeneric(Params)
```

<a id="sym-586452"></a>

## PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 34 · function

```
bool PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640102(FPCGContext*)
```

Лямбда AST · строки 34–47

```
33 Захват лямбды — []
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGExecutionSourceActionWidget::TriggerSelectionUpdateTask)
36 Если (GEditor && GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
40   Если (UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet())
42     Вызывает SelectionSet->OnChanged().Broadcast(SelectionSet)
46 Возвращает true
```

<a id="sym-586453"></a>

## PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 49 · function

```
bool{},ExecutionSource, PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640202(FPCGContext*)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-586453)

<a id="sym-586454"></a>

## PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 50 · function

```
bool{},ExecutionSource,{}, PCGExecutionSourceActionWidget::TriggerSelectionUpdate::__anon4b2c03640302(FPCGContext*)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-586454)

<a id="sym-586455"></a>

## SPCGExecutionSourceActionWidget::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 58 · function

```
void SPCGExecutionSourceActionWidget::Construct(const FArguments & InArgs)
```

AST · строки 58–173

```
60 Записывает в ExecutionSources значение InArgs._ExecutionSources.Get()
62 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .OnClicked(this, &SPCGExecutionSourceActionWidget::OnGenerateClicked) .ToolTipText(FText::FromString("Generates graph data. \nCtrl + Click flushes the cache and force generates.")) .Visibility(this, &SPCGExecutionSourceActionWidget::GetGenerateButtonVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 6.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image_Lambda([]() { return FSlateApplication::Get().GetModifierKeys().IsControlDown() ? FPCGEditorStyle::Get().GetBrush("PCG.Command.ForceRegenClearCache") : FPCGEditorStyle::Get().GetBrush("PCG.Command.ForceRegen"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([]() { return FSlateApplication::Get().GetModifierKeys().IsControlDown() ? LOCTEXT("ForceRegenerateButton", "Force Generate") : LOCTEXT("GenerateButton", "Generate"); }) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .OnClicked(this, &SPCGExecutionSourceActionWidget::OnCancelClicked) .Visibility(this, &SPCGExecutionSourceActionWidget::GetCancelButtonVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 6.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Command.StopRegen")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(2.0f, 0.0f) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &SPCGExecutionSourceActionWidget::OnCleanupClicked) .ToolTipText(FText::FromString("Cleans up graph data. \nCtrl + Click purges all generated artifacts tagged as created by PCG.")) .Visibility(this, &SPCGExecutionSourceActionWidget::GetCleanupButtonVisibility) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CleanupButton", "Cleanup")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(2.0f, 0.0f) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &SPCGExecutionSourceActionWidget::OnRefreshClicked) .Visibility(this, &SPCGExecutionSourceActionWidget::GetRefreshButtonVisibility) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RefreshButton", "Refresh")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(2.0f, 0.0f) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &SPCGExecutionSourceActionWidget::OnClearPCGLinkClicked) .Visibility(this, &SPCGExecutionSourceActionWidget::GetClearPCGLinkButtonVisibility) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ClearPCGLinkButton", "Clear PCG Link")) ] ] ]
```

<a id="sym-586456"></a>

## SPCGExecutionSourceActionWidget::Construct::__anon4b2c03640402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 83 · function

```
SPCGExecutionSourceActionWidget::Construct::__anon4b2c03640402()
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает FSlateApplication::Get().GetModifierKeys().IsControlDown() ? FPCGEditorStyle::Get().GetBrush("PCG.Command.ForceRegenClearCache") : FPCGEditorStyle::Get().GetBrush("PCG.Command.ForceRegen")
```

<a id="sym-586457"></a>

## SPCGExecutionSourceActionWidget::Construct::__anon4b2c03640502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 92 · function

```
SPCGExecutionSourceActionWidget::Construct::__anon4b2c03640502()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FSlateApplication::Get().GetModifierKeys().IsControlDown() ? LOCTEXT("ForceRegenerateButton", "Force Generate") : LOCTEXT("GenerateButton", "Generate")
```

<a id="sym-586458"></a>

## SPCGExecutionSourceActionWidget::GetGenerateButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 175 · function

```
EVisibility SPCGExecutionSourceActionWidget::GetGenerateButtonVisibility() const
```

AST · строки 175–187

```
177 Перебор — for (const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
180   Если (ExecutionSource.IsValid() && !ExecutionSource->GetExecutionState().IsGenerating() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
182     Возвращает EVisibility::Visible
186 Возвращает EVisibility::Collapsed
```

<a id="sym-586459"></a>

## SPCGExecutionSourceActionWidget::GetCancelButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 189 · function

```
EVisibility SPCGExecutionSourceActionWidget::GetCancelButtonVisibility() const
```

AST · строки 189–201

```
191 Перебор — for (const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
194   Если (ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().IsGenerating() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
196     Возвращает EVisibility::Visible
200 Возвращает EVisibility::Collapsed
```

<a id="sym-586460"></a>

## SPCGExecutionSourceActionWidget::GetCleanupButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 203 · function

```
EVisibility SPCGExecutionSourceActionWidget::GetCleanupButtonVisibility() const
```

AST · строки 203–215

```
205 Перебор — for (const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
208   Если (ExecutionSource.IsValid() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
210     Возвращает EVisibility::Visible
214 Возвращает EVisibility::Collapsed
```

<a id="sym-586461"></a>

## SPCGExecutionSourceActionWidget::GetRefreshButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 217 · function

```
EVisibility SPCGExecutionSourceActionWidget::GetRefreshButtonVisibility() const
```

AST · строки 217–228

```
219 Перебор — for (const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
221   Если (ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
223     Возвращает EVisibility::Visible
227 Возвращает EVisibility::Collapsed
```

<a id="sym-586462"></a>

## SPCGExecutionSourceActionWidget::GetClearPCGLinkButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 230 · function

```
EVisibility SPCGExecutionSourceActionWidget::GetClearPCGLinkButtonVisibility() const
```

AST · строки 230–245

```
232 Перебор — for (const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
235   Если (UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource.Get()))
237     Если (IsValid(Component) && !Component->IsManagedByRuntimeGenSystem())
239       Возвращает EVisibility::Visible
244 Возвращает EVisibility::Collapsed
```

<a id="sym-586463"></a>

## SPCGExecutionSourceActionWidget::OnGenerateClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 248 · function

```
FReply SPCGExecutionSourceActionWidget::OnGenerateClicked()
```

AST · строки 248–280

```
250 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
251 Объявляет — const bool bIsControlDown = ModifierKeys.IsControlDown();
253 Объявляет — bool bFlushedCache = false;
255 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSourcePtr : ExecutionSources)
257   Объявляет — IPCGGraphExecutionSource* ExecutionSource = ExecutionSourcePtr.Get();
259   Если (ExecutionSource && !ExecutionSource->GetExecutionState().IsGenerating() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
262     Если (bIsControlDown && !bFlushedCache)
264       Если (IPCGBaseSubsystem* PCGSubsystem = ExecutionSource->GetExecutionState().GetSubsystem())
266         Вызывает PCGSubsystem->FlushCache()
267         Записывает в bFlushedCache значение true
271     Объявляет — IPCGGraphExecutionState::FGenerateParams Params;
272     Записывает в Params.bEvenIfAlreadyGenerated значение bIsControlDown
273     Объявляет — FPCGTaskId GenerationTask = ExecutionSource->GetExecutionState().Generate(Params);
275     Вызывает PCGExecutionSourceActionWidget::TriggerSelectionUpdate(ExecutionSource, GenerationTask)
279 Возвращает FReply::Handled()
```

<a id="sym-586464"></a>

## SPCGExecutionSourceActionWidget::OnCancelClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 282 · function

```
FReply SPCGExecutionSourceActionWidget::OnCancelClicked()
```

AST · строки 282–293

```
284 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
286   Если (ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().IsGenerating() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
288     Вызывает ExecutionSource->GetExecutionState().Cancel()
292 Возвращает FReply::Handled()
```

<a id="sym-586465"></a>

## SPCGExecutionSourceActionWidget::OnRefreshClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 295 · function

```
FReply SPCGExecutionSourceActionWidget::OnRefreshClicked()
```

AST · строки 295–311

```
297 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
300   Если (UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource.Get()))
302     Если (IsValid(Component) && Component->IsManagedByRuntimeGenSystem())
305       Вызывает Component->Refresh(EPCGChangeType::Structural | EPCGChangeType::GenerationGrid, /*bCancelExistingRefresh=*/true)
310 Возвращает FReply::Handled()
```

<a id="sym-586466"></a>

## SPCGExecutionSourceActionWidget::OnClearPCGLinkClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 313 · function

```
FReply SPCGExecutionSourceActionWidget::OnClearPCGLinkClicked()
```

AST · строки 313–328

```
315 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
318   Если (UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource.Get()))
320     Если (IsValid(Component) && !Component->IsManagedByRuntimeGenSystem())
322       Вызывает Component->ClearPCGLink()
327 Возвращает FReply::Handled()
```

<a id="sym-586467"></a>

## SPCGExecutionSourceActionWidget::OnCleanupClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGExecutionSourceActionWidget.cpp, строка 330 · function

```
FReply SPCGExecutionSourceActionWidget::OnCleanupClicked()
```

AST · строки 330–356

```
332 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
334   Если (ExecutionSource.IsValid() && !ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
336     Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
338     Объявляет — FPCGTaskId CleanupTaskId = InvalidPCGTaskId;
340     Объявляет — UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource.Get());
341     Если (ModifierKeys.IsControlDown() && Component)
343       Вызывает Component->CleanupLocalDeleteAllGeneratedObjects({})
344       Записывает в CleanupTaskId значение Component->GetCleanupTaskId()
346     Иначе
348       Записывает в CleanupTaskId значение ExecutionSource->GetExecutionState().Cleanup()
351     Вызывает PCGExecutionSourceActionWidget::TriggerSelectionUpdate(ExecutionSource.Get(), CleanupTaskId)
355 Возвращает FReply::Handled()
```

<a id="sym-586468"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FPCGMetadataAttributeGenericViewerDetailCustomization::MakeInstance(TSharedPtr<SPCGMetadataAttributeGenericViewer> Viewer)
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FPCGMetadataAttributeGenericViewerDetailCustomization(Viewer))
```

<a id="sym-586469"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 20 · function

```
void FPCGMetadataAttributeGenericViewerDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–44

```
22 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailBuilder.GetSelectedObjects();
23 Если (Objects.Num() != 1 || !Objects[0].IsValid())
25   Завершает вызов без значения
28 Если (!WeakViewer.IsValid())
30   Завершает вызов без значения
33 Объявляет — FInstancedPropertyBag& Struct = WeakViewer.Pin()->TempStruct;
34 Объявляет — const UPropertyBag* Bag = Struct.GetPropertyBagStruct();
35 Если (!Bag || Bag->GetPropertyDescs().IsEmpty())
37   Завершает вызов без значения
40 Объявляет — const FName PropertyName = Bag->GetPropertyDescs()[0].Name;
42 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("NoCategory"));
43 Вызывает CategoryBuilder.AddExternalStructureProperty(MakeShared<FInstancePropertyBagStructureDataProvider>(Struct), PropertyName)
```

<a id="sym-586470"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::FPCGMetadataAttributeGenericViewerDetailCustomization

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 46 · function

```
FPCGMetadataAttributeGenericViewerDetailCustomization::FPCGMetadataAttributeGenericViewerDetailCustomization(TSharedPtr<SPCGMetadataAttributeGenericViewer> Viewer)
```

AST · строки 46–49

```
47 Инициализирует — : WeakViewer(Viewer)
48 Пустое тело функции.
```

<a id="sym-586471"></a>

## SPCGMetadataAttributeGenericViewer::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 51 · function

```
void SPCGMetadataAttributeGenericViewer::Construct(const FArguments & InArgs)
```

AST · строки 51–78

```
53 Объявляет — FDetailsViewArgs DetailsViewArgs;
54 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
55 Записывает в DetailsViewArgs.bShowHeaders значение false
57 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
58 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
61 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UPCGData::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FPCGMetadataAttributeGenericViewerDetailCustomization::MakeInstance, StaticCastSharedPtr<SPCGMetadataAttributeGenericViewer>(AsShared().ToSharedPtr())))
63 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateLambda([](const FPropertyAndParent& In) { return true; }))
68 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& In) { // Make sure to remove all the properties that are coming from the Data (aka, has an object attached to it). return In.Objects.IsEmpty(); }))
74 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-586472"></a>

## SPCGMetadataAttributeGenericViewer::Construct::__anonba23e8a10102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 64 · function

```
SPCGMetadataAttributeGenericViewer::Construct::__anonba23e8a10102(const FPropertyAndParent& In)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — []
65 Возвращает true
```

<a id="sym-586473"></a>

## SPCGMetadataAttributeGenericViewer::Construct::__anonba23e8a10202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 69 · function

```
SPCGMetadataAttributeGenericViewer::Construct::__anonba23e8a10202(const FPropertyAndParent& In)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — []
71 Возвращает In.Objects.IsEmpty()
```

<a id="sym-586474"></a>

## SPCGMetadataAttributeGenericViewer::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 80 · function

```
void SPCGMetadataAttributeGenericViewer::Refresh()
```

AST · строки 80–98

```
82 Если (DetailsView)
84   Если (Data.IsValid() && Attr)
86     Записывает в TempStruct значение Attr->BuildStructForDebug(EntryKey)
88   Иначе
90     Вызывает TempStruct.Reset()
93   Вызывает DetailsView->SetObject(const_cast<UPCGData*>(Data.Get()), /*bForceRefresh=*/true)
96   Вызывает DetailsView->SetRootExpansionStates(/*bExpand=*/true, /*bRecurse=*/false)
```

<a id="sym-586475"></a>

## SPCGMetadataAttributeGenericViewer::Setup

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.cpp, строка 100 · function

```
void SPCGMetadataAttributeGenericViewer::Setup(TWeakObjectPtr<const UPCGData> InData,const FPCGMetadataAttributeBase * InAttr,PCGMetadataEntryKey InEntryKey)
```

AST · строки 100–106

```
102 Записывает в Data значение InData
103 Записывает в Attr значение InAttr
104 Записывает в EntryKey значение InEntryKey
105 Вызывает Refresh()
```

<a id="sym-586476"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FPCGMetadataAttributeGenericViewerDetailCustomization::MakeInstance(TSharedPtr<SPCGMetadataAttributeGenericViewer> Viewer)
```

[Разбор связанной реализации](symbols-0587.md#sym-586468)

<a id="sym-586477"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 30 · prototype

```
void FPCGMetadataAttributeGenericViewerDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0587.md#sym-586469)

<a id="sym-586478"></a>

## FPCGMetadataAttributeGenericViewerDetailCustomization::FPCGMetadataAttributeGenericViewerDetailCustomization

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 33 · prototype

```
FPCGMetadataAttributeGenericViewerDetailCustomization::FPCGMetadataAttributeGenericViewerDetailCustomization(TSharedPtr<SPCGMetadataAttributeGenericViewer> Viewer)
```

[Разбор связанной реализации](symbols-0587.md#sym-586470)

<a id="sym-586479"></a>

## SPCGMetadataAttributeGenericViewer::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 41 · function

```
SPCGMetadataAttributeGenericViewer::SLATE_BEGIN_ARGS(SPCGMetadataAttributeGenericViewer)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-586480"></a>

## SPCGMetadataAttributeGenericViewer::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 43 · prototype

```
SPCGMetadataAttributeGenericViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-586481"></a>

## SPCGMetadataAttributeGenericViewer::SetEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 49 · function

```
void SPCGMetadataAttributeGenericViewer::SetEditor(TWeakPtr<FPCGEditor> InEditorPtr)
```

Выполняет присваивание EditorPtr из InEditorPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в EditorPtr значение InEditorPtr
```

<a id="sym-586482"></a>

## SPCGMetadataAttributeGenericViewer::GetDetailsView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 52 · function

```
TSharedPtr<IDetailsView> SPCGMetadataAttributeGenericViewer::GetDetailsView() const
```

AST · строки 52–52

```
52 Возвращает DetailsView
```

<a id="sym-586483"></a>

## SPCGMetadataAttributeGenericViewer::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 54 · prototype

```
void SPCGMetadataAttributeGenericViewer::Refresh()
```

[Разбор связанной реализации](symbols-0587.md#sym-586474)

<a id="sym-586484"></a>

## SPCGMetadataAttributeGenericViewer::Setup

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGMetadataAttributeGenericViewer.h, строка 57 · prototype

```
void SPCGMetadataAttributeGenericViewer::Setup(TWeakObjectPtr<const UPCGData> InData,const FPCGMetadataAttributeBase * InAttr,PCGMetadataEntryKey InEntryKey)
```

[Разбор связанной реализации](symbols-0587.md#sym-586475)

Комментарий исходника

```
Controls lock from the editor
```

<a id="sym-586485"></a>

## SPCGShaderTextSearchWidget::SPCGShaderTextSearchWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 14 · function

```
SPCGShaderTextSearchWidget::SPCGShaderTextSearchWidget()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-586486"></a>

## SPCGShaderTextSearchWidget::~SPCGShaderTextSearchWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 18 · function

```
SPCGShaderTextSearchWidget::~SPCGShaderTextSearchWidget()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-586487"></a>

## SPCGShaderTextSearchWidget::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 22 · function

```
void SPCGShaderTextSearchWidget::Construct(const FArguments & InArgs)
```

AST · строки 22–53

```
24 Объявляет — const FSearchBoxStyle& SearchBoxStyle = FPCGEditorStyle::Get().GetWidgetStyle<FSearchBoxStyle>(TEXT("TextEditor.SearchBoxStyle"));
26 Записывает в SearchBox значение SNew(SSearchBox) .HintText(NSLOCTEXT("SearchBox", "HelpHint", "Search For Text")) .Style(&SearchBoxStyle) .OnTextChanged(InArgs._OnTextChanged) .OnTextCommitted(InArgs._OnTextCommitted) .SearchResultData(InArgs._SearchResultData) .SelectAllTextWhenFocused(true) .DelayChangeNotificationsWhileTyping(true) .MinDesiredWidth(200) .OnSearch(InArgs._OnResultNavigationButtonClicked)
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(6.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SearchBox.ToSharedRef() ] ] ]
```

<a id="sym-586488"></a>

## SPCGShaderTextSearchWidget::FocusSearchBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 55 · function

```
void SPCGShaderTextSearchWidget::FocusSearchBox() const
```

AST · строки 55–58

```
57 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-586489"></a>

## SPCGShaderTextSearchWidget::TriggerSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 60 · function

```
void SPCGShaderTextSearchWidget::TriggerSearch(const FText & InNewSearchText) const
```

AST · строки 60–93

```
62 Вызывает FocusSearchBox()
65 Объявляет — FString SingleLineString = InNewSearchText.ToString();
67 Вызывает SingleLineString.GetCharArray().RemoveAll([&](const TCHAR InChar) -> bool { if (InChar != 0) { const bool bIsCharAllowed = !FChar::IsLinebreak(InChar); return !bIsCharAllowed; } return false; })
78 Объявляет — FText SingleLineSearchText = FText::FromString(SingleLineString);
81 Вызывает SearchBox->SetText(FText::GetEmpty())
83 Если (InNewSearchText.IsEmpty())
85   Вызывает SearchBox->SetText(LastSearchedText)
87 Иначе
89   Вызывает SearchBox->SetText(SingleLineSearchText)
92 Вызывает SearchBox->SelectAllText()
```

<a id="sym-586490"></a>

## SPCGShaderTextSearchWidget::TriggerSearch::__anon8d055bd30102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 68 · function

```
bool SPCGShaderTextSearchWidget::TriggerSearch::__anon8d055bd30102(const TCHAR InChar)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — [&]
69 Если (InChar != 0)
71   Объявляет — const bool bIsCharAllowed = !FChar::IsLinebreak(InChar);
72   Возвращает !bIsCharAllowed
74 Возвращает false
```

<a id="sym-586491"></a>

## SPCGShaderTextSearchWidget::ClearSearchText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.cpp, строка 95 · function

```
void SPCGShaderTextSearchWidget::ClearSearchText()
```

AST · строки 95–101

```
99 Записывает в LastSearchedText значение SearchBox->GetText()
100 Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-586492"></a>

## SPCGShaderTextSearchWidget::SPCGShaderTextSearchWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 19 · prototype

```
SPCGShaderTextSearchWidget::SPCGShaderTextSearchWidget()
```

[Разбор связанной реализации](symbols-0587.md#sym-586485)

<a id="sym-586493"></a>

## SPCGShaderTextSearchWidget::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 22 · function

```
SPCGShaderTextSearchWidget::SLATE_BEGIN_ARGS(SPCGShaderTextSearchWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-586494"></a>

## SPCGShaderTextSearchWidget::SLATE_EVENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 24 · prototype

```
SPCGShaderTextSearchWidget::SLATE_EVENT(FOnTextChanged,OnTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked whenever the text changes
```

<a id="sym-586495"></a>

## SPCGShaderTextSearchWidget::FocusSearchBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 41 · prototype

```
void SPCGShaderTextSearchWidget::FocusSearchBox() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586488)

<a id="sym-586496"></a>

## SPCGShaderTextSearchWidget::TriggerSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 43 · prototype

```
void SPCGShaderTextSearchWidget::TriggerSearch(const FText & InNewSearchText) const
```

[Разбор связанной реализации](symbols-0587.md#sym-586489)

<a id="sym-586497"></a>

## SPCGShaderTextSearchWidget::ClearSearchText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGShaderTextSearchWidget.h, строка 45 · prototype

```
void SPCGShaderTextSearchWidget::ClearSearchText()
```

[Разбор связанной реализации](symbols-0587.md#sym-586491)

<a id="sym-586498"></a>

## SPCGTextureSliceSelector::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.cpp, строка 17 · function

```
void SPCGTextureSliceSelector::Construct(const FArguments & InArgs)
```

AST · строки 17–77

```
19 Записывает в WeakData значение InArgs._WeakData
20 Записывает в WeakMaterial значение InArgs._WeakMaterial
21 Записывает в ViewportClient значение InArgs._ViewportClient
22 Записывает в CurrentSlice значение 0
24 Если (const UPCGTexture2DArrayData* Data = WeakData.Get())
26   Записывает в ResourceType значение Data->GetResourceType()
27   Записывает в ArraySize значение FMath::Max(1, static_cast<int32>(Data->GetArraySize()))
30 Если (ArraySize <= 1)
32   Вызывает SetVisibility(EVisibility::Collapsed)
33   Операция — ChildSlot[SNullWidget::NullWidget]
34   Завершает вызов без значения
37 Объявляет — const int32 MaxSlice = ArraySize - 1;
39 Операция — ChildSlot .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 6.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("SliceLabel", "Slice")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(56.0f) [ SNew(SSpinBox<int32>) .MinValue(0) .MaxValue(MaxSlice) .MinSliderValue(0) .MaxSliderValue(MaxSlice) .Value(CurrentSlice) .OnValueChanged(this, &SPCGTextureSliceSelector::OnSliceValueChanged) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("SliceMaxFormat", "/ {0}"), FText::AsNumber(MaxSlice))) ] ]
```

<a id="sym-586499"></a>

## SPCGTextureSliceSelector::OnSliceValueChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.cpp, строка 79 · function

```
void SPCGTextureSliceSelector::OnSliceValueChanged(int32 NewSlice)
```

AST · строки 79–89

```
81 Объявляет — const int32 ClampedSlice = FMath::Clamp(NewSlice, 0, FMath::Max(0, ArraySize - 1));
83 Если (ClampedSlice == CurrentSlice)
85   Завершает вызов без значения
88 Вызывает ApplySlice(ClampedSlice)
```

<a id="sym-586500"></a>

## SPCGTextureSliceSelector::ApplySlice

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.cpp, строка 91 · function

```
void SPCGTextureSliceSelector::ApplySlice(int32 NewSlice)
```

AST · строки 91–128

```
93 Объявляет — UMaterialInstanceDynamic* Material = WeakMaterial.Get();
94 Если (!Material)
96   Завершает вызов без значения
99 Если (ResourceType == EPCGTextureResourceType::TextureObject)
101   Вызывает Material->SetScalarParameterValue(FName(TEXT("SliceIndex")), static_cast<float>(NewSlice))
103 Иначе
103   Если (ResourceType == EPCGTextureResourceType::ExportedTexture)
105     Объявляет — const UPCGTexture2DArrayData* Data = WeakData.Get();
106     Если (!Data)
108       Завершает вызов без значения
111     Объявляет — FPCGVisualizationTexture2DParams VisParams;
112     Записывает в VisParams.TextureRHI значение Data->GetRHI()
113     Записывает в VisParams.Resolution значение Data->GetResolution()
114     Записывает в VisParams.SliceIndex значение static_cast<uint16>(NewSlice)
116     Объявляет — UPCGVisualizationTexture2D* NewWrapper = UPCGVisualizationTexture2D::Create(VisParams);
117     Вызывает CurrentWrapper.Reset(NewWrapper)
119     Вызывает Material->SetTextureParameterValue(FName(TEXT("DebugTexture")), NewWrapper)
122 Записывает в CurrentSlice значение NewSlice
124 Если (ViewportClient)
126   Вызывает ViewportClient->Invalidate()
```

<a id="sym-586501"></a>

## SPCGTextureSliceSelector::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.h, строка 20 · function

```
SPCGTextureSliceSelector::SLATE_BEGIN_ARGS(SPCGTextureSliceSelector)
```

AST · строки 20–22

```
21 Инициализирует — : _ViewportClient(nullptr)
22 Пустое тело функции.
```

<a id="sym-586502"></a>

## SPCGTextureSliceSelector::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.h, строка 23 · prototype

```
SPCGTextureSliceSelector::SLATE_ARGUMENT(TWeakObjectPtr<const UPCGTexture2DArrayData>,WeakData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-586503"></a>

## SPCGTextureSliceSelector::OnSliceValueChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.h, строка 31 · prototype

```
void SPCGTextureSliceSelector::OnSliceValueChanged(int32 NewSlice)
```

[Разбор связанной реализации](symbols-0587.md#sym-586499)

<a id="sym-586504"></a>

## SPCGTextureSliceSelector::ApplySlice

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGTextureSliceSelector.h, строка 32 · prototype

```
void SPCGTextureSliceSelector::ApplySlice(int32 NewSlice)
```

[Разбор связанной реализации](symbols-0587.md#sym-586500)

<a id="sym-586505"></a>

## UPCGBuilderSettings::UPCGBuilderSettings

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGBuilderSettings.cpp, строка 7 · function

```
UPCGBuilderSettings::UPCGBuilderSettings()
```

Передаёт управление EditingModes.Add с аргументами EPCGEditorDirtyMode::LoadAsPreview. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает EditingModes.Add(EPCGEditorDirtyMode::LoadAsPreview)
```

<a id="sym-586506"></a>

## UPCGBuilderSettings::UPCGBuilderSettings

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGBuilderSettings.h, строка 19 · prototype

```
UPCGBuilderSettings::UPCGBuilderSettings()
```

[Разбор связанной реализации](symbols-0587.md#sym-586505)

<a id="sym-586507"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPCGWorldPartitionBuilder,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-586508"></a>

## FPCGWorldPartitionBuilder::GenerateComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 50 · prototype

```
bool FPCGWorldPartitionBuilder::GenerateComponents(TArray<TWeakObjectPtr<UPCGComponent>> & Components,UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,const TMap<UPCGComponent *,UPCGComponent * > & InTaskDependencies,TSet<FString> & InOutDeletedActorPackages,bool & bOutGenerationErrors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586575)

Комментарий исходника

```
Generate the given components. Optionally generate only one component at a time with a wait on async processes after each. Optionally apply given filter to select components.
```

<a id="sym-586509"></a>

## FPCGWorldPartitionBuilder::GenerateComponent

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 53 · prototype

```
FPCGTaskId FPCGWorldPartitionBuilder::GenerateComponent(UPCGComponent * InComponent,UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,FPCGTaskId InTaskDependency)
```

[Разбор связанной реализации](symbols-0587.md#sym-586583)

Комментарий исходника

```
Generate a component. Applies correct editing mode if necessary.
```

<a id="sym-586510"></a>

## FPCGWorldPartitionBuilder::GroupComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 56 · prototype

```
TArray<TArray<TWeakObjectPtr<UPCGComponent>>> FPCGWorldPartitionBuilder::GroupComponentsToGenerate(const TArray<TWeakObjectPtr<UPCGComponent>> & InComponentsToGenerate,const FPCGWorldPartitionBuilderArgs & InArgs)
```

[Разбор связанной реализации](symbols-0587.md#sym-586580)

Комментарий исходника

```
Groups components into buckets to generate in order
```

<a id="sym-586511"></a>

## FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 59 · prototype

```
void FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0587.md#sym-586584)

Комментарий исходника

```
Waits for background activity to be quiet.
```

<a id="sym-586512"></a>

## FPCGWorldPartitionBuilder::Build

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 62 · prototype

```
bool FPCGWorldPartitionBuilder::Build(UWorld * InWorld,const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0587.md#sym-586609)

Комментарий исходника

```
Runs builder on current editor world.
```

<a id="sym-586513"></a>

## FPCGWorldPartitionBuilder::LoadPartitionedActorDependencies

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 65 · prototype

```
void FPCGWorldPartitionBuilder::LoadPartitionedActorDependencies(UWorld * InWorld,TSet<FWorldPartitionReference> & OutLoadedActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586613)

Комментарий исходника

```
Load Actors this Partition Actor depends on : Original Component Actor and Generated Managed Actors
```

<a id="sym-586514"></a>

## FPCGWorldPartitionBuilder::CreatePartitionedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 68 · prototype

```
bool FPCGWorldPartitionBuilder::CreatePartitionedActors(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<UPCGComponent>,FWorldPartitionReference> & InOutPartitionedComponents)
```

[Разбор связанной реализации](symbols-0587.md#sym-586614)

Комментарий исходника

```
Creates missing Partitioned Actors with the original components
```

<a id="sym-586515"></a>

## FPCGWorldPartitionBuilder::UpdatePartitionedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 71 · prototype

```
bool FPCGWorldPartitionBuilder::UpdatePartitionedActors(UWorld * InWorld,const TMap<TSoftObjectPtr<UPCGComponent>,FWorldPartitionReference> & InPartitionedComponents,TSet<FString> & InOutDeletedActorPackages)
```

[Разбор связанной реализации](symbols-0587.md#sym-586616)

Комментарий исходника

```
Update mappings to loaded Partitioned Actors
```

<a id="sym-586516"></a>

## FPCGWorldPartitionBuilder::CollectComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 74 · prototype

```
void FPCGWorldPartitionBuilder::CollectComponentsToGenerate(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TFunctionRef<bool (const UPCGComponent *)> ComponentFilter,TArray<TWeakObjectPtr<UPCGComponent>> & OutComponents)
```

[Разбор связанной реализации](symbols-0587.md#sym-586621)

Комментарий исходника

```
Grab all original PCG components in world, applying given filter.
```

<a id="sym-586517"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 77 · prototype

```
void FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,const TArray<TWeakObjectPtr<UPCGComponent>> & InComponentsToGenerate,TArray<UPCGComponent * > & OutAdditionalComponentsToGenerate,TMap<UPCGComponent *,UPCGComponent * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0587.md#sym-586617)

Комментарий исходника

```
Grab all sub grid PCG components to generate based on the current collected list
```

<a id="sym-586518"></a>

## FPCGWorldPartitionBuilder::ResetPackageDirtyFlags

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 80 · prototype

```
void FPCGWorldPartitionBuilder::ResetPackageDirtyFlags()
```

[Разбор связанной реализации](symbols-0587.md#sym-586591)

Комментарий исходника

```
Reset loaded package dirty flags
```

<a id="sym-586519"></a>

## FPCGWorldPartitionBuilder::GetActorPathFromComponentPtr

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 83 · prototype

```
FSoftObjectPath FPCGWorldPartitionBuilder::GetActorPathFromComponentPtr(TSoftObjectPtr<UPCGComponent> InComponentPtr)
```

[Разбор связанной реализации](symbols-0587.md#sym-586612)

Комментарий исходника

```
Extract an Actor Object Path from a PCG Component Soft Object Ptr
```

<a id="sym-586520"></a>

## FPCGWorldPartitionBuilder::GetDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 86 · prototype

```
TArray<UPackage * > FPCGWorldPartitionBuilder::GetDirtyPackages(const UWorld * InWorld,const TSet<FString> & AllowedAssetPackages)
```

[Разбор связанной реализации](symbols-0587.md#sym-586606)

Комментарий исходника

```
Get the list of Dirty packages
```

<a id="sym-586521"></a>

## FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 89 · prototype

```
void FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(UWorld * InWorld,bool bDisable)
```

[Разбор связанной реализации](symbols-0587.md#sym-586587)

Комментарий исходника

```
Set if Partition Actor creation should be disabled for world
```

<a id="sym-586522"></a>

## FPCGWorldPartitionBuilder::ExpandLoadedBoundsIfNeeded

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 92 · prototype

```
TUniquePtr<IWorldPartitionActorLoaderInterface::ILoaderAdapter> FPCGWorldPartitionBuilder::ExpandLoadedBoundsIfNeeded(UWorld * InWorld,const FBox & InCurrentBounds,const FBox & InNewBounds,const FString & InLoaderName)
```

[Разбор связанной реализации](symbols-0587.md#sym-586588)

Комментарий исходника

```
Expand Loaded Bounds if needed
```

<a id="sym-586523"></a>

## FPCGWorldPartitionBuilder::GetGenerationGridSizes

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 95 · prototype

```
void FPCGWorldPartitionBuilder::GetGenerationGridSizes(const UPCGGraph * InGraph,const APCGWorldActor * InWorldActor,PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded)
```

[Разбор связанной реализации](symbols-0587.md#sym-586589)

Комментарий исходника

```
Get Grid Size information for a given graph and cache it for future calls
```

<a id="sym-586524"></a>

## FPCGWorldPartitionBuilder::WaitOnGraphExecutor

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 98 · prototype

```
void FPCGWorldPartitionBuilder::WaitOnGraphExecutor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0587.md#sym-586590)

Комментарий исходника

```
Returns when GraphExecutor is done running
```

<a id="sym-586525"></a>

## FPCGWorldPartitionBuilder::SetDisableClearResults

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 101 · prototype

```
void FPCGWorldPartitionBuilder::SetDisableClearResults(UPCGSubsystem * InSubsystem,bool bInDisableClearResults)
```

[Разбор связанной реализации](symbols-0587.md#sym-586592)

Комментарий исходника

```
Allows to temporarly disable the clearing of results
```

<a id="sym-586526"></a>

## FPCGWorldPartitionBuilder::GetRevertableActorsFromComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 103 · prototype

```
void FPCGWorldPartitionBuilder::GetRevertableActorsFromComponents(TArray<TWeakObjectPtr<UPCGComponent>> InComponentsToGenerate,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586596)

<a id="sym-586527"></a>

## FPCGWorldPartitionBuilder::GetRevertablePartitionActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 104 · prototype

```
void FPCGWorldPartitionBuilder::GetRevertablePartitionActors(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586597)

<a id="sym-586528"></a>

## FPCGWorldPartitionBuilder::GetRevertableActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 105 · prototype

```
void FPCGWorldPartitionBuilder::GetRevertableActorsFromDirtyPackages(TArray<UPackage * > InDirtyPackages,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586598)

<a id="sym-586529"></a>

## FPCGWorldPartitionBuilder::RevertUnchangedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 106 · prototype

```
void FPCGWorldPartitionBuilder::RevertUnchangedActors(TArray<UPackage * > & InOutDirtyPackages,const FPCGWorldPartitionBuilderArgs & InArgs,const TMap<TSoftObjectPtr<AActor>,FPCGCrc> & InRevertableActors,TSet<TSoftObjectPtr<AActor>> & InOutRevertedActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586599)

<a id="sym-586530"></a>

## FPCGWorldPartitionBuilder::IsActorRevertable

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 107 · prototype

```
bool FPCGWorldPartitionBuilder::IsActorRevertable(AActor * InActor,const FPCGWorldPartitionBuilderArgs & InArgs,FPCGCrc & OutCrc)
```

[Разбор связанной реализации](symbols-0587.md#sym-586593)

<a id="sym-586531"></a>

## FPCGWorldPartitionBuilder::LogRevertedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 108 · prototype

```
void FPCGWorldPartitionBuilder::LogRevertedActors(const TSet<TSoftObjectPtr<AActor>> & InRevertedActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586601)

<a id="sym-586532"></a>

## FPCGWorldPartitionBuilder::GetModifiedAndNewActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 110 · prototype

```
void FPCGWorldPartitionBuilder::GetModifiedAndNewActorsFromDirtyPackages(const TArray<UPackage * > & InDirtyPackages,TArray<AActor * > & OutModifiedActors,TArray<AActor * > & OutNewActors)
```

[Разбор связанной реализации](symbols-0587.md#sym-586600)

<a id="sym-586533"></a>

## FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 111 · prototype

```
void FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages(const TArray<UPackage * > & InDirtyPackages)
```

[Разбор связанной реализации](symbols-0587.md#sym-586602)

<a id="sym-586534"></a>

## FPCGWorldPartitionBuilder::SetChainedDispatchToLocalComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 113 · prototype

```
void FPCGWorldPartitionBuilder::SetChainedDispatchToLocalComponents(UWorld * InWorld,bool bInChainedDispatch)
```

[Разбор связанной реализации](symbols-0587.md#sym-586603)

<a id="sym-586535"></a>

## FPCGWorldPartitionBuilder::UpdateEditingMode

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 115 · prototype

```
void FPCGWorldPartitionBuilder::UpdateEditingMode(UPCGComponent * InComponent,bool bForce=false)
```

[Разбор связанной реализации](symbols-0587.md#sym-586604)

<a id="sym-586536"></a>

## FPCGWorldPartitionBuilder::GetPCGBuilderVolumeBounds

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 117 · prototype

```
FBox FPCGWorldPartitionBuilder::GetPCGBuilderVolumeBounds(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0587.md#sym-586605)

<a id="sym-586537"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 119 · prototype

```
void FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal(UPCGSubsystem * InPCGSubsystem,int32 InGridSizeIndex,const PCGHiGenGrid::FSizeArray & InGridSizes,UPCGComponent * InOriginalComponent,APCGPartitionActor * InPartitionActor,TArray<UPCGComponent * > & OutAdditionalComponentsToGenerate,TMap<UPCGComponent *,UPCGComponent * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0587.md#sym-586619)

<a id="sym-586538"></a>

## PCGWorldPartitionBuilder::__anonfa2656a50102

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 148 · function

```
PCGWorldPartitionBuilder::__anonfa2656a50102(const TArray<FString>& Args)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Вызывает FPCGWorldPartitionBuilder::Build(GEditor ? GEditor->GetEditorWorldContext().World() : nullptr, Args)
```

<a id="sym-586539"></a>

## FPCGDetectDirtyPackageInScope::FPCGDetectDirtyPackageInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 155 · function

```
FPCGDetectDirtyPackageInScope::FPCGDetectDirtyPackageInScope()
```

Передаёт управление UPackage::PackageDirtyStateChangedEvent.AddRaw с аргументами this, &FPCGDetectDirtyPackageInScope::HandleDirtyPackage. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &FPCGDetectDirtyPackageInScope::HandleDirtyPackage)
```

<a id="sym-586540"></a>

## FPCGDetectDirtyPackageInScope::~FPCGDetectDirtyPackageInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 160 · function

```
FPCGDetectDirtyPackageInScope::~FPCGDetectDirtyPackageInScope()
```

Передаёт управление UPackage::PackageDirtyStateChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
```

<a id="sym-586541"></a>

## FPCGDetectDirtyPackageInScope::AnyDirtyPackage

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 165 · function

```
bool FPCGDetectDirtyPackageInScope::AnyDirtyPackage()
```

AST · строки 165–165

```
165 Возвращает bAnyDirtyPackage
```

<a id="sym-586542"></a>

## FPCGDetectDirtyPackageInScope::HandleDirtyPackage

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 168 · function

```
void FPCGDetectDirtyPackageInScope::HandleDirtyPackage(UPackage * InPackage)
```

Выполняет присваивание bAnyDirtyPackage из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в bAnyDirtyPackage значение true
```

<a id="sym-586543"></a>

## FPCGDetectDeletedActorInScope::FPCGDetectDeletedActorInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 180 · function

```
FPCGDetectDeletedActorInScope::FPCGDetectDeletedActorInScope(UWorld * InWorld,TSet<FString> & InDeletedActorPackages)
```

AST · строки 180–184

```
181 Инициализирует — : World(InWorld), DeletedActorPackages(InDeletedActorPackages)
183 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FPCGDetectDeletedActorInScope::HandleDeletedActor)
```

<a id="sym-586544"></a>

## FPCGDetectDeletedActorInScope::~FPCGDetectDeletedActorInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 186 · function

```
FPCGDetectDeletedActorInScope::~FPCGDetectDeletedActorInScope()
```

AST · строки 186–189

```
188 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-586545"></a>

## FPCGDetectDeletedActorInScope::HandleDeletedActor

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 192 · function

```
void FPCGDetectDeletedActorInScope::HandleDeletedActor(AActor * InActor)
```

AST · строки 192–207

```
194 Если (InActor && InActor->IsPackageExternal())
196   Если (UPackage* ActorPackage = InActor->GetPackage())
198     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Actor '%ls' deleted, package '%ls' added to delete list.", *InActor->GetName(), *ActorPackage->GetName())
203     Вызывает World->GetWorldPartition()->OnPackageDeleted(ActorPackage)
204     Вызывает DeletedActorPackages.Add(ActorPackage->GetName())
```

<a id="sym-586546"></a>

## FPCGDetectErrorsInScope::FPCGDetectErrorsInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 216 · function

```
FPCGDetectErrorsInScope::FPCGDetectErrorsInScope()
```

AST · строки 216–222

```
218 Если (GLog)
220   Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-586547"></a>

## FPCGDetectErrorsInScope::~FPCGDetectErrorsInScope

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 224 · function

```
FPCGDetectErrorsInScope::~FPCGDetectErrorsInScope()
```

AST · строки 224–230

```
226 Если (GLog)
228   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-586548"></a>

## FPCGDetectErrorsInScope::IsMemoryOnly

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 233 · function

```
bool FPCGDetectErrorsInScope::IsMemoryOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-586549"></a>

## FPCGDetectErrorsInScope::CanBeUsedOnMultipleThreads

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 234 · function

```
bool FPCGDetectErrorsInScope::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-586550"></a>

## FPCGDetectErrorsInScope::CanBeUsedOnAnyThread

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 235 · function

```
bool FPCGDetectErrorsInScope::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–235

```
235 Возвращает true
```

<a id="sym-586551"></a>

## FPCGDetectErrorsInScope::Serialize

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 236 · function

```
void FPCGDetectErrorsInScope::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 236–242

```
238 Если (Verbosity <= ELogVerbosity::Error)
240   Записывает в bErrorOccurred значение true
```

<a id="sym-586552"></a>

## FPCGDetectErrorsInScope::GetErrorOccurred

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 245 · function

```
bool FPCGDetectErrorsInScope::GetErrorOccurred() const
```

AST · строки 245–245

```
245 Возвращает bErrorOccurred
```

<a id="sym-586553"></a>

## FPCGDisableClearResults::FPCGDisableClearResults

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 254 · function

```
FPCGDisableClearResults::FPCGDisableClearResults(UWorld * InWorld)
```

AST · строки 254–262

```
256 Записывает в Subsystem значение UWorld::GetSubsystem<UPCGSubsystem>(InWorld)
258 Если (Subsystem)
260   Вызывает FPCGWorldPartitionBuilder::SetDisableClearResults(Subsystem, true)
```

<a id="sym-586554"></a>

## FPCGDisableClearResults::~FPCGDisableClearResults

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 264 · function

```
FPCGDisableClearResults::~FPCGDisableClearResults()
```

AST · строки 264–270

```
266 Если (Subsystem)
268   Вызывает FPCGWorldPartitionBuilder::SetDisableClearResults(Subsystem, false)
```

<a id="sym-586555"></a>

## FPCGWorldPartitionBuilderArgs::InitializeFrom

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 275 · function

```
bool FPCGWorldPartitionBuilderArgs::InitializeFrom(const FPCGWorldPartitionCommandlineArgs & CommandlineArgs,FPCGWorldPartitionBuilderArgs & OutArgs)
```

AST · строки 275–458

```
277 Объявляет — FPCGWorldPartitionBuilderArgs BuilderArgs;
278 Объявляет — TSoftObjectPtr<UPCGBuilderSettings> SettingsPath = CommandlineArgs.SettingAsset.IsSet() ? CommandlineArgs.SettingAsset.GetValue() : GetDefault<UPCGEditorProjectSettings>()->DefaultBuilderSetting;
280 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Initialize Builder Args")
282 Объявляет — bool bUsingBuilderSettings = false;
284 Если (SettingsPath.IsValid() || SettingsPath.IsPending())
286   Если (UPCGBuilderSettings* BuilderSettings = Cast<UPCGBuilderSettings>(SettingsPath.LoadSynchronous()))
288     Записывает в BuilderArgs.bGenerateEditingModeLoadAsPreviewComponents значение BuilderSettings->EditingModes.Contains(EPCGEditorDirtyMode::LoadAsPreview)
289     Записывает в BuilderArgs.bGenerateEditingModeNormalComponents значение BuilderSettings->EditingModes.Contains(EPCGEditorDirtyMode::Normal)
290     Записывает в BuilderArgs.bGenerateEditingModePreviewComponents значение BuilderSettings->EditingModes.Contains(EPCGEditorDirtyMode::Preview)
291     Записывает в BuilderArgs.bIgnoreGenerationErrors значение BuilderSettings->bIgnoreGenerationErrors
292     Записывает в BuilderArgs.bOneComponentAtATime значение BuilderSettings->bOneComponentAtATime || BuilderSettings->bRevertUnchangedActors
293     Записывает в BuilderArgs.IncludeActorIDs значение BuilderSettings->FilterByActorNames
294     Записывает в BuilderArgs.IncludeGraphs значение BuilderSettings->Graphs
295     Записывает в BuilderArgs.bIterativeCellLoading значение BuilderSettings->bIterativeCellLoading
296     Записывает в BuilderArgs.IterativeCellSize значение BuilderSettings->IterativeCellSize
297     Записывает в BuilderArgs.bLoadEditorOnlyDataLayers значение BuilderSettings->bLoadEditorOnlyDataLayers
298     Записывает в BuilderArgs.bLoadActivatedRuntimeDataLayers значение BuilderSettings->bLoadActivatedRuntimeDataLayers
299     Записывает в BuilderArgs.IncludedDataLayers значение BuilderSettings->IncludedDataLayers
300     Записывает в BuilderArgs.ExcludedDataLayers значение BuilderSettings->ExcludedDataLayers
301     Записывает в BuilderArgs.bRevertUnchangedActors значение BuilderSettings->bRevertUnchangedActors
302     Записывает в BuilderArgs.OutputsToIgnoreForRevert значение BuilderSettings->OutputsToIgnoreForRevert
304     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Loaded PCGBuilderSettings '%ls'", *SettingsPath.ToString())
305     Записывает в bUsingBuilderSettings значение true
307   Иначе
309     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Error, "Failed to load PCGBuilderSettings '%ls'", *SettingsPath.ToString())
310     Возвращает false
314 Если (!bUsingBuilderSettings)
316   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Not using any PCGBuilderSettings")
320 Объявляет — const TCHAR* FromCommandline = TEXT("Commandline");
321 Объявляет — const TCHAR* FromDefault = bUsingBuilderSettings ? TEXT("PCGBuilderSettings") : TEXT("Default");
324 Объявляет — bool bFromCommandline = CommandlineArgs.bGenerateEditingModeLoadAsPreviewComponents.IsSet();
325 Если (bFromCommandline)
327   Записывает в BuilderArgs.bGenerateEditingModeLoadAsPreviewComponents значение CommandlineArgs.bGenerateEditingModeLoadAsPreviewComponents.GetValue()
330 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bGenerateEditingModeLoadAsPreviewComponents : '%d' (%ls)", BuilderArgs.bGenerateEditingModeLoadAsPreviewComponents ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
335 Записывает в bFromCommandline значение CommandlineArgs.bGenerateEditingModeNormalComponents.IsSet()
336 Если (bFromCommandline)
338   Записывает в BuilderArgs.bGenerateEditingModeNormalComponents значение CommandlineArgs.bGenerateEditingModeNormalComponents.GetValue()
341 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bGenerateEditingModeNormalComponents : '%d' (%ls)", BuilderArgs.bGenerateEditingModeNormalComponents ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
346 Записывает в bFromCommandline значение CommandlineArgs.bGenerateEditingModePreviewComponents.IsSet()
347 Если (bFromCommandline)
349   Записывает в BuilderArgs.bGenerateEditingModePreviewComponents значение CommandlineArgs.bGenerateEditingModePreviewComponents.GetValue()
352 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bGenerateEditingModePreviewComponents : '%d' (%ls)", BuilderArgs.bGenerateEditingModePreviewComponents ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
358 Записывает в bFromCommandline значение CommandlineArgs.bOneComponentAtATime.IsSet()
359 Если (bFromCommandline)
361   Записывает в BuilderArgs.bOneComponentAtATime значение CommandlineArgs.bOneComponentAtATime.GetValue()
364 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bOneComponentAtATime : '%d' (%ls)", BuilderArgs.bOneComponentAtATime ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
369 Записывает в bFromCommandline значение CommandlineArgs.bIgnoreGenerationErrors.IsSet()
370 Если (bFromCommandline)
372   Записывает в BuilderArgs.bIgnoreGenerationErrors значение CommandlineArgs.bIgnoreGenerationErrors.GetValue()
375 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bIgnoreGenerationErrors : '%d' (%ls)", BuilderArgs.bIgnoreGenerationErrors ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
380 Записывает в bFromCommandline значение CommandlineArgs.IncludeActorIDs.IsSet()
381 Если (bFromCommandline)
383   Записывает в BuilderArgs.IncludeActorIDs значение CommandlineArgs.IncludeActorIDs.GetValue()
386 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "IncludeActorIDs : '%ls' (%ls)", BuilderArgs.IncludeActorIDs.IsEmpty() ? TEXT("None") : *FString::Join(BuilderArgs.IncludeActorIDs, TEXT(",")), bFromCommandline ? FromCommandline : FromDefault)
391 Записывает в bFromCommandline значение CommandlineArgs.IncludeGraphNames.IsSet()
392 Если (bFromCommandline)
395   Вызывает BuilderArgs.IncludeGraphs.Empty()
396   Записывает в BuilderArgs.IncludeGraphNames значение CommandlineArgs.IncludeGraphNames.GetValue()
399 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "IncludeGraphNames : '%ls' (%ls)", BuilderArgs.IncludeGraphNames.IsEmpty() ? TEXT("None") : *FString::Join(BuilderArgs.IncludeGraphNames, TEXT(",")), bFromCommandline ? FromCommandline : TEXT("Default"))
403 Объявляет — TArray<FString> GraphsToString;
404 Вызывает Algo::Transform(BuilderArgs.IncludeGraphs, GraphsToString, [](const TSoftObjectPtr<UPCGGraphInterface>& Graph) { return Graph.ToString(); })
406 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "IncludeGraphs '%ls' (%ls)", GraphsToString.IsEmpty() ? TEXT("None") : *FString::Join(GraphsToString, TEXT(",")), FromDefault)
411 Записывает в bFromCommandline значение CommandlineArgs.bIterativeCellLoading.IsSet()
412 Если (bFromCommandline)
414   Записывает в BuilderArgs.bIterativeCellLoading значение CommandlineArgs.bIterativeCellLoading.GetValue()
417 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bIterativeCellLoading : '%d' (%ls)", BuilderArgs.bIterativeCellLoading ? 1 : 0, bFromCommandline ? FromCommandline : FromDefault)
422 Записывает в bFromCommandline значение CommandlineArgs.IterativeCellSize.IsSet()
423 Если (bFromCommandline)
425   Записывает в BuilderArgs.IterativeCellSize значение CommandlineArgs.IterativeCellSize.GetValue()
428 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "IterativeCellSize : '%d' (%ls)", BuilderArgs.IterativeCellSize, bFromCommandline ? FromCommandline : FromDefault)
433 Объявляет — TArray<FString> DataLayersToString;
434 Вызывает Algo::Transform(BuilderArgs.IncludedDataLayers, DataLayersToString, [](const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset) { return DataLayerAsset.ToString(); })
436 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "IncludedDataLayers '%ls' (%ls)", DataLayersToString.IsEmpty() ? TEXT("None") : *FString::Join(DataLayersToString, TEXT(",")), FromDefault)
440 Вызывает DataLayersToString.Empty()
441 Вызывает Algo::Transform(BuilderArgs.ExcludedDataLayers, DataLayersToString, [](const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset) { return DataLayerAsset.ToString(); })
443 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "ExcludedDataLayers '%ls' (%ls)", DataLayersToString.IsEmpty() ? TEXT("None") : *FString::Join(DataLayersToString, TEXT(",")), FromDefault)
448 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "bRevertUnchangedActors '%d' (%ls)", BuilderArgs.bRevertUnchangedActors ? 1 : 0, FromDefault)
452 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "OutputsToIgnoreForRevert '%ls' (%ls)", BuilderArgs.OutputsToIgnoreForRevert.IsEmpty() ? TEXT("None") : *FString::Join(BuilderArgs.OutputsToIgnoreForRevert, TEXT(",")), FromDefault)
456 Записывает в OutArgs значение BuilderArgs
457 Возвращает true
```

<a id="sym-586556"></a>

## FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50202

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 404 · function

```
FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50202(const TSoftObjectPtr<UPCGGraphInterface>& Graph)
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — []
404 Возвращает Graph.ToString()
```

<a id="sym-586557"></a>

## FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50302

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 434 · function

```
FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50302(const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — []
434 Возвращает DataLayerAsset.ToString()
```

<a id="sym-586558"></a>

## FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50402

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 441 · function

```
FPCGWorldPartitionBuilderArgs::InitializeFrom::__anonfa2656a50402(const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — []
441 Возвращает DataLayerAsset.ToString()
```

<a id="sym-586559"></a>

## UPCGWorldPartitionBuilder::UPCGWorldPartitionBuilder

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 460 · function

```
UPCGWorldPartitionBuilder::UPCGWorldPartitionBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 460–529

```
461 Инициализирует — : Super(ObjectInitializer)
463 Если (!HasAnyFlags(RF_ClassDefaultObject))
465   Объявляет — auto GetBoolParam = [this](const FString& ParamName, TOptional<bool>& OutOptionalParam) { const FString ParamNameAssignment = ParamName + "="; bool bParamValue; if (HasParam(ParamName)) { OutOptionalParam = true; } else if (FParse::Bool(*GetBuilderArgs(), *ParamNameAssignment, bParamValue)) { OutOptionalParam = bParamValue; } };
479   Вызывает GetBoolParam("GenerateComponentEditingModeLoadAsPreview", CommandlineArgs.bGenerateEditingModeLoadAsPreviewComponents)
480   Вызывает GetBoolParam("GenerateComponentEditingModeNormal", CommandlineArgs.bGenerateEditingModeNormalComponents)
481   Вызывает GetBoolParam("GenerateComponentEditingModePreview", CommandlineArgs.bGenerateEditingModePreviewComponents)
482   Вызывает GetBoolParam("OneComponentAtATime", CommandlineArgs.bOneComponentAtATime)
483   Вызывает GetBoolParam("IgnoreGenerationErrors", CommandlineArgs.bIgnoreGenerationErrors)
484   Вызывает GetBoolParam("IterativeCellLoading", CommandlineArgs.bIterativeCellLoading)
486   Объявляет — FString IncludeGraphNamesValue;
487   Если (GetParamValue("IncludeGraphNames=", IncludeGraphNamesValue))
489     Объявляет — TArray<FString> IncludeGraphNameStrings;
490     Если (!IncludeGraphNamesValue.IsEmpty())
492       Вызывает IncludeGraphNamesValue.ParseIntoArray(IncludeGraphNameStrings, TEXT(";"), true)
494     Записывает в CommandlineArgs.IncludeGraphNames значение IncludeGraphNameStrings
497   Объявляет — FString IncludeActorIDsValue;
498   Если (GetParamValue("IncludeActorIDs=", IncludeActorIDsValue))
500     Объявляет — TArray<FString> IncludeActorIDStrings;
501     Если (!IncludeActorIDsValue.IsEmpty())
503       Вызывает IncludeActorIDsValue.ParseIntoArray(IncludeActorIDStrings, TEXT(";"), true)
505     Записывает в CommandlineArgs.IncludeActorIDs значение IncludeActorIDStrings
508   Объявляет — FString SettingAsset;
509   Если (GetParamValue("PCGBuilderSettings=", SettingAsset) && !SettingAsset.IsEmpty())
511     Записывает в CommandlineArgs.SettingAsset значение TSoftObjectPtr<UPCGBuilderSettings>(FSoftObjectPath(SettingAsset))
514   Объявляет — int32 ParamIterativeCellSize = 25600;
515   Если (GetParamValue("IterativeCellSize=", ParamIterativeCellSize))
517     Объявляет — const int32 MinIterativeCellSize = 12800;
518     Объявляет — const int32 MaxIterativeCellSize = FMath::Max(MinIterativeCellSize, ParamIterativeCellSize);
519     Если (MaxIterativeCellSize == ParamIterativeCellSize)
521       Записывает в CommandlineArgs.IterativeCellSize значение ParamIterativeCellSize
523     Иначе
525       Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "Minimum value for 'IterativeCellSize' is %d", MinIterativeCellSize)
```

<a id="sym-586560"></a>

## UPCGWorldPartitionBuilder::UPCGWorldPartitionBuilder::__anonfa2656a50502

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 466 · function

```
UPCGWorldPartitionBuilder::UPCGWorldPartitionBuilder::__anonfa2656a50502(const FString& ParamName, TOptional<bool>& OutOptionalParam)
```

Лямбда AST · строки 466–477

```
465 Захват лямбды — [this]
467 Объявляет — const FString ParamNameAssignment = ParamName + "=";
468 Объявляет — bool bParamValue;
469 Если (HasParam(ParamName))
471   Записывает в OutOptionalParam значение true
473 Иначе
473   Если (FParse::Bool(*GetBuilderArgs(), *ParamNameAssignment, bParamValue))
475     Записывает в OutOptionalParam значение bParamValue
```

<a id="sym-586561"></a>

## UPCGWorldPartitionBuilderHelper::AddAssetToSubmitAllowList

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 531 · function

```
void UPCGWorldPartitionBuilderHelper::AddAssetToSubmitAllowList(const TSoftObjectPtr<UObject> & InPath)
```

AST · строки 531–537

```
533 Цикл — for (TObjectIterator<UPCGWorldPartitionBuilder> It; It; ++It)
535   Вызывает It->AddAssetToSubmitAllowList(InPath)
```

<a id="sym-586562"></a>

## UPCGWorldPartitionBuilder::AddAssetToSubmitAllowList

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 539 · function

```
void UPCGWorldPartitionBuilder::AddAssetToSubmitAllowList(const TSoftObjectPtr<UObject> & InPath)
```

AST · строки 539–543

```
541 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Added Asset to Submit Allow List: '%ls'", *InPath.ToString())
542 Вызывает AllowedAssetPackages.Add(InPath.GetLongPackageName())
```

<a id="sym-586563"></a>

## UPCGWorldPartitionBuilder::PreWorldInitialization

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 545 · function

```
bool UPCGWorldPartitionBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 545–556

```
547 Если (!Super::PreWorldInitialization(World, PackageHelper))
549   Возвращает false
553 Вызывает FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(World, /*bDisable=*/true)
555 Возвращает true
```

<a id="sym-586564"></a>

## UPCGWorldPartitionBuilder::PreRun

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 558 · function

```
bool UPCGWorldPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 558–609

```
560 Если (!Super::PreRun(World, PackageHelper))
562   Возвращает false
565 Если (!FPCGWorldPartitionBuilderArgs::InitializeFrom(CommandlineArgs, Args))
567   Возвращает false
570 Вызывает FPCGWorldPartitionBuilder::SetChainedDispatchToLocalComponents(World, Args.bRevertUnchangedActors)
572 Вызывает RevertableActors.Empty()
573 Вызывает RevertedActors.Empty()
576 Вызывает AllowedAssetPackages.Empty()
579 Записывает в IterativeCellSize значение Args.IterativeCellSize
582 Обновляет Args.bIterativeCellLoading операцией &= с World->IsPartitionedWorld()
586 Записывает в bLoadNonDynamicDataLayers значение Args.bLoadEditorOnlyDataLayers
587 Записывает в bIncludeInitiallyActivatedRuntimeDataLayers значение Args.bLoadActivatedRuntimeDataLayers
589 Вызывает IncludedDataLayers.Append(Args.IncludedDataLayers)
590 Вызывает ExcludedDataLayers.Append(Args.ExcludedDataLayers)
592 Если (GetLoadingMode() == ELoadingMode::IterativeCells2D)
594   Объявляет — FBox PCGBuilderVolumeBounds = FPCGWorldPartitionBuilder::GetPCGBuilderVolumeBounds(World);
595   Если (PCGBuilderVolumeBounds.IsValid)
597     Записывает в IterativeWorldBounds значение PCGBuilderVolumeBounds
601   Записывает в PreviousProviderName значение ISourceControlModule::Get().GetProvider().GetName()
602   Если (PreviousProviderName != NAME_None)
604     Вызывает ISourceControlModule::Get().SetProvider(NAME_None)
608 Возвращает true
```

<a id="sym-586565"></a>

## UPCGWorldPartitionBuilder::RunInternal

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 611 · function

```
bool UPCGWorldPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 611–629

```
613 Если (!ensure(GEngine) || !ensure(World))
615   Возвращает false
619 Вызывает FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses(World)
621 Если (GetLoadingMode() == ELoadingMode::EntireWorld)
623   Возвращает RunEntireWorld(World, PackageHelper)
625 Иначе
627   Возвращает RunPerCell(World, InCellInfo, PackageHelper)
```

<a id="sym-586566"></a>

## UPCGWorldPartitionBuilder::RunEntireWorld

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 631 · function

```
bool UPCGWorldPartitionBuilder::RunEntireWorld(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 631–707

```
635 Объявляет — TArray<TWeakObjectPtr<UPCGComponent>> ComponentsToGenerate;
637 Объявляет — auto ComponentFilter = [](const UPCGComponent* InComponent) { // Skip LCs, rely on original component to generate everything. return !InComponent->IsLocalComponent(); };
643 Вызывает FPCGWorldPartitionBuilder::CollectComponentsToGenerate(World, Args, ComponentFilter, ComponentsToGenerate)
647 Вызывает FPCGWorldPartitionBuilder::ResetPackageDirtyFlags()
651 Вызывает FPCGWorldPartitionBuilder::GetRevertableActorsFromComponents(ComponentsToGenerate, Args, RevertableActors)
652 Вызывает FPCGWorldPartitionBuilder::GetRevertablePartitionActors(World, Args, RevertableActors)
655 Вызывает FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(World, /*bDisable=*/false)
656 Вызывает FPCGWorldPartitionBuilder::CreatePartitionedActors(World, Args, PartitionedComponents)
659 Объявляет — TSet<FString> DeletedActorPackages;
660 Вызывает FPCGWorldPartitionBuilder::UpdatePartitionedActors(World, PartitionedComponents, DeletedActorPackages)
663 Объявляет — bool bGeneratedAnyComponent = false;
665 Объявляет — TArray<TArray<TWeakObjectPtr<UPCGComponent>>> GroupsToGenerate = FPCGWorldPartitionBuilder::GroupComponentsToGenerate(ComponentsToGenerate, Args);
666 Перебор — for (TArray<TWeakObjectPtr<UPCGComponent>>& GroupToGenerate : GroupsToGenerate)
668   Объявляет — bool bErrorsOccurred = false;
669   Обновляет bGeneratedAnyComponent операцией |= с FPCGWorldPartitionBuilder::GenerateComponents(GroupToGenerate, World, Args, TMap<UPCGComponent*, UPCGComponent*>(), DeletedActorPackages, bErrorsOccurred)
670   Обновляет bErrorOccurredWhileGenerating операцией |= с bErrorsOccurred
674 Объявляет — TArray<UPackage*> DirtyPackages;
676 Если (bGeneratedAnyComponent)
679   Вызывает FPCGWorldPartitionBuilder::WaitOnGraphExecutor(World)
681   Записывает в DirtyPackages значение FPCGWorldPartitionBuilder::GetDirtyPackages(World, AllowedAssetPackages)
685 Вызывает FPCGWorldPartitionBuilder::RevertUnchangedActors(DirtyPackages, Args, RevertableActors, RevertedActors)
687 Если (!bGeneratedAnyComponent)
689   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "No components found to generate. No packages will be saved.")
691 Иначе
691   Если (DirtyPackages.IsEmpty())
693     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "At least one component was generated but no additional packages were dirtied.")
695   Иначе
697     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Generation complete, %d packages dirtied.", DirtyPackages.Num())
700 Если (!bGeneratedAnyComponent)
702   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Dirty package detection and save skipped due to trivial run")
703   Возвращает !bErrorOccurredWhileGenerating
706 Возвращает SaveEntireWorldPackages(World, PackageHelper, MoveTemp(DirtyPackages), MoveTemp(DeletedActorPackages))
```

<a id="sym-586567"></a>

## UPCGWorldPartitionBuilder::RunEntireWorld::__anonfa2656a50602

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 638 · function

```
UPCGWorldPartitionBuilder::RunEntireWorld::__anonfa2656a50602(const UPCGComponent* InComponent)
```

Лямбда AST · строки 638–641

```
637 Захват лямбды — []
640 Возвращает !InComponent->IsLocalComponent()
```

<a id="sym-586568"></a>

## UPCGWorldPartitionBuilder::SaveEntireWorldPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 709 · function

```
bool UPCGWorldPartitionBuilder::SaveEntireWorldPackages(UWorld * World,FPackageSourceControlHelper & PackageHelper,TArray<UPackage * > DirtyPackages,TSet<FString> DeletedActorPackages)
```

AST · строки 709–792

```
712 Если (bErrorOccurredWhileGenerating)
714   Если (!Args.bIgnoreGenerationErrors)
716     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Dirty package detection and save skipped due to errors during generation.")
718     Возвращает !bErrorOccurredWhileGenerating
720   Иначе
722     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Generation errors ignored, dirty packages will be saved.")
729 Объявляет — TArray<UPackage*> PackagesToDelete;
730 Объявляет — TArray<UPackage*> PackagesToSave;
732 Цикл — for (int i = DirtyPackages.Num() - 1; i >= 0; --i)
734   Если (UPackage* DirtyPackage = DirtyPackages[i])
736     Если (UPackage::IsEmptyPackage(DirtyPackage))
738       Вызывает PackagesToDelete.Add(DirtyPackage)
740     Иначе
742       Вызывает PackagesToSave.Add(DirtyPackage)
744       Если (DirtyPackage->HasAnyPackageFlags(PKG_NewlyCreated))
746         Операция — ++NumNewPackages
748       Иначе
750         Операция — ++NumModifiedPackages
755     Вызывает DeletedActorPackages.Remove(DirtyPackage->GetName())
760 Вызывает FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages(DirtyPackages)
763 Записывает в NumDeletedPackages значение DeletedActorPackages.Num() + PackagesToDelete.Num()
765 Если (!SavePackages(PackagesToSave, PackageHelper))
767   Возвращает false
771 Если (!PackagesToDelete.IsEmpty())
773   Если (!PackageHelper.Delete(PackagesToDelete))
775     Возвращает false
780 Если (!DeletedActorPackages.IsEmpty())
782   Вызывает PackageHelper.Delete(DeletedActorPackages.Array())
785 Объявляет — TArray<FString> FilesToSubmit;
786 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(DirtyPackages))
787 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(PackagesToDelete))
788 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(DeletedActorPackages.Array()))
790 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Generated PCG components for world '%s'"), *World->GetName());
791 Возвращает OnFilesModified(FilesToSubmit, ChangeDescription)
```

<a id="sym-586569"></a>

## UPCGWorldPartitionBuilder::RunPerCell

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 794 · function

```
bool UPCGWorldPartitionBuilder::RunPerCell(UWorld * InWorld,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST с фрагментами · строки 794–971

```
796 Операция — ON_SCOPE_EXIT { // Since we are potentially releasing actor references when exiting the RunPerCell call it is important to run a GC so that actors can be properly unloaded (and may be reloaded in another Cell) FWorldPartitionHelpers::DoCollectGarbage()
801 Вызывает FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(InWorld, /*bDisable=*/true)
```

<a id="sym-586570"></a>

## UPCGWorldPartitionBuilder::RunPerCell::__anonfa2656a50702

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 832 · function

```
UPCGWorldPartitionBuilder::RunPerCell::__anonfa2656a50702(const UPCGComponent* InComponent)
```

Лямбда AST · строки 832–888

```
831 Захват лямбды — [&InCellInfo, &ExpandedBounds, PCGSubsystem, this]
833 Если (GeneratedComponents.Contains(InComponent))
835   Возвращает false
838 Объявляет — bool bCheckBoundsCenter = true;
839 Если (InComponent->IsPartitioned())
841   Объявляет — bool bHasUnbounded = false;
842   Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
843   Вызывает FPCGWorldPartitionBuilder::GetGenerationGridSizes(InComponent->GetGraph(), PCGSubsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded)
845   Если (!bHasUnbounded)
847     Возвращает false
852   Записывает в bCheckBoundsCenter значение false
856 Если (APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(InComponent->GetOwner()))
858   Объявляет — UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(InComponent);
859   Вызывает check(OriginalComponent)
862   Объявляет — bool bHasUnbounded = false;
863   Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
864   Вызывает FPCGWorldPartitionBuilder::GetGenerationGridSizes(OriginalComponent->GetGraph(), PCGSubsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded)
867   Если (GridSizes.IsEmpty() || PartitionActor->GetPCGGridSize() != GridSizes[0])
869     Возвращает false
874 Объявляет — const FBox ActorBounds = PCGHelpers::GetActorBounds(InComponent->GetOwner());
875 Если (bCheckBoundsCenter && !InCellInfo.Bounds.IsInsideOrOnXY(ActorBounds.GetCenter()))
877   Возвращает false
881 Объявляет — FBox ActorXYBounds(FVector(ActorBounds.Min.X, ActorBounds.Min.Y, ExpandedBounds.Min.Z), FVector(ActorBounds.Max.X, ActorBounds.Max.Y, ExpandedBounds.Max.Z));
882 Обновляет ExpandedBounds операцией += с ActorXYBounds
885 Вызывает GeneratedComponents.Add(TSoftObjectPtr<const UPCGComponent>(InComponent))
887 Возвращает true
```

<a id="sym-586571"></a>

## UPCGWorldPartitionBuilder::RunPerCell::__anonfa2656a50802

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 898 · function

```
UPCGWorldPartitionBuilder::RunPerCell::__anonfa2656a50802(const TWeakObjectPtr<UPCGComponent>& WeakComponentA, const TWeakObjectPtr<UPCGComponent>& WeakComponentB)
```

Лямбда AST · строки 898–911

```
897 Захват лямбды — []
899 Объявляет — UPCGComponent* ComponentA = WeakComponentA.Get();
900 Вызывает check(ComponentA)
901 Объявляет — UPCGComponent* ComponentB = WeakComponentB.Get();
902 Вызывает check(ComponentB)
904 Если (ComponentA->IsPartitioned() == ComponentB->IsPartitioned())
907   Возвращает WeakComponentA.GetWeakPtrTypeHash() < WeakComponentB.GetWeakPtrTypeHash()
910 Возвращает ComponentA->IsPartitioned()
```

<a id="sym-586572"></a>

## UPCGWorldPartitionBuilder::PostRun

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 973 · function

```
bool UPCGWorldPartitionBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 973–1055

```
975 Вызывает FPCGWorldPartitionBuilder::LogRevertedActors(RevertedActors)
978 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "PostRun: Final package changes: %d new, %d modified, %d deleted, %d unchanged.", NumNewPackages, NumModifiedPackages , NumDeletedPackages, RevertedActors.Num())
980 Вызывает FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(World, /*bDisable=*/false)
982 Если (GetLoadingMode() == ELoadingMode::EntireWorld)
984   Вызывает PartitionedComponents.Empty()
985   Возвращает true
989 Если (PreviousProviderName.IsNone())
991   Возвращает true
995 Вызывает ISourceControlModule::Get().SetProvider(PreviousProviderName)
996 Объявляет — ISourceControlProvider::FInitResult InitResult = ISourceControlModule::Get().GetProvider().Init(ISourceControlProvider::EInitFlags::AttemptConnection);
997 Если (!InitResult.bIsAvailable)
999   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Error, "Failed to initialize source control provider.")
1000   Возвращает false
1004 Если (DeletedPackageNames.Num() > 0)
1006   Объявляет — TArray<FString> FilesToDelete;
1007   Вызывает FilesToDelete.Reserve(DeletedPackageNames.Num())
1008   Вызывает Algo::Transform(DeletedPackageNames, FilesToDelete, [](const FString& PackageName) { return SourceControlHelpers::PackageFilename(PackageName); })
1009   Если (!SourceControlHelpers::MarkFilesForDelete(FilesToDelete))
1011     Возвращает false
1015 Объявляет — TArray<FString> PackagesToCheckout;
1016 Объявляет — TArray<FString> PackagesToAdd;
1017 Объявляет — TArray<FString> PackageNames;
1018 Вызывает PackageNames.Reserve(NewPackageNames.Num() + ModifiedPackageNames.Num())
1019 Вызывает PackageNames.Append(NewPackageNames.Array())
1020 Вызывает PackageNames.Append(ModifiedPackageNames.Array())
1022 Если (!PackageHelper.GetDesiredStatesForModification(PackageNames, PackagesToCheckout, PackagesToAdd))
1024   Возвращает false
1028 Если (PackagesToCheckout.Num() > 0)
1030   Если (!PackageHelper.Checkout(PackagesToCheckout))
1032     Возвращает false
1037 Если (PackagesToAdd.Num() > 0)
1039   Если (!PackageHelper.AddToSourceControl(PackagesToAdd))
1041     Возвращает false
1046 Вызывает PartitionedComponents.Empty()
1048 Объявляет — TArray<FString> FilesToSubmit;
1049 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(DeletedPackageNames.Array()))
1050 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(PackagesToCheckout))
1051 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(PackagesToAdd))
1053 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Generated PCG components for world '%s'"), *World->GetName());
1054 Возвращает OnFilesModified(FilesToSubmit, ChangeDescription)
```

<a id="sym-586573"></a>

## UPCGWorldPartitionBuilder::PostRun::__anonfa2656a50902

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1008 · function

```
UPCGWorldPartitionBuilder::PostRun::__anonfa2656a50902(const FString& PackageName)
```

Лямбда AST · строки 1008–1008

```
1008 Захват лямбды — []
1008 Возвращает SourceControlHelpers::PackageFilename(PackageName)
```

<a id="sym-586574"></a>

## UPCGWorldPartitionBuilder::SavePerCellPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1057 · function

```
bool UPCGWorldPartitionBuilder::SavePerCellPackages(UWorld * InWorld,FPackageSourceControlHelper & PackageHelper,TSet<FString> CellDeletedPackages)
```

AST · строки 1057–1130

```
1059 Объявляет — TArray<UPackage*> DirtyPackages = FPCGWorldPartitionBuilder::GetDirtyPackages(InWorld, AllowedAssetPackages);
1060 Объявляет — TArray<UPackage*> PackagesToDelete;
1061 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
1063 Объявляет — uint32 CellNewPackageCount = 0;
1064 Объявляет — uint32 CellModifiedPackageCount = 0;
1065 Объявляет — uint32 CellDeletedPackageCount = 0;
1068 Вызывает FPCGWorldPartitionBuilder::RevertUnchangedActors(DirtyPackages, Args, RevertableActors, RevertedActors)
1070 Цикл — for (int i = DirtyPackages.Num() - 1; i >= 0; --i)
1072   Если (UPackage* DirtyPackage = DirtyPackages[i])
1074     Объявляет — const FString PackageName = DirtyPackage->GetName();
1075     Если (UPackage::IsEmptyPackage(DirtyPackage))
1077       Вызывает DeletedPackageNames.Add(PackageName)
1079       Вызывает PackagesToDelete.Add(DirtyPackage)
1081       Вызывает DirtyPackages.RemoveAtSwap(i)
1083       Операция — CellDeletedPackageCount++
1085     Иначе
1085       Если (DirtyPackage->HasAnyPackageFlags(PKG_NewlyCreated))
1087         Вызывает NewPackageNames.Add(PackageName)
1089         Операция — CellNewPackageCount++
1091       Иначе
1091         Если (!NewPackageNames.Contains(PackageName))
1093           Вызывает ModifiedPackageNames.Add(PackageName)
1095           Операция — CellModifiedPackageCount++
1098     Вызывает CellDeletedPackages.Remove(*PackageName)
1103 Обновляет NumNewPackages операцией += с CellNewPackageCount
1104 Обновляет NumModifiedPackages операцией += с CellModifiedPackageCount
1105 Обновляет NumDeletedPackages операцией += с CellDeletedPackageCount
1108 Вызывает FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages(DirtyPackages)
1111 Если (PackagesToDelete.Num() > 0 && !PackageHelper.Delete(PackagesToDelete))
1113   Возвращает false
1117 Если (CellDeletedPackages.Num() > 0 && !PackageHelper.Delete(CellDeletedPackages.Array()))
1119   Возвращает false
1123 Если (DirtyPackages.Num() > 0 && !SavePackages(DirtyPackages, PackageHelper))
1125   Возвращает false
1128 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Cell package changes: %d modified, %d new, %d deleted.", CellModifiedPackageCount, CellNewPackageCount, CellDeletedPackageCount)
1129 Возвращает true
```

<a id="sym-586575"></a>

## FPCGWorldPartitionBuilder::GenerateComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1132 · function

```
bool FPCGWorldPartitionBuilder::GenerateComponents(TArray<TWeakObjectPtr<UPCGComponent>> & Components,UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,const TMap<UPCGComponent *,UPCGComponent * > & InTaskDependencies,TSet<FString> & InOutDeletedActorPackages,bool & bOutGenerationErrors)
```

AST · строки 1132–1235

```
1140 Если (!InArgs.bOneComponentAtATime)
1142   Вызывает FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses(InWorld)
1145 Объявляет — const FPCGDetectErrorsInScope DetectErrors;
1147 Объявляет — auto WaitForComponentGeneration = [InWorld](const UPCGComponent* InComponent) { UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Completing generation on PCG component on actor '%ls' label '%ls', graph '%ls'", *InComponent->GetOwner()->GetName(), *InComponent->GetOwner()->GetActorNameOrLabel(), *InComponent->GetGraph()->GetName()); while (InComponent->IsGenerating()) { FWorldPartitionHelpers::FakeEngineTick(InWorld); } // Can be useful to let some things flush/update after generation. FWorldPartitionHelpers::FakeEngineTick(InWorld); };
1164 Объявляет — FPCGDetectDeletedActorInScope DeletedActorScope(InWorld, InOutDeletedActorPackages);
1166 Объявляет — TMap<TObjectKey<UPCGComponent>, FPCGTaskId> GeneratedComponents;
1175 Объявляет — const FPCGDisableClearResults DisableClearResults(InWorld);
1177 Объявляет — TArray<UPCGComponent*> ValidComponents;
1178 Вызывает Algo::TransformIf(Components, ValidComponents, [](const TWeakObjectPtr<UPCGComponent>& InWeakComponent) { return InWeakComponent.IsValid(); }, [](const TWeakObjectPtr<UPCGComponent>& InWeakComponent) { return InWeakComponent.Get(); })
1188 Вызывает ValidComponents.Sort([](const UPCGComponent& ComponentA, const UPCGComponent& ComponentB) { return ComponentA.GetPathName() < ComponentB.GetPathName(); })
1193 Перебор — for (UPCGComponent* Component : ValidComponents)
1195   Объявляет — FPCGTaskId TaskIdDependency = InvalidPCGTaskId;
1196   Если (const UPCGComponent* const* TaskDependency = InTaskDependencies.Find(Component))
1198     Если (FPCGTaskId* TaskIdDependencyPtr = GeneratedComponents.Find(*TaskDependency))
1200       Записывает в TaskIdDependency значение *TaskIdDependencyPtr
1204   Объявляет — FPCGTaskId GenerateTaskId = FPCGWorldPartitionBuilder::GenerateComponent(Component, InWorld, InArgs, TaskIdDependency);
1205   Если (GenerateTaskId != InvalidPCGTaskId)
1207     Вызывает GeneratedComponents.Add(Component, GenerateTaskId)
1210   Если (InArgs.bOneComponentAtATime)
1212     Вызывает WaitForComponentGeneration(Component)
1217 Если (!InArgs.bOneComponentAtATime)
1219   Перебор — for (const auto& KeyValuePair : GeneratedComponents)
1221     Если (const UPCGComponent* Component = KeyValuePair.Key.ResolveObjectPtr())
1223       Вызывает WaitForComponentGeneration(Component)
1225     Иначе
1227       Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "GeneratedComponent reference lost, abandoning.")
1232 Записывает в bOutGenerationErrors значение DetectErrors.GetErrorOccurred()
1234 Возвращает !GeneratedComponents.IsEmpty()
```

<a id="sym-586576"></a>

## FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50a02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1148 · function

```
FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50a02(const UPCGComponent* InComponent)
```

Лямбда AST · строки 1148–1161

```
1147 Захват лямбды — [InWorld]
1149 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Completing generation on PCG component on actor '%ls' label '%ls', graph '%ls'", *InComponent->GetOwner()->GetName(), *InComponent->GetOwner()->GetActorNameOrLabel(), *InComponent->GetGraph()->GetName())
1154 Цикл с условием — while (InComponent->IsGenerating())
1156   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1160 Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
```

<a id="sym-586577"></a>

## FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50b02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1180 · function

```
FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50b02(const TWeakObjectPtr<UPCGComponent>& InWeakComponent)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — []
1181 Возвращает InWeakComponent.IsValid()
```

<a id="sym-586578"></a>

## FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50c02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1184 · function

```
FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50c02(const TWeakObjectPtr<UPCGComponent>& InWeakComponent)
```

Лямбда AST · строки 1184–1186

```
1183 Захват лямбды — []
1185 Возвращает InWeakComponent.Get()
```

<a id="sym-586579"></a>

## FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50d02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1189 · function

```
FPCGWorldPartitionBuilder::GenerateComponents::__anonfa2656a50d02(const UPCGComponent& ComponentA, const UPCGComponent& ComponentB)
```

Лямбда AST · строки 1189–1191

```
1188 Захват лямбды — []
1190 Возвращает ComponentA.GetPathName() < ComponentB.GetPathName()
```

<a id="sym-586580"></a>

## FPCGWorldPartitionBuilder::GroupComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1237 · function

```
TArray<TArray<TWeakObjectPtr<UPCGComponent>>> FPCGWorldPartitionBuilder::GroupComponentsToGenerate(const TArray<TWeakObjectPtr<UPCGComponent>> & InComponentsToGenerate,const FPCGWorldPartitionBuilderArgs & InArgs)
```

AST · строки 1237–1283

```
1239 Объявляет — TArray<TArray<TWeakObjectPtr<UPCGComponent>>> GroupsToGenerate;
1241 Если (!InArgs.IncludeGraphNames.IsEmpty())
1243   Перебор — for (const FString& IncludeGraphName : InArgs.IncludeGraphNames)
1245     Объявляет — TArray<TWeakObjectPtr<UPCGComponent>> ComponentsForGraph;
1246     Вызывает Algo::CopyIf(InComponentsToGenerate, ComponentsForGraph, [IncludeGraphName](TWeakObjectPtr<UPCGComponent> InComponent) { if (UPCGComponent* PCGComponent = InComponent.Get()) { return PCGComponent->GetGraph() && PCGComponent->GetGraph()->GetName() == IncludeGraphName; } return false; })
1256     Вызывает GroupsToGenerate.Add(MoveTemp(ComponentsForGraph))
1259 Иначе
1259   Если (!InArgs.IncludeGraphs.IsEmpty())
1261     Перебор — for (const TSoftObjectPtr<UPCGGraphInterface>& IncludeGraph : InArgs.IncludeGraphs)
1263       Объявляет — TArray<TWeakObjectPtr<UPCGComponent>> ComponentsForGraph;
1264       Вызывает Algo::CopyIf(InComponentsToGenerate, ComponentsForGraph, [&IncludeGraph](TWeakObjectPtr<UPCGComponent> InComponent) { if (UPCGComponent* PCGComponent = InComponent.Get()) { return TSoftObjectPtr<UPCGGraphInterface>(PCGComponent->GetGraph()) == IncludeGraph; } return false; })
1274       Вызывает GroupsToGenerate.Add(MoveTemp(ComponentsForGraph))
1277   Иначе
1279     Вызывает GroupsToGenerate.Add(InComponentsToGenerate)
1282 Возвращает GroupsToGenerate
```

<a id="sym-586581"></a>

## FPCGWorldPartitionBuilder::GroupComponentsToGenerate::__anonfa2656a50e02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1247 · function

```
FPCGWorldPartitionBuilder::GroupComponentsToGenerate::__anonfa2656a50e02(TWeakObjectPtr<UPCGComponent> InComponent)
```

Лямбда AST · строки 1247–1254

```
1246 Захват лямбды — [IncludeGraphName]
1248 Если (UPCGComponent* PCGComponent = InComponent.Get())
1250   Возвращает PCGComponent->GetGraph() && PCGComponent->GetGraph()->GetName() == IncludeGraphName
1253 Возвращает false
```

<a id="sym-586582"></a>

## FPCGWorldPartitionBuilder::GroupComponentsToGenerate::__anonfa2656a50f02

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1265 · function

```
FPCGWorldPartitionBuilder::GroupComponentsToGenerate::__anonfa2656a50f02(TWeakObjectPtr<UPCGComponent> InComponent)
```

Лямбда AST · строки 1265–1272

```
1264 Захват лямбды — [&IncludeGraph]
1266 Если (UPCGComponent* PCGComponent = InComponent.Get())
1268   Возвращает TSoftObjectPtr<UPCGGraphInterface>(PCGComponent->GetGraph()) == IncludeGraph
1271 Возвращает false
```

<a id="sym-586583"></a>

## FPCGWorldPartitionBuilder::GenerateComponent

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1285 · function

```
FPCGTaskId FPCGWorldPartitionBuilder::GenerateComponent(UPCGComponent * InComponent,UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,FPCGTaskId InTaskDependency)
```

AST · строки 1285–1336

```
1288 Если (!ensure(InComponent) || !ensure(InComponent->GetGraph()))
1290   Возвращает InvalidPCGTaskId
1293 Вызывает ensure(InComponent->bActivated)
1294 Вызывает ensure(!InComponent->IsManagedByRuntimeGenSystem())
1299 Вызывает FPCGWorldPartitionBuilder::UpdateEditingMode(InComponent, /*bForce=*/true)
1302 Объявляет — FPCGTaskId GenerateTask = InvalidPCGTaskId;
1305 Если (InArgs.bIterativeCellLoading && InComponent->IsPartitioned())
1307   Записывает в GenerateTask значение InComponent->GenerateLocalGetTaskId(EPCGComponentGenerationTrigger::GenerateOnDemand, /*bForce=*/true, PCGHiGenGrid::UnboundedGridSize())
1309 Иначе
1309   Если (InTaskDependency != InvalidPCGTaskId)
1311     Записывает в GenerateTask значение InComponent->GenerateLocalGetTaskId(EPCGComponentGenerationTrigger::GenerateOnDemand, /*bForce=*/true, PCGHiGenGrid::UninitializedGridSize(), { InTaskDependency })
1313   Иначе
1315     Записывает в GenerateTask значение InComponent->GenerateLocalGetTaskId(/*bForce=*/true)
1318 Если (GenerateTask == InvalidPCGTaskId)
1320   Если (ensure(InComponent->GetOwner()))
1322     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "Scheduling generate task failed for PCG Component on actor '%ls' label '%ls' graph '%ls'.", *InComponent->GetOwner()->GetName(), *InComponent->GetOwner()->GetActorNameOrLabel(), *InComponent->GetGraph()->GetName())
1327   Иначе
1329     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "Scheduling generate task failed for PCG Component with no owner. Component '%ls' graph '%ls'.", *InComponent->GetName(), *InComponent->GetGraph()->GetName())
1335 Возвращает GenerateTask
```

<a id="sym-586584"></a>

## FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1338 · function

```
void FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses(UWorld * InWorld)
```

AST · строки 1338–1365

```
1340 Вызывает InWorld->BlockTillLevelStreamingCompleted()
1343 Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1346 Объявляет — bool bActorsStable = false;
1347 Объявляет — FDelegateHandle ActorAddedHandle = GEngine->OnLevelActorAdded().AddLambda([&bActorsStable](AActor* InActor) { bActorsStable = false; });
1348 Объявляет — FDelegateHandle ActorDeletedHandle = GEngine->OnLevelActorDeleted().AddLambda([&bActorsStable](AActor* InActor) { bActorsStable = false; });
1350 Цикл с условием — while (!bActorsStable)
1352   Записывает в bActorsStable значение true
1353   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1356 Вызывает GEngine->OnLevelActorAdded().Remove(ActorAddedHandle)
1357 Вызывает GEngine->OnLevelActorDeleted().Remove(ActorDeletedHandle)
1361 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
1364 Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
```

<a id="sym-586585"></a>

## FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses::__anonfa2656a51002

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1347 · function

```
FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses::__anonfa2656a51002(AActor* InActor)
```

Лямбда AST · строки 1347–1347

```
1347 Захват лямбды — [&bActorsStable]
1347 Записывает в bActorsStable значение false
```

<a id="sym-586586"></a>

## FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses::__anonfa2656a51102

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1348 · function

```
FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses::__anonfa2656a51102(AActor* InActor)
```

Лямбда AST · строки 1348–1348

```
1348 Захват лямбды — [&bActorsStable]
1348 Записывает в bActorsStable значение false
```

<a id="sym-586587"></a>

## FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1367 · function

```
void FPCGWorldPartitionBuilder::SetDisablePartitionActorCreationForWorld(UWorld * InWorld,bool bDisable)
```

Передаёт управление UPCGSubsystem::SetDisablePartitionActorCreationForWorld с аргументами InWorld, bDisable. Сам вызов записан как отдельная инструкция.

AST · строки 1367–1370

```
1369 Вызывает UPCGSubsystem::SetDisablePartitionActorCreationForWorld(InWorld, bDisable)
```

<a id="sym-586588"></a>

## FPCGWorldPartitionBuilder::ExpandLoadedBoundsIfNeeded

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1372 · function

```
TUniquePtr<IWorldPartitionActorLoaderInterface::ILoaderAdapter> FPCGWorldPartitionBuilder::ExpandLoadedBoundsIfNeeded(UWorld * InWorld,const FBox & InCurrentBounds,const FBox & InNewBounds,const FString & InLoaderName)
```

AST · строки 1372–1389

```
1374 Объявляет — TUniquePtr<IWorldPartitionActorLoaderInterface::ILoaderAdapter> LoaderAdapter;
1375 Если (!InNewBounds.Equals(InCurrentBounds))
1377   Записывает в LoaderAdapter значение MakeUnique<FLoaderAdapterShape>(InWorld, InNewBounds, InLoaderName)
1378   Вызывает LoaderAdapter->Load()
1380   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1383   Вызывает FPCGWorldPartitionBuilder::WaitForAllAsyncEditorProcesses(InWorld)
1385   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Verbose, "Expanding Cell Bounds: Min %ls, Max %ls", *InNewBounds.Min.ToString(), *InNewBounds.Max.ToString())
1388 Возвращает LoaderAdapter
```

<a id="sym-586589"></a>

## FPCGWorldPartitionBuilder::GetGenerationGridSizes

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1391 · function

```
void FPCGWorldPartitionBuilder::GetGenerationGridSizes(const UPCGGraph * InGraph,const APCGWorldActor * InWorldActor,PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded)
```

AST · строки 1391–1407

```
1393 Если (FGridSizeInfo* FoundGridSizeInfo = GraphToGridSizeInfo.Find(InGraph))
1395   Записывает в OutGridSizes значение FoundGridSizeInfo->GridSizes
1396   Записывает в bOutHasUnbounded значение FoundGridSizeInfo->bHasUnbounded
1398 Иначе
1400   Вызывает check(PCGHelpers::GetGenerationGridSizes(InGraph, InWorldActor, OutGridSizes, bOutHasUnbounded))
1403   Объявляет — FGridSizeInfo& NewGridSizeInfo = GraphToGridSizeInfo.Add(InGraph);
1404   Записывает в NewGridSizeInfo.bHasUnbounded значение bOutHasUnbounded
1405   Записывает в NewGridSizeInfo.GridSizes значение OutGridSizes
```

<a id="sym-586590"></a>

## FPCGWorldPartitionBuilder::WaitOnGraphExecutor

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1409 · function

```
void FPCGWorldPartitionBuilder::WaitOnGraphExecutor(UWorld * InWorld)
```

AST · строки 1409–1421

```
1411 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld);
1412 Вызывает check(PCGSubsystem)
1414 Цикл с условием — while (PCGSubsystem->IsAnyGraphCurrentlyExecuting())
1416   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1419 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
1420 Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
```

<a id="sym-586591"></a>

## FPCGWorldPartitionBuilder::ResetPackageDirtyFlags

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1423 · function

```
void FPCGWorldPartitionBuilder::ResetPackageDirtyFlags()
```

AST · строки 1423–1434

```
1425 Объявляет — TArray<UPackage*> DirtyPackages;
1427 Вызывает FEditorFileUtils::GetDirtyWorldPackages(DirtyPackages)
1428 Вызывает FEditorFileUtils::GetDirtyContentPackages(DirtyPackages)
1430 Перебор — for (UPackage* DirtyPackage : DirtyPackages)
1432   Вызывает DirtyPackage->SetDirtyFlag(false)
```

<a id="sym-586592"></a>

## FPCGWorldPartitionBuilder::SetDisableClearResults

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1436 · function

```
void FPCGWorldPartitionBuilder::SetDisableClearResults(UPCGSubsystem * InSubsystem,bool bInDisableClearResults)
```

AST · строки 1436–1442

```
1438 Если (InSubsystem)
1440   Вызывает InSubsystem->SetDisableClearResults(bInDisableClearResults)
```

<a id="sym-586593"></a>

## FPCGWorldPartitionBuilder::IsActorRevertable

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1444 · function

```
bool FPCGWorldPartitionBuilder::IsActorRevertable(AActor * InActor,const FPCGWorldPartitionBuilderArgs & InArgs,FPCGCrc & OutCrc)
```

AST · строки 1444–1535

```
1446 Если (!InArgs.bRevertUnchangedActors)
1448   Возвращает false
1451 Если (!InActor->IsPackageExternal())
1453   Возвращает false
1456 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : begin", *InActor->GetActorLabel())
1458 Объявляет — const bool bLocalComponents = InActor->IsA<APCGPartitionActor>();
1459 Объявляет — bool bCanRevertActor = true;
1460 Объявляет — TArray<const UPCGComponent*> PCGComponents;
1461 Вызывает InActor->ForEachComponent(/*bIncludeFromChildActors=*/false, [bLocalComponents, &bCanRevertActor, &PCGComponents](const UActorComponent* InComponent) { const UPCGComponent* PCGComponent = Cast<UPCGComponent>(InComponent); if (PCGComponent && (PCGComponent->IsLocalComponent() == bLocalComponents)) { PCGComponents.Add(PCGComponent); } else if (!InComponent->IsDefaultSubobject()) { bCanRevertActor = false; UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : Can't revert actor because of non default component '%ls'", *InComponent->GetOwner()->GetActorLabel(), *InComponent->GetName()); } })
1475 Если (!bCanRevertActor)
1477   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : end", *InActor->GetActorLabel())
1478   Возвращает false
1482 Объявляет — FPCGCrc Crc(1000003);
1484 Перебор — for (const UPCGComponent* PCGComponent : PCGComponents)
1486   Объявляет — FArchiveCrc32 Ar;
1487   Объявляет — bool bComponentGenerated = PCGComponent->bGenerated;
1488   Операция — Ar << bComponentGenerated
1489   Если (bComponentGenerated)
1491     Объявляет — FBox ComponentLastGeneratedBounds = PCGComponent->LastGeneratedBounds;
1492     Операция — Ar << ComponentLastGeneratedBounds
1495   Вызывает Crc.Combine(Ar.GetCrc())
1497   Вызывает PCGComponent->ForEachConstManagedResource([&Crc, &bCanRevertActor, InActor](const UPCGManagedResource* ManagedResource) { FPCGCrc ResourceCrc = ManagedResource->GetCrc(); if (!ResourceCrc.IsValid()) { bCanRevertActor = false; UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' Can't revert actor because of invalid crc for resource : '%ls'", *InActor->GetActorLabel(), *ManagedResource->GetName()); } else { Crc.Combine(ManagedResource->GetCrc()); UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : resource '%ls' : crc '%d'", *InActor->GetActorLabel(), *ManagedResource->GetName(), ResourceCrc.GetValue()); } })
1512   Перебор — for (const FPCGTaggedData& Output : PCGComponent->GetGeneratedGraphOutput().TaggedData)
1514     Если (InArgs.OutputsToIgnoreForRevert.Contains(Output.Pin.ToString()))
1516       Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : output pin ignored: '%ls'", *InActor->GetActorLabel(), *Output.Pin.ToString())
1517       Переходит к следующей итерации — continue;
1520     Объявляет — FPCGCrc OutputCrc = Output.ComputeCrc(/*bFullDataCrc=*/true);
1521     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : output pin: '%ls' : crc '%d'", *InActor->GetActorLabel() , *Output.Pin.ToString(), OutputCrc.GetValue())
1522     Вызывает Crc.Combine(OutputCrc)
1526 Если (!bCanRevertActor)
1528   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : end", *InActor->GetActorLabel())
1529   Возвращает false
1532 Записывает в OutCrc значение Crc
1533 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : crc : '%d' : end", *InActor->GetActorLabel(), OutCrc.GetValue())
1534 Возвращает true
```

<a id="sym-586594"></a>

## FPCGWorldPartitionBuilder::IsActorRevertable::__anonfa2656a51202

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1462 · function

```
FPCGWorldPartitionBuilder::IsActorRevertable::__anonfa2656a51202(const UActorComponent* InComponent)
```

Лямбда AST · строки 1462–1473

```
1461 Захват лямбды — [bLocalComponents, &bCanRevertActor, &PCGComponents]
1463 Объявляет — const UPCGComponent* PCGComponent = Cast<UPCGComponent>(InComponent);
1464 Если (PCGComponent && (PCGComponent->IsLocalComponent() == bLocalComponents))
1466   Вызывает PCGComponents.Add(PCGComponent)
1468 Иначе
1468   Если (!InComponent->IsDefaultSubobject())
1470     Записывает в bCanRevertActor значение false
1471     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : Can't revert actor because of non default component '%ls'", *InComponent->GetOwner()->GetActorLabel(), *InComponent->GetName())
```

<a id="sym-586595"></a>

## FPCGWorldPartitionBuilder::IsActorRevertable::__anonfa2656a51302

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1498 · function

```
FPCGWorldPartitionBuilder::IsActorRevertable::__anonfa2656a51302(const UPCGManagedResource* ManagedResource)
```

Лямбда AST · строки 1498–1510

```
1497 Захват лямбды — [&Crc, &bCanRevertActor, InActor]
1499 Объявляет — FPCGCrc ResourceCrc = ManagedResource->GetCrc();
1500 Если (!ResourceCrc.IsValid())
1502   Записывает в bCanRevertActor значение false
1503   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' Can't revert actor because of invalid crc for resource : '%ls'", *InActor->GetActorLabel(), *ManagedResource->GetName())
1505 Иначе
1507   Вызывает Crc.Combine(ManagedResource->GetCrc())
1508   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, VeryVerbose, "IsActorRevertable : '%ls' : resource '%ls' : crc '%d'", *InActor->GetActorLabel(), *ManagedResource->GetName(), ResourceCrc.GetValue())
```

<a id="sym-586596"></a>

## FPCGWorldPartitionBuilder::GetRevertableActorsFromComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1537 · function

```
void FPCGWorldPartitionBuilder::GetRevertableActorsFromComponents(TArray<TWeakObjectPtr<UPCGComponent>> InComponentsToGenerate,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

AST · строки 1537–1551

```
1539 Перебор — for (TWeakObjectPtr<UPCGComponent> Component : InComponentsToGenerate)
1541   Объявляет — AActor* Owner = Component.IsValid() ? Component->GetOwner() : nullptr;
1542   Если (Owner)
1544     Объявляет — FPCGCrc Crc;
1545     Если (!OutRevertableActors.Contains(Owner) && FPCGWorldPartitionBuilder::IsActorRevertable(Owner, InArgs, Crc))
1547       Вызывает OutRevertableActors.Add(Owner, Crc)
```

<a id="sym-586597"></a>

## FPCGWorldPartitionBuilder::GetRevertablePartitionActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1553 · function

```
void FPCGWorldPartitionBuilder::GetRevertablePartitionActors(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

AST · строки 1553–1563

```
1555 Цикл — for (TActorIterator<APCGPartitionActor> It(InWorld); It; ++It)
1557   Объявляет — FPCGCrc Crc;
1558   Если (!OutRevertableActors.Contains(*It) && FPCGWorldPartitionBuilder::IsActorRevertable(*It, InArgs, Crc))
1560     Вызывает OutRevertableActors.Add(*It, Crc)
```

<a id="sym-586598"></a>

## FPCGWorldPartitionBuilder::GetRevertableActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1565 · function

```
void FPCGWorldPartitionBuilder::GetRevertableActorsFromDirtyPackages(TArray<UPackage * > InDirtyPackages,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<AActor>,FPCGCrc> & OutRevertableActors)
```

AST · строки 1565–1578

```
1567 Перебор — for (UPackage* DirtyPackage : InDirtyPackages)
1569   Если (AActor* Actor = AActor::FindActorInPackage(DirtyPackage))
1571     Объявляет — FPCGCrc Crc;
1572     Если (!OutRevertableActors.Contains(Actor) && FPCGWorldPartitionBuilder::IsActorRevertable(Actor, InArgs, Crc))
1574       Вызывает OutRevertableActors.Add(Actor, Crc)
```

<a id="sym-586599"></a>

## FPCGWorldPartitionBuilder::RevertUnchangedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1580 · function

```
void FPCGWorldPartitionBuilder::RevertUnchangedActors(TArray<UPackage * > & InOutDirtyPackages,const FPCGWorldPartitionBuilderArgs & InArgs,const TMap<TSoftObjectPtr<AActor>,FPCGCrc> & InRevertableActors,TSet<TSoftObjectPtr<AActor>> & InOutRevertedActors)
```

AST · строки 1580–1601

```
1582 Объявляет — TMap<TSoftObjectPtr<AActor>, FPCGCrc> DirtyRevertableActors;
1583 Вызывает FPCGWorldPartitionBuilder::GetRevertableActorsFromDirtyPackages(InOutDirtyPackages, InArgs, DirtyRevertableActors)
1585 Перебор — for (const auto& KVP : DirtyRevertableActors)
1588   Если (const FPCGCrc* PreCrc = InRevertableActors.Find(KVP.Key); PreCrc && *PreCrc == KVP.Value)
1590     Если (InOutDirtyPackages.Remove(KVP.Key->GetPackage()))
1592       Вызывает InOutRevertedActors.Add(KVP.Key)
1595   Иначе
1598     Вызывает InOutRevertedActors.Remove(KVP.Key)
```

<a id="sym-586600"></a>

## FPCGWorldPartitionBuilder::GetModifiedAndNewActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1603 · function

```
void FPCGWorldPartitionBuilder::GetModifiedAndNewActorsFromDirtyPackages(const TArray<UPackage * > & InDirtyPackages,TArray<AActor * > & OutModifiedActors,TArray<AActor * > & OutNewActors)
```

AST · строки 1603–1619

```
1605 Перебор — for (UPackage* DirtyPackage : InDirtyPackages)
1607   Если (AActor* Actor = AActor::FindActorInPackage(DirtyPackage))
1609     Если (DirtyPackage->HasAnyPackageFlags(PKG_NewlyCreated))
1611       Вызывает OutNewActors.Add(Actor)
1613     Иначе
1615       Вызывает OutModifiedActors.Add(Actor)
```

<a id="sym-586601"></a>

## FPCGWorldPartitionBuilder::LogRevertedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1621 · function

```
void FPCGWorldPartitionBuilder::LogRevertedActors(const TSet<TSoftObjectPtr<AActor>> & InRevertedActors)
```

AST · строки 1621–1631

```
1624 Перебор — for (TSoftObjectPtr<AActor> RevertedActorPtr : InRevertedActors)
1626   Если (AActor* RevertedActor = RevertedActorPtr.Get())
1628     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Unchanged actor '%ls' (name '%ls' - package '%ls')", *RevertedActor->GetActorLabel(), *RevertedActor->GetName(), *RevertedActor->GetPackage()->GetName())
```

<a id="sym-586602"></a>

## FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1633 · function

```
void FPCGWorldPartitionBuilder::LogModifiedAndNewActorsFromDirtyPackages(const TArray<UPackage * > & InDirtyPackages)
```

AST · строки 1633–1649

```
1635 Объявляет — TArray<AActor*> ModifiedActors;
1636 Объявляет — TArray<AActor*> NewActors;
1637 Вызывает FPCGWorldPartitionBuilder::GetModifiedAndNewActorsFromDirtyPackages(InDirtyPackages, ModifiedActors, NewActors)
1640 Перебор — for (AActor* ModifiedActor : ModifiedActors)
1642   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Modified actor '%ls' (name '%ls' - package '%ls')", *ModifiedActor->GetActorLabel(), *ModifiedActor->GetName(), *ModifiedActor->GetPackage()->GetName())
1645 Перебор — for (AActor* NewActor : NewActors)
1647   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Added actor '%ls' (name '%ls' - package '%ls')", *NewActor->GetActorLabel(), *NewActor->GetName(), *NewActor->GetPackage()->GetName())
```

<a id="sym-586603"></a>

## FPCGWorldPartitionBuilder::SetChainedDispatchToLocalComponents

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1651 · function

```
void FPCGWorldPartitionBuilder::SetChainedDispatchToLocalComponents(UWorld * InWorld,bool bInChainedDispatch)
```

AST · строки 1651–1656

```
1653 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld);
1654 Вызывает check(PCGSubsystem)
1655 Вызывает PCGSubsystem->SetChainedDispatchToLocalComponents(bInChainedDispatch)
```

<a id="sym-586604"></a>

## FPCGWorldPartitionBuilder::UpdateEditingMode

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1658 · function

```
void FPCGWorldPartitionBuilder::UpdateEditingMode(UPCGComponent * InComponent,bool bForce)
```

AST · строки 1658–1670

```
1660 Если (InComponent->GetSerializedEditingMode() == EPCGEditorDirtyMode::LoadAsPreview && (bForce || InComponent->GetEditingMode() != EPCGEditorDirtyMode::LoadAsPreview))
1662   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Setting PCG editing mode to Load As Preview on actor '%ls' label '%ls' graph '%ls'.", *InComponent->GetOwner()->GetName(), *InComponent->GetOwner()->GetActorNameOrLabel(), *InComponent->GetGraph()->GetName())
1667   Вызывает InComponent->SetEditingMode(EPCGEditorDirtyMode::LoadAsPreview, EPCGEditorDirtyMode::LoadAsPreview)
1668   Вызывает InComponent->ChangeTransientState(EPCGEditorDirtyMode::LoadAsPreview)
```

<a id="sym-586605"></a>

## FPCGWorldPartitionBuilder::GetPCGBuilderVolumeBounds

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1672 · function

```
FBox FPCGWorldPartitionBuilder::GetPCGBuilderVolumeBounds(UWorld * InWorld)
```

AST · строки 1672–1706

```
1674 Объявляет — FBox PCGBuilderVolumeBounds(ForceInit);
1676 Вызывает check(InWorld)
1679 Цикл — for (TActorIterator<APCGBuilderVolume> It(InWorld); It; ++It)
1681   Если (APCGBuilderVolume* BuilderVolume = *It)
1683     Если (FBox Bounds = BuilderVolume->GetBounds().GetBox(); Bounds.IsValid)
1685       Обновляет PCGBuilderVolumeBounds операцией += с Bounds
1686       Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "Found PCGBuilderVolume actor '%ls' label '%ls' bounds : %ls", *BuilderVolume->GetName(), *BuilderVolume->GetActorNameOrLabel(), *Bounds.ToString())
1691     Иначе
1693       Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "Found PCGBuilderVolume actor '%ls' label '%ls' with invalid bounds (ignored)", *BuilderVolume->GetName(), *BuilderVolume->GetActorNameOrLabel())
1700 Если (PCGBuilderVolumeBounds.IsValid)
1702   Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "PCG builder bounds '%ls'", *PCGBuilderVolumeBounds.ToString())
1705 Возвращает PCGBuilderVolumeBounds
```

<a id="sym-586606"></a>

## FPCGWorldPartitionBuilder::GetDirtyPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1708 · function

```
TArray<UPackage * > FPCGWorldPartitionBuilder::GetDirtyPackages(const UWorld * InWorld,const TSet<FString> & AllowedAssetPackages)
```

AST · строки 1708–1753

```
1710 Объявляет — TArray<UPackage*> DirtyPackages;
1711 Объявляет — TSet<UPackage*> ExternalPackages;
1713 Объявляет — const UPackage* WorldPackage = InWorld->GetPackage();
1714 Объявляет — const bool bIsPartitioned = InWorld->IsPartitionedWorld();
1716 Вызывает ExternalPackages.Append(WorldPackage->GetExternalPackages())
1718 Вызывает FEditorFileUtils::GetDirtyWorldPackages(DirtyPackages, /*ShouldIgnorePackageFunction=*/[bIsPartitioned, WorldPackage, &AllowedAssetPackages, &ExternalPackages](UPackage* DirtyPackage) { const bool bExplicitelyAllowedAsset = AllowedAssetPackages.Contains(DirtyPackage->GetName()); // Don't allow modification of World Partition umap unless allowed in AllowedAssetPackages if (WorldPackage == DirtyPackage) { return bIsPartitioned ? !bExplicitelyAllowedAsset : false; } if (bIsPartitioned) { // WP world should only allow current world external packages (actors/folders) or explicitely allowed assets to be dirtied. return !bExplicitelyAllowedAsset && !ExternalPackages.Contains(DirtyPackage); } else { // Non-WP world should only allow umap to be dirtied and explicitely allowed assets. return !bExplicitelyAllowedAsset; } })
1740 Если (!AllowedAssetPackages.IsEmpty())
1742   Объявляет — TArray<UPackage*> DirtyAssetPackages;
1743   Вызывает FEditorFileUtils::GetDirtyContentPackages(DirtyAssetPackages, /*ShouldIgnorePackageFunction=*/[&AllowedAssetPackages](UPackage* DirtyPackage) { return !AllowedAssetPackages.Contains(DirtyPackage->GetName()); })
1748   Вызывает DirtyPackages.Append(DirtyAssetPackages)
1751 Вызывает DirtyPackages.Remove(nullptr)
1752 Возвращает DirtyPackages
```

<a id="sym-586607"></a>

## FPCGWorldPartitionBuilder::GetDirtyPackages::__anonfa2656a51402

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1719 · function

```
FPCGWorldPartitionBuilder::GetDirtyPackages::__anonfa2656a51402(UPackage* DirtyPackage)
```

Лямбда AST · строки 1719–1738

```
1718 Захват лямбды — [bIsPartitioned, WorldPackage, &AllowedAssetPackages, &ExternalPackages]
1720 Объявляет — const bool bExplicitelyAllowedAsset = AllowedAssetPackages.Contains(DirtyPackage->GetName());
1723 Если (WorldPackage == DirtyPackage)
1725   Возвращает bIsPartitioned ? !bExplicitelyAllowedAsset : false
1728 Если (bIsPartitioned)
1731   Возвращает !bExplicitelyAllowedAsset && !ExternalPackages.Contains(DirtyPackage)
1733 Иначе
1736   Возвращает !bExplicitelyAllowedAsset
```

<a id="sym-586608"></a>

## FPCGWorldPartitionBuilder::GetDirtyPackages::__anonfa2656a51502

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1744 · function

```
FPCGWorldPartitionBuilder::GetDirtyPackages::__anonfa2656a51502(UPackage* DirtyPackage)
```

Лямбда AST · строки 1744–1746

```
1743 Захват лямбды — [&AllowedAssetPackages]
1745 Возвращает !AllowedAssetPackages.Contains(DirtyPackage->GetName())
```

<a id="sym-586609"></a>

## FPCGWorldPartitionBuilder::Build

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1755 · function

```
bool FPCGWorldPartitionBuilder::Build(UWorld * InWorld,const TArray<FString> & Args)
```

AST · строки 1755–1775

```
1757 Если (InWorld)
1759   Объявляет — IWorldPartitionEditorModule::FRunBuilderParams Params;
1760   Записывает в Params.BuilderClass значение UPCGWorldPartitionBuilder::StaticClass()
1761   Записывает в Params.World значение InWorld
1762   Записывает в Params.OperationDescription значение FText::FromString("Generating PCG Components...")
1764   Записывает в Params.ExtraArgs значение TEXT("-AllowCommandletRendering -AllowSoftwareRendering -AssetGatherAll=true")
1765   Перебор — for (const FString& Arg : Args)
1767     Обновляет Params.ExtraArgs операцией += с " "
1768     Обновляет Params.ExtraArgs операцией += с Arg
1771   Возвращает IWorldPartitionEditorModule::Get().RunBuilder(Params)
1774 Возвращает false
```

<a id="sym-586610"></a>

## UPCGWorldPartitionBuilder::CanBuild

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1777 · function

```
bool UPCGWorldPartitionBuilder::CanBuild(const UWorld * InWorld,FName InBuildOption)
```

Результат определяет оператор != для левого операнда InWorld и правого операнда nullptr.

AST · строки 1777–1780

```
1779 Возвращает InWorld != nullptr
```

<a id="sym-586611"></a>

## UPCGWorldPartitionBuilder::Build

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1782 · function

```
EEditorBuildResult UPCGWorldPartitionBuilder::Build(UWorld * InWorld,FName InBuildOption)
```

AST · строки 1782–1814

```
1784 Объявляет — TSharedPtr<SWindow> DlgWindow = SNew(SWindow) .Title(LOCTEXT("BuildPCGWindowTitle", "Build PCG")) .ClientSize(SPCGBuilderDialog::DEFAULT_WINDOW_SIZE) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize);
1793 Объявляет — TSharedRef<SPCGBuilderDialog> BuildDialog = SNew(SPCGBuilderDialog) .ParentWindow(DlgWindow);
1797 Вызывает DlgWindow->SetContent(BuildDialog)
1799 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
1800 Вызывает FSlateApplication::Get().AddModalWindow(DlgWindow.ToSharedRef(), MainFrameModule.GetParentWindow())
1802 Если (BuildDialog->GetDialogResult() != SPCGBuilderDialog::DialogResult::Cancel)
1804   Объявляет — TArray<FString> Args;
1805   Объявляет — FString BuilderSettingStr = BuildDialog->GetBuilderSetting().ToString();
1806   Если (!BuilderSettingStr.IsEmpty())
1808     Вызывает Args.Add("-PCGBuilderSettings=" + BuilderSettingStr)
1810   Возвращает FPCGWorldPartitionBuilder::Build(InWorld, Args) ? EEditorBuildResult::Success : EEditorBuildResult::Skipped
1813 Возвращает EEditorBuildResult::Skipped
```

<a id="sym-586612"></a>

## FPCGWorldPartitionBuilder::GetActorPathFromComponentPtr

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1816 · function

```
FSoftObjectPath FPCGWorldPartitionBuilder::GetActorPathFromComponentPtr(TSoftObjectPtr<UPCGComponent> InComponentPtr)
```

AST · строки 1816–1836

```
1818 Объявляет — const FString PersistentLevelString(TEXT("PersistentLevel"));
1820 Объявляет — FSoftObjectPath ComponentPath = InComponentPtr.ToSoftObjectPath();
1821 Объявляет — FString PersistentLevel, SubObjectPath;
1822 Если (ComponentPath.GetSubPathString().Split(TEXT("."), &PersistentLevel, &SubObjectPath))
1824   Если (PersistentLevel == PersistentLevelString)
1826     Объявляет — FString ActorName;
1827     Объявляет — FString ComponentName;
1828     Если (SubObjectPath.Split(TEXT("."), &ActorName, &ComponentName))
1830       Возвращает FSoftObjectPath(ComponentPath.GetAssetPath(), PersistentLevelString + "." + ActorName)
1835 Возвращает FSoftObjectPath()
```

<a id="sym-586613"></a>

## FPCGWorldPartitionBuilder::LoadPartitionedActorDependencies

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1838 · function

```
void FPCGWorldPartitionBuilder::LoadPartitionedActorDependencies(UWorld * InWorld,TSet<FWorldPartitionReference> & OutLoadedActorDependencies)
```

AST · строки 1838–1913

```
1840 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
1848 Цикл — for (TActorIterator<APCGPartitionActor> It(InWorld); It; ++It)
1850   Объявляет — APCGPartitionActor* PartitionActor = *It;
1852   Если (PartitionActor->GetLevel() == InWorld->PersistentLevel)
1854     Объявляет — bool bRebuildOriginalToLocal = false;
1856     Перебор — for (TObjectPtr<UPCGComponent> PCGComponent : PartitionActor->GetAllLocalPCGComponents())
1858       Если (PCGComponent)
1861         Объявляет — TSoftObjectPtr<UPCGComponent> OriginalPCGComponentPtr = PartitionActor->GetOriginalComponentSoftObjectPtr(PCGComponent);
1862         Если (!OriginalPCGComponentPtr.IsNull() && !OriginalPCGComponentPtr.IsValid())
1866           Объявляет — FSoftObjectPath ActorPath = FPCGWorldPartitionBuilder::GetActorPathFromComponentPtr(OriginalPCGComponentPtr);
1867           Если (ActorPath.IsValid())
1869             Если (const FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ActorPath))
1871               Объявляет — FWorldPartitionReference ActorReference(WorldPartition, ActorDescInstance->GetGuid());
1872               Если (AActor* LoadedActor = ActorReference.GetActor())
1874                 Вызывает OutLoadedActorDependencies.Add(ActorReference)
1875                 Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Verbose, "Loaded Original PCG Component Actor '%ls' label '%ls'.", *LoadedActor->GetName(), *LoadedActor->GetActorNameOrLabel())
1878                 Записывает в bRebuildOriginalToLocal значение true
1887     Если (bRebuildOriginalToLocal)
1889       Вызывает PartitionActor->RebuildOriginalToLocal()
1893     Объявляет — TArray<TSoftObjectPtr<AActor>> ManagedActorPaths = UPCGComponent::GetManagedActorPaths(PartitionActor);
1894     Перебор — for (const TSoftObjectPtr<AActor>& ManagedActorPath : ManagedActorPaths)
1896       Если (!ManagedActorPath.IsNull() && !ManagedActorPath.IsValid())
1898         Если (const FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ManagedActorPath.ToSoftObjectPath()))
1900           Объявляет — FWorldPartitionReference ActorReference(WorldPartition, ActorDescInstance->GetGuid());
1901           Если (AActor* LoadedActor = ActorReference.GetActor())
1903             Вызывает OutLoadedActorDependencies.Add(ActorReference)
1904             Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Verbose, "Loaded Managed Actor '%ls' label '%ls'.", *LoadedActor->GetName(), *LoadedActor->GetActorNameOrLabel())
```

<a id="sym-586614"></a>

## FPCGWorldPartitionBuilder::CreatePartitionedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1916 · function

```
bool FPCGWorldPartitionBuilder::CreatePartitionedActors(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TMap<TSoftObjectPtr<UPCGComponent>,FWorldPartitionReference> & InOutPartitionedComponents)
```

AST · строки 1916–1975

```
1919 Объявляет — FPCGDetectDirtyPackageInScope DirtyPackageInScope;
1921 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld);
1922 Вызывает check(PCGSubsystem)
1924 Объявляет — auto ComponentFilter = [InWorld, &InOutPartitionedComponents](const UPCGComponent* InComponent) { // Only generate Partitioned Components part of the persistent level if (InComponent->GetComponentLevel() != InWorld->PersistentLevel) { return false; } // Only process each component once if (InOutPartitionedComponents.Contains(InComponent)) { return false; } return InComponent->IsPartitioned(); };
1941 Объявляет — TArray<TWeakObjectPtr<UPCGComponent>> PartitionedComponentsToProcess;
1942 Вызывает FPCGWorldPartitionBuilder::CollectComponentsToGenerate(InWorld, InArgs, ComponentFilter, PartitionedComponentsToProcess)
1944 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
1946 Перебор — for (TWeakObjectPtr<UPCGComponent> ComponentPtr : PartitionedComponentsToProcess)
1948   Если (UPCGComponent* PCGComponent = ComponentPtr.Get())
1951     Вызывает FPCGWorldPartitionBuilder::UpdateEditingMode(PCGComponent)
1953     Вызывает check(!InOutPartitionedComponents.Contains(PCGComponent))
1954     Вызывает InOutPartitionedComponents.Add(PCGComponent, FWorldPartitionReference(WorldPartition, PCGComponent->GetOwner()->GetActorGuid()))
1956     Объявляет — bool bHasUnbounded = false;
1957     Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
1958     Вызывает FPCGWorldPartitionBuilder::GetGenerationGridSizes(PCGComponent->GetGraph(), PCGSubsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded)
1960     Если (!PCGComponent->bGenerated && !bHasUnbounded)
1962       Вызывает PCGComponent->Modify()
1963       Записывает в PCGComponent->bGenerated значение true
1964       Записывает в PCGComponent->LastGeneratedBounds значение PCGComponent->GetGridBounds()
1967     Если (!GridSizes.IsEmpty())
1969       Вызывает PCGSubsystem->CreatePartitionActorsWithinBounds(PCGComponent, PCGComponent->GetGridBounds(), GridSizes)
1974 Возвращает DirtyPackageInScope.AnyDirtyPackage()
```

<a id="sym-586615"></a>

## FPCGWorldPartitionBuilder::CreatePartitionedActors::__anonfa2656a51602

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1925 · function

```
FPCGWorldPartitionBuilder::CreatePartitionedActors::__anonfa2656a51602(const UPCGComponent* InComponent)
```

Лямбда AST · строки 1925–1939

```
1924 Захват лямбды — [InWorld, &InOutPartitionedComponents]
1927 Если (InComponent->GetComponentLevel() != InWorld->PersistentLevel)
1929   Возвращает false
1933 Если (InOutPartitionedComponents.Contains(InComponent))
1935   Возвращает false
1938 Возвращает InComponent->IsPartitioned()
```

<a id="sym-586616"></a>

## FPCGWorldPartitionBuilder::UpdatePartitionedActors

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 1977 · function

```
bool FPCGWorldPartitionBuilder::UpdatePartitionedActors(UWorld * InWorld,const TMap<TSoftObjectPtr<UPCGComponent>,FWorldPartitionReference> & InPartitionedComponents,TSet<FString> & InOutDeletedActorPackages)
```

AST · строки 1977–2044

```
1980 Объявляет — FPCGDetectDirtyPackageInScope DirtyPackageInScope;
1983 Объявляет — FPCGDetectDeletedActorInScope DeletedActorScope(InWorld, InOutDeletedActorPackages);
1985 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld);
1986 Вызывает check(PCGSubsystem)
1988 Объявляет — TArray<TKeyValuePair<UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>> UpdatedMappings;
1991 Перебор — for (auto KeyValuePair : InPartitionedComponents)
1993   Если (UPCGComponent* PartitionedComponent = KeyValuePair.Key.Get())
1997     Вызывает PCGSubsystem->UpdateMappingPCGComponentPartitionActor(PartitionedComponent)
1999     Вызывает UpdatedMappings.Add({ PartitionedComponent, PCGSubsystem->GetPCGComponentPartitionActorMappings(PartitionedComponent) })
2004 Цикл — for (TActorIterator<APCGPartitionActor> It(InWorld); It; ++It)
2007   Объявляет — APCGPartitionActor* PartitionActor = *It;
2009   Если (PartitionActor->GetLevel() == InWorld->PersistentLevel)
2012     Объявляет — TArray<UPCGComponent*> DeadLocalComponents;
2015     Если (PartitionActor->CleanupDeadGraphInstancesInternal(/*bCleanupTest=*/true, &DeadLocalComponents))
2017       Перебор — for (UPCGComponent* DeadLocalComponent : DeadLocalComponents)
2020         Вызывает FPCGWorldPartitionBuilder::UpdateEditingMode(DeadLocalComponent)
2023       Вызывает PartitionActor->CleanupDeadGraphInstancesInternal(/*bCleanupTest=*/false)
2027     Перебор — for (const TKeyValuePair<UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>& Mapping : UpdatedMappings)
2029       Если (!Mapping.Value.Contains(PartitionActor))
2031         Если (UPCGComponent* LocalComponent = PartitionActor->GetLocalComponent(Mapping.Key))
2034           Вызывает FPCGWorldPartitionBuilder::UpdateEditingMode(LocalComponent)
2036           Вызывает PartitionActor->RemoveGraphInstance(Mapping.Key)
2043 Возвращает DirtyPackageInScope.AnyDirtyPackage()
```

<a id="sym-586617"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 2046 · function

```
void FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,const TArray<TWeakObjectPtr<UPCGComponent>> & InComponentsToGenerate,TArray<UPCGComponent * > & OutAdditionalComponentsToGenerate,TMap<UPCGComponent *,UPCGComponent * > & OutDependencies)
```

AST · строки 2046–2082

```
2048 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld);
2049 Вызывает check(PCGSubsystem)
2051 Перебор — for (TWeakObjectPtr<UPCGComponent> WeakComponentToGenerate : InComponentsToGenerate)
2053   Если (UPCGComponent* ComponentToGenerate = WeakComponentToGenerate.Get())
2055     Если (APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(ComponentToGenerate->GetOwner()))
2057       Если (UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(ComponentToGenerate))
2060         Если (InComponentsToGenerate.Contains(OriginalComponent))
2062           Вызывает OutDependencies.Add(ComponentToGenerate, OriginalComponent)
2065         Объявляет — bool bHasUnbounded = false;
2066         Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
2067         Вызывает FPCGWorldPartitionBuilder::GetGenerationGridSizes(OriginalComponent->GetGraph(), PCGSubsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded)
2069         Вызывает check(GridSizes[0] == PartitionActor->GetPCGGridSize())
2070         Объявляет — const int32 GridSizeIndex = 0;
2071         Вызывает CollectSubGridComponentsToGenerateInternal(PCGSubsystem, GridSizeIndex + 1, GridSizes, OriginalComponent, PartitionActor, OutAdditionalComponentsToGenerate, OutDependencies)
2078 Вызывает OutAdditionalComponentsToGenerate.Sort([](const UPCGComponent& A, const UPCGComponent& B) { return Cast<APCGPartitionActor>(A.GetOwner())->GetPCGGridSize() > Cast<APCGPartitionActor>(B.GetOwner())->GetPCGGridSize(); })
```

<a id="sym-586618"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate::__anonfa2656a51702

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 2079 · function

```
FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerate::__anonfa2656a51702(const UPCGComponent& A, const UPCGComponent& B)
```

Лямбда AST · строки 2079–2081

```
2078 Захват лямбды — []
2080 Возвращает Cast<APCGPartitionActor>(A.GetOwner())->GetPCGGridSize() > Cast<APCGPartitionActor>(B.GetOwner())->GetPCGGridSize()
```

<a id="sym-586619"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 2084 · function

```
void FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal(UPCGSubsystem * InPCGSubsystem,int32 InGridSizeIndex,const PCGHiGenGrid::FSizeArray & InGridSizes,UPCGComponent * InOriginalComponent,APCGPartitionActor * InPartitionActor,TArray<UPCGComponent * > & OutAdditionalComponentsToGenerate,TMap<UPCGComponent *,UPCGComponent * > & OutDependencies)
```

AST · строки 2084–2115

```
2086 Если (InGridSizeIndex >= InGridSizes.Num())
2088   Завершает вызов без значения
2092 Объявляет — TArray<UPCGComponent*> LocalAdditionalComponentsToGenerate;
2093 Вызывает InPCGSubsystem->ForAllOverlappingCells(InOriginalComponent, InPartitionActor->GetFixedBounds(), { InGridSizes[InGridSizeIndex] }, false, {}, [&InGridSizes, InGridSizeIndex, InPartitionActor, InOriginalComponent, &LocalAdditionalComponentsToGenerate, &OutDependencies](APCGPartitionActor* SubPartitionActor, const FBox& InBounds) { check(SubPartitionActor->GetPCGGridSize() == InGridSizes[InGridSizeIndex]); if (InPartitionActor->GetFixedBounds().IsInsideXY(SubPartitionActor->GetFixedBounds().GetCenter())) { if (UPCGComponent* LocalComponent = SubPartitionActor->GetLocalComponent(InOriginalComponent)) { LocalAdditionalComponentsToGenerate.Add(LocalComponent); OutDependencies.Add(LocalComponent, InPartitionActor->GetLocalComponent(InOriginalComponent)); } } return InvalidPCGTaskId; })
2108 Вызывает OutAdditionalComponentsToGenerate.Append(LocalAdditionalComponentsToGenerate)
2110 Перебор — for (UPCGComponent* AdditionalComponentToGenerate : LocalAdditionalComponentsToGenerate)
2112   Объявляет — APCGPartitionActor* SubPartitionActor = CastChecked<APCGPartitionActor>(AdditionalComponentToGenerate->GetOwner());
2113   Вызывает CollectSubGridComponentsToGenerateInternal(InPCGSubsystem, InGridSizeIndex + 1, InGridSizes, InOriginalComponent, SubPartitionActor, OutAdditionalComponentsToGenerate, OutDependencies)
```

<a id="sym-586620"></a>

## FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal::__anonfa2656a51802

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 2095 · function

```
FPCGWorldPartitionBuilder::CollectSubGridComponentsToGenerateInternal::__anonfa2656a51802(APCGPartitionActor* SubPartitionActor, const FBox& InBounds)
```

Лямбда AST · строки 2095–2106

```
2094 Захват лямбды — [&InGridSizes, InGridSizeIndex, InPartitionActor, InOriginalComponent, &LocalAdditionalComponentsToGenerate, &OutDependencies]
2096 Вызывает check(SubPartitionActor->GetPCGGridSize() == InGridSizes[InGridSizeIndex])
2097 Если (InPartitionActor->GetFixedBounds().IsInsideXY(SubPartitionActor->GetFixedBounds().GetCenter()))
2099   Если (UPCGComponent* LocalComponent = SubPartitionActor->GetLocalComponent(InOriginalComponent))
2101     Вызывает LocalAdditionalComponentsToGenerate.Add(LocalComponent)
2102     Вызывает OutDependencies.Add(LocalComponent, InPartitionActor->GetLocalComponent(InOriginalComponent))
2105 Возвращает InvalidPCGTaskId
```

<a id="sym-586621"></a>

## FPCGWorldPartitionBuilder::CollectComponentsToGenerate

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.cpp, строка 2117 · function

```
void FPCGWorldPartitionBuilder::CollectComponentsToGenerate(UWorld * InWorld,const FPCGWorldPartitionBuilderArgs & InArgs,TFunctionRef<bool (const UPCGComponent *)> ComponentFilter,TArray<TWeakObjectPtr<UPCGComponent>> & OutComponents)
```

AST · строки 2117–2221

```
2119 Вызывает check(InWorld)
2121 Объявляет — TArray<UObject*> AllComponents;
2122 Вызывает GetObjectsOfClass(UPCGComponent::StaticClass(), AllComponents, /*bIncludeDerivedClasses=*/true)
2123 Перебор — for (UObject* ComponentObject : AllComponents)
2125   Если (!IsValid(ComponentObject))
2127     Переходит к следующей итерации — continue;
2130   Объявляет — UPCGComponent* Component = Cast<UPCGComponent>(ComponentObject);
2131   Если (!Component || !Component->GetOwner() || Component->GetWorld() != InWorld)
2133     Переходит к следующей итерации — continue;
2137   Если (!InArgs.IncludeActorIDs.IsEmpty() && !InArgs.IncludeActorIDs.Contains(Component->GetOwner()->GetName()))
2139     Переходит к следующей итерации — continue;
2143   Объявляет — const bool bValidEditingMode = (InArgs.bGenerateEditingModeLoadAsPreviewComponents && Component->GetSerializedEditingMode() == EPCGEditorDirtyMode::LoadAsPreview) || (InArgs.bGenerateEditingModeNormalComponents && Component->GetSerializedEditingMode() == EPCGEditorDirtyMode::Normal) || (InArgs.bGenerateEditingModePreviewComponents && Component->GetSerializedEditingMode() == EPCGEditorDirtyMode::Preview);
2147   Если (!bValidEditingMode)
2149     Переходит к следующей итерации — continue;
2152   Если (!ComponentFilter(Component))
2154     Переходит к следующей итерации — continue;
2157   Объявляет — UPCGGraph* Graph = Component->GetGraph();
2158   Если (!Graph)
2160     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Warning, "PCG component on actor '%ls' label '%ls' has no graph assigned, skipping.", *Component->GetOwner()->GetName(), *Component->GetOwner()->GetActorNameOrLabel())
2163     Переходит к следующей итерации — continue;
2166   Если (!InArgs.IncludeGraphNames.IsEmpty())
2168     Объявляет — bool bFound = false;
2169     Перебор — for (const FString& IncludeGraphName : InArgs.IncludeGraphNames)
2171       Если (Graph->GetName() == IncludeGraphName)
2173         Записывает в bFound значение true
2174         Выходит из ближайшего цикла или switch — break;
2178     Если (!bFound)
2180       Переходит к следующей итерации — continue;
2183   Иначе
2183     Если (!InArgs.IncludeGraphs.IsEmpty())
2185       Объявляет — bool bFound = false;
2186       Перебор — for (const TSoftObjectPtr<UPCGGraphInterface>& IncludeGraph : InArgs.IncludeGraphs)
2188         Если (TSoftObjectPtr<UPCGGraphInterface>(Graph) == IncludeGraph)
2190           Записывает в bFound значение true
2191           Выходит из ближайшего цикла или switch — break;
2195       Если (!bFound)
2197         Переходит к следующей итерации — continue;
2201   Если (!Component->bActivated)
2203     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "'Activated' toggle was set false on PCG component on actor '%ls' label '%ls' graph '%ls'. Component skipped.", *Component->GetOwner()->GetName(), *Component->GetOwner()->GetActorNameOrLabel(), *Component->GetGraph()->GetName())
2207     Переходит к следующей итерации — continue;
2210   Если (Component->IsManagedByRuntimeGenSystem())
2212     Вызывает UE_LOGF(LogPCGWorldPartitionBuilder, Display, "PCG component generation trigger is set to run-time generation on actor '%ls' label '%ls' graph '%ls'. Component skipped.", *Component->GetOwner()->GetName(), *Component->GetOwner()->GetActorNameOrLabel(), *Component->GetGraph()->GetName())
2216     Переходит к следующей итерации — continue;
2219   Вызывает OutComponents.Add(Component)
```

<a id="sym-586622"></a>

## FPCGWorldPartitionBuilderArgs::InitializeFrom

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 103 · prototype

```
bool FPCGWorldPartitionBuilderArgs::InitializeFrom(const FPCGWorldPartitionCommandlineArgs & CommandlineArgs,FPCGWorldPartitionBuilderArgs & OutArgs)
```

[Разбор связанной реализации](symbols-0587.md#sym-586555)

<a id="sym-586623"></a>

## UPCGWorldPartitionBuilderHelper::AddAssetToSubmitAllowList

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 113 · prototype

```
void UPCGWorldPartitionBuilderHelper::AddAssetToSubmitAllowList(const TSoftObjectPtr<UObject> & InPath)
```

[Разбор связанной реализации](symbols-0587.md#sym-586561)

Комментарий исходника

```
Notify the running PCG Builder that this asset can be saved/submitted as part of the builder execution if it is dirty
```

<a id="sym-586624"></a>

## UPCGWorldPartitionBuilder::RequiresCommandletRendering

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 145 · function

```
bool UPCGWorldPartitionBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–145

```
145 Возвращает true
```

<a id="sym-586625"></a>

## UPCGWorldPartitionBuilder::GetLoadingMode

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 148 · function

```
ELoadingMode UPCGWorldPartitionBuilder::GetLoadingMode() const
```

Выбирает возвращаемое выражение по условию Args.bIterativeCellLoading. При истинном условии вычисляется ELoadingMode::IterativeCells2D, при ложном — ELoadingMode::EntireWorld.

AST · строки 148–148

```
148 Возвращает Args.bIterativeCellLoading ? ELoadingMode::IterativeCells2D : ELoadingMode::EntireWorld
```

<a id="sym-586626"></a>

## UPCGWorldPartitionBuilder::AddAssetToSubmitAllowList

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 150 · prototype

```
void UPCGWorldPartitionBuilder::AddAssetToSubmitAllowList(const TSoftObjectPtr<UObject> & SoftObjectPath)
```

[Разбор связанной реализации](symbols-0587.md#sym-586562)

<a id="sym-586627"></a>

## UPCGWorldPartitionBuilder::PreWorldInitialization

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 153 · prototype

```
bool UPCGWorldPartitionBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0587.md#sym-586563)

<a id="sym-586628"></a>

## UPCGWorldPartitionBuilder::PreRun

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 154 · prototype

```
bool UPCGWorldPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0587.md#sym-586564)

<a id="sym-586629"></a>

## UPCGWorldPartitionBuilder::RunInternal

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 155 · prototype

```
bool UPCGWorldPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0587.md#sym-586565)

<a id="sym-586630"></a>

## UPCGWorldPartitionBuilder::PostRun

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 156 · prototype

```
bool UPCGWorldPartitionBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

[Разбор связанной реализации](symbols-0587.md#sym-586572)

<a id="sym-586631"></a>

## UPCGWorldPartitionBuilder::RunEntireWorld

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 158 · prototype

```
bool UPCGWorldPartitionBuilder::RunEntireWorld(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0587.md#sym-586566)

<a id="sym-586632"></a>

## UPCGWorldPartitionBuilder::RunPerCell

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 159 · prototype

```
bool UPCGWorldPartitionBuilder::RunPerCell(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0587.md#sym-586569)

<a id="sym-586633"></a>

## UPCGWorldPartitionBuilder::CanProcessNonPartitionedWorlds

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 161 · function

```
bool UPCGWorldPartitionBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-586634"></a>

## UPCGWorldPartitionBuilder::SaveEntireWorldPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 164 · prototype

```
bool UPCGWorldPartitionBuilder::SaveEntireWorldPackages(UWorld * World,FPackageSourceControlHelper & PackageHelper,TArray<UPackage * > DirtyPackages,TSet<FString> DeletedPackages)
```

[Разбор связанной реализации](symbols-0587.md#sym-586568)

Комментарий исходника

```
Save all the pending dirty and deleted packages.
```

<a id="sym-586635"></a>

## UPCGWorldPartitionBuilder::SavePerCellPackages

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 167 · prototype

```
bool UPCGWorldPartitionBuilder::SavePerCellPackages(UWorld * World,FPackageSourceControlHelper & PackageHelper,TSet<FString> CellDeletedPackages)
```

[Разбор связанной реализации](symbols-0587.md#sym-586574)

Комментарий исходника

```
Save all the cell packages
```

<a id="sym-586636"></a>

## UPCGWorldPartitionBuilder::CanBuild

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 170 · prototype

```
bool UPCGWorldPartitionBuilder::CanBuild(const UWorld * InWorld,FName InBuildOption)
```

[Разбор связанной реализации](symbols-0587.md#sym-586610)

<a id="sym-586637"></a>

## UPCGWorldPartitionBuilder::Build

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/PCGWorldPartitionBuilder.h, строка 171 · prototype

```
EEditorBuildResult UPCGWorldPartitionBuilder::Build(UWorld * InWorld,FName InBuildOption)
```

[Разбор связанной реализации](symbols-0587.md#sym-586611)

<a id="sym-586638"></a>

## SPCGBuilderDialog::Construct

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.cpp, строка 30 · function

```
void SPCGBuilderDialog::Construct(const FArguments & InArgs)
```

AST · строки 30–127

```
32 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
33 Записывает в Result значение DialogResult::Cancel
35 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
37 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView;
39 Объявляет — FDetailsViewArgs DetailsViewArgs;
41 Записывает в DetailsViewArgs.bAllowSearch значение false
42 Записывает в DetailsViewArgs.bHideSelectionTip значение true
43 Записывает в DetailsViewArgs.bLockable значение false
44 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
45 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
46 Записывает в DetailsViewArgs.NotifyHook значение nullptr
47 Записывает в DetailsViewArgs.bShowOptions значение true
48 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
49 Записывает в DetailsViewArgs.bShowScrollBar значение false
52 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
54 Записывает в StructureViewArgs.bShowObjects значение true
55 Записывает в StructureViewArgs.bShowAssets значение true
56 Записывает в StructureViewArgs.bShowClasses значение true
57 Записывает в StructureViewArgs.bShowInterfaces значение true
60 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
62 Записывает в Params.BuilderSetting значение GetDefault<UPCGEditorProjectSettings>()->DefaultBuilderSetting
64 Объявляет — FStructOnScope* Struct = new FStructOnScope(FPCGBuilderDialogParams::StaticStruct(), (uint8*)&Params);
65 Вызывает StructureDetailsView->SetStructureData(MakeShareable(Struct))
67 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("BuildPCGDescription", "Note that this will require the current map be saved & unloaded. It will be reopened once the operation is completed.")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ StructureDetailsView->GetWidget()->AsShared() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SPCGBuilderDialog::OnBuildClicked) .Text(LOCTEXT("BuildButton", "Build")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SPCGBuilderDialog::OnCancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-586639"></a>

## SPCGBuilderDialog::OnBuildClicked

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.cpp, строка 129 · function

```
FReply SPCGBuilderDialog::OnBuildClicked()
```

AST · строки 129–134

```
131 Записывает в Result значение DialogResult::Build
132 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
133 Возвращает FReply::Handled()
```

<a id="sym-586640"></a>

## SPCGBuilderDialog::OnCancelClicked

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.cpp, строка 136 · function

```
FReply SPCGBuilderDialog::OnCancelClicked()
```

AST · строки 136–141

```
138 Записывает в Result значение DialogResult::Cancel
139 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
140 Возвращает FReply::Handled()
```

<a id="sym-586641"></a>

## SPCGBuilderDialog::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 37 · function

```
SPCGBuilderDialog::SLATE_BEGIN_ARGS(SPCGBuilderDialog)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-586642"></a>

## SPCGBuilderDialog::SLATE_ATTRIBUTE

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 39 · prototype

```
SPCGBuilderDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the parent window
```

<a id="sym-586643"></a>

## SPCGBuilderDialog::Construct

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 49 · prototype

```
void SPCGBuilderDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0587.md#sym-586638)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
```

<a id="sym-586644"></a>

## SPCGBuilderDialog::GetDialogResult

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 53 · function

```
DialogResult SPCGBuilderDialog::GetDialogResult() const
```

AST · строки 53–53

```
53 Возвращает Result
```

<a id="sym-586645"></a>

## SPCGBuilderDialog::GetBuilderSetting

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 54 · function

```
TSoftObjectPtr<UPCGBuilderSettings> SPCGBuilderDialog::GetBuilderSetting() const
```

AST · строки 54–54

```
54 Возвращает Params.BuilderSetting
```

<a id="sym-586646"></a>

## SPCGBuilderDialog::OnBuildClicked

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 57 · prototype

```
FReply SPCGBuilderDialog::OnBuildClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586639)

<a id="sym-586647"></a>

## SPCGBuilderDialog::OnCancelClicked

Plugins/PCG/Source/PCGEditor/Private/WorldPartitionBuilder/SPCGBuilderDialog.h, строка 58 · prototype

```
FReply SPCGBuilderDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586640)

<a id="sym-586648"></a>

## UPCGAssetEditorMode::UPCGAssetEditorMode

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 29 · prototype

```
UPCGAssetEditorMode::UPCGAssetEditorMode()
```

[Разбор связанной реализации](symbols-0583.md#sym-582759)

<a id="sym-586649"></a>

## UPCGAssetEditorMode::Enter

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 32 · prototype

```
void UPCGAssetEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0583.md#sym-582760)

Комментарий исходника

```
Focus event when the Asset Editor enters PCG Editor Mode.
```

<a id="sym-586650"></a>

## UPCGAssetEditorMode::Exit

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 35 · prototype

```
void UPCGAssetEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0583.md#sym-582762)

Комментарий исходника

```
Focus event when the Asset Editor leaves PCG Editor Mode.
```

<a id="sym-586651"></a>

## UPCGAssetEditorMode::ShouldToolStartBeAllowed

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 38 · prototype

```
bool UPCGAssetEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582763)

Комментарий исходника

```
Tool exclusivity
```

<a id="sym-586652"></a>

## UPCGAssetEditorMode::IsAnyToolActive

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 41 · prototype

```
bool UPCGAssetEditorMode::IsAnyToolActive() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582764)

Комментарий исходника

```
Check if any tool is currently active
```

<a id="sym-586653"></a>

## UPCGAssetEditorMode::SetPCGEditor

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 44 · function

```
void UPCGAssetEditorMode::SetPCGEditor(TWeakPtr<class FPCGEditor> InPCGEditor)
```

Выполняет присваивание PCGEditor из InPCGEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в PCGEditor значение InPCGEditor
```

<a id="sym-586654"></a>

## UPCGAssetEditorMode::GetPCGEditor

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 47 · function

```
TSharedPtr<class FPCGEditor> UPCGAssetEditorMode::GetPCGEditor() const
```

Возвращает результат PCGEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает PCGEditor.Pin()
```

<a id="sym-586655"></a>

## UPCGAssetEditorMode::ConfigureRealTimeViewportsOverride

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/PCGAssetEdMode.h, строка 50 · prototype

```
void UPCGAssetEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

[Разбор связанной реализации](symbols-0583.md#sym-582765)

<a id="sym-586656"></a>

## PCGMakeSupportedSettingsArray

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 21 · function

```
TArray<UClass * > PCGMakeSupportedSettingsArray()
```

AST · строки 21–24

```
23 Возвращает TArray<UClass*>{TSettings::StaticClass()...}
```

<a id="sym-586657"></a>

## UPCGNodeToolContext::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 64 · prototype

```
IPCGGraphExecutionSource * UPCGNodeToolContext::GetExecutionSource() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582776)

<a id="sym-586658"></a>

## UPCGAssetEditorInteractiveTool::Setup

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 92 · prototype

```
void UPCGAssetEditorInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-0583.md#sym-582777)

Комментарий исходника

```
~Begin UInteractiveTool Interface
```

<a id="sym-586659"></a>

## UPCGAssetEditorInteractiveTool::Shutdown

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 93 · prototype

```
void UPCGAssetEditorInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0583.md#sym-582778)

<a id="sym-586660"></a>

## UPCGAssetEditorInteractiveTool::HasCancel

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 95 · function

```
bool UPCGAssetEditorInteractiveTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-586661"></a>

## UPCGAssetEditorInteractiveTool::HasAccept

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 97 · function

```
bool UPCGAssetEditorInteractiveTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-586662"></a>

## UPCGAssetEditorInteractiveTool::CanAccept

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 99 · function

```
bool UPCGAssetEditorInteractiveTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-586663"></a>

## UPCGAssetEditorInteractiveTool::PostBuild

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 103 · function

```
void UPCGAssetEditorInteractiveTool::PostBuild(const FToolBuilderState & SceneState)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-586664"></a>

## UPCGAssetEditorInteractiveTool::OnTick

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 110 · function

```
void UPCGAssetEditorInteractiveTool::OnTick(float DeltaTime)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-586665"></a>

## UPCGAssetEditorInteractiveTool::OnAccept

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 113 · function

```
void UPCGAssetEditorInteractiveTool::OnAccept()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-586666"></a>

## UPCGAssetEditorInteractiveTool::OnCancel

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 116 · function

```
void UPCGAssetEditorInteractiveTool::OnCancel()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-586667"></a>

## UPCGAssetEditorInteractiveTool::OnNodeSettingsChanged

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 119 · function

```
void UPCGAssetEditorInteractiveTool::OnNodeSettingsChanged(UPCGSettings * NodeSettings,EPCGChangeType ChangeType)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-586668"></a>

## UPCGAssetEditorInteractiveToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 145 · prototype

```
bool UPCGAssetEditorInteractiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582779)

Комментарий исходника

```
~Begin UInteractiveToolBuilder Interface
```

<a id="sym-586669"></a>

## UPCGAssetEditorInteractiveToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Public/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.h, строка 146 · prototype

```
UInteractiveTool * UPCGAssetEditorInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582780)

<a id="sym-586670"></a>

## FPCGBaseTextureDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGBaseTextureDataVisualization.h, строка 16 · prototype

```
UE_API TArray<TSharedPtr<FStreamableHandle>> FPCGBaseTextureDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582905)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586671"></a>

## FPCGBaseTextureDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGBaseTextureDataVisualization.h, строка 17 · prototype

```
UE_API FPCGSetupSceneFunc FPCGBaseTextureDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582906)

<a id="sym-586672"></a>

## UPCGCollisionVisComponent::CalcBounds

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 22 · prototype

```
FBoxSphereBounds UPCGCollisionVisComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582915)

Комментарий исходника

```
~Begin USceneComponent interface
```

<a id="sym-586673"></a>

## UPCGCollisionVisComponent::CreateSceneProxy

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 26 · prototype

```
FPrimitiveSceneProxy * UPCGCollisionVisComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0583.md#sym-582914)

Комментарий исходника

```
~Begin UPrimitiveComponent interface
```

<a id="sym-586674"></a>

## UPCGCollisionVisComponent::GetBodySetup

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 27 · function

```
UBodySetup * UPCGCollisionVisComponent::GetBodySetup()
```

AST · строки 27–27

```
27 Возвращает BodySetups.IsEmpty() ? nullptr : BodySetups[0]
```

<a id="sym-586675"></a>

## UPCGCollisionVisComponent::IsEditorOnly

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 28 · function

```
bool UPCGCollisionVisComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-586676"></a>

## UPCGCollisionVisComponent::SetBodySetup

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 31 · prototype

```
void UPCGCollisionVisComponent::SetBodySetup(UBodySetup * InBodySetup)
```

[Разбор связанной реализации](symbols-0583.md#sym-582916)

<a id="sym-586677"></a>

## UPCGCollisionVisComponent::AddBodySetup

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGCollisionVisComponent.h, строка 32 · prototype

```
void UPCGCollisionVisComponent::AddBodySetup(UBodySetup * InBodySetup,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0583.md#sym-582917)

<a id="sym-586678"></a>

## FPCGDataViewVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataViewVisualization.h, строка 13 · prototype

```
void FPCGDataViewVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582918)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586679"></a>

## FPCGDataViewVisualization::~FPCGDataViewVisualization

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataViewVisualization.h, строка 14 · prototype

```
FPCGDataViewVisualization::~FPCGDataViewVisualization()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586680"></a>

## FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataViewVisualization.h, строка 15 · prototype

```
FPCGTableVisualizerInfo FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582919)

<a id="sym-586681"></a>

## FPCGDataViewVisualization::GetDomainDisplayNameForInspection

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataViewVisualization.h, строка 16 · prototype

```
FString FPCGDataViewVisualization::GetDomainDisplayNameForInspection(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582922)

<a id="sym-586682"></a>

## PCGDataVisualizationHelpers::AddColumnInfo

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 37 · prototype

```
void PCGDataVisualizationHelpers::AddColumnInfo(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides={})
```

[Разбор связанной реализации](symbols-0583.md#sym-582923)

Комментарий исходника

```
Add a new column to the VisualizerInfo, using the Data and Selector.
By default, it will create a column with the label extracted from the selector, with accessor and keys created from the data and selector, but you can provide overrides.
@param OutInfo 
@param Data 
@param InSelector 
@param Overrides
```

<a id="sym-586683"></a>

## PCGDataVisualizationHelpers::CreateMetadataColumnInfos

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 39 · prototype

```
void PCGDataVisualizationHelpers::CreateMetadataColumnInfos(const UPCGData * Data,FPCGTableVisualizerInfo & OutInfo,const FPCGMetadataDomainID & DomainID=PCGMetadataDomainID::Default)
```

[Разбор связанной реализации](symbols-0583.md#sym-582932)

<a id="sym-586684"></a>

## PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 41 · prototype

```
FPCGTableVisualizerInfo PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos(const UPCGData * Data,const FPCGMetadataDomainID & DomainID=PCGMetadataDomainID::Default)
```

[Разбор связанной реализации](symbols-0583.md#sym-582933)

<a id="sym-586685"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 44 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides={})
```

Передаёт управление AddColumnInfo с аргументами OutInfo, Data, InSelector, Overrides. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает AddColumnInfo(OutInfo, Data, InSelector, Overrides)
```

<a id="sym-586686"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 50 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides={})
```

AST · строки 50–62

```
52 Объявляет — const FColumnInfoOverrides* OverridesToUse = &Overrides;
53 Объявляет — FColumnInfoOverrides CopyOverrides;
54 Если (Overrides.TypeOverride == EPCGMetadataTypes::Unknown && Overrides.bAddTypeToTooltip && PCG::Private::IsPCGType<T>())
56   Записывает в CopyOverrides значение Overrides
57   Записывает в CopyOverrides.TypeOverride значение static_cast<EPCGMetadataTypes>(PCG::Private::MetadataTypes<T>::Id)
58   Записывает в OverridesToUse значение &CopyOverrides
61 Вызывает AddTypedColumnInfo_Impl<T>(OutInfo, Data, InSelector, *OverridesToUse)
```

<a id="sym-586687"></a>

## PCGDataVisualizationHelpers::AddPropertyEnumColumnInfo

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 65 · function

```
void PCGDataVisualizationHelpers::AddPropertyEnumColumnInfo(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const UEnum * EnumClass,int64 EnumValue,const FColumnInfoOverrides & Overrides={})
```

AST · строки 65–93

```
67 Вызывает check(Data && EnumClass)
69 Объявляет — int32 EnumIndex = EnumClass->GetIndexByValue(EnumValue);
70 Вызывает check(EnumIndex != INDEX_NONE)
72 Объявляет — const FColumnInfoOverrides* OverridesToUse = &Overrides;
73 Объявляет — FColumnInfoOverrides CopyOverrides;
74 Если (Overrides.TooltipOverride.IsEmpty())
76   Записывает в CopyOverrides значение Overrides
77   Записывает в CopyOverrides.TooltipOverride значение EnumClass->GetToolTipTextByIndex(EnumIndex)
78   Записывает в OverridesToUse значение &CopyOverrides
81 Объявляет — const FString InvariantName = EnumClass->GetNameStringByIndex(EnumIndex);
82 Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreatePropertySelector(*InvariantName);
84 Объявляет — static const FString EnumMetadataDomain_MetadataFlag = PCGObjectMetadata::EnumMetadataDomain.ToString();
86 Если (EnumClass->HasMetaData(*EnumMetadataDomain_MetadataFlag, EnumIndex))
88   Объявляет — const FString MetadataDomain = EnumClass->GetMetaData(*EnumMetadataDomain_MetadataFlag, EnumIndex);
89   Вызывает Selector.SetDomainName(*MetadataDomain)
92 Вызывает AddTypedColumnInfo<T>(OutInfo, Data, Selector, *OverridesToUse)
```

<a id="sym-586688"></a>

## PCGDataVisualizationHelpers::AddPropertyEnumColumnInfo

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 96 · function

```
void PCGDataVisualizationHelpers::AddPropertyEnumColumnInfo(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,EnumType EnumValue,const FColumnInfoOverrides & Overrides={})
```

AST · строки 96–101

```
98 Объявляет — const UEnum* EnumClass = StaticEnum<EnumType>();
99 Вызывает check(EnumClass)
100 Вызывает AddPropertyEnumColumnInfo<T>(OutInfo, Data, EnumClass, static_cast<int64>(EnumValue), Overrides)
```

<a id="sym-586689"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 103 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586690"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 104 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586691"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 105 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586692"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 106 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586693"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 107 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586694"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 108 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586695"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGDataVisualizationHelpers.h, строка 109 · prototype

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0583.md#sym-582925) · [вариант 2](symbols-0583.md#sym-582926) · [вариант 3](symbols-0583.md#sym-582927) · [вариант 4](symbols-0583.md#sym-582928) · [вариант 5](symbols-0583.md#sym-582929) · [вариант 6](symbols-0583.md#sym-582930) · [вариант 7](symbols-0583.md#sym-582931) · [вариант 8](symbols-0587.md#sym-586685)

<a id="sym-586696"></a>

## IPCGLandscapeDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGLandscapeDataVisualization.h, строка 18 · prototype

```
UE_API const UPCGBasePointData * IPCGLandscapeDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582934)

Комментарий исходника

```
~Begin IPCGSpatialDataVisualization interface
```

<a id="sym-586697"></a>

## IPCGParamDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGParamDataVisualization.h, строка 14 · function

```
void IPCGParamDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-586698"></a>

## IPCGParamDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGParamDataVisualization.h, строка 15 · prototype

```
UE_API FPCGTableVisualizerInfo IPCGParamDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582935)

<a id="sym-586699"></a>

## FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGPolygon2DDataVisualization.h, строка 14 · prototype

```
FPCGTableVisualizerInfo FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582936)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586700"></a>

## FPCGPolygon2DDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGPolygon2DDataVisualization.h, строка 15 · prototype

```
FPCGSetupSceneFunc FPCGPolygon2DDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582938)

<a id="sym-586701"></a>

## FPCGRawBufferDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGRawBufferDataVisualization.h, строка 12 · prototype

```
void FPCGRawBufferDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582946)

<a id="sym-586702"></a>

## FPCGRawBufferDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGRawBufferDataVisualization.h, строка 13 · prototype

```
FPCGTableVisualizerInfo FPCGRawBufferDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582947)

<a id="sym-586703"></a>

## IPCGSpatialDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 22 · prototype

```
UE_API void IPCGSpatialDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582948)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586704"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 23 · prototype

```
UE_API FPCGTableVisualizerInfo IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582951)

<a id="sym-586705"></a>

## IPCGSpatialDataVisualization::GetDefaultDomainForInspection

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 26 · function

```
FPCGMetadataDomainID IPCGSpatialDataVisualization::GetDefaultDomainForInspection(const UPCGData * Data) const
```

AST · строки 26–26

```
26 Возвращает PCGMetadataDomainID::Elements
```

<a id="sym-586706"></a>

## IPCGSpatialDataVisualization::GetDomainDisplayNameForInspection

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 27 · prototype

```
UE_API FString IPCGSpatialDataVisualization::GetDomainDisplayNameForInspection(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582958)

<a id="sym-586707"></a>

## IPCGSpatialDataVisualization::GetAllSupportedDomainsForInspection

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 28 · prototype

```
UE_API TArray<FPCGMetadataDomainID> IPCGSpatialDataVisualization::GetAllSupportedDomainsForInspection(const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582959)

<a id="sym-586708"></a>

## IPCGSpatialDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 29 · prototype

```
UE_API FPCGSetupSceneFunc IPCGSpatialDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582960)

<a id="sym-586709"></a>

## IPCGSpatialDataVisualization::CollapseToDebugPointData

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 33 · prototype

```
UE_API const UPCGPointData * IPCGSpatialDataVisualization::CollapseToDebugPointData(FPCGContext * Context,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582956)

<a id="sym-586710"></a>

## IPCGSpatialDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 35 · prototype

```
UE_API const UPCGBasePointData * IPCGSpatialDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582957)

<a id="sym-586711"></a>

## IPCGSpatialDataVisualization::ExecuteDebugDisplayHelper

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSpatialDataVisualization.h, строка 37 · prototype

```
UE_API void IPCGSpatialDataVisualization::ExecuteDebugDisplayHelper(const UPCGData * Data,const FPCGDebugVisualizationSettings & DebugSettings,FPCGContext * Context,AActor * TargetActor,const FPCGCrc & Crc,const TFunction<void (class UInstancedStaticMeshComponent *)> & OnISMCCreatedCallback) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582950)

<a id="sym-586712"></a>

## IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSplineDataVisualization.h, строка 17 · prototype

```
UE_API FPCGTableVisualizerInfo IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582963)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586713"></a>

## IPCGSplineDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSplineDataVisualization.h, строка 18 · prototype

```
UE_API FPCGSetupSceneFunc IPCGSplineDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582966)

<a id="sym-586714"></a>

## IPCGSplineDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGSplineDataVisualization.h, строка 23 · prototype

```
UE_API const UPCGBasePointData * IPCGSplineDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582965)

Комментарий исходника

```
Overrides collapse behavior to show the spline control points.
```

<a id="sym-586715"></a>

## IPCGStaticMeshDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGStaticMeshDataVisualization.h, строка 15 · function

```
void IPCGStaticMeshDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

Границы Ctags · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-586716"></a>

## IPCGStaticMeshDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGStaticMeshDataVisualization.h, строка 16 · prototype

```
FPCGTableVisualizerInfo IPCGStaticMeshDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582968)

<a id="sym-586717"></a>

## IPCGStaticMeshDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGStaticMeshDataVisualization.h, строка 17 · prototype

```
TArray<TSharedPtr<FStreamableHandle>> IPCGStaticMeshDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582969)

<a id="sym-586718"></a>

## IPCGStaticMeshDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGStaticMeshDataVisualization.h, строка 18 · prototype

```
FPCGSetupSceneFunc IPCGStaticMeshDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582970)

<a id="sym-586719"></a>

## FPCGTexture2DArrayDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGTexture2DArrayDataVisualization.h, строка 14 · prototype

```
TArray<TSharedPtr<FStreamableHandle>> FPCGTexture2DArrayDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582972)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-586720"></a>

## FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGTexture2DArrayDataVisualization.h, строка 15 · prototype

```
FPCGSetupSceneFunc FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582973)

<a id="sym-586721"></a>

## FPCGPrimitiveDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 17 · prototype

```
UE_API const UPCGBasePointData * FPCGPrimitiveDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583001)

Комментарий исходника

```
~Begin IPCGSpatialDataVisualization interface
```

<a id="sym-586722"></a>

## FPCGPrimitiveDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 18 · prototype

```
UE_API FPCGSetupSceneFunc FPCGPrimitiveDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583002)

<a id="sym-586723"></a>

## FPCGPrimitiveDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 22 · prototype

```
UE_API void FPCGPrimitiveDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583004)

<a id="sym-586724"></a>

## FPCGVolumeDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 29 · prototype

```
void FPCGVolumeDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583005)

<a id="sym-586725"></a>

## FPCGCollisionShapeDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 36 · prototype

```
void FPCGCollisionShapeDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583006)

<a id="sym-586726"></a>

## FPCGCollisionWrapperDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Public/DataVisualizations/PCGVolumeDataVisualization.h, строка 43 · prototype

```
void FPCGCollisionWrapperDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583007)

<a id="sym-586727"></a>

## IPCGDeltaViewportExtension::~IPCGDeltaViewportExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 72 · prototype

```
IPCGDeltaViewportExtension::~IPCGDeltaViewportExtension()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586728"></a>

## IPCGDeltaViewportExtension::GetDisplayName

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 75 · prototype

```
FText IPCGDeltaViewportExtension::GetDisplayName() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586729"></a>

## IPCGDeltaViewportExtension::GetDeltaName

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 78 · function

```
FName IPCGDeltaViewportExtension::GetDeltaName() const
```

AST · строки 78–78

```
78 Возвращает NAME_None
```

<a id="sym-586730"></a>

## IPCGDeltaViewportExtension::GetSortPriority

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 81 · function

```
int32 IPCGDeltaViewportExtension::GetSortPriority() const
```

AST · строки 81–81

```
81 Возвращает std::numeric_limits<int32>::max()
```

<a id="sym-586731"></a>

## IPCGDeltaViewportExtension::CreateWidget

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 84 · prototype

```
TSharedRef<SWidget> IPCGDeltaViewportExtension::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586732"></a>

## IPCGDeltaViewportExtension::UpdateContext

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 87 · prototype

```
void IPCGDeltaViewportExtension::UpdateContext(const FPCGDeltaViewportContext & Context)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586733"></a>

## IPCGDeltaViewportExtension::RefreshLists

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 90 · prototype

```
void IPCGDeltaViewportExtension::RefreshLists(const FPCGDeltaViewportContext & Context)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586734"></a>

## IPCGDeltaViewportExtension::GetKeyBindings

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 93 · function

```
TArray<FPCGDeltaKeyBinding> IPCGDeltaViewportExtension::GetKeyBindings()
```

AST · строки 93–93

```
93 Возвращает {}
```

<a id="sym-586735"></a>

## IPCGDeltaViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 96 · prototype

```
FLinearColor IPCGDeltaViewportExtension::GetDisplayColor(bool bIsSelected) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586736"></a>

## IPCGDeltaViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 99 · function

```
FTransform IPCGDeltaViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct) const
```

AST · строки 99–102

```
101 Возвращает SourceElementTransform
```

<a id="sym-586737"></a>

## IPCGDeltaViewportExtension::MatchesSourceElement

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 105 · function

```
bool IPCGDeltaViewportExtension::MatchesSourceElement(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct,const double SpatialTolerance) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-586738"></a>

## IPCGDeltaViewportExtension::GetInsertedElements

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 111 · function

```
void IPCGDeltaViewportExtension::GetInsertedElements(const FPCGDeltaCollection & Collection,TArray<FInsertedViewportElement> & OutElements) const
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-586739"></a>

## IPCGDeltaViewportExtension::UsesTRSGizmo

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 114 · function

```
bool IPCGDeltaViewportExtension::UsesTRSGizmo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-586740"></a>

## IPCGDeltaViewportExtension::OnAltDrag

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 117 · function

```
int32 IPCGDeltaViewportExtension::OnAltDrag(FPCGDeltaCollection & Collection,const FTransform & SourceTransform,FPCGDeltaKey & OutDeltaKey) const
```

AST · строки 117–120

```
119 Возвращает INDEX_NONE
```

<a id="sym-586741"></a>

## IPCGDeltaViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 123 · function

```
bool IPCGDeltaViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,int32 ElementIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–126

```
125 Возвращает false
```

<a id="sym-586742"></a>

## IPCGDeltaViewportExtension::CreateNewDelta

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 129 · function

```
void IPCGDeltaViewportExtension::CreateNewDelta(const FPCGDeltaKey & DeltaKey,FPCGDeltaCollection & Collection,const FTransform & OriginalTransform,const FTransform & NewTransform,const FPCGDeltaCreateContext & Context) const
```

AST · строки 129–135

```
135 Пустое тело функции.
```

<a id="sym-586743"></a>

## IPCGDeltaViewportExtension::GetOriginalTransform

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 138 · function

```
FTransform IPCGDeltaViewportExtension::GetOriginalTransform(const FConstStructView DeltaStruct) const
```

AST · строки 138–141

```
140 Возвращает FTransform::Identity
```

<a id="sym-586744"></a>

## IPCGDeltaViewportExtension::CollectRestorableKeys

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 144 · function

```
void IPCGDeltaViewportExtension::CollectRestorableKeys(const FPCGDeltaCollection & Collection,TArray<FPCGDeltaKey> & OutKeys) const
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-586745"></a>

## FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 150 · prototype

```
FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586746"></a>

## FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 151 · prototype

```
FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry(const FPCGDeltaViewportExtensionRegistry &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-586747"></a>

## FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 152 · prototype

```
FPCGDeltaViewportExtensionRegistry::FPCGDeltaViewportExtensionRegistry(FPCGDeltaViewportExtensionRegistry &&)
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586748"></a>

## FPCGDeltaViewportExtensionRegistry::operator =

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 153 · prototype

```
FPCGDeltaViewportExtensionRegistry & FPCGDeltaViewportExtensionRegistry::operator =(const FPCGDeltaViewportExtensionRegistry &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-586749"></a>

## FPCGDeltaViewportExtensionRegistry::operator =

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 154 · prototype

```
FPCGDeltaViewportExtensionRegistry & FPCGDeltaViewportExtensionRegistry::operator =(FPCGDeltaViewportExtensionRegistry &&)
```

Явное объявление · строки 154–154

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-586750"></a>

## FPCGDeltaViewportExtensionRegistry::~FPCGDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 155 · prototype

```
FPCGDeltaViewportExtensionRegistry::~FPCGDeltaViewportExtensionRegistry()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586751"></a>

## FPCGDeltaViewportExtensionRegistry::RegisterInternalExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 158 · prototype

```
void FPCGDeltaViewportExtensionRegistry::RegisterInternalExtension(const UScriptStruct * DeltaStruct,TUniquePtr<IPCGDeltaViewportExtension> Extension)
```

[Разбор связанной реализации](symbols-0584.md#sym-583008)

Комментарий исходника

```
Register an internal viewport extension. Internal extensions are provided by the PCG plugin itself.
```

<a id="sym-586752"></a>

## FPCGDeltaViewportExtensionRegistry::UnregisterAllInternalExtensions

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 161 · prototype

```
void FPCGDeltaViewportExtensionRegistry::UnregisterAllInternalExtensions()
```

[Разбор связанной реализации](symbols-0584.md#sym-583009)

Комментарий исходника

```
Unregister all internal viewport extensions.
```

<a id="sym-586753"></a>

## FPCGDeltaViewportExtensionRegistry::RegisterExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 164 · prototype

```
void FPCGDeltaViewportExtensionRegistry::RegisterExtension(const UScriptStruct * DeltaStruct,TUniquePtr<IPCGDeltaViewportExtension> Extension)
```

[Разбор связанной реализации](symbols-0584.md#sym-583010)

Комментарий исходника

```
Register an external viewport extension. External registrations take priority over internal ones.
```

<a id="sym-586754"></a>

## FPCGDeltaViewportExtensionRegistry::UnregisterExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 167 · prototype

```
void FPCGDeltaViewportExtensionRegistry::UnregisterExtension(const UScriptStruct * DeltaStruct)
```

[Разбор связанной реализации](symbols-0584.md#sym-583011)

Комментарий исходника

```
Unregister an external viewport extension.
```

<a id="sym-586755"></a>

## FPCGDeltaViewportExtensionRegistry::GetExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 171 · function

```
IPCGDeltaViewportExtension * FPCGDeltaViewportExtensionRegistry::GetExtension() const
```

AST · строки 171–171

```
171 Возвращает GetExtension(DeltaType::StaticStruct())
```

<a id="sym-586756"></a>

## FPCGDeltaViewportExtensionRegistry::GetExtension

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 173 · prototype

```
IPCGDeltaViewportExtension * FPCGDeltaViewportExtensionRegistry::GetExtension(const UScriptStruct * DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583012)

<a id="sym-586757"></a>

## FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes

Plugins/PCG/Source/PCGEditor/Public/DeltaViewportExtensions/PCGDeltaViewportExtension.h, строка 176 · prototype

```
TArray<const UScriptStruct * > FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583013)

Комментарий исходника

```
Returns all registered delta struct types (from both internal and external registries, deduplicated).
```

<a id="sym-586758"></a>

## IPCGDeltaVisualization::~IPCGDeltaVisualization

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualization.h, строка 36 · prototype

```
IPCGDeltaVisualization::~IPCGDeltaVisualization()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586759"></a>

## IPCGDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualization.h, строка 39 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> IPCGDeltaVisualization::GetColumnInfos() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586760"></a>

## IPCGDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualization.h, строка 42 · prototype

```
FText IPCGDeltaVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-586761"></a>

## IPCGDeltaVisualization::CreateCellWidget

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualization.h, строка 48 · function

```
TSharedPtr<SWidget> IPCGDeltaVisualization::CreateCellWidget(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-586762"></a>

## FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 12 · prototype

```
FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586763"></a>

## FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 13 · prototype

```
FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry(const FPCGDeltaVisualizationRegistry &)
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-586764"></a>

## FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 14 · prototype

```
FPCGDeltaVisualizationRegistry::FPCGDeltaVisualizationRegistry(FPCGDeltaVisualizationRegistry &&)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586765"></a>

## FPCGDeltaVisualizationRegistry::operator =

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 15 · prototype

```
FPCGDeltaVisualizationRegistry & FPCGDeltaVisualizationRegistry::operator =(const FPCGDeltaVisualizationRegistry &)
```

Явное объявление · строки 15–15

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-586766"></a>

## FPCGDeltaVisualizationRegistry::operator =

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 16 · prototype

```
FPCGDeltaVisualizationRegistry & FPCGDeltaVisualizationRegistry::operator =(FPCGDeltaVisualizationRegistry &&)
```

Явное объявление · строки 16–16

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-586767"></a>

## FPCGDeltaVisualizationRegistry::~FPCGDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 17 · prototype

```
FPCGDeltaVisualizationRegistry::~FPCGDeltaVisualizationRegistry()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-586768"></a>

## FPCGDeltaVisualizationRegistry::RegisterDeltaVisualization

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 20 · prototype

```
void FPCGDeltaVisualizationRegistry::RegisterDeltaVisualization(const UScriptStruct * DeltaStruct,TUniquePtr<const IPCGDeltaVisualization> Visualization)
```

[Разбор связанной реализации](symbols-0584.md#sym-583250)

Комментарий исходника

```
Register an external delta visualization.
```

<a id="sym-586769"></a>

## FPCGDeltaVisualizationRegistry::UnregisterDeltaVisualization

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 23 · prototype

```
void FPCGDeltaVisualizationRegistry::UnregisterDeltaVisualization(const UScriptStruct * DeltaStruct)
```

[Разбор связанной реализации](symbols-0584.md#sym-583251)

Комментарий исходника

```
Unregister an external delta visualization.
```

<a id="sym-586770"></a>

## FPCGDeltaVisualizationRegistry::GetDeltaVisualization

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 26 · function

```
const IPCGDeltaVisualization * FPCGDeltaVisualizationRegistry::GetDeltaVisualization() const
```

AST · строки 26–26

```
26 Возвращает GetDeltaVisualization(DeltaType::StaticStruct())
```

<a id="sym-586771"></a>

## FPCGDeltaVisualizationRegistry::GetDeltaVisualization

Plugins/PCG/Source/PCGEditor/Public/DeltaVisualizations/PCGDeltaVisualizationRegistry.h, строка 28 · prototype

```
const IPCGDeltaVisualization * FPCGDeltaVisualizationRegistry::GetDeltaVisualization(const UScriptStruct * DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583252)

<a id="sym-586772"></a>

## FEnumSelectorDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FEnumSelectorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FEnumSelectorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FEnumSelectorDetails)
```

<a id="sym-586773"></a>

## FEnumSelectorDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 23 · prototype

```
void FEnumSelectorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583253)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-586774"></a>

## FEnumSelectorDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 25 · function

```
void FEnumSelectorDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-586775"></a>

## FEnumSelectorDetails::StripEnumClassName

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 33 · prototype

```
FText FEnumSelectorDetails::StripEnumClassName(FName EnumValueName)
```

[Разбор связанной реализации](symbols-0584.md#sym-583256)

Комментарий исходника

```
Strips the enum class from the enum value name: EnumClass::EnumValue -> EnumValue.
```

<a id="sym-586776"></a>

## FEnumSelectorDetails::GetEnumSelector

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 36 · prototype

```
FEnumSelector * FEnumSelectorDetails::GetEnumSelector()
```

[Разбор связанной реализации](symbols-0584.md#sym-583257)

<a id="sym-586777"></a>

## FEnumSelectorDetails::GetEnumSelector

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 38 · prototype

```
const FEnumSelector * FEnumSelectorDetails::GetEnumSelector() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583258)

<a id="sym-586778"></a>

## FEnumSelectorDetails::GetSelectedEnumClass

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 41 · prototype

```
UEnum * FEnumSelectorDetails::GetSelectedEnumClass() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583259)

Комментарий исходника

```
Helper to convert the drop down selection into an enum class.
```

<a id="sym-586779"></a>

## FEnumSelectorDetails::GetSelectedEnumValue

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 44 · prototype

```
int64 FEnumSelectorDetails::GetSelectedEnumValue() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583260)

Комментарий исходника

```
Helper to convert the drop down selection into an enum value.
```

<a id="sym-586780"></a>

## FEnumSelectorDetails::SetSelectorEnumClass

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 47 · prototype

```
void FEnumSelectorDetails::SetSelectorEnumClass(UEnum * Class)
```

[Разбор связанной реализации](symbols-0584.md#sym-583261)

Комментарий исходника

```
Sets the selector enum class and calls the property update functions.
```

<a id="sym-586781"></a>

## FEnumSelectorDetails::SetSelectorEnumValue

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 50 · prototype

```
void FEnumSelectorDetails::SetSelectorEnumValue(const int64 Value)
```

[Разбор связанной реализации](symbols-0584.md#sym-583262)

Комментарий исходника

```
Sets the selector enum value and calls the property update functions.
```

<a id="sym-586782"></a>

## FEnumSelectorDetails::UpdateEnumClass

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 53 · prototype

```
void FEnumSelectorDetails::UpdateEnumClass(const TSharedPtr<FString> & EnumString)
```

[Разбор связанной реализации](symbols-0584.md#sym-583263)

Комментарий исходника

```
Updates the enum class from the SSearchableComboBox item type.
```

<a id="sym-586783"></a>

## FEnumSelectorDetails::UpdateEnumValue

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 56 · prototype

```
void FEnumSelectorDetails::UpdateEnumValue(FName ValueName)
```

[Разбор связанной реализации](symbols-0584.md#sym-583264)

Комментарий исходника

```
Updates the enum value from the SComboBox item type.
```

<a id="sym-586784"></a>

## FEnumSelectorDetails::InitializeClassComboBox

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 58 · prototype

```
void FEnumSelectorDetails::InitializeClassComboBox()
```

[Разбор связанной реализации](symbols-0584.md#sym-583265)

<a id="sym-586785"></a>

## FEnumSelectorDetails::InitializeClassComboBoxSelection

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 59 · prototype

```
void FEnumSelectorDetails::InitializeClassComboBoxSelection()
```

[Разбор связанной реализации](symbols-0584.md#sym-583267)

<a id="sym-586786"></a>

## FEnumSelectorDetails::OnClassComboSelectionChanged

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 61 · prototype

```
void FEnumSelectorDetails::OnClassComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0584.md#sym-583269)

<a id="sym-586787"></a>

## FEnumSelectorDetails::OnValueComboSelectionChanged

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 62 · prototype

```
void FEnumSelectorDetails::OnValueComboSelectionChanged(FName InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0584.md#sym-583270)

<a id="sym-586788"></a>

## FEnumSelectorDetails::ReloadValueOptions

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 65 · prototype

```
void FEnumSelectorDetails::ReloadValueOptions()
```

[Разбор связанной реализации](symbols-0584.md#sym-583271)

Комментарий исходника

```
Reloads the enum values associated with an enum class, once a different enum class has been selected.
```

<a id="sym-586789"></a>

## FEnumSelectorDetails::IsValueSelectionVisible

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 68 · prototype

```
EVisibility FEnumSelectorDetails::IsValueSelectionVisible() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583272)

Комментарий исходника

```
Returns true only if the selector and enum class are both valid, false otherwise.
```

<a id="sym-586790"></a>

## FEnumSelectorDetails::GetSelectedEnumClassText

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 71 · prototype

```
FText FEnumSelectorDetails::GetSelectedEnumClassText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583273)

Комментарий исходника

```
Gets the display text for the currently selected enum class.
```

<a id="sym-586791"></a>

## FEnumSelectorDetails::GetSelectedEnumValueText

Plugins/PCG/Source/PCGEditor/Public/Details/EnumSelectorDetails.h, строка 74 · prototype

```
FText FEnumSelectorDetails::GetSelectedEnumValueText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583274)

Комментарий исходника

```
Gets the display text for the currently selected enum value.
```

<a id="sym-586792"></a>

## FPCGAttributePropertySelectorDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FPCGAttributePropertySelectorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPCGAttributePropertySelectorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPCGAttributePropertySelectorDetails)
```

<a id="sym-586793"></a>

## FPCGAttributePropertySelectorDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 26 · prototype

```
void FPCGAttributePropertySelectorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583286)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-586794"></a>

## FPCGAttributePropertySelectorDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 27 · function

```
void FPCGAttributePropertySelectorDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-586795"></a>

## FPCGAttributePropertySelectorDetails::AddExtractor

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 30 · prototype

```
void FPCGAttributePropertySelectorDetails::AddExtractor(FName InExtractor)
```

[Разбор связанной реализации](symbols-0584.md#sym-583308)

<a id="sym-586796"></a>

## FPCGAttributePropertySelectorDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 34 · prototype

```
TTuple<FPropertyAccess::Result,const FPCGAttributePropertySelector * > FPCGAttributePropertySelectorDetails::GetStruct() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583296)

Комментарий исходника

```
Return the result of GetValueData on the PropertyHandle. The output struct will be the first valid selector.
```

<a id="sym-586797"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 36 · prototype

```
TSharedRef<SWidget> FPCGAttributePropertySelectorDetails::GenerateExtraMenu()
```

[Разбор связанной реализации](symbols-0584.md#sym-583290)

<a id="sym-586798"></a>

## FPCGAttributePropertySelectorDetails::ExtraMenuVisibility

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 37 · prototype

```
EVisibility FPCGAttributePropertySelectorDetails::ExtraMenuVisibility() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583288)

<a id="sym-586799"></a>

## FPCGAttributePropertySelectorDetails::IsEnabled

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 38 · prototype

```
bool FPCGAttributePropertySelectorDetails::IsEnabled() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583289)

<a id="sym-586800"></a>

## FPCGAttributePropertySelectorDetails::GetText

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 40 · prototype

```
FText FPCGAttributePropertySelectorDetails::GetText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583297)

<a id="sym-586801"></a>

## FPCGAttributePropertySelectorDetails::SetText

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 41 · prototype

```
void FPCGAttributePropertySelectorDetails::SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0584.md#sym-583298)

<a id="sym-586802"></a>

## FPCGAttributePropertySelectorDetails::SetPointProperty

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 42 · prototype

```
void FPCGAttributePropertySelectorDetails::SetPointProperty(EPCGPointProperties EnumValue)
```

[Разбор связанной реализации](symbols-0584.md#sym-583300)

<a id="sym-586803"></a>

## FPCGAttributePropertySelectorDetails::SetAttributeName

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 43 · prototype

```
void FPCGAttributePropertySelectorDetails::SetAttributeName(FName NewName)
```

[Разбор связанной реализации](symbols-0584.md#sym-583302)

<a id="sym-586804"></a>

## FPCGAttributePropertySelectorDetails::SetExtraProperty

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 44 · prototype

```
void FPCGAttributePropertySelectorDetails::SetExtraProperty(EPCGExtraProperties EnumValue)
```

[Разбор связанной реализации](symbols-0584.md#sym-583304)

<a id="sym-586805"></a>

## FPCGAttributePropertySelectorDetails::SetSelector

Plugins/PCG/Source/PCGEditor/Public/Details/PCGAttributePropertySelectorDetails.h, строка 45 · prototype

```
void FPCGAttributePropertySelectorDetails::SetSelector(FPCGAttributePropertySelector InSelector)
```

[Разбор связанной реализации](symbols-0584.md#sym-583306)

<a id="sym-586806"></a>

## FPCGBlueprintSettingsDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGBlueprintSettingsDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FPCGBlueprintSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583310)

<a id="sym-586807"></a>

## FPCGBlueprintSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGBlueprintSettingsDetails.h, строка 21 · prototype

```
void FPCGBlueprintSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583311)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-586808"></a>

## FPCGBlueprintSettingsDetails::AddCallInEditorMethods

Plugins/PCG/Source/PCGEditor/Public/Details/PCGBlueprintSettingsDetails.h, строка 26 · prototype

```
void FPCGBlueprintSettingsDetails::AddCallInEditorMethods(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583312)

Комментарий исходника

```
Creates a button strip in each category that contains reflected functions marked as CallInEditor
```

<a id="sym-586809"></a>

## FPCGBlueprintSettingsDetails::OnExecuteCallInEditorFunction

Plugins/PCG/Source/PCGEditor/Public/Details/PCGBlueprintSettingsDetails.h, строка 29 · prototype

```
FReply FPCGBlueprintSettingsDetails::OnExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> WeakFunctionPtr)
```

[Разбор связанной реализации](symbols-0584.md#sym-583316)

Комментарий исходника

```
Executes the specified method on the selected objects
```

<a id="sym-586810"></a>

## FPCGComponentDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGComponentDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FPCGComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583318)

<a id="sym-586811"></a>

## FPCGComponentDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGComponentDetails.h, строка 18 · prototype

```
void FPCGComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583319)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-586812"></a>

## FPCGComponentDetails::GatherExecutionSourcesFromSelection

Plugins/PCG/Source/PCGEditor/Public/Details/PCGComponentDetails.h, строка 22 · prototype

```
TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> FPCGComponentDetails::GatherExecutionSourcesFromSelection(const TArray<TWeakObjectPtr<UObject>> & InObjectSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583317)

<a id="sym-586813"></a>

## FPCGComponentDetails::AddDefaultProperties

Plugins/PCG/Source/PCGEditor/Public/Details/PCGComponentDetails.h, строка 23 · function

```
bool FPCGComponentDetails::AddDefaultProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-586814"></a>

## FPCGCustomHLSLSettingsDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGCustomHLSLSettingsDetails.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FPCGCustomHLSLSettingsDetails::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FPCGCustomHLSLSettingsDetails>()
```

<a id="sym-586815"></a>

## FPCGCustomHLSLSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGCustomHLSLSettingsDetails.h, строка 21 · prototype

```
void FPCGCustomHLSLSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583338)

<a id="sym-586816"></a>

## FPCGCustomHLSLSettingsDetails::GetPCGEditor

Plugins/PCG/Source/PCGEditor/Public/Details/PCGCustomHLSLSettingsDetails.h, строка 24 · prototype

```
TWeakPtr<FPCGEditor> FPCGCustomHLSLSettingsDetails::GetPCGEditor(const TArray<TWeakObjectPtr<UObject>> & InObjectsBeingCustomized)
```

Реализация для этой записи пока не установлена.

<a id="sym-586817"></a>

## FPCGDataTypeIdentifierDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FPCGDataTypeIdentifierDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPCGDataTypeIdentifierDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FPCGDataTypeIdentifierDetails)
```

<a id="sym-586818"></a>

## FPCGDataTypeIdentifierDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 22 · prototype

```
void FPCGDataTypeIdentifierDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583346)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-586819"></a>

## FPCGDataTypeIdentifierDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 23 · function

```
void FPCGDataTypeIdentifierDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-586820"></a>

## FPCGDataTypeIdentifierDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 27 · prototype

```
FPCGDataTypeIdentifier * FPCGDataTypeIdentifierDetails::GetStruct()
```

[Разбор связанной реализации](symbols-0584.md#sym-583353)

<a id="sym-586821"></a>

## FPCGDataTypeIdentifierDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 28 · prototype

```
const FPCGDataTypeIdentifier * FPCGDataTypeIdentifierDetails::GetStruct() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583354)

<a id="sym-586822"></a>

## FPCGDataTypeIdentifierDetails::GetText

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 30 · prototype

```
FText FPCGDataTypeIdentifierDetails::GetText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583351)

<a id="sym-586823"></a>

## FPCGDataTypeIdentifierDetails::GetTooltip

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 31 · prototype

```
FText FPCGDataTypeIdentifierDetails::GetTooltip() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583352)

<a id="sym-586824"></a>

## FPCGDataTypeIdentifierDetails::OnGetMenuContent

Plugins/PCG/Source/PCGEditor/Public/Details/PCGDataTypeIdentifierDetails.h, строка 32 · prototype

```
TSharedRef<SWidget> FPCGDataTypeIdentifierDetails::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0584.md#sym-583348)

<a id="sym-586825"></a>

## FPCGEditableUserParameterDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGEditableUserParameterDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FPCGEditableUserParameterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583355)

<a id="sym-586826"></a>

## FPCGEditableUserParameterDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGEditableUserParameterDetails.h, строка 20 · prototype

```
void FPCGEditableUserParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583356)

<a id="sym-586827"></a>

## FPCGEditableUserParameterDetails::IsAllowedToTick

Plugins/PCG/Source/PCGEditor/Public/Details/PCGEditableUserParameterDetails.h, строка 23 · function

```
bool FPCGEditableUserParameterDetails::IsAllowedToTick() const
```

Возвращает результат ParentDetailsView.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ParentDetailsView.IsValid()
```

<a id="sym-586828"></a>

## FPCGEditableUserParameterDetails::Tick

Plugins/PCG/Source/PCGEditor/Public/Details/PCGEditableUserParameterDetails.h, строка 24 · prototype

```
void FPCGEditableUserParameterDetails::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0584.md#sym-583359)

<a id="sym-586829"></a>

## FPCGEditableUserParameterDetails::GetStatId

Plugins/PCG/Source/PCGEditor/Public/Details/PCGEditableUserParameterDetails.h, строка 25 · prototype

```
TStatId FPCGEditableUserParameterDetails::GetStatId() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583360)

<a id="sym-586830"></a>

## FPCGGraphDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FPCGGraphDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583361)

<a id="sym-586831"></a>

## FPCGGraphDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphDetails.h, строка 15 · prototype

```
void FPCGGraphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583362)

<a id="sym-586832"></a>

## FPCGGraphInstanceDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphInstanceDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FPCGGraphInstanceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583368)

<a id="sym-586833"></a>

## FPCGGraphInstanceDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphInstanceDetails.h, строка 18 · prototype

```
void FPCGGraphInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583369)

<a id="sym-586834"></a>

## FPCGGraphInstanceDetails::SaveInstanceButtonEnabled

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphInstanceDetails.h, строка 21 · prototype

```
bool FPCGGraphInstanceDetails::SaveInstanceButtonEnabled() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583370)

<a id="sym-586835"></a>

## FPCGGraphInstanceDetails::OnSaveInstanceClicked

Plugins/PCG/Source/PCGEditor/Public/Details/PCGGraphInstanceDetails.h, строка 22 · prototype

```
FReply FPCGGraphInstanceDetails::OnSaveInstanceClicked()
```

[Разбор связанной реализации](symbols-0584.md#sym-583371)

<a id="sym-586836"></a>

## FPCGInteractiveToolSettingsDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FPCGInteractiveToolSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583399)

<a id="sym-586837"></a>

## FPCGInteractiveToolSettingsDetails::FPCGInteractiveToolSettingsDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 18 · prototype

```
FPCGInteractiveToolSettingsDetails::FPCGInteractiveToolSettingsDetails()
```

[Разбор связанной реализации](symbols-0584.md#sym-583400)

<a id="sym-586838"></a>

## FPCGInteractiveToolSettingsDetails::RegisterDelegates

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 21 · prototype

```
void FPCGInteractiveToolSettingsDetails::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0584.md#sym-583402)

<a id="sym-586839"></a>

## FPCGInteractiveToolSettingsDetails::UnregisterDelegates

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 22 · prototype

```
void FPCGInteractiveToolSettingsDetails::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0584.md#sym-583403)

<a id="sym-586840"></a>

## FPCGInteractiveToolSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 24 · prototype

```
void FPCGInteractiveToolSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583404)

<a id="sym-586841"></a>

## FPCGInteractiveToolSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 25 · prototype

```
void FPCGInteractiveToolSettingsDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583405)

<a id="sym-586842"></a>

## FPCGInteractiveToolSettingsDetails::Rebuild

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 27 · prototype

```
void FPCGInteractiveToolSettingsDetails::Rebuild(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0584.md#sym-583406)

<a id="sym-586843"></a>

## FPCGInteractiveToolSettingsDetails::GetResetToolDataButtonText

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 29 · prototype

```
FText FPCGInteractiveToolSettingsDetails::GetResetToolDataButtonText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583407)

<a id="sym-586844"></a>

## FPCGInteractiveToolSettingsDetails::IsResetToolDataButtonVisible

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 30 · prototype

```
EVisibility FPCGInteractiveToolSettingsDetails::IsResetToolDataButtonVisible() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583409)

<a id="sym-586845"></a>

## FPCGInteractiveToolSettingsDetails::ResetToolData

Plugins/PCG/Source/PCGEditor/Public/Details/PCGInteractiveToolSettingsDetails.h, строка 31 · prototype

```
FReply FPCGInteractiveToolSettingsDetails::ResetToolData() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583408)

<a id="sym-586846"></a>

## FPCGRaycastFilterRuleCollectionDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FPCGRaycastFilterRuleCollectionDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FPCGRaycastFilterRuleCollectionDetails>()
```

<a id="sym-586847"></a>

## FPCGRaycastFilterRuleCollectionDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 19 · prototype

```
void FPCGRaycastFilterRuleCollectionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583410)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-586848"></a>

## FPCGRaycastFilterRuleCollectionDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 20 · prototype

```
void FPCGRaycastFilterRuleCollectionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583411)

<a id="sym-586849"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 24 · prototype

```
void FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement(TSharedRef<IPropertyHandle> RaycastRuleArrayElementHandle,int32 ArrayIndex,IDetailChildrenBuilder & DetailChildrenBuilder,TSharedPtr<IPropertyUtilities> PropertyUtilities) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583412)

<a id="sym-586850"></a>

## FPCGRaycastFilterRuleCollectionDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 26 · prototype

```
FPCGRaycastFilterRuleCollection * FPCGRaycastFilterRuleCollectionDetails::GetStruct()
```

[Разбор связанной реализации](symbols-0584.md#sym-583417)

<a id="sym-586851"></a>

## FPCGRaycastFilterRuleCollectionDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Public/Details/PCGRaycastFilterRuleCollectionDetails.h, строка 27 · prototype

```
const FPCGRaycastFilterRuleCollection * FPCGRaycastFilterRuleCollectionDetails::GetStruct() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583418)

<a id="sym-586852"></a>

## FPCGVolumeDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Public/Details/PCGVolumeDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FPCGVolumeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583419)

<a id="sym-586853"></a>

## FPCGVolumeDetails::GatherExecutionSourcesFromSelection

Plugins/PCG/Source/PCGEditor/Public/Details/PCGVolumeDetails.h, строка 16 · prototype

```
TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> FPCGVolumeDetails::GatherExecutionSourcesFromSelection(const TArray<TWeakObjectPtr<UObject>> & InObjectSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583420)

Комментарий исходника

```
~Begin FPCGComponentDetails interface
```

<a id="sym-586854"></a>

## FPCGVolumeDetails::AddDefaultProperties

Plugins/PCG/Source/PCGEditor/Public/Details/PCGVolumeDetails.h, строка 17 · function

```
bool FPCGVolumeDetails::AddDefaultProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-586855"></a>

## FPCGEditorInspectionDataEntry::IsValid

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 20 · prototype

```
bool FPCGEditorInspectionDataEntry::IsValid() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584184)

<a id="sym-586856"></a>

## FPCGEditorInspectionDataEntry::Clear

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 21 · prototype

```
void FPCGEditorInspectionDataEntry::Clear()
```

[Разбор связанной реализации](symbols-0585.md#sym-584185)

<a id="sym-586857"></a>

## FPCGEditorInspectionDataEntrySetupParams::FPCGEditorInspectionDataEntrySetupParams

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 26 · function

```
FPCGEditorInspectionDataEntrySetupParams::FPCGEditorInspectionDataEntrySetupParams(int32 InEntryIndex,const UPCGEditorGraphNodeBase * InNode,FName InPinName=NAME_None,bool bInIsOutputPin=true)
```

AST · строки 26–31

```
27 Инициализирует — : EntryIndex(InEntryIndex) , Node(InNode) , PinName(InPinName) , bIsOutputPin(bInIsOutputPin)
31 Пустое тело функции.
```

<a id="sym-586858"></a>

## FPCGEditorInspectionDataEntrySetupParams::FPCGEditorInspectionDataEntrySetupParams

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 33 · function

```
FPCGEditorInspectionDataEntrySetupParams::FPCGEditorInspectionDataEntrySetupParams(int32 InEntryIndex,const UPCGEditorGraphNodeBase * InNode,int32 InPinIndex=INDEX_NONE,bool bInIsOutputPin=true)
```

AST · строки 33–38

```
34 Инициализирует — : EntryIndex(InEntryIndex) , Node(InNode) , PinIndex(InPinIndex) , bIsOutputPin(bInIsOutputPin)
38 Пустое тело функции.
```

<a id="sym-586859"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 49 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnInspectedStackChanged,const FPCGStack &)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInspectedStackChanged,const FPCGStack &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-586860"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 50 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInspectionEntryChanged,const FPCGEditorInspectionDataEntry &,int32)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInspectionEntryChanged,const FPCGEditorInspectionDataEntry &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-586861"></a>

## FPCGEditorInspectionDataManager::Cleanup

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 63 · prototype

```
void FPCGEditorInspectionDataManager::Cleanup()
```

[Разбор связанной реализации](symbols-0585.md#sym-584186)

<a id="sym-586862"></a>

## FPCGEditorInspectionDataManager::GetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 65 · function

```
const FPCGStack & FPCGEditorInspectionDataManager::GetStackBeingInspected() const
```

Границы Ctags · строки 65–65

```
65 Возвращает StackBeingInspected
```

<a id="sym-586863"></a>

## FPCGEditorInspectionDataManager::SetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 66 · prototype

```
void FPCGEditorInspectionDataManager::SetStackBeingInspected(const FPCGStack & FullStack)
```

[Разбор связанной реализации](symbols-0585.md#sym-584187)

<a id="sym-586864"></a>

## FPCGEditorInspectionDataManager::GetPCGSourceBeingInspected

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 68 · function

```
IPCGGraphExecutionSource * FPCGEditorInspectionDataManager::GetPCGSourceBeingInspected() const
```

AST · строки 68–68

```
68 Возвращает const_cast<IPCGGraphExecutionSource*>(StackBeingInspected.GetRootSource())
```

<a id="sym-586865"></a>

## FPCGEditorInspectionDataManager::OnSourceGenerated

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 70 · prototype

```
void FPCGEditorInspectionDataManager::OnSourceGenerated(IPCGGraphExecutionSource * InSource) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584188)

<a id="sym-586866"></a>

## FPCGEditorInspectionDataManager::GetInspectionData

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 73 · function

```
const FPCGDataCollection * FPCGEditorInspectionDataManager::GetInspectionData(const FPCGEditorInspectionDataEntrySetupParams & InParams) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–73

```
73 Возвращает nullptr
```

<a id="sym-586867"></a>

## FPCGEditorInspectionDataManager::GetInspectionDataPtr

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 75 · prototype

```
const TSharedPtr<FPCGInspectionData> FPCGEditorInspectionDataManager::GetInspectionDataPtr(const FPCGEditorInspectionDataEntrySetupParams & InParams) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584189)

<a id="sym-586868"></a>

## FPCGEditorInspectionDataManager::InspectData

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 76 · prototype

```
bool FPCGEditorInspectionDataManager::InspectData(const FPCGEditorInspectionDataEntrySetupParams & InParams,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584190)

<a id="sym-586869"></a>

## FPCGEditorInspectionDataManager::SetupInspectionEntry

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 78 · prototype

```
void FPCGEditorInspectionDataManager::SetupInspectionEntry(const FPCGEditorInspectionDataEntrySetupParams & InParams)
```

[Разбор связанной реализации](symbols-0585.md#sym-584191)

<a id="sym-586870"></a>

## FPCGEditorInspectionDataManager::GetInspectionEntry

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 82 · prototype

```
const FPCGEditorInspectionDataEntry & FPCGEditorInspectionDataManager::GetInspectionEntry(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0585.md#sym-584192)

Комментарий исходника

```
Return the entry at EntryIndex. Must be within 0 and NumberOfEntries - 1.
If the entry is invalid at this index, return the first one (so multiple widget would show the same thing).
```

<a id="sym-586871"></a>

## FPCGEditorInspectionDataManager::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 85 · prototype

```
void FPCGEditorInspectionDataManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0585.md#sym-584193)

Комментарий исходника

```
Add UObject references for GC
```

<a id="sym-586872"></a>

## FPCGEditorInspectionDataManager::ConstructEntry

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 91 · prototype

```
void FPCGEditorInspectionDataManager::ConstructEntry(const FPCGEditorInspectionDataEntrySetupParams & InParams,FPCGEditorInspectionDataEntry & OutEntry) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584194)

<a id="sym-586873"></a>

## FPCGEditorInspectionDataManager::GetInspectionDataParams

Plugins/PCG/Source/PCGEditor/Public/Managers/PCGEditorInspectionDataManager.h, строка 93 · prototype

```
bool FPCGEditorInspectionDataManager::GetInspectionDataParams(const FPCGEditorInspectionDataEntrySetupParams & InParams,FPCGStack & OutStack,UPCGPin const * & OutPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584196)

<a id="sym-586874"></a>

## UPCGEditorGraphNode::Construct

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 22 · prototype

```
void UPCGEditorGraphNode::Construct(UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584198)

<a id="sym-586875"></a>

## UPCGEditorGraphNode::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 25 · prototype

```
FText UPCGEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584199)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-586876"></a>

## UPCGEditorGraphNode::GetNodeContextMenuActions

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 26 · prototype

```
void UPCGEditorGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584200)

<a id="sym-586877"></a>

## UPCGEditorGraphNode::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 27 · prototype

```
void UPCGEditorGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0585.md#sym-584201)

<a id="sym-586878"></a>

## UPCGEditorGraphNode::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 28 · prototype

```
TSharedPtr<SGraphNode> UPCGEditorGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584202)

<a id="sym-586879"></a>

## UPCGEditorGraphNode::OnRenameNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 29 · prototype

```
void UPCGEditorGraphNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584205)

<a id="sym-586880"></a>

## UPCGEditorGraphNode::ShouldDrawCompact

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 33 · prototype

```
bool UPCGEditorGraphNode::ShouldDrawCompact() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584203)

Комментарий исходника

```
Puts node title on node body, reducing overall node size
```

<a id="sym-586881"></a>

## UPCGEditorGraphNode::GetCompactNodeIcon

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 36 · prototype

```
bool UPCGEditorGraphNode::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584204)

Комментарий исходника

```
Returns custom compact node icon if available
```

<a id="sym-586882"></a>

## UPCGEditorGraphNode::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNode.h, строка 39 · prototype

```
bool UPCGEditorGraphNode::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0585.md#sym-584206)

Комментарий исходника

```
Validate that this is an acceptable name to rename this node.
```

<a id="sym-586883"></a>

## UPCGEditorGraphNodeBase::UPCGEditorGraphNodeBase

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 38 · prototype

```
UPCGEditorGraphNodeBase::UPCGEditorGraphNodeBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0585.md#sym-584213)

<a id="sym-586884"></a>

## UPCGEditorGraphNodeBase::Construct

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 39 · prototype

```
void UPCGEditorGraphNodeBase::Construct(UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584216)

<a id="sym-586885"></a>

## UPCGEditorGraphNodeBase::BeginDestroy

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 42 · prototype

```
void UPCGEditorGraphNodeBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0585.md#sym-584217)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-586886"></a>

## UPCGEditorGraphNodeBase::PostTransacted

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 43 · prototype

```
void UPCGEditorGraphNodeBase::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584219)

<a id="sym-586887"></a>

## UPCGEditorGraphNodeBase::PostLoad

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 44 · prototype

```
void UPCGEditorGraphNodeBase::PostLoad()
```

[Разбор связанной реализации](symbols-0585.md#sym-584220)

<a id="sym-586888"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 48 · prototype

```
void UPCGEditorGraphNodeBase::GetNodeContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584221)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-586889"></a>

## UPCGEditorGraphNodeBase::AutowireNewNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 49 · prototype

```
void UPCGEditorGraphNodeBase::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584235)

<a id="sym-586890"></a>

## UPCGEditorGraphNodeBase::PrepareForCopying

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 50 · prototype

```
void UPCGEditorGraphNodeBase::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0585.md#sym-584236)

<a id="sym-586891"></a>

## UPCGEditorGraphNodeBase::CanCreateUnderSpecifiedSchema

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 51 · prototype

```
bool UPCGEditorGraphNodeBase::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584237)

<a id="sym-586892"></a>

## UPCGEditorGraphNodeBase::ReconstructNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 52 · prototype

```
void UPCGEditorGraphNodeBase::ReconstructNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584275)

<a id="sym-586893"></a>

## UPCGEditorGraphNodeBase::GetNodeTitleColor

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 53 · prototype

```
FLinearColor UPCGEditorGraphNodeBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584277)

<a id="sym-586894"></a>

## UPCGEditorGraphNodeBase::GetNodeBodyTintColor

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 54 · prototype

```
FLinearColor UPCGEditorGraphNodeBase::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584278)

<a id="sym-586895"></a>

## UPCGEditorGraphNodeBase::PostPasteNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 55 · prototype

```
void UPCGEditorGraphNodeBase::PostPasteNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584239)

<a id="sym-586896"></a>

## UPCGEditorGraphNodeBase::GetTooltipText

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 56 · prototype

```
FText UPCGEditorGraphNodeBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584281)

<a id="sym-586897"></a>

## UPCGEditorGraphNodeBase::GetPinHoverText

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 57 · prototype

```
void UPCGEditorGraphNodeBase::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584282)

<a id="sym-586898"></a>

## UPCGEditorGraphNodeBase::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 58 · prototype

```
UObject * UPCGEditorGraphNodeBase::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584284)

<a id="sym-586899"></a>

## UPCGEditorGraphNodeBase::OnUpdateCommentText

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 59 · prototype

```
void UPCGEditorGraphNodeBase::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-0585.md#sym-584285)

<a id="sym-586900"></a>

## UPCGEditorGraphNodeBase::OnCommentBubbleToggled

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 60 · prototype

```
void UPCGEditorGraphNodeBase::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-0585.md#sym-584286)

<a id="sym-586901"></a>

## UPCGEditorGraphNodeBase::PinDefaultValueChanged

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 61 · prototype

```
void UPCGEditorGraphNodeBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584287)

<a id="sym-586902"></a>

## UPCGEditorGraphNodeBase::PinConnectionListChanged

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 62 · prototype

```
void UPCGEditorGraphNodeBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584288)

<a id="sym-586903"></a>

## UPCGEditorGraphNodeBase::FindDiffs

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 63 · prototype

```
void UPCGEditorGraphNodeBase::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

[Разбор связанной реализации](symbols-0585.md#sym-584215)

<a id="sym-586904"></a>

## UPCGEditorGraphNodeBase::CanUserAddRemoveDynamicPins

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 66 · prototype

```
bool UPCGEditorGraphNodeBase::CanUserAddRemoveDynamicPins(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584253)

<a id="sym-586905"></a>

## UPCGEditorGraphNodeBase::OnUserAddDynamicPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 67 · prototype

```
void UPCGEditorGraphNodeBase::OnUserAddDynamicPin(EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0585.md#sym-584292)

<a id="sym-586906"></a>

## UPCGEditorGraphNodeBase::CanUserRemoveDynamicPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 68 · prototype

```
bool UPCGEditorGraphNodeBase::CanUserRemoveDynamicPin(UEdGraphPin * InPinToRemove,EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584293)

<a id="sym-586907"></a>

## UPCGEditorGraphNodeBase::OnUserRemoveDynamicPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 69 · prototype

```
void UPCGEditorGraphNodeBase::OnUserRemoveDynamicPin(UEdGraphPin * InRemovedPin,EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0585.md#sym-584294)

<a id="sym-586908"></a>

## UPCGEditorGraphNodeBase::CanUserRenameDynamicPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 72 · prototype

```
bool UPCGEditorGraphNodeBase::CanUserRenameDynamicPin(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584295)

Комментарий исходника

```
@todo_pcg: Supports the dynamic pin providers only, not the soon to be deprecated PCGSettingsWithDynamicInputs.
```

<a id="sym-586909"></a>

## UPCGEditorGraphNodeBase::OnUserRenameDynamicPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 73 · prototype

```
void UPCGEditorGraphNodeBase::OnUserRenameDynamicPin(UEdGraphPin * InPin,FName NewLabel)
```

[Разбор связанной реализации](symbols-0585.md#sym-584296)

<a id="sym-586910"></a>

## UPCGEditorGraphNodeBase::OnUserAddDynamicInputPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 76 · prototype

```
void UPCGEditorGraphNodeBase::OnUserAddDynamicInputPin()
```

[Разбор связанной реализации](symbols-0585.md#sym-584289)

Комментарий исходника

```
@todo_pcg: To be removed with deprecated PCGSettingsWithDynamicInputs
```

<a id="sym-586911"></a>

## UPCGEditorGraphNodeBase::CanUserRemoveDynamicInputPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 77 · prototype

```
bool UPCGEditorGraphNodeBase::CanUserRemoveDynamicInputPin(UEdGraphPin * InPinToRemove) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584290)

<a id="sym-586912"></a>

## UPCGEditorGraphNodeBase::OnUserRemoveDynamicInputPin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 78 · prototype

```
void UPCGEditorGraphNodeBase::OnUserRemoveDynamicInputPin(UEdGraphPin * InRemovedPin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584291)

<a id="sym-586913"></a>

## UPCGEditorGraphNodeBase::OnConvertNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 80 · prototype

```
void UPCGEditorGraphNodeBase::OnConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0585.md#sym-584297)

<a id="sym-586914"></a>

## UPCGEditorGraphNodeBase::GetPCGNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 82 · function

```
UPCGNode * UPCGEditorGraphNodeBase::GetPCGNode()
```

AST · строки 82–82

```
82 Возвращает PCGNode
```

<a id="sym-586915"></a>

## UPCGEditorGraphNodeBase::GetPCGNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 83 · function

```
const UPCGNode * UPCGEditorGraphNodeBase::GetPCGNode() const
```

AST · строки 83–83

```
83 Возвращает PCGNode
```

<a id="sym-586916"></a>

## UPCGEditorGraphNodeBase::PostCopy

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 84 · prototype

```
void UPCGEditorGraphNodeBase::PostCopy()
```

[Разбор связанной реализации](symbols-0585.md#sym-584238)

<a id="sym-586917"></a>

## UPCGEditorGraphNodeBase::RebuildAfterPaste

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 85 · prototype

```
void UPCGEditorGraphNodeBase::RebuildAfterPaste()
```

[Разбор связанной реализации](symbols-0585.md#sym-584240)

<a id="sym-586918"></a>

## UPCGEditorGraphNodeBase::PostPaste

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 86 · prototype

```
void UPCGEditorGraphNodeBase::PostPaste()
```

[Разбор связанной реализации](symbols-0585.md#sym-584241)

<a id="sym-586919"></a>

## UPCGEditorGraphNodeBase::InitNodeGuid

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 87 · prototype

```
void UPCGEditorGraphNodeBase::InitNodeGuid()
```

[Разбор связанной реализации](symbols-0585.md#sym-584214)

<a id="sym-586920"></a>

## UPCGEditorGraphNodeBase::SetInspected

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 89 · prototype

```
void UPCGEditorGraphNodeBase::SetInspected(bool bInIsInspecting)
```

[Разбор связанной реализации](symbols-0585.md#sym-584242)

<a id="sym-586921"></a>

## UPCGEditorGraphNodeBase::GetInspected

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 90 · prototype

```
bool UPCGEditorGraphNodeBase::GetInspected() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584243)

<a id="sym-586922"></a>

## UPCGEditorGraphNodeBase::SetIsCulledFromExecution

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 93 · function

```
void UPCGEditorGraphNodeBase::SetIsCulledFromExecution(bool bInIsCulledFromExecution)
```

Выполняет присваивание bIsCulledFromExecution из bInIsCulledFromExecution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в bIsCulledFromExecution значение bInIsCulledFromExecution
```

<a id="sym-586923"></a>

## UPCGEditorGraphNodeBase::IsCulledFromExecution

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 94 · function

```
bool UPCGEditorGraphNodeBase::IsCulledFromExecution() const
```

AST · строки 94–94

```
94 Возвращает bIsCulledFromExecution
```

<a id="sym-586924"></a>

## UPCGEditorGraphNodeBase::SetTriggeredGPUUpload

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 96 · function

```
void UPCGEditorGraphNodeBase::SetTriggeredGPUUpload(bool bInTriggeredGPUUpload)
```

Выполняет присваивание bTriggeredGPUUpload из bInTriggeredGPUUpload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в bTriggeredGPUUpload значение bInTriggeredGPUUpload
```

<a id="sym-586925"></a>

## UPCGEditorGraphNodeBase::GetTriggeredGPUUpload

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 97 · function

```
bool UPCGEditorGraphNodeBase::GetTriggeredGPUUpload() const
```

AST · строки 97–97

```
97 Возвращает bTriggeredGPUUpload
```

<a id="sym-586926"></a>

## UPCGEditorGraphNodeBase::SetTriggeredGPUReadback

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 99 · function

```
void UPCGEditorGraphNodeBase::SetTriggeredGPUReadback(bool bInTriggeredGPUReadback)
```

Выполняет присваивание bTriggeredGPUReadback из bInTriggeredGPUReadback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в bTriggeredGPUReadback значение bInTriggeredGPUReadback
```

<a id="sym-586927"></a>

## UPCGEditorGraphNodeBase::GetTriggeredGPUReadback

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 100 · function

```
bool UPCGEditorGraphNodeBase::GetTriggeredGPUReadback() const
```

AST · строки 100–100

```
100 Возвращает bTriggeredGPUReadback
```

<a id="sym-586928"></a>

## UPCGEditorGraphNodeBase::SetAppliedDataOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 102 · function

```
void UPCGEditorGraphNodeBase::SetAppliedDataOverrides(const bool bInAppliedDataOverrides)
```

Выполняет присваивание bAppliedDataOverrides из bInAppliedDataOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в bAppliedDataOverrides значение bInAppliedDataOverrides
```

<a id="sym-586929"></a>

## UPCGEditorGraphNodeBase::GetAppliedDataOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 103 · function

```
bool UPCGEditorGraphNodeBase::GetAppliedDataOverrides() const
```

AST · строки 103–103

```
103 Возвращает bAppliedDataOverrides
```

<a id="sym-586930"></a>

## UPCGEditorGraphNodeBase::SetHasDefinedOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 105 · function

```
void UPCGEditorGraphNodeBase::SetHasDefinedOverrides(const bool bInHasDefinedOverrides)
```

Выполняет присваивание bHasDefinedOverrides из bInHasDefinedOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в bHasDefinedOverrides значение bInHasDefinedOverrides
```

<a id="sym-586931"></a>

## UPCGEditorGraphNodeBase::GetHasDefinedOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 106 · function

```
bool UPCGEditorGraphNodeBase::GetHasDefinedOverrides() const
```

AST · строки 106–106

```
106 Возвращает bHasDefinedOverrides
```

<a id="sym-586932"></a>

## UPCGEditorGraphNodeBase::SetHasOrphanedOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 108 · function

```
void UPCGEditorGraphNodeBase::SetHasOrphanedOverrides(const bool bInHasOrphanedOverrides)
```

Выполняет присваивание bHasOrphanedOverrides из bInHasOrphanedOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в bHasOrphanedOverrides значение bInHasOrphanedOverrides
```

<a id="sym-586933"></a>

## UPCGEditorGraphNodeBase::GetHasOrphanedOverrides

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 109 · function

```
bool UPCGEditorGraphNodeBase::GetHasOrphanedOverrides() const
```

AST · строки 109–109

```
109 Возвращает bHasOrphanedOverrides
```

<a id="sym-586934"></a>

## UPCGEditorGraphNodeBase::EnableDeferredReconstruct

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 112 · prototype

```
void UPCGEditorGraphNodeBase::EnableDeferredReconstruct()
```

[Разбор связанной реализации](symbols-0585.md#sym-584244)

Комментарий исходника

```
Increase deferred reconstruct counter, calls to ReconstructNode will flag reconstruct to happen when count hits zero
```

<a id="sym-586935"></a>

## UPCGEditorGraphNodeBase::DisableDeferredReconstruct

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 114 · prototype

```
void UPCGEditorGraphNodeBase::DisableDeferredReconstruct()
```

[Разбор связанной реализации](symbols-0585.md#sym-584245)

Комментарий исходника

```
Decrease deferred reconstruct counter, ReconstructNode will be called if counter hits zero and the node is flagged for reconstruction
```

<a id="sym-586936"></a>

## UPCGEditorGraphNodeBase::UpdateErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 117 · prototype

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateErrorsAndWarnings()
```

[Разбор связанной реализации](symbols-0585.md#sym-584249)

Комментарий исходника

```
Pulls current errors/warnings state from PCG subsystem.
```

<a id="sym-586937"></a>

## UPCGEditorGraphNodeBase::UpdateStructuralVisualization

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 120 · prototype

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateStructuralVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected,bool bNewlyPlaced=false)
```

[Разбор связанной реализации](symbols-0585.md#sym-584250)

Комментарий исходника

```
If the currently inspected grid size is smaller than the grid size of this node, display transparent.
```

<a id="sym-586938"></a>

## UPCGEditorGraphNodeBase::UpdateGPUVisualization

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 122 · prototype

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateGPUVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected)
```

[Разбор связанной реализации](symbols-0585.md#sym-584251)

<a id="sym-586939"></a>

## UPCGEditorGraphNodeBase::UpdateOverrideVisualization

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 124 · prototype

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateOverrideVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected)
```

[Разбор связанной реализации](symbols-0585.md#sym-584252)

<a id="sym-586940"></a>

## UPCGEditorGraphNodeBase::IsInteractiveNode

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 126 · prototype

```
bool UPCGEditorGraphNodeBase::IsInteractiveNode() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584254)

<a id="sym-586941"></a>

## UPCGEditorGraphNodeBase::IsSettingsDefaultValuesEnabled

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 129 · prototype

```
bool UPCGEditorGraphNodeBase::IsSettingsDefaultValuesEnabled() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584255)

Комментарий исходника

```
The settings support default value inline constants.
```

<a id="sym-586942"></a>

## UPCGEditorGraphNodeBase::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 132 · prototype

```
bool UPCGEditorGraphNodeBase::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584256)

Комментарий исходника

```
The pin has default value inline constants enabled.
```

<a id="sym-586943"></a>

## UPCGEditorGraphNodeBase::IsPinDefaultValueActivated

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 135 · prototype

```
bool UPCGEditorGraphNodeBase::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584257)

Комментарий исходника

```
The pin has a default value and is currently active.
```

<a id="sym-586944"></a>

## UPCGEditorGraphNodeBase::OnUserSetPinDefaultValueActivated

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 138 · prototype

```
void UPCGEditorGraphNodeBase::OnUserSetPinDefaultValueActivated(FName PinLabel,bool bIsActivated) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584258)

Комментарий исходника

```
User activated or deactivated the inline constant value.
```

<a id="sym-586945"></a>

## UPCGEditorGraphNodeBase::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 141 · prototype

```
void UPCGEditorGraphNodeBase::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584259)

Комментарий исходника

```
User is converting the default value type on the pin.
```

<a id="sym-586946"></a>

## UPCGEditorGraphNodeBase::CanConvertToDefaultValueMetadataType

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 144 · prototype

```
bool UPCGEditorGraphNodeBase::CanConvertToDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584260)

Комментарий исходника

```
The target type is valid for this pin's default value and this pin is not already this type.
```

<a id="sym-586947"></a>

## UPCGEditorGraphNodeBase::OnUserResetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 147 · prototype

```
void UPCGEditorGraphNodeBase::OnUserResetPinDefaultValue(FName PinLabel,UEdGraphPin * OutPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584261)

Комментарий исходника

```
User is resetting the inline constant value back to the default.
```

<a id="sym-586948"></a>

## UPCGEditorGraphNodeBase::CanResetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 150 · prototype

```
bool UPCGEditorGraphNodeBase::CanResetPinDefaultValue(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584262)

Комментарий исходника

```
The pin can be reset back to the default value.
```

<a id="sym-586949"></a>

## UPCGEditorGraphNodeBase::GetPinDefaultValueType

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 153 · prototype

```
EPCGMetadataTypes UPCGEditorGraphNodeBase::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584263)

Комментарий исходника

```
Get the default value type on the pin.
```

<a id="sym-586950"></a>

## UPCGEditorGraphNodeBase::HasFlippedTitleLines

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 156 · prototype

```
bool UPCGEditorGraphNodeBase::HasFlippedTitleLines() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584264)

Комментарий исходника

```
Whether to flip the order of the title lines - display generated title first and authored second.
```

<a id="sym-586951"></a>

## UPCGEditorGraphNodeBase::GetAuthoredTitleLine

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 159 · prototype

```
FText UPCGEditorGraphNodeBase::GetAuthoredTitleLine() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584265)

Комментарий исходника

```
Authored part of node title (like "Create Attribute X").
```

<a id="sym-586952"></a>

## UPCGEditorGraphNodeBase::GetGeneratedTitleLine

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 162 · prototype

```
FText UPCGEditorGraphNodeBase::GetGeneratedTitleLine() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584266)

Комментарий исходника

```
Generated part of node title, not user editable (like "X = 5.0").
```

<a id="sym-586953"></a>

## UPCGEditorGraphNodeBase::GetInactiveOutputPinMask

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 165 · function

```
uint64 UPCGEditorGraphNodeBase::GetInactiveOutputPinMask() const
```

AST · строки 165–165

```
165 Возвращает InactiveOutputPinMask
```

<a id="sym-586954"></a>

## UPCGEditorGraphNodeBase::GetGenerationGridSize

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 168 · function

```
uint32 UPCGEditorGraphNodeBase::GetGenerationGridSize() const
```

AST · строки 168–168

```
168 Возвращает GenerationGridSize
```

<a id="sym-586955"></a>

## UPCGEditorGraphNodeBase::GetInspectedGridSize

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 171 · function

```
uint32 UPCGEditorGraphNodeBase::GetInspectedGridSize() const
```

AST · строки 171–171

```
171 Возвращает InspectedGridSize
```

<a id="sym-586956"></a>

## UPCGEditorGraphNodeBase::IsOutputPinActive

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 174 · prototype

```
bool UPCGEditorGraphNodeBase::IsOutputPinActive(const UEdGraphPin * InOutputPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584267)

Комментарий исходника

```
Whether the given output pin was active in the previous execution.
```

<a id="sym-586957"></a>

## UPCGEditorGraphNodeBase::IsCompatible

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 177 · prototype

```
bool UPCGEditorGraphNodeBase::IsCompatible(const UPCGPin * InputPin,const UPCGPin * OutputPin,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584268)

Комментарий исходника

```
Whether this OutputPin can be connected to this InputPin
```

<a id="sym-586958"></a>

## UPCGEditorGraphNodeBase::GetSettings

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 179 · prototype

```
UPCGSettings * UPCGEditorGraphNodeBase::GetSettings() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584270)

<a id="sym-586959"></a>

## UPCGEditorGraphNodeBase::GetDefaultValueInterface

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 180 · prototype

```
IPCGSettingsDefaultValueProvider * UPCGEditorGraphNodeBase::GetDefaultValueInterface() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584271)

<a id="sym-586960"></a>

## UPCGEditorGraphNodeBase::GetDynamicPinsInterface

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 181 · prototype

```
IPCGDynamicPinsProvider * UPCGEditorGraphNodeBase::GetDynamicPinsInterface() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584272)

<a id="sym-586961"></a>

## UPCGEditorGraphNodeBase::DECLARE_DELEGATE

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 183 · prototype

```
UPCGEditorGraphNodeBase::DECLARE_DELEGATE(FOnPCGEditorGraphNodeChanged)
```

Явное объявление · строки 183–183

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPCGEditorGraphNodeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-586962"></a>

## UPCGEditorGraphNodeBase::DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 186 · prototype

```
UPCGEditorGraphNodeBase::DECLARE_DELEGATE_OneParam(FOnRequestPinRename,UEdGraphPin *)
```

Явное объявление · строки 186–186

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestPinRename,UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-586963"></a>

## UPCGEditorGraphNodeBase::GetCachedPinColor

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 190 · prototype

```
FLinearColor UPCGEditorGraphNodeBase::GetCachedPinColor(const UPCGPin * PCGPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584218)

Комментарий исходника

```
Returns the cached wire color for the given pin. Recomputes on first call after any graph change.
```

<a id="sym-586964"></a>

## UPCGEditorGraphNodeBase::ClearPinColorCache

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 191 · function

```
void UPCGEditorGraphNodeBase::ClearPinColorCache()
```

Передаёт управление CachedPinColors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает CachedPinColors.Reset()
```

<a id="sym-586965"></a>

## UPCGEditorGraphNodeBase::GetPinType

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 194 · prototype

```
FEdGraphPinType UPCGEditorGraphNodeBase::GetPinType(const UPCGPin * InPin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584279)

<a id="sym-586966"></a>

## UPCGEditorGraphNodeBase::RebuildEdgesFromPins

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 197 · prototype

```
void UPCGEditorGraphNodeBase::RebuildEdgesFromPins()
```

[Разбор связанной реализации](symbols-0585.md#sym-584246)

Комментарий исходника

```
Create PCG-side edges from editor pins/edges.
```

<a id="sym-586967"></a>

## UPCGEditorGraphNodeBase::RebuildEdgesFromPins_Internal

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 198 · prototype

```
void UPCGEditorGraphNodeBase::RebuildEdgesFromPins_Internal()
```

[Разбор связанной реализации](symbols-0585.md#sym-584247)

<a id="sym-586968"></a>

## UPCGEditorGraphNodeBase::OnNodeChanged

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 200 · prototype

```
void UPCGEditorGraphNodeBase::OnNodeChanged(UPCGNode * InNode,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584248)

<a id="sym-586969"></a>

## UPCGEditorGraphNodeBase::OnPickColor

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 201 · prototype

```
void UPCGEditorGraphNodeBase::OnPickColor()
```

[Разбор связанной реализации](symbols-0585.md#sym-584273)

<a id="sym-586970"></a>

## UPCGEditorGraphNodeBase::CanPickColor

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 202 · function

```
bool UPCGEditorGraphNodeBase::CanPickColor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–202

```
202 Возвращает true
```

<a id="sym-586971"></a>

## UPCGEditorGraphNodeBase::OnColorPicked

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 203 · prototype

```
void UPCGEditorGraphNodeBase::OnColorPicked(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584274)

<a id="sym-586972"></a>

## UPCGEditorGraphNodeBase::UpdateCommentBubblePinned

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 204 · prototype

```
void UPCGEditorGraphNodeBase::UpdateCommentBubblePinned()
```

[Разбор связанной реализации](symbols-0585.md#sym-584298)

<a id="sym-586973"></a>

## UPCGEditorGraphNodeBase::UpdatePosition

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 205 · prototype

```
void UPCGEditorGraphNodeBase::UpdatePosition()
```

[Разбор связанной реализации](symbols-0585.md#sym-584299)

<a id="sym-586974"></a>

## UPCGEditorGraphNodeBase::CreatePins

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 207 · prototype

```
void UPCGEditorGraphNodeBase::CreatePins(const TArray<UPCGPin * > & InInputPins,const TArray<UPCGPin * > & InOutputPins)
```

[Разбор связанной реализации](symbols-0585.md#sym-584301)

<a id="sym-586975"></a>

## UPCGEditorGraphNodeBase::ReconstructNodeOnChange

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 210 · function

```
void UPCGEditorGraphNodeBase::ReconstructNodeOnChange()
```

Передаёт управление ReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает ReconstructNode()
```

<a id="sym-586976"></a>

## UPCGEditorGraphNodeBase::ShouldCreatePin

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 214 · prototype

```
bool UPCGEditorGraphNodeBase::ShouldCreatePin(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584300)

Комментарий исходника

```
Custom logic to hide some pins to the user (by not creating a UI pin, even if the model pin exists).
Useful for deprecation
```

<a id="sym-586977"></a>

## UPCGEditorGraphNodeBase::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 217 · prototype

```
FText UPCGEditorGraphNodeBase::GetPinFriendlyName(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584303)

Комментарий исходника

```
Returns the appropriate pin name to allow for some flexibility
```

<a id="sym-586978"></a>

## UPCGEditorGraphNodeBase::GetGenerationGrid

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 254 · function

```
EPCGHiGenGrid UPCGEditorGraphNodeBase::GetGenerationGrid() const
```

Возвращает результат PCGHiGenGrid::GridSizeToGrid с аргументами GenerationGridSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает PCGHiGenGrid::GridSizeToGrid(GenerationGridSize)
```

<a id="sym-586979"></a>

## UPCGEditorGraphNodeBase::GetInspectedGenerationGrid

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 256 · function

```
EPCGHiGenGrid UPCGEditorGraphNodeBase::GetInspectedGenerationGrid() const
```

Возвращает результат PCGHiGenGrid::GridSizeToGrid с аргументами InspectedGridSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает PCGHiGenGrid::GridSizeToGrid(InspectedGridSize)
```

<a id="sym-586980"></a>

## FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 267 · function

```
FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope(UEdGraphPin * FromPin)
```

AST · строки 267–274

```
268 Инициализирует — : Node(FromPin ? Cast<UPCGEditorGraphNodeBase>(FromPin->GetOwningNode()) : nullptr)
270 Если (Node)
272   Вызывает Node->EnableDeferredReconstruct()
```

<a id="sym-586981"></a>

## FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 276 · function

```
FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope(UPCGEditorGraphNodeBase * InNode)
```

AST · строки 276–283

```
277 Инициализирует — : Node(InNode)
279 Если (Node)
281   Вызывает Node->EnableDeferredReconstruct()
```

<a id="sym-586982"></a>

## FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 285 · prototype

```
FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope(const FPCGDeferNodeReconstructScope &)
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-586983"></a>

## FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 286 · function

```
FPCGDeferNodeReconstructScope::FPCGDeferNodeReconstructScope(FPCGDeferNodeReconstructScope && Other)
```

AST · строки 286–290

```
288 Записывает в Node значение Other.Node
289 Записывает в Other.Node значение nullptr
```

<a id="sym-586984"></a>

## FPCGDeferNodeReconstructScope::operator =

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 292 · prototype

```
FPCGDeferNodeReconstructScope & FPCGDeferNodeReconstructScope::operator =(const FPCGDeferNodeReconstructScope &)
```

Явное объявление · строки 292–292

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-586985"></a>

## FPCGDeferNodeReconstructScope::operator =

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 293 · function

```
FPCGDeferNodeReconstructScope & FPCGDeferNodeReconstructScope::operator =(FPCGDeferNodeReconstructScope && Other)
```

Границы Ctags · строки 293–297

```
295 Вызывает Swap(Node, Other.Node)
296 Возвращает *this
```

<a id="sym-586986"></a>

## FPCGDeferNodeReconstructScope::~FPCGDeferNodeReconstructScope

Plugins/PCG/Source/PCGEditor/Public/Nodes/PCGEditorGraphNodeBase.h, строка 299 · function

```
FPCGDeferNodeReconstructScope::~FPCGDeferNodeReconstructScope()
```

AST · строки 299–306

```
301 Если (Node)
303   Вызывает Node->DisableDeferredReconstruct()
304   Записывает в Node значение nullptr
```

<a id="sym-586987"></a>

## HPCGComponentVisualizerHitProxy::DECLARE_HIT_PROXY

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 32 · prototype

```
HPCGComponentVisualizerHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-586988"></a>

## HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 35 · prototype

```
HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy(const UActorComponent * InComponent,const FPCGStack & InPinStack,int32 InDataIndex,int32 InPointIndex)
```

[Разбор связанной реализации](symbols-0585.md#sym-584510)

Комментарий исходника

```
Regular point constructor.
```

<a id="sym-586989"></a>

## HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 38 · prototype

```
HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy(const UActorComponent * InComponent,const FPCGStack & InPinStack,const FPCGDeltaKey & InInsertedDeltaKey,int32 InInsertedElementIndex)
```

[Разбор связанной реализации](symbols-0585.md#sym-584511)

Комментарий исходника

```
Inserted element constructor.
```

<a id="sym-586990"></a>

## FPCGComponentVisualizer::FPCGComponentVisualizer

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 56 · prototype

```
FPCGComponentVisualizer::FPCGComponentVisualizer()
```

[Разбор связанной реализации](symbols-0585.md#sym-584514)

<a id="sym-586991"></a>

## FPCGComponentVisualizer::OnRegister

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 60 · prototype

```
void FPCGComponentVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-0585.md#sym-584516)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-586992"></a>

## FPCGComponentVisualizer::DrawVisualization

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 61 · prototype

```
void FPCGComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0585.md#sym-584523)

<a id="sym-586993"></a>

## FPCGComponentVisualizer::DrawVisualizationHUD

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 62 · prototype

```
void FPCGComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0585.md#sym-584525)

<a id="sym-586994"></a>

## FPCGComponentVisualizer::VisProxyHandleClick

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 63 · prototype

```
bool FPCGComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0585.md#sym-584526)

<a id="sym-586995"></a>

## FPCGComponentVisualizer::EndEditing

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 64 · prototype

```
void FPCGComponentVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0585.md#sym-584532)

<a id="sym-586996"></a>

## FPCGComponentVisualizer::GetWidgetLocation

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 65 · prototype

```
bool FPCGComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584533)

<a id="sym-586997"></a>

## FPCGComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 66 · prototype

```
bool FPCGComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584534)

<a id="sym-586998"></a>

## FPCGComponentVisualizer::HandleInputDelta

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 67 · prototype

```
bool FPCGComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

[Разбор связанной реализации](symbols-0585.md#sym-584535)

<a id="sym-586999"></a>

## FPCGComponentVisualizer::HandleInputKey

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 68 · prototype

```
bool FPCGComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0585.md#sym-584536)

<a id="sym-587000"></a>

## FPCGComponentVisualizer::GenerateContextMenu

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 69 · prototype

```
TSharedPtr<SWidget> FPCGComponentVisualizer::GenerateContextMenu() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584537)

