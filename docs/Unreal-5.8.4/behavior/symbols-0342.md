# Записи 341001–342000

[По модулям](README.md) · [Предыдущий том](symbols-0341.md) · [Следующий том](symbols-0343.md)

<a id="sym-341001"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 51 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow(FSetCollectionTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 51–193

```
53 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineWidget;
55 Объявляет — TSharedRef<STableRow<FSetCollectionTreeItemPtr>> RowWidget = SNew(STableRow<FSetCollectionTreeItemPtr>, OwnerTable) .Visibility_Lambda([InItem]() { return InItem->bVisible ? EVisibility::Visible : EVisibility::Collapsed; }) .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .OnDragDetected_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { TArray<FAbstractSkeletonSet> Sets; for (const auto& Selected : GetSelectedItems()) { Sets.Add(Selected->Set); } const TSharedRef<FSetDragDropOp> DragDropOp = FSetDragDropOp::New(MoveTemp(Sets)); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnDragEnter_Lambda([InItem, this](const FDragDropEvent& DragDropEvent) { const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>(); if (DragDropOp.IsValid()) { DragDropOp->SetOperation(FSetDragDropOp::EOperation::Reparent, InItem->Set.SetName); } }) .OnDragLeave_Lambda([this](const FDragDropEvent& DragDropEvent) { const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>(); if (DragDropOp.IsValid()) { DragDropOp->ClearOperation(); } }) .OnCanAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FSetCollectionTreeItemPtr TargetTreeItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>(); if (DragDropOp.IsValid()) { bool bAnyDraggedSetAncestorOfTarget = false; for (const FAbstractSkeletonSet& DraggedSet : DragDropOp->GetDraggedSets()) { bAnyDraggedSetAncestorOfTarget |= SetCollection->IsDescendantOf(TargetTreeItem->Set.SetName, DraggedSet.SetName); } if (!bAnyDraggedSetAncestorOfTarget) { ReturnedDropZone = EItemDropZone::OntoItem; } } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FSetCollectionTreeItemPtr TargetTreeItem) -> FReply { const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>(); if (DragDropOp.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("ReparentSets", "Reparent Set(s)")); SetCollection->Modify(); for (const FAbstractSkeletonSet& Set : DragDropOp->GetDraggedSets()) { SetCollection->ReparentSet(Set.SetName, TargetTreeItem->Set.SetName); } return FReply::Handled(); } return FReply::Unhandled(); }) .ShowWires(true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .HighlightText_Lambda([this]() { return FilterText; }) .Text(FText::FromName(InItem->Set.SetName)) .OnVerifyTextChanged_Lambda([InItem, this](const FText& InText, FText& OutErrorMessage) { const FName OldName = InItem->Set.SetName; const FName NewName = FName(InText.ToString()); if (OldName == NewName) { return true; } if (NewName.IsNone()) { OutErrorMessage = LOCTEXT("SetNameInvalid", "Set name cannot be 'None'"); return false; } const bool bSetNameAlreadyExists = SetCollection->HasSet(NewName); if (bSetNameAlreadyExists) { OutErrorMessage = LOCTEXT("SetNameTaken", "Set name already taken"); return false; } return true; }) .OnTextCommitted_Lambda([InItem, this](const FText& InText, ETextCommit::Type CommitInfo) { const FName OldName = InItem->Set.SetName; const FName NewName = FName(InText.ToString()); RenameSet(OldName, NewName); }) ] ];
190 Вызывает InItem->OnRequestRename.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
192 Возвращает RowWidget
```

<a id="sym-341002"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 57 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0102()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [InItem]
58 Возвращает InItem->bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-341003"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 62 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0202(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 62–75

```
61 Захват лямбды — [this]
63 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
65   Объявляет — TArray<FAbstractSkeletonSet> Sets;
66   Перебор — for (const auto& Selected : GetSelectedItems())
68     Вызывает Sets.Add(Selected->Set)
70   Объявляет — const TSharedRef<FSetDragDropOp> DragDropOp = FSetDragDropOp::New(MoveTemp(Sets));
71   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
74 Возвращает FReply::Unhandled()
```

<a id="sym-341004"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 77 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0302(const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [InItem, this]
78 Объявляет — const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>();
79 Если (DragDropOp.IsValid())
81   Вызывает DragDropOp->SetOperation(FSetDragDropOp::EOperation::Reparent, InItem->Set.SetName)
```

<a id="sym-341005"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 85 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0402(const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 85–91

```
84 Захват лямбды — [this]
86 Объявляет — const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>();
87 Если (DragDropOp.IsValid())
89   Вызывает DragDropOp->ClearOperation()
```

<a id="sym-341006"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 93 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0502(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FSetCollectionTreeItemPtr TargetTreeItem)
```

Лямбда AST · строки 93–115

```
92 Захват лямбды — [this]
94 Объявляет — using namespace UE::UAF;
96 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
98 Объявляет — const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>();
99 Если (DragDropOp.IsValid())
101   Объявляет — bool bAnyDraggedSetAncestorOfTarget = false;
103   Перебор — for (const FAbstractSkeletonSet& DraggedSet : DragDropOp->GetDraggedSets())
105     Обновляет bAnyDraggedSetAncestorOfTarget операцией |= с SetCollection->IsDescendantOf(TargetTreeItem->Set.SetName, DraggedSet.SetName)
108   Если (!bAnyDraggedSetAncestorOfTarget)
110     Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
114 Возвращает ReturnedDropZone
```

<a id="sym-341007"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 117 · function

```
FReply UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0602(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FSetCollectionTreeItemPtr TargetTreeItem)
```

Лямбда AST · строки 117–133

```
116 Захват лямбды — [this]
118 Объявляет — const TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>();
119 Если (DragDropOp.IsValid())
121   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReparentSets", "Reparent Set(s)"));
122   Вызывает SetCollection->Modify()
124   Перебор — for (const FAbstractSkeletonSet& Set : DragDropOp->GetDraggedSets())
126     Вызывает SetCollection->ReparentSet(Set.SetName, TargetTreeItem->Set.SetName)
129   Возвращает FReply::Handled()
132 Возвращает FReply::Unhandled()
```

<a id="sym-341008"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 151 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0702()
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [this]
152 Возвращает FilterText
```

<a id="sym-341009"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 156 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0802(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 156–179

```
155 Захват лямбды — [InItem, this]
157 Объявляет — const FName OldName = InItem->Set.SetName;
158 Объявляет — const FName NewName = FName(InText.ToString());
160 Если (OldName == NewName)
162   Возвращает true
165 Если (NewName.IsNone())
167   Записывает в OutErrorMessage значение LOCTEXT("SetNameInvalid", "Set name cannot be 'None'")
168   Возвращает false
171 Объявляет — const bool bSetNameAlreadyExists = SetCollection->HasSet(NewName);
172 Если (bSetNameAlreadyExists)
174   Записывает в OutErrorMessage значение LOCTEXT("SetNameTaken", "Set name already taken")
175   Возвращает false
178 Возвращает true
```

<a id="sym-341010"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 181 · function

```
UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow::__anon279bcced0902(const FText& InText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — [InItem, this]
182 Объявляет — const FName OldName = InItem->Set.SetName;
183 Объявляет — const FName NewName = FName(InText.ToString());
185 Вызывает RenameSet(OldName, NewName)
```

<a id="sym-341011"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 195 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGetChildren(FSetCollectionTreeItemPtr InItem,TArray<FSetCollectionTreeItemPtr> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в OutChildren значение InItem->Children
```

<a id="sym-341012"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 200 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnContextMenuOpening()
```

AST · строки 200–214

```
202 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
204 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddSet_Label", "Add Set"), LOCTEXT("AddSet_Tooltip", "Add a new set to the hierarchy"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateSP(this, &SSetCollectionTreeView::HandleAddSet)))
210 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
211 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
213 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-341013"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnItemScrolledIntoView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 216 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnItemScrolledIntoView(FSetCollectionTreeItemPtr InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 216–223

```
218 Если (RequestedSetItemToRename)
220   Вызывает RequestedSetItemToRename->OnRequestRename.ExecuteIfBound()
221   Записывает в RequestedSetItemToRename значение nullptr
```

<a id="sym-341014"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnMouseButtonDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 225 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnMouseButtonDoubleClick(FSetCollectionTreeItemPtr InItem)
```

Передаёт управление InItem->OnRequestRename.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает InItem->OnRequestRename.ExecuteIfBound()
```

<a id="sym-341015"></a>

## UE::UAF::Editor::SSetCollectionTreeView::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 230 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::PostUndo(bool bSuccess)
```

Выполняет присваивание bNeedsRebuilding из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в bNeedsRebuilding значение true
```

<a id="sym-341016"></a>

## UE::UAF::Editor::SSetCollectionTreeView::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 235 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::PostRedo(bool bSuccess)
```

Выполняет присваивание bNeedsRebuilding из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в bNeedsRebuilding значение true
```

<a id="sym-341017"></a>

## UE::UAF::Editor::SSetCollectionTreeView::RenameSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 240 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::RenameSet(const FName OldSetName,const FName NewSetName)
```

Передаёт управление SetCollection->RenameSet с аргументами OldSetName, NewSetName. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает SetCollection->RenameSet(OldSetName, NewSetName)
```

<a id="sym-341018"></a>

## UE::UAF::Editor::SSetCollectionTreeView::GetTreeItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 245 · function

```
FSetCollectionTreeItemPtr UE::UAF::Editor::SSetCollectionTreeView::GetTreeItem(const FName SetName)
```

AST · строки 245–256

```
247 Перебор — for (FSetCollectionTreeItemPtr TreeItem : GetAllTreeItems())
249   Если (TreeItem->Set.SetName == SetName)
251     Возвращает TreeItem
255 Возвращает nullptr
```

<a id="sym-341019"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleRemoveSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 258 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleRemoveSet()
```

AST · строки 258–272

```
260 Объявляет — const TArray<FSetCollectionTreeItemPtr> Selection = GetSelectedItems();
261 Если (!Selection.IsEmpty())
263   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSets", "Remove Set(s)"));
264   Вызывает SetCollection->Modify()
266   Перебор — for (const FSetCollectionTreeItemPtr& Item : Selection)
268     Объявляет — const FName SetToRemove = Item->Set.SetName;
269     Вызывает ensure(SetCollection->RemoveSet(SetToRemove))
```

<a id="sym-341020"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleAddSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 274 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleAddSet()
```

AST · строки 274–303

```
276 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSet", "Add Set"));
277 Вызывает SetCollection->Modify()
280 Объявляет — const FText DefaultSetNameFormat = LOCTEXT("DefaultSetName", "NewSet_{0}");
282 Объявляет — int32 Suffix = 0;
283 Объявляет — FName SetName = FName(FText::Format(DefaultSetNameFormat, Suffix).ToString());
284 Цикл с условием — while (SetCollection->HasSet(SetName))
286   Операция — ++Suffix
287   Записывает в SetName значение FName(FText::Format(DefaultSetNameFormat, Suffix).ToString())
290 Объявляет — TArray<FSetCollectionTreeItemPtr> Selection = GetSelectedItems();
291 Объявляет — const FName ParentSetName = (Selection.Num() == 1) ? Selection[0]->Set.SetName : NAME_None;
293 Вызывает SetCollection->AddSet(SetName, ParentSetName)
296 Объявляет — FSetCollectionTreeItemPtr ParentTreeItem = GetTreeItem(ParentSetName);
297 Если (ParentTreeItem)
299   Вызывает SetItemExpansion(ParentTreeItem, true)
302 Записывает в RequestedSetNameToRename значение SetName
```

<a id="sym-341021"></a>

## UE::UAF::Editor::SSetCollectionTreeView::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 305 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::RepopulateTreeData()
```

AST · строки 305–370

```
308 Объявляет — TArray<FSetCollectionTreeItemPtr> Selected = GetSelectedItems();
311 Объявляет — TArray<FName> CollapsedSetNames;
313 Перебор — for (FSetCollectionTreeItemPtr TreeItem : GetAllTreeItems())
315   Если (!IsItemExpanded(TreeItem) && !TreeItem->Children.IsEmpty())
317     Вызывает CollapsedSetNames.Add(TreeItem->Set.SetName)
322 Вызывает RootItems.Reset()
324 Объявляет — TMap<FName, FSetCollectionTreeItemPtr> TreeItemMap;
326 Перебор — for (const FAbstractSkeletonSet& Set : SetCollection->GetSetHierarchy())
328   Объявляет — FSetCollectionTreeItemPtr SetItem = MakeShared<FSetCollectionTreeItem>();
329   Записывает в SetItem->Set значение Set
331   Если (Set.ParentSetName == NAME_None)
333     Вызывает RootItems.Add(SetItem)
335   Иначе
337     Если (!TreeItemMap.Contains(Set.ParentSetName))
339       Объявляет — FSetCollectionTreeItemPtr ParentItem = MakeShared<FSetCollectionTreeItem>();
340       Записывает в ParentItem->Set значение Set
342       Вызывает TreeItemMap.Add(Set.ParentSetName, ParentItem)
345     Объявляет — FSetCollectionTreeItemPtr ParentItem = TreeItemMap[Set.ParentSetName];
346     Вызывает ParentItem->Children.Add(SetItem)
350   Вызывает TreeItemMap.Add(Set.SetName, SetItem)
354 Объявляет — const FName SelectedSetName = Selected.IsEmpty() ? NAME_None : Selected[0]->Set.SetName;
355 Перебор — for (FSetCollectionTreeItemPtr TreeItem : GetAllTreeItems())
357   Если (!CollapsedSetNames.Contains(TreeItem->Set.SetName))
359     Вызывает SetItemExpansion(TreeItem, true)
362   Если (TreeItem->Set.SetName == SelectedSetName)
364     Вызывает SetSelection(TreeItem)
368 Вызывает UpdateTreeItemVisibility()
369 Вызывает RequestTreeRefresh()
```

<a id="sym-341022"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 372 · function

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 372–380

```
374 Если (CommandList->ProcessCommandBindings(InKeyEvent))
376   Возвращает FReply::Handled()
379 Возвращает FReply::Unhandled()
```

<a id="sym-341023"></a>

## UE::UAF::Editor::SSetCollectionTreeView::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 382 · function

```
TArray<FSetCollectionTreeItemPtr> UE::UAF::Editor::SSetCollectionTreeView::GetAllTreeItems()
```

AST · строки 382–393

```
384 Объявляет — TArray<FSetCollectionTreeItemPtr> AllItems;
385 Вызывает AllItems.Append(RootItems)
387 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
389   Вызывает AllItems.Append(AllItems[Index]->Children)
392 Возвращает AllItems
```

<a id="sym-341024"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDragOver

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 395 · function

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 395–404

```
397 Если (TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>())
399   Вызывает DragDropOp->SetOperation(FSetDragDropOp::EOperation::Reparent, NAME_None)
401   Возвращает FReply::Handled()
403 Возвращает FReply::Unhandled()
```

<a id="sym-341025"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDragLeave

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 406 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 406–412

```
408 Если (TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>())
410   Вызывает DragDropOp->ClearOperation()
```

<a id="sym-341026"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 414 · function

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 414–430

```
416 Если (TSharedPtr<FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSetDragDropOp>())
418   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnparentSets", "Unparent Set(s)"));
419   Вызывает SetCollection->Modify()
421   Перебор — for (const FAbstractSkeletonSet& Set : DragDropOp->GetDraggedSets())
423     Вызывает SetCollection->ReparentSet(Set.SetName, NAME_None)
426   Возвращает FReply::Handled()
429 Возвращает FReply::Unhandled()
```

<a id="sym-341027"></a>

## UE::UAF::Editor::SSetCollectionTreeView::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 432 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::BindCommands()
```

AST · строки 432–445

```
434 Записывает в CommandList значение MakeShareable(new FUICommandList)
436 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SSetCollectionTreeView::HandleRenameSet) )
441 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SSetCollectionTreeView::HandleRemoveSet) )
```

<a id="sym-341028"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleRenameSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 447 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleRenameSet()
```

AST · строки 447–454

```
449 Объявляет — TArray<FSetCollectionTreeItemPtr> Selected = GetSelectedItems();
450 Если (!Selected.IsEmpty())
452   Записывает в RequestedSetNameToRename значение Selected[0]->Set.SetName
```

<a id="sym-341029"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 456 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::OnSetsChanged()
```

Выполняет присваивание bNeedsRebuilding из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 456–459

```
458 Записывает в bNeedsRebuilding значение true
```

<a id="sym-341030"></a>

## UE::UAF::Editor::SSetCollectionTreeView::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 461 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 461–479

```
463 Вызывает STreeView<FSetCollectionTreeItemPtr>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
465 Если (bNeedsRebuilding)
467   Вызывает RepopulateTreeData()
468   Записывает в bNeedsRebuilding значение false
471 Если (RequestedSetNameToRename != NAME_None)
473   Записывает в RequestedSetItemToRename значение GetTreeItem(RequestedSetNameToRename)
474   Вызывает check(RequestedSetItemToRename)
476   Вызывает RequestScrollIntoView(RequestedSetItemToRename)
477   Записывает в RequestedSetNameToRename значение NAME_None
```

<a id="sym-341031"></a>

## UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 481 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility()
```

AST · строки 481–502

```
483 Объявляет — const FString FilterString = FilterText.ToString();
485 Объявляет — const TFunction<void(FSetCollectionTreeItemPtr&)> UpdateItemVisibility = [&](FSetCollectionTreeItemPtr& Item) { bool bAnyChildVisible = false; for (FSetCollectionTreeItemPtr& Child : Item->Children) { UpdateItemVisibility(Child); bAnyChildVisible |= Child->bVisible; } bool bSelfVisible = bAnyChildVisible || Item->Set.SetName.ToString().Contains(FilterString, ESearchCase::Type::IgnoreCase); Item->bVisible = bSelfVisible; };
498 Перебор — for (FSetCollectionTreeItemPtr& RootItem : RootItems)
500   Вызывает UpdateItemVisibility(RootItem)
```

<a id="sym-341032"></a>

## UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility::__anon279bcced0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 486 · function

```
UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility::__anon279bcced0a02(FSetCollectionTreeItemPtr& Item)
```

Лямбда AST · строки 486–496

```
485 Захват лямбды — [&]
487 Объявляет — bool bAnyChildVisible = false;
488 Перебор — for (FSetCollectionTreeItemPtr& Child : Item->Children)
490   Вызывает UpdateItemVisibility(Child)
491   Обновляет bAnyChildVisible операцией |= с Child->bVisible
494 Объявляет — bool bSelfVisible = bAnyChildVisible || Item->Set.SetName.ToString().Contains(FilterString, ESearchCase::Type::IgnoreCase);
495 Записывает в Item->bVisible значение bSelfVisible
```

<a id="sym-341033"></a>

## UE::UAF::Editor::SSetCollectionTreeView::SetFilterText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 504 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::SetFilterText(const FText & InText)
```

AST · строки 504–509

```
506 Записывает в FilterText значение InText
508 Вызывает UpdateTreeItemVisibility()
```

<a id="sym-341034"></a>

## UE::UAF::Editor::SSetCollectionTreeView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 27 · function

```
UE::UAF::Editor::SSetCollectionTreeView::SLATE_BEGIN_ARGS(SSetCollectionTreeView)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-341035"></a>

## UE::UAF::Editor::SSetCollectionTreeView::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 29 · prototype

```
UE::UAF::Editor::SSetCollectionTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-341036"></a>

## UE::UAF::Editor::SSetCollectionTreeView::~SSetCollectionTreeView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 32 · prototype

```
UE::UAF::Editor::SSetCollectionTreeView::~SSetCollectionTreeView()
```

[Разбор связанной реализации](symbols-0341.md#sym-341000)

<a id="sym-341037"></a>

## UE::UAF::Editor::SSetCollectionTreeView::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 35 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0342.md#sym-341015)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-341038"></a>

## UE::UAF::Editor::SSetCollectionTreeView::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 36 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0342.md#sym-341016)

<a id="sym-341039"></a>

## UE::UAF::Editor::SSetCollectionTreeView::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 38 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::BindCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341027)

<a id="sym-341040"></a>

## UE::UAF::Editor::SSetCollectionTreeView::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 39 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::RepopulateTreeData()
```

[Разбор связанной реализации](symbols-0342.md#sym-341021)

<a id="sym-341041"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleAddSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 41 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleAddSet()
```

[Разбор связанной реализации](symbols-0342.md#sym-341020)

<a id="sym-341042"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleRenameSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 42 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleRenameSet()
```

[Разбор связанной реализации](symbols-0342.md#sym-341028)

<a id="sym-341043"></a>

## UE::UAF::Editor::SSetCollectionTreeView::HandleRemoveSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 43 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::HandleRemoveSet()
```

[Разбор связанной реализации](symbols-0342.md#sym-341019)

<a id="sym-341044"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 45 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::OnSetsChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341029)

<a id="sym-341045"></a>

## UE::UAF::Editor::SSetCollectionTreeView::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 47 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::ExpandAllTreeItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-341046"></a>

## UE::UAF::Editor::SSetCollectionTreeView::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 48 · prototype

```
TArray<FSetCollectionTreeItemPtr> UE::UAF::Editor::SSetCollectionTreeView::GetAllTreeItems()
```

[Разбор связанной реализации](symbols-0342.md#sym-341023)

<a id="sym-341047"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 50 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGenerateRow(FSetCollectionTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0342.md#sym-341001)

<a id="sym-341048"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 51 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnGetChildren(FSetCollectionTreeItemPtr InItem,TArray<FSetCollectionTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0342.md#sym-341011)

<a id="sym-341049"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0342.md#sym-341012)

<a id="sym-341050"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnItemScrolledIntoView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 53 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnItemScrolledIntoView(FSetCollectionTreeItemPtr InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-0342.md#sym-341013)

<a id="sym-341051"></a>

## UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnMouseButtonDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 54 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::TreeView_OnMouseButtonDoubleClick(FSetCollectionTreeItemPtr InItem)
```

[Разбор связанной реализации](symbols-0342.md#sym-341014)

<a id="sym-341052"></a>

## UE::UAF::Editor::SSetCollectionTreeView::RenameSet

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 56 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::RenameSet(const FName OldSetName,const FName NewSetName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341017)

<a id="sym-341053"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 58 · prototype

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341026)

<a id="sym-341054"></a>

## UE::UAF::Editor::SSetCollectionTreeView::SetFilterText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 60 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::SetFilterText(const FText & InText)
```

[Разбор связанной реализации](symbols-0342.md#sym-341033)

<a id="sym-341055"></a>

## UE::UAF::Editor::SSetCollectionTreeView::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 63 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0342.md#sym-341030)

<a id="sym-341056"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDragOver

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 64 · prototype

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341024)

<a id="sym-341057"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnDragLeave

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 65 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341025)

<a id="sym-341058"></a>

## UE::UAF::Editor::SSetCollectionTreeView::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 66 · prototype

```
FReply UE::UAF::Editor::SSetCollectionTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341022)

<a id="sym-341059"></a>

## UE::UAF::Editor::SSetCollectionTreeView::GetTreeItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 68 · prototype

```
FSetCollectionTreeItemPtr UE::UAF::Editor::SSetCollectionTreeView::GetTreeItem(const FName SetName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341018)

<a id="sym-341060"></a>

## UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.h, строка 70 · prototype

```
void UE::UAF::Editor::SSetCollectionTreeView::UpdateTreeItemVisibility()
```

[Разбор связанной реализации](symbols-0342.md#sym-341031)

<a id="sym-341061"></a>

## UE::UAF::Editor::SSetsSkeletonTree::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 21 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 21–70

```
23 Записывает в SetBinding значение InSetBinding
25 Если (SetBinding.IsValid())
27   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetsSkeletonTree::HandleBindingsChanged))
30 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([](const FText& InText) { /* TODO: Implement */ }) .HintText(LOCTEXT("SearchBox_Hint", "Search Sets...")) ] ] + SVerticalBox::Slot() [ SAssignNew(TreeView, STreeView<TSharedPtr<FTreeItem>>) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SSetsSkeletonTree::TreeView_OnGenerateRow) .OnGetChildren(this, &SSetsSkeletonTree::TreeView_OnGetChildren) .OnContextMenuOpening(this, &SSetsSkeletonTree::TreeView_OnContextMenuOpening) .HighlightParentNodesForSelection(true) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Set") .DefaultLabel(LOCTEXT("SetLabel", "Set")) .FillWidth(0.3f) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("NameLabel", "Name")) .FillWidth(0.7f) ) ] ]
68 Вызывает RepopulateTreeData()
69 Вызывает BindCommands()
```

<a id="sym-341062"></a>

## UE::UAF::Editor::SSetsSkeletonTree::Construct::__anonf721b5cb0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 44 · function

```
UE::UAF::Editor::SSetsSkeletonTree::Construct::__anonf721b5cb0102(const FText& InText)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Пустое тело функции.
```

<a id="sym-341063"></a>

## UE::UAF::Editor::SSetsSkeletonTree::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 72 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 72–79

```
74 Если (bTreeDirty)
76   Вызывает RepopulateTreeData()
77   Записывает в bTreeDirty значение false
```

<a id="sym-341064"></a>

## UE::UAF::Editor::SSetsSkeletonTree::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 81 · function

```
FReply UE::UAF::Editor::SSetsSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 81–89

```
83 Если (CommandList->ProcessCommandBindings(InKeyEvent))
85   Возвращает FReply::Handled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-341065"></a>

## UE::UAF::Editor::SSetsSkeletonTree::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 91 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает RepopulateTreeData()
```

<a id="sym-341066"></a>

## UE::UAF::Editor::SSetsSkeletonTree::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 96 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает RepopulateTreeData()
```

<a id="sym-341067"></a>

## UE::UAF::Editor::SSetsSkeletonTreeRow::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 104 · function

```
UE::UAF::Editor::SSetsSkeletonTreeRow::SLATE_BEGIN_ARGS(SSetsSkeletonTreeRow)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-341068"></a>

## UE::UAF::Editor::SSetsSkeletonTreeRow::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 105 · function

```
UE::UAF::Editor::SSetsSkeletonTreeRow::SLATE_ARGUMENT(TSharedPtr<SSetsSkeletonTree::FTreeItem>,Item)
```

Границы Ctags · строки 105–122

```
113 Записывает в Item значение InArgs._Item
115 Объявляет — const FSuperRowType::FArguments Args = FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .Style(FAppStyle::Get(), "TableView.AlternatingRow");
121 Вызывает SMultiColumnTableRow<TSharedPtr<SSetsSkeletonTree::FTreeItem>>::Construct(Args, OwnerTableView)
```

<a id="sym-341069"></a>

## UE::UAF::Editor::SSetsSkeletonTreeRow::GenerateWidgetForColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 124 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SSetsSkeletonTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 124–192

```
126 Если (ColumnName == "Set")
128   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 0) [ SNew(SBox) .WidthOverride(8.0f) .HeightOverride(8.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FilledCircle")) .ColorAndOpacity((Item->BoundSet != NAME_None) ? FLinearColor(FColor(31, 228, 75)) : FLinearColor(FColor(239, 53, 53))) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SImage) .Visibility(Item->BoundSet == NAME_None ? EVisibility::Collapsed : EVisibility::Visible) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(STextBlock) .Visibility(Item->BoundSet == NAME_None ? EVisibility::Collapsed : EVisibility::Visible) .Text(FText::FromName(Item->BoundSet)) ]
163 Иначе
163   Если (ColumnName == "Name")
165     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SkeletonTree.Bone")) .ColorAndOpacity((Item->BoundSet != NAME_None) ? FLinearColor(FColor(31, 228, 75)) : FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(STextBlock) .Text(FText::FromName(Item->BoneName)) ]
191 Возвращает SNullWidget::NullWidget
```

<a id="sym-341070"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 198 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow(TSharedPtr<FTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 198–246

```
200 Возвращает SNew(SSetsSkeletonTreeRow, OwnerTable) .Item(Item) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem) -> FReply { const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>(); if (DragDropOp.IsValid()) { TSharedPtr<FTreeItem> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem>(TargetTreeItem); const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); SetBinding->Modify(); // TODO: Use all dragged sets check(!DragDropOp->GetDraggedSets().IsEmpty()); const bool bSuccess = SetBinding->AddBoneToSet(TargetSetTreeItem->BoneName, DragDropOp->GetDraggedSets()[0].SetName); ensure(bSuccess); return FReply::Handled(); } return FReply::Unhandled(); }) .OnDragDetected_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { TArray<TSharedPtr<FTreeItem>> Selection = TreeView->GetSelectedItems(); const TSharedRef<FSkeletonTreeDragDropOp> DragDropOp = FSkeletonTreeDragDropOp::New(MoveTemp(Selection)); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); })
```

<a id="sym-341071"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 203 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0202(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem)
```

Лямбда AST · строки 203–215

```
202 Захват лямбды — []
204 Объявляет — using namespace UE::UAF;
206 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
208 Объявляет — const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>();
209 Если (DragDropOp.IsValid())
211   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
214 Возвращает ReturnedDropZone
```

<a id="sym-341072"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 217 · function

```
FReply UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0302(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem)
```

Лямбда AST · строки 217–234

```
216 Захват лямбды — [this]
218 Объявляет — const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>();
219 Если (DragDropOp.IsValid())
221   Объявляет — TSharedPtr<FTreeItem> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem>(TargetTreeItem);
223   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set"));
224   Вызывает SetBinding->Modify()
227   Вызывает check(!DragDropOp->GetDraggedSets().IsEmpty())
228   Объявляет — const bool bSuccess = SetBinding->AddBoneToSet(TargetSetTreeItem->BoneName, DragDropOp->GetDraggedSets()[0].SetName);
229   Вызывает ensure(bSuccess)
231   Возвращает FReply::Handled()
233 Возвращает FReply::Unhandled()
```

<a id="sym-341073"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 236 · function

```
UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow::__anonf721b5cb0402(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 236–245

```
235 Захват лямбды — [this]
237 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
239   Объявляет — TArray<TSharedPtr<FTreeItem>> Selection = TreeView->GetSelectedItems();
240   Объявляет — const TSharedRef<FSkeletonTreeDragDropOp> DragDropOp = FSkeletonTreeDragDropOp::New(MoveTemp(Selection));
241   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
244 Возвращает FReply::Unhandled()
```

<a id="sym-341074"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 248 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGetChildren(TSharedPtr<FTreeItem> InParent,TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в OutChildren значение InParent->Children
```

<a id="sym-341075"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 253 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnContextMenuOpening()
```

AST · строки 253–263

```
255 Объявляет — const Editor::FSetBindingEditorCommands& Commands = Editor::FSetBindingEditorCommands::Get();
257 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
259 Вызывает MenuBuilder.AddMenuEntry(Commands.UnbindSelection)
260 Вызывает MenuBuilder.AddMenuEntry(Commands.SelectWithChildren)
262 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-341076"></a>

## UE::UAF::Editor::SSetsSkeletonTree::GetAllDescendentTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 265 · function

```
TArray<TSharedPtr<SSetsSkeletonTree::FTreeItem>> UE::UAF::Editor::SSetsSkeletonTree::GetAllDescendentTreeItems(const TArray<TSharedPtr<FTreeItem>> ParentItems)
```

AST · строки 265–276

```
267 Объявляет — TArray<TSharedPtr<FTreeItem>> AllItems;
268 Вызывает AllItems.Append(ParentItems)
270 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
272   Вызывает AllItems.Append(AllItems[Index]->Children)
275 Возвращает AllItems
```

<a id="sym-341077"></a>

## UE::UAF::Editor::SSetsSkeletonTree::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 278 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 278–293

```
280 Если (SetBinding.IsValid())
282   Вызывает SetBinding->UnregisterOnBindingsChanged(OnBindingsChangedHandle)
285 Записывает в SetBinding значение InSetBinding
287 Если (SetBinding.IsValid())
289   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetsSkeletonTree::HandleBindingsChanged))
292 Вызывает RepopulateTreeData()
```

<a id="sym-341078"></a>

## UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 295 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData()
```

AST · строки 295–346

```
298 Объявляет — TSet<FName> CollapsedBoneNames;
299 Перебор — for (const TSharedPtr<FTreeItem>& TreeItem : GetAllDescendentTreeItems(RootItems))
301   Если (!TreeView->IsItemExpanded(TreeItem))
303     Вызывает CollapsedBoneNames.Add(TreeItem->BoneName)
307 Вызывает RootItems.Empty()
309 Если (SetBinding.IsValid() && SetBinding->GetSkeleton())
311   Объявляет — const FReferenceSkeleton& RefSkeleton = SetBinding->GetSkeleton()->GetReferenceSkeleton();
313   Объявляет — TFunction<TSharedPtr<FTreeItem>(int32, const TSharedPtr<FTreeItem>&)> AddBoneToTree;
315   Записывает в AddBoneToTree значение [this, &RefSkeleton, &AddBoneToTree](const int32 BoneIndex, const TSharedPtr<FTreeItem>& Parent) -> TSharedPtr<FTreeItem> { TSharedPtr<FTreeItem> TreeItem = MakeShared<FTreeItem>(); TreeItem->BoneName = RefSkeleton.GetBoneName(BoneIndex); TreeItem->BoundSet = SetBinding->GetBoneSet(TreeItem->BoneName); TreeItem->Parent = Parent; TArray<int32> Children; RefSkeleton.GetDirectChildBones(BoneIndex, Children); for (const int32 ChildBoneIndex : Children) { TSharedPtr<FTreeItem> ChildTreeItem = AddBoneToTree(ChildBoneIndex, TreeItem); TreeItem->Children.Add(ChildTreeItem); } return TreeItem; }
334   Объявляет — TSharedPtr<FTreeItem> RootBoneItem = AddBoneToTree(0, nullptr);
336   Вызывает RootItems.Add(RootBoneItem)
339 Вызывает TreeView->RebuildList()
341 Перебор — for (TSharedPtr<FTreeItem> TreeItem : GetAllDescendentTreeItems(RootItems))
343   Объявляет — const bool bExpanded = !CollapsedBoneNames.Contains(TreeItem->BoneName);
344   Вызывает TreeView->SetItemExpansion(TreeItem, bExpanded)
```

<a id="sym-341079"></a>

## UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData::__anonf721b5cb0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 316 · function

```
TSharedPtr<FTreeItem> UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData::__anonf721b5cb0502(const int32 BoneIndex, const TSharedPtr<FTreeItem>& Parent)
```

Лямбда AST · строки 316–332

```
315 Захват лямбды — [this, &RefSkeleton, &AddBoneToTree]
317 Объявляет — TSharedPtr<FTreeItem> TreeItem = MakeShared<FTreeItem>();
318 Записывает в TreeItem->BoneName значение RefSkeleton.GetBoneName(BoneIndex)
319 Записывает в TreeItem->BoundSet значение SetBinding->GetBoneSet(TreeItem->BoneName)
320 Записывает в TreeItem->Parent значение Parent
322 Объявляет — TArray<int32> Children;
323 Вызывает RefSkeleton.GetDirectChildBones(BoneIndex, Children)
325 Перебор — for (const int32 ChildBoneIndex : Children)
327   Объявляет — TSharedPtr<FTreeItem> ChildTreeItem = AddBoneToTree(ChildBoneIndex, TreeItem);
328   Вызывает TreeItem->Children.Add(ChildTreeItem)
331 Возвращает TreeItem
```

<a id="sym-341080"></a>

## UE::UAF::Editor::SSetsSkeletonTree::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 348 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::BindCommands()
```

AST · строки 348–361

```
350 Записывает в CommandList значение MakeShareable(new FUICommandList)
352 Объявляет — const Editor::FSetBindingEditorCommands& Commands = Editor::FSetBindingEditorCommands::Get();
354 Вызывает CommandList->MapAction(Commands.UnbindSelection, FExecuteAction::CreateSP(this, &SSetsSkeletonTree::HandleUnbindSelection), FCanExecuteAction::CreateSP(this, &SSetsSkeletonTree::IsSelectionNonEmpty))
358 Вызывает CommandList->MapAction(Commands.SelectWithChildren, FExecuteAction::CreateSP(this, &SSetsSkeletonTree::HandleSelectWithChildren), FCanExecuteAction::CreateSP(this, &SSetsSkeletonTree::IsSelectionSingle))
```

<a id="sym-341081"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 363 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleBindingsChanged()
```

Выполняет присваивание bTreeDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–366

```
365 Записывает в bTreeDirty значение true
```

<a id="sym-341082"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 368 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleUnbindSelection()
```

AST · строки 368–379

```
370 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindSelection", "Unbind Selection"));
371 Вызывает SetBinding->Modify()
373 Объявляет — TArray<TSharedPtr<FTreeItem>> Selection = TreeView->GetSelectedItems();
375 Перебор — for (const TSharedPtr<FTreeItem>& Selected : Selection)
377   Вызывает SetBinding->RemoveBoneFromSet(Selected->BoneName)
```

<a id="sym-341083"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleSelectWithChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 381 · function

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleSelectWithChildren()
```

AST · строки 381–390

```
385 Объявляет — TArray<TSharedPtr<FTreeItem>> Selection = TreeView->GetSelectedItems();
386 Вызывает check(Selection.Num() == 1)
388 Объявляет — TArray<TSharedPtr<FTreeItem>> NewSelection = GetAllDescendentTreeItems(Selection);
389 Вызывает TreeView->SetItemSelection(NewSelection, true)
```

<a id="sym-341084"></a>

## UE::UAF::Editor::SSetsSkeletonTree::IsSelectionNonEmpty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 392 · function

```
bool UE::UAF::Editor::SSetsSkeletonTree::IsSelectionNonEmpty() const
```

AST · строки 392–395

```
394 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-341085"></a>

## UE::UAF::Editor::SSetsSkeletonTree::IsSelectionSingle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.cpp, строка 397 · function

```
bool UE::UAF::Editor::SSetsSkeletonTree::IsSelectionSingle() const
```

AST · строки 397–400

```
399 Возвращает TreeView->GetNumItemsSelected() == 1
```

<a id="sym-341086"></a>

## UE::UAF::Editor::SSetsSkeletonTree::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 29 · function

```
UE::UAF::Editor::SSetsSkeletonTree::SLATE_BEGIN_ARGS(SSetsSkeletonTree)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-341087"></a>

## UE::UAF::Editor::SSetsSkeletonTree::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 30 · prototype

```
UE::UAF::Editor::SSetsSkeletonTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-341088"></a>

## UE::UAF::Editor::SSetsSkeletonTree::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 34 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

[Разбор связанной реализации](symbols-0342.md#sym-341077)

<a id="sym-341089"></a>

## UE::UAF::Editor::SSetsSkeletonTree::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 38 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0342.md#sym-341063)

Комментарий исходника

```
SCompoundWidget
```

<a id="sym-341090"></a>

## UE::UAF::Editor::SSetsSkeletonTree::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 39 · prototype

```
FReply UE::UAF::Editor::SSetsSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341064)

<a id="sym-341091"></a>

## UE::UAF::Editor::SSetsSkeletonTree::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 42 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0342.md#sym-341065)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-341092"></a>

## UE::UAF::Editor::SSetsSkeletonTree::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 43 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0342.md#sym-341066)

<a id="sym-341093"></a>

## UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 45 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::RepopulateTreeData()
```

[Разбор связанной реализации](symbols-0342.md#sym-341078)

<a id="sym-341094"></a>

## UE::UAF::Editor::SSetsSkeletonTree::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 47 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::BindCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341080)

<a id="sym-341095"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 50 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleBindingsChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341081)

Комментарий исходника

```
Called when the bindings inside the set binding asset we're editing have been modified
```

<a id="sym-341096"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 52 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleUnbindSelection()
```

[Разбор связанной реализации](symbols-0342.md#sym-341082)

<a id="sym-341097"></a>

## UE::UAF::Editor::SSetsSkeletonTree::HandleSelectWithChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 54 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::HandleSelectWithChildren()
```

[Разбор связанной реализации](symbols-0342.md#sym-341083)

<a id="sym-341098"></a>

## UE::UAF::Editor::SSetsSkeletonTree::IsSelectionNonEmpty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 56 · prototype

```
bool UE::UAF::Editor::SSetsSkeletonTree::IsSelectionNonEmpty() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341084)

<a id="sym-341099"></a>

## UE::UAF::Editor::SSetsSkeletonTree::IsSelectionSingle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 58 · prototype

```
bool UE::UAF::Editor::SSetsSkeletonTree::IsSelectionSingle() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341085)

<a id="sym-341100"></a>

## UE::UAF::Editor::SSetsSkeletonTree::GetAllDescendentTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 62 · prototype

```
TArray<TSharedPtr<FTreeItem>> UE::UAF::Editor::SSetsSkeletonTree::GetAllDescendentTreeItems(const TArray<TSharedPtr<FTreeItem>> ParentItems)
```

Комментарий исходника

```
Returns a list of the provided parents and all of their descendents
Beware, the descendents of ParentItems should be non-overlapping!
```

<a id="sym-341101"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 64 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGenerateRow(TSharedPtr<FTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0342.md#sym-341070)

<a id="sym-341102"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 66 · prototype

```
void UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnGetChildren(TSharedPtr<FTreeItem> InParent,TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0342.md#sym-341074)

<a id="sym-341103"></a>

## UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetSkeletonTree.h, строка 68 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetsSkeletonTree::TreeView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0342.md#sym-341075)

<a id="sym-341104"></a>

## UE::UAF::Editor::SSetsTab::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 29 · function

```
void UE::UAF::Editor::SSetsTab::Construct(const FArguments & InArgs)
```

AST · строки 29–263

```
31 Записывает в SetBinding значение InArgs._SetBinding
33 Объявляет — static const FName LayoutName = "UE::Anim::STF::SSetsTab_Layout";
35 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout(LayoutName) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(Tabs::SkeletonTreeId, ETabState::OpenedTab) ->AddTab(Tabs::AttributesId, ETabState::OpenedTab) ->SetForegroundTab(Tabs::SkeletonTreeId) ) ->Split ( FTabManager::NewStack() ->AddTab(Tabs::SetBindingsId, ETabState::OpenedTab) ) );
54 Вызывает check(InArgs._ParentTab.IsValid())
55 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InArgs._ParentTab.ToSharedRef())
56 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateSP(this, &SSetsTab::HandleTabManagerPersistLayout))
58 Вызывает TabManager->RegisterTabSpawner(Tabs::SkeletonTreeId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .CanEverClose(false) [ SAssignNew(SkeletonTreeWidget, SSetsSkeletonTree, SetBinding) ]; })) .SetDisplayName(LOCTEXT("SkeletonTree_TabDisplayName", "Skeleton Tree")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.SkeletonTree"))
69 Вызывает TabManager->RegisterTabSpawner(Tabs::AttributesId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .CanEverClose(false) [ SAssignNew(AttributesListWidget, SAttributesList, SetBinding) ]; })) .SetDisplayName(LOCTEXT("Attributes_TabDisplayName", "Attributes")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.Attribute.Attributes.Icon"))
80 Вызывает TabManager->RegisterTabSpawner(Tabs::SetBindingsId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .CanEverClose(false) [ SAssignNew(SetBindingWidget, SSetBinding, SetBinding) ]; })) .SetDisplayName(LOCTEXT("SetBindings_TabDisplayName", "Set Bindings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
91 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
93 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
95 Вызывает ToolbarBuilder.BeginSection("Common")
97 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(16.0f, 0.0f, 24.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SetBinding", "Set Binding")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAbstractSkeletonSetBinding::StaticClass()) .ObjectPath_Lambda([&]() { if (SetBinding.IsValid()) { return SetBinding->GetPathName(); } return FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { // TODO: Update the currently edited objects in the asset editor so saving and showing dirty state is correct SetBinding = CastChecked<UAbstractSkeletonSetBinding>(AssetData.GetAsset()); SkeletonTreeWidget->SetSetBinding(SetBinding); AttributesListWidget->SetSetBinding(SetBinding); SetBindingWidget->SetSetBinding(SetBinding); }) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ], NAME_None, true, HAlign_Left )
141 Вызывает ToolbarBuilder.AddSeparator()
143 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(16.0f, 0.0f, 24.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SetCollection", "Set Collection")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAbstractSkeletonSetCollection::StaticClass()) .OnIsEnabled_Lambda([&]() { return SetBinding.IsValid(); }) .ObjectPath_Lambda([&]() { if (SetBinding.IsValid() && SetBinding->GetSetCollection()) { return SetBinding->GetSetCollection()->GetPathName(); } return FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { if (SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("SetSetCollection", "Set Set Collection")); SetBinding->Modify(); const bool bSuccess = SetBinding->SetSetCollection(CastChecked<UAbstractSkeletonSetCollection>(AssetData.GetAsset())); ensure(bSuccess); } }) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ], NAME_None, true, HAlign_Left )
192 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(16.0f, 0.0f, 24.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Skeleton", "Skeleton")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeleton::StaticClass()) .OnIsEnabled_Lambda([&]() { return SetBinding.IsValid(); }) .ObjectPath_Lambda([&]() { if (SetBinding.IsValid() && SetBinding->GetSkeleton()) { return SetBinding->GetSkeleton()->GetPathName(); } return FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { if (SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("SetBindingSkeleton", "Set Binding Skeleton")); SetBinding->Modify(); const bool bSuccess = SetBinding->SetSkeleton(CastChecked<USkeleton>(AssetData.GetAsset())); ensure(bSuccess); } }) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ], NAME_None, true, HAlign_Left )
241 Вызывает ToolbarBuilder.EndSection()
243 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "SlimToolBar")
245 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ToolbarBuilder.MakeWidget() ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, nullptr).ToSharedRef() ] ]
```

<a id="sym-341105"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 59 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [this]
60 Возвращает SNew(SDockTab) .CanEverClose(false) [ SAssignNew(SkeletonTreeWidget, SSetsSkeletonTree, SetBinding) ]
```

<a id="sym-341106"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 70 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600202(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [this]
71 Возвращает SNew(SDockTab) .CanEverClose(false) [ SAssignNew(AttributesListWidget, SAttributesList, SetBinding) ]
```

<a id="sym-341107"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 81 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [this]
82 Возвращает SNew(SDockTab) .CanEverClose(false) [ SAssignNew(SetBindingWidget, SSetBinding, SetBinding) ]
```

<a id="sym-341108"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 114 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600402()
```

Лямбда AST · строки 114–120

```
113 Захват лямбды — [&]
115 Если (SetBinding.IsValid())
117   Возвращает SetBinding->GetPathName()
119 Возвращает FString()
```

<a id="sym-341109"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 122 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600502(const FAssetData& AssetData)
```

Лямбда AST · строки 122–129

```
121 Захват лямбды — [this]
124 Записывает в SetBinding значение CastChecked<UAbstractSkeletonSetBinding>(AssetData.GetAsset())
126 Вызывает SkeletonTreeWidget->SetSetBinding(SetBinding)
127 Вызывает AttributesListWidget->SetSetBinding(SetBinding)
128 Вызывает SetBindingWidget->SetSetBinding(SetBinding)
```

<a id="sym-341110"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 159 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600602()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&]
160 Возвращает SetBinding.IsValid()
```

<a id="sym-341111"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 163 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600702()
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [&]
164 Если (SetBinding.IsValid() && SetBinding->GetSetCollection())
166   Возвращает SetBinding->GetSetCollection()->GetPathName()
168 Возвращает FString()
```

<a id="sym-341112"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 171 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600802(const FAssetData& AssetData)
```

Лямбда AST · строки 171–180

```
170 Захват лямбды — [this]
172 Если (SetBinding.IsValid())
174   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSetCollection", "Set Set Collection"));
175   Вызывает SetBinding->Modify()
177   Объявляет — const bool bSuccess = SetBinding->SetSetCollection(CastChecked<UAbstractSkeletonSetCollection>(AssetData.GetAsset()));
178   Вызывает ensure(bSuccess)
```

<a id="sym-341113"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 208 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600902()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [&]
209 Возвращает SetBinding.IsValid()
```

<a id="sym-341114"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 212 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600a02()
```

Лямбда AST · строки 212–218

```
211 Захват лямбды — [&]
213 Если (SetBinding.IsValid() && SetBinding->GetSkeleton())
215   Возвращает SetBinding->GetSkeleton()->GetPathName()
217 Возвращает FString()
```

<a id="sym-341115"></a>

## UE::UAF::Editor::SSetsTab::Construct::__anona409c2600b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 220 · function

```
UE::UAF::Editor::SSetsTab::Construct::__anona409c2600b02(const FAssetData& AssetData)
```

Лямбда AST · строки 220–229

```
219 Захват лямбды — [this]
221 Если (SetBinding.IsValid())
223   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBindingSkeleton", "Set Binding Skeleton"));
224   Вызывает SetBinding->Modify()
226   Объявляет — const bool bSuccess = SetBinding->SetSkeleton(CastChecked<USkeleton>(AssetData.GetAsset()));
227   Вызывает ensure(bSuccess)
```

<a id="sym-341116"></a>

## UE::UAF::Editor::SSetsTab::HandleTabManagerPersistLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.cpp, строка 265 · function

```
void UE::UAF::Editor::SSetsTab::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

Передаёт управление FLayoutSaveRestore::SaveToConfig с аргументами GEditorLayoutIni, LayoutToSave. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-341117"></a>

## UE::UAF::Editor::SSetsTab::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.h, строка 21 · function

```
UE::UAF::Editor::SSetsTab::SLATE_BEGIN_ARGS(SSetsTab)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-341118"></a>

## UE::UAF::Editor::SSetsTab::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.h, строка 22 · prototype

```
UE::UAF::Editor::SSetsTab::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ParentTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-341119"></a>

## UE::UAF::Editor::SSetsTab::HandleTabManagerPersistLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetsTab.h, строка 29 · prototype

```
void UE::UAF::Editor::SSetsTab::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

[Разбор связанной реализации](symbols-0342.md#sym-341116)

<a id="sym-341120"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.cpp, строка 10 · function

```
FText UAssetDefinition_AbstractSkeletonSetBinding::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SetBinding", "UAF Set Binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("SetBinding", "UAF Set Binding")
```

<a id="sym-341121"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_AbstractSkeletonSetBinding::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(119, 119, 21))
```

<a id="sym-341122"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonSetBinding::GetAssetClass() const
```

Возвращает результат UAbstractSkeletonSetBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UAbstractSkeletonSetBinding::StaticClass()
```

<a id="sym-341123"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.cpp, строка 25 · function

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonSetBinding::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 25–35

```
27 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
29   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
31   Вызывает MakeShared<UE::UAF::Editor::FAbstractSkeletonEditor>()->InitEditor(Assets, OpenArgs.ToolkitHost)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-341124"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.cpp, строка 37 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonSetBinding::GetAssetCategories() const
```

AST · строки 37–41

```
39 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
40 Возвращает Categories
```

<a id="sym-341125"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_AbstractSkeletonSetBinding::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341120)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-341126"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AbstractSkeletonSetBinding::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341121)

<a id="sym-341127"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonSetBinding::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341122)

<a id="sym-341128"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonSetBinding::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341123)

<a id="sym-341129"></a>

## UAssetDefinition_AbstractSkeletonSetBinding::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonSetBinding::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341124)

<a id="sym-341130"></a>

## UAbstractSkeletonSetBindingFactory::UAbstractSkeletonSetBindingFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingFactory.cpp, строка 9 · function

```
UAbstractSkeletonSetBindingFactory::UAbstractSkeletonSetBindingFactory()
```

AST · строки 9–14

```
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
13 Записывает в SupportedClass значение UAbstractSkeletonSetBinding::StaticClass()
```

<a id="sym-341131"></a>

## UAbstractSkeletonSetBindingFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingFactory.cpp, строка 16 · function

```
bool UAbstractSkeletonSetBindingFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-341132"></a>

## UAbstractSkeletonSetBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetBindingFactory.cpp, строка 21 · function

```
UObject * UAbstractSkeletonSetBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 21–33

```
23 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
24 Если (InParent == GetTransientPackage())
26   Обновляет FlagsToUse операцией &= с ~RF_Standalone
29 Объявляет — TObjectPtr<UAbstractSkeletonSetBinding> NewSetBinding = NewObject<UAbstractSkeletonSetBinding>(InParent, Class, Name, FlagsToUse);
30 Вызывает NewSetBinding->AddDefaultAttributes()
32 Возвращает NewSetBinding
```

<a id="sym-341133"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.cpp, строка 10 · function

```
FText UAssetDefinition_AbstractSkeletonSetCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SetCollection", "UAF Set Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("SetCollection", "UAF Set Collection")
```

<a id="sym-341134"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_AbstractSkeletonSetCollection::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(148, 148, 73))
```

<a id="sym-341135"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonSetCollection::GetAssetClass() const
```

Возвращает результат UAbstractSkeletonSetCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UAbstractSkeletonSetCollection::StaticClass()
```

<a id="sym-341136"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.cpp, строка 25 · function

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonSetCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 25–34

```
27 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
29   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
30   Вызывает MakeShared<UE::UAF::Editor::FSetCollectionEditorToolkit>()->InitEditor(Assets)
33 Возвращает EAssetCommandResult::Handled
```

<a id="sym-341137"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.cpp, строка 36 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonSetCollection::GetAssetCategories() const
```

AST · строки 36–40

```
38 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
39 Возвращает Categories
```

<a id="sym-341138"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_AbstractSkeletonSetCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341133)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-341139"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AbstractSkeletonSetCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341134)

<a id="sym-341140"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonSetCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341135)

<a id="sym-341141"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonSetCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341136)

<a id="sym-341142"></a>

## UAssetDefinition_AbstractSkeletonSetCollection::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonSetCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341137)

<a id="sym-341143"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.cpp, строка 13 · function

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 13–30

```
15 Записывает в SetCollection значение CastChecked<UAbstractSkeletonSetCollection>(InObjects[0])
17 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("AbstractSkeletonSetCollectionEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab("AbstractSkeletonSetCollection_SetTab", ETabState::OpenedTab) ) );
29 Вызывает InitAssetEditor(EToolkitMode::Standalone, {}, "AbstractSkeletonSetCollectionEditorToolkit", Layout, true, true, InObjects)
```

<a id="sym-341144"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.cpp, строка 32 · function

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 32–48

```
34 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
36 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("AbstractSkeletonSetCollectionEditor", "Abstract Skeleton Set Editor"))
38 Вызывает InTabManager->RegisterTabSpawner("AbstractSkeletonSetCollection_SetTab", FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab) .CanEverClose(false) [ SNew(SSetCollection, SetCollection) ]; })) .SetDisplayName(LOCTEXT("SetTab_DisplayName", "Abstract Skeleton Set")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-341145"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners::__anon0cbbb1d60102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.cpp, строка 39 · function

```
UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners::__anon0cbbb1d60102(const FSpawnTabArgs&)
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — [this]
40 Возвращает SNew(SDockTab) .CanEverClose(false) [ SNew(SSetCollection, SetCollection) ]
```

<a id="sym-341146"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.cpp, строка 50 · function

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 50–54

```
52 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
53 Вызывает InTabManager->UnregisterTabSpawner("AbstractSkeletonSetCollection_SetTab")
```

<a id="sym-341147"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 14 · prototype

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0342.md#sym-341143)

<a id="sym-341148"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 17 · prototype

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341144)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-341149"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 18 · prototype

```
void UE::UAF::Editor::FSetCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341146)

<a id="sym-341150"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 20 · function

```
FName UE::UAF::Editor::FSetCollectionEditorToolkit::GetToolkitFName() const
```

AST · строки 20–20

```
20 Возвращает "AbstractSkeletonSetCollectionEditor"
```

<a id="sym-341151"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 21 · function

```
FText UE::UAF::Editor::FSetCollectionEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "Abstract Skeleton Set Collection Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает INVTEXT("Abstract Skeleton Set Collection Editor")
```

<a id="sym-341152"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 22 · function

```
FString UE::UAF::Editor::FSetCollectionEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 22–22

```
22 Возвращает "Abstract Skeleton Set Collection Editor "
```

<a id="sym-341153"></a>

## UE::UAF::Editor::FSetCollectionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionEditor.h, строка 23 · function

```
FLinearColor UE::UAF::Editor::FSetCollectionEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-341154"></a>

## UAbstractSkeletonSetCollectionFactory::UAbstractSkeletonSetCollectionFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionFactory.cpp, строка 10 · function

```
UAbstractSkeletonSetCollectionFactory::UAbstractSkeletonSetCollectionFactory()
```

AST · строки 10–15

```
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UAbstractSkeletonSetCollection::StaticClass()
```

<a id="sym-341155"></a>

## UAbstractSkeletonSetCollectionFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionFactory.cpp, строка 17 · function

```
bool UAbstractSkeletonSetCollectionFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-341156"></a>

## UAbstractSkeletonSetCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetCollectionFactory.cpp, строка 22 · function

```
UObject * UAbstractSkeletonSetCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 22–33

```
24 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
25 Если (InParent == GetTransientPackage())
27   Обновляет FlagsToUse операцией &= с ~RF_Standalone
30 Объявляет — TObjectPtr<UAbstractSkeletonSetCollection> NewSetCollection = NewObject<UAbstractSkeletonSetCollection>(InParent, Class, Name, FlagsToUse);
32 Возвращает NewSetCollection
```

<a id="sym-341157"></a>

## UE::UAF::Editor::FSetDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 11 · function

```
TSharedRef<FSetDragDropOp> UE::UAF::Editor::FSetDragDropOp::New(TArray<FAbstractSkeletonSet> && InSets)
```

AST · строки 11–19

```
13 Объявляет — TSharedRef<FSetDragDropOp> Operation = MakeShared<FSetDragDropOp>();
14 Записывает в Operation->Sets значение InSets
16 Вызывает Operation->Construct()
18 Возвращает Operation
```

<a id="sym-341158"></a>

## UE::UAF::Editor::FSetDragDropOp::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 21 · function

```
void UE::UAF::Editor::FSetDragDropOp::Construct()
```

AST · строки 21–29

```
23 Вызывает FDecoratedDragDropOp::Construct()
25 Вызывает check(!Sets.IsEmpty())
26 Записывает в CachedSetsText значение Sets.Num() == 1 ? FText::FromName(Sets[0].SetName) : FText::Format(LOCTEXT("MultipleSetsTooltip", "{0} and {1} more"), FText::FromName(Sets[0].SetName), FText::AsNumber(Sets.Num() - 1))
```

<a id="sym-341159"></a>

## UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 31 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator() const
```

AST · строки 31–69

```
33 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([this]() { switch (Operation) { case EOperation::None: return CachedSetsText; case EOperation::Bind: return FText::Format(LOCTEXT("BindSet", "Bind <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), CachedSetsText, FText::FromName(OperationSetName)); case EOperation::Reparent: return OperationSetName != NAME_None ? FText::Format(LOCTEXT("ParentSet", "Parent <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), CachedSetsText, FText::FromName(OperationSetName)) : FText::Format(LOCTEXT("Unparent", "Unparent <RichTextBlock.Bold>{0}</>"), CachedSetsText); } return FText::GetEmpty(); }) ] ]
```

<a id="sym-341160"></a>

## UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator::__anon6a272af60102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 53 · function

```
UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator::__anon6a272af60102()
```

Лямбда AST · строки 53–66

```
52 Захват лямбды — [this]
54 Выбор ветви — switch (Operation)
56   Ветка EOperation::None
57     Возвращает CachedSetsText
58   Ветка EOperation::Bind
59     Возвращает FText::Format(LOCTEXT("BindSet", "Bind <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), CachedSetsText, FText::FromName(OperationSetName))
60   Ветка EOperation::Reparent
61     Возвращает OperationSetName != NAME_None ? FText::Format(LOCTEXT("ParentSet", "Parent <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), CachedSetsText, FText::FromName(OperationSetName)) : FText::Format(LOCTEXT("Unparent", "Unparent <RichTextBlock.Bold>{0}</>"), CachedSetsText)
65 Возвращает FText::GetEmpty()
```

<a id="sym-341161"></a>

## UE::UAF::Editor::FSetDragDropOp::SetOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 71 · function

```
void UE::UAF::Editor::FSetDragDropOp::SetOperation(const EOperation InOperation,const FName InOperationSetName)
```

AST · строки 71–75

```
73 Записывает в Operation значение InOperation
74 Записывает в OperationSetName значение InOperationSetName
```

<a id="sym-341162"></a>

## UE::UAF::Editor::FSetDragDropOp::ClearOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 77 · function

```
void UE::UAF::Editor::FSetDragDropOp::ClearOperation()
```

AST · строки 77–81

```
79 Записывает в Operation значение EOperation::None
80 Записывает в OperationSetName значение NAME_None
```

<a id="sym-341163"></a>

## UE::UAF::Editor::FSetDragDropOp::GetDraggedSets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.cpp, строка 83 · function

```
const TArray<FAbstractSkeletonSet> & UE::UAF::Editor::FSetDragDropOp::GetDraggedSets() const
```

Границы Ctags · строки 83–86

```
85 Возвращает Sets
```

<a id="sym-341164"></a>

## UE::UAF::Editor::FSetDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 21 · prototype

```
UE::UAF::Editor::FSetDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSetDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-341165"></a>

## UE::UAF::Editor::FSetDragDropOp::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 25 · prototype

```
void UE::UAF::Editor::FSetDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0342.md#sym-341158)

<a id="sym-341166"></a>

## UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 27 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FSetDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341159)

<a id="sym-341167"></a>

## UE::UAF::Editor::FSetDragDropOp::SetOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 29 · prototype

```
void UE::UAF::Editor::FSetDragDropOp::SetOperation(const EOperation InOperation,const FName InOperationSetName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341161)

<a id="sym-341168"></a>

## UE::UAF::Editor::FSetDragDropOp::ClearOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 30 · prototype

```
void UE::UAF::Editor::FSetDragDropOp::ClearOperation()
```

[Разбор связанной реализации](symbols-0342.md#sym-341162)

<a id="sym-341169"></a>

## UE::UAF::Editor::FSetDragDropOp::GetDraggedSets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SetDragDrop.h, строка 32 · prototype

```
const TArray<FAbstractSkeletonSet> & UE::UAF::Editor::FSetDragDropOp::GetDraggedSets() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341163)

<a id="sym-341170"></a>

## UE::UAF::Editor::FSkeletonTreeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SkeletonTreeDragDrop.h, строка 14 · function

```
UE::UAF::Editor::FSkeletonTreeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSkeletonTreeDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 14–24

```
18 Объявляет — TSharedRef<FSkeletonTreeDragDropOp> Operation = MakeShared<FSkeletonTreeDragDropOp>();
19 Записывает в Operation->Items значение MoveTemp(InItems)
21 Вызывает Operation->Construct()
23 Возвращает Operation
```

<a id="sym-341171"></a>

## UE::UAF::Editor::FSkeletonTreeDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SkeletonTreeDragDrop.h, строка 26 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FSkeletonTreeDragDropOp::GetDefaultDecorator() const
```

AST · строки 26–35

```
28 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(Items.Num() == 1 ? FText::FromName(Items[0]->BoneName) : FText::Format(NSLOCTEXT("UE::UAF::Editor::FSkeletonTreeDragDropOp", "MultipleBonesTooltip", "{0} bones"), FText::AsNumber(Items.Num()))) ]
```

<a id="sym-341172"></a>

## UAssetDefinition_UAFBlendMask::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.cpp, строка 12 · function

```
FText UAssetDefinition_UAFBlendMask::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "UAF Blend Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("AssetDisplayName", "UAF Blend Mask")
```

<a id="sym-341173"></a>

## UAssetDefinition_UAFBlendMask::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_UAFBlendMask::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Yellow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FLinearColor(FColor::Yellow)
```

<a id="sym-341174"></a>

## UAssetDefinition_UAFBlendMask::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.cpp, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UAFBlendMask::GetAssetClass() const
```

Возвращает результат UUAFBlendMask::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UUAFBlendMask::StaticClass()
```

<a id="sym-341175"></a>

## UAssetDefinition_UAFBlendMask::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinition_UAFBlendMask::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 27–36

```
29 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
31   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
32   Вызывает MakeShared<UE::UAF::FBlendMaskEditorToolkit>()->InitEditor(Assets)
35 Возвращает EAssetCommandResult::Handled
```

<a id="sym-341176"></a>

## UAssetDefinition_UAFBlendMask::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.cpp, строка 38 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFBlendMask::GetAssetCategories() const
```

AST · строки 38–42

```
40 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
41 Возвращает Categories
```

<a id="sym-341177"></a>

## UAssetDefinition_UAFBlendMask::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_UAFBlendMask::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341172)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-341178"></a>

## UAssetDefinition_UAFBlendMask::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_UAFBlendMask::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341173)

<a id="sym-341179"></a>

## UAssetDefinition_UAFBlendMask::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_UAFBlendMask::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341174)

<a id="sym-341180"></a>

## UAssetDefinition_UAFBlendMask::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_UAFBlendMask::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341175)

<a id="sym-341181"></a>

## UAssetDefinition_UAFBlendMask::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFBlendMask::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341176)

<a id="sym-341182"></a>

## UE::UAF::FBlendMaskEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 16 · function

```
FText UE::UAF::FBlendMaskEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Blend Mask Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ToolkitName", "Blend Mask Editor")
```

<a id="sym-341183"></a>

## UE::UAF::FBlendMaskEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 21 · function

```
void UE::UAF::FBlendMaskEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 21–55

```
23 Записывает в BlendMask значение CastChecked<UUAFBlendMask>(InObjects[0])
25 Вызывает BlendMask->Table->SetFlags(RF_Transactional)
26 Вызывает BlendMask->UpdateHierarchy()
28 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("BlendMaskEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab("BlendMaskEditorTableTab", ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab("BlendMaskEditorDetailsTab", ETabState::OpenedTab) ) );
46 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, "BlendMaskEditor", Layout, true, true, InObjects)
48 Вызывает ExtendToolbar()
50 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendMask->GetSkeleton();
51 Если (Skeleton)
53   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateRaw(this, &FBlendMaskEditorToolkit::OnSkeletonHierarchyChanged))
```

<a id="sym-341184"></a>

## UE::UAF::FBlendMaskEditorToolkit::OnClose

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 57 · function

```
void UE::UAF::FBlendMaskEditorToolkit::OnClose()
```

AST · строки 57–64

```
59 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendMask->GetSkeleton();
60 Если (Skeleton)
62   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
```

<a id="sym-341185"></a>

## UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 66 · function

```
void UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 66–109

```
68 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
70 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("BlendMaskStandaloneEditor", "Blend Mask Editor"))
74 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
76 Объявляет — TSharedRef<IHierarchyTable> TableWidget = HierarchyTableModule.CreateHierarchyTableWidget(BlendMask->Table);
77 Записывает в HierarchyTableWidgetInterface значение TableWidget
79 Вызывает InTabManager->RegisterTabSpawner("BlendMaskEditorTableTab", FOnSpawnTab::CreateLambda([this, TableWidget](const FSpawnTabArgs&) { return SNew(SDockTab) [ TableWidget ]; })) .SetDisplayName(LOCTEXT("BlendMask", "Blend Mask")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
92 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
94 Объявляет — FDetailsViewArgs DetailsViewArgs;
95 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
96 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
97 Вызывает DetailsView->SetObjects(TArray<UObject*>{ BlendMask })
99 Вызывает InTabManager->RegisterTabSpawner("BlendMaskEditorDetailsTab", FOnSpawnTab::CreateLambda([=](const FSpawnTabArgs&) { return SNew(SDockTab) [ DetailsView ]; })) .SetDisplayName(INVTEXT("Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-341186"></a>

## UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners::__anon00a913bf0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 80 · function

```
UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners::__anon00a913bf0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [this, TableWidget]
81 Возвращает SNew(SDockTab) [ TableWidget ]
```

<a id="sym-341187"></a>

## UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners::__anon00a913bf0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 100 · function

```
UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners::__anon00a913bf0202(const FSpawnTabArgs&)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [=]
101 Возвращает SNew(SDockTab) [ DetailsView ]
```

<a id="sym-341188"></a>

## UE::UAF::FBlendMaskEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 111 · function

```
void UE::UAF::FBlendMaskEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 111–116

```
113 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
114 Вызывает InTabManager->UnregisterTabSpawner("BlendMaskEditorTableTab")
115 Вызывает InTabManager->UnregisterTabSpawner("BlendMaskEditorDetailsTab")
```

<a id="sym-341189"></a>

## UE::UAF::FBlendMaskEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 118 · function

```
void UE::UAF::FBlendMaskEditorToolkit::OnSkeletonHierarchyChanged()
```

AST · строки 118–122

```
120 Вызывает BlendMask->UpdateHierarchy()
121 Вызывает BlendMask->UpdateCachedData()
```

<a id="sym-341190"></a>

## UE::UAF::FBlendMaskEditorToolkit::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.cpp, строка 124 · function

```
void UE::UAF::FBlendMaskEditorToolkit::ExtendToolbar()
```

AST · строки 124–140

```
126 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
127 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> Handler = HierarchyTableModule.CreateTableHandler(BlendMask->Table);
128 Если (!ensure(Handler))
130   Завершает вызов без значения
133 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
135 Объявляет — FName ParentName;
136 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
138 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
139 Вызывает Handler->ExtendToolbar(ToolMenu, *HierarchyTableWidgetInterface)
```

<a id="sym-341191"></a>

## UE::UAF::FBlendMaskEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 17 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0342.md#sym-341183)

<a id="sym-341192"></a>

## UE::UAF::FBlendMaskEditorToolkit::OnClose

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 20 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0342.md#sym-341184)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-341193"></a>

## UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 22 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341185)

<a id="sym-341194"></a>

## UE::UAF::FBlendMaskEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 23 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341188)

<a id="sym-341195"></a>

## UE::UAF::FBlendMaskEditorToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 25 · function

```
FName UE::UAF::FBlendMaskEditorToolkit::GetToolkitFName() const
```

AST · строки 25–25

```
25 Возвращает "BlendMaskEditor"
```

<a id="sym-341196"></a>

## UE::UAF::FBlendMaskEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 26 · prototype

```
FText UE::UAF::FBlendMaskEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341182)

<a id="sym-341197"></a>

## UE::UAF::FBlendMaskEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 27 · function

```
FString UE::UAF::FBlendMaskEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 27–27

```
27 Возвращает "Blend Mask "
```

<a id="sym-341198"></a>

## UE::UAF::FBlendMaskEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 28 · function

```
FLinearColor UE::UAF::FBlendMaskEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 28–28

```
28 Возвращает {}
```

<a id="sym-341199"></a>

## UE::UAF::FBlendMaskEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 32 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::OnSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341189)

<a id="sym-341200"></a>

## UE::UAF::FBlendMaskEditorToolkit::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskEditorToolkit.h, строка 34 · prototype

```
void UE::UAF::FBlendMaskEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0342.md#sym-341190)

<a id="sym-341201"></a>

## UUAFBlendMaskFactory::UUAFBlendMaskFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.cpp, строка 16 · function

```
UUAFBlendMaskFactory::UUAFBlendMaskFactory()
```

AST · строки 16–20

```
18 Записывает в SupportedClass значение UUAFBlendMask::StaticClass()
19 Записывает в bCreateNew значение true
```

<a id="sym-341202"></a>

## UUAFBlendMaskFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.cpp, строка 22 · function

```
UObject * UUAFBlendMaskFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–36

```
24 Объявляет — TObjectPtr<UUAFBlendMask> NewBlendMask = NewObject<UUAFBlendMask>(InParent, Class, Name, Flags, Context);
25 Записывает в NewBlendMask->Table значение NewObject<UHierarchyTable>(NewBlendMask)
29 Вызывает NewBlendMask->Table->Initialize(TableMetadata, FHierarchyTable_ElementType_Mask::StaticStruct())
31 Вызывает check(TableHandler)
32 Вызывает TableHandler->SetHierarchyTable(NewBlendMask->Table)
33 Вызывает TableHandler->ConstructHierarchy()
35 Возвращает NewBlendMask
```

<a id="sym-341203"></a>

## UUAFBlendMaskFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.cpp, строка 38 · function

```
bool UUAFBlendMaskFactory::ConfigureProperties()
```

AST · строки 38–51

```
40 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
42 Записывает в TableHandler значение HierarchyTableModule.CreateTableHandler(FHierarchyTable_TableType_Skeleton::StaticStruct())
43 Вызывает check(TableHandler)
45 Записывает в TableMetadata значение FInstancedStruct(FHierarchyTable_TableType_Skeleton::StaticStruct())
48 Объявляет — const bool bSuccess = TableHandler->FactoryConfigureProperties(TableMetadata);
50 Возвращает bSuccess
```

<a id="sym-341204"></a>

## UUAFBlendMaskFactory::UUAFBlendMaskFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.h, строка 19 · prototype

```
UUAFBlendMaskFactory::UUAFBlendMaskFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341201)

<a id="sym-341205"></a>

## UUAFBlendMaskFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.h, строка 22 · prototype

```
UObject * UUAFBlendMaskFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0342.md#sym-341202)

Комментарий исходника

```
UFactory interface
```

<a id="sym-341206"></a>

## UUAFBlendMaskFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendMask/BlendMaskFactory.h, строка 23 · prototype

```
bool UUAFBlendMaskFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341203)

<a id="sym-341207"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 15 · function

```
FText UAssetDefinition_UAFBlendProfile::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "UAF Blend Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("AssetDisplayName", "UAF Blend Profile")
```

<a id="sym-341208"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_UAFBlendProfile::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Yellow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLinearColor(FColor::Yellow)
```

<a id="sym-341209"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UAFBlendProfile::GetAssetClass() const
```

Возвращает результат UUAFBlendProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UUAFBlendProfile::StaticClass()
```

<a id="sym-341210"></a>

## UAssetDefinition_UAFBlendProfile::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 30 · function

```
EAssetCommandResult UAssetDefinition_UAFBlendProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 30–39

```
32 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
34   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
35   Вызывает MakeShared<UE::UAF::FBlendProfileEditorToolkit>()->InitEditor(Assets)
38 Возвращает EAssetCommandResult::Handled
```

<a id="sym-341211"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 41 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFBlendProfile::GetAssetCategories() const
```

AST · строки 41–45

```
43 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
44 Возвращает Categories
```

<a id="sym-341212"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetStatusInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.cpp, строка 47 · function

```
void UAssetDefinition_UAFBlendProfile::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

AST · строки 47–73

```
49 Объявляет — using namespace UE::UAF;
51 Вызывает Super::GetAssetStatusInfo(InAssetStatusInfoProvider, OutStatusInfo)
53 Объявляет — const FAssetData AssetData = InAssetStatusInfoProvider->TryGetAssetData();
54 Если (AssetData.IsValid())
56   Объявляет — FString BlendProfileType;
57   Если (AssetData.GetTagValue(AssetRegistryTag_BlendProfileType, BlendProfileType))
59     Объявляет — FAssetDisplayInfo TypeStatus;
60     Записывает в TypeStatus.Priority значение FAssetStatusPriority(EStatusSeverity::Info)
61     Записывает в TypeStatus.IsVisible значение EVisibility::Visible
62     Записывает в TypeStatus.StatusIcon значение (BlendProfileType == AssetRegistryTag_BlendProfileType_TimeProfile) ? FUAFStyle::Get().GetBrush("BlendProfiles.TimeProfile") : FUAFStyle::Get().GetBrush("BlendProfiles.WeightProfile")
65     Записывает в TypeStatus.StatusDescription значение (BlendProfileType == AssetRegistryTag_BlendProfileType_TimeProfile) ? LOCTEXT("AssetDefinition_UAFBlendProfile_TimeProfileTypeTooltip", "Time Blend Profile") : LOCTEXT("AssetDefinition_UAFBlendProfile_WeightProfileTypeTooltip", "Weight Blend Profile")
69     Вызывает OutStatusInfo.Add(MoveTemp(TypeStatus))
```

<a id="sym-341213"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_UAFBlendProfile::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341207)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-341214"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_UAFBlendProfile::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341208)

<a id="sym-341215"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_UAFBlendProfile::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341209)

<a id="sym-341216"></a>

## UAssetDefinition_UAFBlendProfile::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_UAFBlendProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341210)

<a id="sym-341217"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFBlendProfile::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341211)

<a id="sym-341218"></a>

## UAssetDefinition_UAFBlendProfile::GetAssetStatusInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileAssetDefinition.h, строка 21 · prototype

```
void UAssetDefinition_UAFBlendProfile::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341212)

<a id="sym-341219"></a>

## UE::UAF::FBlendProfileEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 16 · function

```
FText UE::UAF::FBlendProfileEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Blend Profile Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ToolkitName", "Blend Profile Editor")
```

<a id="sym-341220"></a>

## UE::UAF::FBlendProfileEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 21 · function

```
void UE::UAF::FBlendProfileEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 21–55

```
23 Записывает в BlendProfile значение CastChecked<UUAFBlendProfile>(InObjects[0])
25 Вызывает BlendProfile->Table->SetFlags(RF_Transactional)
26 Вызывает BlendProfile->UpdateHierarchy()
28 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("BlendProfileEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab("BlendProfileEditorTableTab", ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab("BlendProfileEditorDetailsTab", ETabState::OpenedTab) ) );
46 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, "BlendProfileEditor", Layout, true, true, InObjects)
48 Вызывает ExtendToolbar()
50 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendProfile->GetSkeleton();
51 Если (Skeleton)
53   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateRaw(this, &FBlendProfileEditorToolkit::OnSkeletonHierarchyChanged))
```

<a id="sym-341221"></a>

## UE::UAF::FBlendProfileEditorToolkit::OnClose

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 57 · function

```
void UE::UAF::FBlendProfileEditorToolkit::OnClose()
```

AST · строки 57–64

```
59 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendProfile->GetSkeleton();
60 Если (Skeleton)
62   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
```

<a id="sym-341222"></a>

## UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 66 · function

```
void UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 66–109

```
68 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
70 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("BlendProfileStandaloneEditor", "Blend Profile Editor"))
74 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
76 Объявляет — TSharedRef<IHierarchyTable> TableWidget = HierarchyTableModule.CreateHierarchyTableWidget(BlendProfile->Table);
77 Записывает в HierarchyTableWidgetInterface значение TableWidget
79 Вызывает InTabManager->RegisterTabSpawner("BlendProfileEditorTableTab", FOnSpawnTab::CreateLambda([this, TableWidget](const FSpawnTabArgs&) { return SNew(SDockTab) [ TableWidget ]; })) .SetDisplayName(LOCTEXT("BlendProfile", "Blend Profile")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
92 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
94 Объявляет — FDetailsViewArgs DetailsViewArgs;
95 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
96 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
97 Вызывает DetailsView->SetObjects(TArray<UObject*>{ BlendProfile })
99 Вызывает InTabManager->RegisterTabSpawner("BlendProfileStandaloneEditorDetailsTab", FOnSpawnTab::CreateLambda([=](const FSpawnTabArgs&) { return SNew(SDockTab) [ DetailsView ]; })) .SetDisplayName(INVTEXT("Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-341223"></a>

## UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners::__anon4855e5e90102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 80 · function

```
UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners::__anon4855e5e90102(const FSpawnTabArgs&)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [this, TableWidget]
81 Возвращает SNew(SDockTab) [ TableWidget ]
```

<a id="sym-341224"></a>

## UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners::__anon4855e5e90202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 100 · function

```
UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners::__anon4855e5e90202(const FSpawnTabArgs&)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [=]
101 Возвращает SNew(SDockTab) [ DetailsView ]
```

<a id="sym-341225"></a>

## UE::UAF::FBlendProfileEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 111 · function

```
void UE::UAF::FBlendProfileEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 111–116

```
113 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
114 Вызывает InTabManager->UnregisterTabSpawner("BlendProfileEditorTableTab")
115 Вызывает InTabManager->UnregisterTabSpawner("BlendProfileEditorDetailsTab")
```

<a id="sym-341226"></a>

## UE::UAF::FBlendProfileEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 118 · function

```
void UE::UAF::FBlendProfileEditorToolkit::OnSkeletonHierarchyChanged()
```

AST · строки 118–122

```
120 Вызывает BlendProfile->UpdateHierarchy()
121 Вызывает BlendProfile->UpdateCachedData()
```

<a id="sym-341227"></a>

## UE::UAF::FBlendProfileEditorToolkit::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.cpp, строка 124 · function

```
void UE::UAF::FBlendProfileEditorToolkit::ExtendToolbar()
```

AST · строки 124–140

```
126 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
127 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> Handler = HierarchyTableModule.CreateTableHandler(BlendProfile->Table);
128 Если (!ensure(Handler))
130   Завершает вызов без значения
133 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
135 Объявляет — FName ParentName;
136 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
138 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
139 Вызывает Handler->ExtendToolbar(ToolMenu, *HierarchyTableWidgetInterface)
```

<a id="sym-341228"></a>

## UE::UAF::FBlendProfileEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 17 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0342.md#sym-341220)

<a id="sym-341229"></a>

## UE::UAF::FBlendProfileEditorToolkit::OnClose

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 20 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0342.md#sym-341221)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-341230"></a>

## UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 22 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341222)

<a id="sym-341231"></a>

## UE::UAF::FBlendProfileEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 23 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0342.md#sym-341225)

<a id="sym-341232"></a>

## UE::UAF::FBlendProfileEditorToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 25 · function

```
FName UE::UAF::FBlendProfileEditorToolkit::GetToolkitFName() const
```

AST · строки 25–25

```
25 Возвращает "BlendProfileEditor"
```

<a id="sym-341233"></a>

## UE::UAF::FBlendProfileEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 26 · prototype

```
FText UE::UAF::FBlendProfileEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341219)

<a id="sym-341234"></a>

## UE::UAF::FBlendProfileEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 27 · function

```
FString UE::UAF::FBlendProfileEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 27–27

```
27 Возвращает "Blend Profile "
```

<a id="sym-341235"></a>

## UE::UAF::FBlendProfileEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 28 · function

```
FLinearColor UE::UAF::FBlendProfileEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 28–28

```
28 Возвращает {}
```

<a id="sym-341236"></a>

## UE::UAF::FBlendProfileEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 32 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::OnSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341226)

<a id="sym-341237"></a>

## UE::UAF::FBlendProfileEditorToolkit::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileEditorToolkit.h, строка 34 · prototype

```
void UE::UAF::FBlendProfileEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0342.md#sym-341227)

<a id="sym-341238"></a>

## UUAFBlendProfileFactory::UUAFBlendProfileFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 19 · function

```
UUAFBlendProfileFactory::UUAFBlendProfileFactory()
```

AST · строки 19–24

```
20 Инициализирует — : BlendProfileType(EUAFBlendProfileType::WeightFactor)
22 Записывает в SupportedClass значение UUAFBlendProfile::StaticClass()
23 Записывает в bCreateNew значение true
```

<a id="sym-341239"></a>

## UUAFBlendProfileFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 26 · function

```
UObject * UUAFBlendProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 26–49

```
28 Объявляет — TObjectPtr<UUAFBlendProfile> NewBlendProfile = NewObject<UUAFBlendProfile>(InParent, Class, Name, Flags, Context);
29 Записывает в NewBlendProfile->Table значение NewObject<UHierarchyTable>(NewBlendProfile)
30 Записывает в NewBlendProfile->Type значение BlendProfileType
34 Вызывает NewBlendProfile->Table->Initialize(TableMetadata, FHierarchyTable_ElementType_Float::StaticStruct())
36 Вызывает check(TableHandler)
37 Вызывает TableHandler->SetHierarchyTable(NewBlendProfile->Table)
38 Вызывает TableHandler->ConstructHierarchy()
40 Если (FHierarchyTableEntryData* RootEntry = NewBlendProfile->Table->GetMutableTableEntry(0))
42   Если (ensure(RootEntry->IsOverridden()))
44     Записывает в RootEntry->GetMutableValue<FHierarchyTable_ElementType_Float>()->Value значение 1.0f
48 Возвращает NewBlendProfile
```

<a id="sym-341240"></a>

## UUAFBlendProfileFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 51 · function

```
bool UUAFBlendProfileFactory::ConfigureProperties()
```

AST · строки 51–54

```
53 Возвращает ConfigureBlendProfileType() && ConfigureBlendProfileHierarchy()
```

<a id="sym-341241"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 56 · function

```
bool UUAFBlendProfileFactory::ConfigureBlendProfileType()
```

AST · строки 56–102

```
58 Объявляет — bool bConfirmClicked = false;
60 Объявляет — TSharedPtr<SWindow> Window;
61 Записывает в Window значение SAssignNew(Window, SWindow) .Title(LOCTEXT("Title", "Choose Blend Profile Type")) .ClientSize(FVector2D(400, 400)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SEnumComboBox, StaticEnum<EUAFBlendProfileType>()) .CurrentValue_Lambda([this]() { return static_cast<int32>(BlendProfileType); }) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type SelectInfo) { BlendProfileType = static_cast<EUAFBlendProfileType>(InEnumValue); }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked_Lambda([&]() { bConfirmClicked = true; Window->RequestDestroyWindow(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("Confirm", "Confirm")) ] ] ]
99 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
101 Возвращает bConfirmClicked
```

<a id="sym-341242"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 73 · function

```
UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140102()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [this]
74 Возвращает static_cast<int32>(BlendProfileType)
```

<a id="sym-341243"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 77 · function

```
UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140202(int32 InEnumValue, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Записывает в BlendProfileType значение static_cast<EUAFBlendProfileType>(InEnumValue)
```

<a id="sym-341244"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 86 · function

```
UUAFBlendProfileFactory::ConfigureBlendProfileType::__anon5279a3140302()
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [&]
87 Записывает в bConfirmClicked значение true
88 Вызывает Window->RequestDestroyWindow()
89 Возвращает FReply::Handled()
```

<a id="sym-341245"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.cpp, строка 104 · function

```
bool UUAFBlendProfileFactory::ConfigureBlendProfileHierarchy()
```

AST · строки 104–115

```
106 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
108 Записывает в TableHandler значение HierarchyTableModule.CreateTableHandler(FHierarchyTable_TableType_Skeleton::StaticStruct())
109 Вызывает check(TableHandler)
111 Записывает в TableMetadata значение FInstancedStruct(FHierarchyTable_TableType_Skeleton::StaticStruct())
114 Возвращает TableHandler->FactoryConfigureProperties(TableMetadata)
```

<a id="sym-341246"></a>

## UUAFBlendProfileFactory::UUAFBlendProfileFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.h, строка 20 · prototype

```
UUAFBlendProfileFactory::UUAFBlendProfileFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341238)

<a id="sym-341247"></a>

## UUAFBlendProfileFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.h, строка 23 · prototype

```
UObject * UUAFBlendProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0342.md#sym-341239)

Комментарий исходника

```
UFactory interface
```

<a id="sym-341248"></a>

## UUAFBlendProfileFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.h, строка 24 · prototype

```
bool UUAFBlendProfileFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341240)

<a id="sym-341249"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.h, строка 27 · prototype

```
bool UUAFBlendProfileFactory::ConfigureBlendProfileType()
```

[Разбор связанной реализации](symbols-0342.md#sym-341241)

<a id="sym-341250"></a>

## UUAFBlendProfileFactory::ConfigureBlendProfileHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/BlendProfile/BlendProfileFactory.h, строка 29 · prototype

```
bool UUAFBlendProfileFactory::ConfigureBlendProfileHierarchy()
```

[Разбор связанной реализации](symbols-0342.md#sym-341245)

<a id="sym-341251"></a>

## UE::UAF::Editor::SDebugInstanceTreeRow::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 39 · function

```
UE::UAF::Editor::SDebugInstanceTreeRow::SLATE_BEGIN_ARGS(SDebugInstanceTreeRow)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-341252"></a>

## UE::UAF::Editor::SDebugInstanceTreeRow::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 44 · function

```
void UE::UAF::Editor::SDebugInstanceTreeRow::Construct(const FArguments & InArgs,SVariableWatch::FDebugInstanceTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTableView,const bool bInHighlight)
```

AST · строки 44–50

```
46 Записывает в Item значение InItem
47 Записывает в bHighlight значение bInHighlight
49 Вызывает FSuperRowType::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-341253"></a>

## UE::UAF::Editor::SDebugInstanceTreeRow::GenerateWidgetForColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 52 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SDebugInstanceTreeRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 52–67

```
54 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(bHighlight ? FAppStyle::Get().GetSlateColor("Colors.AccentBlue") : FSlateColor::UseForeground()) .Text(FText::FromString(Item->Asset ? Item->Asset->GetName() : FString())) ]
```

<a id="sym-341254"></a>

## UE::UAF::Editor::SVariableWatchRow::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 76 · function

```
UE::UAF::Editor::SVariableWatchRow::SLATE_BEGIN_ARGS(SVariableWatchRow)
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-341255"></a>

## UE::UAF::Editor::SVariableWatchRow::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 81 · function

```
void UE::UAF::Editor::SVariableWatchRow::Construct(const FArguments & InArgs,SVariableWatch::FVariablesBoxItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<SVariableWatch> InVariableWatch)
```

AST · строки 81–87

```
83 Записывает в Item значение InItem
84 Записывает в VariableWatch значение InVariableWatch
86 Вызывает FSuperRowType::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-341256"></a>

## UE::UAF::Editor::SVariableWatchRow::GenerateWidgetForColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 89 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SVariableWatchRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 89–128

```
91 Если (InColumnId == ColumnId_VariableName)
93   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 2.0f, 0.0f, 2.0f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(FText::FromName(*Item)) ]
105 Если (InColumnId == ColumnId_VariableValue)
107   Объявляет — FSinglePropertyParams SinglePropertyArgs;
108   Записывает в SinglePropertyArgs.NamePlacement значение EPropertyNamePlacement::Hidden
109   Записывает в SinglePropertyArgs.bHideResetToDefault значение true
111   Объявляет — FInstancedPropertyBag& PropertyBag = VariableWatch.Pin()->Properties;
112   Объявляет — const FName PropName = *Item;
114   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
115   Объявляет — const TSharedPtr<ISinglePropertyView> SingleStructPropertyView = PropertyEditorModule.CreateSingleProperty(MakeShared<FInstancePropertyBagStructureDataProvider>(PropertyBag), PropName, SinglePropertyArgs);
116   Вызывает SingleStructPropertyView->SetEnabled(false)
118   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SingleStructPropertyView.ToSharedRef() ]
127 Возвращает SNullWidget::NullWidget
```

<a id="sym-341257"></a>

## UE::UAF::Editor::SVariableWatch::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 135 · function

```
void UE::UAF::Editor::SVariableWatch::Construct(const FArguments & InArgs,const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

AST · строки 135–181

```
137 Записывает в WorkspaceEditor значение InWorkspaceEditor
141 Вызывает InWorkspaceEditor.Pin()->GetEditorModeManager().OnEditorModeIDChanged().AddSP(this, &SVariableWatch::HandleWorkspaceEditorModeChanged)
143 Вызывает InWorkspaceEditor.Pin()->OnFocusedDocumentChanged().AddSP(this, &SVariableWatch::HandleFocusedDocumentChanged)
145 Записывает в DebugInstanceTreeView значение SNew(STreeView<FDebugInstanceTreeItemPtr>) .TreeItemsSource(&RootDebugInstances) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Instance") .DefaultLabel(INVTEXT("Instance")) ) .OnGetChildren(this, &SVariableWatch::InstanceTreeView_OnGetChildren) .OnGenerateRow(this, &SVariableWatch::InstanceTreeView_OnGenerateRow) .OnSelectionChanged(this, &SVariableWatch::InstanceTreeView_OnSelectionChanged)
156 Записывает в VariablesBox значение SNew(SListView<FVariablesBoxItemPtr>) .ListItemsSource(&VariablesBoxSource) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(ColumnId_VariableName) .DefaultLabel(LOCTEXT("ColumnLabel_VariableName", "Variable")) + SHeaderRow::Column(ColumnId_VariableValue) .DefaultLabel(LOCTEXT("ColumnLabel_VariableValue", "Value")) ) .OnGenerateRow(this, &SVariableWatch::VariablesListView_OnGenerateRow)
167 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ DebugInstanceTreeView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ VariablesBox.ToSharedRef() ] ]
```

<a id="sym-341258"></a>

## UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 183 · function

```
void UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances(const bool bForceRegenerate)
```

AST · строки 183–305

```
185 Ветка препроцессора — #if UAF_TRACE_ENABLED
186   Если (!RewindDebugger)
188     Завершает вызов без значения
191   Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
193   Объявляет — const double CurrentScrubTime = RewindDebugger->GetScrubTime();
194   Объявляет — const double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
196   Вызывает RootDebugInstances.Empty()
197   Вызывает DebugInstances.Empty()
199   Объявляет — TraceServices::FFrame Frame;
201   Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*RewindDebugger->GetAnalysisSession());
202   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
203   Если (!FrameProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentTraceTime, Frame))
205     Завершает вызов без значения
209   Объявляет — const FUAFProvider* UAFProvider = AnalysisSession->ReadProvider<FUAFProvider>("UAFProvider");
210   Если (!UAFProvider)
212     Завершает вызов без значения
215   Объявляет — const UE::Workspace::FWorkspaceDocument FocusedDocument = WorkspaceEditor.Pin()->GetFocusedWorkspaceDocument();
216   Объявляет — const FSoftObjectPath FocusedAssetPath = FocusedDocument.Export.GetFirstAssetPath();
218   Вызывает Properties.Reset()
219   Вызывает NativeProperties.Reset()
221   Объявляет — const UObject* WorkspaceDebugObject = nullptr;
222   Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor.Pin()->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
223   Если (EditorMode)
225     Записывает в WorkspaceDebugObject значение EditorMode->GetDebugObjectSelector()->GetDebugObject().Get()
229   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*UAFProvider);
230   Вызывает UAFProvider->EnumerateDataInterfaces(CurrentScrubTime, [this, FocusedAssetPath, UAFProvider, WorkspaceDebugObject](const TSharedRef<const FDataInterfaceData> DataInterfaceData) { UObject* Asset = FObjectTrace::GetObjectFromId(DataInterfaceData->AssetId); if (FSoftObjectPath(Asset) != FocusedAssetPath) { return; } const UObject* OwnerObject = FObjectTrace::GetObjectFromId(DataInterfaceData->OuterObjectId); if (!WorkspaceDebugObject || (WorkspaceDebugObject != OwnerObject && !OwnerObject->IsInOuter(WorkspaceDebugObject))) { return; } TSharedPtr<FDebugInstance> NewDebugInstance = MakeShared<FDebugInstance>(); NewDebugInstance->InstanceId = DataInterfaceData->InstanceId; NewDebugInstance->HostInstanceId = DataInterfaceData->HostInstanceId; NewDebugInstance->Asset = FObjectTrace::GetObjectFromId(DataInterfaceData->AssetId); DebugInstances.Add(NewDebugInstance->InstanceId, NewDebugInstance); uint64 HostInstanceId = NewDebugInstance->HostInstanceId; const FDataInterfaceData* HostInstanceData = UAFProvider->GetDataInterfaceData(HostInstanceId); while (HostInstanceData) { if (!DebugInstances.Contains(HostInstanceId)) { TSharedPtr<FDebugInstance> NewHostDebugInstance = MakeShared<FDebugInstance>(); NewHostDebugInstance->InstanceId = HostInstanceData->InstanceId; NewHostDebugInstance->HostInstanceId = HostInstanceData->HostInstanceId; NewHostDebugInstance->Asset = FObjectTrace::GetObjectFromId(HostInstanceData->AssetId); DebugInstances.Add(NewHostDebugInstance->InstanceId, NewHostDebugInstance); HostInstanceId = NewHostDebugInstance->HostInstanceId; HostInstanceData = UAFProvider->GetDataInterfaceData(HostInstanceId); } else { break; } } if (!DebugInstances.Contains(HostInstanceId)) { TSharedPtr<FDebugInstance> NewHostDebugInstance = MakeShared<FDebugInstance>(); NewHostDebugInstance->InstanceId = HostInstanceId; NewHostDebugInstance->HostInstanceId = 0; NewHostDebugInstance->Asset = FObjectTrace::GetObjectFromId(HostInstanceId); DebugInstances.Add(NewHostDebugInstance->InstanceId, NewHostDebugInstance); RootDebugInstances.Add(NewHostDebugInstance); } })
286   Перебор — for (const auto& [InstanceId, DebugTreeItem] : DebugInstances)
288     Вызывает DebugInstanceTreeView->SetItemExpansion(DebugTreeItem, true)
291   Вызывает DebugInstanceTreeView->RequestTreeRefresh()
293   Если (SelectedDebugInstanceId != 0)
295     Объявляет — const auto DebugInstanceTreeItem = DebugInstances.Find(SelectedDebugInstanceId);
296     Если (DebugInstanceTreeItem)
298       Вызывает DebugInstanceTreeView->SetSelection(*DebugInstanceTreeItem)
303   Вызывает OnDebugInstanceChanged()
```

<a id="sym-341259"></a>

## UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances::__anon9d02eac70102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 231 · function

```
UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances::__anon9d02eac70102(const TSharedRef<const FDataInterfaceData> DataInterfaceData)
```

Лямбда AST · строки 231–283

```
230 Захват лямбды — [this, FocusedAssetPath, UAFProvider, WorkspaceDebugObject]
232 Объявляет — UObject* Asset = FObjectTrace::GetObjectFromId(DataInterfaceData->AssetId);
233 Если (FSoftObjectPath(Asset) != FocusedAssetPath)
235   Завершает вызов без значения
238 Объявляет — const UObject* OwnerObject = FObjectTrace::GetObjectFromId(DataInterfaceData->OuterObjectId);
239 Если (!WorkspaceDebugObject || (WorkspaceDebugObject != OwnerObject && !OwnerObject->IsInOuter(WorkspaceDebugObject)))
241   Завершает вызов без значения
244 Объявляет — TSharedPtr<FDebugInstance> NewDebugInstance = MakeShared<FDebugInstance>();
245 Записывает в NewDebugInstance->InstanceId значение DataInterfaceData->InstanceId
246 Записывает в NewDebugInstance->HostInstanceId значение DataInterfaceData->HostInstanceId
247 Записывает в NewDebugInstance->Asset значение FObjectTrace::GetObjectFromId(DataInterfaceData->AssetId)
249 Вызывает DebugInstances.Add(NewDebugInstance->InstanceId, NewDebugInstance)
251 Объявляет — uint64 HostInstanceId = NewDebugInstance->HostInstanceId;
252 Объявляет — const FDataInterfaceData* HostInstanceData = UAFProvider->GetDataInterfaceData(HostInstanceId);
253 Цикл с условием — while (HostInstanceData)
255   Если (!DebugInstances.Contains(HostInstanceId))
257     Объявляет — TSharedPtr<FDebugInstance> NewHostDebugInstance = MakeShared<FDebugInstance>();
258     Записывает в NewHostDebugInstance->InstanceId значение HostInstanceData->InstanceId
259     Записывает в NewHostDebugInstance->HostInstanceId значение HostInstanceData->HostInstanceId
260     Записывает в NewHostDebugInstance->Asset значение FObjectTrace::GetObjectFromId(HostInstanceData->AssetId)
262     Вызывает DebugInstances.Add(NewHostDebugInstance->InstanceId, NewHostDebugInstance)
264     Записывает в HostInstanceId значение NewHostDebugInstance->HostInstanceId
265     Записывает в HostInstanceData значение UAFProvider->GetDataInterfaceData(HostInstanceId)
267   Иначе
269     Выходит из ближайшего цикла или switch — break;
273 Если (!DebugInstances.Contains(HostInstanceId))
275   Объявляет — TSharedPtr<FDebugInstance> NewHostDebugInstance = MakeShared<FDebugInstance>();
276   Записывает в NewHostDebugInstance->InstanceId значение HostInstanceId
277   Записывает в NewHostDebugInstance->HostInstanceId значение 0
278   Записывает в NewHostDebugInstance->Asset значение FObjectTrace::GetObjectFromId(HostInstanceId)
280   Вызывает DebugInstances.Add(NewHostDebugInstance->InstanceId, NewHostDebugInstance)
281   Вызывает RootDebugInstances.Add(NewHostDebugInstance)
```

<a id="sym-341260"></a>

## UE::UAF::Editor::SVariableWatch::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 307 · function

```
void UE::UAF::Editor::SVariableWatch::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

AST · строки 307–312

```
309 Записывает в SelectedDebugInstanceId значение 0
311 Вызывает RegenerateDebugInstances(true)
```

<a id="sym-341261"></a>

## UE::UAF::Editor::SVariableWatch::HandleWorkspaceDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 314 · function

```
void UE::UAF::Editor::SVariableWatch::HandleWorkspaceDebugObjectChanged(TWeakObjectPtr<UObject> InObject)
```

Передаёт управление RegenerateDebugInstances с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает RegenerateDebugInstances(true)
```

<a id="sym-341262"></a>

## UE::UAF::Editor::SVariableWatch::HandleRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 319 · function

```
void UE::UAF::Editor::SVariableWatch::HandleRewindDebuggerUpdate(float DeltaTime,IRewindDebugger * InRewindDebugger)
```

AST · строки 319–324

```
321 Записывает в RewindDebugger значение InRewindDebugger
323 Вызывает RegenerateDebugInstances(false)
```

<a id="sym-341263"></a>

## UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 326 · function

```
void UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged()
```

AST · строки 326–419

```
328 Ветка препроцессора — #if UAF_TRACE_ENABLED
329   Вызывает VariablesBoxSource.Empty()
331   Объявляет — const double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
333   Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
334   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
335   Объявляет — const FUAFProvider* UAFProvider = AnalysisSession->ReadProvider<FUAFProvider>("UAFProvider");
336   Если (!GameplayProvider || !UAFProvider)
338     Завершает вызов без значения
341   Объявляет — TraceServices::FFrame Frame;
343   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
344   Если (!TraceServices::ReadFrameProvider(*AnalysisSession).GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentTraceTime, Frame))
346     Завершает вызов без значения
351   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
352   Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFProvider);
353   Объявляет — const FDataInterfaceData* DataInterfaceData = UAFProvider->GetDataInterfaceData(SelectedDebugInstanceId);
354   Если (!DataInterfaceData)
356     Завершает вызов без значения
358   Вызывает DataInterfaceData->VariablesTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [UAFProvider, GameplayProvider, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FPropertyVariableData& VariableListData) { // Most of this reading code is ripped from FAnimNextModuleTrack if (VariableListData.ValueType == EPropertyVariableDataType::PropertyBag) { // First look up property description const FPropertyDescriptionData* DescriptionData = UAFProvider->GetPropertyDescriptionData(VariableListData.DescriptionHash); if (DescriptionData == nullptr) { // Can't do anything without a description return TraceServices::EEventEnumerate::Continue; } // Load the property descriptions TArray<FPropertyBagPropertyDesc> PropertyDescriptions; FMemoryReader DescriptionReader(DescriptionData->PropertyBagData); FObjectAsTraceIdProxyArchiveReader DescriptionReaderProxy(DescriptionReader, GameplayProvider); DescriptionReaderProxy.UsingCustomVersion(UE::UAF::FUAFTrace::CustomVersionGUID); DescriptionReaderProxy << PropertyDescriptions; //Properties->Properties.SetNum(Properties->Properties.Num() + 1); Properties.AddProperties(PropertyDescriptions); // Load the property values FMemoryReader Reader(VariableListData.ValueData); FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider); UPropertyBag* PropertyBagStruct = const_cast<UPropertyBag*>(Properties.GetPropertyBagStruct()); if (PropertyBagStruct != nullptr) { PropertyBagStruct->SerializeItem(ReaderProxy, Properties.GetMutableValue().GetMemory(), nullptr); } } else { FMemoryReader Reader(VariableListData.ValueData); FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider); FInstancedStruct::StaticStruct()->SerializeItem(ReaderProxy, &NativeProperties, nullptr); } return TraceServices::EEventEnumerate::Continue; })
404   Объявляет — const UPropertyBag* BagStruct = Properties.GetPropertyBagStruct();
405   Если (!BagStruct)
407     Завершает вызов без значения
411   Перебор — for (const FPropertyBagPropertyDesc& PropDesc : BagStruct->GetPropertyDescs())
413     Объявляет — const FName PropName = PropDesc.Name;
414     Вызывает VariablesBoxSource.Add(MakeShared<FName>(PropName))
417   Вызывает VariablesBox->RequestListRefresh()
```

<a id="sym-341264"></a>

## UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged::__anon9d02eac70202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 359 · function

```
UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged::__anon9d02eac70202(double InStartTime, double InEndTime, uint32 InDepth, const FPropertyVariableData& VariableListData)
```

Лямбда AST · строки 359–400

```
358 Захват лямбды — [UAFProvider, GameplayProvider, AnalysisSession, this]
361 Если (VariableListData.ValueType == EPropertyVariableDataType::PropertyBag)
364   Объявляет — const FPropertyDescriptionData* DescriptionData = UAFProvider->GetPropertyDescriptionData(VariableListData.DescriptionHash);
365   Если (DescriptionData == nullptr)
368     Возвращает TraceServices::EEventEnumerate::Continue
372   Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescriptions;
373   Объявляет — FMemoryReader DescriptionReader(DescriptionData->PropertyBagData);
374   Объявляет — FObjectAsTraceIdProxyArchiveReader DescriptionReaderProxy(DescriptionReader, GameplayProvider);
375   Вызывает DescriptionReaderProxy.UsingCustomVersion(UE::UAF::FUAFTrace::CustomVersionGUID)
376   Операция — DescriptionReaderProxy << PropertyDescriptions
379   Вызывает Properties.AddProperties(PropertyDescriptions)
382   Объявляет — FMemoryReader Reader(VariableListData.ValueData);
383   Объявляет — FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider);
385   Объявляет — UPropertyBag* PropertyBagStruct = const_cast<UPropertyBag*>(Properties.GetPropertyBagStruct());
386   Если (PropertyBagStruct != nullptr)
388     Вызывает PropertyBagStruct->SerializeItem(ReaderProxy, Properties.GetMutableValue().GetMemory(), nullptr)
391 Иначе
393   Объявляет — FMemoryReader Reader(VariableListData.ValueData);
394   Объявляет — FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider);
396   Вызывает FInstancedStruct::StaticStruct()->SerializeItem(ReaderProxy, &NativeProperties, nullptr)
399 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-341265"></a>

## UE::UAF::Editor::SVariableWatch::HandleWorkspaceEditorModeChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 421 · function

```
void UE::UAF::Editor::SVariableWatch::HandleWorkspaceEditorModeChanged(const FEditorModeID & EditorModeId,bool bIsEnteringMode)
```

AST · строки 421–438

```
423 Если (EditorModeId == UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)
425   Если (bIsEnteringMode)
427     Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor.Pin()->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
428     Если (ensure(EditorMode))
430       Вызывает EditorMode->GetRewindDebuggerExtension()->RegisterOnRewindDebuggerUpdate( IUAFWorkspaceRewindDebugger::FOnRewindDebuggerUpdate::FDelegate::CreateSP(this, &SVariableWatch::HandleRewindDebuggerUpdate))
433       Вызывает EditorMode->GetDebugObjectSelector()->RegisterOnDebugObjectChanged( IDebugObjectSelector::FOnDebugObjectChanged::FDelegate::CreateSP(this, &SVariableWatch::HandleWorkspaceDebugObjectChanged))
```

<a id="sym-341266"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 440 · function

```
void UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGetChildren(FDebugInstanceTreeItemPtr InItem,TArray<FDebugInstanceTreeItemPtr> & OutChildren)
```

AST · строки 440–449

```
442 Перебор — for (const auto& [InstanceId, DebugInstance] : DebugInstances)
444   Если (DebugInstance->HostInstanceId == InItem->InstanceId)
446     Вызывает OutChildren.Add(DebugInstance)
```

<a id="sym-341267"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 451 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGenerateRow(FDebugInstanceTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 451–455

```
453 Объявляет — const bool bHighlight = FSoftObjectPath(InItem->Asset) == WorkspaceEditor.Pin()->GetFocusedWorkspaceDocument().Export.GetFirstAssetPath();
454 Возвращает SNew(SDebugInstanceTreeRow, InItem, OwnerTable, bHighlight)
```

<a id="sym-341268"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 457 · function

```
void UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnSelectionChanged(FDebugInstanceTreeItemPtr NewSelection,ESelectInfo::Type)
```

AST · строки 457–464

```
459 Если (NewSelection.IsValid() && NewSelection->InstanceId != SelectedDebugInstanceId)
461   Записывает в SelectedDebugInstanceId значение NewSelection->InstanceId
463 Вызывает OnDebugInstanceChanged()
```

<a id="sym-341269"></a>

## UE::UAF::Editor::SVariableWatch::VariablesListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.cpp, строка 466 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SVariableWatch::VariablesListView_OnGenerateRow(const FVariablesBoxItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 466–469

```
468 Возвращает SNew(SVariableWatchRow, InItem, OwnerTable, SharedThis(this))
```

<a id="sym-341270"></a>

## UE::UAF::Editor::SVariableWatch::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 29 · function

```
UE::UAF::Editor::SVariableWatch::SLATE_BEGIN_ARGS(SVariableWatch)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-341271"></a>

## UE::UAF::Editor::SVariableWatch::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 31 · prototype

```
UE::UAF::Editor::SVariableWatch::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-341272"></a>

## UE::UAF::Editor::SVariableWatch::HandleWorkspaceEditorModeChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 47 · prototype

```
void UE::UAF::Editor::SVariableWatch::HandleWorkspaceEditorModeChanged(const FEditorModeID & EditorModeId,bool bIsEnteringMode)
```

[Разбор связанной реализации](symbols-0342.md#sym-341265)

<a id="sym-341273"></a>

## UE::UAF::Editor::SVariableWatch::HandleRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 49 · prototype

```
void UE::UAF::Editor::SVariableWatch::HandleRewindDebuggerUpdate(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0342.md#sym-341262)

<a id="sym-341274"></a>

## UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 51 · prototype

```
void UE::UAF::Editor::SVariableWatch::RegenerateDebugInstances(const bool bForceRegenerate)
```

[Разбор связанной реализации](symbols-0342.md#sym-341258)

<a id="sym-341275"></a>

## UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 52 · prototype

```
void UE::UAF::Editor::SVariableWatch::OnDebugInstanceChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341263)

<a id="sym-341276"></a>

## UE::UAF::Editor::SVariableWatch::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 54 · prototype

```
void UE::UAF::Editor::SVariableWatch::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

[Разбор связанной реализации](symbols-0342.md#sym-341260)

<a id="sym-341277"></a>

## UE::UAF::Editor::SVariableWatch::HandleWorkspaceDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 55 · prototype

```
void UE::UAF::Editor::SVariableWatch::HandleWorkspaceDebugObjectChanged(TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0342.md#sym-341261)

<a id="sym-341278"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 57 · prototype

```
void UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGetChildren(FDebugInstanceTreeItemPtr InItem,TArray<FDebugInstanceTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0342.md#sym-341266)

<a id="sym-341279"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 58 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnGenerateRow(FDebugInstanceTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0342.md#sym-341267)

<a id="sym-341280"></a>

## UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 59 · prototype

```
void UE::UAF::Editor::SVariableWatch::InstanceTreeView_OnSelectionChanged(FDebugInstanceTreeItemPtr NewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0342.md#sym-341268)

<a id="sym-341281"></a>

## UE::UAF::Editor::SVariableWatch::VariablesListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/SVariableWatch.h, строка 61 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SVariableWatch::VariablesListView_OnGenerateRow(const FVariablesBoxItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0342.md#sym-341269)

<a id="sym-341282"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::FVariableWatchTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.cpp, строка 10 · function

```
UE::UAF::Editor::FVariableWatchTabSummoner::FVariableWatchTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 10–20

```
11 Инициализирует — : FWorkflowTabFactory(TEXT("VariableWatch"), StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
13 Записывает в TabLabel значение LOCTEXT("TabLabel", "Variable Watch")
14 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
15 Записывает в ViewMenuDescription значение LOCTEXT("TabMenuDescription", "Variable Watch")
16 Записывает в ViewMenuTooltip значение LOCTEXT("TabMenuTooltip", "Track the values of variables.")
17 Записывает в bIsSingleton значение true
19 Записывает в Widget значение SNew(SVariableWatch, InHostingApp)
```

<a id="sym-341283"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FVariableWatchTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат Widget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Widget.ToSharedRef()
```

<a id="sym-341284"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.cpp, строка 27 · function

```
FText UE::UAF::Editor::FVariableWatchTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–30

```
29 Возвращает ViewMenuTooltip
```

<a id="sym-341285"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::FVariableWatchTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.h, строка 16 · prototype

```
UE::UAF::Editor::FVariableWatchTabSummoner::FVariableWatchTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0342.md#sym-341282)

<a id="sym-341286"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FVariableWatchTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341283)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-341287"></a>

## UE::UAF::Editor::FVariableWatchTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Debug/VariableWatchTabSummoner.h, строка 21 · prototype

```
FText UE::UAF::Editor::FVariableWatchTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341284)

<a id="sym-341288"></a>

## UE::UAF::Editor::FSystemViewportController::OnEnter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/SystemViewportController.cpp, строка 15 · function

```
void UE::UAF::Editor::FSystemViewportController::OnEnter(const FViewportContext & InViewportContext)
```

AST · строки 15–64

```
17 Объявляет — UUAFSystem* System = Cast<UUAFSystem>(InViewportContext.OutlinerObject);
18 Объявляет — UUAFViewportSceneDescription* UAFViewportSceneDescription = CastChecked<UUAFViewportSceneDescription>(InViewportContext.SceneDescription);
20 Объявляет — const TObjectPtr<UWorld> PreviewWorld = InViewportContext.PreviewScene->GetWorld();
22 Объявляет — const auto AddActor = [&](USkeletalMesh* InSkeletalMesh) { AActor* PreviewActor = PreviewWorld->SpawnActor<AActor>(FVector::ZeroVector, FRotator::ZeroRotator); check(PreviewActor); USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor); InViewportContext.PreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity); PreviewActor->SetRootComponent(SkeletalMeshComponent); SkeletalMeshComponent->SetEnableAnimation(false); SkeletalMeshComponent->SetSkeletalMesh(InSkeletalMesh); UUAFComponent* UAFComponent = NewObject<UUAFComponent>(PreviewActor); PreviewActor->AddInstanceComponent(UAFComponent); UAFComponent->SetAssetFromObject(System); UAFComponent->RegisterComponent(); UAFComponent->InitializeComponent(); PreviewActors.Add(PreviewActor); };
43 Если (UAFViewportSceneDescription->SkeletalMesh)
45   Вызывает AddActor(UAFViewportSceneDescription->SkeletalMesh)
48 Если (UAFViewportSceneDescription->AdditionalMeshes)
50   Цикл — for (int32 MeshIndex = 0; MeshIndex < UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes.Num(); ++MeshIndex)
52     Объявляет — const TSoftObjectPtr<USkeletalMesh> SkelMeshSoftPtr = UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes[MeshIndex].SkeletalMesh;
54     Если (!SkelMeshSoftPtr.IsNull())
56       Объявляет — USkeletalMesh* SkeletalMesh = SkelMeshSoftPtr.LoadSynchronous();
57       Если (SkeletalMesh)
59         Вызывает AddActor(SkeletalMesh)
```

<a id="sym-341289"></a>

## UE::UAF::Editor::FSystemViewportController::OnEnter::__anonb02566990102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/SystemViewportController.cpp, строка 23 · function

```
UE::UAF::Editor::FSystemViewportController::OnEnter::__anonb02566990102(USkeletalMesh* InSkeletalMesh)
```

Лямбда AST · строки 23–41

```
22 Захват лямбды — [&]
24 Объявляет — AActor* PreviewActor = PreviewWorld->SpawnActor<AActor>(FVector::ZeroVector, FRotator::ZeroRotator);
25 Вызывает check(PreviewActor)
27 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor);
28 Вызывает InViewportContext.PreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity)
29 Вызывает PreviewActor->SetRootComponent(SkeletalMeshComponent)
30 Вызывает SkeletalMeshComponent->SetEnableAnimation(false)
32 Вызывает SkeletalMeshComponent->SetSkeletalMesh(InSkeletalMesh)
34 Объявляет — UUAFComponent* UAFComponent = NewObject<UUAFComponent>(PreviewActor);
35 Вызывает PreviewActor->AddInstanceComponent(UAFComponent)
36 Вызывает UAFComponent->SetAssetFromObject(System)
37 Вызывает UAFComponent->RegisterComponent()
38 Вызывает UAFComponent->InitializeComponent()
40 Вызывает PreviewActors.Add(PreviewActor)
```

<a id="sym-341290"></a>

## UE::UAF::Editor::FSystemViewportController::OnExit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/SystemViewportController.cpp, строка 66 · function

```
void UE::UAF::Editor::FSystemViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

AST · строки 66–84

```
68 Перебор — for (AActor* PreviewActor : PreviewActors)
70   Если (PreviewActor)
72     Если (PreviewScene && PreviewActor->GetRootComponent())
74       Вызывает PreviewScene->RemoveComponent(PreviewActor->GetRootComponent())
77     Вызывает PreviewActor->Destroy()
78     Записывает в PreviewActor значение nullptr
83 Вызывает PreviewActors.Empty()
```

<a id="sym-341291"></a>

## UE::UAF::Editor::FSystemViewportController::OnEnter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/SystemViewportController.h, строка 11 · prototype

```
void UE::UAF::Editor::FSystemViewportController::OnEnter(const FViewportContext & InViewportContext)
```

[Разбор связанной реализации](symbols-0342.md#sym-341288)

<a id="sym-341292"></a>

## UE::UAF::Editor::FSystemViewportController::OnExit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/SystemViewportController.h, строка 12 · prototype

```
void UE::UAF::Editor::FSystemViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

[Разбор связанной реализации](symbols-0342.md#sym-341290)

<a id="sym-341293"></a>

## UUAFViewportSceneDescription::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Viewport/ViewportSceneDescription.cpp, строка 10 · function

```
void UUAFViewportSceneDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10–19

```
12 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
14 Объявляет — const FName PropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
15 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UUAFViewportSceneDescription, SkeletalMesh) || PropertyName == GET_MEMBER_NAME_CHECKED(UUAFViewportSceneDescription, AdditionalMeshes))
17   Вызывает BroadcastOnConfigChanged()
```

<a id="sym-341294"></a>

## UE::UAF::Editor::FAssetWizard::CreateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 38 · function

```
void UE::UAF::Editor::FAssetWizard::CreateAssets(const TObjectPtr<const UUAFTemplateDataAsset> Template,const TObjectPtr<const UUAFTemplateConfig> TemplateConfig)
```

AST · строки 38–223

```
40 Объявляет — FScopedSlowTask SlowTask(4.0f, LOCTEXT("SlowTask", "Creating Assets from Template"));
41 Вызывает SlowTask.MakeDialog(false)
43 Объявляет — TMap<UObject*, UObject*> TemplateToUserAssetMap;
47 Вызывает SlowTask.EnterProgressFrame(1.0f, LOCTEXT("CreateAssets", "Duplicating template assets"))
49 Объявляет — bool bFailedToInstantiateTemplateAssets = false;
51 Цикл — for (int32 TemplateAssetIndex = 0; TemplateAssetIndex < Template->Assets.Num(); ++TemplateAssetIndex)
53   Объявляет — TObjectPtr<UObject> TemplateAsset = Template->Assets[TemplateAssetIndex];
55   Объявляет — const FString UserAssetName = TemplateConfig->AssetNaming[TemplateAssetIndex];
57   Если (TObjectPtr<UObject> UserAsset = IAssetTools::Get().DuplicateAsset(UserAssetName, TemplateConfig->OutputPath.Path, TemplateAsset))
59     Вызывает TemplateToUserAssetMap.Add(TemplateAsset, UserAsset)
61   Иначе
63     Вызывает UE_LOGF(LogAnimation, Warning, "Asset Wizard: Failed to duplicate asset: %ls", *TemplateAsset->GetFullName())
64     Записывает в bFailedToInstantiateTemplateAssets значение true
65     Выходит из ближайшего цикла или switch — break;
69 Если (bFailedToInstantiateTemplateAssets)
71   Перебор — for (TPair<UObject*, UObject*> AssetPair : TemplateToUserAssetMap)
73     Объявляет — UObject* UserAsset = AssetPair.Value;
74     Вызывает ObjectTools::DeleteSingleObject(UserAsset)
76   Завершает вызов без значения
82 Вызывает SlowTask.EnterProgressFrame(1.0f, LOCTEXT("FixingReferences", "Fixing asset references"))
84 Перебор — for (TPair<UObject*, UObject*> AssetPair : TemplateToUserAssetMap)
86   Объявляет — UObject* UserAsset = AssetPair.Value;
88   Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceAr(UserAsset, TemplateToUserAssetMap);
89   Вызывает UserAsset->Serialize(ReplaceAr)
91   Вызывает UserAsset->MarkPackageDirty()
93   Объявляет — FString PackageFileName = FPackageName::LongPackageNameToFilename( UserAsset->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension() );
98   Объявляет — FSavePackageArgs Args;
99   Записывает в Args.TopLevelFlags значение RF_Public | RF_Standalone
100   Записывает в Args.Error значение GError
102   Вызывает UPackage::SavePackage(UserAsset->GetPackage(), UserAsset, *PackageFileName, Args)
108 Вызывает SlowTask.EnterProgressFrame(1.0f, LOCTEXT("ConstructingBlueprint", "Constructing blueprint"))
110 Если (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint || TemplateConfig->BlueprintMode == ETemplateBlueprintMode::ModifyExistingBlueprint)
112   Объявляет — UBlueprint* Blueprint = nullptr;
114   Если (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint)
116     Объявляет — TObjectPtr<UBlueprintFactory> BlueprintFactory = NewObject<UBlueprintFactory>();
118     Записывает в BlueprintFactory->ParentClass значение TemplateConfig->BlueprintClass.Get() ? TemplateConfig->BlueprintClass.Get() : AActor::StaticClass()
122     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
123     Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
125     Объявляет — TObjectPtr<UObject> NewAsset = AssetTools.CreateAsset(TemplateConfig->BlueprintAssetName, TemplateConfig->OutputPath.Path, UBlueprint::StaticClass(), BlueprintFactory);
126     Записывает в Blueprint значение Cast<UBlueprint>(NewAsset)
128     Если (!Blueprint)
130       Вызывает UE_LOGF(LogAnimation, Error, "Asset Wizard: Failed to create blueprint")
133   Иначе
135     Записывает в Blueprint значение TemplateConfig->BlueprintToModify.LoadSynchronous()
137     Если (!Blueprint)
139       Вызывает UE_LOGF(LogAnimation, Error, "Asset Wizard: Failed to load blueprint to modify")
143   Если (Blueprint)
145     Объявляет — AActor* Actor = CastChecked<AActor>(Blueprint->GeneratedClass->GetDefaultObject());
147     Объявляет — USkeletalMeshComponent* SkelMeshComp = Actor->GetComponentByClass<USkeletalMeshComponent>();
148     Объявляет — UUAFComponent* UAFComp = Actor->GetComponentByClass<UUAFComponent>();
152     Объявляет — USimpleConstructionScript* ConstructionScript = Blueprint->SimpleConstructionScript;
153     Объявляет — USCS_Node* DefaultRootNode = ConstructionScript->GetDefaultSceneRootNode();
155     Если (!SkelMeshComp)
157       Объявляет — USCS_Node* SkelMeshCompNode = ConstructionScript->CreateNode(USkeletalMeshComponent::StaticClass(), "Mesh");
158       Если (DefaultRootNode)
160         Вызывает DefaultRootNode->AddChildNode(SkelMeshCompNode)
162       Иначе
164         Вызывает ConstructionScript->AddNode(SkelMeshCompNode)
167       Записывает в SkelMeshComp значение CastChecked<USkeletalMeshComponent>(SkelMeshCompNode->ComponentTemplate)
170     Если (!UAFComp)
172       Объявляет — USCS_Node* UAFCompNode = ConstructionScript->CreateNode(UUAFComponent::StaticClass(), "AnimationFramework");
173       Вызывает ConstructionScript->AddNode(UAFCompNode)
175       Записывает в UAFComp значение CastChecked<UUAFComponent>(UAFCompNode->ComponentTemplate)
181     Вызывает check(SkelMeshComp && UAFComp)
183     Вызывает SkelMeshComp->SetSkeletalMesh(TemplateConfig->SkeletalMesh.LoadSynchronous())
184     Вызывает SkelMeshComp->SetEnableAnimation(false)
186     Объявляет — FTransform RelativeTransform;
187     Вызывает RelativeTransform.SetTranslation(FVector(0, 0, -90.0))
188     Вызывает RelativeTransform.SetRotation(FQuat::MakeFromEuler(FVector(0, 0, -90.0)))
189     Вызывает SkelMeshComp->SetRelativeTransform(RelativeTransform)
191     Если (Template->SystemToAssignToComponent)
193       Объявляет — UObject** UserAssetToAssignPtr = TemplateToUserAssetMap.Find(Template->SystemToAssignToComponent);
194       Если (ensureAlwaysMsgf(UserAssetToAssignPtr, TEXT("Asset Wizard: Could not find user system asset counterpart for '%s' to assign to the UAF component. Is the template itself misconfigured?"), *Template->AssetToOpen->GetFullName()))
196         Вызывает UAFComp->SetAssetFromObject(*UserAssetToAssignPtr)
201     Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
208 Вызывает SlowTask.EnterProgressFrame(1.0f, LOCTEXT("Finalizing", "Finalizing"))
210 Если (Template->AssetToOpen)
212   Объявляет — UObject** UserAssetToOpenPtr = TemplateToUserAssetMap.Find(Template->AssetToOpen);
213   Если (ensureAlwaysMsgf(UserAssetToOpenPtr, TEXT("Asset Wizard: Could not open user asset counterpart for '%s' to open. Is the template itself misconfigured?"), *Template->AssetToOpen->GetFullName()))
215     Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
216     Объявляет — Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(*UserAssetToOpenPtr, Workspace::EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass());
218     Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
219     Вызывает EditorMode->HandleCompile()
```

<a id="sym-341295"></a>

## UE::UAF::Editor::FAssetWizard::ShowTemplatePicker

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 225 · function

```
void UE::UAF::Editor::FAssetWizard::ShowTemplatePicker()
```

AST · строки 225–270

```
227 Объявляет — static TWeakPtr<SWindow> AssetWizardWindowWeak;
229 Объявляет — TSharedPtr<SWindow> AssetWizardWindow = AssetWizardWindowWeak.Pin();
230 Если (AssetWizardWindow.IsValid())
232   Вызывает AssetWizardWindow->BringToFront(true)
233   Завершает вызов без значения
236 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
238 Объявляет — TArray<FString> SelectedPaths;
239 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowserModule.Get().GetCurrentPath();
241 Записывает в GetMutableDefault<UUAFTemplateConfig>()->OutputPath.Path значение CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game")
243 Объявляет — TSharedRef<SWindow> TemplateWindow = SNew(SWindow) .Title(LOCTEXT("AssetWizard", "UAF Asset Wizard")) .ClientSize(FVector2D(1200, 800)) .SupportsMinimize(false) .SupportsMaximize(false);
249 Записывает в AssetWizardWindowWeak значение TemplateWindow
251 Вызывает TemplateWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([](const TSharedRef<SWindow>&) { AssetWizardWindowWeak.Reset(); }))
256 Вызывает TemplateWindow->SetContent( SNew(STemplatePicker) .OnTemplateSelected_Lambda([TemplateWindow](const TObjectPtr<const UUAFTemplateDataAsset> InTemplate, const TObjectPtr<const UUAFTemplateConfig> InTemplateConfig) mutable { FAssetWizard::CreateAssets(InTemplate, InTemplateConfig); FSlateApplication::Get().RequestDestroyWindow(TemplateWindow); }) .OnCancel_Lambda([TemplateWindow]() { FSlateApplication::Get().RequestDestroyWindow(TemplateWindow); }) )
269 Вызывает FSlateApplication::Get().AddWindow(TemplateWindow)
```

<a id="sym-341296"></a>

## UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 252 · function

```
UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20102(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Вызывает AssetWizardWindowWeak.Reset()
```

<a id="sym-341297"></a>

## UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 259 · function

```
UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20202(const TObjectPtr<const UUAFTemplateDataAsset> InTemplate, const TObjectPtr<const UUAFTemplateConfig> InTemplateConfig)
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [TemplateWindow]
260 Вызывает FAssetWizard::CreateAssets(InTemplate, InTemplateConfig)
261 Вызывает FSlateApplication::Get().RequestDestroyWindow(TemplateWindow)
```

<a id="sym-341298"></a>

## UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 264 · function

```
UE::UAF::Editor::FAssetWizard::ShowTemplatePicker::__anon25f3dcd20302()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [TemplateWindow]
265 Вызывает FSlateApplication::Get().RequestDestroyWindow(TemplateWindow)
```

<a id="sym-341299"></a>

## UE::UAF::Editor::FAssetWizard::Launch

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.cpp, строка 272 · function

```
void UE::UAF::Editor::FAssetWizard::Launch()
```

Передаёт управление ShowTemplatePicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает ShowTemplatePicker()
```

<a id="sym-341300"></a>

## UE::UAF::Editor::FAssetWizard::Launch

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.h, строка 16 · prototype

```
void UE::UAF::Editor::FAssetWizard::Launch()
```

[Разбор связанной реализации](symbols-0342.md#sym-341299)

<a id="sym-341301"></a>

## UE::UAF::Editor::FAssetWizard::ShowTemplatePicker

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.h, строка 19 · prototype

```
void UE::UAF::Editor::FAssetWizard::ShowTemplatePicker()
```

[Разбор связанной реализации](symbols-0342.md#sym-341295)

<a id="sym-341302"></a>

## UE::UAF::Editor::FAssetWizard::CreateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/AssetWizard.h, строка 21 · prototype

```
void UE::UAF::Editor::FAssetWizard::CreateAssets(const TObjectPtr<const UUAFTemplateDataAsset> Template,const TObjectPtr<const UUAFTemplateConfig> TemplateConfig)
```

[Разбор связанной реализации](symbols-0342.md#sym-341294)

<a id="sym-341303"></a>

## UE::UAF::Editor::STemplatePicker::AddReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 34 · function

```
void UE::UAF::Editor::STemplatePicker::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 34–42

```
36 Вызывает Collector.AddReferencedObject(TemplateConfig)
38 Перебор — for (FTemplateItemPtr TemplatePtr : Templates)
40   Вызывает Collector.AddReferencedObject(TemplatePtr->Template)
```

<a id="sym-341304"></a>

## UE::UAF::Editor::STemplatePicker::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 44 · function

```
void UE::UAF::Editor::STemplatePicker::Construct(const FArguments & InArgs)
```

AST · строки 44–532

```
46 Записывает в OnTemplateSelected значение InArgs._OnTemplateSelected
48 Объявляет — TSharedRef<SWidget> TemplatesView = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(TemplatesTileView, STileView<FTemplateItemPtr>) .ListItemsSource(&Templates) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(true) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile_Lambda([](FTemplateItemPtr InItem, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SModuleTemplate, OwnerTable) .Item(InItem); }) .ItemWidth(111) .ItemHeight(162) .OnSelectionChanged_Lambda([this](FTemplateItemPtr InItem, ESelectInfo::Type SelectInfo) { SelectedTemplate = InItem; HandleSelectedTemplateChanged(); }) ];
70 Записывает в TemplateConfig значение GetMutableDefault<UUAFTemplateConfig>()
71 Вызывает TemplateConfig->Reset()
72 Вызывает TemplateConfig->OnOutputPathChanged.AddSP(this, &STemplatePicker::HandleOutputPathChanged)
73 Вызывает TemplateConfig->OnBlueprintToModifyChanged.AddSP(this, &STemplatePicker::HandleBlueprintToModifyChanged)
75 Объявляет — FDetailsViewArgs DetailsViewArgs;
76 Записывает в DetailsViewArgs.bAllowSearch значение false
77 Записывает в DetailsViewArgs.bLockable значение false
78 Записывает в DetailsViewArgs.bShowOptions значение false
79 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
80 Записывает в DetailsViewArgs.bHideSelectionTip значение true
82 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
83 Объявляет — TSharedRef<IDetailsView> DetailsObjView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
84 Вызывает DetailsObjView->SetObject(TemplateConfig)
86 Объявляет — TSharedRef<SWidget> DetailsView = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // Panel selector + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSegmentedControl<EPanel>) .IsEnabled_Lambda([this]() { return SelectedTemplate.IsValid(); }) .UniformPadding(FMargin(8.0f, 0.0f)) .OnValueChanged_Lambda([this](const EPanel InPanel) { ShowPanel = InPanel; }) .Value_Lambda([this]() { return ShowPanel; }) + SSegmentedControl<EPanel>::Slot(EPanel::Overview) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("GraphEditor.Animation_16x")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("Overview", "Overview")) ] ] + SSegmentedControl<EPanel>::Slot(EPanel::Details) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelEditor.Tabs.Details")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("Details", "Details")) ] ] ] ] // Panel + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return static_cast<int32>(ShowPanel); }) + SWidgetSwitcher::Slot() // EPanel::Overview .Padding(8.0f) [ SNew(SVerticalBox) // Preview image + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFill) [ SNew(SImage) .DesiredSizeOverride(FVector2D(600,300)) .Image_Lambda([this]() -> const FSlateBrush* { if (SelectedTemplate && SelectedTemplate->Template->DetailsImage.IsSet()) { return &SelectedTemplate->Template->DetailsImage; } return FAppStyle::GetNoBrush(); }) ] ] // Template Name + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 16.0f, 0.0f, 2.0f)) [ SNew(STextBlock) .AutoWrapText(true) .TextStyle(FAppStyle::Get(), "LargeText") .Text_Lambda([this]() { return SelectedTemplate.IsValid() ? SelectedTemplate->Template->Title : FText(); }) ] // Template Description + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .AutoWrapText(true) .Text_Lambda([this]() { return SelectedTemplate.IsValid() ? SelectedTemplate->Template->Description : FText(); }) ] // Documentation URL + SVerticalBox::Slot() .Padding(0.0f, 24.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Cursor(EMouseCursor::Hand) .Visibility_Lambda([this]() { return SelectedTemplate.IsValid() && !SelectedTemplate->Template->DocumentationUrl.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .OnClicked_Lambda([this]() { if (SelectedTemplate.IsValid() && !SelectedTemplate->Template->DocumentationUrl.IsEmpty()) { UE::Core::FURLRequestFilter::FRequestMap AllowedDomains; AllowedDomains.Add(TEXT("https"), TArray<FString>{ "dev.epicgames.com" }); UE::Core::FURLRequestFilter Filter(AllowedDomains); FPlatformProcess::LaunchURLFiltered(*SelectedTemplate->Template->DocumentationUrl, nullptr, nullptr, Filter); } return FReply::Handled(); }) .ContentPadding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Documentation", "Documentation")) .ColorAndOpacity(FLinearColor(0.2f, 0.4f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) [ SNew(SImage) .Image(FUAFStyle::Get().GetBrush("AssetWizard.OpenExternal")) .ColorAndOpacity(FLinearColor(0.2f, 0.4f, 1.0f)) ] ] ] ] // Tags + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TagsHBox, SHorizontalBox) ] ] + SWidgetSwitcher::Slot() // EPanel::Details [ SNew(SVerticalBox) .Visibility_Lambda([this]() { return SelectedTemplate.IsValid() ? EVisibility::Visible : EVisibility::Hidden; }) + SVerticalBox::Slot() .AutoHeight() [ DetailsObjView ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("IncludedAssets", "Included Assets")) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::GetBrush("Brushes.Recessed")) .HeaderPadding(4.0f) .Padding(2.0f) .AllowAnimatedTransition(false) .InitiallyCollapsed(false) .BodyContent() [ SAssignNew(IncludedAssetsListView, SListView<TSharedPtr<FAssetMetadata>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&IncludedAssets) .OnGenerateRow_Lambda([this](TSharedPtr<FAssetMetadata> InAsset, const TSharedRef<STableViewBase>& InTableView) { TSharedPtr<FAssetThumbnailPool> Pool = UThumbnailManager::Get().GetSharedThumbnailPool(); TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(InAsset->AssetData.GetAsset(), 32, 32, Pool)); FAssetThumbnailConfig AssetThumbnailConfig; AssetThumbnailConfig.ShowAssetBorder = true; return SNew(STableRow<TSharedPtr<FAssetMetadata>>, InTableView) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(InAsset->AssetData.AssetName)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get(), "SmallText.Subdued") .Text(InAsset->AssetData.GetClass()->GetDisplayNameText()) ] ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text_Lambda([InAsset] { return FText::FromString(InAsset->AssetRename); }) .OnTextCommitted_Lambda([InAsset](const FText& InText, ETextCommit::Type) { InAsset->AssetRename = InText.ToString(); }) .OnVerifyTextChanged_Lambda([this, InAsset](const FText& InNewText, FText& OutErrorMessage) { UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>(); const FString AssetPath = FPaths::Combine(TemplateConfig->OutputPath.Path, InNewText.ToString()); if (EditorAssetSubsystem->DoesAssetExist(AssetPath)) { OutErrorMessage = LOCTEXT("AssetAlreadyExists", "Name clashes with an existing asset"); return false; } for (TSharedPtr<FAssetMetadata> OtherAsset : IncludedAssets) { if (InAsset != OtherAsset && OtherAsset->AssetRename.Equals(InNewText.ToString())) { OutErrorMessage = LOCTEXT("AssetNameClash", "Name clashes with another template asset"); return false; } } if (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint && TemplateConfig->BlueprintAssetName.Equals(InNewText.ToString())) { OutErrorMessage = LOCTEXT("AssetNameClashWithBlueprint", "Name clashes with blueprint asset name"); return false; } return true; }) ] ]; }) ] ] ] ] ];
399 Объявляет — TSharedRef<SWidget> HeaderWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(16.0f) [ SNew(STextBlock) .Text(LOCTEXT("Header","Create a bundle preconfigured UAF assets by selecting a template to generate from.")) ];
407 Объявляет — TSharedRef<SWidget> FooterWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Visibility_Lambda([this]() { return ErrorText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .ColorAndOpacity(FStyleColors::Error) .Image(FAppStyle::GetBrush("Icons.Error")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 8.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Error) .Text_Lambda([this]() { return ErrorText; }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(16.0f, 16.0f, 8.0f, 16.0f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateAssets", "Create Assets")) .IsEnabled(this, &STemplatePicker::CanCreateAssets) .OnClicked_Lambda([this]() { HandleUseTemplate(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(8.0f, 16.0f, 16.0f, 16.0f)) [ SNew(SButton) .Text(LOCTEXT("Cancel","Cancel")) .OnClicked_Lambda([InArgs]() { InArgs._OnCancel.ExecuteIfBound(); return FReply::Handled(); }) ] ] ];
478 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(8.0f, 8.0f, 8.0f, 0.0f) .AutoHeight() [ HeaderWidget ] + SVerticalBox::Slot() .Padding(4.0f) .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) .FillWidth(1.0f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.5) [ TemplatesView ] + SSplitter::Slot() .Value(0.5) [ DetailsView ] ] ] + SVerticalBox::Slot() .Padding(8.0f, 0.0f, 8.0f, 8.0f) .AutoHeight() [ FooterWidget ] ]
518 Вызывает RefreshModuleTemplates()
520 Объявляет — FTemplateItemPtr* DefaultSelectedTemplate = Templates.FindByPredicate([](const FTemplateItemPtr TemplateItem) { return TemplateItem->Template->GetPathName() == TEXT("/UAF/Templates/BasicCharacter/DA_DefaultCharacter.DA_DefaultCharacter"); });
525 Если (DefaultSelectedTemplate)
527   Записывает в SelectedTemplate значение *DefaultSelectedTemplate
528   Вызывает TemplatesTileView->SetSelection(SelectedTemplate)
531 Вызывает HandleSelectedTemplateChanged()
```

<a id="sym-341305"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 57 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0102(FTemplateItemPtr InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 57–60

```
56 Захват лямбды — []
58 Возвращает SNew(SModuleTemplate, OwnerTable) .Item(InItem)
```

<a id="sym-341306"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 64 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0202(FTemplateItemPtr InItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [this]
65 Записывает в SelectedTemplate значение InItem
66 Вызывает HandleSelectedTemplateChanged()
```

<a id="sym-341307"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 101 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0302()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this]
102 Возвращает SelectedTemplate.IsValid()
```

<a id="sym-341308"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 106 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0402(const EPanel InPanel)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Записывает в ShowPanel значение InPanel
```

<a id="sym-341309"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 110 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0502()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Возвращает ShowPanel
```

<a id="sym-341310"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 157 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0602()
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Возвращает static_cast<int32>(ShowPanel)
```

<a id="sym-341311"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 175 · function

```
const FSlateBrush * UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0702()
```

Лямбда AST · строки 175–182

```
174 Захват лямбды — [this]
176 Если (SelectedTemplate && SelectedTemplate->Template->DetailsImage.IsSet())
178   Возвращает &SelectedTemplate->Template->DetailsImage
181 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-341312"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 194 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0802()
```

Лямбда AST · строки 194–198

```
193 Захват лямбды — [this]
195 Возвращает SelectedTemplate.IsValid() ? SelectedTemplate->Template->Title : FText()
```

<a id="sym-341313"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 208 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0902()
```

Лямбда AST · строки 208–212

```
207 Захват лямбды — [this]
209 Возвращает SelectedTemplate.IsValid() ? SelectedTemplate->Template->Description : FText()
```

<a id="sym-341314"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 226 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0a02()
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — [this]
227 Возвращает SelectedTemplate.IsValid() && !SelectedTemplate->Template->DocumentationUrl.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-341315"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 233 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0b02()
```

Лямбда AST · строки 233–244

```
232 Захват лямбды — [this]
234 Если (SelectedTemplate.IsValid() && !SelectedTemplate->Template->DocumentationUrl.IsEmpty())
236   Объявляет — UE::Core::FURLRequestFilter::FRequestMap AllowedDomains;
237   Вызывает AllowedDomains.Add(TEXT("https"), TArray<FString>{ "dev.epicgames.com" })
239   Объявляет — UE::Core::FURLRequestFilter Filter(AllowedDomains);
241   Вызывает FPlatformProcess::LaunchURLFiltered(*SelectedTemplate->Template->DocumentationUrl, nullptr, nullptr, Filter)
243 Возвращает FReply::Handled()
```

<a id="sym-341316"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 279 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0c02()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Возвращает SelectedTemplate.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-341317"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 304 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02(TSharedPtr<FAssetMetadata> InAsset, const TSharedRef<STableViewBase>& InTableView)
```

Лямбда AST · строки 304–392

```
303 Захват лямбды — [this]
305 Объявляет — TSharedPtr<FAssetThumbnailPool> Pool = UThumbnailManager::Get().GetSharedThumbnailPool();
306 Объявляет — TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(InAsset->AssetData.GetAsset(), 32, 32, Pool));
308 Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
309 Записывает в AssetThumbnailConfig.ShowAssetBorder значение true
311 Возвращает SNew(STableRow<TSharedPtr<FAssetMetadata>>, InTableView) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(InAsset->AssetData.AssetName)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get(), "SmallText.Subdued") .Text(InAsset->AssetData.GetClass()->GetDisplayNameText()) ] ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text_Lambda([InAsset] { return FText::FromString(InAsset->AssetRename); }) .OnTextCommitted_Lambda([InAsset](const FText& InText, ETextCommit::Type) { InAsset->AssetRename = InText.ToString(); }) .OnVerifyTextChanged_Lambda([this, InAsset](const FText& InNewText, FText& OutErrorMessage) { UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>(); const FString AssetPath = FPaths::Combine(TemplateConfig->OutputPath.Path, InNewText.ToString()); if (EditorAssetSubsystem->DoesAssetExist(AssetPath)) { OutErrorMessage = LOCTEXT("AssetAlreadyExists", "Name clashes with an existing asset"); return false; } for (TSharedPtr<FAssetMetadata> OtherAsset : IncludedAssets) { if (InAsset != OtherAsset && OtherAsset->AssetRename.Equals(InNewText.ToString())) { OutErrorMessage = LOCTEXT("AssetNameClash", "Name clashes with another template asset"); return false; } } if (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint && TemplateConfig->BlueprintAssetName.Equals(InNewText.ToString())) { OutErrorMessage = LOCTEXT("AssetNameClashWithBlueprint", "Name clashes with blueprint asset name"); return false; } return true; }) ] ]
```

<a id="sym-341318"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 354 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e0e02
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [InAsset]
355 Возвращает FText::FromString(InAsset->AssetRename)
```

<a id="sym-341319"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 358 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e0f02(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [InAsset]
359 Записывает в InAsset->AssetRename значение InText.ToString()
```

<a id="sym-341320"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 362 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e0d02::__anon30c37a0e1002(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 362–389

```
361 Захват лямбды — [this, InAsset]
363 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
365 Объявляет — const FString AssetPath = FPaths::Combine(TemplateConfig->OutputPath.Path, InNewText.ToString());
367 Если (EditorAssetSubsystem->DoesAssetExist(AssetPath))
369   Записывает в OutErrorMessage значение LOCTEXT("AssetAlreadyExists", "Name clashes with an existing asset")
370   Возвращает false
373 Перебор — for (TSharedPtr<FAssetMetadata> OtherAsset : IncludedAssets)
375   Если (InAsset != OtherAsset && OtherAsset->AssetRename.Equals(InNewText.ToString()))
377     Записывает в OutErrorMessage значение LOCTEXT("AssetNameClash", "Name clashes with another template asset")
378     Возвращает false
382 Если (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint && TemplateConfig->BlueprintAssetName.Equals(InNewText.ToString()))
384   Записывает в OutErrorMessage значение LOCTEXT("AssetNameClashWithBlueprint", "Name clashes with blueprint asset name")
385   Возвращает false
388 Возвращает true
```

<a id="sym-341321"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 429 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1102()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [this]
430 Возвращает ErrorText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-341322"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 444 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1202()
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Возвращает ErrorText
```

<a id="sym-341323"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 457 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1302()
```

Лямбда AST · строки 457–460

```
456 Захват лямбды — [this]
458 Вызывает HandleUseTemplate()
459 Возвращает FReply::Handled()
```

<a id="sym-341324"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 470 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1402()
```

Лямбда AST · строки 470–473

```
469 Захват лямбды — [InArgs]
471 Вызывает InArgs._OnCancel.ExecuteIfBound()
472 Возвращает FReply::Handled()
```

<a id="sym-341325"></a>

## UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 521 · function

```
UE::UAF::Editor::STemplatePicker::Construct::__anon30c37a0e1502(const FTemplateItemPtr TemplateItem)
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — []
522 Возвращает TemplateItem->Template->GetPathName() == TEXT("/UAF/Templates/BasicCharacter/DA_DefaultCharacter.DA_DefaultCharacter")
```

<a id="sym-341326"></a>

## UE::UAF::Editor::STemplatePicker::HandleUseTemplate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 534 · function

```
void UE::UAF::Editor::STemplatePicker::HandleUseTemplate()
```

AST · строки 534–544

```
536 Объявляет — bool bSuccess = TemplateConfig->TryUpdateDefaultConfigFile();
538 Перебор — for (const TSharedPtr<FAssetMetadata>& AssetMetadata : IncludedAssets)
540   Вызывает TemplateConfig->AssetNaming.Add(AssetMetadata->AssetRename)
543 Вызывает OnTemplateSelected.ExecuteIfBound(SelectedTemplate->Template, TemplateConfig)
```

<a id="sym-341327"></a>

## UE::UAF::Editor::STemplatePicker::HandleOutputPathChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 546 · function

```
void UE::UAF::Editor::STemplatePicker::HandleOutputPathChanged()
```

Передаёт управление UpdateUserAssetNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает UpdateUserAssetNames()
```

<a id="sym-341328"></a>

## UE::UAF::Editor::STemplatePicker::HandleBlueprintToModifyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 551 · function

```
void UE::UAF::Editor::STemplatePicker::HandleBlueprintToModifyChanged()
```

AST · строки 551–564

```
553 Если (!TemplateConfig->BlueprintToModify.IsNull())
555   Объявляет — UBlueprint* BP = TemplateConfig->BlueprintToModify.LoadSynchronous();
556   Если (!BP->GeneratedClass->IsChildOf<AActor>())
560     Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("InvalidBlueprintSelected", "The selected blueprint to modify must derive from Actor to be able to contain the components necessary for UAF to function."))
561     Вызывает TemplateConfig->BlueprintToModify.Reset()
```

<a id="sym-341329"></a>

## UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 566 · function

```
void UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames()
```

AST · строки 566–610

```
568 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
570 Объявляет — const auto GetNewUserAssetName = [&, this](const FString BaseAssetName) { if (!EditorAssetSubsystem->DoesAssetExist(FPaths::Combine(TemplateConfig->OutputPath.Path, BaseAssetName))) { return BaseAssetName; } FString OutAssetName = BaseAssetName; int32 Suffix = 1; while (EditorAssetSubsystem->DoesAssetExist(FPaths::Combine(TemplateConfig->OutputPath.Path, OutAssetName))) { OutAssetName = BaseAssetName + FString::FromInt(Suffix++); } return OutAssetName; };
589 Вызывает IncludedAssets.Empty()
591 Если (SelectedTemplate.IsValid())
593   Вызывает check(SelectedTemplate->Template)
595   Записывает в TemplateConfig->BlueprintAssetName значение GetNewUserAssetName(SelectedTemplate->Template->DefaultBlueprintAssetName)
597   Перебор — for (const TObjectPtr<UObject>& Asset : SelectedTemplate->Template->Assets)
599     Объявляет — TSharedPtr<FAssetMetadata> AssetMetadata = MakeShared<FAssetMetadata>();
600     Записывает в AssetMetadata->AssetData значение FAssetData(Asset)
602     Объявляет — const FString BaseAssetName = AssetMetadata->AssetData.AssetName.ToString();
603     Записывает в AssetMetadata->AssetRename значение GetNewUserAssetName(BaseAssetName)
605     Вызывает IncludedAssets.Add(AssetMetadata)
609 Вызывает IncludedAssetsListView->RequestListRefresh()
```

<a id="sym-341330"></a>

## UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames::__anon30c37a0e1602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 571 · function

```
UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames::__anon30c37a0e1602(const FString BaseAssetName)
```

Лямбда AST · строки 571–586

```
570 Захват лямбды — [&, this]
572 Если (!EditorAssetSubsystem->DoesAssetExist(FPaths::Combine(TemplateConfig->OutputPath.Path, BaseAssetName)))
574   Возвращает BaseAssetName
577 Объявляет — FString OutAssetName = BaseAssetName;
578 Объявляет — int32 Suffix = 1;
580 Цикл с условием — while (EditorAssetSubsystem->DoesAssetExist(FPaths::Combine(TemplateConfig->OutputPath.Path, OutAssetName)))
582   Записывает в OutAssetName значение BaseAssetName + FString::FromInt(Suffix++)
585 Возвращает OutAssetName
```

<a id="sym-341331"></a>

## UE::UAF::Editor::STemplatePicker::HandleSelectedTemplateChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 612 · function

```
void UE::UAF::Editor::STemplatePicker::HandleSelectedTemplateChanged()
```

AST · строки 612–644

```
614 Вызывает TagsHBox->ClearChildren()
616 Если (SelectedTemplate.IsValid())
618   Записывает в TemplateConfig->BlueprintAssetName значение SelectedTemplate->Template->DefaultBlueprintAssetName
620   Перебор — for (const FText& InTag : SelectedTemplate->Template->Tags)
622     Операция — TagsHBox->AddSlot() .Padding(0.0f, 4.0f, 4.0f, 4.0f) .AutoWidth() [ SNew(SBorder) .BorderImage(FUAFStyle::Get().GetBrush("AssetWizard.TemplateTag.OuterBorder")) .BorderBackgroundColor(FLinearColor::White) .Padding(1.0f) [ SNew(SBorder) .BorderImage(FUAFStyle::Get().GetBrush("AssetWizard.TemplateTag.InnerBorder")) .Padding(12.0f, 2.0f) [ SNew(STextBlock) .Text(InTag) ] ] ]
643 Вызывает UpdateUserAssetNames()
```

<a id="sym-341332"></a>

## UE::UAF::Editor::STemplatePicker::RefreshModuleTemplates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 646 · function

```
void UE::UAF::Editor::STemplatePicker::RefreshModuleTemplates()
```

AST · строки 646–663

```
648 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
649 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
651 Объявляет — TArray<FAssetData> TemplateAssets;
652 Вызывает AssetRegistry.GetAssetsByClass(UUAFTemplateDataAsset::StaticClass()->GetClassPathName(), TemplateAssets)
654 Перебор — for (const FAssetData& AssetData : TemplateAssets)
656   Объявляет — TObjectPtr<UUAFTemplateDataAsset> ModuleTemplateDataAsset = CastChecked<UUAFTemplateDataAsset>(AssetData.GetAsset());
658   Объявляет — TSharedPtr<FTemplate> ModuleTemplate = Templates.Add_GetRef(MakeShared<FTemplate>(ModuleTemplateDataAsset));
659   Записывает в ModuleTemplate->Template значение ModuleTemplateDataAsset
662 Вызывает TemplatesTileView->RequestListRefresh()
```

<a id="sym-341333"></a>

## UE::UAF::Editor::STemplatePicker::CanCreateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 665 · function

```
bool UE::UAF::Editor::STemplatePicker::CanCreateAssets() const
```

AST · строки 665–722

```
667 Записывает в ErrorText значение FText::GetEmpty()
669 Если (!SelectedTemplate.IsValid())
671   Возвращает false
674 Выбор ветви — switch (TemplateConfig->BlueprintMode)
676   Ветка ETemplateBlueprintMode::CreateNewBlueprint
677     Если (TemplateConfig->BlueprintAssetName.IsEmpty())
679       Записывает в ErrorText значение LOCTEXT("InvalidBlueprintAssetName", "Invalid blueprint asset name")
680       Возвращает false
682     Если (TemplateConfig->BlueprintClass.Get() == nullptr)
684       Записывает в ErrorText значение LOCTEXT("InvalidBlueprintClass", "Invalid blueprint class")
685       Возвращает false
687     Если (TemplateConfig->SkeletalMesh.IsNull())
689       Записывает в ErrorText значение LOCTEXT("InvalidSkeletalMesh", "Invalid skeletal mesh")
690       Возвращает false
692     Выходит из ближайшего цикла или switch — break;
693   Ветка ETemplateBlueprintMode::ModifyExistingBlueprint
694     Если (TemplateConfig->BlueprintToModify.IsNull())
696       Записывает в ErrorText значение LOCTEXT("InvalidBlueprintToModify", "Invalid blueprint to modify")
697       Возвращает false
699     Выходит из ближайшего цикла или switch — break;
702 Если (TemplateConfig->BlueprintMode == ETemplateBlueprintMode::CreateNewBlueprint)
704   Перебор — for (TSharedPtr<FAssetMetadata> Asset : IncludedAssets)
706     Если (Asset->AssetRename.Equals(TemplateConfig->BlueprintAssetName))
708       Записывает в ErrorText значение LOCTEXT("InvalidAssetNames", "Blueprint asset name clashes with template asset name")
709       Возвращает false
713   Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
714   Если (EditorAssetSubsystem->DoesAssetExist(FPaths::Combine(TemplateConfig->OutputPath.Path, TemplateConfig->BlueprintAssetName)))
716     Записывает в ErrorText значение LOCTEXT("ClashingBlueprintAssetName", "Blueprint asset name clashes with an existing asset")
717     Возвращает false
721 Возвращает true
```

<a id="sym-341334"></a>

## UE::UAF::Editor::SModuleTemplate::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 724 · function

```
void UE::UAF::Editor::SModuleTemplate::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 724–854

```
726 Записывает в Item значение InArgs._Item
728 Объявляет — STableRow::FArguments TableRowArguments;
729 Записывает в TableRowArguments._SignalSelectionMode значение ETableRowSignalSelectionMode::Instantaneous
731 Вызывает STableRow::Construct( TableRowArguments .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() // Thumbnail .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(102.0f) .HeightOverride(102.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FUAFStyle::Get().GetBrush("AssetWizard.Template")) ] ] ] // Name + SVerticalBox::Slot() [ SNew(SBorder) .VAlign(VAlign_Top) .Padding(FMargin(3.0f, 3.0f)) .BorderImage_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground"); return FAppStyle::Get().GetBrush(SelectedHover); } if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground"); return FAppStyle::Get().GetBrush(Selected); } if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground"); return FAppStyle::Get().GetBrush(Hovered); } return FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground"); } ) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .AutoWrapText(true) .Text(Item->Template->Title) .ColorAndOpacity_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected || bIsRowHovered) { return FStyleColors::White; } return FSlateColor::UseForeground(); } ) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder"); return FAppStyle::Get().GetBrush(SelectedHover); } if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder"); return FAppStyle::Get().GetBrush(Selected); } if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder"); return FAppStyle::Get().GetBrush(Hovered); } return FStyleDefaults::GetNoBrush(); } ) ] ] ], OwnerTable)
```

<a id="sym-341335"></a>

## UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 774 · function

```
UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1702()
```

Лямбда AST · строки 774–795

```
773 Захват лямбды — [this]
775 Объявляет — const bool bIsSelected = IsSelected();
776 Объявляет — const bool bIsRowHovered = IsHovered();
778 Если (bIsSelected && bIsRowHovered)
780   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground");
781   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
783 Если (bIsSelected)
785   Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground");
786   Возвращает FAppStyle::Get().GetBrush(Selected)
788 Если (bIsRowHovered)
790   Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground");
791   Возвращает FAppStyle::Get().GetBrush(Hovered)
794 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")
```

<a id="sym-341336"></a>

## UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 805 · function

```
UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1802()
```

Лямбда AST · строки 805–815

```
804 Захват лямбды — [this]
806 Объявляет — const bool bIsSelected = IsSelected();
807 Объявляет — const bool bIsRowHovered = IsHovered();
809 Если (bIsSelected || bIsRowHovered)
811   Возвращает FStyleColors::White
814 Возвращает FSlateColor::UseForeground()
```

<a id="sym-341337"></a>

## UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.cpp, строка 827 · function

```
UE::UAF::Editor::SModuleTemplate::Construct::__anon30c37a0e1902()
```

Лямбда AST · строки 827–848

```
826 Захват лямбды — [this]
828 Объявляет — const bool bIsSelected = IsSelected();
829 Объявляет — const bool bIsRowHovered = IsHovered();
831 Если (bIsSelected && bIsRowHovered)
833   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
834   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
836 Если (bIsSelected)
838   Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
839   Возвращает FAppStyle::Get().GetBrush(Selected)
841 Если (bIsRowHovered)
843   Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
844   Возвращает FAppStyle::Get().GetBrush(Hovered)
847 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-341338"></a>

## UE::UAF::Editor::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 16 · prototype

```
UE::UAF::Editor::DECLARE_DELEGATE_TwoParams(FOnTemplateSelected,const TObjectPtr<const UUAFTemplateDataAsset>,const TObjectPtr<const UUAFTemplateConfig>)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTemplateSelected,const TObjectPtr<const UUAFTemplateDataAsset>,const TObjectPtr<const UUAFTemplateConfig>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-341339"></a>

## UE::UAF::Editor::STemplatePicker::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 23 · function

```
UE::UAF::Editor::STemplatePicker::SLATE_BEGIN_ARGS(STemplatePicker)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-341340"></a>

## UE::UAF::Editor::STemplatePicker::SLATE_EVENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 24 · prototype

```
UE::UAF::Editor::STemplatePicker::SLATE_EVENT(FOnTemplateSelected,OnTemplateSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-341341"></a>

## UE::UAF::Editor::STemplatePicker::GetReferencerName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 30 · function

```
FString UE::UAF::Editor::STemplatePicker::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STemplatePicker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("STemplatePicker")
```

<a id="sym-341342"></a>

## UE::UAF::Editor::STemplatePicker::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 35 · prototype

```
void UE::UAF::Editor::STemplatePicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0342.md#sym-341304)

<a id="sym-341343"></a>

## UE::UAF::Editor::STemplatePicker::RefreshModuleTemplates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 38 · prototype

```
void UE::UAF::Editor::STemplatePicker::RefreshModuleTemplates()
```

[Разбор связанной реализации](symbols-0342.md#sym-341332)

<a id="sym-341344"></a>

## UE::UAF::Editor::STemplatePicker::HandleSelectedTemplateChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 40 · prototype

```
void UE::UAF::Editor::STemplatePicker::HandleSelectedTemplateChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341331)

<a id="sym-341345"></a>

## UE::UAF::Editor::STemplatePicker::HandleUseTemplate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 42 · prototype

```
void UE::UAF::Editor::STemplatePicker::HandleUseTemplate()
```

[Разбор связанной реализации](symbols-0342.md#sym-341326)

<a id="sym-341346"></a>

## UE::UAF::Editor::STemplatePicker::HandleOutputPathChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 44 · prototype

```
void UE::UAF::Editor::STemplatePicker::HandleOutputPathChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341327)

<a id="sym-341347"></a>

## UE::UAF::Editor::STemplatePicker::HandleBlueprintToModifyChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 46 · prototype

```
void UE::UAF::Editor::STemplatePicker::HandleBlueprintToModifyChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341328)

<a id="sym-341348"></a>

## UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 48 · prototype

```
void UE::UAF::Editor::STemplatePicker::UpdateUserAssetNames()
```

[Разбор связанной реализации](symbols-0342.md#sym-341329)

<a id="sym-341349"></a>

## UE::UAF::Editor::STemplatePicker::CanCreateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 50 · prototype

```
bool UE::UAF::Editor::STemplatePicker::CanCreateAssets() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341333)

<a id="sym-341350"></a>

## UE::UAF::Editor::SModuleTemplate::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 95 · function

```
UE::UAF::Editor::SModuleTemplate::SLATE_BEGIN_ARGS(SModuleTemplate)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-341351"></a>

## UE::UAF::Editor::SModuleTemplate::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/STemplatePicker.h, строка 96 · prototype

```
UE::UAF::Editor::SModuleTemplate::SLATE_ARGUMENT(TSharedPtr<STemplatePicker::FTemplate>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-341352"></a>

## UUAFTemplateConfig::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/TemplateConfig.cpp, строка 7 · function

```
void UUAFTemplateConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 7–19

```
9 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
11 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UUAFTemplateConfig, OutputPath))
13   Вызывает OnOutputPathChanged.Broadcast()
15 Иначе
15   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UUAFTemplateConfig, BlueprintToModify))
17     Вызывает OnBlueprintToModifyChanged.Broadcast()
```

<a id="sym-341353"></a>

## UUAFTemplateConfig::Reset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/TemplateConfig.cpp, строка 21 · function

```
void UUAFTemplateConfig::Reset()
```

AST · строки 21–26

```
23 Вызывает OnOutputPathChanged.Clear()
24 Вызывает OnBlueprintToModifyChanged.Clear()
25 Вызывает AssetNaming.Empty()
```

<a id="sym-341354"></a>

## UUAFTemplateConfig::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/TemplateConfig.h, строка 48 · prototype

```
void UUAFTemplateConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341352)

Комментарий исходника

```
UObject
```

<a id="sym-341355"></a>

## UUAFTemplateConfig::Reset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Wizard/TemplateConfig.h, строка 53 · prototype

```
void UUAFTemplateConfig::Reset()
```

[Разбор связанной реализации](symbols-0342.md#sym-341353)

<a id="sym-341356"></a>

## UE::UAF::Editor::IDebugObjectSelector::~IDebugObjectSelector

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IDebugObjectSelector.h, строка 12 · prototype

```
UE::UAF::Editor::IDebugObjectSelector::~IDebugObjectSelector()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341357"></a>

## UE::UAF::Editor::IDebugObjectSelector::GetDebugObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IDebugObjectSelector.h, строка 16 · prototype

```
TWeakObjectPtr<UObject> UE::UAF::Editor::IDebugObjectSelector::GetDebugObject() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341358"></a>

## UE::UAF::Editor::IDebugObjectSelector::RegisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IDebugObjectSelector.h, строка 18 · prototype

```
FDelegateHandle UE::UAF::Editor::IDebugObjectSelector::RegisterOnDebugObjectChanged(FOnDebugObjectChanged::FDelegate InDelegate)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341359"></a>

## UE::UAF::Editor::IDebugObjectSelector::UnregisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IDebugObjectSelector.h, строка 20 · prototype

```
bool UE::UAF::Editor::IDebugObjectSelector::UnregisterOnDebugObjectChanged(const FDelegateHandle InHandle)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341360"></a>

## UE::UAF::Editor::IUAFWorkspaceRewindDebugger::~IUAFWorkspaceRewindDebugger

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IUAFWorkspaceRewindDebugger.h, строка 12 · prototype

```
UE::UAF::Editor::IUAFWorkspaceRewindDebugger::~IUAFWorkspaceRewindDebugger()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341361"></a>

## UE::UAF::Editor::IUAFWorkspaceRewindDebugger::RegisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IUAFWorkspaceRewindDebugger.h, строка 16 · prototype

```
FDelegateHandle UE::UAF::Editor::IUAFWorkspaceRewindDebugger::RegisterOnRewindDebuggerUpdate(FOnRewindDebuggerUpdate::FDelegate InDelegate)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341362"></a>

## UE::UAF::Editor::IUAFWorkspaceRewindDebugger::UnregisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/IUAFWorkspaceRewindDebugger.h, строка 17 · prototype

```
bool UE::UAF::Editor::IUAFWorkspaceRewindDebugger::UnregisterOnRewindDebuggerUpdate(const FDelegateHandle InHandle)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341363"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::GetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.cpp, строка 9 · function

```
FString UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::GetName()
```

Возвращает результат TEXT с аргументами "UAF Workspace Extension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает TEXT("UAF Workspace Extension")
```

<a id="sym-341364"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::Update

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.cpp, строка 14 · function

```
void UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 14–23

```
16 Если (RewindDebugger->GetScrubTime() != LastScrubTime)
18   Записывает в LastScrubTime значение RewindDebugger->GetScrubTime()
21   Вызывает OnRewindDebuggerUpdate.Broadcast(DeltaTime, RewindDebugger)
```

<a id="sym-341365"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::RegisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.cpp, строка 25 · function

```
FDelegateHandle UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::RegisterOnRewindDebuggerUpdate(FOnRewindDebuggerUpdate::FDelegate InDelegate)
```

Возвращает результат OnRewindDebuggerUpdate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает OnRewindDebuggerUpdate.Add(InDelegate)
```

<a id="sym-341366"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::UnregisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.cpp, строка 30 · function

```
bool UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::UnregisterOnRewindDebuggerUpdate(const FDelegateHandle InHandle)
```

Возвращает результат OnRewindDebuggerUpdate.Remove с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает OnRewindDebuggerUpdate.Remove(InHandle)
```

<a id="sym-341367"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::~FRewindDebuggerWorkspaceExtension

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.h, строка 21 · prototype

```
UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::~FRewindDebuggerWorkspaceExtension()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341368"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::RegisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.h, строка 24 · prototype

```
FDelegateHandle UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::RegisterOnRewindDebuggerUpdate(FOnRewindDebuggerUpdate::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0342.md#sym-341365)

Комментарий исходника

```
IUAFWorkspaceRewindDebugger
```

<a id="sym-341369"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::UnregisterOnRewindDebuggerUpdate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.h, строка 25 · prototype

```
bool UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::UnregisterOnRewindDebuggerUpdate(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0342.md#sym-341366)

<a id="sym-341370"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::GetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.h, строка 29 · prototype

```
FString UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::GetName()
```

[Разбор связанной реализации](symbols-0342.md#sym-341363)

Комментарий исходника

```
IRewindDebuggerExtension
```

<a id="sym-341371"></a>

## UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::Update

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/RewindDebuggerExtension.h, строка 30 · prototype

```
void UE::UAF::Editor::FRewindDebuggerWorkspaceExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0342.md#sym-341364)

<a id="sym-341372"></a>

## UE::UAF::Editor::SDebugObjectSelector::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 12 · function

```
void UE::UAF::Editor::SDebugObjectSelector::Construct(const FArguments & InArgs)
```

AST · строки 12–34

```
14 Записывает в GetDebugObjectsDelegate значение InArgs._GetDebugObjects
16 Операция — ChildSlot [ SNew(SComboBox<TSharedPtr<FBlueprintDebugObjectInstance>>) .OptionsSource(&DebugObjects) .OnComboBoxOpening(this, &SDebugObjectSelector::ComboBox_OnComboBoxOpening) .OnSelectionChanged(this, &SDebugObjectSelector::ComboBox_OnSelectionChanged) .OnGenerateWidget(this, &SDebugObjectSelector::ComboBox_OnGenerateWidget) .ContentPadding(FMargin(0.f, 4.f)) [ SNew(STextBlock) .Text_Lambda([this]() { return Selected.IsValid() ? FText::FromString(Selected->ObjectLabel) : LOCTEXT("NoDebugObjectSelected", "No debug object selected"); }) ] ]
```

<a id="sym-341373"></a>

## UE::UAF::Editor::SDebugObjectSelector::Construct::__anon5b23aa910102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 27 · function

```
UE::UAF::Editor::SDebugObjectSelector::Construct::__anon5b23aa910102()
```

Лямбда AST · строки 27–31

```
26 Захват лямбды — [this]
28 Возвращает Selected.IsValid() ? FText::FromString(Selected->ObjectLabel) : LOCTEXT("NoDebugObjectSelected", "No debug object selected")
```

<a id="sym-341374"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnGenerateWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 36 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnGenerateWidget(TSharedPtr<FBlueprintDebugObjectInstance> InItem)
```

AST · строки 36–50

```
38 Объявляет — FString ItemString;
39 Объявляет — FString ItemTooltip;
41 Если (InItem.IsValid())
43   Записывает в ItemString значение InItem->ObjectLabel
44   Записывает в ItemTooltip значение InItem->ObjectPath
47 Возвращает SNew(STextBlock) .Text(FText::FromString(*ItemString)) .ToolTipText(FText::FromString(*ItemTooltip))
```

<a id="sym-341375"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 52 · function

```
void UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnSelectionChanged(TSharedPtr<FBlueprintDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 52–56

```
54 Записывает в Selected значение NewSelection
55 Вызывает OnDebugObjectChangedDelegate.Broadcast(Selected ? Selected->ObjectPtr : TWeakObjectPtr<UObject>())
```

<a id="sym-341376"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnComboBoxOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 58 · function

```
void UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnComboBoxOpening()
```

Передаёт управление RegenerateDebugObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает RegenerateDebugObjects()
```

<a id="sym-341377"></a>

## UE::UAF::Editor::SDebugObjectSelector::RegenerateDebugObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 63 · function

```
void UE::UAF::Editor::SDebugObjectSelector::RegenerateDebugObjects()
```

AST · строки 63–73

```
65 Объявляет — TArray<UObject*> DebugObjectPtrs;
66 Вызывает GetDebugObjectsDelegate.ExecuteIfBound(DebugObjectPtrs)
68 Вызывает DebugObjects.Empty()
69 Перебор — for (UObject* DebugObject : DebugObjectPtrs)
71   Вызывает DebugObjects.Add(MakeShared<FBlueprintDebugObjectInstance>(DebugObject, DebugObject->GetFullName()))
```

<a id="sym-341378"></a>

## UE::UAF::Editor::SDebugObjectSelector::GetDebugObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 75 · function

```
TWeakObjectPtr<UObject> UE::UAF::Editor::SDebugObjectSelector::GetDebugObject() const
```

AST · строки 75–78

```
77 Возвращает Selected.IsValid() ? Selected->ObjectPtr : nullptr
```

<a id="sym-341379"></a>

## UE::UAF::Editor::SDebugObjectSelector::RegisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 80 · function

```
FDelegateHandle UE::UAF::Editor::SDebugObjectSelector::RegisterOnDebugObjectChanged(FOnDebugObjectChanged::FDelegate InDelegate)
```

Возвращает результат OnDebugObjectChangedDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает OnDebugObjectChangedDelegate.Add(InDelegate)
```

<a id="sym-341380"></a>

## UE::UAF::Editor::SDebugObjectSelector::UnregisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.cpp, строка 85 · function

```
bool UE::UAF::Editor::SDebugObjectSelector::UnregisterOnDebugObjectChanged(const FDelegateHandle InHandle)
```

Возвращает результат OnDebugObjectChangedDelegate.Remove с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает OnDebugObjectChangedDelegate.Remove(InHandle)
```

<a id="sym-341381"></a>

## UE::UAF::Editor::SDebugObjectSelector::DECLARE_DELEGATE_OneParam

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 14 · function

```
UE::UAF::Editor::SDebugObjectSelector::DECLARE_DELEGATE_OneParam(FGetDebugObjects,TArray<UObject * > &)
```

Границы Ctags · строки 14–17

```
17 Пустое тело функции.
```

<a id="sym-341382"></a>

## UE::UAF::Editor::SDebugObjectSelector::SLATE_EVENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 18 · prototype

```
UE::UAF::Editor::SDebugObjectSelector::SLATE_EVENT(FGetDebugObjects,GetDebugObjects)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-341383"></a>

## UE::UAF::Editor::SDebugObjectSelector::GetDebugObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 24 · prototype

```
TWeakObjectPtr<UObject> UE::UAF::Editor::SDebugObjectSelector::GetDebugObject() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341378)

Комментарий исходника

```
IDebugObjectSelector
```

<a id="sym-341384"></a>

## UE::UAF::Editor::SDebugObjectSelector::RegisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 25 · prototype

```
FDelegateHandle UE::UAF::Editor::SDebugObjectSelector::RegisterOnDebugObjectChanged(FOnDebugObjectChanged::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0342.md#sym-341379)

<a id="sym-341385"></a>

## UE::UAF::Editor::SDebugObjectSelector::UnregisterOnDebugObjectChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 26 · prototype

```
bool UE::UAF::Editor::SDebugObjectSelector::UnregisterOnDebugObjectChanged(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0342.md#sym-341380)

<a id="sym-341386"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnGenerateWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnGenerateWidget(TSharedPtr<FBlueprintDebugObjectInstance> InItem)
```

[Разбор связанной реализации](symbols-0342.md#sym-341374)

<a id="sym-341387"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 30 · prototype

```
void UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnSelectionChanged(TSharedPtr<FBlueprintDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0342.md#sym-341375)

<a id="sym-341388"></a>

## UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnComboBoxOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 31 · prototype

```
void UE::UAF::Editor::SDebugObjectSelector::ComboBox_OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0342.md#sym-341376)

<a id="sym-341389"></a>

## UE::UAF::Editor::SDebugObjectSelector::RegenerateDebugObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/Workspace/SDebugObjectSelector.h, строка 33 · prototype

```
void UE::UAF::Editor::SDebugObjectSelector::RegenerateDebugObjects()
```

[Разбор связанной реализации](symbols-0342.md#sym-341377)

<a id="sym-341390"></a>

## FUAFStyle::FUAFStyle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 18 · function

```
FUAFStyle::FUAFStyle()
```

AST · строки 18–32

```
19 Инициализирует — : FSlateStyleSet(TEXT("UAFStyle"))
21 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
22 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
24 Вызывает SetClassIcons()
25 Вызывает SetVariablesOutlinerStyles()
26 Вызывает SetTraitStyles()
27 Вызывает SetAssetWizardStyles()
28 Вызывает SetSetBindingStyles()
29 Вызывает SetBlendProfileStyles()
31 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-341391"></a>

## FUAFStyle::~FUAFStyle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 34 · function

```
FUAFStyle::~FUAFStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-341392"></a>

## FUAFStyle::SetClassIcons

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 39 · function

```
void FUAFStyle::SetClassIcons()
```

AST · строки 39–51

```
41 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
43 Вызывает Set("ClassIcon.UAFSharedVariables", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Archive_16.svg", Icon16x16))
44 Вызывает Set("ClassIcon.UAFSystem", new IMAGE_BRUSH_SVG("Starship/Common/Modules", Icon16x16 ))
45 Вызывает Set("ClassIcon.UAFAnimGraph", new IMAGE_BRUSH_SVG("Starship/Blueprints/icon_BlueprintEditor_EventGraph", Icon16x16))
46 Вызывает Set("ClassIcon.AnimNextStateTree", new IMAGE_BRUSH_SVG(TEXT("UMG/TreeView"), Icon16x16))
47 Вызывает Set("ClassIcon.AbstractSkeletonLabelCollection", new IMAGE_PLUGIN_BRUSH_SVG("Icons/LabelCollection_16.svg", Icon16x16))
48 Вызывает Set("ClassIcon.AbstractSkeletonLabelBinding", new IMAGE_PLUGIN_BRUSH_SVG("Icons/LabelBinding_16.svg", Icon16x16))
49 Вызывает Set("ClassIcon.AbstractSkeletonSetCollection", new IMAGE_PLUGIN_BRUSH_SVG("Icons/SetCollection_16.svg", Icon16x16))
50 Вызывает Set("ClassIcon.AbstractSkeletonSetBinding", new IMAGE_PLUGIN_BRUSH_SVG("Icons/SetBinding_16.svg", Icon16x16))
```

<a id="sym-341393"></a>

## FUAFStyle::SetVariablesOutlinerStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 53 · function

```
void FUAFStyle::SetVariablesOutlinerStyles()
```

AST · строки 53–68

```
55 Вызывает Set("VariablesOutliner.SharedVariablesPill.Border", new PLUGIN_BOX_BRUSH_BRUSH("NamespaceBorder.png", FMargin(4.0f / 16.0f)))
57 Объявляет — const FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
58 Вызывает Set("VariablesOutliner.SharedVariablesPill.Text", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 8)) .SetColorAndOpacity(FSlateColor::UseForeground()))
62 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
63 Объявляет — const FButtonStyle CloseButtonStyle = FButtonStyle() .SetNormal(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon14x14, FStyleColors::Foreground)) .SetPressed(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon14x14, FStyleColors::Foreground)) .SetHovered(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon14x14, FStyleColors::ForegroundHover));
67 Вызывает Set("VariablesOutliner.SharedVariablesPill.CloseButton", CloseButtonStyle)
```

<a id="sym-341394"></a>

## FUAFStyle::SetTraitStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 70 · function

```
void FUAFStyle::SetTraitStyles()
```

AST · строки 70–94

```
72 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
73 Объявляет — const FComboButtonStyle& ComboButtonStyle = FCoreStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
76 Вызывает Set("AnimNext.TraitDetails.Label", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(7))
80 Вызывает Set("AnimNext.TraitDetails.Background", new FSlateRoundedBoxBrush(FStyleColors::Hover, 6.f))
83 Объявляет — const FButtonStyle AddButtonStyle = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Hover, 3.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Primary, 3.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Primary, 3.0f)) .SetNormalForeground(FStyleColors::Transparent) .SetHoveredForeground(FStyleColors::Hover) .SetPressedForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(6, 2, 6, 2)) .SetPressedPadding(FMargin(6, 3, 6, 1));
93 Вызывает Set("AnimNext.TraitDetails.AddButton", FComboButtonStyle(ComboButtonStyle).SetButtonStyle(AddButtonStyle))
```

<a id="sym-341395"></a>

## FUAFStyle::SetAssetWizardStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 96 · function

```
void FUAFStyle::SetAssetWizardStyles()
```

AST · строки 96–111

```
98 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
99 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
101 Вызывает Set("AssetWizard.OpenExternal", new FSlateVectorImageBrush(InResources("Icons/Wizard/OpenExternal.svg"),Icon16x16))
102 Вызывает Set("AssetWizard.Template", new FSlateVectorImageBrush(InResources("Icons/Wizard/Template.svg"),Icon64x64))
104 Вызывает Set("AssetWizard.TemplateTag.OuterBorder", new FSlateRoundedBoxBrush(FStyleColors::AccentGray, 4.0f))
105 Вызывает Set("AssetWizard.TemplateTag.InnerBorder", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.0f))
107 Вызывает Set("AssetWizard.TemplateFolderBackground", new FSlateRoundedBoxBrush(EStyleColor::Panel, 4.0f))
108 Вызывает Set("AssetWizard.TemplateFolderHoverBackground", new FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f))
109 Вызывает Set("AssetWizard.TemplateFolderSelectedBackground", new FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f))
110 Вызывает Set("AssetWizard.TemplateFolderHoverSelectedBackground", new FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f))
```

<a id="sym-341396"></a>

## FUAFStyle::SetSetBindingStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 113 · function

```
void FUAFStyle::SetSetBindingStyles()
```

AST · строки 113–119

```
115 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
117 Вызывает Set("SetBindingEditorCommands.UnbindSelection", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Unlinked", Icon16x16))
118 Вызывает Set("SetBindingEditorCommands.SelectWithChildren", new IMAGE_PLUGIN_BRUSH_SVG("Icons/SelectAll_16.svg", Icon16x16))
```

<a id="sym-341397"></a>

## FUAFStyle::SetBlendProfileStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 121 · function

```
void FUAFStyle::SetBlendProfileStyles()
```

AST · строки 121–127

```
123 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
125 Вызывает Set("BlendProfiles.TimeProfile", new IMAGE_BRUSH_SVG("Starship/Common/Realtime", Icon16x16))
126 Вызывает Set("BlendProfiles.WeightProfile", new FSlateVectorImageBrush(InResources("Icons/Weight_16.svg"),Icon16x16))
```

<a id="sym-341398"></a>

## FUAFStyle::Get

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 129 · function

```
FUAFStyle & FUAFStyle::Get()
```

Границы Ctags · строки 129–133

```
131 Объявляет — static FUAFStyle Instance;
132 Возвращает Instance
```

<a id="sym-341399"></a>

## FUAFStyle::InResources

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAFStyle.cpp, строка 135 · function

```
FString FUAFStyle::InResources(const FString & RelativePath)
```

AST · строки 135–139

```
137 Объявляет — static const FString ResourcesDir = IPluginManager::Get().FindPlugin(TEXT("UAF"))->GetBaseDir() / TEXT("Resources");
138 Возвращает ResourcesDir / RelativePath
```

<a id="sym-341400"></a>

## UAssetDefinition_AnimNextSharedVariables::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.cpp, строка 18 · function

```
EAssetCommandResult UAssetDefinition_AnimNextSharedVariables::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 18–29

```
20 Объявляет — using namespace UE::Workspace;
22 Перебор — for (UUAFSharedVariables* Asset : OpenArgs.LoadObjects<UUAFSharedVariables>())
24   Объявляет — IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<IWorkspaceEditorModule>("WorkspaceEditor");
25   Вызывает WorkspaceEditorModule.OpenWorkspaceForObject(Asset, EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-341401"></a>

## UAssetDefinition_AnimNextSharedVariables::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 18 · function

```
FText UAssetDefinition_AnimNextSharedVariables::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFSharedVariables", "UAF Shared Variables". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("UAFSharedVariables", "UAF Shared Variables")
```

<a id="sym-341402"></a>

## UAssetDefinition_AnimNextSharedVariables::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 19 · function

```
FLinearColor UAssetDefinition_AnimNextSharedVariables::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(128,64,32))
```

<a id="sym-341403"></a>

## UAssetDefinition_AnimNextSharedVariables::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextSharedVariables::GetAssetClass() const
```

Возвращает результат UUAFSharedVariables::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UUAFSharedVariables::StaticClass()
```

<a id="sym-341404"></a>

## UAssetDefinition_AnimNextSharedVariables::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_AnimNextSharedVariables::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341400)

<a id="sym-341405"></a>

## UAssetDefinition_AnimNextSharedVariables::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimNextSharedVariables::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
25 Возвращает Categories
```

<a id="sym-341406"></a>

## UAssetDefinition_AnimNextSharedVariables::ShouldSaveExternalPackages

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesAssetDefinition.h, строка 27 · function

```
bool UAssetDefinition_AnimNextSharedVariables::ShouldSaveExternalPackages() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-341407"></a>

## UUAFSharedVariablesFactory::UUAFSharedVariablesFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesFactory.cpp, строка 12 · function

```
UUAFSharedVariablesFactory::UUAFSharedVariablesFactory()
```

AST · строки 12–17

```
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UUAFSharedVariables::StaticClass()
```

<a id="sym-341408"></a>

## UUAFSharedVariablesFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesFactory.cpp, строка 19 · function

```
bool UUAFSharedVariablesFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-341409"></a>

## UUAFSharedVariablesFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextSharedVariablesFactory.cpp, строка 24 · function

```
UObject * UUAFSharedVariablesFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 24–45

```
26 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
27 Если (InParent == GetTransientPackage())
29   Обновляет FlagsToUse операцией &= с ~RF_Standalone
32 Объявляет — UUAFSharedVariables* NewDataInterface = NewObject<UUAFSharedVariables>(InParent, Class, Name, FlagsToUse);
35 Объявляет — UUAFSharedVariables_EditorData* EditorData = NewObject<UUAFSharedVariables_EditorData>(NewDataInterface, TEXT("EditorData"), RF_Transactional);
36 Записывает в NewDataInterface->EditorData значение EditorData
37 Вызывает EditorData->Initialize(/*bRecompileVM*/false)
40 Вызывает UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(NewDataInterface)
42 Вызывает check(!EditorData->bErrorsDuringCompilation)
44 Возвращает NewDataInterface
```

<a id="sym-341410"></a>

## UAnimNextVariableSettings::UAnimNextVariableSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 7 · function

```
UAnimNextVariableSettings::UAnimNextVariableSettings()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-341411"></a>

## UAnimNextVariableSettings::GetLastVariableType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 11 · function

```
const FAnimNextParamType & UAnimNextVariableSettings::GetLastVariableType() const
```

Границы Ctags · строки 11–14

```
13 Возвращает LastVariableType
```

<a id="sym-341412"></a>

## UAnimNextVariableSettings::SetLastVariableType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 16 · function

```
void UAnimNextVariableSettings::SetLastVariableType(const FAnimNextParamType & InLastVariableType)
```

Выполняет присваивание LastVariableType из InLastVariableType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в LastVariableType значение InLastVariableType
```

<a id="sym-341413"></a>

## UAnimNextVariableSettings::GetLastVariableName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 21 · function

```
FName UAnimNextVariableSettings::GetLastVariableName() const
```

AST · строки 21–24

```
23 Возвращает LastVariableName
```

<a id="sym-341414"></a>

## UAnimNextVariableSettings::SetLastVariableName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 26 · function

```
void UAnimNextVariableSettings::SetLastVariableName(FName InLastVariableName)
```

Выполняет присваивание LastVariableName из InLastVariableName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в LastVariableName значение InLastVariableName
```

<a id="sym-341415"></a>

## UAnimNextVariableSettings::GetVariablesViewDefaultPinSelectorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 31 · function

```
SPinTypeSelector::ESelectorType UAnimNextVariableSettings::GetVariablesViewDefaultPinSelectorType() const
```

AST · строки 31–34

```
33 Возвращает static_cast<SPinTypeSelector::ESelectorType>(VariablesViewPinSelectorType)
```

<a id="sym-341416"></a>

## UAnimNextVariableSettings::SetVariablesViewDefaultPinSelectorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.cpp, строка 36 · function

```
void UAnimNextVariableSettings::SetVariablesViewDefaultPinSelectorType(SPinTypeSelector::ESelectorType InLastSelectorType)
```

AST · строки 36–40

```
38 Записывает в VariablesViewPinSelectorType значение static_cast<uint32>(InLastSelectorType)
39 Вызывает SaveConfig()
```

<a id="sym-341417"></a>

## UAnimNextVariableSettings::UAnimNextVariableSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 15 · prototype

```
UAnimNextVariableSettings::UAnimNextVariableSettings()
```

[Разбор связанной реализации](symbols-0342.md#sym-341410)

<a id="sym-341418"></a>

## UAnimNextVariableSettings::GetLastVariableType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 19 · prototype

```
const FAnimNextParamType & UAnimNextVariableSettings::GetLastVariableType() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341411)

Комментарий исходника

```
Get the type of the last variable that we created
```

<a id="sym-341419"></a>

## UAnimNextVariableSettings::SetLastVariableType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 22 · prototype

```
void UAnimNextVariableSettings::SetLastVariableType(const FAnimNextParamType & InLastVariableType)
```

[Разбор связанной реализации](symbols-0342.md#sym-341412)

Комментарий исходника

```
Set the type of the last variable that we created
```

<a id="sym-341420"></a>

## UAnimNextVariableSettings::GetLastVariableName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 25 · prototype

```
FName UAnimNextVariableSettings::GetLastVariableName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341413)

Комментарий исходника

```
Get the name of the last variable that we created
```

<a id="sym-341421"></a>

## UAnimNextVariableSettings::SetLastVariableName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 28 · prototype

```
void UAnimNextVariableSettings::SetLastVariableName(FName InLastVariableName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341414)

Комментарий исходника

```
Set the name of the last variable that we created
```

<a id="sym-341422"></a>

## UAnimNextVariableSettings::GetVariablesViewDefaultPinSelectorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 30 · prototype

```
SPinTypeSelector::ESelectorType UAnimNextVariableSettings::GetVariablesViewDefaultPinSelectorType() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341415)

<a id="sym-341423"></a>

## UAnimNextVariableSettings::SetVariablesViewDefaultPinSelectorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/AnimNextVariableSettings.h, строка 31 · prototype

```
void UAnimNextVariableSettings::SetVariablesViewDefaultPinSelectorType(SPinTypeSelector::ESelectorType InLastSelectorType)
```

[Разбор связанной реализации](symbols-0342.md#sym-341416)

<a id="sym-341424"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::FVariablesOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.cpp, строка 23 · function

```
UE::UAF::Editor::FVariablesOutlinerCategoryItem::FVariablesOutlinerCategoryItem(const FOutlinerCategoryItem::FItemData & InItemData)
```

AST · строки 23–25

```
23 Инициализирует — : FOutlinerCategoryItem(FVariablesOutlinerCategoryItem::Type, InItemData)
24 Пустое тело функции.
```

<a id="sym-341425"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.cpp, строка 27 · function

```
void UE::UAF::Editor::FVariablesOutlinerCategoryItem::Rename(const FText & InNewName) const
```

AST · строки 27–45

```
29 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
31   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(Owner))
33     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCategory", "Rename category"));
35     Объявляет — FString NewCategoryPath = ParentCategoryName;
36     Если (!NewCategoryPath.IsEmpty())
38       Вызывает NewCategoryPath.Append(TEXT("|"))
40     Вызывает NewCategoryPath.Append(InNewName.ToString())
42     Вызывает EditorData->RenameCategory(CategoryPath, NewCategoryPath)
```

<a id="sym-341426"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.cpp, строка 47 · function

```
bool UE::UAF::Editor::FVariablesOutlinerCategoryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 47–77

```
49 Если (InNewName.IsEmpty())
51   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Category name cannot be empty")
52   Возвращает false
55 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
57   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(Owner))
59     Объявляет — FString NewCategoryPath = ParentCategoryName;
60     Если (!NewCategoryPath.IsEmpty())
62       Вызывает NewCategoryPath.Append(TEXT("|"))
64     Вызывает NewCategoryPath.Append(InNewName.ToString())
66     Если (EditorData->VariableAndFunctionCategories.Contains(NewCategoryPath) && CategoryPath != NewCategoryPath )
69       Записывает в OutErrorMessage значение LOCTEXT("NameExistsError", "Category name already exists in this asset")
70       Возвращает false
73     Возвращает true
76 Возвращает false
```

<a id="sym-341427"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::FVariablesOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.h, строка 17 · prototype

```
UE::UAF::Editor::FVariablesOutlinerCategoryItem::FVariablesOutlinerCategoryItem(const FOutlinerCategoryItem::FItemData & IntemData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341424)

<a id="sym-341428"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.h, строка 19 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerCategoryItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341425)

<a id="sym-341429"></a>

## UE::UAF::Editor::FVariablesOutlinerCategoryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCategoryItem.h, строка 20 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerCategoryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341426)

<a id="sym-341430"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 36 · function

```
FName UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetID()
```

AST · строки 36–39

```
38 Возвращает VariablesOutlinerType
```

<a id="sym-341431"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::FVariablesOutlinerTypeColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 41 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::FVariablesOutlinerTypeColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 41–44

```
41 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
43 Записывает в SelectorType значение GetDefault<UAnimNextVariableSettings>()->GetVariablesViewDefaultPinSelectorType()
```

<a id="sym-341432"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 46 · function

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn()
```

AST · строки 46–122

```
48 Возвращает SHeaderRow::Column(GetColumnID()) .ManualWidth(this, &FVariablesOutlinerTypeColumn::GetColumnWidth) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Left) .VAlignCell(VAlign_Center) .SortMode(EColumnSortMode::None) .ShouldGenerateEmptyWidgetForSpacing(false) .HeaderComboVisibility(EHeaderComboVisibility::Ghosted) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))) .ToolTipText(LOCTEXT("TypeTooltip", "Type of this entry")) ] ] .OnGetMenuContent_Lambda([this]() { const bool bCloseAfterSelection = true; FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr); MenuBuilder.BeginSection("", LOCTEXT("VariablesOutlinerTypeColumnContextMenu", "Variable Type Column") ); { MenuBuilder.AddMenuEntry( LOCTEXT("CompactView", "Compact"), LOCTEXT("CompactView_ToolTip", "Displays the Variable Type using Compact representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Compact; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Compact ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check ); MenuBuilder.AddMenuEntry( LOCTEXT("PartialView", "Partial"), LOCTEXT("PartialView_ToolTip", "Displays the Variable Type using Partial representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Partial; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Partial ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check ); MenuBuilder.AddMenuEntry( LOCTEXT("FullView", "Full"), LOCTEXT("FullView_ToolTip", "Displays the Variable Type using Full representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Full; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Full ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check ); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); })
```

<a id="sym-341433"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 71 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102()
```

Лямбда AST · строки 71–121

```
70 Захват лямбды — [this]
72 Объявляет — const bool bCloseAfterSelection = true;
73 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
74 Вызывает MenuBuilder.BeginSection("", LOCTEXT("VariablesOutlinerTypeColumnContextMenu", "Variable Type Column") )
76 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CompactView", "Compact"), LOCTEXT("CompactView_ToolTip", "Displays the Variable Type using Compact representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Compact; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Compact ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check )
90 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PartialView", "Partial"), LOCTEXT("PartialView_ToolTip", "Displays the Variable Type using Partial representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Partial; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Partial ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check )
104 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FullView", "Full"), LOCTEXT("FullView_ToolTip", "Displays the Variable Type using Full representation."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SelectorType = SPinTypeSelector::ESelectorType::Full; GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType); WeakSceneOutliner.Pin()->FullRefresh(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() {return SelectorType == SPinTypeSelector::ESelectorType::Full ? ECheckBoxState::Checked : ECheckBoxState::Undetermined;})), NAME_None, EUserInterfaceActionType::Check )
118 Вызывает MenuBuilder.EndSection()
120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-341434"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 81 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0202()
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this]
82 Записывает в SelectorType значение SPinTypeSelector::ESelectorType::Compact
83 Вызывает GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType)
84 Вызывает WeakSceneOutliner.Pin()->FullRefresh()
```

<a id="sym-341435"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 85 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0302()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Возвращает SelectorType == SPinTypeSelector::ESelectorType::Compact ? ECheckBoxState::Checked : ECheckBoxState::Undetermined
```

<a id="sym-341436"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 95 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0402()
```

Лямбда AST · строки 95–99

```
94 Захват лямбды — [this]
96 Записывает в SelectorType значение SPinTypeSelector::ESelectorType::Partial
97 Вызывает GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType)
98 Вызывает WeakSceneOutliner.Pin()->FullRefresh()
```

<a id="sym-341437"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 99 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0502()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает SelectorType == SPinTypeSelector::ESelectorType::Partial ? ECheckBoxState::Checked : ECheckBoxState::Undetermined
```

<a id="sym-341438"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 109 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0602()
```

Лямбда AST · строки 109–113

```
108 Захват лямбды — [this]
110 Записывает в SelectorType значение SPinTypeSelector::ESelectorType::Full
111 Вызывает GetMutableDefault<UAnimNextVariableSettings>()->SetVariablesViewDefaultPinSelectorType(SelectorType)
112 Вызывает WeakSceneOutliner.Pin()->FullRefresh()
```

<a id="sym-341439"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 113 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn::__anon5b1f966b0102::__anon5b1f966b0702()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Возвращает SelectorType == SPinTypeSelector::ESelectorType::Full ? ECheckBoxState::Checked : ECheckBoxState::Undetermined
```

<a id="sym-341440"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 124 · function

```
const TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef Item,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 124–190

```
126 Объявляет — const FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>();
127 Если (AssetItem)
129   Возвращает SNullWidget::NullWidget
133 Объявляет — const FVariablesOutlinerEntryItem* TreeItem = Item->CastTo<FVariablesOutlinerEntryItem>();
134 Если (TreeItem == nullptr)
136   Возвращает SNew(SBox)
139 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .IsEnabled(!TreeItem->WeakSharedVariablesEntry.IsValid() || !TreeItem->PropertyPath.IsPathToFieldEmpty()) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateStatic(&Editor::FUtils::GetFilteredVariableTypeTree)) .TargetPinType_Lambda([WeakItem = TWeakPtr<ISceneOutlinerTreeItem>(Item)]() { TSharedPtr<ISceneOutlinerTreeItem> PinnedItem = WeakItem.Pin(); if (!PinnedItem->IsValid()) { return FEdGraphPinType(); } const FVariablesOutlinerEntryItem* VariablesItem = PinnedItem->CastTo<FVariablesOutlinerEntryItem>(); if(const IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(VariablesItem->WeakEntry.Get())) { return UncookedOnly::FUtils::GetPinTypeFromParamType(Variable->GetType()); } else if (const FProperty* Property = VariablesItem->PropertyPath.Get()) { FEdGraphPinType PinType; GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(Property, PinType); return PinType; } return FEdGraphPinType(); }) .OnPinTypeChanged_Lambda([WeakEntry = TreeItem->WeakEntry](const FEdGraphPinType& PinType) { if(IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(WeakEntry.Get())) { const FAnimNextParamType ParamType = UncookedOnly::FUtils::GetParamTypeFromPinType(PinType); if(ParamType.IsValid()) { FScopedTransaction Transaction(LOCTEXT("SetTypeTransaction", "Set Variable Type")); UncookedOnly::FUtils::SetVariableType(Cast<UAnimNextVariableEntry>(Variable), ParamType, true, true); UAnimNextVariableSettings* Settings = GetMutableDefault<UAnimNextVariableSettings>(); Settings->SetLastVariableType(ParamType); } } }) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(true) .TypeTreeFilter(ETypeTreeFilter::None) .ReadOnly_Lambda([&Row, this]() {return !Row.IsHovered(); }) .SelectorType(SelectorType) ]
```

<a id="sym-341441"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 147 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0802()
```

Лямбда AST · строки 147–168

```
146 Захват лямбды — [WeakItem = TWeakPtr<ISceneOutlinerTreeItem>(Item)]
148 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> PinnedItem = WeakItem.Pin();
149 Если (!PinnedItem->IsValid())
151   Возвращает FEdGraphPinType()
154 Объявляет — const FVariablesOutlinerEntryItem* VariablesItem = PinnedItem->CastTo<FVariablesOutlinerEntryItem>();
156 Если (const IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(VariablesItem->WeakEntry.Get()))
158   Возвращает UncookedOnly::FUtils::GetPinTypeFromParamType(Variable->GetType())
160 Иначе
160   Если (const FProperty* Property = VariablesItem->PropertyPath.Get())
162     Объявляет — FEdGraphPinType PinType;
163     Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(Property, PinType)
164     Возвращает PinType
167 Возвращает FEdGraphPinType()
```

<a id="sym-341442"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 170 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0902(const FEdGraphPinType& PinType)
```

Лямбда AST · строки 170–183

```
169 Захват лямбды — [WeakEntry = TreeItem->WeakEntry]
171 Если (IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(WeakEntry.Get()))
173   Объявляет — const FAnimNextParamType ParamType = UncookedOnly::FUtils::GetParamTypeFromPinType(PinType);
174   Если (ParamType.IsValid())
176     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTypeTransaction", "Set Variable Type"));
178     Вызывает UncookedOnly::FUtils::SetVariableType(Cast<UAnimNextVariableEntry>(Variable), ParamType, true, true)
179     Объявляет — UAnimNextVariableSettings* Settings = GetMutableDefault<UAnimNextVariableSettings>();
180     Вызывает Settings->SetLastVariableType(ParamType)
```

<a id="sym-341443"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 187 · function

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget::__anon5b1f966b0a02()
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [&Row, this]
187 Возвращает !Row.IsHovered()
```

<a id="sym-341444"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnWidth

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 192 · function

```
float UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnWidth() const
```

AST · строки 192–206

```
194 Выбор ветви — switch (SelectorType)
196   Ветка SPinTypeSelector::ESelectorType::Partial
197     Возвращает 128.f
199   Ветка SPinTypeSelector::ESelectorType::Full
200     Возвращает 164.f
202   Ветка SPinTypeSelector::ESelectorType::Compact
203   Ветка default
204     Возвращает 48.f
```

<a id="sym-341445"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 210 · function

```
FName UE::UAF::Editor::FVariablesOutlinerValueColumn::GetID()
```

AST · строки 210–213

```
212 Возвращает VariablesOutlinerValue
```

<a id="sym-341446"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 215 · function

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructHeaderRowColumn()
```

AST · строки 215–235

```
217 Возвращает SHeaderRow::Column(GetColumnID()) .FillWidth(1.0f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .ShouldGenerateEmptyWidgetForSpacing(false) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("ValueLabel", "Value")) .ToolTipText(LOCTEXT("ValueTooltip", "Value of the variable")) ] ]
```

<a id="sym-341447"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 239 · function

```
UE::UAF::Editor::SVariablesOutlinerValue::SLATE_BEGIN_ARGS(SVariablesOutlinerValue)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-341448"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 240 · function

```
UE::UAF::Editor::SVariablesOutlinerValue::SLATE_END_ARGS()
```

Границы Ctags · строки 240–267

```
244 Записывает в WeakTreeItem значение StaticCastSharedRef<FVariablesOutlinerEntryItem>(InTreeItem.AsShared())
246 Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(InTreeItem.WeakEntry.Get()))
248   Если (UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>())
250     Вызывает EditorData->ModifiedDelegate.AddSP(this, &SVariablesOutlinerValue::HandleModified)
253 Если (const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InTreeItem.WeakSharedVariablesEntry.Get()))
255   Если (UUAFRigVMAssetEditorData* EditorData = SharedVariablesEntry->GetTypedOuter<UUAFRigVMAssetEditorData>())
257     Вызывает EditorData->ModifiedDelegate.AddSP(this, &SVariablesOutlinerValue::HandleModified)
261 Операция — ChildSlot [ SAssignNew(WidgetContainer, SBox) ]
266 Вызывает BuildValueWidget()
```

<a id="sym-341449"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 271 · function

```
void UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget()
```

AST · строки 271–417

```
273 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
274 Если (!TreeItem.IsValid())
276   Завершает вызов без значения
279 Объявляет — UAnimNextVariableEntry* VariableEntry = TreeItem->WeakEntry.Get();
280 Если (VariableEntry == nullptr)
282   Завершает вызов без значения
285 Объявляет — TSharedPtr<SWidget> ValueWidget = SNullWidget::NullWidget;
286 Объявляет — FInstancedPropertyBag& PropertyBag = VariableEntry->GetMutablePropertyBag();
287 Объявляет — const FName ValueName = IUAFRigVMVariableInterface::ValueName;
289 Объявляет — TSharedRef<SHorizontalBox> ValueHBox = SNew(SHorizontalBox);
290 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag.FindPropertyDescByName(ValueName);
291 Если (PropertyDesc != nullptr)
293   Если (PropertyDesc->ContainerTypes.IsEmpty())
295     Объявляет — FSinglePropertyParams SinglePropertyArgs;
296     Записывает в SinglePropertyArgs.NamePlacement значение EPropertyNamePlacement::Hidden
297     Записывает в SinglePropertyArgs.NotifyHook значение this
298     Записывает в SinglePropertyArgs.bHideResetToDefault значение true
300     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
302     Объявляет — const TSharedPtr<ISinglePropertyView> SingleStructPropertyView = PropertyEditorModule.CreateSingleProperty(MakeShared<FInstancePropertyBagStructureDataProvider>(PropertyBag), ValueName, SinglePropertyArgs);
303     Если (SingleStructPropertyView.IsValid())
305       Операция — ValueHBox->AddSlot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .Visibility_Lambda([WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]() -> EVisibility { if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { return Entry->GetBinding().IsValid() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) [ SingleStructPropertyView.ToSharedRef() ] ]
323       Объявляет — const TSharedPtr<ISinglePropertyView> LocatorPropertyView = PropertyEditorModule.CreateSingleProperty(VariableEntry, GET_MEMBER_NAME_CHECKED(UAnimNextVariableEntry, Binding), SinglePropertyArgs);
325       Вызывает LocatorPropertyView.Get()->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, LocatorPropertyView, WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]() { if (bPropertySetGuard) { return; } TGuardValue<bool> Guard(bPropertySetGuard, true); if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { Entry->BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged); } LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); }))
341       Операция — ValueHBox->AddSlot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .Visibility_Lambda([WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]() -> EVisibility { if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { return Entry->GetBinding().IsValid() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ VariableEntry ? LocatorPropertyView.ToSharedRef() : SNullWidget::NullWidget ] ]
360       Операция — ValueHBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .Style( &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .Padding(FMargin(4.f, 2.f)) .IsChecked_Lambda([WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]() -> ECheckBoxState { if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { return Entry->GetBinding().IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) [ SNew(SImage) .Image_Lambda([WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]() -> const FSlateBrush* { if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { return Entry->GetBinding().IsValid() ? FAppStyle::Get().GetBrush("Icons.Link") : FAppStyle::Get().GetBrush("Icons.Unlink"); } return FAppStyle::GetBrush(TEXT("ClassIcon.Default")); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] .OnCheckStateChanged_Lambda([LocatorPropertyView, WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)](ECheckBoxState InState) { if (UAnimNextVariableEntry* Entry = WeakEntry.Get()) { if (InState == ECheckBoxState::Checked) { FScopedTransaction Transaction(LOCTEXT("SetVariableBinding", "Set Variable Binding")); Entry->SetBindingType(FAnimNextUniversalObjectLocatorBindingData::StaticStruct(), true); LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); } else if (InState == ECheckBoxState::Unchecked) { FScopedTransaction Transaction(LOCTEXT("ClearVariableBinding", "Clear Variable Binding")); Entry->SetBindingType(nullptr, true); LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); } Entry->BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged); } }) ]
415 Записывает в ValueWidget значение ValueHBox
416 Вызывает WidgetContainer->SetContent(ValueWidget.ToSharedRef())
```

<a id="sym-341450"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 311 · function

```
EVisibility UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0b02()
```

Лямбда AST · строки 311–317

```
310 Захват лямбды — [WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
312 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
314   Возвращает Entry->GetBinding().IsValid() ? EVisibility::Collapsed : EVisibility::Visible
316 Возвращает EVisibility::Collapsed
```

<a id="sym-341451"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 326 · function

```
UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0c02()
```

Лямбда AST · строки 326–339

```
325 Захват лямбды — [this, LocatorPropertyView, WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
327 Если (bPropertySetGuard)
329   Завершает вызов без значения
332 Объявляет — TGuardValue<bool> Guard(bPropertySetGuard, true);
333 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
335   Вызывает Entry->BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged)
338 Вызывает LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-341452"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 347 · function

```
EVisibility UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0d02()
```

Лямбда AST · строки 347–354

```
346 Захват лямбды — [WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
348 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
350   Возвращает Entry->GetBinding().IsValid() ? EVisibility::Visible : EVisibility::Collapsed
353 Возвращает EVisibility::Collapsed
```

<a id="sym-341453"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 369 · function

```
ECheckBoxState UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0e02()
```

Лямбда AST · строки 369–376

```
368 Захват лямбды — [WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
370 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
372   Возвращает Entry->GetBinding().IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
375 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-341454"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 380 · function

```
const FSlateBrush * UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b0f02()
```

Лямбда AST · строки 380–387

```
379 Захват лямбды — [WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
381 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
383   Возвращает Entry->GetBinding().IsValid() ? FAppStyle::Get().GetBrush("Icons.Link") : FAppStyle::Get().GetBrush("Icons.Unlink")
386 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.Default"))
```

<a id="sym-341455"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 391 · function

```
UE::UAF::Editor::SVariablesOutlinerValue::BuildValueWidget::__anon5b1f966b1002(ECheckBoxState InState)
```

Лямбда AST · строки 391–409

```
390 Захват лямбды — [LocatorPropertyView, WeakEntry = TWeakObjectPtr<UAnimNextVariableEntry>(VariableEntry)]
392 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
394   Если (InState == ECheckBoxState::Checked)
396     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetVariableBinding", "Set Variable Binding"));
397     Вызывает Entry->SetBindingType(FAnimNextUniversalObjectLocatorBindingData::StaticStruct(), true)
398     Вызывает LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
400   Иначе
400     Если (InState == ECheckBoxState::Unchecked)
402       Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearVariableBinding", "Clear Variable Binding"));
403       Вызывает Entry->SetBindingType(nullptr, true)
404       Вызывает LocatorPropertyView->GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
407   Вызывает Entry->BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged)
```

<a id="sym-341456"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::NotifyPostChange

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 420 · prototype

```
void UE::UAF::Editor::SVariablesOutlinerValue::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0342.md#sym-341458)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-341457"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::HandleModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 422 · function

```
void UE::UAF::Editor::SVariablesOutlinerValue::HandleModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject)
```

AST · строки 422–445

```
424 Если ( InType != EAnimNextEditorDataNotifType::VariableDefaultValueChanged && InType != EAnimNextEditorDataNotifType::VariableTypeChanged && InType != EAnimNextEditorDataNotifType::UndoRedo)
428   Завершает вызов без значения
431 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
432 Если (!TreeItem.IsValid())
434   Завершает вызов без значения
437 Объявляет — UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(TreeItem->WeakEntry.Get());
438 Объявляет — const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(TreeItem->WeakSharedVariablesEntry.Get());
439 Если (VariableEntry != InSubject && SharedVariablesEntry != InSubject)
441   Завершает вызов без значения
444 Вызывает BuildValueWidget()
```

<a id="sym-341458"></a>

## UE::UAF::Editor::SVariablesOutlinerValue::NotifyPostChange

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 452 · function

```
void UE::UAF::Editor::SVariablesOutlinerValue::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 452–474

```
454 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
455 Если (!TreeItem.IsValid())
457   Завершает вызов без значения
460 Объявляет — UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(TreeItem->WeakEntry.Get());
461 Если (VariableEntry == nullptr)
463   Завершает вызов без значения
466 Объявляет — UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
467 Если (EditorData == nullptr)
469   Завершает вызов без значения
472 Вызывает VariableEntry->MarkPackageDirty()
473 Вызывает VariableEntry->BroadcastModified(EAnimNextEditorDataNotifType::VariableDefaultValueChanged)
```

<a id="sym-341459"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.cpp, строка 476 · function

```
const TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef Item,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 476–497

```
478 Объявляет — const FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>();
479 Если (AssetItem)
481   Возвращает SNullWidget::NullWidget
485 Объявляет — FVariablesOutlinerEntryItem* TreeItem = Item->CastTo<FVariablesOutlinerEntryItem>();
486 Если (TreeItem == nullptr)
488   Возвращает SNew(SBox)
490 Объявляет — IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(TreeItem->WeakEntry.Get());
491 Если (Variable == nullptr)
493   Возвращает SNew(SBox)
496 Возвращает SNew(SVariablesOutlinerValue, *TreeItem, WeakSceneOutliner.Pin().ToSharedRef().Get(), Row)
```

<a id="sym-341460"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 22 · prototype

```
FName UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetID()
```

[Разбор связанной реализации](symbols-0342.md#sym-341430)

<a id="sym-341461"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::FVariablesOutlinerTypeColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 24 · prototype

```
UE::UAF::Editor::FVariablesOutlinerTypeColumn::FVariablesOutlinerTypeColumn(ISceneOutliner & SceneOutliner)
```

[Разбор связанной реализации](symbols-0342.md#sym-341431)

<a id="sym-341462"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 27 · function

```
FName UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GetID()
```

<a id="sym-341463"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 28 · prototype

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0342.md#sym-341432)

<a id="sym-341464"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 29 · prototype

```
const TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerTypeColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0342.md#sym-341440)

<a id="sym-341465"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::SupportsSorting

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 30 · function

```
bool UE::UAF::Editor::FVariablesOutlinerTypeColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-341466"></a>

## UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnWidth

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 33 · prototype

```
float UE::UAF::Editor::FVariablesOutlinerTypeColumn::GetColumnWidth() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341444)

<a id="sym-341467"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 43 · prototype

```
FName UE::UAF::Editor::FVariablesOutlinerValueColumn::GetID()
```

[Разбор связанной реализации](symbols-0342.md#sym-341445)

<a id="sym-341468"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::FVariablesOutlinerValueColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 45 · function

```
UE::UAF::Editor::FVariablesOutlinerValueColumn::FVariablesOutlinerValueColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 45–47

```
46 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
47 Пустое тело функции.
```

<a id="sym-341469"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::GetColumnID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 50 · function

```
FName UE::UAF::Editor::FVariablesOutlinerValueColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает GetID()
```

<a id="sym-341470"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 51 · prototype

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0342.md#sym-341446)

<a id="sym-341471"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 52 · prototype

```
const TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerValueColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0342.md#sym-341459)

<a id="sym-341472"></a>

## UE::UAF::Editor::FVariablesOutlinerValueColumn::SupportsSorting

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerColumns.h, строка 53 · function

```
bool UE::UAF::Editor::FVariablesOutlinerValueColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-341473"></a>

## FVariablesOutlinerCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCommands.cpp, строка 8 · function

```
void FVariablesOutlinerCommands::RegisterCommands()
```

AST · строки 8–14

```
10 Вызывает UI_COMMAND(AddNewVariable, "Add Variable", "Adds a single new variable to the selected asset.", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(AddNewVariables, "Add Variable(s)", "Adds variables to assets.\nIf multiple assets are selected, then variables will be added to each.\nIf no assets are selected and there are multiple assets, variables will be added to all assets.", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(CreateSharedVariablesAssets, "Create Shared Variables", "Creates a new Shared Variables asset, adding and moving all of the selected set of variables.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-341474"></a>

## FVariablesOutlinerCommands::FVariablesOutlinerCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCommands.h, строка 14 · function

```
FVariablesOutlinerCommands::FVariablesOutlinerCommands()
```

AST · строки 14–16

```
14 Инициализирует — : TCommands<FVariablesOutlinerCommands>( TEXT("VariablesOutliner"), LOCTEXT("VariablesOutlinerCommands", "Variables Outliner Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
15 Пустое тело функции.
```

<a id="sym-341475"></a>

## FVariablesOutlinerCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerCommands.h, строка 18 · prototype

```
void FVariablesOutlinerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341473)

<a id="sym-341476"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 24 · function

```
UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem(const FVariablesOutlinerEntryItem::FItemData & InItemData)
```

AST · строки 24–30

```
25 Инициализирует — : FOutlinerEntryItem(FVariablesOutlinerEntryItem::Type, { InItemData.Entry ? InItemData.Entry ->GetTypedOuter<UUAFRigVMAsset>() : nullptr, InItemData.SortValue }) , WeakEntry(InItemData.Entry) , PropertyPath(InItemData.Property) , bStructOwner(InItemData.Property != nullptr)
29 Пустое тело функции.
```

<a id="sym-341477"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 32 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::IsValid() const
```

AST · строки 32–35

```
34 Возвращает WeakEntry.Get() != nullptr || PropertyPath.Get() != nullptr
```

<a id="sym-341478"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 37 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerEntryItem::GetID() const
```

AST · строки 37–47

```
39 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
41   Возвращает HashCombine(GetTypeHash(Entry), GetTypeHash(WeakSharedVariablesEntry.Get()))
43 Иначе
45   Возвращает HashCombine(GetTypeHash(PropertyPath), GetTypeHash(WeakSharedVariablesEntry.Get()))
```

<a id="sym-341479"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 49 · function

```
FString UE::UAF::Editor::FVariablesOutlinerEntryItem::GetDisplayString() const
```

AST · строки 49–61

```
51 Если (UUAFRigVMAssetEntry* Entry = WeakEntry.Get())
53   Возвращает Entry->GetDisplayName().ToString()
55 Иначе
55   Если (const FProperty* Property = PropertyPath.Get())
57     Возвращает Property->GetName()
60 Возвращает FString()
```

<a id="sym-341480"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 63 · function

```
FString UE::UAF::Editor::FVariablesOutlinerEntryItem::GetPackageName() const
```

AST · строки 63–80

```
65 Если (UUAFRigVMAssetEntry* Entry = WeakEntry.Get())
67   Возвращает Entry->GetPackage()->GetName()
69 Иначе
69   Если (const FProperty* Property = PropertyPath.Get())
71     Объявляет — const UObject* Owner = Property->GetOwner<UObject>();
72     Объявляет — const UPackage* Package = Owner ? Owner->GetPackage() : nullptr;
73     Если (Package != nullptr)
75       Возвращает Package->GetName()
79 Возвращает ISceneOutlinerTreeItem::GetPackageName()
```

<a id="sym-341481"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 82 · function

```
void UE::UAF::Editor::FVariablesOutlinerEntryItem::Rename(const FText & InNewName) const
```

AST · строки 82–90

```
84 Если (UUAFRigVMAssetEntry* Entry = WeakEntry.Get())
86   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameVariable", "Rename variable"));
87   Объявляет — const FName NewName = FName(*InNewName.ToString());
88   Вызывает UncookedOnly::FUtils::RenameVariable(CastChecked<UAnimNextVariableEntry>(Entry), NewName)
```

<a id="sym-341482"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 92 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 92–95

```
94 Возвращает FUtils::IsValidParameterNameForEntry(WeakEntry.Get(), InNewName, OutErrorMessage)
```

<a id="sym-341483"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 97 · function

```
void UE::UAF::Editor::FVariablesOutlinerEntryItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

AST · строки 97–107

```
99 Объявляет — IUAFRigVMExportInterface* Export = Cast<IUAFRigVMExportInterface>(WeakEntry.Get());
100 Если (Export == nullptr)
102   Завершает вызов без значения
105 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetAccessSpecifierTransaction", "Set Access Specifier"));
106 Вызывает Export->SetExportAccessSpecifier(InSpecifier)
```

<a id="sym-341484"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 109 · function

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FVariablesOutlinerEntryItem::GetAccessSpecifier() const
```

AST · строки 109–118

```
111 Объявляет — IUAFRigVMExportInterface* Export = Cast<IUAFRigVMExportInterface>(WeakEntry.Get());
112 Если (Export == nullptr)
114   Возвращает EAnimNextExportAccessSpecifier::Public
117 Возвращает Export->GetExportAccessSpecifier()
```

<a id="sym-341485"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 120 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::CanSetAccessSpecifier() const
```

AST · строки 120–132

```
122 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
124   Если (UUAFRigVMAsset* OuterAsset = Entry->GetTypedOuter<UUAFRigVMAsset>())
127     Возвращает ExactCast<UUAFSharedVariables>(OuterAsset) == nullptr
131 Возвращает false
```

<a id="sym-341486"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 134 · function

```
FStringView UE::UAF::Editor::FVariablesOutlinerEntryItem::GetCategoryPath() const
```

AST · строки 134–142

```
136 Если (UAnimNextVariableEntry* Entry = WeakEntry.Get())
138   Возвращает Entry->GetVariableCategory()
141 Возвращает FStringView()
```

<a id="sym-341487"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.cpp, строка 144 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::IsReadOnly() const
```

AST · строки 144–147

```
146 Возвращает !PropertyPath.IsPathToFieldEmpty() || WeakEntry.Get() == nullptr
```

<a id="sym-341488"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 25 · prototype

```
UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-341489"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 26 · prototype

```
UE::UAF::Editor::FVariablesOutlinerEntryItem::FVariablesOutlinerEntryItem(const FVariablesOutlinerEntryItem::FItemData & InItemData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341476)

<a id="sym-341490"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 29 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::IsValid() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341477)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-341491"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 30 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerEntryItem::GetID() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341478)

<a id="sym-341492"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 31 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerEntryItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341479)

<a id="sym-341493"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 32 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-341494"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 33 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerEntryItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341480)

<a id="sym-341495"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 37 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerEntryItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341481)

Комментарий исходника

```
Renames the item to the specified name
```

<a id="sym-341496"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 40 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341482)

Комментарий исходника

```
Validates the new item name
```

<a id="sym-341497"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 42 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerEntryItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341483)

<a id="sym-341498"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 43 · prototype

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FVariablesOutlinerEntryItem::GetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341484)

<a id="sym-341499"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 44 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::CanSetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341485)

<a id="sym-341500"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 45 · prototype

```
FStringView UE::UAF::Editor::FVariablesOutlinerEntryItem::GetCategoryPath() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341486)

<a id="sym-341501"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 46 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341487)

<a id="sym-341502"></a>

## UE::UAF::Editor::FVariablesOutlinerEntryItem::HasStructOwner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerEntryItem.h, строка 48 · function

```
bool UE::UAF::Editor::FVariablesOutlinerEntryItem::HasStructOwner() const
```

AST · строки 48–48

```
48 Возвращает bStructOwner
```

<a id="sym-341503"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.cpp, строка 26 · function

```
UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

AST · строки 26–29

```
27 Инициализирует — : FOutlinerHierarchy(Mode)
28 Пустое тело функции.
```

<a id="sym-341504"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.cpp, строка 31 · function

```
FSceneOutlinerTreeItemPtr UE::UAF::Editor::FVariablesOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 31–144

```
33 Объявляет — uint32 ParentHash = INDEX_NONE;
34 Объявляет — FSoftObjectPath OwnerPath;
35 Объявляет — FStringView CategoryPath;
37 Если (const FVariablesOutlinerEntryItem* EntryItem = Item.CastTo<FVariablesOutlinerEntryItem>())
39   Объявляет — const UUAFSharedVariablesEntry* SharedVariablesEntry = EntryItem->WeakSharedVariablesEntry.Get();
41   Если (SharedVariablesEntry != nullptr)
43     Записывает в OwnerPath значение SharedVariablesEntry->GetObjectPath()
45   Иначе
47     Объявляет — UUAFRigVMAssetEntry* Entry = EntryItem->WeakEntry.Get();
48     Если (Entry == nullptr)
50       Возвращает nullptr
53     Объявляет — UUAFRigVMAsset* Asset = Entry->GetTypedOuter<UUAFRigVMAsset>();
54     Если (Asset == nullptr)
56       Возвращает nullptr
59     Объявляет — TSoftObjectPtr<UUAFRigVMAsset> SoftObjectPtr(Asset);
60     Записывает в OwnerPath значение Asset
64   Объявляет — uint32 CategoryHash = INDEX_NONE;
67   Если (UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get())
69     Если (!VariableEntry->GetVariableCategory().IsEmpty())
71       Записывает в CategoryPath значение VariableEntry->GetVariableCategory()
72       Записывает в CategoryHash значение GetTypeHash(CategoryPath)
76   Вызывает check(OwnerPath.IsValid())
77   Записывает в ParentHash значение CategoryHash != INDEX_NONE ? HashCombine(GetTypeHash(OwnerPath), CategoryHash) : GetTypeHash(OwnerPath)
80 Если (const FVariablesOutlinerCategoryItem* CategoryItem = Item.CastTo<FVariablesOutlinerCategoryItem>())
82   Если (UUAFRigVMAsset* Asset = CategoryItem->WeakOwner.Get())
84     Записывает в OwnerPath значение Asset
85     Объявляет — const uint32 AssetHash = GetTypeHash(OwnerPath);
86     Объявляет — const FStringView ParentCategory = CategoryItem->ParentCategoryName;
87     Записывает в CategoryPath значение ParentCategory
88     Записывает в ParentHash значение ParentCategory.Len() ? HashCombine(AssetHash, GetTypeHash(ParentCategory)) : AssetHash
92 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentHash))
94   Возвращает *ParentItem
97 Объявляет — TSoftObjectPtr<UUAFRigVMAsset> SoftAsset = Cast<UUAFRigVMAsset>(OwnerPath.ResolveObject());
99 Если (!CategoryPath.IsEmpty())
101   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(SoftAsset.Get());
102   Объявляет — const int32 CategoryIndex = EditorData->VariableAndFunctionCategories.IndexOfByKey(CategoryPath);
103   Вызывает ensure(CategoryIndex != INDEX_NONE)
105   Объявляет — FStringView ParentCategoryName;
106   Объявляет — FStringView SubCategoryName;
108   Объявляет — int32 Index = INDEX_NONE;
109   Если (CategoryPath.FindLastChar('|', Index))
111     Записывает в ParentCategoryName значение CategoryPath.Left(Index)
112     Записывает в SubCategoryName значение CategoryPath.RightChop(Index+1)
114   Иначе
116     Записывает в SubCategoryName значение CategoryPath
119   Возвращает Mode->CreateItemFor<FVariablesOutlinerCategoryItem>(FOutlinerCategoryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), CategoryIndex, SubCategoryName, ParentCategoryName, CategoryPath}, bCreate)
121 Иначе
121   Если (OwnerPath.IsValid())
123     Объявляет — TArray<const FSoftObjectPath> SharedVariableSourcePaths;
125     Если (SoftAsset.IsValid())
127       Вызывает RetrieveSharedAssetPaths(SoftAsset, SharedVariableSourcePaths)
128       Объявляет — const FSceneOutlinerTreeItemPtr AssetItem = Mode->CreateItemFor<FOutlinerAssetItem>(FOutlinerAssetItem::FItemData{SoftAsset, 0, SharedVariableSourcePaths}, bCreate);
130       Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "* FOutlinerAssetItem: %ls %i", *SoftAsset.GetAssetName(), 0)
131       Возвращает AssetItem
133     Иначе
133       Если (const UScriptStruct* Struct = Cast<UScriptStruct>(OwnerPath.ResolveObject()))
135         Возвращает Mode->CreateItemFor<FVariablesOutlinerStructSharedVariablesItem>(Struct, bCreate)
137       Иначе
137         Если (TScriptInterface<IRigVMRuntimeAssetInterface> RigVMAssetInterface = OwnerPath.ResolveObject())
139           Возвращает Mode->CreateItemFor<FVariablesOutlinerRigVMAssetSharedVariablesItem>(RigVMAssetInterface, bCreate)
143 Возвращает nullptr
```

<a id="sym-341505"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.cpp, строка 146 · function

```
void UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 146–304

```
148 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ParentItems;
149 Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([this, /*&OutSharedVariableSourcePaths,*/ &ParentItems, /*Depth,*/ &OutItems](UUAFSharedVariablesEntry* InSharedVariablesEntry) { SCommonOutliner* Outliner = static_cast<FCommonOutlinerMode* const>(Mode)->GetOutliner(); switch (InSharedVariablesEntry->Type) { case EAnimNextSharedVariablesType::Asset: { if (const UUAFSharedVariables* SharedVariables = InSharedVariablesEntry->GetAsset()) { // Would have expected shared variable (assets) to be part of the outer export chain, so should have been handled as regular assets. if (!Outliner->GetAssetsView().Contains(SharedVariables)) { TArray<const FSoftObjectPath> SharedVariableSourcePaths; ProcessAsset( const_cast<UUAFSharedVariables*>(SharedVariables), 0, ParentItems, SharedVariableSourcePaths); } } } break; case EAnimNextSharedVariablesType::Struct: { if (const UScriptStruct* Struct = InSharedVariablesEntry->GetStruct()) { if (WeakProcessedStructs.Contains(Struct)) { return true; } WeakProcessedStructs.Add(Struct); if (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerStructSharedVariablesItem>(Struct)) { OutItems.Add(Item); } UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "~ FVariablesOutlinerStructSharedVariablesItem: %ls %i", *InSharedVariablesEntry->GetObjectPath().ToString(), 0); int32 Index = 0; for (TFieldIterator<FProperty> It(Struct); It; ++It) { const FProperty* Property = *It; if ((Property->GetPropertyFlags() & CPF_NativeAccessSpecifierPublic) == 0) { continue; } if (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>(FVariablesOutlinerEntryItem::FItemData{nullptr, Property, Index++})) { FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>(); EntryItem->WeakSharedVariablesEntry = InSharedVariablesEntry; OutItems.Add(Item); } } } } break; case EAnimNextSharedVariablesType::RigVMAsset: { if (const IRigVMRuntimeAssetInterface* RigVMAsset = InSharedVariablesEntry->GetRigVMAsset().GetInterface()) { const UObject* RigVMAssetObject = InSharedVariablesEntry->GetRigVMAsset().GetObject(); check(RigVMAssetObject); if (WeakProcessedRigVMAssets.Contains(RigVMAssetObject)) { return true; } WeakProcessedRigVMAssets.Add(RigVMAssetObject); if (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerRigVMAssetSharedVariablesItem>(InSharedVariablesEntry->GetRigVMAsset())) { OutItems.Add(Item); } TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMAsset)->GetExternalVariables(); for (int32 i = 0; i < ExternalVariables.Num(); i++) { // We only add the public variables to the list if (ExternalVariables[i].IsPublic()) { if (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>(FVariablesOutlinerEntryItem::FItemData{nullptr, ExternalVariables[i].GetProperty(), i})) { FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>(); EntryItem->WeakSharedVariablesEntry = InSharedVariablesEntry; EntryItem->SetAccessSpecifier(EAnimNextExportAccessSpecifier::Public); OutItems.Add(Item); } } } } } } return true; })
247 Вызывает OutItems.Append(ParentItems)
249 Объявляет — TSet<FString> ParsedCategories;
250 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < EditorData->VariableAndFunctionCategories.Num(); ++CategoryIndex)
252   Объявляет — const FString& CategoryName = EditorData->VariableAndFunctionCategories[CategoryIndex];
253   Объявляет — TArray<FString> SubCategories;
254   Вызывает CategoryName.ParseIntoArray(SubCategories, TEXT("|"))
256   Объявляет — FString RebuildCategories;
257   Перебор — for (const FString& SubCategoryName : SubCategories)
259     Объявляет — const FString ParentCategoryName = RebuildCategories;
261     Если (!RebuildCategories.IsEmpty())
263       Вызывает RebuildCategories.Append(TEXT("|"))
265     Вызывает RebuildCategories.Append(SubCategoryName)
267     Объявляет — const FString FullCategoryName = RebuildCategories;
269     Если (!ParsedCategories.Contains(FullCategoryName))
271       Если (TSharedPtr<FVariablesOutlinerCategoryItem> Item = StaticCastSharedPtr<FVariablesOutlinerCategoryItem>(Mode->CreateItemFor<FVariablesOutlinerCategoryItem>(FVariablesOutlinerCategoryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), CategoryIndex, SubCategoryName, ParentCategoryName, FullCategoryName})))
273         Вызывает ParsedCategories.Add(FullCategoryName)
274         Вызывает OutItems.AddUnique(Item)
276         Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "+ FVariablesOutlinerCategoryItem: %ls  %i", *FullCategoryName, CategoryIndex)
282 Объявляет — constexpr int32 NumberOfVariableSortValueEntriesInCategory = 1024;
285 Объявляет — int32 Index = 1;
286 Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([this, &OutItems, &Index, EditorData](UAnimNextVariableEntry* InVariable) { const int32 CategoryIndex = EditorData->VariableAndFunctionCategories.IndexOfByKey(InVariable->Category); if (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>( FVariablesOutlinerEntryItem::FItemData { CastChecked<UAnimNextVariableEntry>(InVariable), nullptr, (CategoryIndex != INDEX_NONE ? ((CategoryIndex + 1) * NumberOfVariableSortValueEntriesInCategory) : NumberOfVariableSortValueEntriesInCategory) + Index++ })) { OutItems.Add(Item); UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "\t- FVariablesOutlinerEntryItem: %ls %i %ls", *InVariable->GetEntryName().ToString(), Item->CastTo<FVariablesOutlinerEntryItem>()->SortValue, InVariable->GetVariableCategory().GetData()); } return true; })
```

<a id="sym-341506"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset::__anon4b2065c90102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.cpp, строка 150 · function

```
UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset::__anon4b2065c90102(UUAFSharedVariablesEntry* InSharedVariablesEntry)
```

Лямбда AST · строки 150–245

```
149 Захват лямбды — [this, /*&OutSharedVariableSourcePaths,*/ &ParentItems, /*Depth,*/ &OutItems]
151 Объявляет — SCommonOutliner* Outliner = static_cast<FCommonOutlinerMode* const>(Mode)->GetOutliner();
153 Выбор ветви — switch (InSharedVariablesEntry->Type)
155   Ветка EAnimNextSharedVariablesType::Asset
157     Если (const UUAFSharedVariables* SharedVariables = InSharedVariablesEntry->GetAsset())
160       Если (!Outliner->GetAssetsView().Contains(SharedVariables))
162         Объявляет — TArray<const FSoftObjectPath> SharedVariableSourcePaths;
163         Вызывает ProcessAsset( const_cast<UUAFSharedVariables*>(SharedVariables), 0, ParentItems, SharedVariableSourcePaths)
167     Выходит из ближайшего цикла или switch — break;
169   Ветка EAnimNextSharedVariablesType::Struct
171     Если (const UScriptStruct* Struct = InSharedVariablesEntry->GetStruct())
173       Если (WeakProcessedStructs.Contains(Struct))
175         Возвращает true
178       Вызывает WeakProcessedStructs.Add(Struct)
180       Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerStructSharedVariablesItem>(Struct))
182         Вызывает OutItems.Add(Item)
185       Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "~ FVariablesOutlinerStructSharedVariablesItem: %ls %i", *InSharedVariablesEntry->GetObjectPath().ToString(), 0)
187       Объявляет — int32 Index = 0;
188       Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
190         Объявляет — const FProperty* Property = *It;
191         Если ((Property->GetPropertyFlags() & CPF_NativeAccessSpecifierPublic) == 0)
193           Переходит к следующей итерации — continue;
196         Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>(FVariablesOutlinerEntryItem::FItemData{nullptr, Property, Index++}))
198           Объявляет — FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>();
199           Записывает в EntryItem->WeakSharedVariablesEntry значение InSharedVariablesEntry
200           Вызывает OutItems.Add(Item)
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EAnimNextSharedVariablesType::RigVMAsset
209     Если (const IRigVMRuntimeAssetInterface* RigVMAsset = InSharedVariablesEntry->GetRigVMAsset().GetInterface())
211       Объявляет — const UObject* RigVMAssetObject = InSharedVariablesEntry->GetRigVMAsset().GetObject();
212       Вызывает check(RigVMAssetObject)
213       Если (WeakProcessedRigVMAssets.Contains(RigVMAssetObject))
215         Возвращает true
218       Вызывает WeakProcessedRigVMAssets.Add(RigVMAssetObject)
220       Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerRigVMAssetSharedVariablesItem>(InSharedVariablesEntry->GetRigVMAsset()))
222         Вызывает OutItems.Add(Item)
225       Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMAsset)->GetExternalVariables();
226       Цикл — for (int32 i = 0; i < ExternalVariables.Num(); i++)
229         Если (ExternalVariables[i].IsPublic())
231           Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>(FVariablesOutlinerEntryItem::FItemData{nullptr, ExternalVariables[i].GetProperty(), i}))
233             Объявляет — FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>();
234             Записывает в EntryItem->WeakSharedVariablesEntry значение InSharedVariablesEntry
235             Вызывает EntryItem->SetAccessSpecifier(EAnimNextExportAccessSpecifier::Public)
236             Вызывает OutItems.Add(Item)
244 Возвращает true
```

<a id="sym-341507"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset::__anon4b2065c90202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.cpp, строка 287 · function

```
UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset::__anon4b2065c90202(UAnimNextVariableEntry* InVariable)
```

Лямбда AST · строки 287–302

```
286 Захват лямбды — [this, &OutItems, &Index, EditorData]
288 Объявляет — const int32 CategoryIndex = EditorData->VariableAndFunctionCategories.IndexOfByKey(InVariable->Category);
289 Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FVariablesOutlinerEntryItem>( FVariablesOutlinerEntryItem::FItemData { CastChecked<UAnimNextVariableEntry>(InVariable), nullptr, (CategoryIndex != INDEX_NONE ? ((CategoryIndex + 1) * NumberOfVariableSortValueEntriesInCategory) : NumberOfVariableSortValueEntriesInCategory) + Index++ }))
297   Вызывает OutItems.Add(Item)
299   Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "\t- FVariablesOutlinerEntryItem: %ls %i %ls", *InVariable->GetEntryName().ToString(), Item->CastTo<FVariablesOutlinerEntryItem>()->SortValue, InVariable->GetVariableCategory().GetData())
301 Возвращает true
```

<a id="sym-341508"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.h, строка 18 · prototype

```
UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

[Разбор связанной реализации](symbols-0342.md#sym-341503)

<a id="sym-341509"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.h, строка 19 · prototype

```
UE::UAF::Editor::FVariablesOutlinerHierarchy::FVariablesOutlinerHierarchy(const FVariablesOutlinerHierarchy &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-341510"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::operator =

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.h, строка 20 · prototype

```
FVariablesOutlinerHierarchy & UE::UAF::Editor::FVariablesOutlinerHierarchy::operator =(const FVariablesOutlinerHierarchy &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-341511"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.h, строка 23 · prototype

```
FSceneOutlinerTreeItemPtr UE::UAF::Editor::FVariablesOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-0342.md#sym-341504)

Комментарий исходника

```
Begin ISceneOutlinerHierarchy overrides
```

<a id="sym-341512"></a>

## UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerHierarchy.h, строка 26 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerHierarchy::CreateItemsForAsset(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341505)

<a id="sym-341513"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 53 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus()
```

AST · строки 53–132

```
55 Вызывает FCommonOutlinerMode::RegisterToolMenus()
57 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
59 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
61 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(ContextToolMenuName))
63   Объявляет — FToolMenuSection& AssetSection = Menu->AddDynamicSection("DynamicAssetSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>(); const UVariablesOutlinerItemMenuContext* VariablesContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>(); if (MenuContext == nullptr || VariablesContext == nullptr) { return; } TSharedPtr<SCommonOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin(); if (SharedOutliner.IsValid() && MenuContext->WeakEditorDatas.Num() == 1) { FToolMenuSection& AssetsSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetsSectionLabel", "Assets")); const FVariablesOutlinerMode* Outliner = static_cast<const FVariablesOutlinerMode*>(SharedOutliner->GetMode()); AssetsSection.AddMenuEntry("AddNewCategory", LOCTEXT("AddCategoryLabel", "Add New Category"), LOCTEXT("AddCategoryTooltip", "Adds a new Category to the selected Asset"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.PlusCircle"), FUIAction(FExecuteAction::CreateRaw(Outliner, &FVariablesOutlinerMode::AddCategory, MenuContext->WeakEditorDatas[0]))); } }));
83   Объявляет — FToolMenuSection& VariablesSection = Menu->AddDynamicSection("Variables", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UAssetEditorToolkitMenuContext* EditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>(); const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>(); const UVariablesOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>(); if(EditorContext == nullptr || OutlinerContext == nullptr || MenuContext == nullptr) { return; } FToolMenuSection& VariablesSection = InMenu->AddSection("Variables", LOCTEXT("VariablesSectionLabel", "Variables")); /** Variable specific actions */ { // Populates entries for adding of different variable types/sources PopulateNewVariableToolMenuEntries(InMenu, false); FToolMenuEntry& Entry = VariablesSection.AddMenuEntryWithCommandList(FVariablesOutlinerCommands::Get().CreateSharedVariablesAssets, OutlinerContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FUAFStyle::Get().GetStyleSetName(), "ClassIcon.AnimNextSharedVariables")); Entry.InsertPosition = FToolMenuInsert("AddNewVariable", EToolMenuInsertType::After); } }), FToolMenuInsert(FCommonOutlinerMode::ContextToolAssetSectionName, EToolMenuInsertType::After));
107 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(AddEntryContextMenuName))
109   Вызывает Menu->AddDynamicSection("VariablesDynamic", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>(); const UVariablesOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>(); if(MenuContext == nullptr) { return; } TSharedPtr<SCommonOutliner> SharedOutliner = OutlinerContext->WeakOutliner.Pin(); if (SharedOutliner.IsValid() && OutlinerContext->WeakEditorDatas.Num() == 1) { FToolMenuSection& AssetSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetSectionLabel", "Asset")); { const FVariablesOutlinerMode* Outliner = static_cast<const FVariablesOutlinerMode*>(SharedOutliner->GetMode()); AssetSection.AddMenuEntry("AddNewCategory", LOCTEXT("AddCategoryLabel", "Add New Category"), LOCTEXT("AddCategoryTooltip", "Adds a new Category to the selected Asset"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.PlusCircle"), FUIAction(FExecuteAction::CreateRaw(Outliner, &FVariablesOutlinerMode::AddCategory, OutlinerContext->WeakEditorDatas[0]))); } } PopulateNewVariableToolMenuEntries(InMenu, false); }))
```

<a id="sym-341514"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 64 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0102(UToolMenu* InMenu)
```

Лямбда AST · строки 64–80

```
63 Захват лямбды — []
65 Объявляет — const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
66 Объявляет — const UVariablesOutlinerItemMenuContext* VariablesContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>();
67 Если (MenuContext == nullptr || VariablesContext == nullptr)
69   Завершает вызов без значения
72 Объявляет — TSharedPtr<SCommonOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin();
73 Если (SharedOutliner.IsValid() && MenuContext->WeakEditorDatas.Num() == 1)
75   Объявляет — FToolMenuSection& AssetsSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetsSectionLabel", "Assets"));
77   Объявляет — const FVariablesOutlinerMode* Outliner = static_cast<const FVariablesOutlinerMode*>(SharedOutliner->GetMode());
78   Вызывает AssetsSection.AddMenuEntry("AddNewCategory", LOCTEXT("AddCategoryLabel", "Add New Category"), LOCTEXT("AddCategoryTooltip", "Adds a new Category to the selected Asset"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.PlusCircle"), FUIAction(FExecuteAction::CreateRaw(Outliner, &FVariablesOutlinerMode::AddCategory, MenuContext->WeakEditorDatas[0])))
```

<a id="sym-341515"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 84 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0202(UToolMenu* InMenu)
```

Лямбда AST · строки 84–103

```
83 Захват лямбды — []
85 Объявляет — const UAssetEditorToolkitMenuContext* EditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>();
86 Объявляет — const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
87 Объявляет — const UVariablesOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>();
88 Если (EditorContext == nullptr || OutlinerContext == nullptr || MenuContext == nullptr)
90   Завершает вызов без значения
93 Объявляет — FToolMenuSection& VariablesSection = InMenu->AddSection("Variables", LOCTEXT("VariablesSectionLabel", "Variables"));
98 Вызывает PopulateNewVariableToolMenuEntries(InMenu, false)
100 Объявляет — FToolMenuEntry& Entry = VariablesSection.AddMenuEntryWithCommandList(FVariablesOutlinerCommands::Get().CreateSharedVariablesAssets, OutlinerContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FUAFStyle::Get().GetStyleSetName(), "ClassIcon.AnimNextSharedVariables"));
101 Записывает в Entry.InsertPosition значение FToolMenuInsert("AddNewVariable", EToolMenuInsertType::After)
```

<a id="sym-341516"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 110 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus::__anone93f844f0302(UToolMenu* InMenu)
```

Лямбда AST · строки 110–129

```
109 Захват лямбды — [this]
111 Объявляет — const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
112 Объявляет — const UVariablesOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>();
113 Если (MenuContext == nullptr)
115   Завершает вызов без значения
118 Объявляет — TSharedPtr<SCommonOutliner> SharedOutliner = OutlinerContext->WeakOutliner.Pin();
119 Если (SharedOutliner.IsValid() && OutlinerContext->WeakEditorDatas.Num() == 1)
121   Объявляет — FToolMenuSection& AssetSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetSectionLabel", "Asset"));
123   Объявляет — const FVariablesOutlinerMode* Outliner = static_cast<const FVariablesOutlinerMode*>(SharedOutliner->GetMode());
124   Вызывает AssetSection.AddMenuEntry("AddNewCategory", LOCTEXT("AddCategoryLabel", "Add New Category"), LOCTEXT("AddCategoryTooltip", "Adds a new Category to the selected Asset"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.PlusCircle"), FUIAction(FExecuteAction::CreateRaw(Outliner, &FVariablesOutlinerMode::AddCategory, OutlinerContext->WeakEditorDatas[0])))
128 Вызывает PopulateNewVariableToolMenuEntries(InMenu, false)
```

<a id="sym-341517"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 134 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

AST · строки 134–155

```
136 Вызывает FCommonOutlinerMode::InitToolMenuContext(InOutContext)
138 Объявляет — UVariablesOutlinerItemMenuContext* MenuContext = NewObject<UVariablesOutlinerItemMenuContext>();
139 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = GetOutliner()->GetSelectedItems();
140 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
142   Если (const FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>())
144     Объявляет — UUAFRigVMAssetEntry* Entry = EntryItem->WeakEntry.Get();
145     Если (Entry == nullptr)
147       Переходит к следующей итерации — continue;
150     Вызывает MenuContext->WeakEntries.Add(Entry)
154 Вызывает InOutContext.AddObject(MenuContext)
```

<a id="sym-341518"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 157 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode(SCommonOutliner * InOutliner,const TSharedRef<Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

AST · строки 157–598

```
158 Инициализирует — : FCommonOutlinerMode(InOutliner, InWorkspaceEditor)
160 Объявляет — static const FName MenuName("VariablesOutliner.AddVariablesMenu");
161 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
162 Если (!ToolMenus->IsMenuRegistered(MenuName))
164   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
166   Если (UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName))
168     Вызывает Menu->AddDynamicSection(TEXT("Variables"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { PopulateNewVariableToolMenuEntries(InMenu, false); }))
175 Вызывает RegisterDragDropOperationConstructor<FVariablesOutlinerEntryItem>([](const FSceneOutlinerTreeItemPtr& InItem)-> TSharedPtr<FDragDropOperation> { FVariablesOutlinerEntryItem* VariableItem = InItem->CastTo<FVariablesOutlinerEntryItem>(); check(VariableItem); if(UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(VariableItem->WeakEntry.Get())) { const UUAFSharedVariables* Asset = nullptr; if (VariableItem->WeakSharedVariablesEntry.Get()) { Asset = VariableItem->WeakSharedVariablesEntry->GetAsset(); } else { Asset = Entry->GetTypedOuter<UUAFSharedVariables>(); } if (Asset) { TSharedPtr<FAnimNextSchemaAction_Variable> Action = MakeShared<FAnimNextSchemaAction_Variable>(Entry->GetVariableName(), Asset, Entry->GetType(), FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Deferred); return FVariableDragDropOp::New(Action, StaticCastSharedRef<FVariablesOutlinerEntryItem>(VariableItem->AsShared())); } } else if (const FProperty* Property = VariableItem->PropertyPath.Get()) { if (const UObject* Owner = Property->GetOwner<UObject>()) { TSharedPtr<FAnimNextSchemaAction_Variable> Action = MakeShared<FAnimNextSchemaAction_Variable>(Property->GetFName(), Owner, FAnimNextParamType::FromProperty(Property), FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Deferred); TSharedPtr<FVariableDragDropOp> Op = FVariableDragDropOp::New(Action, StaticCastSharedRef<FVariablesOutlinerEntryItem>(VariableItem->AsShared())); return Op; } } return nullptr; })
213 Вызывает RegisterDragDropOperationParser<FVariableDragDropOp>([](FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation) { check(InDragDropOperation.IsOfType<FVariableDragDropOp>()); const FVariableDragDropOp& VariableDragDropOp = static_cast<const FVariableDragDropOp&>(InDragDropOperation); OutPayload.DraggedItems.Add(VariableDragDropOp.WeakItem.Pin()); })
221 Вызывает RegisterDragDropOperator<FVariablesOutlinerEntryItem, FOutlinerCategoryItem, FVariableDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation); const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>(); if (VariableDropOp->WeakItem.IsValid()) { TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (DropVariableItem->HasStructOwner()) { const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries"); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); return FReply::Handled(); } if (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get()) { const FText OtherVariableNameText = FText::FromName(VariableEntry->GetVariableName()); const FText ThisVariableCategoryText = FText::FromString(DragOverItem->GetDisplayString()); const UUAFRigVMAssetEditorData* VariableEditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>(); const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get()); if (VariableEditorData == CategoryEditorData) { if (VariableEntry->GetVariableCategory() == DragOverItem->CategoryPath) { const FText FormattedMessage = FText::Format(LOCTEXT("VariableAlreadyPartOfCategoryFormat", "{0} is already part of Category {1}"), OtherVariableNameText, ThisVariableCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage); } else if (!VariableEntry->GetVariableCategory().IsEmpty()) { const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryFormat", "Moving {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { const FText FormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } } else { const FText ThisAssetText = FText::FromString(DragOverItem->GetDisplayString()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryAndAssetFormat", "Moving {0} to Category {1} in {2}"), OtherVariableNameText, ThisVariableCategoryText, ThisAssetText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } return FReply::Handled(); } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation); const FOutlinerCategoryItem* DroppedOnCategory = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>(); TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (DropVariableItem.IsValid()) { if (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get()) { UUAFRigVMAsset* VariableAsset = VariableEntry->GetTypedOuter<UUAFRigVMAsset>(); UUAFRigVMAsset* CategoryAsset = DroppedOnCategory->WeakOwner.Get(); if (CategoryAsset) { const FText OtherVariableNameText = FText::FromName(VariableEntry->GetVariableName()); const FText ThisVariableCategoryText = FText::FromString(DroppedOnCategory->GetDisplayString()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryFormat", "Moving {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText); FScopedTransaction Transaction(FormattedMessage); UAnimNextVariableEntry* NewVariableEntry = VariableEntry; if (VariableAsset != CategoryAsset) { const FName VariableEntryName = VariableEntry->GetVariableName(); UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, CategoryAsset, true, true); NewVariableEntry = Cast<UAnimNextVariableEntry>(UncookedOnly::FUtils::GetEditorData(CategoryAsset)->FindEntry(VariableEntryName)); } check(NewVariableEntry); // Only add if not already part of category if (NewVariableEntry->GetVariableCategory() != DroppedOnCategory->CategoryPath) { NewVariableEntry->SetVariableCategory(DroppedOnCategory->CategoryPath); } return true; } } } return false; })
324 Вызывает RegisterDragDropOperator<FVariablesOutlinerEntryItem, FVariablesOutlinerEntryItem, FVariableDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation); const FVariablesOutlinerEntryItem* DragOverItem = DragOverTreeItem.CastTo<FVariablesOutlinerEntryItem>(); TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (DragOverItem && DropVariableItem.IsValid()) { const UAnimNextVariableEntry* ThisEntry = DragOverItem->WeakEntry.Get(); if (DragOverItem->HasStructOwner() || DropVariableItem->HasStructOwner()) { const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries"); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); } else if (ThisEntry) { if (const UAnimNextVariableEntry* OtherEntry = DropVariableItem->WeakEntry.Get()) { const FText OtherVariableNameText = FText::FromName(OtherEntry->GetVariableName()); const FText OtherVariableCategoryText = FText::FromStringView(OtherEntry->GetVariableCategory()); const FText ThisVariableNameText = FText::FromName(ThisEntry->GetVariableName()); const FText ThisVariableCategoryText = FText::FromStringView(ThisEntry->GetVariableCategory()); if (ThisEntry && ThisEntry != OtherEntry) { UUAFRigVMAsset* ThisAsset = DragOverItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>(); const UUAFRigVMAsset* OtherAsset = DropVariableItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>(); if (ThisAsset && ThisAsset == OtherAsset) { if (ThisEntry->GetVariableCategory() != OtherEntry->GetVariableCategory()) { if (ThisEntry->GetVariableCategory().IsEmpty()) { // Remove from category const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableToCategoryFormat", "Remove {0} from Category {1}"), OtherVariableNameText, OtherVariableCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { // Add to category const FText FormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } } else { // Reorder const FText FormattedMessage = FText::Format(LOCTEXT("ReorderVariableFormat", "Reorder {0} before {1}"), OtherVariableNameText, ThisVariableNameText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } } else if (ThisAsset) { const FText VariableNameText = FText::FromName(OtherEntry->GetVariableName()); const FText AssetNameText = FText::FromName(ThisAsset->GetFName()); // [TODO] should we only allow move variables "up" the asset chain? If so validate that according to the workspace export chain, that VariableOuter is a child of Asset const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormat", "Move {0} to {1}"), VariableNameText, AssetNameText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } } else { // Reorder const FText FormattedMessage = LOCTEXT("ReorderSelfVariableLabel", "Cannot Reorder Variable before itself"); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); } } } return FReply::Handled(); } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation); const FVariablesOutlinerEntryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FVariablesOutlinerEntryItem>(); TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (DroppedOnItem) { const UAnimNextVariableEntry* ThisEntry = DroppedOnItem->WeakEntry.Get(); TSharedPtr<FVariablesOutlinerEntryItem> EntryItem = VariableDropOp->WeakItem.Pin(); if (ThisEntry && EntryItem.IsValid()) { if (UAnimNextVariableEntry* OtherEntry = EntryItem->WeakEntry.Get()) { const FText OtherVariableNameText = FText::FromName(OtherEntry->GetVariableName()); const FText OtherVariableCategoryText = FText::FromStringView(OtherEntry->GetVariableCategory()); const FText ThisVariableNameText = FText::FromName(ThisEntry->GetVariableName()); const FText ThisVariableCategoryText = FText::FromStringView(ThisEntry->GetVariableCategory()); if (ThisEntry && ThisEntry != OtherEntry) { UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>(); const UUAFRigVMAsset* OtherAsset = EntryItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>(); if (ThisAsset && ThisAsset == OtherAsset) { UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get(); const UAnimNextVariableEntry* ThisVariableEntry = DroppedOnItem->WeakEntry.Get(); if (VariableEntry && ThisVariableEntry) { if (ThisEntry->GetVariableCategory() != OtherEntry->GetVariableCategory()) { UUAFRigVMAssetEditorData* VariableEditorData = OtherEntry->GetTypedOuter<UUAFRigVMAssetEditorData>(); UUAFRigVMAssetEditorData* ThisEditorData = ThisEntry->GetTypedOuter<UUAFRigVMAssetEditorData>(); if (VariableEditorData && ThisEditorData) { if (VariableEditorData == ThisEditorData) { // Add or remove to category of this variable entry const bool bRemovingFromCategory = ThisEntry->GetVariableCategory().IsEmpty(); const FText AddFormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText); const FText RemoveFormattedMessage = FText::Format(LOCTEXT("RemoveVariableToCategoryFormat", "Remove {0} from Category {1}"), OtherVariableNameText, OtherVariableCategoryText); FScopedTransaction Transaction(bRemovingFromCategory ? RemoveFormattedMessage : AddFormattedMessage); OtherEntry->SetVariableCategory(ThisEntry->GetVariableCategory(), true); // Also reorder variables such that dropped item is above dropped-on item VariableEditorData->ReorderVariable(VariableEntry, ThisVariableEntry); return true; } } } else { const FText FormattedMessage = FText::Format(LOCTEXT("ReorderVariableFormat", "Reorder {0} before {1}"), OtherVariableNameText, ThisVariableNameText); FScopedTransaction Transaction(FormattedMessage); UUAFRigVMAssetEditorData* VariableEditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>(); UUAFRigVMAssetEditorData* ThisEditorData = ThisVariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>(); if (VariableEditorData && VariableEditorData == ThisEditorData) { VariableEditorData->ReorderVariable(VariableEntry, ThisVariableEntry); return true; } } } } else if (ThisAsset) { if (UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get()) { const FText VariableNameText = FText::FromName(OtherEntry->GetVariableName()); const FText AssetNameText = FText::FromName(ThisAsset->GetFName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormatTransaction", "Moving {0} to {1}"), VariableNameText, AssetNameText); FScopedTransaction Transaction(FormattedMessage); UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, ThisAsset, true, true); return true; } } } } } } return false; })
492 Вызывает RegisterDragDropOperator<FVariablesOutlinerEntryItem, FVariablesOutlinerStructSharedVariablesItem, FVariableDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries"); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); return FReply::Handled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation){ return false; } )
501 Вызывает RegisterDragDropOperator<FVariablesOutlinerEntryItem, FOutlinerAssetItem, FVariableDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (DropVariableItem->HasStructOwner()) { const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries"); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); return FReply::Handled(); } if (const UUAFRigVMAsset* Asset = DragOverItem->SoftAsset.Get()) { if (DropVariableItem.IsValid()) { if (const UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get()) { const FText VariableNameText = FText::FromName(VariableEntry->GetVariableName()); const FText AssetNameText = FText::FromName(Asset->GetFName()); const UUAFRigVMAsset* VariableOuter = VariableEntry->GetTypedOuter<UUAFRigVMAsset>(); if (VariableOuter != Asset) { // [TODO] should we only allow move variables "up" the asset chain? If so validate that according to the workspace export chain, that VariableOuter is a child of Asset const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormat", "Move {0} to {1}"), VariableNameText, AssetNameText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { const FStringView CategoryPath = VariableEntry->GetVariableCategory(); if (CategoryPath.IsEmpty()) { const FText FormattedMessage = FText::Format(LOCTEXT("VariableAlreadyPartOfAssetFormat", "{0} is already part of {1}"), VariableNameText, AssetNameText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage); } else { const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableFromCategoryFormat", "Removing {0} from Category {1}"), VariableNameText, FText::FromStringView(CategoryPath)); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } } return FReply::Handled(); } } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { if (DragDropOperation->IsOfType<FVariableDragDropOp>() && DroppedOnTreeItem.IsA<FOutlinerAssetItem>()) { TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin(); if (UUAFRigVMAsset* Asset = DroppedOnItem->SoftAsset.Get()) { if (DropVariableItem.IsValid()) { if (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get()) { const UUAFRigVMAsset* VariableOuter = VariableEntry->GetTypedOuter<UUAFRigVMAsset>(); const FText VariableNameText = FText::FromName(VariableEntry->GetVariableName()); if (VariableOuter != Asset) { const FText AssetNameText = FText::FromName(Asset->GetFName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormatTransaction", "Moving {0} to {1}"), VariableNameText, AssetNameText); FScopedTransaction Transaction(FormattedMessage); UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, Asset, true, true); return true; } else { const FStringView CategoryPath = VariableEntry->GetVariableCategory(); if (!CategoryPath.IsEmpty()) { const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableFromCategoryFormat", "Removing {0} from Category {1}"), VariableNameText, FText::FromStringView(CategoryPath)); FScopedTransaction Transaction(FormattedMessage); VariableEntry->SetVariableCategory(TEXT("")); return true; } } } } } } return false; })
```

<a id="sym-341519"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 169 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0402(UToolMenu* InMenu)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — []
170 Вызывает PopulateNewVariableToolMenuEntries(InMenu, false)
```

<a id="sym-341520"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 176 · function

```
TSharedPtr<FDragDropOperation> UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0502(const FSceneOutlinerTreeItemPtr& InItem)
```

Лямбда AST · строки 176–211

```
175 Захват лямбды — []
177 Объявляет — FVariablesOutlinerEntryItem* VariableItem = InItem->CastTo<FVariablesOutlinerEntryItem>();
178 Вызывает check(VariableItem)
180 Если (UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(VariableItem->WeakEntry.Get()))
182   Объявляет — const UUAFSharedVariables* Asset = nullptr;
183   Если (VariableItem->WeakSharedVariablesEntry.Get())
185     Записывает в Asset значение VariableItem->WeakSharedVariablesEntry->GetAsset()
187   Иначе
189     Записывает в Asset значение Entry->GetTypedOuter<UUAFSharedVariables>()
192   Если (Asset)
194     Объявляет — TSharedPtr<FAnimNextSchemaAction_Variable> Action = MakeShared<FAnimNextSchemaAction_Variable>(Entry->GetVariableName(), Asset, Entry->GetType(), FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Deferred);
196     Возвращает FVariableDragDropOp::New(Action, StaticCastSharedRef<FVariablesOutlinerEntryItem>(VariableItem->AsShared()))
199 Иначе
199   Если (const FProperty* Property = VariableItem->PropertyPath.Get())
201     Если (const UObject* Owner = Property->GetOwner<UObject>())
203       Объявляет — TSharedPtr<FAnimNextSchemaAction_Variable> Action = MakeShared<FAnimNextSchemaAction_Variable>(Property->GetFName(), Owner, FAnimNextParamType::FromProperty(Property), FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Deferred);
205       Объявляет — TSharedPtr<FVariableDragDropOp> Op = FVariableDragDropOp::New(Action, StaticCastSharedRef<FVariablesOutlinerEntryItem>(VariableItem->AsShared()));
206       Возвращает Op
210 Возвращает nullptr
```

<a id="sym-341521"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 214 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0602(FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation)
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — []
215 Вызывает check(InDragDropOperation.IsOfType<FVariableDragDropOp>())
216 Объявляет — const FVariableDragDropOp& VariableDragDropOp = static_cast<const FVariableDragDropOp&>(InDragDropOperation);
218 Вызывает OutPayload.DraggedItems.Add(VariableDragDropOp.WeakItem.Pin())
```

<a id="sym-341522"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 222 · function

```
FReply UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0702(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 222–278

```
221 Захват лямбды — []
223 Объявляет — TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation);
224 Объявляет — const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>();
226 Если (VariableDropOp->WeakItem.IsValid())
228   Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
230   Если (DropVariableItem->HasStructOwner())
232     Объявляет — const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries");
233     Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
235     Возвращает FReply::Handled()
238   Если (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get())
240     Объявляет — const FText OtherVariableNameText = FText::FromName(VariableEntry->GetVariableName());
241     Объявляет — const FText ThisVariableCategoryText = FText::FromString(DragOverItem->GetDisplayString());
243     Объявляет — const UUAFRigVMAssetEditorData* VariableEditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
244     Объявляет — const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get());
246     Если (VariableEditorData == CategoryEditorData)
248       Если (VariableEntry->GetVariableCategory() == DragOverItem->CategoryPath)
250         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("VariableAlreadyPartOfCategoryFormat", "{0} is already part of Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
252         Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage)
254       Иначе
254         Если (!VariableEntry->GetVariableCategory().IsEmpty())
256           Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryFormat", "Moving {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
257           Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
259         Иначе
261           Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
262           Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
265     Иначе
267       Объявляет — const FText ThisAssetText = FText::FromString(DragOverItem->GetDisplayString());
268       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryAndAssetFormat", "Moving {0} to Category {1} in {2}"), OtherVariableNameText, ThisVariableCategoryText, ThisAssetText);
269       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
272     Возвращает FReply::Handled()
277 Возвращает FReply::Unhandled()
```

<a id="sym-341523"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 280 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0802(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 280–322

```
279 Захват лямбды — [this]
281 Объявляет — TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation);
282 Объявляет — const FOutlinerCategoryItem* DroppedOnCategory = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>();
283 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
285 Если (DropVariableItem.IsValid())
287   Если (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get())
289     Объявляет — UUAFRigVMAsset* VariableAsset = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
290     Объявляет — UUAFRigVMAsset* CategoryAsset = DroppedOnCategory->WeakOwner.Get();
292     Если (CategoryAsset)
294       Объявляет — const FText OtherVariableNameText = FText::FromName(VariableEntry->GetVariableName());
295       Объявляет — const FText ThisVariableCategoryText = FText::FromString(DroppedOnCategory->GetDisplayString());
296       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToCategoryFormat", "Moving {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
297       Объявляет — FScopedTransaction Transaction(FormattedMessage);
299       Объявляет — UAnimNextVariableEntry* NewVariableEntry = VariableEntry;
301       Если (VariableAsset != CategoryAsset)
303         Объявляет — const FName VariableEntryName = VariableEntry->GetVariableName();
304         Вызывает UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, CategoryAsset, true, true)
305         Записывает в NewVariableEntry значение Cast<UAnimNextVariableEntry>(UncookedOnly::FUtils::GetEditorData(CategoryAsset)->FindEntry(VariableEntryName))
308       Вызывает check(NewVariableEntry)
311       Если (NewVariableEntry->GetVariableCategory() != DroppedOnCategory->CategoryPath)
313         Вызывает NewVariableEntry->SetVariableCategory(DroppedOnCategory->CategoryPath)
316       Возвращает true
321 Возвращает false
```

<a id="sym-341524"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 325 · function

```
FReply UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0902(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 325–400

```
324 Захват лямбды — []
326 Объявляет — TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation);
327 Объявляет — const FVariablesOutlinerEntryItem* DragOverItem = DragOverTreeItem.CastTo<FVariablesOutlinerEntryItem>();
328 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
330 Если (DragOverItem && DropVariableItem.IsValid())
332   Объявляет — const UAnimNextVariableEntry* ThisEntry = DragOverItem->WeakEntry.Get();
334   Если (DragOverItem->HasStructOwner() || DropVariableItem->HasStructOwner())
336     Объявляет — const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries");
337     Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
339   Иначе
339     Если (ThisEntry)
341       Если (const UAnimNextVariableEntry* OtherEntry = DropVariableItem->WeakEntry.Get())
343         Объявляет — const FText OtherVariableNameText = FText::FromName(OtherEntry->GetVariableName());
344         Объявляет — const FText OtherVariableCategoryText = FText::FromStringView(OtherEntry->GetVariableCategory());
345         Объявляет — const FText ThisVariableNameText = FText::FromName(ThisEntry->GetVariableName());
346         Объявляет — const FText ThisVariableCategoryText = FText::FromStringView(ThisEntry->GetVariableCategory());
348         Если (ThisEntry && ThisEntry != OtherEntry)
350           Объявляет — UUAFRigVMAsset* ThisAsset = DragOverItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>();
351           Объявляет — const UUAFRigVMAsset* OtherAsset = DropVariableItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>();
352           Если (ThisAsset && ThisAsset == OtherAsset)
354             Если (ThisEntry->GetVariableCategory() != OtherEntry->GetVariableCategory())
356               Если (ThisEntry->GetVariableCategory().IsEmpty())
359                 Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableToCategoryFormat", "Remove {0} from Category {1}"), OtherVariableNameText, OtherVariableCategoryText);
360                 Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
362               Иначе
365                 Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
366                 Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
369             Иначе
372               Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("ReorderVariableFormat", "Reorder {0} before {1}"), OtherVariableNameText, ThisVariableNameText);
373               Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
376           Иначе
376             Если (ThisAsset)
378               Объявляет — const FText VariableNameText = FText::FromName(OtherEntry->GetVariableName());
379               Объявляет — const FText AssetNameText = FText::FromName(ThisAsset->GetFName());
382               Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormat", "Move {0} to {1}"), VariableNameText, AssetNameText);
384               Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
387         Иначе
390           Объявляет — const FText FormattedMessage = LOCTEXT("ReorderSelfVariableLabel", "Cannot Reorder Variable before itself");
391           Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
396   Возвращает FReply::Handled()
399 Возвращает FReply::Unhandled()
```

<a id="sym-341525"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 402 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0a02(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 402–490

```
401 Захват лямбды — [this]
403 Объявляет — TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation);
404 Объявляет — const FVariablesOutlinerEntryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FVariablesOutlinerEntryItem>();
405 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
407 Если (DroppedOnItem)
409   Объявляет — const UAnimNextVariableEntry* ThisEntry = DroppedOnItem->WeakEntry.Get();
410   Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> EntryItem = VariableDropOp->WeakItem.Pin();
412   Если (ThisEntry && EntryItem.IsValid())
414     Если (UAnimNextVariableEntry* OtherEntry = EntryItem->WeakEntry.Get())
416       Объявляет — const FText OtherVariableNameText = FText::FromName(OtherEntry->GetVariableName());
417       Объявляет — const FText OtherVariableCategoryText = FText::FromStringView(OtherEntry->GetVariableCategory());
418       Объявляет — const FText ThisVariableNameText = FText::FromName(ThisEntry->GetVariableName());
419       Объявляет — const FText ThisVariableCategoryText = FText::FromStringView(ThisEntry->GetVariableCategory());
421       Если (ThisEntry && ThisEntry != OtherEntry)
423         Объявляет — UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>();
424         Объявляет — const UUAFRigVMAsset* OtherAsset = EntryItem->WeakEntry.Get()->GetTypedOuter<UUAFRigVMAsset>();
425         Если (ThisAsset && ThisAsset == OtherAsset)
427           Объявляет — UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get();
428           Объявляет — const UAnimNextVariableEntry* ThisVariableEntry = DroppedOnItem->WeakEntry.Get();
430           Если (VariableEntry && ThisVariableEntry)
432             Если (ThisEntry->GetVariableCategory() != OtherEntry->GetVariableCategory())
434               Объявляет — UUAFRigVMAssetEditorData* VariableEditorData = OtherEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
435               Объявляет — UUAFRigVMAssetEditorData* ThisEditorData = ThisEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
436               Если (VariableEditorData && ThisEditorData)
438                 Если (VariableEditorData == ThisEditorData)
441                   Объявляет — const bool bRemovingFromCategory = ThisEntry->GetVariableCategory().IsEmpty();
443                   Объявляет — const FText AddFormattedMessage = FText::Format(LOCTEXT("AddVariableToCategoryFormat", "Add {0} to Category {1}"), OtherVariableNameText, ThisVariableCategoryText);
444                   Объявляет — const FText RemoveFormattedMessage = FText::Format(LOCTEXT("RemoveVariableToCategoryFormat", "Remove {0} from Category {1}"), OtherVariableNameText, OtherVariableCategoryText);
446                   Объявляет — FScopedTransaction Transaction(bRemovingFromCategory ? RemoveFormattedMessage : AddFormattedMessage);
447                   Вызывает OtherEntry->SetVariableCategory(ThisEntry->GetVariableCategory(), true)
449                   Вызывает VariableEditorData->ReorderVariable(VariableEntry, ThisVariableEntry)
451                   Возвращает true
455             Иначе
457               Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("ReorderVariableFormat", "Reorder {0} before {1}"), OtherVariableNameText, ThisVariableNameText);
458               Объявляет — FScopedTransaction Transaction(FormattedMessage);
460               Объявляет — UUAFRigVMAssetEditorData* VariableEditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
461               Объявляет — UUAFRigVMAssetEditorData* ThisEditorData = ThisVariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
462               Если (VariableEditorData && VariableEditorData == ThisEditorData)
464                 Вызывает VariableEditorData->ReorderVariable(VariableEntry, ThisVariableEntry)
465                 Возвращает true
470         Иначе
470           Если (ThisAsset)
472             Если (UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get())
474               Объявляет — const FText VariableNameText = FText::FromName(OtherEntry->GetVariableName());
475               Объявляет — const FText AssetNameText = FText::FromName(ThisAsset->GetFName());
477               Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormatTransaction", "Moving {0} to {1}"), VariableNameText, AssetNameText);
478               Объявляет — FScopedTransaction Transaction(FormattedMessage);
479               Вызывает UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, ThisAsset, true, true)
481               Возвращает true
489 Возвращает false
```

<a id="sym-341526"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 493 · function

```
FReply UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0b02(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 493–497

```
492 Захват лямбды — []
494 Объявляет — const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries");
495 Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
496 Возвращает FReply::Handled()
```

<a id="sym-341527"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 498 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0c02(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [this]
498 Возвращает false
```

<a id="sym-341528"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 502 · function

```
FReply UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0d02(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 502–551

```
501 Захват лямбды — []
503 Объявляет — TSharedRef<FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<FVariableDragDropOp>(DragDropOperation);
504 Объявляет — const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>();
505 Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
507 Если (DropVariableItem->HasStructOwner())
509   Объявляет — const FText FormattedMessage = LOCTEXT("StructItemFeedback", "Cannot make changes to Struct Entries");
510   Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
511   Возвращает FReply::Handled()
514 Если (const UUAFRigVMAsset* Asset = DragOverItem->SoftAsset.Get())
516   Если (DropVariableItem.IsValid())
518     Если (const UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get())
520       Объявляет — const FText VariableNameText = FText::FromName(VariableEntry->GetVariableName());
521       Объявляет — const FText AssetNameText = FText::FromName(Asset->GetFName());
523       Объявляет — const UUAFRigVMAsset* VariableOuter = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
524       Если (VariableOuter != Asset)
527         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormat", "Move {0} to {1}"), VariableNameText, AssetNameText);
528         Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
530       Иначе
532         Объявляет — const FStringView CategoryPath = VariableEntry->GetVariableCategory();
533         Если (CategoryPath.IsEmpty())
535           Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("VariableAlreadyPartOfAssetFormat", "{0} is already part of {1}"), VariableNameText, AssetNameText);
536           Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage)
538         Иначе
540           Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableFromCategoryFormat", "Removing {0} from Category {1}"), VariableNameText, FText::FromStringView(CategoryPath));
541           Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
545       Возвращает FReply::Handled()
550 Возвращает FReply::Unhandled()
```

<a id="sym-341529"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 553 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode::__anone93f844f0e02(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 553–597

```
552 Захват лямбды — [this]
554 Если (DragDropOperation->IsOfType<FVariableDragDropOp>() && DroppedOnTreeItem.IsA<FOutlinerAssetItem>())
556   Объявляет — TSharedRef<const FVariableDragDropOp> VariableDropOp = StaticCastSharedRef<const FVariableDragDropOp>(DragDropOperation);
557   Объявляет — const FOutlinerAssetItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>();
558   Объявляет — TSharedPtr<FVariablesOutlinerEntryItem> DropVariableItem = VariableDropOp->WeakItem.Pin();
560   Если (UUAFRigVMAsset* Asset = DroppedOnItem->SoftAsset.Get())
562     Если (DropVariableItem.IsValid())
564       Если (UAnimNextVariableEntry* VariableEntry = DropVariableItem->WeakEntry.Get())
566         Объявляет — const UUAFRigVMAsset* VariableOuter = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
567         Объявляет — const FText VariableNameText = FText::FromName(VariableEntry->GetVariableName());
569         Если (VariableOuter != Asset)
571           Объявляет — const FText AssetNameText = FText::FromName(Asset->GetFName());
572           Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveVariableToAssetFormatTransaction", "Moving {0} to {1}"), VariableNameText, AssetNameText);
573           Объявляет — FScopedTransaction Transaction(FormattedMessage);
574           Вызывает UncookedOnly::FUtils::MoveVariableToAsset(VariableEntry, Asset, true, true)
576           Возвращает true
578         Иначе
580           Объявляет — const FStringView CategoryPath = VariableEntry->GetVariableCategory();
581           Если (!CategoryPath.IsEmpty())
583             Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemoveVariableFromCategoryFormat", "Removing {0} from Category {1}"), VariableNameText, FText::FromStringView(CategoryPath));
585             Объявляет — FScopedTransaction Transaction(FormattedMessage);
586             Вызывает VariableEntry->SetVariableCategory(TEXT(""))
588             Возвращает true
596 Возвращает false
```

<a id="sym-341530"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::UpdateOperationDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 600 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

AST · строки 600–620

```
602 Объявляет — TSharedPtr<FVariableDragDropOp> GraphDropOp = Event.GetOperationAs<FVariableDragDropOp>();
603 Если (GraphDropOp.IsValid())
605   Если (ValidationInfo)
607     Объявляет — const FSlateBrush* ValidHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
608     Объявляет — const FSlateBrush* InvalidSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
609     Вызывает GraphDropOp->SetSimpleFeedbackMessage(ValidationInfo->IsValid() ? ValidHoverIcon : InvalidSymbol, FLinearColor::White, ValidationInfo->ValidationText)
611   Иначе
613     Вызывает GraphDropOp->HoverTargetChanged()
616   Возвращает true
619 Возвращает false
```

<a id="sym-341531"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 622 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategoryItem(TSharedPtr<FOutlinerCategoryItem> EntryItem,TSharedPtr<FOutlinerCategoryItem> BeforeItem) const
```

AST · строки 622–633

```
624 Объявляет — const UUAFRigVMAssetEditorData* ThisEditorData = UncookedOnly::FUtils::GetEditorData(EntryItem->WeakOwner.Get());
625 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(BeforeItem->WeakOwner.Get());
626 Если (EditorData && ThisEditorData)
628   Если (EditorData == ThisEditorData)
630     Вызывает EditorData->ReorderCategory(EntryItem->CategoryPath, BeforeItem->CategoryPath)
```

<a id="sym-341532"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 635 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategory(const FString & CategoryPath,const FString & BeforeCategoryPath,UUAFRigVMAsset * Asset) const
```

AST · строки 635–641

```
637 Если (UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset))
639   Вызывает EditorData->ReorderCategory(CategoryPath, BeforeCategoryPath)
```

<a id="sym-341533"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 643 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset(const FString & CategoryPath,UUAFRigVMAsset * FromAsset,UUAFRigVMAsset * ToAsset) const
```

AST · строки 643–687

```
645 Объявляет — UUAFRigVMAssetEditorData* ThisEditorData = UncookedOnly::FUtils::GetEditorData(FromAsset);
646 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(ToAsset);
648 Объявляет — UE::UAF::UncookedOnly::FCompilationScope CompilerResults(LOCTEXT("MoveCategoryToAsset", "Move Category To Asset"), MakeConstArrayView({ FromAsset, ToAsset }));
650 Объявляет — TArray<FString> CategoriesToMove;
651 Вызывает Algo::TransformIf(ThisEditorData->VariableAndFunctionCategories, CategoriesToMove, [&CategoryPath](const FString& CategoryName) { return CategoryName.StartsWith(CategoryPath); }, [](const FString& CategoryName) { return CategoryName; })
660 Объявляет — TArray<UAnimNextVariableEntry*> EntriesToMove;
661 Вызывает ThisEditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&EntriesToMove, &CategoriesToMove](UAnimNextVariableEntry* Entry) { if (CategoriesToMove.Contains(Entry->GetVariableCategory())) { EntriesToMove.Add(Entry); } return true; })
671 Перебор — for (const FString& CategoryName : CategoriesToMove)
673   Вызывает EditorData->AddCategory(CategoryName)
674   Вызывает ThisEditorData->RemoveCategory(CategoryName)
677 Если (EntriesToMove.Num())
679   Перебор — for (UAnimNextVariableEntry* ToMoveEntry : EntriesToMove)
681     Если (UAnimNextVariableEntry* NewEntry = UncookedOnly::FUtils::MoveVariableToAsset(ToMoveEntry, UncookedOnly::FUtils::GetAsset(EditorData)))
683       Вызывает NewEntry->SetVariableCategory(ToMoveEntry->GetVariableCategory())
```

<a id="sym-341534"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 652 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f0f02(const FString& CategoryName)
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — [&CategoryPath]
653 Возвращает CategoryName.StartsWith(CategoryPath)
```

<a id="sym-341535"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 656 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f1002(const FString& CategoryName)
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — []
657 Возвращает CategoryName
```

<a id="sym-341536"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f1102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 662 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset::__anone93f844f1102(UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 662–669

```
661 Захват лямбды — [&EntriesToMove, &CategoriesToMove]
663 Если (CategoriesToMove.Contains(Entry->GetVariableCategory()))
665   Вызывает EntriesToMove.Add(Entry)
668 Возвращает true
```

<a id="sym-341537"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 689 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Rebuild()
```

AST · строки 689–692

```
691 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-341538"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::HandleItemSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 694 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::HandleItemSelection(const FSceneOutlinerItemSelection & Selection) const
```

AST · строки 694–715

```
696 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
698   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
699   Вызывает Selection.Get(SelectedItems)
700   Объявляет — TArray<UObject*> EntriesToShow;
701   Вызывает EntriesToShow.Reserve(SelectedItems.Num())
702   Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
704     Если (FVariablesOutlinerEntryItem* VariablesItem = Item->CastTo<FVariablesOutlinerEntryItem>())
706       Если (UAnimNextVariableEntry* VariableEntry = VariablesItem->WeakEntry.Get())
708         Вызывает EntriesToShow.Add(VariableEntry)
713   Вызывает WorkspaceEditor->SetDetailsObjects(EntriesToShow)
```

<a id="sym-341539"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 717 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 717–733

```
719 Если (const FVariablesOutlinerEntryItem* EntryItem = Item.CastTo<FVariablesOutlinerEntryItem>())
721   Возвращает !EntryItem->HasStructOwner()
723 Иначе
723   Если (Item.IsA<FOutlinerAssetItem>())
725     Возвращает true
727   Иначе
727     Если (Item.IsA<FVariablesOutlinerCategoryItem>())
729       Возвращает true
732 Возвращает false
```

<a id="sym-341540"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 735 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 735–746

```
737 Вызывает FCommonOutlinerMode::BindCommands(OutCommandList)
739 Вызывает CommandList->MapAction( FVariablesOutlinerCommands::Get().CreateSharedVariablesAssets, FExecuteAction::CreateRaw(this, &FVariablesOutlinerMode::CreateSharedVariablesAssets), FCanExecuteAction::CreateRaw(this, &FVariablesOutlinerMode::CanCreateSharedVariablesAssets), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FVariablesOutlinerMode::CanCreateSharedVariablesAssets) )
```

<a id="sym-341541"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CreateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 748 · function

```
TUniquePtr<ISceneOutlinerHierarchy> UE::UAF::Editor::FVariablesOutlinerMode::CreateHierarchy()
```

AST · строки 748–751

```
750 Возвращает MakeUnique<FVariablesOutlinerHierarchy>(this)
```

<a id="sym-341542"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 753 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Rename() const
```

AST · строки 753–766

```
755 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
756 Если (Selection.Num() == 1)
758   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
760   Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
762     Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
763     Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-341543"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 768 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanRename() const
```

AST · строки 768–777

```
770 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
771 Если (Selection.Num() == 1)
773   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
774   Возвращает ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()
776 Возвращает false
```

<a id="sym-341544"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 779 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Delete() const
```

AST · строки 779–854

```
781 Объявляет — int32 NumEntries = 0;
782 Объявляет — TMap<UUAFRigVMAssetEditorData*, TArray<UUAFRigVMAssetEntry*>> EntriesToDeletePerAsset;
784 Объявляет — TMap<UUAFRigVMAssetEditorData*, TArray<FString>> CategoryPathsToDeletePerAsset;
786 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
787 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
789   Если (const FVariablesOutlinerEntryItem* VariablesItem = Item->CastTo<FVariablesOutlinerEntryItem>())
791     Если (!VariablesItem->HasStructOwner())
793       Объявляет — UAnimNextVariableEntry* VariableEntry = VariablesItem->WeakEntry.Get();
794       Объявляет — const UUAFSharedVariablesEntry* SharedVariablesEntry = VariablesItem->WeakSharedVariablesEntry.Get();
795       Если (VariableEntry == nullptr || SharedVariablesEntry != nullptr)
797         Переходит к следующей итерации — continue;
800       Объявляет — UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>();
801       Если (EditorData == nullptr)
803         Переходит к следующей итерации — continue;
806       Объявляет — TArray<UUAFRigVMAssetEntry*>& EntriesToDelete = EntriesToDeletePerAsset.FindOrAdd(EditorData);
807       Вызывает EntriesToDelete.Add(VariableEntry)
808       Операция — NumEntries++
811   Иначе
811     Если (const FVariablesOutlinerCategoryItem* CategoryItem = Item->CastTo<FVariablesOutlinerCategoryItem>())
813       Если (UUAFRigVMAsset* Asset = CategoryItem->WeakOwner.Get())
815         Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset);
816         Вызывает CategoryPathsToDeletePerAsset.FindOrAdd(EditorData).Add(CategoryItem->CategoryPath)
817         Операция — NumEntries++
819         Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([CategoryPath = CategoryItem->CategoryPath, EditorData, &EntriesToDeletePerAsset, &NumEntries, &CategoryPathsToDeletePerAsset](UAnimNextVariableEntry* Entry) { if (Entry->GetVariableCategory().StartsWith(CategoryPath)) { CategoryPathsToDeletePerAsset.FindOrAdd(EditorData).AddUnique(Entry->GetVariableCategory().GetData()); EntriesToDeletePerAsset.FindOrAdd(EditorData).Add(Entry); NumEntries++; } return true; })
834 Если (EntriesToDeletePerAsset.Num() || CategoryPathsToDeletePerAsset.Num())
837   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteVariablesFormat", "Delete {0}|plural(one=item, other=items)"), NumEntries));
838   Перебор — for(const TPair<UUAFRigVMAssetEditorData*, TArray<UUAFRigVMAssetEntry*>>& EntriesPair : EntriesToDeletePerAsset)
840     Перебор — for (UUAFRigVMAssetEntry* Entry : EntriesPair.Value)
842       Вызывает UncookedOnly::FUtils::DeleteVariable(CastChecked<UAnimNextVariableEntry>(Entry), true, true)
846   Перебор — for(const TPair<UUAFRigVMAssetEditorData*, TArray<FString>>& CategoriesPair : CategoryPathsToDeletePerAsset)
848     Перебор — for (const FString& CategoryPath : CategoriesPair.Value)
850       Вызывает CategoriesPair.Key->RemoveCategory(CategoryPath)
```

<a id="sym-341545"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Delete::__anone93f844f1202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 820 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Delete::__anone93f844f1202(UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 820–829

```
819 Захват лямбды — [CategoryPath = CategoryItem->CategoryPath, EditorData, &EntriesToDeletePerAsset, &NumEntries, &CategoryPathsToDeletePerAsset]
821 Если (Entry->GetVariableCategory().StartsWith(CategoryPath))
823   Вызывает CategoryPathsToDeletePerAsset.FindOrAdd(EditorData).AddUnique(Entry->GetVariableCategory().GetData())
824   Вызывает EntriesToDeletePerAsset.FindOrAdd(EditorData).Add(Entry)
825   Операция — NumEntries++
828 Возвращает true
```

<a id="sym-341546"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 856 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanDelete() const
```

AST · строки 856–878

```
858 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
860 Объявляет — bool bCanDelete = false;
861 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
863   Если (const FVariablesOutlinerEntryItem* VariablesItem = Item->CastTo<FVariablesOutlinerEntryItem>())
865     Если (!VariablesItem->HasStructOwner())
867       Записывает в bCanDelete значение true
871   Если (const FVariablesOutlinerCategoryItem* CategoryItem = Item->CastTo<FVariablesOutlinerCategoryItem>())
873     Записывает в bCanDelete значение true
877 Возвращает bCanDelete
```

<a id="sym-341547"></a>

## UE::UAF::Editor::RecursivelyFindVariableItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 880 · function

```
bool UE::UAF::Editor::RecursivelyFindVariableItem(const FVariablesOutlinerCategoryItem & Category)
```

AST · строки 880–903

```
882 Объявляет — const TSet<TWeakPtr<ISceneOutlinerTreeItem>>& Children = Category.GetChildren();
883 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildItem : Children)
885   Если (TSharedPtr<ISceneOutlinerTreeItem> SharedChild = ChildItem.Pin())
887     Если (SharedChild->IsA<FVariablesOutlinerEntryItem>())
889       Возвращает true
892     Если (FVariablesOutlinerCategoryItem* ChildCategoryItem = SharedChild->CastTo<FVariablesOutlinerCategoryItem>())
894       Если (RecursivelyFindVariableItem(*ChildCategoryItem))
896         Возвращает true
902 Возвращает false
```

<a id="sym-341548"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCopy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 905 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCopy() const
```

AST · строки 905–931

```
912 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
913 Объявляет — const bool bSelectionContainsVariable = Selection.Has<FVariablesOutlinerEntryItem>();
914 Объявляет — const bool bSelectionContainsCategory = Selection.Has<FVariablesOutlinerCategoryItem>();
915 Объявляет — const bool bSelectedCategoryContainsVariables = bSelectionContainsCategory && [&Selection]()-> bool { bool bContainsVariable = false; Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&bContainsVariable](const FVariablesOutlinerCategoryItem& Category) { bContainsVariable |= RecursivelyFindVariableItem(Category); return !bContainsVariable; }); return bContainsVariable; }();
927 Объявляет — const bool bSelectionContainsAssetItem = Selection.Has<FOutlinerAssetItem>();
928 Объявляет — const bool bSelectionContainsStructItem = Selection.Has<FVariablesOutlinerStructSharedVariablesItem>();
930 Возвращает !bSelectionContainsAssetItem && !bSelectionContainsStructItem && (bSelectionContainsVariable || (bSelectionContainsCategory && bSelectedCategoryContainsVariables))
```

<a id="sym-341549"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCopy::__anone93f844f1302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 916 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCopy::__anone93f844f1302()
```

Лямбда AST · строки 916–925

```
915 Захват лямбды — [&Selection]
917 Объявляет — bool bContainsVariable = false;
918 Вызывает Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&bContainsVariable](const FVariablesOutlinerCategoryItem& Category) { bContainsVariable |= RecursivelyFindVariableItem(Category); return !bContainsVariable; })
924 Возвращает bContainsVariable
```

<a id="sym-341550"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCopy::__anone93f844f1302::__anone93f844f1402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 919 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CanCopy::__anone93f844f1302::__anone93f844f1402(const FVariablesOutlinerCategoryItem& Category)
```

Лямбда AST · строки 919–922

```
918 Захват лямбды — [&bContainsVariable]
920 Обновляет bContainsVariable операцией |= с RecursivelyFindVariableItem(Category)
921 Возвращает !bContainsVariable
```

<a id="sym-341551"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 933 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Copy() const
```

AST · строки 933–1023

```
935 Объявляет — FVariablesOutlinerClipboardData ClipboardData;
937 Объявляет — auto CopyVariableEntry = [&ClipboardData](const UAnimNextVariableEntry* Entry, const UUAFRigVMAssetEditorData* EditorData) { FVariableClipboardData VariableData; VariableData.SoftSourceObjectPath = EditorData; VariableData.ParameterName = Entry->GetVariableName(); VariableData.Type = Entry->GetType(); if (Entry->Binding.IsValid()) { VariableData.Binding = Entry->Binding; } VariableData.Comment = Entry->Comment; VariableData.Category = Entry->Category; VariableData.Access = Entry->GetExportAccessSpecifier(); Entry->GetDefaultValueString(VariableData.DefaultValue); ClipboardData.Variables.AddUnique(VariableData); };
957 Объявляет — auto CopyStructProperty = [&ClipboardData](const FProperty* Property) { if (const UScriptStruct* Struct = Property->GetOwner<UScriptStruct>()) { FVariableClipboardData VariableData; VariableData.SoftSourceObjectPath = Struct; FStructOnScope DefaultStruct; DefaultStruct.Initialize(Struct); VariableData.ParameterName = Property->GetFName(); VariableData.Type = FAnimNextParamType::FromProperty(Property); VariableData.Access = EAnimNextExportAccessSpecifier::Public; Property->ExportTextItem_InContainer(VariableData.DefaultValue, DefaultStruct.GetStructMemory(), nullptr, nullptr, 0); ClipboardData.Variables.AddUnique(VariableData); } };
976 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
977 Вызывает Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&CopyVariableEntry, &ClipboardData](const FVariablesOutlinerCategoryItem& SelectedItem) { const FString& CategoryPath = SelectedItem.CategoryPath; if (UUAFRigVMAsset* Asset = SelectedItem.WeakOwner.Get()) { if (UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset)) { EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&CopyVariableEntry, &CategoryPath, &EditorData](const UAnimNextVariableEntry* VariableEntry) { // Category is stored as set of concatenated (sub)categories, so this will cover _all_ variables if (VariableEntry->GetVariableCategory().StartsWith(CategoryPath)) { CopyVariableEntry(VariableEntry, EditorData); } return true; }); } ClipboardData.bCategorySelectedForOperation = true; } })
999 Вызывает Selection.ForEachItem<FVariablesOutlinerEntryItem>([&CopyVariableEntry, &CopyStructProperty](const FVariablesOutlinerEntryItem& SelectedItem) { if (UAnimNextVariableEntry* Entry = SelectedItem.WeakEntry.Get()) { if (UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(Entry->GetOuter())) { CopyVariableEntry(Entry, EditorData); } } else if (SelectedItem.bStructOwner) { if (const FProperty* Property = SelectedItem.PropertyPath.Get()) { CopyStructProperty(Property); } } })
1017 Вызывает ensure(ClipboardData.Variables.Num())
1019 Объявляет — FString ClipboardDataString;
1020 Вызывает FVariablesOutlinerClipboardData::StaticStruct()->ExportText(ClipboardDataString, &ClipboardData, nullptr, nullptr, 0, nullptr)
1021 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardDataString)
```

<a id="sym-341552"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 938 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1502(const UAnimNextVariableEntry* Entry, const UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 938–955

```
937 Захват лямбды — [&ClipboardData]
939 Объявляет — FVariableClipboardData VariableData;
940 Записывает в VariableData.SoftSourceObjectPath значение EditorData
942 Записывает в VariableData.ParameterName значение Entry->GetVariableName()
943 Записывает в VariableData.Type значение Entry->GetType()
944 Если (Entry->Binding.IsValid())
946   Записывает в VariableData.Binding значение Entry->Binding
948 Записывает в VariableData.Comment значение Entry->Comment
949 Записывает в VariableData.Category значение Entry->Category
950 Записывает в VariableData.Access значение Entry->GetExportAccessSpecifier()
952 Вызывает Entry->GetDefaultValueString(VariableData.DefaultValue)
954 Вызывает ClipboardData.Variables.AddUnique(VariableData)
```

<a id="sym-341553"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 958 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1602(const FProperty* Property)
```

Лямбда AST · строки 958–974

```
957 Захват лямбды — [&ClipboardData]
959 Если (const UScriptStruct* Struct = Property->GetOwner<UScriptStruct>())
961   Объявляет — FVariableClipboardData VariableData;
962   Записывает в VariableData.SoftSourceObjectPath значение Struct
964   Объявляет — FStructOnScope DefaultStruct;
965   Вызывает DefaultStruct.Initialize(Struct)
966   Записывает в VariableData.ParameterName значение Property->GetFName()
967   Записывает в VariableData.Type значение FAnimNextParamType::FromProperty(Property)
968   Записывает в VariableData.Access значение EAnimNextExportAccessSpecifier::Public
970   Вызывает Property->ExportTextItem_InContainer(VariableData.DefaultValue, DefaultStruct.GetStructMemory(), nullptr, nullptr, 0)
972   Вызывает ClipboardData.Variables.AddUnique(VariableData)
```

<a id="sym-341554"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 978 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1702(const FVariablesOutlinerCategoryItem& SelectedItem)
```

Лямбда AST · строки 978–997

```
977 Захват лямбды — [&CopyVariableEntry, &ClipboardData]
979 Объявляет — const FString& CategoryPath = SelectedItem.CategoryPath;
980 Если (UUAFRigVMAsset* Asset = SelectedItem.WeakOwner.Get())
982   Если (UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset))
984     Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&CopyVariableEntry, &CategoryPath, &EditorData](const UAnimNextVariableEntry* VariableEntry) { // Category is stored as set of concatenated (sub)categories, so this will cover _all_ variables if (VariableEntry->GetVariableCategory().StartsWith(CategoryPath)) { CopyVariableEntry(VariableEntry, EditorData); } return true; })
995   Записывает в ClipboardData.bCategorySelectedForOperation значение true
```

<a id="sym-341555"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1702::__anone93f844f1802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 985 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1702::__anone93f844f1802(const UAnimNextVariableEntry* VariableEntry)
```

Лямбда AST · строки 985–992

```
984 Захват лямбды — [&CopyVariableEntry, &CategoryPath, &EditorData]
987 Если (VariableEntry->GetVariableCategory().StartsWith(CategoryPath))
989   Вызывает CopyVariableEntry(VariableEntry, EditorData)
991 Возвращает true
```

<a id="sym-341556"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1000 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Copy::__anone93f844f1902(const FVariablesOutlinerEntryItem& SelectedItem)
```

Лямбда AST · строки 1000–1015

```
999 Захват лямбды — [&CopyVariableEntry, &CopyStructProperty]
1001 Если (UAnimNextVariableEntry* Entry = SelectedItem.WeakEntry.Get())
1003   Если (UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(Entry->GetOuter()))
1005     Вызывает CopyVariableEntry(Entry, EditorData)
1008 Иначе
1008   Если (SelectedItem.bStructOwner)
1010     Если (const FProperty* Property = SelectedItem.PropertyPath.Get())
1012       Вызывает CopyStructProperty(Property)
```

<a id="sym-341557"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1025 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCut() const
```

AST · строки 1025–1070

```
1031 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1032 Объявляет — const bool bSelectionContainsVariable = Selection.Has<FVariablesOutlinerEntryItem>();
1033 Объявляет — const bool bSelectionContainsCategory = Selection.Has<FVariablesOutlinerCategoryItem>();
1034 Объявляет — const bool bSelectedCategoryContainsVariables = bSelectionContainsCategory && [&Selection]()-> bool { bool bContainsVariable = false; Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&bContainsVariable](const FVariablesOutlinerCategoryItem& Category) { bContainsVariable |= RecursivelyFindVariableItem(Category); return !bContainsVariable; }); return bContainsVariable; }();
1045 Объявляет — const bool bSelectionContainsAssetItem = Selection.Has<FOutlinerAssetItem>();
1047 Объявляет — bool bSelectionContainsVariableFromStruct = false;
1048 Если (bSelectionContainsVariable)
1050   Объявляет — TArray<FVariablesOutlinerEntryItem*> SelectedItems;
1051   Вызывает Selection.Get<FVariablesOutlinerEntryItem>(SelectedItems)
1053   Перебор — for (FVariablesOutlinerEntryItem* Item : SelectedItems)
1055     Обновляет bSelectionContainsVariableFromStruct операцией |= с Item->HasStructOwner()
1058 Если (bSelectionContainsCategory)
1060   Объявляет — TArray<FVariablesOutlinerCategoryItem*> SelectedItems;
1061   Вызывает Selection.Get<FVariablesOutlinerCategoryItem>(SelectedItems)
1063   Перебор — for (FVariablesOutlinerCategoryItem* Item : SelectedItems)
1065     Обновляет bSelectionContainsVariableFromStruct операцией |= с Item->WeakOwner.Get() == nullptr
1069 Возвращает !bSelectionContainsAssetItem && !bSelectionContainsVariableFromStruct && (bSelectionContainsVariable || (bSelectionContainsCategory && bSelectedCategoryContainsVariables))
```

<a id="sym-341558"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCut::__anone93f844f1a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1035 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCut::__anone93f844f1a02()
```

Лямбда AST · строки 1035–1044

```
1034 Захват лямбды — [&Selection]
1036 Объявляет — bool bContainsVariable = false;
1037 Вызывает Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&bContainsVariable](const FVariablesOutlinerCategoryItem& Category) { bContainsVariable |= RecursivelyFindVariableItem(Category); return !bContainsVariable; })
1043 Возвращает bContainsVariable
```

<a id="sym-341559"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCut::__anone93f844f1a02::__anone93f844f1b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1038 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CanCut::__anone93f844f1a02::__anone93f844f1b02(const FVariablesOutlinerCategoryItem& Category)
```

Лямбда AST · строки 1038–1041

```
1037 Захват лямбды — [&bContainsVariable]
1039 Обновляет bContainsVariable операцией |= с RecursivelyFindVariableItem(Category)
1040 Возвращает !bContainsVariable
```

<a id="sym-341560"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1072 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Cut() const
```

AST · строки 1072–1184

```
1074 Объявляет — FVariablesOutlinerClipboardData ClipboardData;
1075 Записывает в ClipboardData.bCutOperation значение true
1077 Объявляет — auto CutVariableEntry = [&ClipboardData](UAnimNextVariableEntry* Entry) { UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(Entry->GetOuter()); FVariableClipboardData& VariableData = ClipboardData.Variables.AddDefaulted_GetRef(); VariableData.SoftSourceObjectPath = EditorData; VariableData.ParameterName = Entry->GetVariableName(); VariableData.Type = Entry->GetType(); if (Entry->Binding.IsValid()) { VariableData.Binding = Entry->Binding; } VariableData.Comment = Entry->Comment; VariableData.Category = Entry->Category; VariableData.Access = Entry->GetExportAccessSpecifier(); Entry->GetDefaultValueString(VariableData.DefaultValue); EditorData->RemoveEntry(Entry); };
1098 Объявляет — FScopedTransaction Transaction(LOCTEXT("CutVariables", "Cut Variable(s)"));
1099 Объявляет — TArray<UAnimNextVariableEntry*> EntriesToCut;
1100 Объявляет — TArray<UUAFRigVMAssetEditorData*> EditorDatas;
1102 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1103 Вызывает Selection.ForEachItem<FVariablesOutlinerCategoryItem>([&CutVariableEntry, &ClipboardData, &EntriesToCut, &EditorDatas](const FVariablesOutlinerCategoryItem& SelectedItem) { const FString& CategoryPath = SelectedItem.CategoryPath; if (UUAFRigVMAsset* Asset = SelectedItem.WeakOwner.Get()) { if (UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset)) { EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&CutVariableEntry, &CategoryPath, &EntriesToCut](UAnimNextVariableEntry* VariableEntry) { // Category is stored as set of concatenated (sub)categories, so this will cover _all_ variables if (VariableEntry->GetVariableCategory().StartsWith(CategoryPath)) { EntriesToCut.Add(VariableEntry); } return true; }); EditorDatas.AddUnique(EditorData); EditorData->RemoveCategory(CategoryPath); } ClipboardData.bCategorySelectedForOperation = true; } })
1129 Объявляет — TMap<UUAFRigVMAssetEditorData*, TArray<FString>> CategoriesToCheck;
1130 Вызывает Selection.ForEachItem<FVariablesOutlinerEntryItem>([&EntriesToCut, &EditorDatas, &CategoriesToCheck](const FVariablesOutlinerEntryItem& SelectedItem) { if (UAnimNextVariableEntry* Entry = SelectedItem.WeakEntry.Get()) { const FStringView Category = Entry->GetVariableCategory(); if (!Category.IsEmpty()) { CategoriesToCheck.FindOrAdd(UncookedOnly::FUtils::GetEditorData(SelectedItem.WeakOwner.Get())).Add(FString(Category)); } EntriesToCut.Add(Entry); EditorDatas.AddUnique(Entry->GetTypedOuter<UUAFRigVMAssetEditorData>()); } })
1145 Объявляет — TArray<TUniquePtr<FRigVMControllerCompileBracketScope>> RigVMScopes;
1146 Перебор — for (UUAFRigVMAssetEditorData* EditorData : EditorDatas)
1149   Если (URigVMController* Controller = EditorData->GetOrCreateController())
1151     Вызывает RigVMScopes.Add(MakeUnique<FRigVMControllerCompileBracketScope>(Controller))
1155 Перебор — for (UAnimNextVariableEntry* VariableEntry : EntriesToCut)
1157   Вызывает CutVariableEntry(VariableEntry)
1161 Перебор — for (TPair<UUAFRigVMAssetEditorData*, TArray<FString>> Pair : CategoriesToCheck)
1163   Объявляет — TArray<FString>& Categories = Pair.Value;
1165   Вызывает Pair.Key->ForEachEntryOfType<UAnimNextVariableEntry>([&Categories](UAnimNextVariableEntry* VariableEntry) { Categories.RemoveAll([CategoryPath = VariableEntry->GetVariableCategory()](const FString& PathToCheck) { return PathToCheck == CategoryPath; }); return true; })
1172   Перебор — for (const FString& CategoryPath : Categories)
1174     Вызывает Pair.Key->RemoveCategory(CategoryPath)
1178 Вызывает ensure(ClipboardData.Variables.Num())
1180 Объявляет — FString ClipboardDataString;
1181 Вызывает FVariablesOutlinerClipboardData::StaticStruct()->ExportText(ClipboardDataString, &ClipboardData, nullptr, nullptr, 0, nullptr)
1182 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardDataString)
```

<a id="sym-341561"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1078 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1c02(UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 1078–1096

```
1077 Захват лямбды — [&ClipboardData]
1079 Объявляет — UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(Entry->GetOuter());
1081 Объявляет — FVariableClipboardData& VariableData = ClipboardData.Variables.AddDefaulted_GetRef();
1082 Записывает в VariableData.SoftSourceObjectPath значение EditorData
1084 Записывает в VariableData.ParameterName значение Entry->GetVariableName()
1085 Записывает в VariableData.Type значение Entry->GetType()
1086 Если (Entry->Binding.IsValid())
1088   Записывает в VariableData.Binding значение Entry->Binding
1090 Записывает в VariableData.Comment значение Entry->Comment
1091 Записывает в VariableData.Category значение Entry->Category
1092 Записывает в VariableData.Access значение Entry->GetExportAccessSpecifier()
1093 Вызывает Entry->GetDefaultValueString(VariableData.DefaultValue)
1095 Вызывает EditorData->RemoveEntry(Entry)
```

<a id="sym-341562"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1104 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1d02(const FVariablesOutlinerCategoryItem& SelectedItem)
```

Лямбда AST · строки 1104–1126

```
1103 Захват лямбды — [&CutVariableEntry, &ClipboardData, &EntriesToCut, &EditorDatas]
1105 Объявляет — const FString& CategoryPath = SelectedItem.CategoryPath;
1106 Если (UUAFRigVMAsset* Asset = SelectedItem.WeakOwner.Get())
1108   Если (UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset))
1110     Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&CutVariableEntry, &CategoryPath, &EntriesToCut](UAnimNextVariableEntry* VariableEntry) { // Category is stored as set of concatenated (sub)categories, so this will cover _all_ variables if (VariableEntry->GetVariableCategory().StartsWith(CategoryPath)) { EntriesToCut.Add(VariableEntry); } return true; })
1120     Вызывает EditorDatas.AddUnique(EditorData)
1121     Вызывает EditorData->RemoveCategory(CategoryPath)
1124   Записывает в ClipboardData.bCategorySelectedForOperation значение true
```

<a id="sym-341563"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1d02::__anone93f844f1e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1111 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1d02::__anone93f844f1e02(UAnimNextVariableEntry* VariableEntry)
```

Лямбда AST · строки 1111–1118

```
1110 Захват лямбды — [&CutVariableEntry, &CategoryPath, &EntriesToCut]
1113 Если (VariableEntry->GetVariableCategory().StartsWith(CategoryPath))
1115   Вызывает EntriesToCut.Add(VariableEntry)
1117 Возвращает true
```

<a id="sym-341564"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1131 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f1f02(const FVariablesOutlinerEntryItem& SelectedItem)
```

Лямбда AST · строки 1131–1143

```
1130 Захват лямбды — [&EntriesToCut, &EditorDatas, &CategoriesToCheck]
1132 Если (UAnimNextVariableEntry* Entry = SelectedItem.WeakEntry.Get())
1134   Объявляет — const FStringView Category = Entry->GetVariableCategory();
1135   Если (!Category.IsEmpty())
1137     Вызывает CategoriesToCheck.FindOrAdd(UncookedOnly::FUtils::GetEditorData(SelectedItem.WeakOwner.Get())).Add(FString(Category))
1140   Вызывает EntriesToCut.Add(Entry)
1141   Вызывает EditorDatas.AddUnique(Entry->GetTypedOuter<UUAFRigVMAssetEditorData>())
```

<a id="sym-341565"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f2002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1166 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f2002(UAnimNextVariableEntry* VariableEntry)
```

Лямбда AST · строки 1166–1169

```
1165 Захват лямбды — [&Categories]
1167 Вызывает Categories.RemoveAll([CategoryPath = VariableEntry->GetVariableCategory()](const FString& PathToCheck) { return PathToCheck == CategoryPath; })
1168 Возвращает true
```

<a id="sym-341566"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f2002::__anone93f844f2102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1167 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Cut::__anone93f844f2002::__anone93f844f2102(const FString& PathToCheck)
```

Лямбда AST · строки 1167–1167

```
1167 Захват лямбды — [CategoryPath = VariableEntry->GetVariableCategory()]
1167 Возвращает PathToCheck == CategoryPath
```

<a id="sym-341567"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1186 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively(const UUAFRigVMAssetEditorData * EditorData,const TArray<FName> & BaseVariableNames,TMap<FName,FSoftObjectPath> & OutOverlappingVariableNames) const
```

AST · строки 1186–1210

```
1188 Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&BaseVariableNames, &OutOverlappingVariableNames, &EditorData](const UAnimNextVariableEntry* Entry) { if (BaseVariableNames.Contains(Entry->GetVariableName())) { OutOverlappingVariableNames.Add(Entry->GetVariableName(), EditorData->GetOuter()); } return true; })
1198 Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([this, &BaseVariableNames, &OutOverlappingVariableNames](const UUAFSharedVariablesEntry* Entry) { if (const UUAFSharedVariables* SharedVariables = Entry->Asset.Get()) { if (const UUAFRigVMAssetEditorData* SharedVariablesEditorData = UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData>(SharedVariables)) { CheckOverlappingVariableNamesRecursively(SharedVariablesEditorData, BaseVariableNames, OutOverlappingVariableNames); } } return true; })
```

<a id="sym-341568"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively::__anone93f844f2202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1189 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively::__anone93f844f2202(const UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 1189–1196

```
1188 Захват лямбды — [&BaseVariableNames, &OutOverlappingVariableNames, &EditorData]
1190 Если (BaseVariableNames.Contains(Entry->GetVariableName()))
1192   Вызывает OutOverlappingVariableNames.Add(Entry->GetVariableName(), EditorData->GetOuter())
1195 Возвращает true
```

<a id="sym-341569"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively::__anone93f844f2302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1199 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively::__anone93f844f2302(const UUAFSharedVariablesEntry* Entry)
```

Лямбда AST · строки 1199–1209

```
1198 Захват лямбды — [this, &BaseVariableNames, &OutOverlappingVariableNames]
1200 Если (const UUAFSharedVariables* SharedVariables = Entry->Asset.Get())
1202   Если (const UUAFRigVMAssetEditorData* SharedVariablesEditorData = UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData>(SharedVariables))
1204     Вызывает CheckOverlappingVariableNamesRecursively(SharedVariablesEditorData, BaseVariableNames, OutOverlappingVariableNames)
1208 Возвращает true
```

<a id="sym-341570"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanPaste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1212 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanPaste() const
```

AST · строки 1212–1258

```
1218 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1219 Объявляет — const bool bSelectionIsCategory = Selection.Has<FVariablesOutlinerCategoryItem>();
1220 Объявляет — const bool bSelectionIsAsset = Selection.Has<FOutlinerAssetItem>();
1222 Объявляет — UUAFRigVMAsset* TargetAsset = nullptr;
1223 Если (bSelectionIsCategory)
1225   Объявляет — TArray<FVariablesOutlinerCategoryItem*> SelectedItems;
1226   Вызывает Selection.Get<FVariablesOutlinerCategoryItem>(SelectedItems)
1228   Если (SelectedItems.Num() == 1)
1230     Объявляет — const FVariablesOutlinerCategoryItem& SelectedCategory = *SelectedItems[0];
1231     Записывает в TargetAsset значение SelectedCategory.WeakOwner.Get()
1234 Иначе
1236   Объявляет — TArray<FOutlinerAssetItem*> SelectedItems;
1237   Вызывает Selection.Get<FOutlinerAssetItem>(SelectedItems)
1240   Если (SelectedItems.Num() == 1)
1242     Объявляет — const FOutlinerAssetItem& SelectedAsset = *SelectedItems[0];
1243     Записывает в TargetAsset значение SelectedAsset.SoftAsset.Get()
1247 Объявляет — FVariablesOutlinerClipboardData ClipboardData;
1248 Если (TargetAsset)
1250   Объявляет — FString ClipboardDataString;
1251   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardDataString)
1253   Вызывает FVariablesOutlinerClipboardData::StaticStruct()->ImportText(*ClipboardDataString, &ClipboardData, nullptr, 0, nullptr, FVariablesOutlinerClipboardData::StaticStruct()->GetName())
1256 Объявляет — const bool bClipboardHasValidPasteData = ClipboardData.Variables.Num() != 0;
1257 Возвращает bClipboardHasValidPasteData
```

<a id="sym-341571"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Paste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1260 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Paste() const
```

AST · строки 1260–1404

```
1262 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1263 Объявляет — const bool bSelectionIsCategory = Selection.Has<FVariablesOutlinerCategoryItem>();
1264 Объявляет — const bool bSelectionIsAsset = Selection.Has<FOutlinerAssetItem>();
1266 Объявляет — const FVariablesOutlinerCategoryItem* SelectedCategoryPtr = nullptr;
1268 Объявляет — UUAFRigVMAsset* TargetAsset = nullptr;
1269 Если (bSelectionIsCategory)
1271   Объявляет — TArray<FVariablesOutlinerCategoryItem*> SelectedItems;
1272   Вызывает Selection.Get<FVariablesOutlinerCategoryItem>(SelectedItems)
1275   Вызывает check(SelectedItems.Num() == 1)
1277   Записывает в SelectedCategoryPtr значение SelectedItems[0]
1278   Записывает в TargetAsset значение SelectedCategoryPtr->WeakOwner.Get()
1280 Иначе
1280   Если (bSelectionIsAsset)
1282     Объявляет — TArray<FOutlinerAssetItem*> SelectedItems;
1283     Вызывает Selection.Get<FOutlinerAssetItem>(SelectedItems)
1286     Вызывает check(SelectedItems.Num() == 1)
1288     Объявляет — const FOutlinerAssetItem& SelectedAsset = *SelectedItems[0];
1289     Записывает в TargetAsset значение SelectedAsset.SoftAsset.Get()
1292 Если (TargetAsset)
1294   Объявляет — FString ClipboardDataString;
1295   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardDataString)
1297   Объявляет — FVariablesOutlinerClipboardData ClipboardData;
1299   Вызывает FVariablesOutlinerClipboardData::StaticStruct()->ImportText(*ClipboardDataString, &ClipboardData, nullptr, 0, nullptr, FVariablesOutlinerClipboardData::StaticStruct()->GetName())
1303   Объявляет — TArray<FName> PasteVariableNames;
1304   Вызывает Algo::Transform(ClipboardData.Variables, PasteVariableNames, [](const FVariableClipboardData& VariablePair) { return VariablePair.ParameterName; })
1309   Объявляет — TMap<FName, FSoftObjectPath> OverlappingVariableNames;
1310   Объявляет — UUAFRigVMAssetEditorData* TargetEditorData = UncookedOnly::FUtils::GetEditorData(TargetAsset);
1311   Вызывает CheckOverlappingVariableNamesRecursively(TargetEditorData, PasteVariableNames, OverlappingVariableNames)
1313   Если (OverlappingVariableNames.Num())
1315     Объявляет — FString OverlappingVariableNameInfo;
1316     Перебор — for (const TPair<FName, FSoftObjectPath>& Pair : OverlappingVariableNames)
1318       Если (OverlappingVariableNameInfo.Len())
1320         Вызывает OverlappingVariableNameInfo.Append(TEXT("\n"))
1322       Вызывает OverlappingVariableNameInfo.Append(FString::Printf(TEXT("%s: %s"), *Pair.Key.ToString(), *Pair.Value.GetAssetName()))
1325     Объявляет — const FText NotificationText = FText::Format(LOCTEXT("FailedPasteOverlappingNames", "Asset or references already contain Variable Name(s):\n{0}"), FText::FromString(OverlappingVariableNameInfo));
1327     Объявляет — FNotificationInfo Notification(NotificationText);
1328     Записывает в Notification.ExpireDuration значение 5.0f
1329     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
1331     Завершает вызов без значения
1335   Объявляет — UUAFRigVMAssetEditorData* TargetEditorData = UncookedOnly::FUtils::GetEditorData(TargetAsset);
1336   Если (TargetEditorData && ClipboardData.Variables.Num())
1338     Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteVariables", "Paste Variable(s)"));
1341     Объявляет — TUniquePtr<FRigVMControllerCompileBracketScope> Scope;
1342     Если (URigVMController* Controller = TargetEditorData->GetOrCreateController())
1344       Записывает в Scope значение MakeUnique<FRigVMControllerCompileBracketScope>(Controller)
1347     Вызывает TargetEditorData->Modify()
1349     Объявляет — const bool bShouldRetainCopiedCategories = ClipboardData.bCategorySelectedForOperation;
1351     Перебор — for (FVariableClipboardData& VariableData : ClipboardData.Variables)
1353       Объявляет — const FSoftObjectPath& SourceObjectPath = VariableData.SoftSourceObjectPath;
1354       Объявляет — UAnimNextVariableEntry* NewVariable = TargetEditorData->AddVariable(VariableData.ParameterName, VariableData.Type, VariableData.DefaultValue);
1355       Вызывает NewVariable->SetExportAccessSpecifier(VariableData.Access)
1358       Если (bShouldRetainCopiedCategories && !VariableData.Category.IsEmpty())
1361         Если (SelectedCategoryPtr == nullptr)
1363           Вызывает TargetEditorData->AddCategory(VariableData.Category)
1364           Вызывает NewVariable->SetVariableCategory(VariableData.Category)
1367         Иначе
1369           Объявляет — const FString BaseCategoryPath = SelectedCategoryPtr->CategoryPath;
1370           Объявляет — const FString NewCategoryPath = BaseCategoryPath + TEXT("|") + VariableData.Category;
1372           Вызывает TargetEditorData->AddCategory(NewCategoryPath)
1373           Вызывает NewVariable->SetVariableCategory(NewCategoryPath)
1377       Иначе
1377         Если (bSelectionIsCategory && SelectedCategoryPtr)
1379           Вызывает NewVariable->SetVariableCategory(SelectedCategoryPtr->CategoryPath)
1382       Если (VariableData.Binding.IsValid())
1384         Вызывает NewVariable->SetBinding(MoveTemp(VariableData.Binding.BindingData))
1387       Записывает в NewVariable->Comment значение VariableData.Comment
1389       Если (ClipboardData.bCutOperation)
1391         Если (UUAFRigVMAssetEditorData* CurrentEditorData = Cast<UUAFRigVMAssetEditorData>(SourceObjectPath.ResolveObject()))
1393           Объявляет — UUAFRigVMAssetEditorData* NewEditorData = TargetEditorData;
1395           Объявляет — const FAnimNextSoftVariableReference FindReference = FAnimNextSoftVariableReference::FromName(VariableData.ParameterName, UncookedOnly::FUtils::GetAsset(CurrentEditorData));
1396           Объявляет — const FAnimNextSoftVariableReference ReplaceReference = FAnimNextSoftVariableReference::FromName(VariableData.ParameterName, UncookedOnly::FUtils::GetAsset(NewEditorData));
1398           Вызывает UncookedOnly::FUtils::ReplaceVariableReferencesAcrossProject(FindReference, ReplaceReference)
```

<a id="sym-341572"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Paste::__anone93f844f2402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1305 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Paste::__anone93f844f2402(const FVariableClipboardData& VariablePair)
```

Лямбда AST · строки 1305–1307

```
1304 Захват лямбды — []
1306 Возвращает VariablePair.ParameterName
```

<a id="sym-341573"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1407 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::AddCategory(TWeakObjectPtr<UUAFRigVMAssetEditorData> InWeakEditorData) const
```

AST · строки 1407–1461

```
1409 Если (UUAFRigVMAssetEditorData* EditorData = InWeakEditorData.Get())
1411   Объявляет — auto GetCategoryName = [&EditorData]() -> FString { auto NameExists = [ExistingNames = EditorData->VariableAndFunctionCategories](FString InName) { for(FString AdditionalName : ExistingNames) { if(AdditionalName == InName) { return true; } } return false; }; const FString BaseCategoryName(TEXT("Category")); if(!NameExists(BaseCategoryName)) { // Early out - name is valid return BaseCategoryName; } int32 PostFixIndex = 0; TStringBuilder<128> StringBuilder; while(true) { StringBuilder.Reset(); StringBuilder.Append(BaseCategoryName); StringBuilder.Appendf(TEXT("_%d"), PostFixIndex++); const FString TestString(StringBuilder.ToString()); if(!NameExists(TestString)) { return TestString; } } };
1450   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewCategory", "Adding New Category"));
1451   Объявляет — const FString NewCategoryName = GetCategoryName();
1452   Вызывает check(EditorData->AddCategory(NewCategoryName))
1454   Если (SceneOutliner)
1456     Объявляет — const FSoftObjectPath OwnerPath = EditorData->GetTypedOuter<UUAFRigVMAsset>();
1457     Объявляет — const FSceneOutlinerTreeItemID CategoryID = HashCombine(GetTypeHash(OwnerPath), GetTypeHash(NewCategoryName));
1458     Вызывает SceneOutliner->OnItemAdded(CategoryID, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
```

<a id="sym-341574"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::AddCategory::__anone93f844f2502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1412 · function

```
FString UE::UAF::Editor::FVariablesOutlinerMode::AddCategory::__anone93f844f2502()
```

Лямбда AST · строки 1412–1448

```
1411 Захват лямбды — [&EditorData]
1413 Объявляет — auto NameExists = [ExistingNames = EditorData->VariableAndFunctionCategories](FString InName) { for(FString AdditionalName : ExistingNames) { if(AdditionalName == InName) { return true; } } return false; };
1426 Объявляет — const FString BaseCategoryName(TEXT("Category"));
1428 Если (!NameExists(BaseCategoryName))
1431   Возвращает BaseCategoryName
1434 Объявляет — int32 PostFixIndex = 0;
1435 Объявляет — TStringBuilder<128> StringBuilder;
1436 Цикл с условием — while(true)
1438   Вызывает StringBuilder.Reset()
1439   Вызывает StringBuilder.Append(BaseCategoryName)
1440   Вызывает StringBuilder.Appendf(TEXT("_%d"), PostFixIndex++)
1442   Объявляет — const FString TestString(StringBuilder.ToString());
1443   Если (!NameExists(TestString))
1445     Возвращает TestString
```

<a id="sym-341575"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::AddCategory::__anone93f844f2502::__anone93f844f2602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1414 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::AddCategory::__anone93f844f2502::__anone93f844f2602(FString InName)
```

Лямбда AST · строки 1414–1424

```
1413 Захват лямбды — [ExistingNames = EditorData->VariableAndFunctionCategories]
1415 Перебор — for(FString AdditionalName : ExistingNames)
1417   Если (AdditionalName == InName)
1419     Возвращает true
1423 Возвращает false
```

<a id="sym-341576"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1463 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::Duplicate() const
```

AST · строки 1463–1497

```
1465 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1466 Если (Selection.Num())
1468   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DuplicateVariableFormat", "Duplicate {0}|plural(one=variable, other=variables)"), Selection.Num()));
1470   Вызывает Selection.ForEachItem<FVariablesOutlinerEntryItem>([](const FVariablesOutlinerEntryItem& EntryItem) { if (UAnimNextVariableEntry* VariableEntry = EntryItem.WeakEntry.Get()) { if (UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>()) { const FName VariableName = UncookedOnly::FUtils::GetValidVariableName(EditorData, VariableEntry->GetVariableName()); FString DefaultValueString; VariableEntry->GetDefaultValueString(DefaultValueString); if (UAnimNextVariableEntry* DuplicatedVariable = EditorData->AddVariable(VariableName, VariableEntry->GetType(), DefaultValueString)) { if (!VariableEntry->GetVariableCategory().IsEmpty()) { DuplicatedVariable->SetVariableCategory(VariableEntry->GetVariableCategory()); } if(VariableEntry->GetBinding().IsValid()) { TInstancedStruct<FAnimNextVariableBindingData> BindingCopy = VariableEntry->Binding.BindingData; DuplicatedVariable->SetBinding(MoveTemp(BindingCopy)); } DuplicatedVariable->SetExportAccessSpecifier(VariableEntry->GetExportAccessSpecifier()); } } } })
```

<a id="sym-341577"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Duplicate::__anone93f844f2702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1471 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::Duplicate::__anone93f844f2702(const FVariablesOutlinerEntryItem& EntryItem)
```

Лямбда AST · строки 1471–1495

```
1470 Захват лямбды — []
1472 Если (UAnimNextVariableEntry* VariableEntry = EntryItem.WeakEntry.Get())
1474   Если (UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>())
1476     Объявляет — const FName VariableName = UncookedOnly::FUtils::GetValidVariableName(EditorData, VariableEntry->GetVariableName());
1477     Объявляет — FString DefaultValueString;
1478     Вызывает VariableEntry->GetDefaultValueString(DefaultValueString)
1479     Если (UAnimNextVariableEntry* DuplicatedVariable = EditorData->AddVariable(VariableName, VariableEntry->GetType(), DefaultValueString))
1481       Если (!VariableEntry->GetVariableCategory().IsEmpty())
1483         Вызывает DuplicatedVariable->SetVariableCategory(VariableEntry->GetVariableCategory())
1486       Если (VariableEntry->GetBinding().IsValid())
1488         Объявляет — TInstancedStruct<FAnimNextVariableBindingData> BindingCopy = VariableEntry->Binding.BindingData;
1489         Вызывает DuplicatedVariable->SetBinding(MoveTemp(BindingCopy))
1491       Вызывает DuplicatedVariable->SetExportAccessSpecifier(VariableEntry->GetExportAccessSpecifier())
```

<a id="sym-341578"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1499 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate() const
```

AST · строки 1499–1514

```
1501 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1503 Объявляет — bool bCanDuplicate = true;
1504 Вызывает Selection.ForEachItem([&bCanDuplicate](const FSceneOutlinerTreeItemPtr& Item) { const FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>(); if (EntryItem == nullptr || EntryItem->HasStructOwner()) { bCanDuplicate = false; } })
1513 Возвращает bCanDuplicate
```

<a id="sym-341579"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate::__anone93f844f2802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1505 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate::__anone93f844f2802(const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 1505–1511

```
1504 Захват лямбды — [&bCanDuplicate]
1506 Объявляет — const FVariablesOutlinerEntryItem* EntryItem = Item->CastTo<FVariablesOutlinerEntryItem>();
1507 Если (EntryItem == nullptr || EntryItem->HasStructOwner())
1509   Записывает в bCanDuplicate значение false
```

<a id="sym-341580"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1516 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::FindReferences(ESearchScope InSearchScope) const
```

AST · строки 1516–1541

```
1518 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1519 Если (Selection.Num() == 1)
1521   Объявляет — FSceneOutlinerTreeItemPtr ItemToFind = Selection.SelectedItems[0].Pin();
1522   Если (const FVariablesOutlinerEntryItem* EntryItem = ItemToFind->CastTo<FVariablesOutlinerEntryItem>())
1524     Если (TSharedPtr<SDockTab> FindAndReplaceTab = WeakWorkspaceEditor.Pin()->GetTabManager()->TryInvokeTab(FTabId(UAF::Editor::FindAndReplaceTabName)))
1526       Объявляет — TSharedRef<IAnimAssetFindReplace> FindAndReplace = StaticCastSharedRef<IAnimAssetFindReplace>(FindAndReplaceTab->GetContent());
1527       Вызывает FindAndReplace->SetCurrentProcessor(UAnimNextAssetFindReplaceVariables::StaticClass())
1528       Объявляет — UAnimNextAssetFindReplaceVariables* AnimNextFindAndReplaceProcessor = FindAndReplace->GetProcessor<UAnimNextAssetFindReplaceVariables>();
1530       Если (TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
1532         Вызывает AnimNextFindAndReplaceProcessor->SetWorkspaceEditor(SharedWorkspaceEditor.ToSharedRef())
1535       Объявляет — UAnimNextVariableEntry* VariableEntry = EntryItem->WeakEntry.Get();
1536       Вызывает AnimNextFindAndReplaceProcessor->SetSearchScope(InSearchScope)
1537       Вызывает AnimNextFindAndReplaceProcessor->SetFindReferenceFromEntry(VariableEntry)
```

<a id="sym-341581"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanFindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1543 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanFindReferences() const
```

AST · строки 1543–1556

```
1545 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1546 Если (Selection.Num() == 1)
1548   Объявляет — FSceneOutlinerTreeItemPtr ItemToFind = Selection.SelectedItems[0].Pin();
1549   Если (const FVariablesOutlinerEntryItem* EntryItem = ItemToFind->CastTo<FVariablesOutlinerEntryItem>())
1551     Возвращает true
1555 Возвращает false
```

<a id="sym-341582"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::IsFindReferencesVisible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1558 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::IsFindReferencesVisible(ESearchScope InSearchScope) const
```

Возвращает результат CanFindReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1558–1561

```
1560 Возвращает CanFindReferences()
```

<a id="sym-341583"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1563 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries(UToolMenu * InMenu,bool bAddSeparator)
```

AST · строки 1563–1904

```
1565 Объявляет — const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
1566 Объявляет — const UVariablesOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UVariablesOutlinerItemMenuContext>();
1567 Если (OutlinerContext == nullptr || MenuContext == nullptr)
1569   Завершает вызов без значения
1572 Объявляет — TMap<TWeakObjectPtr<UUAFRigVMAssetEditorData>, FString> AssetsAndCategoriesToAddTo;
1573 Если (OutlinerContext->WeakEditorDatas.Num())
1575   Если (UUAFRigVMAssetEditorData* EditorData = OutlinerContext->WeakEditorDatas[0].Get())
1577     Вызывает AssetsAndCategoriesToAddTo.Add(EditorData, TEXT(""))
1580 Иначе
1582   Объявляет — TSharedPtr<SCommonOutliner> SharedOutliner = OutlinerContext->WeakOutliner.Pin();
1583   Если (SharedOutliner.IsValid())
1585     Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SharedOutliner->GetSelectedItems();
1587     Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
1589       Объявляет — const FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>();
1590       Объявляет — const FVariablesOutlinerCategoryItem* CategoryItem = Item->CastTo<FVariablesOutlinerCategoryItem>();
1591       Если (AssetItem == nullptr && CategoryItem == nullptr)
1593         Переходит к следующей итерации — continue;
1596       Объявляет — UUAFRigVMAsset* Asset = nullptr;
1597       Объявляет — FString Category;
1599       Если (CategoryItem)
1601         Записывает в Asset значение CategoryItem->WeakOwner.Get()
1602         Записывает в Category значение CategoryItem->GetDisplayString()
1604       Иначе
1606         Записывает в Asset значение AssetItem->SoftAsset.Get()
1609       Если (Asset == nullptr)
1611         Переходит к следующей итерации — continue;
1614       Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
1615       Если (EditorData == nullptr)
1617         Переходит к следующей итерации — continue;
1620       Вызывает AssetsAndCategoriesToAddTo.Add(EditorData, Category)
1625 Если (AssetsAndCategoriesToAddTo.Num())
1627   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1628   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, TSharedPtr<FUICommandList>());
1630   Объявляет — FToolMenuSection& Section = InMenu->AddSection("Variables", LOCTEXT("VariablesSectionLabel", "Variables"));
1631   Вызывает Section.AddMenuEntry("AddNewVariable", LOCTEXT("VariableLabel", "Add Variable"), LOCTEXT("VariableTooltip", "Adds a new Variable"),FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.PlusCircle"), FUIAction(FExecuteAction::CreateLambda([WeakOutliner = OutlinerContext->WeakOutliner, AssetsAndCategoriesToAddTo]() { for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { UAnimNextVariableSettings* Settings = GetMutableDefault<UAnimNextVariableSettings>(); FScopedTransaction Transaction(LOCTEXT("AddVariable", "Add Variable")); UncookedOnly::FCompilationScope CompileScope(LOCTEXT("AddVariable", "Add Variable"), UncookedOnly::FUtils::GetAsset(EditorData)); const FName VariableName = UncookedOnly::FUtils::GetValidVariableName(EditorData, Settings->GetLastVariableName()); if (UAnimNextVariableEntry* VariableEntry = EditorData->AddVariable(VariableName, Settings->GetLastVariableType())) { VariableEntry->SetVariableCategory(Pair.Value); Settings->SetLastVariableName(VariableName); // Prompt user to rename added variable in outliner TSharedPtr<SCommonOutliner> SharedOutliner = WeakOutliner.Pin(); if (SharedOutliner.IsValid()) { // FVariablesOutlinerEntryItem::SharedVariablesEntry is only populated for Struct based SharedVariables const UUAFSharedVariablesEntry* SharedVariablesEntry = nullptr; FSceneOutlinerTreeItemID EntryID = HashCombine(GetTypeHash(VariableEntry), GetTypeHash(SharedVariablesEntry)); SharedOutliner->OnItemAdded(EntryID, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename); } } } } })) )
1665   Если (AssetsAndCategoriesToAddTo.Num() == 1)
1667     Вызывает Section.AddSubMenu("AddSharedVariables", LOCTEXT("SharedVariableLabel", "Add Shared Variables"), LOCTEXT("SharedVariableTooltip", "Includes added SharedVariables"), FNewMenuDelegate::CreateLambda([AssetsAndCategoriesToAddTo](FMenuBuilder& SubMenuBuilder) { TArray<FAssetData> ExistingSharedVariableReferences; for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableReferences](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Asset) { ExistingSharedVariableReferences.Add(SharedVariablesEntry->GetAsset()); } return true; }); } } FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([AssetsAndCategoriesToAddTo](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); if(UUAFSharedVariables* SharedVariables = Cast<UUAFSharedVariables>(InAssetData.GetAsset())) { FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariables(SharedVariables); } } } }); AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([ExistingSharedVariableReferences](const FAssetData& InAssetData) { FAnimNextAssetRegistryExports Exports; UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports); if(Exports.Exports.Num() == 0 && InAssetData.GetClass(EResolveClass::Yes) != UUAFSharedVariables::StaticClass()) { return true; } // Filter out already referenced assets return ExistingSharedVariableReferences.ContainsByPredicate([InAssetData](const FAssetData& ExistingAssetData) { return ExistingAssetData == InAssetData; }); }); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true); }), false, FSlateIcon(FUAFStyle::Get().GetStyleSetName(), "ClassIcon.AnimNextSharedVariables") )
1736     Вызывает Section.AddSubMenu("AddNativeSharedVariables",LOCTEXT("NativeSharedVariableLabel", "Add Native Shared Variables"), LOCTEXT("NativeSharedVariableTooltip", "Includes added Native SharedVariables"), FNewMenuDelegate::CreateLambda([AssetsAndCategoriesToAddTo](FMenuBuilder& SubMenuBuilder) { TArray<FSoftObjectPath> ExistingSharedVariableStructPaths; TArray<FAssetData> ExistingSharedVariableReferences; for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableStructPaths](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Struct) { ExistingSharedVariableStructPaths.Add(SharedVariablesEntry->GetObjectPath()); } return true; }); } } class FStructFilter : public IStructViewerFilter { public: FStructFilter(const TArray<FSoftObjectPath>& InFilteredStructPaths) : FilteredStructPaths(InFilteredStructPaths) {} virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) || InStruct->HasMetaData(TEXT("Hidden"))) { return false; } if (FilteredStructPaths.Contains(InStruct)) { return false; } return true; } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) override { return false; }; TArray<FSoftObjectPath> FilteredStructPaths; }; FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.StructFilter = MakeShared<FStructFilter>(ExistingSharedVariableStructPaths); TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([AssetsAndCategoriesToAddTo](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); if(InStruct) { FScopedTransaction Transaction(LOCTEXT("AddNativeSharedVariable", "Add Native Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariablesStruct(InStruct); } } } })) ]; SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true); }), false, FSlateIconFinder::FindIconForClass(UUserDefinedStruct::StaticClass()) )
1826     Вызывает Section.AddSubMenu("AddRigVMAssetSharedVariables",LOCTEXT("RigVMAssetSharedVariableLabel", "Add Control Rig Shared Variables"), LOCTEXT("RigVMAssetSharedVariableTooltip", "Includes added Control Rig Asset SharedVariables"), FNewMenuDelegate::CreateLambda([AssetsAndCategoriesToAddTo](FMenuBuilder& SubMenuBuilder) { TArray<FSoftObjectPath> ExistingSharedVariableRigVMPaths; for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableRigVMPaths](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::RigVMAsset) { ExistingSharedVariableRigVMPaths.Add(SharedVariablesEntry->GetObjectPath()); } return true; }); } } FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(URigVMEditorAssetInterface::StaticClass()->GetClassPathName()); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([AssetsAndCategoriesToAddTo](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); if(const IRigVMEditorAssetInterface* RigVMEditorAsset = Cast<IRigVMEditorAssetInterface>(InAssetData.GetAsset())) { if (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = RigVMEditorAsset->GetRuntimeAssetInterface()) { FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariablesRigVMAsset(RigVMEditorAsset->GetRuntimeAssetInterface().GetInterface()); } } } } }); AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([ExistingSharedVariableRigVMPaths](const FAssetData& InAssetData) { FSoftObjectPath AssetPath = InAssetData.GetSoftObjectPath(); if (InAssetData.IsInstanceOf<UBlueprint>()) { // We want to check against generated classes for blueprints AssetPath.SetPath(AssetPath.GetAssetPath().ToString() + TEXT("_C")); } // Filter out already referenced assets return ExistingSharedVariableRigVMPaths.ContainsByPredicate([AssetPath](const FSoftObjectPath& ExistingRigVMAssetPath) { return ExistingRigVMAssetPath == AssetPath; }); }); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true); }), false, FSlateIcon(FUAFStyle::Get().GetStyleSetName(), "ClassIcon.AnimNextSharedVariables") )
1899   Если (bAddSeparator)
1901     Вызывает Section.AddSeparator("PostAddVariableSeparator")
```

<a id="sym-341584"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1633 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2902()
```

Лямбда AST · строки 1633–1662

```
1632 Захват лямбды — [WeakOutliner = OutlinerContext->WeakOutliner, AssetsAndCategoriesToAddTo]
1634 Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1636   Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1638     Объявляет — UAnimNextVariableSettings* Settings = GetMutableDefault<UAnimNextVariableSettings>();
1639     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddVariable", "Add Variable"));
1641     Объявляет — UncookedOnly::FCompilationScope CompileScope(LOCTEXT("AddVariable", "Add Variable"), UncookedOnly::FUtils::GetAsset(EditorData));
1643     Объявляет — const FName VariableName = UncookedOnly::FUtils::GetValidVariableName(EditorData, Settings->GetLastVariableName());
1645     Если (UAnimNextVariableEntry* VariableEntry = EditorData->AddVariable(VariableName, Settings->GetLastVariableType()))
1647       Вызывает VariableEntry->SetVariableCategory(Pair.Value)
1648       Вызывает Settings->SetLastVariableName(VariableName)
1651       Объявляет — TSharedPtr<SCommonOutliner> SharedOutliner = WeakOutliner.Pin();
1652       Если (SharedOutliner.IsValid())
1655         Объявляет — const UUAFSharedVariablesEntry* SharedVariablesEntry = nullptr;
1656         Объявляет — FSceneOutlinerTreeItemID EntryID = HashCombine(GetTypeHash(VariableEntry), GetTypeHash(SharedVariablesEntry));
1657         Вызывает SharedOutliner->OnItemAdded(EntryID, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
```

<a id="sym-341585"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1669 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1669–1730

```
1668 Захват лямбды — [AssetsAndCategoriesToAddTo]
1670 Объявляет — TArray<FAssetData> ExistingSharedVariableReferences;
1671 Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1673   Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1675     Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableReferences](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Asset) { ExistingSharedVariableReferences.Add(SharedVariablesEntry->GetAsset()); } return true; })
1686 Объявляет — FAssetPickerConfig AssetPickerConfig;
1687 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1688 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName())
1689 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1690 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([AssetsAndCategoriesToAddTo](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); if(UUAFSharedVariables* SharedVariables = Cast<UUAFSharedVariables>(InAssetData.GetAsset())) { FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariables(SharedVariables); } } } })
1705 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([ExistingSharedVariableReferences](const FAssetData& InAssetData) { FAnimNextAssetRegistryExports Exports; UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports); if(Exports.Exports.Num() == 0 && InAssetData.GetClass(EResolveClass::Yes) != UUAFSharedVariables::StaticClass()) { return true; } // Filter out already referenced assets return ExistingSharedVariableReferences.ContainsByPredicate([InAssetData](const FAssetData& ExistingAssetData) { return ExistingAssetData == InAssetData; }); })
1721 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1722 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
1729 Вызывает SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-341586"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1676 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2b02(const UUAFSharedVariablesEntry* SharedVariablesEntry)
```

Лямбда AST · строки 1676–1682

```
1675 Захват лямбды — [&ExistingSharedVariableReferences]
1677 Если (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Asset)
1679   Вызывает ExistingSharedVariableReferences.Add(SharedVariablesEntry->GetAsset())
1681 Возвращает true
```

<a id="sym-341587"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1691 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2c02(const FAssetData& InAssetData)
```

Лямбда AST · строки 1691–1704

```
1690 Захват лямбды — [AssetsAndCategoriesToAddTo]
1692 Вызывает FSlateApplication::Get().DismissAllMenus()
1693 Если (UUAFSharedVariables* SharedVariables = Cast<UUAFSharedVariables>(InAssetData.GetAsset()))
1695   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables"));
1696   Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1698     Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1700       Вызывает EditorData->AddSharedVariables(SharedVariables)
```

<a id="sym-341588"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1706 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2d02(const FAssetData& InAssetData)
```

Лямбда AST · строки 1706–1719

```
1705 Захват лямбды — [ExistingSharedVariableReferences]
1707 Объявляет — FAnimNextAssetRegistryExports Exports;
1708 Вызывает UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports)
1709 Если (Exports.Exports.Num() == 0 && InAssetData.GetClass(EResolveClass::Yes) != UUAFSharedVariables::StaticClass())
1711   Возвращает true
1715 Возвращает ExistingSharedVariableReferences.ContainsByPredicate([InAssetData](const FAssetData& ExistingAssetData) { return ExistingAssetData == InAssetData; })
```

<a id="sym-341589"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2d02::__anone93f844f2e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1716 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2a02::__anone93f844f2d02::__anone93f844f2e02(const FAssetData& ExistingAssetData)
```

Лямбда AST · строки 1716–1718

```
1715 Захват лямбды — [InAssetData]
1717 Возвращает ExistingAssetData == InAssetData
```

<a id="sym-341590"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1738 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1738–1820

```
1737 Захват лямбды — [AssetsAndCategoriesToAddTo]
1740 Объявляет — TArray<FSoftObjectPath> ExistingSharedVariableStructPaths;
1741 Объявляет — TArray<FAssetData> ExistingSharedVariableReferences;
1742 Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1744   Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1746     Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableStructPaths](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Struct) { ExistingSharedVariableStructPaths.Add(SharedVariablesEntry->GetObjectPath()); } return true; })
1757 Операция — class FStructFilter : public IStructViewerFilter { public: FStructFilter(const TArray<FSoftObjectPath>& InFilteredStructPaths) : FilteredStructPaths(InFilteredStructPaths) {} virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) || InStruct->HasMetaData(TEXT("Hidden"))) { return false; } if (FilteredStructPaths.Contains(InStruct)) { return false; } return true; } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) override { return false; }; TArray<FSoftObjectPath> FilteredStructPaths; }
1791 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
1793 Объявляет — FStructViewerInitializationOptions Options;
1794 Записывает в Options.Mode значение EStructViewerMode::StructPicker
1795 Записывает в Options.StructFilter значение MakeShared<FStructFilter>(ExistingSharedVariableStructPaths)
1797 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([AssetsAndCategoriesToAddTo](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); if(InStruct) { FScopedTransaction Transaction(LOCTEXT("AddNativeSharedVariable", "Add Native Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariablesStruct(InStruct); } } } })) ];
1819 Вызывает SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-341591"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::__anone93f844f3002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1747 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::__anone93f844f3002(const UUAFSharedVariablesEntry* SharedVariablesEntry)
```

Лямбда AST · строки 1747–1753

```
1746 Захват лямбды — [&ExistingSharedVariableStructPaths]
1748 Если (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::Struct)
1750   Вызывает ExistingSharedVariableStructPaths.Add(SharedVariablesEntry->GetObjectPath())
1752 Возвращает true
```

<a id="sym-341592"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::FStructFilter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1761 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::FStructFilter(const TArray<FSoftObjectPath> & InFilteredStructPaths)
```

AST · строки 1761–1761

```
1761 Инициализирует — : FilteredStructPaths(InFilteredStructPaths)
1761 Пустое тело функции.
```

<a id="sym-341593"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::IsStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1763 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 1763–1781

```
1765 Если (InStruct->IsA<UUserDefinedStruct>())
1767   Возвращает false
1770 Если (!InStruct->HasMetaData(TEXT("BlueprintType")) || InStruct->HasMetaData(TEXT("Hidden")))
1772   Возвращает false
1775 Если (FilteredStructPaths.Contains(InStruct))
1777   Возвращает false
1780 Возвращает true
```

<a id="sym-341594"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::IsUnloadedStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1783 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1783–1786

```
1785 Возвращает false
```

<a id="sym-341595"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::__anone93f844f3102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1802 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f2f02::__anone93f844f3102(const UScriptStruct* InStruct)
```

Лямбда AST · строки 1802–1816

```
1801 Захват лямбды — [AssetsAndCategoriesToAddTo]
1803 Вызывает FSlateApplication::Get().DismissAllMenus()
1805 Если (InStruct)
1807   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNativeSharedVariable", "Add Native Shared Variables"));
1808   Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1810     Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1812       Вызывает EditorData->AddSharedVariablesStruct(InStruct)
```

<a id="sym-341596"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1828 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1828–1893

```
1827 Захват лямбды — [AssetsAndCategoriesToAddTo]
1830 Объявляет — TArray<FSoftObjectPath> ExistingSharedVariableRigVMPaths;
1831 Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1833   Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1835     Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&ExistingSharedVariableRigVMPaths](const UUAFSharedVariablesEntry* SharedVariablesEntry) -> bool { if (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::RigVMAsset) { ExistingSharedVariableRigVMPaths.Add(SharedVariablesEntry->GetObjectPath()); } return true; })
1846 Объявляет — FAssetPickerConfig AssetPickerConfig;
1847 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1848 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(URigVMEditorAssetInterface::StaticClass()->GetClassPathName())
1849 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1850 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([AssetsAndCategoriesToAddTo](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); if(const IRigVMEditorAssetInterface* RigVMEditorAsset = Cast<IRigVMEditorAssetInterface>(InAssetData.GetAsset())) { if (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = RigVMEditorAsset->GetRuntimeAssetInterface()) { FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables")); for (auto& Pair : AssetsAndCategoriesToAddTo) { if (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get()) { EditorData->AddSharedVariablesRigVMAsset(RigVMEditorAsset->GetRuntimeAssetInterface().GetInterface()); } } } } })
1868 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([ExistingSharedVariableRigVMPaths](const FAssetData& InAssetData) { FSoftObjectPath AssetPath = InAssetData.GetSoftObjectPath(); if (InAssetData.IsInstanceOf<UBlueprint>()) { // We want to check against generated classes for blueprints AssetPath.SetPath(AssetPath.GetAssetPath().ToString() + TEXT("_C")); } // Filter out already referenced assets return ExistingSharedVariableRigVMPaths.ContainsByPredicate([AssetPath](const FSoftObjectPath& ExistingRigVMAssetPath) { return ExistingRigVMAssetPath == AssetPath; }); })
1884 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1885 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
1892 Вызывает SubMenuBuilder.AddWidget(Widget.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-341597"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1836 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3302(const UUAFSharedVariablesEntry* SharedVariablesEntry)
```

Лямбда AST · строки 1836–1842

```
1835 Захват лямбды — [&ExistingSharedVariableRigVMPaths]
1837 Если (SharedVariablesEntry->GetType() == EAnimNextSharedVariablesType::RigVMAsset)
1839   Вызывает ExistingSharedVariableRigVMPaths.Add(SharedVariablesEntry->GetObjectPath())
1841 Возвращает true
```

<a id="sym-341598"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1851 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3402(const FAssetData& InAssetData)
```

Лямбда AST · строки 1851–1867

```
1850 Захват лямбды — [AssetsAndCategoriesToAddTo]
1852 Вызывает FSlateApplication::Get().DismissAllMenus()
1853 Если (const IRigVMEditorAssetInterface* RigVMEditorAsset = Cast<IRigVMEditorAssetInterface>(InAssetData.GetAsset()))
1855   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = RigVMEditorAsset->GetRuntimeAssetInterface())
1857     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSharedVariable", "Add Shared Variables"));
1858     Перебор — for (auto& Pair : AssetsAndCategoriesToAddTo)
1860       Если (UUAFRigVMAssetEditorData* EditorData = Pair.Key.Get())
1862         Вызывает EditorData->AddSharedVariablesRigVMAsset(RigVMEditorAsset->GetRuntimeAssetInterface().GetInterface())
```

<a id="sym-341599"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1869 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3502(const FAssetData& InAssetData)
```

Лямбда AST · строки 1869–1882

```
1868 Захват лямбды — [ExistingSharedVariableRigVMPaths]
1870 Объявляет — FSoftObjectPath AssetPath = InAssetData.GetSoftObjectPath();
1871 Если (InAssetData.IsInstanceOf<UBlueprint>())
1874   Вызывает AssetPath.SetPath(AssetPath.GetAssetPath().ToString() + TEXT("_C"))
1878 Возвращает ExistingSharedVariableRigVMPaths.ContainsByPredicate([AssetPath](const FSoftObjectPath& ExistingRigVMAssetPath) { return ExistingRigVMAssetPath == AssetPath; })
```

<a id="sym-341600"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3502::__anone93f844f3602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1879 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries::__anone93f844f3202::__anone93f844f3502::__anone93f844f3602(const FSoftObjectPath& ExistingRigVMAssetPath)
```

Лямбда AST · строки 1879–1881

```
1878 Захват лямбды — [AssetPath]
1880 Возвращает ExistingRigVMAssetPath == AssetPath
```

<a id="sym-341601"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::IsAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1906 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::IsAsset() const
```

AST · строки 1906–1910

```
1908 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1909 Возвращает Selection.SelectedItems.ContainsByPredicate([](const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem) { return WeakItem.IsValid() && WeakItem.Pin()->IsA<FOutlinerAssetItem>(); })
```

<a id="sym-341602"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::IsAsset::__anone93f844f3702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1909 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::IsAsset::__anone93f844f3702(const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem)
```

Лямбда AST · строки 1909–1909

```
1909 Захват лямбды — []
1909 Возвращает WeakItem.IsValid() && WeakItem.Pin()->IsA<FOutlinerAssetItem>()
```

<a id="sym-341603"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1912 · function

```
void UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets() const
```

AST · строки 1912–1995

```
1914 Вызывает ensure(CanCreateSharedVariablesAssets())
1915 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1917 Объявляет — TArray<UAnimNextVariableEntry*> EntriesToMove;
1918 Вызывает Selection.ForEachItem<FVariablesOutlinerEntryItem>([&EntriesToMove](const FVariablesOutlinerEntryItem& VariableItem) { if (UAnimNextVariableEntry* VariableEntry = VariableItem.WeakEntry.Get()) { EntriesToMove.Add(VariableEntry); } })
1926 Объявляет — TArray<UUAFRigVMAssetEditorData*> UniqueOuterEditorDatas;
1928 Объявляет — TArray<FOutlinerAssetItem*> AssetItems;
1929 Вызывает Selection.Get<FOutlinerAssetItem>(AssetItems)
1930 Если (AssetItems.Num() == 1)
1932   Объявляет — UUAFRigVMAsset* Asset = AssetItems[0]->SoftAsset.LoadSynchronous();
1933   Вызывает UniqueOuterEditorDatas.AddUnique(UncookedOnly::FUtils::GetEditorData(Asset))
1937 Объявляет — FString SaveObjectPath;
1939 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1942 Объявляет — TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin();
1943 Если (SharedWorkspaceEditor.IsValid())
1945   Объявляет — const Workspace::FWorkspaceDocument& Document = SharedWorkspaceEditor->GetFocusedWorkspaceDocument();
1946   Если (UObject* FocussedObject = Document.GetObject())
1948     Записывает в SaveAssetDialogConfig.DefaultPath значение FPaths::GetPath(FocussedObject->GetPackage()->GetPathName())
1952 Записывает в SaveAssetDialogConfig.DefaultAssetName значение TEXT("NewSharedVariables")
1953 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UUAFSharedVariables::StaticClass()->GetClassPathName())
1954 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
1955 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveLiveLinkPresetDialogTitle", "Add new Shared Variables Asset")
1958 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1959 Записывает в SaveObjectPath значение ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig)
1962 Если (!SaveObjectPath.IsEmpty())
1964   Объявляет — const FString PackagePath = FPackageName::ObjectPathToPackageName(SaveObjectPath);
1965   Объявляет — const FString AssetName = FPaths::GetBaseFilename(PackagePath, true);
1967   Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("CreateSharedVariablesAsset", "Creating new Shared Variables Asset {0}"), FText::FromString(AssetName));
1968   Объявляет — FScopedTransaction Transaction(FormattedMessage);
1970   Объявляет — UPackage* Package = CreatePackage(*PackagePath);
1971   Вызывает Package->Modify()
1973   Объявляет — UUAFSharedVariablesFactory* Factory = NewObject<UUAFSharedVariablesFactory>(GetTransientPackage());
1974   Объявляет — UUAFSharedVariables* NewSharedVariables = CastChecked<UUAFSharedVariables>(Factory->FactoryCreateNew(UUAFSharedVariables::StaticClass(), Package, *AssetName, RF_Public | RF_Standalone | RF_Transactional, nullptr, nullptr, NAME_None));
1975   Вызывает check(NewSharedVariables)
1977   Перебор — for (UAnimNextVariableEntry* Entry : EntriesToMove)
1980     Вызывает Entry->SetExportAccessSpecifier(EAnimNextExportAccessSpecifier::Public)
1982     Вызывает UniqueOuterEditorDatas.AddUnique(Entry->GetTypedOuter<UUAFRigVMAssetEditorData>())
1983     Вызывает UncookedOnly::FUtils::MoveVariableToAsset(Entry, NewSharedVariables)
1986   Перебор — for (UUAFRigVMAssetEditorData* OuterEditorData : UniqueOuterEditorDatas)
1988     Вызывает OuterEditorData->AddSharedVariables(NewSharedVariables)
1992   Вызывает FAssetRegistryModule::AssetCreated(NewSharedVariables)
1993   Вызывает NewSharedVariables->MarkPackageDirty()
```

<a id="sym-341604"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets::__anone93f844f3802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1919 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets::__anone93f844f3802(const FVariablesOutlinerEntryItem& VariableItem)
```

Лямбда AST · строки 1919–1924

```
1918 Захват лямбды — [&EntriesToMove]
1920 Если (UAnimNextVariableEntry* VariableEntry = VariableItem.WeakEntry.Get())
1922   Вызывает EntriesToMove.Add(VariableEntry)
```

<a id="sym-341605"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 1997 · function

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets() const
```

AST · строки 1997–2050

```
1999 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
2000 Объявляет — const bool bSelectionOnlyContainsVariables = Selection.Num() == Selection.Num<FVariablesOutlinerEntryItem>();
2001 Объявляет — const bool bSelectionOnlyContainsSingleAsset = Selection.Num() == 1 && Selection.Num<FOutlinerAssetItem>() == 1;
2003 Объявляет — bool bSelectionContainsNativeSharedVariablesStructProperty = false;
2006 Объявляет — TMap<const UUAFRigVMAssetEditorData*, int32> EditorDataToNumRemainingVariables;
2007 Вызывает Selection.ForEachItem<FVariablesOutlinerEntryItem>([&EditorDataToNumRemainingVariables, &bSelectionContainsNativeSharedVariablesStructProperty](const FVariablesOutlinerEntryItem& Item) { if (const UAnimNextVariableEntry* VariableEntry = Item.WeakEntry.Get()) { if (const UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(VariableEntry->GetOuter())) { if (int32* ExistingEntryValue = EditorDataToNumRemainingVariables.Find(EditorData)) { --(*ExistingEntryValue); } else { int32 NumVariables = 0; EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&NumVariables](const UAnimNextVariableEntry* Entry) { ++NumVariables; return true; }); EditorDataToNumRemainingVariables.Add(EditorData, NumVariables - 1); } } } else if (const FSceneOutlinerTreeItemPtr& Parent = Item.GetParent(); Parent->IsA<FVariablesOutlinerStructSharedVariablesItem>()) { bSelectionContainsNativeSharedVariablesStructProperty = true; return false; } return true; })
2039 Если (bSelectionContainsNativeSharedVariablesStructProperty)
2041   Возвращает false
2044 Объявляет — TArray<int32> NumRemainVariablesArray;
2046 Вызывает EditorDataToNumRemainingVariables.GenerateValueArray(NumRemainVariablesArray)
2047 Объявляет — const bool bMoveWillLeaveEmptyAsset = NumRemainVariablesArray.Contains(0);
2049 Возвращает (bSelectionOnlyContainsVariables && !bMoveWillLeaveEmptyAsset) || bSelectionOnlyContainsSingleAsset
```

<a id="sym-341606"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets::__anone93f844f3902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 2008 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets::__anone93f844f3902(const FVariablesOutlinerEntryItem& Item)
```

Лямбда AST · строки 2008–2037

```
2007 Захват лямбды — [&EditorDataToNumRemainingVariables, &bSelectionContainsNativeSharedVariablesStructProperty]
2009 Если (const UAnimNextVariableEntry* VariableEntry = Item.WeakEntry.Get())
2011   Если (const UUAFRigVMAssetEditorData* EditorData = CastChecked<UUAFRigVMAssetEditorData>(VariableEntry->GetOuter()))
2013     Если (int32* ExistingEntryValue = EditorDataToNumRemainingVariables.Find(EditorData))
2015       Операция — --(*ExistingEntryValue)
2017     Иначе
2019       Объявляет — int32 NumVariables = 0;
2020       Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([&NumVariables](const UAnimNextVariableEntry* Entry) { ++NumVariables; return true; })
2026       Вызывает EditorDataToNumRemainingVariables.Add(EditorData, NumVariables - 1)
2030 Иначе
2030   Если (const FSceneOutlinerTreeItemPtr& Parent = Item.GetParent(); Parent->IsA<FVariablesOutlinerStructSharedVariablesItem>())
2032     Записывает в bSelectionContainsNativeSharedVariablesStructProperty значение true
2033     Возвращает false
2036 Возвращает true
```

<a id="sym-341607"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets::__anone93f844f3902::__anone93f844f3a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.cpp, строка 2021 · function

```
UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets::__anone93f844f3902::__anone93f844f3a02(const UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 2021–2024

```
2020 Захват лямбды — [&NumVariables]
2022 Операция — ++NumVariables
2023 Возвращает true
```

<a id="sym-341608"></a>

## FVariableClipboardData::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 48 · function

```
bool FVariableClipboardData::operator ==(const FVariableClipboardData & Other) const
```

AST · строки 48–58

```
50 Возвращает ParameterName == Other.ParameterName && Type == Other.Type && Binding.BindingData == Other.Binding.BindingData && Access == Other.Access && Comment == Other.Comment && Category == Other.Category && SoftSourceObjectPath == Other.SoftSourceObjectPath && DefaultValue == Other.DefaultValue
```

<a id="sym-341609"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 81 · prototype

```
UE::UAF::Editor::FVariablesOutlinerMode::FVariablesOutlinerMode(SCommonOutliner * InOutliner,const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-341610"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::HandleItemSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 84 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::HandleItemSelection(const FSceneOutlinerItemSelection & Selection) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341538)

Комментарий исходника

```
Begin FCommonOutlinerMode overrides
```

<a id="sym-341611"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 85 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::RegisterToolMenus()
```

[Разбор связанной реализации](symbols-0342.md#sym-341513)

<a id="sym-341612"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 86 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341517)

<a id="sym-341613"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 87 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategoryItem(TSharedPtr<FOutlinerCategoryItem> EntryItem,TSharedPtr<FOutlinerCategoryItem> BeforeItem) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341531)

<a id="sym-341614"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 88 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::ReorderCategory(const FString & CategoryName,const FString & BeforeCategoryName,UUAFRigVMAsset * Asset) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341532)

<a id="sym-341615"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 89 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::MoveCategoryToAsset(const FString & CategoryPath,UUAFRigVMAsset * FromAsset,UUAFRigVMAsset * ToAsset) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341533)

<a id="sym-341616"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 93 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Rebuild()
```

[Разбор связанной реализации](symbols-0342.md#sym-341537)

Комментарий исходника

```
Begin ISceneOutlinerMode overrides
```

<a id="sym-341617"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 94 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341539)

<a id="sym-341618"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 95 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

[Разбор связанной реализации](symbols-0342.md#sym-341540)

<a id="sym-341619"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::UpdateOperationDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 96 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341530)

<a id="sym-341620"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 97 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::PopulateNewVariableToolMenuEntries(UToolMenu * InMenu,bool bAddSeparator)
```

[Разбор связанной реализации](symbols-0342.md#sym-341583)

<a id="sym-341621"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CreateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 99 · prototype

```
TUniquePtr<ISceneOutlinerHierarchy> UE::UAF::Editor::FVariablesOutlinerMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-0342.md#sym-341541)

<a id="sym-341622"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 104 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Rename() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341542)

Комментарий исходника

```
QQ begin/end overrides
```

<a id="sym-341623"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 105 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanRename() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341543)

<a id="sym-341624"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 107 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Delete() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341544)

<a id="sym-341625"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 108 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanDelete() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341546)

<a id="sym-341626"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Copy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 110 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Copy() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341551)

<a id="sym-341627"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCopy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 111 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341548)

<a id="sym-341628"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Cut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 113 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Cut() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341560)

<a id="sym-341629"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 114 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCut() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341557)

<a id="sym-341630"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Paste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 116 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Paste() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341571)

<a id="sym-341631"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanPaste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 117 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341570)

<a id="sym-341632"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 119 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::CheckOverlappingVariableNamesRecursively(const UUAFRigVMAssetEditorData * EditorData,const TArray<FName> & BaseVariableNames,TMap<FName,FSoftObjectPath> & OutOverlappingVariableNames) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341567)

<a id="sym-341633"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 120 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::AddCategory(TWeakObjectPtr<UUAFRigVMAssetEditorData> InWeakEditorData) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341573)

<a id="sym-341634"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 122 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::Duplicate() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341576)

<a id="sym-341635"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 123 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanDuplicate() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341578)

<a id="sym-341636"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::FindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 125 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::FindReferences(ESearchScope InSearchScope) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341580)

<a id="sym-341637"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanFindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 126 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanFindReferences() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341581)

<a id="sym-341638"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::IsFindReferencesVisible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 127 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::IsFindReferencesVisible(ESearchScope InSearchScope) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341582)

<a id="sym-341639"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::IsAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 129 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::IsAsset() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341601)

<a id="sym-341640"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 131 · prototype

```
void UE::UAF::Editor::FVariablesOutlinerMode::CreateSharedVariablesAssets() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341603)

<a id="sym-341641"></a>

## UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerMode.h, строка 132 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerMode::CanCreateSharedVariablesAssets() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341605)

<a id="sym-341642"></a>

## UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 34 · function

```
UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::SLATE_BEGIN_ARGS(SVariablesOutlinerRigVMSharedVariablesLabel)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-341643"></a>

## UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 35 · function

```
UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 35–76

```
39 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
40 Записывает в TreeItem значение StaticCastSharedRef<FVariablesOutlinerRigVMAssetSharedVariablesItem>(InTreeItem.AsShared())
42 Объявляет — FText AssetName;
43 Если (const IRigVMRuntimeAssetInterface* RigVMAssetInterface = InTreeItem.RigVMAsset.GetInterface())
45   Записывает в AssetName значение FText::FromString(RigVMAssetInterface->GetEditorOnlyData()->GetPathName())
47 Иначе
49   Записывает в AssetName значение LOCTEXT("UnknownAssetName", "Unknown Asset")
52 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText(FText::Format(LOCTEXT("ImportedVariablesFormat", "Shared variables from '{0}'"), AssetName)) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UUserDefinedStruct::StaticClass())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SNew(STextBlock) .Font(FStyleFonts::Get().NormalBold) .Text(this, &SVariablesOutlinerRigVMSharedVariablesLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SVariablesOutlinerRigVMSharedVariablesLabel::GetForegroundColor) ] ]
```

<a id="sym-341644"></a>

## UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 78 · function

```
FText UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::GetDisplayText() const
```

AST · строки 78–85

```
80 Если (const TSharedPtr<FVariablesOutlinerRigVMAssetSharedVariablesItem> Item = TreeItem.Pin())
82   Возвращает FText::FromString(Item->GetDisplayString())
84 Возвращает FText()
```

<a id="sym-341645"></a>

## UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 87 · function

```
FSlateColor UE::UAF::Editor::SVariablesOutlinerRigVMSharedVariablesLabel::GetForegroundColor() const
```

AST · строки 87–95

```
89 Объявляет — TOptional<FLinearColor> BaseColor;
90 Если (TreeItem.IsValid())
92   Записывает в BaseColor значение FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem.Pin())
94 Возвращает BaseColor.IsSet() ? BaseColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-341646"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::FVariablesOutlinerRigVMAssetSharedVariablesItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 102 · function

```
UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::FVariablesOutlinerRigVMAssetSharedVariablesItem(const TScriptInterface<const IRigVMRuntimeAssetInterface> & InRigVMAsset)
```

AST · строки 102–106

```
103 Инициализирует — : FOutlinerItem(FVariablesOutlinerRigVMAssetSharedVariablesItem::Type, {nullptr, 0}) , RigVMAsset(InRigVMAsset)
105 Пустое тело функции.
```

<a id="sym-341647"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 108 · function

```
bool UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::IsValid() const
```

Результат определяет оператор != для левого операнда RigVMAsset и правого операнда nullptr.

AST · строки 108–111

```
110 Возвращает RigVMAsset != nullptr
```

<a id="sym-341648"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 113 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetID() const
```

AST · строки 113–122

```
115 Если (RigVMAsset)
117   Объявляет — const FSoftObjectPath Path = RigVMAsset.GetObject()->GetPathName();
118   Возвращает GetTypeHash(Path)
121 Возвращает GetTypeHash(RigVMAsset)
```

<a id="sym-341649"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 124 · function

```
FString UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetDisplayString() const
```

AST · строки 124–132

```
126 Если (RigVMAsset == nullptr)
128   Возвращает FString()
131 Возвращает RigVMAsset.GetObject()->GetName()
```

<a id="sym-341650"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 134 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SVariablesOutlinerRigVMSharedVariablesLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает SNew(SVariablesOutlinerRigVMSharedVariablesLabel, *this, Outliner, InRow)
```

<a id="sym-341651"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.cpp, строка 139 · function

```
FString UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetPackageName() const
```

AST · строки 139–147

```
141 Если (RigVMAsset == nullptr)
143   Возвращает ISceneOutlinerTreeItem::GetPackageName()
146 Возвращает RigVMAsset.GetObject()->GetPackage()->GetName()
```

<a id="sym-341652"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::FVariablesOutlinerRigVMAssetSharedVariablesItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 20 · prototype

```
UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::FVariablesOutlinerRigVMAssetSharedVariablesItem(const TScriptInterface<const IRigVMRuntimeAssetInterface> & InRigVMAsset)
```

[Разбор связанной реализации](symbols-0342.md#sym-341646)

<a id="sym-341653"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 23 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::IsValid() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341647)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-341654"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 24 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetID() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341648)

<a id="sym-341655"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 25 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341649)

<a id="sym-341656"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 26 · function

```
bool UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-341657"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0342.md#sym-341650)

<a id="sym-341658"></a>

## UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerRigVMAssetSharedVariablesItem.h, строка 28 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerRigVMAssetSharedVariablesItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341651)

<a id="sym-341659"></a>

## UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 34 · function

```
UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::SLATE_BEGIN_ARGS(SVariablesOutlinerStructSharedVariablesLabel)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-341660"></a>

## UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 35 · function

```
UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 35–76

```
39 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
40 Записывает в TreeItem значение StaticCastSharedRef<FVariablesOutlinerStructSharedVariablesItem>(InTreeItem.AsShared())
42 Объявляет — FText AssetName;
43 Если (const UScriptStruct* Struct = InTreeItem.Struct.Get())
45   Записывает в AssetName значение FText::FromString(Struct->GetPathName())
47 Иначе
49   Записывает в AssetName значение LOCTEXT("UnknownAssetName", "Unknown Asset")
52 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText(FText::Format(LOCTEXT("ImportedVariablesFormat", "Shared variables from '{0}'"), AssetName)) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UUserDefinedStruct::StaticClass())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SNew(STextBlock) .Font(FStyleFonts::Get().NormalBold) .Text(this, &SVariablesOutlinerStructSharedVariablesLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SVariablesOutlinerStructSharedVariablesLabel::GetForegroundColor) ] ]
```

<a id="sym-341661"></a>

## UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 78 · function

```
FText UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::GetDisplayText() const
```

AST · строки 78–85

```
80 Если (const TSharedPtr<FVariablesOutlinerStructSharedVariablesItem> Item = TreeItem.Pin())
82   Возвращает FText::FromString(Item->GetDisplayString())
84 Возвращает FText()
```

<a id="sym-341662"></a>

## UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 87 · function

```
FSlateColor UE::UAF::Editor::SVariablesOutlinerStructSharedVariablesLabel::GetForegroundColor() const
```

AST · строки 87–95

```
89 Объявляет — TOptional<FLinearColor> BaseColor;
90 Если (TreeItem.IsValid())
92   Записывает в BaseColor значение FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem.Pin())
94 Возвращает BaseColor.IsSet() ? BaseColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-341663"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::FVariablesOutlinerStructSharedVariablesItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 102 · function

```
UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::FVariablesOutlinerStructSharedVariablesItem(const TObjectPtr<const UScriptStruct> InStruct)
```

AST · строки 102–106

```
103 Инициализирует — : FOutlinerItem(FVariablesOutlinerStructSharedVariablesItem::Type, {nullptr, 0}) , Struct(InStruct)
105 Пустое тело функции.
```

<a id="sym-341664"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 108 · function

```
bool UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::IsValid() const
```

Результат определяет оператор != для левого операнда Struct и правого операнда nullptr.

AST · строки 108–111

```
110 Возвращает Struct != nullptr
```

<a id="sym-341665"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 113 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetID() const
```

AST · строки 113–122

```
115 Если (Struct)
117   Объявляет — const FSoftObjectPath Path = Struct;
118   Возвращает GetTypeHash(Path)
121 Возвращает GetTypeHash(Struct)
```

<a id="sym-341666"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 124 · function

```
FString UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetDisplayString() const
```

AST · строки 124–132

```
126 Если (Struct == nullptr)
128   Возвращает FString()
131 Возвращает Struct->GetName()
```

<a id="sym-341667"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 134 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SVariablesOutlinerStructSharedVariablesLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает SNew(SVariablesOutlinerStructSharedVariablesLabel, *this, Outliner, InRow)
```

<a id="sym-341668"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.cpp, строка 139 · function

```
FString UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetPackageName() const
```

AST · строки 139–147

```
141 Если (Struct == nullptr)
143   Возвращает ISceneOutlinerTreeItem::GetPackageName()
146 Возвращает Struct->GetPackage()->GetName()
```

<a id="sym-341669"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::FVariablesOutlinerStructSharedVariablesItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 19 · prototype

```
UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::FVariablesOutlinerStructSharedVariablesItem(const TObjectPtr<const UScriptStruct> InStruct)
```

[Разбор связанной реализации](symbols-0342.md#sym-341663)

<a id="sym-341670"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 22 · prototype

```
bool UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::IsValid() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341664)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-341671"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 23 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetID() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341665)

<a id="sym-341672"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 24 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341666)

<a id="sym-341673"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 25 · function

```
bool UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-341674"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0342.md#sym-341667)

<a id="sym-341675"></a>

## UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/Outliner/VariablesOutlinerStructSharedVariablesItem.h, строка 27 · prototype

```
FString UE::UAF::Editor::FVariablesOutlinerStructSharedVariablesItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341668)

<a id="sym-341676"></a>

## UE::UAF::Editor::SGraphPinVariableReference::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 26 · function

```
void UE::UAF::Editor::SGraphPinVariableReference::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 26–56

```
28 Записывает в Node значение InPin->GetOwningNode()
30 Если (InArgs._FilterType.IsValid())
32   Записывает в FilterType значение InArgs._FilterType
34 Иначе
36   Объявляет — const FString AllowedType = Node->GetPinMetaData(InPin->GetFName(),"AllowedType");
37   Записывает в FilterType значение FAnimNextParamType::FromString(AllowedType)
40 Записывает в bIsContextSensitive значение Node->GetPinMetaData(InPin->GetFName(),"ShowAll") != TEXT("true")
42 Если (UUAFRigVMAsset* Asset = Node->GetTypedOuter<UUAFRigVMAsset>())
44   Записывает в WeakFilterAsset значение Asset
47 Вызывает check(CastChecked<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()) == FAnimNextVariableReference::StaticStruct())
48 Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node))
50   Записывает в ModelPin значение RigVMEdGraphNode->GetModelPinFromPinPath(InPin->GetName())
51   Вызывает ensure(ModelPin)
52   Вызывает RigVMEdGraphNode->GetModel()->OnModified().AddSP(this, &SGraphPinVariableReference::HandleGraphModified)
55 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
```

<a id="sym-341677"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 58 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget()
```

AST · строки 58–174

```
60 Объявляет — FVariablePickerArgs Args;
62 Вызывает UpdateCachedData()
64 Записывает в Args.OnVariablePicked значение FOnVariablePicked::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { { FScopedTransaction Transaction(LOCTEXT("SelectVariable", "Select Variable")); FAnimNextVariableReference Reference = FAnimNextVariableReference(InVariableReference); FString ValueAsString; { FAnimNextVariableReference::StaticStruct()->ExportText(ValueAsString, &Reference, nullptr, nullptr, PPF_None, nullptr); } GraphPinObj->Modify(); GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueAsString); } UpdateCachedData(); })
82 Если (WeakFilterAsset.Get() != nullptr)
84   Записывает в OnIsContextSensitiveDelegate значение FOnIsContextSensitive::CreateLambda([this]() { return bIsContextSensitive; })
89   Записывает в Args.OnIsContextSensitive значение &OnIsContextSensitiveDelegate
90   Записывает в Args.OnContextSensitivityChanged значение FOnContextSensitivityChanged::CreateLambda([this](bool bInIsContextSensitive) { bIsContextSensitive = bInIsContextSensitive; })
95   Записывает в Args.OnGetIncludeExcludeFilter значение FOnGetIncludeExcludeFilter::CreateLambda([this](EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter) { // If we are context-sensitive and we have an asset, we allow private variable references from that asset if (bIsContextSensitive && WeakFilterAsset.Get()) { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } else { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } })
111 Записывает в Args.OnFilterVariable значение FOnFilterVariable::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference) { const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get(); if (FilterAsset == nullptr || !bIsContextSensitive) { return EFilterVariableResult::Include; } if (FilterAsset != nullptr) { FSoftObjectPath FilterAssetPath(FilterAsset); if (InVariableReference.GetSoftObjectPath() == FilterAssetPath) { return EFilterVariableResult::Include; } } return EFilterVariableResult::Exclude; })
131 Если (FilterType.IsValid())
133   Записывает в Args.CompatibleTypes значение { FilterType }
136 Записывает в Args.OnFilterVariableType значение FOnFilterVariableType::CreateLambda([this](const FAnimNextParamType& InParamType) -> EFilterVariableResult { if(InParamType.IsValid()) { const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument(); if(!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE) { return EFilterVariableResult::Exclude; } } if(ModelPin && ModelPin->IsLinked()) { const FAnimNextParamType Type = FAnimNextParamType::FromRigVMTemplateArgument(ModelPin->GetTemplateArgumentType()); if(!Type.IsValid() || !FParamUtils::GetCompatibility(Type, InParamType).IsCompatibleWithDataLoss()) { return EFilterVariableResult::Exclude; } } return EFilterVariableResult::Include; })
159 Возвращает SNew(SBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) [ SAssignNew(PickerCombo, SVariablePickerCombo) .PickerArgs(Args) .OnGetVariableReference_Lambda([this]() { return CachedVariableReference; }) .OnGetVariableType_Lambda([this]() { return CachedType; }) ]
```

<a id="sym-341678"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 65 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0102(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 65–80

```
64 Захват лямбды — [this]
67 Объявляет — FScopedTransaction Transaction(LOCTEXT("SelectVariable", "Select Variable"));
69 Объявляет — FAnimNextVariableReference Reference = FAnimNextVariableReference(InVariableReference);
70 Объявляет — FString ValueAsString;
72 Вызывает FAnimNextVariableReference::StaticStruct()->ExportText(ValueAsString, &Reference, nullptr, nullptr, PPF_None, nullptr)
75 Вызывает GraphPinObj->Modify()
76 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueAsString)
79 Вызывает UpdateCachedData()
```

<a id="sym-341679"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 85 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0202()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает bIsContextSensitive
```

<a id="sym-341680"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 91 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0302(bool bInIsContextSensitive)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Записывает в bIsContextSensitive значение bInIsContextSensitive
```

<a id="sym-341681"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 96 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0402(EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter)
```

Лямбда AST · строки 96–108

```
95 Захват лямбды — [this]
98 Если (bIsContextSensitive && WeakFilterAsset.Get())
100   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared
101   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
103 Иначе
105   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public
106   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
```

<a id="sym-341682"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 112 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0502(const FAnimNextSoftVariableReference& InVariableReference)
```

Лямбда AST · строки 112–129

```
111 Захват лямбды — [this]
113 Объявляет — const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get();
114 Если (FilterAsset == nullptr || !bIsContextSensitive)
116   Возвращает EFilterVariableResult::Include
119 Если (FilterAsset != nullptr)
121   Объявляет — FSoftObjectPath FilterAssetPath(FilterAsset);
122   Если (InVariableReference.GetSoftObjectPath() == FilterAssetPath)
124     Возвращает EFilterVariableResult::Include
128 Возвращает EFilterVariableResult::Exclude
```

<a id="sym-341683"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 137 · function

```
EFilterVariableResult UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0602(const FAnimNextParamType& InParamType)
```

Лямбда AST · строки 137–157

```
136 Захват лямбды — [this]
138 Если (InParamType.IsValid())
140   Объявляет — const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument();
141   Если (!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE)
143     Возвращает EFilterVariableResult::Exclude
147 Если (ModelPin && ModelPin->IsLinked())
149   Объявляет — const FAnimNextParamType Type = FAnimNextParamType::FromRigVMTemplateArgument(ModelPin->GetTemplateArgumentType());
150   Если (!Type.IsValid() || !FParamUtils::GetCompatibility(Type, InParamType).IsCompatibleWithDataLoss())
152     Возвращает EFilterVariableResult::Exclude
156 Возвращает EFilterVariableResult::Include
```

<a id="sym-341684"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 166 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0702()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [this]
167 Возвращает CachedVariableReference
```

<a id="sym-341685"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 170 · function

```
UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget::__anon88ec315f0802()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает CachedType
```

<a id="sym-341686"></a>

## UE::UAF::Editor::SGraphPinVariableReference::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 176 · function

```
void UE::UAF::Editor::SGraphPinVariableReference::UpdateCachedData()
```

AST · строки 176–204

```
178 Объявляет — TStringBuilder<256> DefaultValueBuilder;
179 Если (ModelPin)
181   Вызывает DefaultValueBuilder.Append(ModelPin->GetDefaultValue())
183 Иначе
183   Если (GraphPinObj)
185     Вызывает DefaultValueBuilder.Append(GraphPinObj->DefaultValue)
188 Если (DefaultValueBuilder.Len() > 0)
190   Объявляет — FAnimNextVariableReference VariableReference;
191   Вызывает FAnimNextVariableReference::StaticStruct()->ImportText(DefaultValueBuilder.ToString(), &VariableReference, nullptr, PPF_None, nullptr, FAnimNextVariableReference::StaticStruct()->GetName())
192   Записывает в CachedVariableReference значение FAnimNextSoftVariableReference(VariableReference)
195 Если (!CachedVariableReference.IsNone())
197   Записывает в CachedType значение UncookedOnly::FUtils::FindVariableType(CachedVariableReference)
200 Если (PickerCombo.IsValid())
202   Вызывает PickerCombo->RequestRefresh()
```

<a id="sym-341687"></a>

## UE::UAF::Editor::SGraphPinVariableReference::HandleGraphModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.cpp, строка 206 · function

```
void UE::UAF::Editor::SGraphPinVariableReference::HandleGraphModified(ERigVMGraphNotifType InType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 206–216

```
208 Выбор ветви — switch (InType)
210   Ветка ERigVMGraphNotifType::PinDefaultValueChanged
211     Вызывает UpdateCachedData()
212     Выходит из ближайшего цикла или switch — break;
213   Ветка default
214     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-341688"></a>

## UE::UAF::Editor::SGraphPinVariableReference::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.h, строка 26 · function

```
UE::UAF::Editor::SGraphPinVariableReference::SLATE_BEGIN_ARGS(SGraphPinVariableReference)
```

AST · строки 26–28

```
27 Инициализирует — : _GraphNode(nullptr)
28 Пустое тело функции.
```

<a id="sym-341689"></a>

## UE::UAF::Editor::SGraphPinVariableReference::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.h, строка 30 · prototype

```
UE::UAF::Editor::SGraphPinVariableReference::SLATE_ARGUMENT(UEdGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-341690"></a>

## UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SGraphPinVariableReference::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0342.md#sym-341677)

<a id="sym-341691"></a>

## UE::UAF::Editor::SGraphPinVariableReference::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.h, строка 41 · prototype

```
void UE::UAF::Editor::SGraphPinVariableReference::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0342.md#sym-341686)

<a id="sym-341692"></a>

## UE::UAF::Editor::SGraphPinVariableReference::HandleGraphModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SGraphPinVariableReference.h, строка 43 · prototype

```
void UE::UAF::Editor::SGraphPinVariableReference::HandleGraphModified(ERigVMGraphNotifType InType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0342.md#sym-341687)

<a id="sym-341693"></a>

## UE::UAF::Editor::SVariablePicker::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 22 · function

```
void UE::UAF::Editor::SVariablePicker::Construct(const FArguments & InArgs)
```

AST · строки 22–85

```
24 Записывает в Args значение InArgs._Args
26 Записывает в FieldIterator значение MakeUnique<FFieldIterator>()
27 Записывает в FieldIterator->Outer значение this
28 Записывает в FieldIterator->CompatibleTypes значение Args.CompatibleTypes
29 Объявляет — const bool bAutoExpand = Args.CompatibleTypes.Num() > 0;
30 Записывает в FieldIterator->bAllowStructExpansion значение Args.bAllowStructExpansion || bAutoExpand
31 Записывает в FieldExpander.bAllowStructExpansion значение Args.bAllowStructExpansion || bAutoExpand
33 Операция — ChildSlot [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) .Padding(2.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PropertyViewer, UE::PropertyViewer::SPropertyViewer) .OnSelectionChanged(this, &SVariablePicker::HandleFieldPicked) .OnGenerateContainer(this, &SVariablePicker::HandleGenerateContainer) .FieldIterator(FieldIterator.Get()) .FieldExpander(&FieldExpander) .bShowSearchBox(true) .bFocusSearchBox(Args.bFocusSearchWidget) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 2.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ContextSensitiveTooltip", "Whether to only display variables that are valid in the current context")) .Visibility_Lambda([this]() { return Args.OnIsContextSensitive && Args.OnIsContextSensitive->IsBound() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([this]() { if (Args.OnIsContextSensitive && Args.OnIsContextSensitive->IsBound()) { return Args.OnIsContextSensitive->Execute() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { Args.OnContextSensitivityChanged.ExecuteIfBound(InState == ECheckBoxState::Checked); RefreshEntries(); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ContextSensitive", "Context Sensitive")) ] ] ] ]
84 Вызывает RefreshEntries()
```

<a id="sym-341694"></a>

## UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 59 · function

```
UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950102()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this]
60 Возвращает Args.OnIsContextSensitive && Args.OnIsContextSensitive->IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-341695"></a>

## UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 63 · function

```
UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950202()
```

Лямбда AST · строки 63–69

```
62 Захват лямбды — [this]
64 Если (Args.OnIsContextSensitive && Args.OnIsContextSensitive->IsBound())
66   Возвращает Args.OnIsContextSensitive->Execute() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
68 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-341696"></a>

## UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 71 · function

```
UE::UAF::Editor::SVariablePicker::Construct::__anon305b0e950302(ECheckBoxState InState)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this]
72 Вызывает Args.OnContextSensitivityChanged.ExecuteIfBound(InState == ECheckBoxState::Checked)
73 Вызывает RefreshEntries()
```

<a id="sym-341697"></a>

## UE::UAF::Editor::SVariablePicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 87 · function

```
void UE::UAF::Editor::SVariablePicker::RefreshEntries()
```

AST · строки 87–159

```
89 Вызывает PropertyViewer->RemoveAll()
90 Вызывает CachedContainers.Reset()
91 Вызывает ContainerMap.Reset()
93 Объявляет — EAnimNextExportedVariableFlags FlagInclusionFilter = Args.FlagInclusionFilter;
94 Объявляет — EAnimNextExportedVariableFlags FlagExclusionFilter = Args.FlagExclusionFilter;
95 Вызывает Args.OnGetIncludeExcludeFilter.ExecuteIfBound(FlagInclusionFilter, FlagExclusionFilter)
98 Объявляет — TMap<FAssetData, FAnimNextAssetRegistryExports> Exports;
99 Если (UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry<FAnimNextVariableDeclarationData>(Exports))
101   Перебор — for(const TPair<FAssetData, FAnimNextAssetRegistryExports>& ExportPair : Exports)
103     Если (ExportPair.Value.Exports.Num() > 0)
106       Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
107       Вызывает PropertyDescs.Reserve(ExportPair.Value.Exports.Num())
108       Перебор — for(const FAnimNextExport& Export : ExportPair.Value.Exports)
110         Если (const FAnimNextVariableDeclarationData* VariableEntry = Export.Data.GetPtr<FAnimNextVariableDeclarationData>())
112           Объявляет — const bool bHasInclusionFlags = EnumHasAllFlags(static_cast<EAnimNextExportedVariableFlags>(VariableEntry->Flags), FlagInclusionFilter);
113           Объявляет — const bool bHasExclusionFlags = EnumHasAnyFlags(static_cast<EAnimNextExportedVariableFlags>(VariableEntry->Flags), FlagExclusionFilter);
115           Если (bHasInclusionFlags && !bHasExclusionFlags && Export.Identifier != NAME_None && VariableEntry->Type.IsValid())
117             Объявляет — const FAnimNextSoftVariableReference VariableReference = FAnimNextSoftVariableReference::FromName(Export.Identifier, ExportPair.Key.ToSoftObjectPath());
118             Если (!Args.OnFilterVariable.IsBound() || Args.OnFilterVariable.Execute(VariableReference) == EFilterVariableResult::Include)
120               Объявляет — bool bPassesTypeFilter = IsDirectlyCompatible(VariableEntry->Type);
122               Если (!bPassesTypeFilter && FieldIterator->bAllowStructExpansion && VariableEntry->Type.GetValueType() == EPropertyBagPropertyType::Struct)
125                 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(VariableEntry->Type.GetValueTypeObject()))
127                   Объявляет — TSet<const UScriptStruct*> Visited;
128                   Записывает в bPassesTypeFilter значение HasCompatibleLeaf(ScriptStruct, Visited)
132               Если (bPassesTypeFilter && Args.OnFilterVariableType.IsBound())
134                 Записывает в bPassesTypeFilter значение (Args.OnFilterVariableType.Execute(VariableEntry->Type) == EFilterVariableResult::Include)
137               Если (bPassesTypeFilter)
139                 Вызывает PropertyDescs.Emplace(Export.Identifier, VariableEntry->Type.GetContainerType(), VariableEntry->Type.GetValueType(), VariableEntry->Type.GetValueTypeObject())
146       Если (PropertyDescs.Num() > 0)
148         Объявляет — const FText DisplayName = FText::FromName(ExportPair.Key.AssetName);
149         Объявляет — const FText TooltipText = FText::FromString(ExportPair.Key.GetObjectPathString());
150         Объявляет — FContainerInfo& ContainerInfo = CachedContainers.Emplace_GetRef(DisplayName, TooltipText, ExportPair.Key, MakeUnique<FInstancedPropertyBag>());
151         Вызывает ContainerInfo.PropertyBag->AddProperties(PropertyDescs)
152         Объявляет — UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(ContainerInfo.PropertyBag.Get()->GetPropertyBagStruct(), DisplayName);
153         Вызывает ContainerMap.Add(Handle, CachedContainers.Num() - 1)
```

<a id="sym-341698"></a>

## UE::UAF::Editor::SVariablePicker::GetFieldInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 161 · function

```
bool UE::UAF::Editor::SVariablePicker::GetFieldInfo(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,const FFieldVariant & InField,FAnimNextSoftVariableReference & OutVariableReference,FAnimNextParamType & OutType) const
```

AST · строки 161–191

```
163 Если (const int32* ContainerIndexPtr = ContainerMap.Find(InHandle))
165   Объявляет — const FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr];
166   Если (FProperty* Property = InField.Get<FProperty>())
168     Объявляет — FSoftObjectPath ObjectPath = ContainerInfo.AssetData.ToSoftObjectPath();
169     Объявляет — UClass* AssetClass = ContainerInfo.AssetData.GetClass(EResolveClass::Yes);
171     Если (AssetClass != nullptr && AssetClass->IsChildOf(UBlueprint::StaticClass()))
176       Объявляет — FString GeneratedClassName = ContainerInfo.AssetData.GetObjectPathString() + TEXT("_C");
177       Записывает в ObjectPath значение GeneratedClassName
180     Записывает в OutVariableReference значение FAnimNextSoftVariableReference::FromName(Property->GetFName(), ObjectPath)
181     Записывает в OutType значение FAnimNextParamType::FromProperty(Property)
183     Возвращает true
186   Записывает в OutVariableReference значение FAnimNextSoftVariableReference()
187   Записывает в OutType значение FAnimNextParamType()
190 Возвращает false
```

<a id="sym-341699"></a>

## UE::UAF::Editor::SVariablePicker::HandleFieldPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 193 · function

```
void UE::UAF::Editor::SVariablePicker::HandleFieldPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TArrayView<const FFieldVariant> InFields,ESelectInfo::Type InSelectionType)
```

AST · строки 193–241

```
195 Если (InFields.Num() == 1)
197   Объявляет — FAnimNextParamType Type;
198   Объявляет — FAnimNextSoftVariableReference SoftVariableReference;
199   Если (GetFieldInfo(InHandle, InFields.Last(), SoftVariableReference, Type))
201     Если (!IsDirectlyCompatible(Type))
203       Завершает вызов без значения
206     Объявляет — const FAnimNextSoftVariableReference VariableReference = FAnimNextSoftVariableReference::FromName(SoftVariableReference.GetName(), SoftVariableReference.GetSoftObjectPath());
207     Если (ensure(Type.IsValid() && !VariableReference.IsNone()))
209       Вызывает Args.OnVariablePicked.ExecuteIfBound(VariableReference, Type)
213 Иначе
213   Если (InFields.Num() > 1 && Args.OnSubPropertyVariablePicked.IsBound())
216     Объявляет — FAnimNextParamType TopType;
217     Объявляет — FAnimNextSoftVariableReference TopVarRef;
218     Если (GetFieldInfo(InHandle, InFields[0], TopVarRef, TopType))
220       Объявляет — TArray<FName> PathNames;
221       Объявляет — FAnimNextParamType LeafType;
222       Цикл — for (int32 i = 1; i < InFields.Num(); ++i)
224         Если (FProperty* Prop = InFields[i].Get<FProperty>())
226           Вызывает PathNames.Add(Prop->GetFName())
227           Записывает в LeafType значение FAnimNextParamType::FromProperty(Prop)
230       Если (PathNames.Num() > 0 && LeafType.IsValid())
232         Если (!IsDirectlyCompatible(LeafType))
234           Завершает вызов без значения
237         Вызывает Args.OnSubPropertyVariablePicked.Execute(TopVarRef, PathNames, LeafType)
```

<a id="sym-341700"></a>

## UE::UAF::Editor::SVariablePicker::HandleGenerateContainer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 243 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SVariablePicker::HandleGenerateContainer(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TOptional<FText> InDisplayName)
```

AST · строки 243–271

```
245 Если (int32* ContainerIndexPtr = ContainerMap.Find(InHandle))
247   Если (CachedContainers.IsValidIndex(*ContainerIndexPtr))
249     Объявляет — FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr];
251     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("ClassIcon.Object")) ] +SHorizontalBox::Slot() .Padding(4.0f) [ SNew(STextBlock) .Text(ContainerInfo.DisplayName) .ToolTipText(ContainerInfo.TooltipText) ]
270 Возвращает SNullWidget::NullWidget
```

<a id="sym-341701"></a>

## UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 273 · function

```
TArray<FFieldVariant> UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields(const UStruct * Struct,const FName FieldName,const UStruct * ContainerStruct) const
```

Границы Ctags · строки 273–320

```
275 Объявляет — auto PassesFilterChecks = [this](const FProperty* InProperty) -> bool { if (!InProperty) { return false; } FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty); if (!Type.IsValid()) { return false; } if (!Outer->IsDirectlyCompatible(Type)) { return false; } if (Outer->Args.OnFilterVariableType.IsBound()) { return Outer->Args.OnFilterVariableType.Execute(Type) == EFilterVariableResult::Include; } return true; };
297 Объявляет — TArray<FFieldVariant> Result;
298 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
300   Объявляет — FProperty* Property = *PropertyIt;
301   Если (PassesFilterChecks(Property))
303     Вызывает Result.Add(FFieldVariant(Property))
305   Иначе
305     Если (bAllowStructExpansion)
308       Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
310         Объявляет — TSet<const UScriptStruct*> Visited;
311         Если (Outer->HasCompatibleLeaf(StructProp->Struct, Visited))
313           Вызывает Result.Add(FFieldVariant(Property))
319 Возвращает Result
```

<a id="sym-341702"></a>

## UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields::__anon305b0e950402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 276 · function

```
bool UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields::__anon305b0e950402(const FProperty* InProperty)
```

Лямбда AST · строки 276–295

```
275 Захват лямбды — [this]
277 Если (!InProperty)
279   Возвращает false
281 Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty);
282 Если (!Type.IsValid())
284   Возвращает false
286 Если (!Outer->IsDirectlyCompatible(Type))
288   Возвращает false
290 Если (Outer->Args.OnFilterVariableType.IsBound())
292   Возвращает Outer->Args.OnFilterVariableType.Execute(Type) == EFilterVariableResult::Include
294 Возвращает true
```

<a id="sym-341703"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 322 · function

```
TOptional<const UClass * > UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

Границы Ctags · строки 322–325

```
324 Возвращает TOptional<const UClass*>()
```

<a id="sym-341704"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandScriptStruct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 327 · function

```
bool UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandScriptStruct(const FStructProperty * StructProperty) const
```

Границы Ctags · строки 327–330

```
329 Возвращает bAllowStructExpansion
```

<a id="sym-341705"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::GetExpandedFunction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 332 · function

```
TOptional<const UStruct * > UE::UAF::Editor::SVariablePicker::FFieldExpander::GetExpandedFunction(const UFunction * Function) const
```

Границы Ctags · строки 332–335

```
334 Возвращает TOptional<const UStruct*>()
```

<a id="sym-341706"></a>

## UE::UAF::Editor::SVariablePicker::IsDirectlyCompatible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 337 · function

```
bool UE::UAF::Editor::SVariablePicker::IsDirectlyCompatible(const FAnimNextParamType & TestType) const
```

AST · строки 337–351

```
339 Если (Args.CompatibleTypes.IsEmpty())
341   Возвращает true
343 Перебор — for (const FAnimNextParamType& Compat : Args.CompatibleTypes)
345   Если (FParamUtils::GetCompatibility(Compat, TestType).IsCompatibleWithDataLoss())
347     Возвращает true
350 Возвращает false
```

<a id="sym-341707"></a>

## UE::UAF::Editor::SVariablePicker::HasCompatibleLeaf

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.cpp, строка 353 · function

```
bool UE::UAF::Editor::SVariablePicker::HasCompatibleLeaf(const UScriptStruct * Struct,TSet<const UScriptStruct * > & Visited) const
```

AST · строки 353–376

```
355 Если (!Struct || Visited.Contains(Struct))
357   Возвращает false
359 Вызывает Visited.Add(Struct)
360 Цикл — for (TFieldIterator<FProperty> PropIt(Struct); PropIt; ++PropIt)
362   Объявляет — FAnimNextParamType SubType = FAnimNextParamType::FromProperty(*PropIt);
363   Если (SubType.IsValid() && IsDirectlyCompatible(SubType))
365     Возвращает true
367   Если (const FStructProperty* SP = CastField<FStructProperty>(*PropIt))
369     Если (HasCompatibleLeaf(SP->Struct, Visited))
371       Возвращает true
375 Возвращает false
```

<a id="sym-341708"></a>

## UE::UAF::Editor::SVariablePicker::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 24 · function

```
UE::UAF::Editor::SVariablePicker::SLATE_BEGIN_ARGS(SVariablePicker)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-341709"></a>

## UE::UAF::Editor::SVariablePicker::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 26 · prototype

```
UE::UAF::Editor::SVariablePicker::SLATE_ARGUMENT(FVariablePickerArgs,Args)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-341710"></a>

## UE::UAF::Editor::SVariablePicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 33 · prototype

```
void UE::UAF::Editor::SVariablePicker::RefreshEntries()
```

[Разбор связанной реализации](symbols-0342.md#sym-341697)

<a id="sym-341711"></a>

## UE::UAF::Editor::SVariablePicker::GetFieldInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 35 · prototype

```
bool UE::UAF::Editor::SVariablePicker::GetFieldInfo(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,const FFieldVariant & InField,FAnimNextSoftVariableReference & OutVariableReference,FAnimNextParamType & OutType) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341698)

<a id="sym-341712"></a>

## UE::UAF::Editor::SVariablePicker::HandleFieldPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 37 · prototype

```
void UE::UAF::Editor::SVariablePicker::HandleFieldPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TArrayView<const FFieldVariant> InFields,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0342.md#sym-341699)

<a id="sym-341713"></a>

## UE::UAF::Editor::SVariablePicker::HandleGenerateContainer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SVariablePicker::HandleGenerateContainer(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TOptional<FText> InDisplayName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341700)

<a id="sym-341714"></a>

## UE::UAF::Editor::SVariablePicker::IsDirectlyCompatible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 43 · prototype

```
bool UE::UAF::Editor::SVariablePicker::IsDirectlyCompatible(const FAnimNextParamType & TestType) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341706)

Комментарий исходника

```
Returns true if TestType is directly compatible with any entry in Args.CompatibleTypes.
Returns true unconditionally when CompatibleTypes is empty.
```

<a id="sym-341715"></a>

## UE::UAF::Editor::SVariablePicker::HasCompatibleLeaf

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 46 · prototype

```
bool UE::UAF::Editor::SVariablePicker::HasCompatibleLeaf(const UScriptStruct * Struct,TSet<const UScriptStruct * > & Visited) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341707)

Комментарий исходника

```
Returns true if Struct has any directly-compatible leaf at any depth.
```

<a id="sym-341716"></a>

## UE::UAF::Editor::SVariablePicker::FFieldIterator::FFieldIterator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 61 · prototype

```
UE::UAF::Editor::SVariablePicker::FFieldIterator::FFieldIterator()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341717"></a>

## UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 63 · prototype

```
TArray<FFieldVariant> UE::UAF::Editor::SVariablePicker::FFieldIterator::GetFields(const UStruct * Struct,const FName FieldName,const UStruct * ContainerStruct) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341701)

<a id="sym-341718"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 73 · prototype

```
TOptional<const UClass * > UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341703)

<a id="sym-341719"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandScriptStruct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 74 · prototype

```
bool UE::UAF::Editor::SVariablePicker::FFieldExpander::CanExpandScriptStruct(const FStructProperty * StructProperty) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341704)

<a id="sym-341720"></a>

## UE::UAF::Editor::SVariablePicker::FFieldExpander::GetExpandedFunction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 75 · prototype

```
TOptional<const UStruct * > UE::UAF::Editor::SVariablePicker::FFieldExpander::GetExpandedFunction(const UFunction * Function) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341705)

<a id="sym-341721"></a>

## UE::UAF::Editor::SVariablePicker::FContainerInfo::FContainerInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePicker.h, строка 83 · function

```
UE::UAF::Editor::SVariablePicker::FContainerInfo::FContainerInfo(const FText & InDisplayName,const FText & InTooltipText,const FAssetData & InAssetData,TUniquePtr<FInstancedPropertyBag> && InPropertyBag)
```

AST · строки 83–88

```
84 Инициализирует — : DisplayName(InDisplayName) , TooltipText(InTooltipText) , PropertyBag(MoveTemp(InPropertyBag)) , AssetData(InAssetData)
88 Пустое тело функции.
```

<a id="sym-341722"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 15 · function

```
void UE::UAF::Editor::SVariablePickerCombo::Construct(const FArguments & InArgs)
```

AST · строки 15–98

```
17 Записывает в OnGetVariableReferenceDelegate значение InArgs._OnGetVariableReference
18 Записывает в OnGetVariableTypeDelegate значение InArgs._OnGetVariableType
19 Записывает в VariableName значение InArgs._VariableName
20 Записывает в VariableTooltip значение InArgs._VariableTooltip
22 Объявляет — FOnVariablePicked OnVariablePicked = InArgs._PickerArgs.OnVariablePicked;
23 Объявляет — FOnSubPropertyVariablePicked OnSubPropertyVariablePicked = InArgs._PickerArgs.OnSubPropertyVariablePicked;
25 Записывает в PickerArgs значение InArgs._PickerArgs
27 Записывает в PickerArgs.OnVariablePicked значение FOnVariablePicked::CreateSPLambda(this, [this, OnVariablePicked](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { FSlateApplication::Get().DismissAllMenus(); // Forward to the original delegate OnVariablePicked.ExecuteIfBound(InVariableReference, InType); RequestRefresh(); })
37 Записывает в PickerArgs.OnSubPropertyVariablePicked значение FOnSubPropertyVariablePicked::CreateSPLambda(this, [this, OnSubPropertyVariablePicked](const FAnimNextSoftVariableReference& InTopVarRef, const TArray<FName>& InSubPropertyPath, const FAnimNextParamType& InLeafType) { FSlateApplication::Get().DismissAllMenus(); // Forward to the original delegate OnSubPropertyVariablePicked.ExecuteIfBound(InTopVarRef, InSubPropertyPath, InLeafType); RequestRefresh(); })
47 Записывает в PickerArgs.bFocusSearchWidget значение true
49 Операция — ChildSlot [ SNew(SComboButton) .ToolTipText_Lambda([this]() { return CachedVariableNameTooltipText; }) .OnGetMenuContent_Lambda([this]() { return SNew(SVariablePicker) .Args(PickerArgs); }) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Image_Lambda([this]() { return Icon; }) .ColorAndOpacity_Lambda([this]() { return IconColor; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Text_Lambda([this]() { return CachedVariableNameText; }) ] ] ]
97 Вызывает RequestRefresh()
```

<a id="sym-341723"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 28 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50102(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 28–35

```
27 Захват лямбды — [this, OnVariablePicked]
29 Вызывает FSlateApplication::Get().DismissAllMenus()
32 Вызывает OnVariablePicked.ExecuteIfBound(InVariableReference, InType)
34 Вызывает RequestRefresh()
```

<a id="sym-341724"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 38 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50202(const FAnimNextSoftVariableReference& InTopVarRef, const TArray<FName>& InSubPropertyPath, const FAnimNextParamType& InLeafType)
```

Лямбда AST · строки 38–45

```
37 Захват лямбды — [this, OnSubPropertyVariablePicked]
39 Вызывает FSlateApplication::Get().DismissAllMenus()
42 Вызывает OnSubPropertyVariablePicked.ExecuteIfBound(InTopVarRef, InSubPropertyPath, InLeafType)
44 Вызывает RequestRefresh()
```

<a id="sym-341725"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 53 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50302()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Возвращает CachedVariableNameTooltipText
```

<a id="sym-341726"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 57 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50402()
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [this]
58 Возвращает SNew(SVariablePicker) .Args(PickerArgs)
```

<a id="sym-341727"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 73 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50502()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [this]
74 Возвращает Icon
```

<a id="sym-341728"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 77 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50602()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает IconColor
```

<a id="sym-341729"></a>

## UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 90 · function

```
UE::UAF::Editor::SVariablePickerCombo::Construct::__anon46ac51a50702()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает CachedVariableNameText
```

<a id="sym-341730"></a>

## UE::UAF::Editor::SVariablePickerCombo::RequestRefresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 100 · function

```
void UE::UAF::Editor::SVariablePickerCombo::RequestRefresh()
```

AST · строки 100–127

```
102 Если (!bRefreshRequested)
104   Записывает в bRefreshRequested значение true
105   Вызывает RegisterActiveTimer(1.0f/60.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { if(OnGetVariableReferenceDelegate.IsBound()) { CachedVariableReference = OnGetVariableReferenceDelegate.Execute(); } if(OnGetVariableTypeDelegate.IsBound()) { VariableType = OnGetVariableTypeDelegate.Execute(); } CachedVariableNameText = VariableName.IsSet() ? VariableName.Get() : FText::FromName(CachedVariableReference.GetName()); CachedVariableNameTooltipText = VariableTooltip.IsSet() ? VariableTooltip.Get() : FText::Format(LOCTEXT("VariableTooltipFormat", "{0}\n{1}"), FText::FromName(CachedVariableReference.GetName()), FText::FromString(CachedVariableReference.GetSoftObjectPath().ToString())); PinType = UncookedOnly::FUtils::GetPinTypeFromParamType(VariableType); Icon = FBlueprintEditorUtils::GetIconFromPin(PinType, true); IconColor = GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType); bRefreshRequested = false; return EActiveTimerReturnType::Stop; }))
```

<a id="sym-341731"></a>

## UE::UAF::Editor::SVariablePickerCombo::RequestRefresh::__anon46ac51a50802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablePickerCombo.cpp, строка 106 · function

```
UE::UAF::Editor::SVariablePickerCombo::RequestRefresh::__anon46ac51a50802(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 106–125

```
105 Захват лямбды — [this]
107 Если (OnGetVariableReferenceDelegate.IsBound())
109   Записывает в CachedVariableReference значение OnGetVariableReferenceDelegate.Execute()
112 Если (OnGetVariableTypeDelegate.IsBound())
114   Записывает в VariableType значение OnGetVariableTypeDelegate.Execute()
117 Записывает в CachedVariableNameText значение VariableName.IsSet() ? VariableName.Get() : FText::FromName(CachedVariableReference.GetName())
118 Записывает в CachedVariableNameTooltipText значение VariableTooltip.IsSet() ? VariableTooltip.Get() : FText::Format(LOCTEXT("VariableTooltipFormat", "{0}\n{1}"), FText::FromName(CachedVariableReference.GetName()), FText::FromString(CachedVariableReference.GetSoftObjectPath().ToString()))
119 Записывает в PinType значение UncookedOnly::FUtils::GetPinTypeFromParamType(VariableType)
120 Записывает в Icon значение FBlueprintEditorUtils::GetIconFromPin(PinType, true)
121 Записывает в IconColor значение GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
123 Записывает в bRefreshRequested значение false
124 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-341732"></a>

## UE::UAF::Editor::SVariablesView::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 31 · function

```
void UE::UAF::Editor::SVariablesView::Construct(const FArguments & InArgs,TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor)
```

AST · строки 31–71

```
33 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
34 Записывает в InitOptions.OutlinerIdentifier значение TEXT("AnimNextVariablesOutliner")
35 Записывает в InitOptions.bShowHeaderRow значение true
36 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, 0.5f))
37 Вызывает InitOptions.ColumnMap.Add(FVariablesOutlinerTypeColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FVariablesOutlinerTypeColumn>(InSceneOutliner); }), false, TOptional<float>(), TAttribute<FText>(), EHeaderComboVisibility::Ghosted))
39 Вызывает InitOptions.ColumnMap.Add(FVariablesOutlinerValueColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 20, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FVariablesOutlinerValueColumn>(InSceneOutliner); }), true, 0.5f))
40 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerSourceControlColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 30, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FSceneOutlinerSourceControlColumn>(InSceneOutliner); }), true))
41 Вызывает InitOptions.ColumnMap.Add(FOutlinerAccessSpecifierColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 40, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FOutlinerAccessSpecifierColumn>(InSceneOutliner); }), false))
42 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this, WeakWorkspaceEditor=InWorkspaceEditor.ToWeakPtr()](SSceneOutliner* InOutliner) { check(WeakWorkspaceEditor.IsValid()); return new FVariablesOutlinerMode(static_cast<SCommonOutliner*>(InOutliner), WeakWorkspaceEditor.Pin().ToSharedRef()); })
44 Записывает в VariablesOutliner значение SNew(UE::UAF::Editor::SCommonOutliner, InitOptions) .BindAssetDelegate_Lambda([WeakThis=StaticCastWeakPtr<SVariablesView>(AsWeak())](UUAFRigVMAssetEditorData* EditorData) { if (WeakThis.IsValid()) { TSharedPtr<SVariablesView> SharedView = WeakThis.Pin(); EditorData->ModifiedDelegate.AddSP(SharedView.Get(), &SVariablesView::OnEditorDataModified); } }) .UnbindAssetDelegate_Lambda([WeakThis=StaticCastWeakPtr<SVariablesView>(AsWeak())](UUAFRigVMAssetEditorData* EditorData) { if (WeakThis.IsValid()) { TSharedPtr<SVariablesView> SharedView = WeakThis.Pin(); EditorData->ModifiedDelegate.RemoveAll(SharedView.Get()); } })
61 Вызывает VariablesOutliner->SetEnabled(MakeAttributeSP(VariablesOutliner.Get(), &SCommonOutliner::HasAssets))
63 Вызывает InWorkspaceEditor->OnFocusedDocumentChanged().AddSP(this, &SVariablesView::HandleFocusedDocumentChanged)
64 Объявляет — const Workspace::FWorkspaceDocument& Document = InWorkspaceEditor->GetFocusedWorkspaceDocument();
65 Вызывает HandleFocusedDocumentChanged(Document)
67 Операция — ChildSlot [ VariablesOutliner.ToSharedRef() ]
```

<a id="sym-341733"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 37 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250102(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает MakeShared<FVariablesOutlinerTypeColumn>(InSceneOutliner)
```

<a id="sym-341734"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 39 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250202(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает MakeShared<FVariablesOutlinerValueColumn>(InSceneOutliner)
```

<a id="sym-341735"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 40 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250302(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает MakeShared<FSceneOutlinerSourceControlColumn>(InSceneOutliner)
```

<a id="sym-341736"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 41 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250402(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает MakeShared<FOutlinerAccessSpecifierColumn>(InSceneOutliner)
```

<a id="sym-341737"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 42 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250502(SSceneOutliner* InOutliner)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [this, WeakWorkspaceEditor=InWorkspaceEditor.ToWeakPtr()]
42 Вызывает check(WeakWorkspaceEditor.IsValid())
42 Возвращает new FVariablesOutlinerMode(static_cast<SCommonOutliner*>(InOutliner), WeakWorkspaceEditor.Pin().ToSharedRef())
```

<a id="sym-341738"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 46 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250602(UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 46–52

```
45 Захват лямбды — [WeakThis=StaticCastWeakPtr<SVariablesView>(AsWeak())]
47 Если (WeakThis.IsValid())
49   Объявляет — TSharedPtr<SVariablesView> SharedView = WeakThis.Pin();
50   Вызывает EditorData->ModifiedDelegate.AddSP(SharedView.Get(), &SVariablesView::OnEditorDataModified)
```

<a id="sym-341739"></a>

## UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 54 · function

```
UE::UAF::Editor::SVariablesView::Construct::__anon078fcf250702(UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — [WeakThis=StaticCastWeakPtr<SVariablesView>(AsWeak())]
55 Если (WeakThis.IsValid())
57   Объявляет — TSharedPtr<SVariablesView> SharedView = WeakThis.Pin();
58   Вызывает EditorData->ModifiedDelegate.RemoveAll(SharedView.Get())
```

<a id="sym-341740"></a>

## UE::UAF::Editor::SVariablesView::SetExportDirectly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 73 · function

```
void UE::UAF::Editor::SVariablesView::SetExportDirectly(const FWorkspaceOutlinerItemExport & InExport) const
```

AST · строки 73–79

```
75 Если (VariablesOutliner.IsValid())
77   Вызывает VariablesOutliner->SetExport(InExport)
```

<a id="sym-341741"></a>

## UE::UAF::Editor::SVariablesView::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 81 · function

```
void UE::UAF::Editor::SVariablesView::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument) const
```

AST · строки 81–85

```
83 Объявляет — const FWorkspaceOutlinerItemExport& Export = InDocument.Export;
84 Вызывает VariablesOutliner->SetExport(Export)
```

<a id="sym-341742"></a>

## UE::UAF::Editor::SVariablesView::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 87 · function

```
void UE::UAF::Editor::SVariablesView::OnEditorDataModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject) const
```

AST · строки 87–104

```
89 Выбор ветви — switch(InType)
91   Ветка EAnimNextEditorDataNotifType::UndoRedo
92   Ветка EAnimNextEditorDataNotifType::EntryAdded
93   Ветка EAnimNextEditorDataNotifType::VariableCategoryChanged
94   Ветка EAnimNextEditorDataNotifType::CategoryAdded
95   Ветка EAnimNextEditorDataNotifType::CategoryChanged
96   Ветка EAnimNextEditorDataNotifType::CategoryRemoved
97   Ветка EAnimNextEditorDataNotifType::EntryRemoved
98     Вызывает VariablesOutliner->UpdateAssets()
99     Вызывает VariablesOutliner->FullRefresh()
100     Выходит из ближайшего цикла или switch — break;
101   Ветка default
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-341743"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::FAnimNextVariablesTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 106 · function

```
UE::UAF::Editor::FAnimNextVariablesTabSummoner::FAnimNextVariablesTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 106–119

```
107 Инициализирует — : FWorkflowTabFactory(VariablesTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
109 Записывает в TabLabel значение LOCTEXT("AnimNextVariablesTabLabel", "Variables")
110 Записывает в TabIcon значение FSlateIcon("EditorStyle", "LevelEditor.Tabs.Outliner")
111 Записывает в ViewMenuDescription значение LOCTEXT("AnimNextVariablesTabMenuDescription", "Variables")
112 Записывает в ViewMenuTooltip значение LOCTEXT("AnimNextVariablesTabToolTip", "Shows the Variables tab.")
113 Записывает в bIsSingleton значение true
115 Записывает в VariablesView значение SNew(SVariablesView, InHostingApp.ToSharedRef())
117 Объявляет — const Workspace::FWorkspaceDocument& Document = InHostingApp->GetFocusedWorkspaceDocument();
118 Вызывает VariablesView->VariablesOutliner->SetExport(Document.Export)
```

<a id="sym-341744"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 121 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextVariablesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат VariablesView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает VariablesView.ToSharedRef()
```

<a id="sym-341745"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.cpp, строка 126 · function

```
FText UE::UAF::Editor::FAnimNextVariablesTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 126–129

```
128 Возвращает ViewMenuTooltip
```

<a id="sym-341746"></a>

## UE::UAF::Editor::SVariablesView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 32 · function

```
UE::UAF::Editor::SVariablesView::SLATE_BEGIN_ARGS(SVariablesView)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-341747"></a>

## UE::UAF::Editor::SVariablesView::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 33 · prototype

```
UE::UAF::Editor::SVariablesView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-341748"></a>

## UE::UAF::Editor::SVariablesView::SetExportDirectly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 37 · prototype

```
void UE::UAF::Editor::SVariablesView::SetExportDirectly(const FWorkspaceOutlinerItemExport & InExport) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341740)

<a id="sym-341749"></a>

## UE::UAF::Editor::SVariablesView::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 39 · prototype

```
void UE::UAF::Editor::SVariablesView::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341741)

<a id="sym-341750"></a>

## UE::UAF::Editor::SVariablesView::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 40 · prototype

```
void UE::UAF::Editor::SVariablesView::OnEditorDataModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341742)

<a id="sym-341751"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::FAnimNextVariablesTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 50 · prototype

```
UE::UAF::Editor::FAnimNextVariablesTabSummoner::FAnimNextVariablesTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0342.md#sym-341743)

<a id="sym-341752"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextVariablesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341744)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-341753"></a>

## UE::UAF::Editor::FAnimNextVariablesTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/SVariablesView.h, строка 55 · prototype

```
FText UE::UAF::Editor::FAnimNextVariablesTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341745)

<a id="sym-341754"></a>

## FUAFAssetDataPropertyIdentifier::IsPropertyTypeCustomized

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 30 · function

```
bool FUAFAssetDataPropertyIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 30–44

```
32 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle.GetProperty()))
34   Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
36     Объявляет — const FString& BaseStructName = PropertyHandle.GetMetaData(UE::StructUtils::Metadata::BaseStructName);
37     Объявляет — UScriptStruct* Struct = UClass::TryFindTypeSlow<UScriptStruct>(BaseStructName);
38     Объявляет — const UStruct* AssetDataStruct = FUAFAssetData::StaticStruct();
39     Возвращает Struct->IsChildOf(AssetDataStruct)
43 Возвращает false
```

<a id="sym-341755"></a>

## FUAFAssetDataPropertyCustomization::FUAFAssetDataPropertyCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 46 · function

```
FUAFAssetDataPropertyCustomization::FUAFAssetDataPropertyCustomization()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-341756"></a>

## FUAFAssetDataPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 50 · function

```
void FUAFAssetDataPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 50–88

```
54 Объявляет — const FString& BaseStructName = StructPropertyHandle->GetMetaData(UE::StructUtils::Metadata::BaseStructName);
55 Объявляет — TWeakObjectPtr<UScriptStruct> Struct = UClass::TryFindTypeSlow<UScriptStruct>(BaseStructName);
57 Вызывает HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) .VAlign(VAlign_Center) [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop_Lambda([Struct](TArrayView<FAssetData> AssetDatas)-> bool { if (AssetDatas.Num() > 0 && Struct.IsValid()) { return ValidateAssetDataForDrop(Struct.Get(), AssetDatas[0]); } return false; }) .OnAssetsDropped_Lambda([StructPropertyHandle](const FDragDropEvent& DragDropEvent, TArrayView<FAssetData> InAssets) { if (InAssets.Num() > 0) { TrySetAsset(StructPropertyHandle, InAssets[0]); } }) [ // Todo: handle allowed structs via meta filter SNew(SInstancedStructPicker, StructPropertyHandle, CustomizationUtils.GetPropertyUtilities()) ] ] .IsEnabled(StructPropertyHandle->IsEditable())
```

<a id="sym-341757"></a>

## FUAFAssetDataPropertyCustomization::CustomizeHeader::__anon91c6fdb20102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 68 · function

```
bool FUAFAssetDataPropertyCustomization::CustomizeHeader::__anon91c6fdb20102(TArrayView<FAssetData> AssetDatas)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [Struct]
69 Если (AssetDatas.Num() > 0 && Struct.IsValid())
71   Возвращает ValidateAssetDataForDrop(Struct.Get(), AssetDatas[0])
73 Возвращает false
```

<a id="sym-341758"></a>

## FUAFAssetDataPropertyCustomization::CustomizeHeader::__anon91c6fdb20202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 76 · function

```
FUAFAssetDataPropertyCustomization::CustomizeHeader::__anon91c6fdb20202(const FDragDropEvent& DragDropEvent, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 76–81

```
75 Захват лямбды — [StructPropertyHandle]
77 Если (InAssets.Num() > 0)
79   Вызывает TrySetAsset(StructPropertyHandle, InAssets[0])
```

<a id="sym-341759"></a>

## FUAFAssetDataPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 92 · function

```
void FUAFAssetDataPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 92–97

```
95 Объявляет — TSharedRef<FInstancedStructDataDetails> DataDetails = MakeShared<FInstancedStructDataDetails>(PropertyHandle);
96 Вызывает ChildBuilder.AddCustomBuilder(DataDetails)
```

<a id="sym-341760"></a>

## FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 99 · function

```
bool FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop(UScriptStruct * BaseAssetType,const FAssetData & AssetData)
```

AST · строки 99–114

```
101 Объявляет — const UObject* Object = AssetData.GetAsset();
102 Если (Object == nullptr)
104   Возвращает true
107 Объявляет — TArray<UClass*> AllowedClasses = UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses(BaseAssetType);
108 Объявляет — const UClass* CandidateClass = Object->GetClass();
110 Возвращает AllowedClasses.ContainsByPredicate([CandidateClass](const UClass* Class) -> bool { return CandidateClass->IsChildOf(Class); })
```

<a id="sym-341761"></a>

## FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop::__anon91c6fdb20302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 111 · function

```
bool FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop::__anon91c6fdb20302(const UClass* Class)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [CandidateClass]
112 Возвращает CandidateClass->IsChildOf(Class)
```

<a id="sym-341762"></a>

## FUAFAssetDataPropertyCustomization::TrySetAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 116 · function

```
void FUAFAssetDataPropertyCustomization::TrySetAsset(TSharedPtr<IPropertyHandle> StructProperty,const FAssetData & InAsset)
```

AST · строки 116–183

```
119 Объявляет — UObject* Object = InAsset.GetAsset();
120 Если (Object == nullptr)
123   Вызывает StructProperty->ResetToDefault()
124   Завершает вызов без значения
127 Объявляет — TInstancedStruct<FUAFAssetData> AssetData = UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject(Object);
128 Если (AssetData.IsValid())
130   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnStructPicked", "Set Struct"));
132   Объявляет — TArray<UObject*> OuterObjects;
133   Вызывает OuterObjects.Reserve(StructProperty->GetNumOuterObjects())
134   Вызывает StructProperty->GetOuterObjects(OuterObjects)
136   Если (OuterObjects.IsEmpty())
138     Вызывает StructProperty->NotifyPreChange()
140     Вызывает StructProperty->EnumerateRawData([AssetData](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { // Todo: how to avoid copy here? InstancedStruct->InitializeAs(AssetData.GetScriptStruct(), AssetData.GetMemory()); } return true; })
150     Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
151     Вызывает StructProperty->NotifyFinishedChangingProperties()
153   Иначе
155     Объявляет — FInstancedStruct InstancedStruct;
157     Вызывает InstancedStruct.InitializeAs(AssetData.GetScriptStruct(), AssetData.GetMemory())
159     Объявляет — TArray<FString> NewValues;
160     Вызывает NewValues.Reserve(OuterObjects.Num())
161     Перебор — for (UObject* OuterObject : OuterObjects)
163       Если (!OuterObject)
165         Переходит к следующей итерации — continue;
168       Вызывает InstancedStruct.ExportTextItem( NewValues.Emplace_GetRef(), FInstancedStruct(), OuterObject, PPF_None, OuterObject->GetOutermost())
177     Вызывает StructProperty->SetPerObjectValues(NewValues, EPropertyValueSetFlags::NotTransactable)
181   Вызывает StructProperty->SetExpanded(true)
```

<a id="sym-341763"></a>

## FUAFAssetDataPropertyCustomization::TrySetAsset::__anon91c6fdb20402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.cpp, строка 141 · function

```
FUAFAssetDataPropertyCustomization::TrySetAsset::__anon91c6fdb20402(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 141–148

```
140 Захват лямбды — [AssetData]
142 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
145   Вызывает InstancedStruct->InitializeAs(AssetData.GetScriptStruct(), AssetData.GetMemory())
147 Возвращает true
```

<a id="sym-341764"></a>

## FUAFAssetDataPropertyIdentifier::IsPropertyTypeCustomized

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 13 · prototype

```
bool FUAFAssetDataPropertyIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341754)

<a id="sym-341765"></a>

## FUAFAssetDataPropertyCustomization::FUAFAssetDataPropertyCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 19 · prototype

```
FUAFAssetDataPropertyCustomization::FUAFAssetDataPropertyCustomization()
```

[Разбор связанной реализации](symbols-0342.md#sym-341755)

<a id="sym-341766"></a>

## FUAFAssetDataPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 21 · prototype

```
void FUAFAssetDataPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341756)

<a id="sym-341767"></a>

## FUAFAssetDataPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 24 · prototype

```
void FUAFAssetDataPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341759)

<a id="sym-341768"></a>

## FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 28 · prototype

```
bool FUAFAssetDataPropertyCustomization::ValidateAssetDataForDrop(UScriptStruct * BaseAssetType,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341760)

<a id="sym-341769"></a>

## FUAFAssetDataPropertyCustomization::TrySetAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/UAFAssetDataPropertyCustomization.h, строка 29 · prototype

```
void FUAFAssetDataPropertyCustomization::TrySetAsset(TSharedPtr<IPropertyHandle> AssetPropertyHandle,const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0342.md#sym-341762)

<a id="sym-341770"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 25 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 25–138

```
27 Записывает в PropertyHandle значение InPropertyHandle
28 Записывает в BindingDataHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextVariableBinding, BindingData))
29 Вызывает check(BindingDataHandle.IsValid())
31 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FVariableBindingPropertyCustomization::OnBindingChanged))
32 Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FVariableBindingPropertyCustomization::OnBindingChanged))
34 Объявляет — TOptional<FAnimNextParamType> CommonType;
36 Объявляет — TArray<UObject*> OuterObjects;
37 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
38 Перебор — for(UObject* Object : OuterObjects)
40   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Object))
42     Если (!CommonType.IsSet())
44       Записывает в CommonType значение VariableEntry->GetType()
46     Иначе
46       Если (CommonType.GetValue() != VariableEntry->GetType())
49         Записывает в CommonType значение FAnimNextParamType()
50         Выходит из ближайшего цикла или switch — break;
53     Если (UUAFRigVMAssetEditorData* EditorData = VariableEntry->GetTypedOuter<UUAFRigVMAssetEditorData>())
55       Объявляет — TWeakObjectPtr<UAnimNextVariableEntry> WeakEntry(VariableEntry);
56       Вызывает EditorData->OnModified().AddSP(this, &FVariableBindingPropertyCustomization::OnEditorDataModified, WeakEntry)
61 Записывает в Type значение CommonType.IsSet() ? CommonType.GetValue() : FAnimNextParamType()
63 Операция — InHeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(ContainerWidget, SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 5.0f, 0.0f) .AutoWidth() [ SAssignNew(ValueWidget, SComboButton) .ForegroundColor_Lambda([this]() { return bIsBindingValid ? FSlateColor::UseForeground() : FLinearColor::Red; }) .Visibility_Lambda([this]() { return bShowBindingSelector ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText_Lambda([this]() { return TooltipText; }) .MenuContent() [ CreateBindingWidget() ] .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Image_Lambda([this]() { return Icon; }) .ColorAndOpacity_Lambda([this]() { return IconColor; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Text_Lambda([this]() { return NameText; }) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SInstancedStructPicker, BindingDataHandle, InCustomizationUtils.GetPropertyUtilities()) .OnStructPicked_Lambda([this](const UScriptStruct* InStruct) { OnBindingChanged(); }) ] ]
137 Вызывает Refresh()
```

<a id="sym-341771"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 77 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0102()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает bIsBindingValid ? FSlateColor::UseForeground() : FLinearColor::Red
```

<a id="sym-341772"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 81 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0202()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает bShowBindingSelector ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-341773"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 85 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0302()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает TooltipText
```

<a id="sym-341774"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 103 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0402()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает Icon
```

<a id="sym-341775"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 107 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0502()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this]
108 Возвращает IconColor
```

<a id="sym-341776"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 120 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0602()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Возвращает NameText
```

<a id="sym-341777"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 131 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader::__anoncfe33f5d0702(const UScriptStruct* InStruct)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Вызывает OnBindingChanged()
```

<a id="sym-341778"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 140 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-341779"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::NotifyPostChange

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 144 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

Передаёт управление OnBindingChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает OnBindingChanged()
```

<a id="sym-341780"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::OnBindingChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 149 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::OnBindingChanged()
```

AST · строки 149–162

```
151 Объявляет — TArray<UObject*> OuterObjects;
152 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
153 Перебор — for(UObject* Object : OuterObjects)
155   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Object))
157     Вызывает VariableEntry->BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged)
161 Вызывает RequestRefresh()
```

<a id="sym-341781"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 164 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh()
```

AST · строки 164–176

```
166 Если (!bRefreshRequested)
168   Записывает в bRefreshRequested значение true
169   Вызывает ContainerWidget->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double /*InCurrentTime*/, float /*InDeltaTime*/) { bRefreshRequested = false; Refresh(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-341782"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh::__anoncfe33f5d0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 170 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh::__anoncfe33f5d0802(double , float )
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [this]
171 Записывает в bRefreshRequested значение false
172 Вызывает Refresh()
173 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-341783"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 178 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh()
```

AST · строки 178–248

```
180 Записывает в bShowBindingSelector значение false
182 Если (!Type.IsValid())
184   Записывает в NameText значение LOCTEXT("MultipleTypes", "Multiple Types")
185   Записывает в TooltipText значение LOCTEXT("MultipleTypes", "Multiple Types")
186   Записывает в bIsBindingValid значение true
187   Записывает в bShowBindingSelector значение true
188   Завершает вызов без значения
191 Объявляет — FEdGraphPinType PinType = UncookedOnly::FUtils::GetPinTypeFromParamType(Type);
192 Записывает в Icon значение FBlueprintEditorUtils::GetIconFromPin(PinType, true)
193 Записывает в IconColor значение GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
195 Объявляет — TOptional<const UScriptStruct*> CommonBindingStruct;
196 Объявляет — TOptional<TInstancedStruct<FAnimNextVariableBindingData>> CommonBindingData;
197 Вызывает BindingDataHandle->EnumerateConstRawData([this, &CommonBindingData, &CommonBindingStruct](const void* RawData, const int32 DataIndex, const int32 NumDatas) { const TInstancedStruct<FAnimNextVariableBindingData>& BindingData = *static_cast<const TInstancedStruct<FAnimNextVariableBindingData>*>(RawData); if(!CommonBindingData.IsSet()) { CommonBindingData = BindingData; } else if(CommonBindingData.GetValue() != BindingData) { // No common binding CommonBindingData = TInstancedStruct<FAnimNextVariableBindingData>(); } if(!CommonBindingStruct.IsSet()) { CommonBindingStruct = BindingData.GetScriptStruct(); } else if(CommonBindingStruct.GetValue() != BindingData.GetScriptStruct()) { // No common struct CommonBindingStruct = nullptr; } return true; })
222 Объявляет — const UScriptStruct* BindingStruct = CommonBindingStruct.IsSet() ? CommonBindingStruct.GetValue() : nullptr;
223 Объявляет — TInstancedStruct<FAnimNextVariableBindingData> BindingData = CommonBindingData.IsSet() ? CommonBindingData.GetValue() : TInstancedStruct<FAnimNextVariableBindingData>();
224 Если (BindingData.IsValid())
227   Записывает в NameText значение GetBindingDisplayNameText(BindingData)
228   Записывает в TooltipText значение GetBindingTooltipText(BindingData)
229   Записывает в bIsBindingValid значение ValidateBinding(BindingData)
230   Записывает в bShowBindingSelector значение true
232 Иначе
232   Если (BindingStruct != nullptr)
235     Записывает в NameText значение LOCTEXT("MultipleValues", "Multiple Values")
236     Записывает в TooltipText значение LOCTEXT("MultipleValues", "Multiple Values")
237     Записывает в bIsBindingValid значение true
238     Записывает в bShowBindingSelector значение true
240   Иначе
243     Записывает в NameText значение LOCTEXT("MultipleValues", "Multiple Values")
244     Записывает в TooltipText значение LOCTEXT("MultipleValues", "Multiple Values")
245     Записывает в bIsBindingValid значение true
246     Записывает в bShowBindingSelector значение false
```

<a id="sym-341784"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh::__anoncfe33f5d0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 198 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh::__anoncfe33f5d0902(const void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 198–220

```
197 Захват лямбды — [this, &CommonBindingData, &CommonBindingStruct]
199 Объявляет — const TInstancedStruct<FAnimNextVariableBindingData>& BindingData = *static_cast<const TInstancedStruct<FAnimNextVariableBindingData>*>(RawData);
200 Если (!CommonBindingData.IsSet())
202   Записывает в CommonBindingData значение BindingData
204 Иначе
204   Если (CommonBindingData.GetValue() != BindingData)
207     Записывает в CommonBindingData значение TInstancedStruct<FAnimNextVariableBindingData>()
210 Если (!CommonBindingStruct.IsSet())
212   Записывает в CommonBindingStruct значение BindingData.GetScriptStruct()
214 Иначе
214   Если (CommonBindingStruct.GetValue() != BindingData.GetScriptStruct())
217     Записывает в CommonBindingStruct значение nullptr
219 Возвращает true
```

<a id="sym-341785"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 250 · function

```
FText UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingDisplayNameText(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

AST · строки 250–266

```
252 Если (InBindingData.IsValid())
254   Объявляет — UncookedOnly::IAnimNextUncookedOnlyModule& UncookedOnlyModule = FModuleManager::GetModuleChecked<UncookedOnly::IAnimNextUncookedOnlyModule>("UAFUncookedOnly");
255   Если (TSharedPtr<UncookedOnly::IVariableBindingType> BindingType = UncookedOnlyModule.FindVariableBindingType(InBindingData.GetScriptStruct()))
257     Возвращает BindingType->GetDisplayText(InBindingData)
259   Иначе
261     Возвращает LOCTEXT("UnknownBindingLabel", "Unknown")
265 Возвращает LOCTEXT("NoBindingLabel", "None")
```

<a id="sym-341786"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 268 · function

```
FText UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingTooltipText(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

AST · строки 268–290

```
270 Объявляет — FTextBuilder TextBuilder;
272 Если (InBindingData.IsValid())
274   Объявляет — UncookedOnly::IAnimNextUncookedOnlyModule& UncookedOnlyModule = FModuleManager::GetModuleChecked<UncookedOnly::IAnimNextUncookedOnlyModule>("UAFUncookedOnly");
275   Если (TSharedPtr<UncookedOnly::IVariableBindingType> BindingType = UncookedOnlyModule.FindVariableBindingType(InBindingData.GetScriptStruct()))
277     Вызывает TextBuilder.AppendLine(BindingType->GetTooltipText(InBindingData))
279   Иначе
281     Вызывает TextBuilder.AppendLine(FText::Format(LOCTEXT("UnknownBindingTooltipFormat", "Unknown binding: {0}"), InBindingData.GetScriptStruct()->GetDisplayNameText()))
284 Иначе
286   Вызывает TextBuilder.AppendLine(LOCTEXT("NoBindingTooltip", "No binding"))
289 Возвращает TextBuilder.ToText()
```

<a id="sym-341787"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::ValidateBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 292 · function

```
bool UE::UAF::Editor::FVariableBindingPropertyCustomization::ValidateBinding(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

AST · строки 292–305

```
294 Если (InBindingData.IsValid())
296   Объявляет — UncookedOnly::IAnimNextUncookedOnlyModule& UncookedOnlyModule = FModuleManager::GetModuleChecked<UncookedOnly::IAnimNextUncookedOnlyModule>("UAFUncookedOnly");
297   Если (TSharedPtr<UncookedOnly::IVariableBindingType> BindingType = UncookedOnlyModule.FindVariableBindingType(InBindingData.GetScriptStruct()))
299     Объявляет — FText Error;
300     Возвращает BindingType->Validate(InBindingData, Error)
304 Возвращает true
```

<a id="sym-341788"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 307 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget() const
```

AST · строки 307–340

```
309 Если (!Type.IsValid())
311   Возвращает SNullWidget::NullWidget
314 Объявляет — TOptional<const UScriptStruct*> CommonBindingStruct;
315 Вызывает BindingDataHandle->EnumerateConstRawData([&CommonBindingStruct](const void* RawData, const int32 DataIndex, const int32 NumDatas) { const TInstancedStruct<FAnimNextVariableBindingData>& BindingData = *static_cast<const TInstancedStruct<FAnimNextVariableBindingData>*>(RawData); if(!CommonBindingStruct.IsSet()) { CommonBindingStruct = BindingData.GetScriptStruct(); } else if(CommonBindingStruct.GetValue() != BindingData.GetScriptStruct()) { // No common binding CommonBindingStruct = nullptr; return false; } return true; })
331 Объявляет — const UScriptStruct* BindingStruct = CommonBindingStruct.IsSet() ? CommonBindingStruct.GetValue() : nullptr;
333 Объявляет — UncookedOnly::IAnimNextUncookedOnlyModule& UncookedOnlyModule = FModuleManager::GetModuleChecked<UncookedOnly::IAnimNextUncookedOnlyModule>("UAFUncookedOnly");
334 Если (TSharedPtr<UncookedOnly::IVariableBindingType> BindingType = UncookedOnlyModule.FindVariableBindingType(BindingStruct))
336   Возвращает BindingType->CreateEditWidget(BindingDataHandle.ToSharedRef(), Type)
339 Возвращает SNullWidget::NullWidget
```

<a id="sym-341789"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget::__anoncfe33f5d0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 316 · function

```
UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget::__anoncfe33f5d0a02(const void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 316–329

```
315 Захват лямбды — [&CommonBindingStruct]
317 Объявляет — const TInstancedStruct<FAnimNextVariableBindingData>& BindingData = *static_cast<const TInstancedStruct<FAnimNextVariableBindingData>*>(RawData);
318 Если (!CommonBindingStruct.IsSet())
320   Записывает в CommonBindingStruct значение BindingData.GetScriptStruct()
322 Иначе
322   Если (CommonBindingStruct.GetValue() != BindingData.GetScriptStruct())
325     Записывает в CommonBindingStruct значение nullptr
326     Возвращает false
328 Возвращает true
```

<a id="sym-341790"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.cpp, строка 342 · function

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::OnEditorDataModified(ERigVMGraphNotifType NotifType,URigVMGraph * Graph,UObject * Subject,TWeakObjectPtr<UAnimNextVariableEntry> WeakEntry)
```

AST · строки 342–349

```
344 Объявляет — UAnimNextVariableEntry* Entry = WeakEntry.Get();
345 Если (Entry && Subject == Entry)
347   Вызывает RequestRefresh()
```

<a id="sym-341791"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 22 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341770)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-341792"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 23 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341778)

<a id="sym-341793"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::NotifyPostChange

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 26 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0342.md#sym-341779)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-341794"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::OnBindingChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 28 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::OnBindingChanged()
```

[Разбор связанной реализации](symbols-0342.md#sym-341780)

<a id="sym-341795"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 29 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::Refresh()
```

[Разбор связанной реализации](symbols-0342.md#sym-341783)

<a id="sym-341796"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 30 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::OnEditorDataModified(ERigVMGraphNotifType NotifType,URigVMGraph * Graph,UObject * Subject,TWeakObjectPtr<UAnimNextVariableEntry> WeakEntry)
```

[Разбор связанной реализации](symbols-0342.md#sym-341790)

<a id="sym-341797"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 32 · prototype

```
void UE::UAF::Editor::FVariableBindingPropertyCustomization::RequestRefresh()
```

[Разбор связанной реализации](symbols-0342.md#sym-341781)

<a id="sym-341798"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 35 · prototype

```
FText UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingDisplayNameText(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341785)

Комментарий исходника

```
Gets a name to display for a variable binding in the editor
```

<a id="sym-341799"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 38 · prototype

```
FText UE::UAF::Editor::FVariableBindingPropertyCustomization::GetBindingTooltipText(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341786)

Комментарий исходника

```
Gets a name to display for a variable binding's tooltip in the editor
```

<a id="sym-341800"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::ValidateBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 41 · prototype

```
bool UE::UAF::Editor::FVariableBindingPropertyCustomization::ValidateBinding(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341787)

Комментарий исходника

```
Checks a binding for validity in the editor
```

<a id="sym-341801"></a>

## UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableBindingPropertyCustomization.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FVariableBindingPropertyCustomization::CreateBindingWidget() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341788)

Комментарий исходника

```
Create a binding widget
```

<a id="sym-341802"></a>

## UE::UAF::Editor::FVariableCustomization::FVariableCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 24 · function

```
UE::UAF::Editor::FVariableCustomization::FVariableCustomization()
```

AST · строки 24–26

```
24 Инициализирует — : DefaultCategoryName(LOCTEXT("DefaultCategoryLabel", "Default").ToString())
25 Пустое тело функции.
```

<a id="sym-341803"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 28 · function

```
void UE::UAF::Editor::FVariableCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–211

```
30 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
31 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
33 Если (Objects.IsEmpty())
35   Завершает вызов без значения
38 Объявляет — bool bVariablesArePartOfSameAsset = true;
39 Объявляет — UUAFRigVMAsset* MainAsset = nullptr;
41 Перебор — for(TWeakObjectPtr<UObject> WeakObject : Objects)
43   Объявляет — UAnimNextVariableEntry* Variable = Cast<UAnimNextVariableEntry>(WeakObject.Get());
44   Если (Variable == nullptr)
46     Переходит к следующей итерации — continue;
49   Вызывает Variables.Add(Variable)
51   Объявляет — UUAFRigVMAsset* Asset = Variable->GetTypedOuter<UUAFRigVMAsset>();
53   Если (Asset && MainAsset == nullptr)
55     Записывает в MainAsset значение Asset
57   Иначе
57     Если (Asset == nullptr || Asset != MainAsset)
59       Записывает в bVariablesArePartOfSameAsset значение false
63   Если (ExactCast<UUAFSharedVariables>(Asset))
65     Объявляет — TSharedPtr<IPropertyHandle> AccessProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimNextVariableEntry, Access));
66     Вызывает AccessProperty->MarkHiddenByCustomization()
70 Объявляет — TSharedPtr<IPropertyHandle> CategoryProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimNextVariableEntry, Category));
71 Вызывает CategoryProperty->MarkHiddenByCustomization()
74 Если (bVariablesArePartOfSameAsset)
76   Записывает в OuterRigVMAsset значение MainAsset
77   Вызывает PopulateCategories()
79   Объявляет — IDetailPropertyRow& CategoryRow = DetailBuilder.AddPropertyToCategory(CategoryProperty);
80   Операция — CategoryRow.CustomWidget() .NameContent() [ CategoryProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) [ SAssignNew(CategoryComboButton, SComboButton) .ContentPadding(FMargin(0.0f, 0.0f, 5.0f, 0.0f)) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder") ) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FVariableCustomization::GetCategory) .OnTextCommitted(this, &FVariableCustomization::SetCategory) .OnVerifyTextChanged(this, &FVariableCustomization::OnVerifyCategoryName) //.ToolTip(CategoryProperty->GetToolTipText()) TODO .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font( DetailBuilder.GetDetailFont() ) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(CategoryListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&Categories) .OnGenerateRow_Lambda([](const TSharedPtr<FText>& Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock).Text(*Item.Get()) ]; }) .OnSelectionChanged(this, &FVariableCustomization::OnCategorySelectionChanged) ] ] ]
129 Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : Objects)
131   Если (CustomizedObject.Get())
133     Если (UUAFRigVMAssetEditorData* OuterEditorData = CustomizedObject->GetTypedOuter<UUAFRigVMAssetEditorData>())
135       Если (WeakLayoutBuilder.IsValid())
137         Вызывает OuterEditorData->ModifiedDelegate.AddSPLambda(this, [LocalWeakLayoutBuilder = WeakLayoutBuilder, WeakObject = CustomizedObject](UUAFRigVMAssetEditorData* InEditorData, EAnimNextEditorDataNotifType InType, const UObject* InSubject) { if (InType == EAnimNextEditorDataNotifType::VariableTypeChanged && WeakObject.Get() == InSubject) { if (auto SharedLayoutBuilder = LocalWeakLayoutBuilder.Pin()) { SharedLayoutBuilder->ForceRefreshDetails(); } } })
153 Если (Objects.Num() > 1)
155   Завершает вызов без значения
158 Если (UAnimNextVariableEntry* Variable = Cast<UAnimNextVariableEntry>(Objects[0].Get()))
160   Объявляет — IDetailCategoryBuilder& DefaultValueCategory = DetailBuilder.EditCategory(TEXT("DefaultValue"), FText::GetEmpty(), ECategoryPriority::Default);
162   Объявляет — TSharedRef< SWidget > ColumnWidget = SNullWidget::NullWidget;
164   Объявляет — FAddPropertyParams AddPropertyParams;
165   Объявляет — TArray<IDetailPropertyRow*> DetailPropertyRows;
167   Объявляет — FInstancedPropertyBag& PropertyBag = Variable->GetMutablePropertyBag();
168   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
169   Если (PropertyDesc != nullptr)
171     Объявляет — IDetailPropertyRow* DetailPropertyRow = DefaultValueCategory.AddExternalStructureProperty(MakeShared<FInstancePropertyBagStructureDataProvider>(PropertyBag), IUAFRigVMVariableInterface::ValueName, EPropertyLocation::Default, AddPropertyParams);
173     Вызывает DetailPropertyRow->ShouldAutoExpand(true)
175     Если (TSharedPtr<IPropertyHandle> Handle = DetailPropertyRow->GetPropertyHandle(); Handle.IsValid())
177       Вызывает Handle->SetPropertyDisplayName(FText::FromName(Variable->GetEntryName()))
179       Объявляет — const auto OnPropertyValueChange = [WeakVariable = TWeakObjectPtr<UAnimNextVariableEntry>(Variable)](const FPropertyChangedEvent& InEvent) { if (UAnimNextVariableEntry* PinnedVariable = WeakVariable.Get()) { PinnedVariable->MarkPackageDirty(); PinnedVariable->BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged); } };
188       Вызывает Handle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda(OnPropertyValueChange))
189       Вызывает Handle->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda(OnPropertyValueChange))
195   Объявляет — const TSharedPtr<IPropertyHandle> ParameterNameProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimNextVariableEntry, ParameterName));
196   Объявляет — IDetailPropertyRow& ParameterNameRow = DetailBuilder.AddPropertyToCategory(ParameterNameProperty);
197   Операция — ParameterNameRow.CustomWidget() .NameContent() [ ParameterNameProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .OnVerifyTextChanged(this, &FVariableCustomization::OnVerifyNameChanged) .Text(this, &FVariableCustomization::GetName) .OnTextCommitted(this, &FVariableCustomization::SetName) ]
```

<a id="sym-341804"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 116 · function

```
UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0102(const TSharedPtr<FText>& Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — []
117 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock).Text(*Item.Get()) ]
```

<a id="sym-341805"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 138 · function

```
UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0202(UUAFRigVMAssetEditorData* InEditorData, EAnimNextEditorDataNotifType InType, const UObject* InSubject)
```

Лямбда AST · строки 138–146

```
137 Захват лямбды — [LocalWeakLayoutBuilder = WeakLayoutBuilder, WeakObject = CustomizedObject]
139 Если (InType == EAnimNextEditorDataNotifType::VariableTypeChanged && WeakObject.Get() == InSubject)
141   Если (auto SharedLayoutBuilder = LocalWeakLayoutBuilder.Pin())
143     Вызывает SharedLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-341806"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 180 · function

```
UE::UAF::Editor::FVariableCustomization::CustomizeDetails::__anonadda893d0302(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [WeakVariable = TWeakObjectPtr<UAnimNextVariableEntry>(Variable)]
181 Если (UAnimNextVariableEntry* PinnedVariable = WeakVariable.Get())
183   Вызывает PinnedVariable->MarkPackageDirty()
184   Вызывает PinnedVariable->BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged)
```

<a id="sym-341807"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 213 · function

```
void UE::UAF::Editor::FVariableCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 213–217

```
215 Записывает в WeakLayoutBuilder значение DetailBuilder
216 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-341808"></a>

## UE::UAF::Editor::FVariableCustomization::GetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 219 · function

```
FText UE::UAF::Editor::FVariableCustomization::GetName() const
```

AST · строки 219–227

```
222 Если (Variables.Num() == 1 && Variables[0].IsValid())
224   Возвращает Variables[0]->GetDisplayName()
226 Возвращает FText()
```

<a id="sym-341809"></a>

## UE::UAF::Editor::FVariableCustomization::SetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 229 · function

```
void UE::UAF::Editor::FVariableCustomization::SetName(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 229–236

```
232 Если (Variables.Num() == 1 && Variables[0].IsValid())
234   Вызывает UE::UAF::UncookedOnly::FUtils::RenameVariable(Variables[0].Get(), FName(InNewText.ToString()))
```

<a id="sym-341810"></a>

## UE::UAF::Editor::FVariableCustomization::OnVerifyNameChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 238 · function

```
bool UE::UAF::Editor::FVariableCustomization::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 238–247

```
241 Если (Variables.Num() == 1 && Variables[0].IsValid())
243   Возвращает FUtils::IsValidParameterNameForEntry(Variables[0].Get(), InText, OutErrorMessage)
246 Возвращает false
```

<a id="sym-341811"></a>

## UE::UAF::Editor::FVariableCustomization::GetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 249 · function

```
FText UE::UAF::Editor::FVariableCustomization::GetCategory() const
```

AST · строки 249–275

```
251 Объявляет — FString CommonCategory;
253 Цикл — for(int32 Index = 0; Index < Variables.Num(); Index++)
255   Объявляет — TWeakObjectPtr<UAnimNextVariableEntry> WeakVariable = Variables[Index];
256   Если (WeakVariable.IsValid())
258     Объявляет — const UAnimNextVariableEntry* PinnedVariable = WeakVariable.Get();
259     Вызывает check(PinnedVariable)
260     Если (Index == 0)
262       Записывает в CommonCategory значение PinnedVariable->GetVariableCategory()
264     Иначе
266       Если (CommonCategory != PinnedVariable->GetVariableCategory())
268         Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
274 Возвращает FText::FromString(CommonCategory)
```

<a id="sym-341812"></a>

## UE::UAF::Editor::FVariableCustomization::SetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 277 · function

```
void UE::UAF::Editor::FVariableCustomization::SetCategory(const FText & InNewCategory,ETextCommit::Type InCommitType)
```

AST · строки 277–293

```
279 Если (const UUAFRigVMAsset* RigVMAsset = OuterRigVMAsset.Get())
281   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(RigVMAsset);
282   Объявляет — const FString CategoryString = InNewCategory.ToString();
284   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeVariableCategory", "Change Variable Category"));
286   Если (!EditorData->VariableAndFunctionCategories.Contains(CategoryString))
288     Вызывает EditorData->AddCategory(CategoryString)
291   Вызывает SetCategory(CategoryString)
```

<a id="sym-341813"></a>

## UE::UAF::Editor::FVariableCustomization::OnVerifyCategoryName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 295 · function

```
bool UE::UAF::Editor::FVariableCustomization::OnVerifyCategoryName(const FText & InText,FText & OutErrorMessage)
```

AST · строки 295–308

```
297 Если (InText.IsEmpty())
299   Записывает в OutErrorMessage значение LOCTEXT("CategoryEmpty", "Cannot add a category with an empty string.")
300   Возвращает false
302 Иначе
302   Если (InText.ToString() == DefaultCategoryName)
304     Записывает в OutErrorMessage значение LOCTEXT("CategoryDefault", "Cannot add a category with name 'Default'.")
305     Возвращает false
307 Возвращает true
```

<a id="sym-341814"></a>

## UE::UAF::Editor::FVariableCustomization::OnCategorySelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 310 · function

```
void UE::UAF::Editor::FVariableCustomization::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

AST · строки 310–322

```
312 Если (ProposedSelection.IsValid())
314   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeVariableCategory", "Change Variable Category"));
316   Объявляет — const FString CategoryString = ProposedSelection->ToString();
317   Вызывает SetCategory(CategoryString)
319   Вызывает CategoryListView->ClearSelection()
320   Вызывает CategoryComboButton->SetIsOpen(false)
```

<a id="sym-341815"></a>

## UE::UAF::Editor::FVariableCustomization::PopulateCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 324 · function

```
void UE::UAF::Editor::FVariableCustomization::PopulateCategories()
```

AST · строки 324–337

```
326 Вызывает Categories.Empty()
327 Если (const UUAFRigVMAsset* RigVMAsset = OuterRigVMAsset.Get())
329   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(RigVMAsset);
330   Вызывает Algo::Transform(EditorData->VariableAndFunctionCategories, Categories, [](const FString& InCategory) { return MakeShared<FText>(FText::FromString(InCategory)); })
336 Вызывает Categories.Add(MakeShared<FText>(FText::FromString(DefaultCategoryName)))
```

<a id="sym-341816"></a>

## UE::UAF::Editor::FVariableCustomization::PopulateCategories::__anonadda893d0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 331 · function

```
UE::UAF::Editor::FVariableCustomization::PopulateCategories::__anonadda893d0402(const FString& InCategory)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — []
332 Возвращает MakeShared<FText>(FText::FromString(InCategory))
```

<a id="sym-341817"></a>

## UE::UAF::Editor::FVariableCustomization::SetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.cpp, строка 339 · function

```
void UE::UAF::Editor::FVariableCustomization::SetCategory(const FString & CategoryName)
```

AST · строки 339–351

```
341 Перебор — for(TWeakObjectPtr<UAnimNextVariableEntry> WeakVariable : Variables)
343   Если (UAnimNextVariableEntry* PinnedVariable = Cast<UAnimNextVariableEntry>(WeakVariable.Get()))
345     Объявляет — const FString NewCategoryName = CategoryName == DefaultCategoryName ? TEXT("") : CategoryName;
346     Вызывает PinnedVariable->SetVariableCategory(NewCategoryName)
350 Вызывает PopulateCategories()
```

<a id="sym-341818"></a>

## UE::UAF::Editor::FVariableCustomization::FVariableCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 19 · prototype

```
UE::UAF::Editor::FVariableCustomization::FVariableCustomization()
```

[Разбор связанной реализации](symbols-0342.md#sym-341802)

<a id="sym-341819"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 23 · prototype

```
void UE::UAF::Editor::FVariableCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0342.md#sym-341803)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-341820"></a>

## UE::UAF::Editor::FVariableCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 29 · prototype

```
void UE::UAF::Editor::FVariableCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0342.md#sym-341807)

Комментарий исходника

```
Called when details should be customized, this version allows the customization to store a weak ptr to the layout builder.
This allows property changes to trigger a force refresh of the detail panel.
```

<a id="sym-341821"></a>

## UE::UAF::Editor::FVariableCustomization::GetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 31 · prototype

```
FText UE::UAF::Editor::FVariableCustomization::GetName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341808)

<a id="sym-341822"></a>

## UE::UAF::Editor::FVariableCustomization::SetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 32 · prototype

```
void UE::UAF::Editor::FVariableCustomization::SetName(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0342.md#sym-341809)

<a id="sym-341823"></a>

## UE::UAF::Editor::FVariableCustomization::OnVerifyNameChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 33 · prototype

```
bool UE::UAF::Editor::FVariableCustomization::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0342.md#sym-341810)

<a id="sym-341824"></a>

## UE::UAF::Editor::FVariableCustomization::GetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 35 · prototype

```
FText UE::UAF::Editor::FVariableCustomization::GetCategory() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341811)

<a id="sym-341825"></a>

## UE::UAF::Editor::FVariableCustomization::SetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 36 · prototype

```
void UE::UAF::Editor::FVariableCustomization::SetCategory(const FText & InNewCategory,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0342.md#sym-341812)

<a id="sym-341826"></a>

## UE::UAF::Editor::FVariableCustomization::OnVerifyCategoryName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 37 · prototype

```
bool UE::UAF::Editor::FVariableCustomization::OnVerifyCategoryName(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0342.md#sym-341813)

<a id="sym-341827"></a>

## UE::UAF::Editor::FVariableCustomization::OnCategorySelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 38 · prototype

```
void UE::UAF::Editor::FVariableCustomization::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0342.md#sym-341814)

<a id="sym-341828"></a>

## UE::UAF::Editor::FVariableCustomization::PopulateCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 39 · prototype

```
void UE::UAF::Editor::FVariableCustomization::PopulateCategories()
```

[Разбор связанной реализации](symbols-0342.md#sym-341815)

<a id="sym-341829"></a>

## UE::UAF::Editor::FVariableCustomization::SetCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableCustomization.h, строка 40 · prototype

```
void UE::UAF::Editor::FVariableCustomization::SetCategory(const FString & CategoryName)
```

[Разбор связанной реализации](symbols-0342.md#sym-341817)

<a id="sym-341830"></a>

## UE::UAF::FVariableOverrideCommands::FVariableOverrideCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableOverrideCommands.cpp, строка 10 · function

```
UE::UAF::FVariableOverrideCommands::FVariableOverrideCommands()
```

AST · строки 10–13

```
11 Инициализирует — : TCommands<FVariableOverrideCommands>("UAF", LOCTEXT("UAFVariableOverrides", "Variable Overrides"), NAME_None, "AnimNextStyle")
12 Пустое тело функции.
```

<a id="sym-341831"></a>

## UE::UAF::FVariableOverrideCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableOverrideCommands.cpp, строка 15 · function

```
void UE::UAF::FVariableOverrideCommands::RegisterCommands()
```

AST · строки 15–20

```
17 Вызывает UI_COMMAND(OverrideVariable, "Override Variable", "Override this variable from its inherited value.", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ResetPropertyToDefault, "Reset to Default", "Revert this property to its inherited value, but retain its override.", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ClearOverride, "Clear Override", "Revert this property to its inherited value, and clear its override.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-341832"></a>

## UE::UAF::FVariableOverrideCommands::FVariableOverrideCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableOverrideCommands.h, строка 14 · prototype

```
UE::UAF::FVariableOverrideCommands::FVariableOverrideCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341830)

<a id="sym-341833"></a>

## UE::UAF::FVariableOverrideCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableOverrideCommands.h, строка 16 · prototype

```
void UE::UAF::FVariableOverrideCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341831)

<a id="sym-341834"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 26 · function

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 26–207

```
28 Записывает в PropertyHandle значение InPropertyHandle
30 Объявляет — const FString AllowedType = PropertyHandle->GetMetaData("AllowedType");
31 Записывает в FilterType значение FAnimNextParamType::FromString(AllowedType)
33 Записывает в bIsContextSensitive значение PropertyHandle->GetMetaData("ShowAll") != TEXT("true")
36 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects = InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
37 Перебор — for (TWeakObjectPtr<UObject> WeakObject : Objects)
39   Если (UObject* Object = WeakObject.Get())
41     Объявляет — UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(Object);
42     Если (Asset != nullptr)
44       Вызывает FilterAssets.Add(Asset)
47     Объявляет — UUAFRigVMAsset* OuterAsset = Object->GetTypedOuter<UUAFRigVMAsset>();
48     Если (OuterAsset != nullptr)
50       Вызывает FilterAssets.Add(OuterAsset)
53     Объявляет — UUAFComponent* Component = Cast<UUAFComponent>(Object);
54     Если (Component != nullptr)
56       Объявляет — const UUAFSystem* System = nullptr;
58       Если (Component->GetAssetData().IsValid())
60         Если (Component->GetAssetData().GetScriptStruct()->IsChildOf<FUAFSystemFactoryAsset_System>())
62           Записывает в System значение Component->GetAssetData().Get<FUAFSystemFactoryAsset_System>().System.Get()
64         Иначе
66           Объявляет — FUAFSystemFactoryParams FactoryParams = FSystemFactory::GetDefaultParamsForAsset(Component->GetAssetData());
67           Записывает в System значение FSystemFactory::BuildSystem(FactoryParams.GetBuilder())
71       Если (System)
73         Вызывает FilterAssets.Add(System)
80 Объявляет — TArray<TWeakObjectPtr<const UUAFRigVMAsset>> ReferencedAssets;
81 Перебор — for (TWeakObjectPtr<const UUAFRigVMAsset> FilterAsset : FilterAssets)
83   Перебор — for (const UUAFRigVMAsset* ReferencedAsset : FilterAsset->GetReferencedVariableAssets())
85     Вызывает ReferencedAssets.Add(ReferencedAsset)
89 Вызывает FilterAssets.Append(ReferencedAssets)
91 Объявляет — FVariablePickerArgs Args;
92 Записывает в Args.OnVariablePicked значение FOnVariablePicked::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { FScopedTransaction Transaction(LOCTEXT("PickVariableReference", "Pick Variable Reference")); PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([this, &InVariableReference](void* RawData, const int32 DataIndex, const int32 NumDatas) { SetValue(InVariableReference, RawData); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); UpdateCachedData(); })
110 Если (FilterType.IsValid())
112   Записывает в Args.CompatibleTypes значение { FilterType }
115 Записывает в Args.OnFilterVariableType значение FOnFilterVariableType::CreateLambda([](const FAnimNextParamType& InParamType) -> EFilterVariableResult { if (InParamType.IsValid()) { const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument(); if (!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE) { return EFilterVariableResult::Exclude; } } return EFilterVariableResult::Include; })
128 Если (FilterAssets.Num() > 0)
130   Записывает в OnIsContextSensitiveDelegate значение FOnIsContextSensitive::CreateLambda([this]() { return bIsContextSensitive; })
135   Записывает в Args.OnIsContextSensitive значение &OnIsContextSensitiveDelegate
136   Записывает в Args.OnContextSensitivityChanged значение FOnContextSensitivityChanged::CreateLambda([this](bool bInIsContextSensitive) { bIsContextSensitive = bInIsContextSensitive; })
141   Записывает в Args.OnGetIncludeExcludeFilter значение FOnGetIncludeExcludeFilter::CreateLambda([this](EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter) { // If we are context-sensitive and we have filter assets, we allow private variable references from those assets if (bIsContextSensitive && FilterAssets.Num() > 0) { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } else { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } })
157 Записывает в Args.OnFilterVariable значение FOnFilterVariable::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference) { if (FilterAssets.Num() == 0 || !bIsContextSensitive) { return EFilterVariableResult::Include; } for (TWeakObjectPtr<const UUAFRigVMAsset> WeakFilterAsset : FilterAssets) { if (const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get()) { FSoftObjectPath FilterAssetPath(FilterAsset); if (InVariableReference.GetSoftObjectPath() == FilterAssetPath) { return EFilterVariableResult::Include; } } } return EFilterVariableResult::Exclude; })
179 Операция — InHeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVariablePickerCombo) .PickerArgs(Args) .VariableName_Lambda([this]() { return bMultipleValues ? LOCTEXT("MultipleValues", "Multiple Values") : FText::FromName(CachedVariableReference.GetName()); }) .VariableTooltip_Lambda([this]() { return bMultipleValues ? LOCTEXT("MultipleValues", "Multiple Values") : FText::Format(LOCTEXT("VariableTooltipFormat", "{0}\n{1}"), FText::FromName(CachedVariableReference.GetName()), FText::FromString(CachedVariableReference.GetSoftObjectPath().ToString())); }) .OnGetVariableReference_Lambda([this]() { return CachedVariableReference; }) .OnGetVariableType_Lambda([this]() { return CachedType; }) ]
206 Вызывает UpdateCachedData()
```

<a id="sym-341835"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 93 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910102(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 93–108

```
92 Захват лямбды — [this]
94 Объявляет — FScopedTransaction Transaction(LOCTEXT("PickVariableReference", "Pick Variable Reference"));
96 Вызывает PropertyHandle->NotifyPreChange()
98 Вызывает PropertyHandle->EnumerateRawData([this, &InVariableReference](void* RawData, const int32 DataIndex, const int32 NumDatas) { SetValue(InVariableReference, RawData); return true; })
104 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
105 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
107 Вызывает UpdateCachedData()
```

<a id="sym-341836"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910102::__anon087e94910202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 99 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910102::__anon087e94910202(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [this, &InVariableReference]
100 Вызывает SetValue(InVariableReference, RawData)
101 Возвращает true
```

<a id="sym-341837"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 116 · function

```
EFilterVariableResult UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910302(const FAnimNextParamType& InParamType)
```

Лямбда AST · строки 116–126

```
115 Захват лямбды — []
117 Если (InParamType.IsValid())
119   Объявляет — const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument();
120   Если (!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE)
122     Возвращает EFilterVariableResult::Exclude
125 Возвращает EFilterVariableResult::Include
```

<a id="sym-341838"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 131 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910402()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Возвращает bIsContextSensitive
```

<a id="sym-341839"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 137 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910502(bool bInIsContextSensitive)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Записывает в bIsContextSensitive значение bInIsContextSensitive
```

<a id="sym-341840"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 142 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910602(EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter)
```

Лямбда AST · строки 142–154

```
141 Захват лямбды — [this]
144 Если (bIsContextSensitive && FilterAssets.Num() > 0)
146   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared
147   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
149 Иначе
151   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public
152   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
```

<a id="sym-341841"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 158 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910702(const FAnimNextSoftVariableReference& InVariableReference)
```

Лямбда AST · строки 158–177

```
157 Захват лямбды — [this]
159 Если (FilterAssets.Num() == 0 || !bIsContextSensitive)
161   Возвращает EFilterVariableResult::Include
164 Перебор — for (TWeakObjectPtr<const UUAFRigVMAsset> WeakFilterAsset : FilterAssets)
166   Если (const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get())
168     Объявляет — FSoftObjectPath FilterAssetPath(FilterAsset);
169     Если (InVariableReference.GetSoftObjectPath() == FilterAssetPath)
171       Возвращает EFilterVariableResult::Include
176 Возвращает EFilterVariableResult::Exclude
```

<a id="sym-341842"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 189 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910802()
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this]
190 Возвращает bMultipleValues ? LOCTEXT("MultipleValues", "Multiple Values") : FText::FromName(CachedVariableReference.GetName())
```

<a id="sym-341843"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 193 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910902()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Возвращает bMultipleValues ? LOCTEXT("MultipleValues", "Multiple Values") : FText::Format(LOCTEXT("VariableTooltipFormat", "{0}\n{1}"), FText::FromName(CachedVariableReference.GetName()), FText::FromString(CachedVariableReference.GetSoftObjectPath().ToString()))
```

<a id="sym-341844"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 197 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910a02()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this]
198 Возвращает CachedVariableReference
```

<a id="sym-341845"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 201 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader::__anon087e94910b02()
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [this]
202 Возвращает CachedType
```

<a id="sym-341846"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 209 · function

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-341847"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::SetValue

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 213 · function

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::SetValue(const FAnimNextSoftVariableReference & InVariableReference,void * InValue) const
```

AST · строки 213–217

```
215 Объявляет — FAnimNextVariableReference& VariableReference = *static_cast<FAnimNextVariableReference*>(InValue);
216 Записывает в VariableReference значение FAnimNextVariableReference(InVariableReference)
```

<a id="sym-341848"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::GetValue

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 219 · function

```
FAnimNextSoftVariableReference UE::UAF::Editor::FVariableReferencePropertyCustomization::GetValue(const void * InValue) const
```

AST · строки 219–222

```
221 Возвращает FAnimNextSoftVariableReference(*static_cast<const FAnimNextVariableReference*>(InValue))
```

<a id="sym-341849"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 224 · function

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData()
```

AST · строки 224–271

```
226 Записывает в bMultipleValues значение false
227 Записывает в CachedVariableReference значение FAnimNextSoftVariableReference()
228 Записывает в CachedType значение FAnimNextParamType()
230 Объявляет — TOptional<FAnimNextParamType> CommonType;
231 Объявляет — TOptional<FAnimNextSoftVariableReference> CommonVariableReference;
232 Вызывает PropertyHandle->EnumerateConstRawData([this, &CommonType, &CommonVariableReference](const void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSoftVariableReference VariableReference = GetValue(RawData); if(!CommonVariableReference.IsSet()) { CommonVariableReference = FAnimNextSoftVariableReference(VariableReference); } else if(CommonVariableReference.GetValue() != VariableReference) { // No common variable reference CommonVariableReference = FAnimNextSoftVariableReference(); } FAnimNextParamType Type = UncookedOnly::FUtils::FindVariableType(VariableReference); if(!CommonType.IsSet()) { CommonType = Type; } else if(CommonType.GetValue() != Type) { // No common type CommonType = FAnimNextParamType(); } return true; })
258 Если (CommonVariableReference.IsSet())
260   Записывает в CachedVariableReference значение CommonVariableReference.GetValue()
262 Иначе
264   Записывает в bMultipleValues значение true
267 Если (CommonType.IsSet())
269   Записывает в CachedType значение CommonType.GetValue()
```

<a id="sym-341850"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData::__anon087e94910c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.cpp, строка 233 · function

```
UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData::__anon087e94910c02(const void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 233–256

```
232 Захват лямбды — [this, &CommonType, &CommonVariableReference]
234 Объявляет — FAnimNextSoftVariableReference VariableReference = GetValue(RawData);
235 Если (!CommonVariableReference.IsSet())
237   Записывает в CommonVariableReference значение FAnimNextSoftVariableReference(VariableReference)
239 Иначе
239   Если (CommonVariableReference.GetValue() != VariableReference)
242     Записывает в CommonVariableReference значение FAnimNextSoftVariableReference()
245 Объявляет — FAnimNextParamType Type = UncookedOnly::FUtils::FindVariableType(VariableReference);
246 Если (!CommonType.IsSet())
248   Записывает в CommonType значение Type
250 Иначе
250   Если (CommonType.GetValue() != Type)
253     Записывает в CommonType значение FAnimNextParamType()
255 Возвращает true
```

<a id="sym-341851"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::SetValue

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.h, строка 20 · prototype

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::SetValue(const FAnimNextSoftVariableReference & InVariableReference,void * InValue) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341847)

<a id="sym-341852"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::GetValue

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.h, строка 21 · prototype

```
FAnimNextSoftVariableReference UE::UAF::Editor::FVariableReferencePropertyCustomization::GetValue(const void * InValue) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341848)

<a id="sym-341853"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.h, строка 25 · prototype

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341834)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-341854"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.h, строка 26 · prototype

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0342.md#sym-341846)

<a id="sym-341855"></a>

## UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Variables/VariableReferencePropertyCustomization.h, строка 28 · prototype

```
void UE::UAF::Editor::FVariableReferencePropertyCustomization::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0342.md#sym-341849)

<a id="sym-341856"></a>

## UAnimNextWorkspaceEditorMode::UAnimNextWorkspaceEditorMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 37 · function

```
UAnimNextWorkspaceEditorMode::UAnimNextWorkspaceEditorMode()
```

AST · строки 37–43

```
39 Записывает в Info значение FEditorModeInfo(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace, LOCTEXT("AnimNextWorkspaceEditorModeName", "AnimNextWorkspaceEditorMode"), FSlateIcon(), false)
```

<a id="sym-341857"></a>

## UAnimNextWorkspaceEditorMode::Enter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 45 · function

```
void UAnimNextWorkspaceEditorMode::Enter()
```

AST · строки 45–144

```
47 Вызывает Super::Enter()
49 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
50 Если (!WorkspaceEditor.IsValid())
52   Завершает вызов без значения
55 Вызывает WorkspaceEditor->OnFocusedDocumentChanged().AddUObject(this, &UAnimNextWorkspaceEditorMode::HandleFocusedDocumentChanged)
57 Объявляет — TArray<UObject*> Assets;
58 Вызывает WorkspaceEditor->GetOpenedAssets<UUAFRigVMAsset>(Assets)
59 Перебор — for(UObject* Asset : Assets)
61   Объявляет — UUAFRigVMAsset* AnimNextRigVMAsset = static_cast<UUAFRigVMAsset*>(Asset);
62   Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
64   Объявляет — TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData = EditorData;
65   Вызывает EditorData->RigVMCompiledEvent.RemoveAll(this)
66   Вызывает EditorData->RigVMCompiledEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent)
67   Вызывает EditorData->RigVMGraphModifiedEvent.RemoveAll(this)
68   Вызывает EditorData->RigVMGraphModifiedEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent, WeakEditorData)
69   Вызывает EditorData->RecompileRequiredChangedEvent.RemoveAll(this)
70   Вызывает EditorData->RecompileRequiredChangedEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::UpdateCompileStatus)
72   Вызывает WeakAssets.Add(Asset)
76 Объявляет — IConsoleVariable* EnableUAFBrowserCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("a.UAF.EnableUAFBrowser"));
77 Если (EnableUAFBrowserCVar && EnableUAFBrowserCVar->GetBool())
79   Объявляет — using namespace UE::UAF::Editor;
81   Объявляет — FWidgetDrawerConfig UAFDrawer(FUAFBrowserTabSummoner::StatusBarSystemDrawerID);
82   Объявляет — TWeakPtr<UE::Workspace::IWorkspaceEditor> WeakEditor = WorkspaceEditor;
84   Если (!UAFBrowserStatusbarWidget)
86     Объявляет — FUAFBrowserTabSummoner UAFBrowserTabSummoner(WorkspaceEditor, ETabState::StatusbarTab, FUAFBrowserTabSummoner::DrawerTabID, LOCTEXT("UAFBrowserDrawerLabel", "UAF Browser (Drawer)"));
87     Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
88     Записывает в UAFBrowserStatusbarWidget значение UAFBrowserTabSummoner.CreateTabBody(SpawnInfo)
91   Объявляет — TWeakPtr<SWidget> WeakUAFBrowserStatusbarWidget = UAFBrowserStatusbarWidget;
92   Вызывает UAFDrawer.GetDrawerContentDelegate.BindLambda([WeakEditor, WeakUAFBrowserStatusbarWidget]() { if (TSharedPtr<UE::Workspace::IWorkspaceEditor> EditorPtr = WeakEditor.Pin()) { if (TSharedPtr<SWidget> UAFBrowserStatusbarWidgetPinned = WeakUAFBrowserStatusbarWidget.Pin()) { return UAFBrowserStatusbarWidgetPinned.ToSharedRef(); } } return SNullWidget::NullWidget; })
104   Вызывает UAFDrawer.OnDrawerOpenedDelegate.BindLambda([WeakEditor](FName StatusBarWithDrawerName) { // @TODO: DarenC - Find best focus targets, these have issues dismissing via hotkey, but without these we have issues dismissing via click //if (TSharedPtr<UE::Workspace::IWorkspaceEditor> EditorPtr = WeakEditor.Pin()) //{ // FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), EditorPtr->GetExternalEditorWidget(FUAFBrowserTabSummoner::StatusBarSystemDrawerID)); //} })
112   Вызывает UAFDrawer.OnDrawerDismissedDelegate.BindLambda([WeakEditor](const TSharedPtr<SWidget>& NewlyFocusedWidget) { // @TODO: DarenC - Find best focus targets, these have issues dismissing via hotkey, but without these we have issues dismissing via click //if (TSharedPtr<UE::Workspace::IWorkspaceEditor> EditorPtr = WeakEditor.Pin()) //{ // FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), EditorPtr->GetDetailsView()); //} })
120   Записывает в UAFDrawer.ButtonText значение LOCTEXT("StatusBar_UAFBrowser", "UAF Browser")
121   Записывает в UAFDrawer.ToolTipText значение LOCTEXT("StatusBar_UAFBrowserToolTip", "Opens UAF Browser (Ctrl+Shift+Space).")
124   Записывает в UAFDrawer.Icon значение FAppStyle::Get().GetBrush("ContentBrowser.TabIcon")
125   Вызывает WorkspaceEditor->RegisterDrawer(MoveTemp(UAFDrawer), 1)
128 Вызывает UpdateCompileStatus()
130 Записывает в RewindDebuggerExtension значение MakeShared<UE::UAF::Editor::FRewindDebuggerWorkspaceExtension>()
131 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerExtension.Get())
133 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(WorkspaceEditor->GetToolMenuToolbarName()))
135   Объявляет — FToolMenuSection& DebugSection = Menu->AddSection("Debug", FText::GetEmpty(), FToolMenuInsert("WorkspaceOperations", EToolMenuInsertType::After));
137   Объявляет — TSharedRef<UE::UAF::Editor::SDebugObjectSelector> DebugObjectSelectorWidget = SNew(UE::UAF::Editor::SDebugObjectSelector) .GetDebugObjects_UObject(this, &UAnimNextWorkspaceEditorMode::GetDebugObjects);
140   Записывает в DebugObjectSelector значение DebugObjectSelectorWidget
142   Вызывает DebugSection.AddEntry(FToolMenuEntry::InitWidget("DebugObjectSelector", DebugObjectSelectorWidget, FText::GetEmpty(), true, false, true))
```

<a id="sym-341858"></a>

## UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 93 · function

```
UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30102()
```

Лямбда AST · строки 93–103

```
92 Захват лямбды — [WeakEditor, WeakUAFBrowserStatusbarWidget]
94 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> EditorPtr = WeakEditor.Pin())
96   Если (TSharedPtr<SWidget> UAFBrowserStatusbarWidgetPinned = WeakUAFBrowserStatusbarWidget.Pin())
98     Возвращает UAFBrowserStatusbarWidgetPinned.ToSharedRef()
102 Возвращает SNullWidget::NullWidget
```

<a id="sym-341859"></a>

## UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 105 · function

```
UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30202(FName StatusBarWithDrawerName)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [WeakEditor]
105 Пустое тело функции.
```

<a id="sym-341860"></a>

## UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 113 · function

```
UAnimNextWorkspaceEditorMode::Enter::__anoncbf4f3d30302(const TSharedPtr<SWidget>& NewlyFocusedWidget)
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [WeakEditor]
113 Пустое тело функции.
```

<a id="sym-341861"></a>

## UAnimNextWorkspaceEditorMode::Exit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 146 · function

```
void UAnimNextWorkspaceEditorMode::Exit()
```

AST · строки 146–190

```
148 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
149 Если (WorkspaceEditor.IsValid())
151   Объявляет — const TSharedRef<FUICommandList>& CommandList = WorkspaceEditor->GetToolkitCommands();
152   Объявляет — const UE::UAF::FRigVMCommands& RigVMCommands = UE::UAF::FRigVMCommands::Get();
153   Вызывает CommandList->UnmapAction(RigVMCommands.Compile)
154   Вызывает CommandList->UnmapAction(RigVMCommands.AutoCompile)
156   Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(WorkspaceEditor->GetToolMenuToolbarName()))
158     Вызывает Menu->RemoveSection("Debug")
162 Вызывает Super::Exit()
164 Перебор — for (TPair<FObjectKey, TSharedRef<UE::UAF::Editor::IAssetCompilationHandler>>& AssetCompiler : AssetCompilers)
166   Объявляет — TSharedRef<UE::UAF::Editor::IAssetCompilationHandler> AssetCompilerRef = AssetCompiler.Value;
167   Вызывает AssetCompilerRef->OnCompileStatusChanged().Unbind()
170 Вызывает AssetCompilers.Reset()
172 Перебор — for(TObjectKey<UObject> Asset : WeakAssets)
174   Объявляет — UUAFRigVMAsset* AnimNextRigVMAsset = Cast<UUAFRigVMAsset>(Asset.ResolveObjectPtr());
175   Если (AnimNextRigVMAsset == nullptr)
177     Переходит к следующей итерации — continue;
177     Операция — ;
180   Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
182   Вызывает EditorData->RigVMCompiledEvent.RemoveAll(this)
183   Вызывает EditorData->RigVMGraphModifiedEvent.RemoveAll(this)
184   Вызывает EditorData->RecompileRequiredChangedEvent.RemoveAll(this)
187 Вызывает WeakAssets.Reset()
189 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerExtension.Get())
```

<a id="sym-341862"></a>

## UAnimNextWorkspaceEditorMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 192 · function

```
void UAnimNextWorkspaceEditorMode::BindCommands()
```

AST · строки 192–213

```
194 Вызывает Super::BindCommands()
196 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
197 Если (!WorkspaceEditor.IsValid())
199   Завершает вызов без значения
202 Объявляет — TSharedRef<FUICommandList> ToolkitCommands = WorkspaceEditor->GetToolkitCommands();
204 Объявляет — const UE::UAF::FRigVMCommands& RigVMCommands = UE::UAF::FRigVMCommands::Get();
205 Вызывает ToolkitCommands->MapAction(RigVMCommands.Compile, FExecuteAction::CreateUObject(this, &UAnimNextWorkspaceEditorMode::HandleCompile), FCanExecuteAction::CreateUObject(this, &UAnimNextWorkspaceEditorMode::CanCompile))
209 Вызывает ToolkitCommands->MapAction(RigVMCommands.AutoCompile, FExecuteAction::CreateUObject(this, &UAnimNextWorkspaceEditorMode::HandleAutoCompile), FCanExecuteAction::CreateUObject(this, &UAnimNextWorkspaceEditorMode::CanCompile), FIsActionChecked::CreateUObject(this, &UAnimNextWorkspaceEditorMode::IsAutoCompileChecked))
```

<a id="sym-341863"></a>

## UAnimNextWorkspaceEditorMode::HandleCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 215 · function

```
void UAnimNextWorkspaceEditorMode::HandleCompile()
```

AST · строки 215–258

```
217 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
218 Если (!WorkspaceEditor.IsValid())
220   Завершает вызов без значения
223 Объявляет — TArray<UUAFRigVMAsset*> AssetsToCompile;
225 Объявляет — FText JobName = LOCTEXT("DefaultJobName", "Job");
226 Если (UObject* FocusedDocument = WorkspaceEditor->GetFocusedWorkspaceDocument().GetObject())
229   Объявляет — UObject* FocussedObject = FocusedDocument;
230   Цикл с условием — while(FocussedObject && (!FocussedObject->IsAsset() || FocussedObject->IsPackageExternal()))
232     Записывает в FocussedObject значение FocussedObject->GetOuter()
235   Если (UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(FocussedObject))
237     Записывает в JobName значение FText::FromName(Asset->GetFName())
238     Вызывает AssetsToCompile.Add(Asset)
242 Если (AssetsToCompile.Num() == 0)
244   Завершает вызов без значения
248 Объявляет — UE::UAF::UncookedOnly::FCompilationScope CompileScope(JobName, AssetsToCompile);
250 Объявляет — UE::UAF::Editor::FAnimNextEditorModule& AnimNextEditorModule = FModuleManager::LoadModuleChecked<UE::UAF::Editor::FAnimNextEditorModule>("UAFEditor");
251 Перебор — for(UObject* AssetToCompile : AssetsToCompile)
253   Если (TSharedPtr<UE::UAF::Editor::IAssetCompilationHandler> FoundCompiler = GetAssetCompiler(AssetToCompile))
255     Вызывает FoundCompiler->Compile(WorkspaceEditor.ToSharedRef(), AssetToCompile)
```

<a id="sym-341864"></a>

## UAnimNextWorkspaceEditorMode::CanCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 260 · function

```
bool UAnimNextWorkspaceEditorMode::CanCompile() const
```

AST · строки 260–264

```
262 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
263 Возвращает WorkspaceEditor.IsValid()
```

<a id="sym-341865"></a>

## UAnimNextWorkspaceEditorMode::HandleAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 266 · function

```
void UAnimNextWorkspaceEditorMode::HandleAutoCompile()
```

AST · строки 266–277

```
268 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
269 Если (WorkspaceEditor.IsValid())
271   Если (UUAFRigVMAsset* FocusedAsset = Cast<UUAFRigVMAsset>(WorkspaceEditor->GetFocusedAsset()))
273     Объявляет — UUAFRigVMAssetEditorData* FocusedAssetEditorData = CastChecked<UUAFRigVMAssetEditorData>(FocusedAsset->EditorData);
274     Вызывает FocusedAssetEditorData->SetAutoVMRecompile(!FocusedAssetEditorData->GetAutoVMRecompile())
```

<a id="sym-341866"></a>

## UAnimNextWorkspaceEditorMode::IsAutoCompileChecked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 279 · function

```
bool UAnimNextWorkspaceEditorMode::IsAutoCompileChecked() const
```

AST · строки 279–292

```
281 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
282 Если (WorkspaceEditor.IsValid())
284   Если (UUAFRigVMAsset* FocusedAsset = Cast<UUAFRigVMAsset>(WorkspaceEditor->GetFocusedAsset()))
286     Объявляет — UUAFRigVMAssetEditorData* FocusedAssetEditorData = CastChecked<UUAFRigVMAssetEditorData>(FocusedAsset->EditorData);
287     Возвращает FocusedAssetEditorData->GetAutoVMRecompile()
291 Возвращает false
```

<a id="sym-341867"></a>

## UAnimNextWorkspaceEditorMode::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 294 · function

```
void UAnimNextWorkspaceEditorMode::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

AST · строки 294–327

```
296 Объявляет — UObject* InObject = InDocument.GetObject();
298 Если (InObject == nullptr)
300   Завершает вызов без значения
303 Объявляет — UUAFRigVMAsset* AnimNextRigVMAsset = Cast<UUAFRigVMAsset>(InObject);
304 Если (AnimNextRigVMAsset == nullptr)
306   Записывает в AnimNextRigVMAsset значение InObject->GetTypedOuter<UUAFRigVMAsset>()
309 Если (AnimNextRigVMAsset == nullptr)
311   Завершает вызов без значения
315 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
316 Объявляет — TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData = EditorData;
317 Вызывает EditorData->RigVMCompiledEvent.RemoveAll(this)
318 Вызывает EditorData->RigVMCompiledEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent)
319 Вызывает EditorData->RigVMGraphModifiedEvent.RemoveAll(this)
320 Вызывает EditorData->RigVMGraphModifiedEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent, WeakEditorData)
321 Вызывает EditorData->RecompileRequiredChangedEvent.RemoveAll(this)
322 Вызывает EditorData->RecompileRequiredChangedEvent.AddUObject(this, &UAnimNextWorkspaceEditorMode::UpdateCompileStatus)
324 Вызывает WeakAssets.Add(AnimNextRigVMAsset)
326 Вызывает UpdateCompileStatus()
```

<a id="sym-341868"></a>

## UAnimNextWorkspaceEditorMode::UpdateCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 329 · function

```
void UAnimNextWorkspaceEditorMode::UpdateCompileStatus()
```

AST · строки 329–351

```
331 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = GetWorkspaceEditor();
332 Если (!WorkspaceEditor.IsValid())
334   Завершает вызов без значения
337 Объявляет — UUAFRigVMAsset* Asset = WorkspaceEditor->GetFocusedWorkspaceDocument().Export.GetFirstObjectOfType<UUAFRigVMAsset>();
339 Если (Asset)
341   Если (TSharedPtr<UE::UAF::Editor::IAssetCompilationHandler> FoundCompiler = GetAssetCompiler(Asset))
343     Объявляет — UE::UAF::Editor::ECompileStatus AssetCompileStatus = FoundCompiler->GetCompileStatus(WorkspaceEditor.ToSharedRef(), Asset);
344     Записывает в CompileStatus значение AssetCompileStatus
347 Иначе
349   Записывает в CompileStatus значение UE::UAF::Editor::ECompileStatus::Unknown
```

<a id="sym-341869"></a>

## UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 353 · function

```
void UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent(UObject * InAsset,URigVM * InVM,FRigVMExtendedExecuteContext & InExtendedExecuteContext)
```

Передаёт управление UpdateCompileStatus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает UpdateCompileStatus()
```

<a id="sym-341870"></a>

## UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 358 · function

```
void UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent(ERigVMGraphNotifType InType,URigVMGraph * InGraph,UObject * InSubject,TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData)
```

AST · строки 358–382

```
360 Если (InGraph == nullptr)
362   Завершает вызов без значения
365 Объявляет — UUAFRigVMAssetEditorData* EditorData = InGraph->GetTypedOuter<UUAFRigVMAssetEditorData>();
368 Если (!EditorData)
370   Записывает в EditorData значение WeakEditorData.Get()
373 Если (!ensureMsgf(EditorData, TEXT("Failed to find UAF asset for RigVM modification, asset may not update correctly. It also may fail to propagate dirty status to other assets.")))
375   Завершает вызов без значения
378 Если (EditorData->IsDirtyForRecompilation())
380   Записывает в CompileStatus значение UE::UAF::Editor::ECompileStatus::Dirty
```

<a id="sym-341871"></a>

## UAnimNextWorkspaceEditorMode::GetWorkspaceEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 384 · function

```
TSharedPtr<UE::Workspace::IWorkspaceEditor> UAnimNextWorkspaceEditorMode::GetWorkspaceEditor() const
```

AST · строки 384–398

```
386 Если (const UContextObjectStore* ContextObjectStore = GetModeManager()->GetInteractiveToolsContext()->ContextObjectStore)
388   Если (UAssetEditorToolkitMenuContext* Context = ContextObjectStore->FindContext<UAssetEditorToolkitMenuContext>())
390     Если (TSharedPtr<FAssetEditorToolkit> ToolkitShared = Context->Toolkit.Pin())
392       Возвращает StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(ToolkitShared)
397 Возвращает nullptr
```

<a id="sym-341872"></a>

## UAnimNextWorkspaceEditorMode::GetAssetCompiler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 400 · function

```
TSharedPtr<UE::UAF::Editor::IAssetCompilationHandler> UAnimNextWorkspaceEditorMode::GetAssetCompiler(UObject * InAsset)
```

AST · строки 400–416

```
402 Если (TSharedRef<UE::UAF::Editor::IAssetCompilationHandler>* FoundCompiler = AssetCompilers.Find(InAsset))
404   Возвращает *FoundCompiler
407 Объявляет — UE::UAF::Editor::FAnimNextEditorModule& AnimNextEditorModule = FModuleManager::LoadModuleChecked<UE::UAF::Editor::FAnimNextEditorModule>("UAFEditor");
408 Если (const UE::UAF::Editor::FAssetCompilationHandlerFactoryDelegate* FoundFactory = AnimNextEditorModule.FindAssetCompilationHandlerFactory(InAsset->GetClass()))
410   Объявляет — TSharedRef<UE::UAF::Editor::IAssetCompilationHandler> NewCompiler = AssetCompilers.Add(InAsset, FoundFactory->Execute(InAsset));
411   Вызывает NewCompiler->OnCompileStatusChanged().BindUObject(this, &UAnimNextWorkspaceEditorMode::UpdateCompileStatus)
412   Возвращает NewCompiler
415 Возвращает nullptr
```

<a id="sym-341873"></a>

## UAnimNextWorkspaceEditorMode::GetDebugObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 418 · function

```
void UAnimNextWorkspaceEditorMode::GetDebugObjects(TArray<UObject * > & OutObjects)
```

AST · строки 418–451

```
420 Цикл — for (TObjectIterator<UUAFComponent> It; It; ++It)
422   Объявляет — UUAFComponent* Object = *It;
424   Объявляет — UWorld* World = Object->GetWorld();
425   Если (!World || Object->HasAnyFlags(RF_ClassDefaultObject))
427     Переходит к следующей итерации — continue;
430   Объявляет — bool bPendingKill = false;
431   Объявляет — UObject* Outer = Object;
432   Тело цикла — do
434     Записывает в bPendingKill значение !IsValid(Outer)
435     Записывает в Outer значение Outer->GetOuter()
432   Условие продолжения — (!bPendingKill && Outer != nullptr)
439   Если (bPendingKill)
441     Переходит к следующей итерации — continue;
444   Если (World->WorldType != EWorldType::PIE)
446     Переходит к следующей итерации — continue;
449   Вызывает OutObjects.Add(Object)
```

<a id="sym-341874"></a>

## UAnimNextWorkspaceEditorMode::GetRewindDebuggerExtension

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 453 · function

```
TSharedPtr<UE::UAF::Editor::FRewindDebuggerWorkspaceExtension> UAnimNextWorkspaceEditorMode::GetRewindDebuggerExtension()
```

AST · строки 453–456

```
455 Возвращает RewindDebuggerExtension
```

<a id="sym-341875"></a>

## UAnimNextWorkspaceEditorMode::GetDebugObjectSelector

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.cpp, строка 458 · function

```
TSharedPtr<UE::UAF::Editor::IDebugObjectSelector> UAnimNextWorkspaceEditorMode::GetDebugObjectSelector()
```

AST · строки 458–461

```
460 Возвращает DebugObjectSelector
```

<a id="sym-341876"></a>

## UAnimNextWorkspaceEditorMode::UAnimNextWorkspaceEditorMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 39 · prototype

```
UAnimNextWorkspaceEditorMode::UAnimNextWorkspaceEditorMode()
```

[Разбор связанной реализации](symbols-0342.md#sym-341856)

<a id="sym-341877"></a>

## UAnimNextWorkspaceEditorMode::GetLatestCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 42 · function

```
UE::UAF::Editor::ECompileStatus UAnimNextWorkspaceEditorMode::GetLatestCompileStatus() const
```

AST · строки 42–42

```
42 Возвращает CompileStatus
```

<a id="sym-341878"></a>

## UAnimNextWorkspaceEditorMode::GetState

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 45 · function

```
const FAnimNextWorkspaceState & UAnimNextWorkspaceEditorMode::GetState() const
```

Границы Ctags · строки 45–45

```
45 Возвращает State
```

<a id="sym-341879"></a>

## UAnimNextWorkspaceEditorMode::GetRewindDebuggerExtension

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 47 · prototype

```
TSharedPtr<UE::UAF::Editor::FRewindDebuggerWorkspaceExtension> UAnimNextWorkspaceEditorMode::GetRewindDebuggerExtension()
```

[Разбор связанной реализации](symbols-0342.md#sym-341874)

<a id="sym-341880"></a>

## UAnimNextWorkspaceEditorMode::GetDebugObjectSelector

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 49 · prototype

```
TSharedPtr<UE::UAF::Editor::IDebugObjectSelector> UAnimNextWorkspaceEditorMode::GetDebugObjectSelector()
```

[Разбор связанной реализации](symbols-0342.md#sym-341875)

<a id="sym-341881"></a>

## UAnimNextWorkspaceEditorMode::IsAutoCompileChecked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 51 · prototype

```
bool UAnimNextWorkspaceEditorMode::IsAutoCompileChecked() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341866)

<a id="sym-341882"></a>

## UAnimNextWorkspaceEditorMode::IsCompatibleWith

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 55 · function

```
bool UAnimNextWorkspaceEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-341883"></a>

## UAnimNextWorkspaceEditorMode::Enter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 56 · prototype

```
void UAnimNextWorkspaceEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0342.md#sym-341857)

<a id="sym-341884"></a>

## UAnimNextWorkspaceEditorMode::Exit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 57 · prototype

```
void UAnimNextWorkspaceEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0342.md#sym-341861)

<a id="sym-341885"></a>

## UAnimNextWorkspaceEditorMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 58 · prototype

```
void UAnimNextWorkspaceEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0342.md#sym-341862)

<a id="sym-341886"></a>

## UAnimNextWorkspaceEditorMode::UsesToolkits

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 59 · function

```
bool UAnimNextWorkspaceEditorMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-341887"></a>

## UAnimNextWorkspaceEditorMode::HandleCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 60 · prototype

```
void UAnimNextWorkspaceEditorMode::HandleCompile()
```

[Разбор связанной реализации](symbols-0342.md#sym-341863)

<a id="sym-341888"></a>

## UAnimNextWorkspaceEditorMode::CanCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 61 · prototype

```
bool UAnimNextWorkspaceEditorMode::CanCompile() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341864)

<a id="sym-341889"></a>

## UAnimNextWorkspaceEditorMode::HandleAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 62 · prototype

```
void UAnimNextWorkspaceEditorMode::HandleAutoCompile()
```

[Разбор связанной реализации](symbols-0342.md#sym-341865)

<a id="sym-341890"></a>

## UAnimNextWorkspaceEditorMode::UpdateCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 65 · prototype

```
void UAnimNextWorkspaceEditorMode::UpdateCompileStatus()
```

[Разбор связанной реализации](symbols-0342.md#sym-341868)

Комментарий исходника

```
Updates the compile status. Scans all opened assets in the workspace.
```

<a id="sym-341891"></a>

## UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 68 · prototype

```
void UAnimNextWorkspaceEditorMode::HandleRigVMCompiledEvent(UObject * InAsset,URigVM * InVM,FRigVMExtendedExecuteContext & InExtendedExecuteContext)
```

[Разбор связанной реализации](symbols-0342.md#sym-341869)

Комментарий исходника

```
Handle an asset in the workspace getting compiled
```

<a id="sym-341892"></a>

## UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 71 · prototype

```
void UAnimNextWorkspaceEditorMode::HandleRigVMModifiedEvent(ERigVMGraphNotifType InType,URigVMGraph * InGraph,UObject * InSubject,TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData)
```

[Разбор связанной реализации](symbols-0342.md#sym-341870)

Комментарий исходника

```
Handle an asset getting modified
```

<a id="sym-341893"></a>

## UAnimNextWorkspaceEditorMode::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 74 · prototype

```
void UAnimNextWorkspaceEditorMode::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

[Разбор связанной реализации](symbols-0342.md#sym-341867)

Комментарий исходника

```
Handle the document focus changing
```

<a id="sym-341894"></a>

## UAnimNextWorkspaceEditorMode::GetWorkspaceEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 76 · prototype

```
TSharedPtr<UE::Workspace::IWorkspaceEditor> UAnimNextWorkspaceEditorMode::GetWorkspaceEditor() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341871)

<a id="sym-341895"></a>

## UAnimNextWorkspaceEditorMode::GetAssetCompiler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 79 · prototype

```
TSharedPtr<UE::UAF::Editor::IAssetCompilationHandler> UAnimNextWorkspaceEditorMode::GetAssetCompiler(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0342.md#sym-341872)

Комментарий исходника

```
Lazily construct an asset compiler for the supplied asset
```

<a id="sym-341896"></a>

## UAnimNextWorkspaceEditorMode::GetDebugObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceEditorMode.h, строка 81 · prototype

```
void UAnimNextWorkspaceEditorMode::GetDebugObjects(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0342.md#sym-341873)

<a id="sym-341897"></a>

## UAnimNextWorkspaceFactory::UAnimNextWorkspaceFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 11 · function

```
UAnimNextWorkspaceFactory::UAnimNextWorkspaceFactory()
```

AST · строки 11–14

```
13 Вызывает SetSchemaClass(UAnimNextWorkspaceSchema::StaticClass())
```

<a id="sym-341898"></a>

## UAnimNextWorkspaceFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 16 · function

```
bool UAnimNextWorkspaceFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-341899"></a>

## UAnimNextWorkspaceFactory::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 21 · function

```
FText UAnimNextWorkspaceFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "UAF Workspace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("DisplayName", "UAF Workspace")
```

<a id="sym-341900"></a>

## UAnimNextWorkspaceFactory::GetMenuCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 26 · function

```
uint32 UAnimNextWorkspaceFactory::GetMenuCategories() const
```

AST · строки 26–29

```
28 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-341901"></a>

## UAnimNextWorkspaceFactory::GetMenuCategorySubMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 31 · function

```
const TArray<FText> & UAnimNextWorkspaceFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 31–35

```
33 Объявляет — static const TArray<FText> Categories = { LOCTEXT("UAFSubMenu", "Animation Framework") };
34 Возвращает Categories
```

<a id="sym-341902"></a>

## UAnimNextWorkspaceFactory::ShouldShowInNewMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceFactory.cpp, строка 37 · function

```
bool UAnimNextWorkspaceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-341903"></a>

## UAnimNextWorkspaceSchema::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.cpp, строка 15 · function

```
FText UAnimNextWorkspaceSchema::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "UAF Workspace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("DisplayName", "UAF Workspace")
```

<a id="sym-341904"></a>

## UAnimNextWorkspaceSchema::GetSupportedAssetClassPaths

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.cpp, строка 20 · function

```
TConstArrayView<FTopLevelAssetPath> UAnimNextWorkspaceSchema::GetSupportedAssetClassPaths() const
```

AST · строки 20–25

```
22 Объявляет — const UE::UAF::Editor::FAnimNextEditorModule& Module = FModuleManager::Get().LoadModuleChecked<UE::UAF::Editor::FAnimNextEditorModule>("UAFEditor");
24 Возвращает Module.SupportedAssetClasses
```

<a id="sym-341905"></a>

## UAnimNextWorkspaceSchema::OnSaveWorkspaceState

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.cpp, строка 27 · function

```
void UAnimNextWorkspaceSchema::OnSaveWorkspaceState(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor,FInstancedStruct & OutWorkspaceState) const
```

AST · строки 27–36

```
29 Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(InWorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
30 Если (EditorMode == nullptr)
32   Завершает вызов без значения
35 Записывает в OutWorkspaceState значение FInstancedStruct::Make(EditorMode->State)
```

<a id="sym-341906"></a>

## UAnimNextWorkspaceSchema::OnLoadWorkspaceState

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.cpp, строка 38 · function

```
void UAnimNextWorkspaceSchema::OnLoadWorkspaceState(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor,const FInstancedStruct & InWorkspaceState) const
```

AST · строки 38–56

```
41 Вызывает InWorkspaceEditor->GetEditorModeManager().ActivateMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)
43 Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(InWorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
44 Если (EditorMode == nullptr)
46   Завершает вызов без значения
49 Объявляет — const FAnimNextWorkspaceState* State = InWorkspaceState.GetPtr<FAnimNextWorkspaceState>();
50 Если (State == nullptr)
52   Завершает вызов без значения
55 Записывает в EditorMode->State значение *State
```

<a id="sym-341907"></a>

## UAnimNextWorkspaceSchema::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 17 · prototype

```
FText UAnimNextWorkspaceSchema::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341903)

Комментарий исходника

```
UWorkspaceSchema interface
```

<a id="sym-341908"></a>

## UAnimNextWorkspaceSchema::GetSupportedAssetClassPaths

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 18 · prototype

```
TConstArrayView<FTopLevelAssetPath> UAnimNextWorkspaceSchema::GetSupportedAssetClassPaths() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341904)

<a id="sym-341909"></a>

## UAnimNextWorkspaceSchema::OnSaveWorkspaceState

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 19 · prototype

```
void UAnimNextWorkspaceSchema::OnSaveWorkspaceState(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor,FInstancedStruct & OutWorkspaceState) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341905)

<a id="sym-341910"></a>

## UAnimNextWorkspaceSchema::OnLoadWorkspaceState

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 20 · prototype

```
void UAnimNextWorkspaceSchema::OnLoadWorkspaceState(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor,const FInstancedStruct & InWorkspaceState) const
```

[Разбор связанной реализации](symbols-0342.md#sym-341906)

<a id="sym-341911"></a>

## UAnimNextWorkspaceSchema::SupportsViewport

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 21 · function

```
bool UAnimNextWorkspaceSchema::SupportsViewport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-341912"></a>

## UAnimNextWorkspaceSchema::CreateSceneDescription

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 22 · function

```
TObjectPtr<UWorkspaceViewportSceneDescription> UAnimNextWorkspaceSchema::CreateSceneDescription() const
```

AST · строки 22–22

```
22 Возвращает NewObject<UUAFViewportSceneDescription>()
```

<a id="sym-341913"></a>

## UAnimNextWorkspaceSchema::SupportsMultipleAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 23 · function

```
bool UAnimNextWorkspaceSchema::SupportsMultipleAssets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-341914"></a>

## UAnimNextWorkspaceSchema::HasPersistentRootAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 24 · function

```
bool UAnimNextWorkspaceSchema::HasPersistentRootAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-341915"></a>

## UAnimNextWorkspaceSchema::CanSaveWorkspace

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Workspace/AnimNextWorkspaceSchema.h, строка 25 · function

```
bool UAnimNextWorkspaceSchema::CanSaveWorkspace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-341916"></a>

## UE::UAF::Editor::FAssetCompilationHandler::FAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/AssetCompilationHandler.h, строка 17 · prototype

```
UE_API UE::UAF::Editor::FAssetCompilationHandler::FAssetCompilationHandler(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0340.md#sym-339339)

<a id="sym-341917"></a>

## UE::UAF::Editor::FAssetCompilationHandler::Compile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/AssetCompilationHandler.h, строка 21 · prototype

```
UE_API void UE::UAF::Editor::FAssetCompilationHandler::Compile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0340.md#sym-339340)

Комментарий исходника

```
IAssetCompilationHandler interface
```

<a id="sym-341918"></a>

## UE::UAF::Editor::FAssetCompilationHandler::SetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/AssetCompilationHandler.h, строка 22 · prototype

```
UE_API void UE::UAF::Editor::FAssetCompilationHandler::SetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset,bool bInAutoCompile)
```

[Разбор связанной реализации](symbols-0340.md#sym-339341)

<a id="sym-341919"></a>

## UE::UAF::Editor::FAssetCompilationHandler::GetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/AssetCompilationHandler.h, строка 23 · prototype

```
UE_API bool UE::UAF::Editor::FAssetCompilationHandler::GetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339342)

<a id="sym-341920"></a>

## UE::UAF::Editor::FAssetCompilationHandler::GetCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/AssetCompilationHandler.h, строка 24 · prototype

```
UE_API ECompileStatus UE::UAF::Editor::FAssetCompilationHandler::GetCompileStatus(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339343)

<a id="sym-341921"></a>

## UE::UAF::Editor::FUAFAssetPreviewFactory::CreateAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 45 · prototype

```
UE_API TSharedRef<IUAFAssetPreview> UE::UAF::Editor::FUAFAssetPreviewFactory::CreateAssetPreviewWidget(TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341922"></a>

## UE::UAF::Editor::FUAFAssetPreviewFactory::GetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 48 · prototype

```
UE_API const UStruct * UE::UAF::Editor::FUAFAssetPreviewFactory::GetPreviewType() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341923"></a>

## UE::UAF::Editor::FUAFAssetPreviewFactory::~FUAFAssetPreviewFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 50 · prototype

```
UE::UAF::Editor::FUAFAssetPreviewFactory::~FUAFAssetPreviewFactory()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341924"></a>

## UE::UAF::Editor::IUAFAssetPreview::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 66 · function

```
UE::UAF::Editor::IUAFAssetPreview::SLATE_BEGIN_ARGS(IUAFAssetPreview)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-341925"></a>

## UE::UAF::Editor::IUAFAssetPreview::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 67 · prototype

```
UE::UAF::Editor::IUAFAssetPreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-341926"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 77 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339640)

Комментарий исходника

```
Callback for when another asset of the same type is selected. Will load the asset async before updating preview.
When different assets are selected this preview should be replaced.
```

<a id="sym-341927"></a>

## UE::UAF::Editor::IUAFAssetPreview::GetAssetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 80 · prototype

```
UE_API const UStruct * UE::UAF::Editor::IUAFAssetPreview::GetAssetPreviewType() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341928"></a>

## UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 83 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad(const FSoftObjectPath & SoftObject,TFunction<void ()> && Callback)
```

[Разбор связанной реализации](symbols-0340.md#sym-339642)

Комментарий исходника

```
Utility method to load an asset async with function callback
```

<a id="sym-341929"></a>

## UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 86 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad(const FSoftObjectPath & SoftObject,FStreamableDelegate DelegateToCall)
```

[Разбор связанной реализации](symbols-0340.md#sym-339643)

Комментарий исходника

```
Utility method to load an asset async with a delegate callback
```

<a id="sym-341930"></a>

## UE::UAF::Editor::IUAFAssetPreview::CancelAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 89 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetPreview::CancelAsyncLoad()
```

[Разбор связанной реализации](symbols-0340.md#sym-339645)

Комментарий исходника

```
Utility method to cancel async load of asset to preview
```

<a id="sym-341931"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 98 · prototype

```
UE_API bool UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelected(const FAssetData & InAssetData)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341932"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 101 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339646)

Комментарий исходника

```
Called to show a loading widget when the asset is loading, and a preview widget when the asset is done loading.
```

<a id="sym-341933"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructLoadingAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 104 · prototype

```
UE_API TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetPreview::OnConstructLoadingAssetPreviewWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339648)

Комментарий исходника

```
Callback used to construct preview widget when async loading is occuring. Results should be stored in CachedLoadingAssetPreviewWidget.
```

<a id="sym-341934"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetPreview.h, строка 110 · prototype

```
UE_API TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetPreview::OnConstructAssetPreviewWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339649)

Комментарий исходника

```
Callback used to construct preview widget whenever async loading is done or an asset is already loaded. 
Implementers are encouraged to cache their results on first create to avoid widget recreation overhead.
```

<a id="sym-341935"></a>

## UE::UAF::Editor::IUAFAssetViewportPreview::OnConstructAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetViewportPreview.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetViewportPreview::OnConstructAssetPreviewWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339650)

Комментарий исходника

```
~ Begin IUAFAssetPreview Interface
```

<a id="sym-341936"></a>

## UE::UAF::Editor::IUAFAssetViewportPreview::OnCustomizePreviewScene

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetViewportPreview.h, строка 49 · prototype

```
UE_API void UE::UAF::Editor::IUAFAssetViewportPreview::OnCustomizePreviewScene(FAdvancedPreviewScene & InPreviewScene,FEditorViewportClient & InEditorViewportClient)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341937"></a>

## UE::UAF::Editor::IUAFAssetViewportPreview::UpdatePreviewWorld

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/IUAFAssetViewportPreview.h, строка 65 · prototype

```
UE_API EActiveTimerReturnType UE::UAF::Editor::IUAFAssetViewportPreview::UpdatePreviewWorld(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0340.md#sym-339651)

Комментарий исходника

```
Callback to tick the preview world
```

<a id="sym-341938"></a>

## UUAFAssetPreviewFactorySubsystem::AddAssetPreviewFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/UAFAssetPreviewFactorySubsystem.h, строка 37 · prototype

```
UE_API bool UUAFAssetPreviewFactorySubsystem::AddAssetPreviewFactory(TSharedPtr<UE::UAF::Editor::FUAFAssetPreviewFactory> InFactory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339652)

Комментарий исходника

```
Method to associate a preview factory with some type. For now only supports one factory per type.

@return True if the factory was added for the type, false if we already have a type for it
```

<a id="sym-341939"></a>

## UUAFAssetPreviewFactorySubsystem::GetAssetPreviewFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Common/AssetPreview/UAFAssetPreviewFactorySubsystem.h, строка 40 · prototype

```
UE_API const TSharedPtr<UE::UAF::Editor::FUAFAssetPreviewFactory> UUAFAssetPreviewFactorySubsystem::GetAssetPreviewFactory(const UStruct * InPreviewType) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339653)

Комментарий исходника

```
Get a Factory for the given type, or nullptr if no factory exists.
```

<a id="sym-341940"></a>

## UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::FFindInAnimNextRigVMAssetResult

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/FindInAnimNextRigVMAsset.h, строка 19 · prototype

```
UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::FFindInAnimNextRigVMAssetResult(const FFindInGraphResult::FCreateParams & InCreateParams)
```

[Разбор связанной реализации](symbols-0340.md#sym-339654)

<a id="sym-341941"></a>

## UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::JumpToNode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/FindInAnimNextRigVMAsset.h, строка 22 · prototype

```
void UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339655)

Комментарий исходника

```
~ Begin FFindInGraphResult Interface
```

<a id="sym-341942"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MakeSearchResult

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/FindInAnimNextRigVMAsset.h, строка 34 · prototype

```
TSharedPtr<FFindInGraphResult> UE::UAF::Editor::SFindInAnimNextRigVMAsset::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

[Разбор связанной реализации](symbols-0340.md#sym-339656)

Комментарий исходника

```
~ Begin SFindInGraph Interface
```

<a id="sym-341943"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokens

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/FindInAnimNextRigVMAsset.h, строка 35 · prototype

```
void UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0340.md#sym-339657)

<a id="sym-341944"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokensInNode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/FindInAnimNextRigVMAsset.h, строка 36 · prototype

```
bool UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0340.md#sym-339658)

<a id="sym-341945"></a>

## UE::UAF::Editor::IAnimNextEditorModule::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 41 · prototype

```
UE::UAF::Editor::IAnimNextEditorModule::DECLARE_MULTICAST_DELEGATE_ThreeParams(FCollectGraphMenuActionsMulticast,const TWeakPtr<UE::Workspace::IWorkspaceEditor> &,FGraphContextMenuBuilder &,const FActionMenuContextData &)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FCollectGraphMenuActionsMulticast,const TWeakPtr<UE::Workspace::IWorkspaceEditor> &,FGraphContextMenuBuilder &,const FActionMenuContextData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-341946"></a>

## UE::UAF::Editor::IAnimNextEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 44 · prototype

```
UE::UAF::Editor::IAnimNextEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FNodeDblClickNotificationMulticast,const UE::Workspace::FWorkspaceEditorContext &,const UEdGraphNode *)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodeDblClickNotificationMulticast,const UE::Workspace::FWorkspaceEditorContext &,const UEdGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-341947"></a>

## UE::UAF::Editor::IAnimNextEditorModule::RegisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 49 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::RegisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341948"></a>

## UE::UAF::Editor::IAnimNextEditorModule::UnregisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 53 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::UnregisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341949"></a>

## UE::UAF::Editor::IAnimNextEditorModule::AddWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 57 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::AddWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341950"></a>

## UE::UAF::Editor::IAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 61 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341951"></a>

## UE::UAF::Editor::IAnimNextEditorModule::RegisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 66 · prototype

```
FDelegateHandle UE::UAF::Editor::IAnimNextEditorModule::RegisterGraphMenuActionsProvider(const FOnCollectGraphMenuActionsDelegate & InCollectDelegate)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341952"></a>

## UE::UAF::Editor::IAnimNextEditorModule::UnregisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 70 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::UnregisterGraphMenuActionsProvider(const FDelegateHandle & InDelegateHandle)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341953"></a>

## UE::UAF::Editor::IAnimNextEditorModule::RegisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 75 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::RegisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath,FAssetCompilationHandlerFactoryDelegate InAssetCompilationHandlerFactory)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341954"></a>

## UE::UAF::Editor::IAnimNextEditorModule::UnregisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 79 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::UnregisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341955"></a>

## UE::UAF::Editor::IAnimNextEditorModule::RegisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 83 · prototype

```
FDelegateHandle UE::UAF::Editor::IAnimNextEditorModule::RegisterNodeDblClickHandler(const FNodeDblClickNotificationDelegate & InNodeDblClickNotificationDelegate)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341956"></a>

## UE::UAF::Editor::IAnimNextEditorModule::UnregisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 87 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::UnregisterNodeDblClickHandler(const FDelegateHandle & InDelegateHandle)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341957"></a>

## UE::UAF::Editor::IAnimNextEditorModule::EnableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 90 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::EnableAssetWizard()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341958"></a>

## UE::UAF::Editor::IAnimNextEditorModule::DisableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAnimNextEditorModule.h, строка 93 · prototype

```
void UE::UAF::Editor::IAnimNextEditorModule::DisableAssetWizard()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341959"></a>

## UE::UAF::Editor::IAssetCompilationHandler::~IAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 28 · prototype

```
UE::UAF::Editor::IAssetCompilationHandler::~IAssetCompilationHandler()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341960"></a>

## UE::UAF::Editor::IAssetCompilationHandler::Compile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 31 · prototype

```
void UE::UAF::Editor::IAssetCompilationHandler::Compile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-341961"></a>

## UE::UAF::Editor::IAssetCompilationHandler::SetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 34 · function

```
void UE::UAF::Editor::IAssetCompilationHandler::SetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset,bool bInAutoCompile)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-341962"></a>

## UE::UAF::Editor::IAssetCompilationHandler::GetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 37 · function

```
bool UE::UAF::Editor::IAssetCompilationHandler::GetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-341963"></a>

## UE::UAF::Editor::IAssetCompilationHandler::GetCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 40 · function

```
ECompileStatus UE::UAF::Editor::IAssetCompilationHandler::GetCompileStatus(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

AST · строки 40–40

```
40 Возвращает ECompileStatus::Unknown
```

<a id="sym-341964"></a>

## UE::UAF::Editor::IAssetCompilationHandler::OnCompileStatusChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/IAssetCompilationHandler.h, строка 43 · function

```
FSimpleDelegate & UE::UAF::Editor::IAssetCompilationHandler::OnCompileStatusChanged()
```

Границы Ctags · строки 43–43

```
43 Возвращает CompileStatusChangedDelegate
```

<a id="sym-341965"></a>

## UUAFViewportSceneDescription::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/UAF/Viewport/ViewportSceneDescription.h, строка 25 · prototype

```
void UUAFViewportSceneDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0342.md#sym-341293)

<a id="sym-341966"></a>

## UE::UAF::Editor::SVariablePickerCombo::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Variables/SVariablePickerCombo.h, строка 31 · function

```
UE::UAF::Editor::SVariablePickerCombo::SLATE_BEGIN_ARGS(SVariablePickerCombo)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-341967"></a>

## UE::UAF::Editor::SVariablePickerCombo::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Variables/SVariablePickerCombo.h, строка 34 · prototype

```
UE::UAF::Editor::SVariablePickerCombo::SLATE_ARGUMENT(FVariablePickerArgs,PickerArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Arguments for configuring the picker in the dropdown menu
```

<a id="sym-341968"></a>

## UE::UAF::Editor::SVariablePickerCombo::RequestRefresh

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Public/Variables/SVariablePickerCombo.h, строка 53 · prototype

```
void UE::UAF::Editor::SVariablePickerCombo::RequestRefresh()
```

[Разбор связанной реализации](symbols-0342.md#sym-341730)

<a id="sym-341969"></a>

## FAnimNextRigVMAssetOutlinerData::FAnimNextRigVMAssetOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 24 · prototype

```
FAnimNextRigVMAssetOutlinerData::FAnimNextRigVMAssetOutlinerData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341970"></a>

## FAnimNextRigVMAssetOutlinerData::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 26 · function

```
UUAFRigVMAsset * FAnimNextRigVMAssetOutlinerData::GetAsset() const
```

Возвращает результат SoftAssetPtr.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает SoftAssetPtr.LoadSynchronous()
```

<a id="sym-341971"></a>

## FAnimNextModuleOutlinerData::FAnimNextModuleOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 40 · prototype

```
FAnimNextModuleOutlinerData::FAnimNextModuleOutlinerData()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341972"></a>

## FAnimNextModuleOutlinerData::GetModule

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 42 · function

```
UUAFSystem * FAnimNextModuleOutlinerData::GetModule() const
```

AST · строки 42–45

```
44 Возвращает Cast<UUAFSystem>(GetAsset())
```

<a id="sym-341973"></a>

## FAnimNextSharedVariablesOutlinerData::FAnimNextSharedVariablesOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 53 · prototype

```
FAnimNextSharedVariablesOutlinerData::FAnimNextSharedVariablesOutlinerData()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341974"></a>

## FAnimNextSharedVariablesOutlinerData::GetSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 55 · function

```
UUAFSharedVariables * FAnimNextSharedVariablesOutlinerData::GetSharedVariables() const
```

AST · строки 55–58

```
57 Возвращает Cast<UUAFSharedVariables>(GetAsset())
```

<a id="sym-341975"></a>

## FAnimNextAssetEntryOutlinerData::FAnimNextAssetEntryOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 67 · prototype

```
FAnimNextAssetEntryOutlinerData::FAnimNextAssetEntryOutlinerData()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341976"></a>

## FAnimNextAssetEntryOutlinerData::GetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 69 · function

```
UUAFRigVMAssetEntry * FAnimNextAssetEntryOutlinerData::GetEntry() const
```

Возвращает результат SoftEntryPtr.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает SoftEntryPtr.LoadSynchronous()
```

<a id="sym-341977"></a>

## FAnimNextVariableOutlinerData::FAnimNextVariableOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 83 · prototype

```
FAnimNextVariableOutlinerData::FAnimNextVariableOutlinerData()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341978"></a>

## FAnimNextCollapseGraphsOutlinerDataBase::FAnimNextCollapseGraphsOutlinerDataBase

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 94 · prototype

```
FAnimNextCollapseGraphsOutlinerDataBase::FAnimNextCollapseGraphsOutlinerDataBase()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341979"></a>

## FAnimNextCollapseGraphsOutlinerDataBase::IsCollapsedGraphBase

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 99 · function

```
bool FAnimNextCollapseGraphsOutlinerDataBase::IsCollapsedGraphBase(const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 99–102

```
101 Возвращает InExport.HasData() && InExport.GetData().GetScriptStruct()->IsChildOf(FAnimNextCollapseGraphsOutlinerDataBase::StaticStruct())
```

<a id="sym-341980"></a>

## FAnimNextCollapseGraphOutlinerData::FAnimNextCollapseGraphOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 110 · prototype

```
FAnimNextCollapseGraphOutlinerData::FAnimNextCollapseGraphOutlinerData()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341981"></a>

## FAnimNextGraphFunctionOutlinerData::FAnimNextGraphFunctionOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 118 · prototype

```
FAnimNextGraphFunctionOutlinerData::FAnimNextGraphFunctionOutlinerData()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341982"></a>

## FAnimNextGraphOutlinerData::FAnimNextGraphOutlinerData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 129 · prototype

```
FAnimNextGraphOutlinerData::FAnimNextGraphOutlinerData()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-341983"></a>

## FAnimNextGraphOutlinerData::GetGraphInterface

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 131 · function

```
IUAFRigVMGraphInterface * FAnimNextGraphOutlinerData::GetGraphInterface() const
```

AST · строки 131–142

```
133 Если (UUAFRigVMAssetEntry* Entry = GetEntry())
135   Если (IUAFRigVMGraphInterface* GraphInterface = CastChecked<IUAFRigVMGraphInterface>(Entry))
137     Возвращает GraphInterface
141 Возвращает nullptr
```

<a id="sym-341984"></a>

## UAnimNextAssetWorkspaceAssetUserData::IsEditorOnly

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 149 · function

```
bool UAnimNextAssetWorkspaceAssetUserData::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-341985"></a>

## UAnimNextAssetWorkspaceAssetUserData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextAssetWorkspaceAssetUserData.h, строка 154 · prototype

```
void UAnimNextAssetWorkspaceAssetUserData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342371)

<a id="sym-341986"></a>

## UAnimNextControllerBase::AddAssetSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 24 · prototype

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddAssetSharedVariableNode(const UUAFSharedVariables * InAsset,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0343.md#sym-342372)

Комментарий исходника

```
Add a shared variable from the specified asset
```

<a id="sym-341987"></a>

## UAnimNextControllerBase::AddStructSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 28 · prototype

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddStructSharedVariableNode(const UScriptStruct * InStruct,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0343.md#sym-342373)

Комментарий исходника

```
Add a shared variable from the specified struct
```

<a id="sym-341988"></a>

## UAnimNextControllerBase::RefreshSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 32 · prototype

```
void UAnimNextControllerBase::RefreshSharedVariableNode(const FName & InNodeName,const FString & InSourceObjectPath,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo,bool bSetupOrphanPins=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0343.md#sym-342376)

Комментарий исходника

```
Refreshes a UUAFSharedVariableNode instance with provided data (similar to URigVMController::RefreshVariableNode)
```

<a id="sym-341989"></a>

## UAnimNextControllerBase::AddSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 36 · prototype

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddSharedVariableNode(const FString & InSourceObjectPath,const FName & InVariableName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0343.md#sym-342374)

Комментарий исходника

```
Add a shared variable from the specified source object
```

<a id="sym-341990"></a>

## UAnimNextControllerBase::AddUnitNodeOfClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 42 · prototype

```
URigVMUnitNode * UAnimNextControllerBase::AddUnitNodeOfClass(const FString & InScriptStructPath,const FString & InUnitNodeClassPath,const FName & InMethodName,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0343.md#sym-342375)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-341991"></a>

## UAnimNextControllerBase::ReplaceVariableNodeWithSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 44 · prototype

```
UUAFSharedVariableNode * UAnimNextControllerBase::ReplaceVariableNodeWithSharedVariableNode(URigVMVariableNode * InVariableNode,FName InNewVariableName,const UObject * InAssetOrStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0343.md#sym-342377)

<a id="sym-341992"></a>

## UAnimNextControllerBase::ReplaceSharedVariableNodeWithVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextControllerBase.h, строка 45 · prototype

```
URigVMVariableNode * UAnimNextControllerBase::ReplaceSharedVariableNodeWithVariableNode(UUAFSharedVariableNode * InVariableNode,FName InNewVariableName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0343.md#sym-342378)

<a id="sym-341993"></a>

## UAnimNextEdGraph::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraph.h, строка 28 · prototype

```
void UAnimNextEdGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342379)

Комментарий исходника

```
UObject interface
```

<a id="sym-341994"></a>

## UAnimNextEdGraph::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraph.h, строка 31 · prototype

```
FRigVMClient * UAnimNextEdGraph::GetRigVMClient() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342381)

Комментарий исходника

```
URigVMEdGraph interface
```

<a id="sym-341995"></a>

## UAnimNextEdGraph::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraph.h, строка 33 · prototype

```
void UAnimNextEdGraph::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342380)

<a id="sym-341996"></a>

## UAnimNextEdGraphSchema::GetGraphNodeClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraphSchema.h, строка 20 · function

```
TSubclassOf<URigVMEdGraphNode> UAnimNextEdGraphSchema::GetGraphNodeClass(const URigVMEdGraph * InGraph) const
```

Возвращает результат UAnimNextEdGraphNode::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UAnimNextEdGraphNode::StaticClass()
```

<a id="sym-341997"></a>

## UAnimNextEdGraphSchema::ShouldHidePinOnNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraphSchema.h, строка 21 · prototype

```
UE_API bool UAnimNextEdGraphSchema::ShouldHidePinOnNode(const URigVMPin * InModelPin) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342382)

<a id="sym-341998"></a>

## UAnimNextEdGraphSchema::IsStructEditable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraphSchema.h, строка 22 · prototype

```
UE_API bool UAnimNextEdGraphSchema::IsStructEditable(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342385)

<a id="sym-341999"></a>

## UAnimNextEdGraphSchema::GetGraphDisplayInformation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraphSchema.h, строка 25 · prototype

```
UE_API void UAnimNextEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342383)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-342000"></a>

## UAnimNextEdGraphSchema::MakeAssetReferenceFilter

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextEdGraphSchema.h, строка 28 · prototype

```
UE_API TSharedPtr<IAssetReferenceFilter> UAnimNextEdGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0343.md#sym-342384)

