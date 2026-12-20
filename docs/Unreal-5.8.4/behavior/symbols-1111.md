# Записи 1110001–1111000

[По модулям](README.md) · [Предыдущий том](symbols-1110.md) · [Следующий том](symbols-1112.md)

<a id="sym-1110001"></a>

## SHierarchyView::GetSearchText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 89 · prototype

```
FText SHierarchyView::GetSearchText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109954)

Комментарий исходника

```
Gets the search text currently being used to filter the list, also used to highlight text
```

<a id="sym-1110002"></a>

## SHierarchyView::GetWidgetFilterStrings

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 92 · prototype

```
void SHierarchyView::GetWidgetFilterStrings(TSharedPtr<FHierarchyModel> Widget,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109952)

Комментарий исходника

```
Gets an array of strings used for filtering/searching the specified widget.
```

<a id="sym-1110003"></a>

## SHierarchyView::OnObjectsReplaced

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 95 · prototype

```
void SHierarchyView::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109966)

Комментарий исходника

```
Called when a Blueprint is recompiled and live objects are swapped out for replacements
```

<a id="sym-1110004"></a>

## SHierarchyView::UpdateItemsExpansionFromModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 98 · prototype

```
void SHierarchyView::UpdateItemsExpansionFromModel()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109967)

Комментарий исходника

```
Sets the expansion state of hierarchy view items based on their model.
```

<a id="sym-1110005"></a>

## SHierarchyView::SaveItemsExpansion

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 101 · prototype

```
void SHierarchyView::SaveItemsExpansion()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109969)

Комментарий исходника

```
Stores the names of all currently expanded nodes in the hierarchy view.
```

<a id="sym-1110006"></a>

## SHierarchyView::RestoreItemsExpansion

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 104 · prototype

```
void SHierarchyView::RestoreItemsExpansion()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109968)

Комментарий исходника

```
Sets the expansion state of hierarchy view items based on the state saved by SaveItemsExpansion.
```

<a id="sym-1110007"></a>

## SHierarchyView::RecursiveExpand

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 115 · prototype

```
void SHierarchyView::RecursiveExpand(TSharedPtr<FHierarchyModel> & Model,EExpandBehavior ExpandBehavior)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109970)

Комментарий исходника

```
Recursively expands the models based on the expansion set.
```

<a id="sym-1110008"></a>

## SHierarchyView::RestoreSelectedItems

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 118 · prototype

```
void SHierarchyView::RestoreSelectedItems()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109971)

<a id="sym-1110009"></a>

## SHierarchyView::RecursiveSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 121 · prototype

```
void SHierarchyView::RecursiveSelection(TSharedPtr<FHierarchyModel> & Model)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109972)

<a id="sym-1110010"></a>

## SHierarchyView::SetItemExpansionRecursive

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 124 · prototype

```
void SHierarchyView::SetItemExpansionRecursive(TSharedPtr<FHierarchyModel> Model,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109973)

Комментарий исходника

```
Handler for recursively expanding/collapsing items
```

<a id="sym-1110011"></a>

## SHierarchyView::SetItemExpansionRecursive_SelectedItems

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 126 · prototype

```
void SHierarchyView::SetItemExpansionRecursive_SelectedItems(const bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109974)

<a id="sym-1110012"></a>

## FHierarchyWidgetDragDropOpImpl::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 53 · prototype

```
FHierarchyWidgetDragDropOpImpl::DRAG_DROP_OPERATOR_TYPE(FHierarchyWidgetDragDropOpImpl,FHierarchyWidgetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1110013"></a>

## FHierarchyWidgetDragDropOpImpl::~FHierarchyWidgetDragDropOpImpl

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 56 · prototype

```
FHierarchyWidgetDragDropOpImpl::~FHierarchyWidgetDragDropOpImpl()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110018)

<a id="sym-1110014"></a>

## FHierarchyWidgetDragDropOpImpl::OnDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 58 · prototype

```
void FHierarchyWidgetDragDropOpImpl::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110019)

<a id="sym-1110015"></a>

## FHierarchyWidgetDragDropOpImpl::New

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 78 · prototype

```
TSharedRef<FHierarchyWidgetDragDropOpImpl> FHierarchyWidgetDragDropOpImpl::New(UWidgetBlueprint * Blueprint,const TArray<FWidgetReference> & InWidgets)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110017)

Комментарий исходника

```
Constructs a new drag/drop operation
```

<a id="sym-1110016"></a>

## FHierarchyWidgetDragDropOpImpl::FHierarchyWidgetDragDropOpImpl

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 81 · function

```
FHierarchyWidgetDragDropOpImpl::FHierarchyWidgetDragDropOpImpl(FHierarchyWidgetDragDropOp & HierarchyWidgetDragDropOp)
```

AST · строки 81–84

```
82 Инициализирует — : FHierarchyWidgetDragDropOp(HierarchyWidgetDragDropOp)
83 Пустое тело функции.
```

<a id="sym-1110017"></a>

## FHierarchyWidgetDragDropOpImpl::New

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 86 · function

```
TSharedRef<FHierarchyWidgetDragDropOpImpl> FHierarchyWidgetDragDropOpImpl::New(UWidgetBlueprint * Blueprint,const TArray<FWidgetReference> & InWidgets)
```

AST · строки 86–132

```
88 Вызывает check(InWidgets.Num() > 0)
90 Объявляет — TSharedRef<FHierarchyWidgetDragDropOp> HierarchyWidgetDragDropOp = FHierarchyWidgetDragDropOp::New(Blueprint, InWidgets);
91 Объявляет — TSharedRef<FHierarchyWidgetDragDropOpImpl> Operation = MakeShareable(new FHierarchyWidgetDragDropOpImpl(*HierarchyWidgetDragDropOp));
94 Если (InWidgets.Num() == 1)
96   Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = InWidgets[0].GetTemplate()->GetLabelText()
97   Записывает в Operation->Transaction значение new FScopedTransaction(LOCTEXT("Designer_MoveWidget", "Move Widget"))
99 Иначе
101   Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = LOCTEXT("Designer_DragMultipleWidgets", "Multiple Widgets")
102   Записывает в Operation->Transaction значение new FScopedTransaction(LOCTEXT("Designer_MoveWidgets", "Move Widgets"))
106 Перебор — for (const auto& Widget : InWidgets)
108   Объявляет — FItem DraggedWidget;
110   Записывает в DraggedWidget.Widget значение Widget
112   Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(Widget.GetTemplate()->Slot, DraggedWidget.ExportedSlotProperties)
114   Объявляет — UWidget* WidgetTemplate = Widget.GetTemplate();
115   Вызывает WidgetTemplate->Modify()
117   Записывает в DraggedWidget.WidgetParent значение WidgetTemplate->GetParent()
118   Если (DraggedWidget.WidgetParent)
120     Вызывает DraggedWidget.WidgetParent->Modify()
123   Вызывает Operation->DraggedWidgets.Add(DraggedWidget)
126 Вызывает Operation->Construct()
128 Вызывает Blueprint->WidgetTree->SetFlags(RF_Transactional)
129 Вызывает Blueprint->WidgetTree->Modify()
131 Возвращает Operation
```

<a id="sym-1110018"></a>

## FHierarchyWidgetDragDropOpImpl::~FHierarchyWidgetDragDropOpImpl

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 134 · function

```
FHierarchyWidgetDragDropOpImpl::~FHierarchyWidgetDragDropOpImpl()
```

AST · строки 134–137

```
136 Операция — delete Transaction
```

<a id="sym-1110019"></a>

## FHierarchyWidgetDragDropOpImpl::OnDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 139 · function

```
void FHierarchyWidgetDragDropOpImpl::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 139–145

```
141 Если ( !bDropWasHandled )
143   Вызывает Transaction->Cancel()
```

<a id="sym-1110020"></a>

## ProcessHierarchyDragDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 149 · function

```
TOptional<EItemDropZone> ProcessHierarchyDragDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,bool bIsDrop,TSharedPtr<FWidgetBlueprintEditor> BlueprintEditor,FWidgetReference TargetItem,TOptional<int32> Index=TOptional<int32> ())
```

AST · строки 149–370

```
151 Объявляет — UWidget* TargetTemplate = TargetItem.GetTemplate();
153 Если (TSharedPtr<FHierarchyWidgetDragDropOpImpl> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyWidgetDragDropOpImpl>())
155   Если (!HierarchyDragDropOp->HasOriginatedFrom(BlueprintEditor))
157     Возвращает TOptional<EItemDropZone>()
162 Если (TSharedPtr<FSelectedWidgetDragDropOp> SelectedWidgetDragDropOp = DragDropEvent.GetOperationAs<FSelectedWidgetDragDropOp>())
164   Возвращает TOptional<EItemDropZone>()
167 Если ( TargetTemplate && ( DropZone == EItemDropZone::AboveItem || DropZone == EItemDropZone::BelowItem ) )
169   Если ( UPanelWidget* TargetParentTemplate = TargetTemplate->GetParent() )
171     Объявляет — int32 InsertIndex = TargetParentTemplate->GetChildIndex(TargetTemplate);
172     Обновляет InsertIndex операцией += с ( DropZone == EItemDropZone::AboveItem ) ? 0 : 1
173     Записывает в InsertIndex значение FMath::Clamp(InsertIndex, 0, TargetParentTemplate->GetChildrenCount())
175     Объявляет — FWidgetReference TargetParentTemplateRef = BlueprintEditor->GetReferenceFromTemplate(TargetParentTemplate);
176     Объявляет — TOptional<EItemDropZone> ParentZone = ProcessHierarchyDragDrop(DragDropEvent, EItemDropZone::OntoItem, bIsDrop, BlueprintEditor, TargetParentTemplateRef, InsertIndex);
177     Если ( ParentZone.IsSet() )
179       Возвращает DropZone
181     Иначе
183       Записывает в DropZone значение EItemDropZone::OntoItem
187 Иначе
189   Записывает в DropZone значение EItemDropZone::OntoItem
192 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor->GetWidgetBlueprintObj();
193 Вызывает check( Blueprint != nullptr && Blueprint->WidgetTree != nullptr )
195 Объявляет — const auto ShouldPreventDropOnTargetExtensions = [](UWidget* Target, const TSharedPtr<FDecoratedDragDropOp>& DecoratedDragDropOp) -> bool { FText DropOnTargetFailureText = FText::GetEmpty(); const bool bShouldPreventDropOnTargetExtensions = FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(Target, DecoratedDragDropOp, DropOnTargetFailureText); if (bShouldPreventDropOnTargetExtensions && DecoratedDragDropOp.IsValid()) { DecoratedDragDropOp->CurrentIconBrush = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")); DecoratedDragDropOp->CurrentHoverText = DropOnTargetFailureText; } return bShouldPreventDropOnTargetExtensions; };
210 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
211 Если (DragDropOp.IsValid() && !DragDropOp->IsOfType<FHierarchyWidgetDragDropOpImpl>())
213   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = nullptr;
214   Если (DragDropOp->IsOfType<FDecoratedDragDropOp>())
216     Записывает в DecoratedDragDropOp значение StaticCastSharedPtr<FDecoratedDragDropOp>(DragDropOp)
217     Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
220   Если ( ShouldPreventDropOnTargetExtensions(TargetTemplate, DecoratedDragDropOp) )
222     Возвращает TOptional<EItemDropZone>()
225   Если (bIsDrop)
227     Если (UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp))
229       Объявляет — FText OutErrorMessage;
230       Если (FWidgetBlueprintOperationUtils::AddWidget(Blueprint, Widget, TargetTemplate, Index.IsSet() ? Index.GetValue() : -1, OutErrorMessage))
232         Если (DecoratedDragDropOp.IsValid())
234           Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
236         Возвращает EItemDropZone::OntoItem
238       Иначе
240         Если (DecoratedDragDropOp.IsValid())
242           Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
243           Записывает в DecoratedDragDropOp->CurrentHoverText значение OutErrorMessage
245         Вызывает FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(Blueprint, Widget)
249   Иначе
251     Объявляет — FText OutErrorMessage;
252     Если (FWidgetBlueprintOperationUtils::CanAddToParent(Blueprint, TargetTemplate, OutErrorMessage))
254       Если (DecoratedDragDropOp.IsValid())
256         Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
258       Возвращает EItemDropZone::OntoItem
261     Иначе
263       Если (DecoratedDragDropOp.IsValid())
265         Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
266         Записывает в DecoratedDragDropOp->CurrentHoverText значение OutErrorMessage
272 Объявляет — TSharedPtr<FHierarchyWidgetDragDropOpImpl> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyWidgetDragDropOpImpl>();
273 Если ( HierarchyDragDropOp.IsValid() )
275   Вызывает HierarchyDragDropOp->ResetToDefaultToolTip()
279   Если ( TargetItem.IsValid() )
281     Объявляет — const bool bIsDraggedObject = HierarchyDragDropOp->DraggedWidgets.ContainsByPredicate([TargetItem](const FHierarchyWidgetDragDropOpImpl::FItem& DraggedItem) { return DraggedItem.Widget == TargetItem; });
286     Если ( bIsDraggedObject )
288       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
289       Возвращает TOptional<EItemDropZone>()
292     Объявляет — FText OutErrorMessage;
294     Если (!FWidgetBlueprintOperationUtils::CanAddToParent(Blueprint, TargetTemplate, OutErrorMessage))
296       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
297       Записывает в HierarchyDragDropOp->CurrentHoverText значение OutErrorMessage
298       Возвращает TOptional<EItemDropZone>()
302     Объявляет — UPanelWidget* NewParent = Cast<UPanelWidget>(TargetItem.GetTemplate());
303     Если (NewParent && !NewParent->CanHaveMultipleChildren() && HierarchyDragDropOp->DraggedWidgets.Num() > 1)
305       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
306       Записывает в HierarchyDragDropOp->CurrentHoverText значение LOCTEXT("CantHaveMultipleChildren", "Widget can't have multiple children.")
307       Возвращает TOptional<EItemDropZone>()
310     Если (ShouldPreventDropOnTargetExtensions(TargetTemplate, HierarchyDragDropOp))
312       Возвращает TOptional<EItemDropZone>()
315     Объявляет — bool bFoundNewParentInChildSet = false;
316     Перебор — for (const auto& DraggedWidget : HierarchyDragDropOp->DraggedWidgets)
318       Объявляет — UWidget* TemplateWidget = DraggedWidget.Widget.GetTemplate();
320       Если (!FWidgetBlueprintOperationUtils::IsParentChildCycleFree(Blueprint, TemplateWidget, NewParent))
322         Записывает в bFoundNewParentInChildSet значение true
323         Выходит из ближайшего цикла или switch — break;
327     Если (bFoundNewParentInChildSet)
329       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
330       Записывает в HierarchyDragDropOp->CurrentHoverText значение LOCTEXT("CantMakeWidgetChildOfChildren", "Can't make widget a child of its children.")
331       Возвращает TOptional<EItemDropZone>()
334     Если ( bIsDrop )
336       Объявляет — TSet<FWidgetReference> SelectedTemplates;
338       Перебор — for (const auto& DraggedWidget : HierarchyDragDropOp->DraggedWidgets)
340         Объявляет — UWidget* TemplateWidget = DraggedWidget.Widget.GetTemplate();
341         Записывает в OutErrorMessage значение FText::GetEmpty()
343         Если (FWidgetBlueprintOperationUtils::MoveWidget(Blueprint, TemplateWidget, NewParent, Index.IsSet() ? Index.GetValue() : -1, OutErrorMessage))
345           Если (Index.IsSet() && NewParent)
347             Записывает в Index значение NewParent->GetChildIndex(TemplateWidget) + 1
351         Вызывает SelectedTemplates.Add(BlueprintEditor->GetReferenceFromTemplate(TemplateWidget))
354       Вызывает BlueprintEditor->SelectWidgets(SelectedTemplates, false)
357     Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
358     Возвращает EItemDropZone::OntoItem
360   Иначе
362     Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
363     Записывает в HierarchyDragDropOp->CurrentHoverText значение LOCTEXT("CantHaveChildren", "Widget can't have children.")
366   Возвращает TOptional<EItemDropZone>()
369 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1110021"></a>

## ProcessHierarchyDragDrop::__anon60c2965f0102

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 196 · function

```
bool ProcessHierarchyDragDrop::__anon60c2965f0102(UWidget* Target, const TSharedPtr<FDecoratedDragDropOp>& DecoratedDragDropOp)
```

Лямбда AST · строки 196–207

```
195 Захват лямбды — []
197 Объявляет — FText DropOnTargetFailureText = FText::GetEmpty();
198 Объявляет — const bool bShouldPreventDropOnTargetExtensions = FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(Target, DecoratedDragDropOp, DropOnTargetFailureText);
200 Если (bShouldPreventDropOnTargetExtensions && DecoratedDragDropOp.IsValid())
202   Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
203   Записывает в DecoratedDragDropOp->CurrentHoverText значение DropOnTargetFailureText
206 Возвращает bShouldPreventDropOnTargetExtensions
```

<a id="sym-1110022"></a>

## ProcessHierarchyDragDrop::__anon60c2965f0202

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 282 · function

```
ProcessHierarchyDragDrop::__anon60c2965f0202(const FHierarchyWidgetDragDropOpImpl::FItem& DraggedItem)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [TargetItem]
283 Возвращает DraggedItem.Widget == TargetItem
```

<a id="sym-1110023"></a>

## FHierarchyModel::FHierarchyModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 375 · function

```
FHierarchyModel::FHierarchyModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 375–381

```
376 Инициализирует — : bInitialized(false) , bIsSelected(false) , BlueprintEditor(InBlueprintEditor)
379 Пустое тело функции.
```

<a id="sym-1110024"></a>

## FHierarchyModel::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 383 · function

```
TOptional<EItemDropZone> FHierarchyModel::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 383–386

```
385 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1110025"></a>

## FHierarchyModel::HandleDragDetected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 388 · function

```
FReply FHierarchyModel::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 388–423

```
390 Если (!IsRoot() && !IsLockedInDesigner())
392   Объявляет — TArray<FWidgetReference> DraggedItems;
395   Если (bIsSelected)
397     Объявляет — const TSet<FWidgetReference>& SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
398     Если (SelectedWidgets.Num() > 1)
400       Перебор — for (const auto& SelectedWidget : SelectedWidgets)
402         Вызывает DraggedItems.Add(SelectedWidget)
407   Если (DraggedItems.Num() == 0)
409     Объявляет — FWidgetReference ThisItem = AsDraggedWidgetReference();
410     Если (ThisItem.IsValid())
412       Вызывает DraggedItems.Add(ThisItem)
416   Если (DraggedItems.Num() > 0)
418     Возвращает FReply::Handled().BeginDragDrop(FHierarchyWidgetDragDropOpImpl::New(BlueprintEditor.Pin()->GetWidgetBlueprintObj(), DraggedItems))
422 Возвращает FReply::Unhandled()
```

<a id="sym-1110026"></a>

## FHierarchyModel::HandleDragEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 425 · function

```
void FHierarchyModel::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 425–438

```
427 Объявляет — TArray<UWidget*> DragDropPreviewWidgets;
428 Вызывает DetermineDragDropPreviewWidgets(DragDropPreviewWidgets, DragDropEvent)
430 Объявляет — UWidgetBlueprint* BP = Cast<UWidgetBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj());
431 Если (BP)
433   Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
435     Вызывает FHierarchyModel::RemovePreviewWidget(BP, Widget)
```

<a id="sym-1110027"></a>

## FHierarchyModel::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 440 · function

```
void FHierarchyModel::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 440–458

```
442 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
443 Если ( DecoratedDragDropOp.IsValid() )
445   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
447 Объявляет — TArray<UWidget*> DragDropPreviewWidgets;
448 Вызывает DetermineDragDropPreviewWidgets(DragDropPreviewWidgets, DragDropEvent)
450 Объявляет — UWidgetBlueprint* BP = Cast<UWidgetBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj());
451 Если (BP)
453   Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
455     Вызывает FHierarchyModel::RemovePreviewWidget(BP, Widget)
```

<a id="sym-1110028"></a>

## FHierarchyModel::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 460 · function

```
FReply FHierarchyModel::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает FReply::Unhandled()
```

<a id="sym-1110029"></a>

## FHierarchyModel::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 465 · function

```
bool FHierarchyModel::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 465–468

```
467 Возвращает false
```

<a id="sym-1110030"></a>

## FHierarchyModel::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 470 · function

```
void FHierarchyModel::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 470–473

```
471 Пустое тело функции.
```

<a id="sym-1110031"></a>

## FHierarchyModel::HasCircularReferences

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 475 · function

```
bool FHierarchyModel::HasCircularReferences(UWidgetBlueprint * Blueprint,UWidget * Widget,TSharedPtr<FDragDropOperation> & DragDropOp)
```

AST · строки 475–496

```
477 Объявляет — bool bHasCircularReferences = false;
478 Если (Widget)
480   Если (!Blueprint->IsWidgetFreeFromCircularReferences(Cast<UUserWidget>(Widget)))
482     Если (DragDropOp->IsOfType<FDecoratedDragDropOp>())
484       Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = StaticCastSharedPtr<FDecoratedDragDropOp>(DragDropOp);
485       Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
486       Записывает в DecoratedDragDropOp->CurrentHoverText значение LOCTEXT("CircularReference", "This would cause a circular reference.")
489     Записывает в bHasCircularReferences значение true
492   Вызывает RemovePreviewWidget(Blueprint, Widget)
495 Возвращает bHasCircularReferences
```

<a id="sym-1110032"></a>

## FHierarchyModel::DetermineDragDropPreviewWidgets

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 498 · function

```
void FHierarchyModel::DetermineDragDropPreviewWidgets(TArray<UWidget * > & OutWidgets,const FDragDropEvent & DragDropEvent)
```

AST · строки 498–521

```
500 Вызывает OutWidgets.Empty()
501 Объявляет — UWidgetBlueprint* Blueprint = Cast<UWidgetBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj());
503 Если (!Blueprint)
505   Завершает вызов без значения
508 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
509 Объявляет — UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp);
511 Если (Widget)
513   Вызывает OutWidgets.Add(Widget)
517 Перебор — for (UWidget* OutWidget : OutWidgets)
519   Вызывает OutWidget->SetDesignerFlags(BlueprintEditor.Pin()->GetCurrentDesignerFlags())
```

<a id="sym-1110033"></a>

## FHierarchyModel::RemovePreviewWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 523 · function

```
void FHierarchyModel::RemovePreviewWidget(UWidgetBlueprint * Blueprint,UWidget * Widget)
```

Передаёт управление FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree с аргументами Blueprint, Widget. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(Blueprint, Widget)
```

<a id="sym-1110034"></a>

## FHierarchyModel::InitializeChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 528 · function

```
void FHierarchyModel::InitializeChildren()
```

AST · строки 528–535

```
530 Если ( !bInitialized )
532   Записывает в bInitialized значение true
533   Вызывает GetChildren(Models)
```

<a id="sym-1110035"></a>

## FHierarchyModel::GatherChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 537 · function

```
void FHierarchyModel::GatherChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

AST · строки 537–542

```
539 Вызывает InitializeChildren()
541 Вызывает Children.Append(Models)
```

<a id="sym-1110036"></a>

## FHierarchyModel::ContainsSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 544 · function

```
bool FHierarchyModel::ContainsSelection()
```

AST · строки 544–557

```
546 Вызывает InitializeChildren()
548 Перебор — for ( TSharedPtr<FHierarchyModel>& Model : Models )
550   Если ( Model->IsSelected() || Model->ContainsSelection() )
552     Возвращает true
556 Возвращает false
```

<a id="sym-1110037"></a>

## FHierarchyModel::RefreshSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 559 · function

```
void FHierarchyModel::RefreshSelection()
```

AST · строки 559–569

```
561 Вызывает InitializeChildren()
563 Вызывает UpdateSelection()
565 Перебор — for ( TSharedPtr<FHierarchyModel>& Model : Models )
567   Вызывает Model->RefreshSelection()
```

<a id="sym-1110038"></a>

## FHierarchyModel::IsSelected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 571 · function

```
bool FHierarchyModel::IsSelected() const
```

AST · строки 571–574

```
573 Возвращает bIsSelected
```

<a id="sym-1110039"></a>

## FHierarchyRoot::FHierarchyRoot

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 578 · function

```
FHierarchyRoot::FHierarchyRoot(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 578–582

```
579 Инициализирует — : FHierarchyModel(InBlueprintEditor)
581 Записывает в RootText значение FText::Format(LOCTEXT("RootWidgetFormat", "[{0}]"), FText::FromString(BlueprintEditor.Pin()->GetBlueprintObj()->GetName()))
```

<a id="sym-1110040"></a>

## FHierarchyRoot::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 584 · function

```
FName FHierarchyRoot::GetUniqueName() const
```

AST · строки 584–588

```
586 Объявляет — static const FName DesignerRootName(TEXT("WidgetDesignerRoot"));
587 Возвращает DesignerRootName
```

<a id="sym-1110041"></a>

## FHierarchyRoot::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 590 · function

```
FText FHierarchyRoot::GetText() const
```

AST · строки 590–593

```
592 Возвращает RootText
```

<a id="sym-1110042"></a>

## FHierarchyRoot::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 595 · function

```
const FSlateBrush * FHierarchyRoot::GetImage() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 595–598

```
597 Возвращает nullptr
```

<a id="sym-1110043"></a>

## FHierarchyRoot::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 600 · function

```
FSlateFontInfo FHierarchyRoot::GetFont() const
```

Возвращает результат FCoreStyle::GetDefaultFontStyle с аргументами "Bold", 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
```

<a id="sym-1110044"></a>

## FHierarchyRoot::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 605 · function

```
void FHierarchyRoot::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

AST · строки 605–633

```
607 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
608 Объявляет — UWidgetBlueprint* Blueprint = BPEd->GetWidgetBlueprintObj();
612 Если ( Blueprint->WidgetTree->RootWidget )
614   Объявляет — TSharedPtr<FHierarchyWidget> RootChild = MakeShareable(new FHierarchyWidget(BPEd->GetReferenceFromTemplate(Blueprint->WidgetTree->RootWidget), BPEd));
615   Вызывает Children.Add(RootChild)
619 Объявляет — TSet<FName> InheritedNamedSlotsWithContentInSameTree = Blueprint->GetInheritedNamedSlotsWithContentInSameTree();
620 Перебор — for ( const FName& SlotName : Blueprint->GetInheritedAvailableNamedSlots() )
622   Если (InheritedNamedSlotsWithContentInSameTree.Contains(SlotName))
624     Если (!Blueprint->WidgetTree->GetContentForSlot(SlotName))
626       Переходит к следующей итерации — continue;
630   Объявляет — TSharedPtr<FNamedSlotModelSubclass> ChildItem = MakeShareable(new FNamedSlotModelSubclass(Blueprint, SlotName, BPEd));
631   Вызывает Children.Add(ChildItem)
```

<a id="sym-1110045"></a>

## FHierarchyRoot::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 635 · function

```
void FHierarchyRoot::OnSelection()
```

AST · строки 635–648

```
637 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
638 Если ( UWidget* Default = BPEd->GetWidgetBlueprintObj()->GeneratedClass->GetDefaultObject<UWidget>() )
640   Объявляет — TSet<UObject*> SelectedObjects;
643   Объявляет — UUserWidget* PreviewWidget = BPEd->GetPreview();
644   Вызывает SelectedObjects.Add(PreviewWidget)
646   Вызывает BPEd->SelectObjects(SelectedObjects)
```

<a id="sym-1110046"></a>

## FHierarchyRoot::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 650 · function

```
void FHierarchyRoot::UpdateSelection()
```

AST · строки 650–665

```
652 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
653 Если ( UWidget* Default = BPEd->GetWidgetBlueprintObj()->GeneratedClass->GetDefaultObject<UWidget>() )
655   Объявляет — const TSet< TWeakObjectPtr<UObject> >& SelectedObjects = BlueprintEditor.Pin()->GetSelectedObjects();
657   Объявляет — TWeakObjectPtr<UObject> PreviewWidget = BPEd->GetPreview();
659   Записывает в bIsSelected значение SelectedObjects.Contains(PreviewWidget)
661 Иначе
663   Записывает в bIsSelected значение false
```

<a id="sym-1110047"></a>

## FHierarchyRoot::DoesWidgetOverrideFlowDirection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 667 · function

```
bool FHierarchyRoot::DoesWidgetOverrideFlowDirection() const
```

AST · строки 667–676

```
669 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
670 Если (UWidget* Default = BPEd->GetWidgetBlueprintObj()->GeneratedClass->GetDefaultObject<UWidget>())
672   Возвращает Default->GetFlowDirectionPreference() != EFlowDirectionPreference::Inherit
675 Возвращает false
```

<a id="sym-1110048"></a>

## FHierarchyRoot::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 678 · function

```
TOptional<EItemDropZone> FHierarchyRoot::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 678–696

```
680 Объявляет — bool bIsFreeFromCircularReferences = true;
682 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
683 Если (DragDropOp.IsValid())
685   Если (UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj())
687     Если (UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp))
689       Записывает в bIsFreeFromCircularReferences значение !HasCircularReferences(Blueprint, Widget, DragDropOp)
694 Объявляет — const bool bIsDrop = false;
695 Возвращает bIsFreeFromCircularReferences ? ProcessHierarchyDragDrop(DragDropEvent, DropZone, bIsDrop, BlueprintEditor.Pin(), FWidgetReference()) : TOptional<EItemDropZone>()
```

<a id="sym-1110049"></a>

## FHierarchyRoot::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 698 · function

```
FReply FHierarchyRoot::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 698–717

```
700 Объявляет — const bool bIsDrop = true;
701 Объявляет — TOptional<EItemDropZone> Zone = ProcessHierarchyDragDrop(DragDropEvent, DropZone, bIsDrop, BlueprintEditor.Pin(), FWidgetReference());
702 Если (Zone.IsSet())
704   Объявляет — TArray<UWidget*> DragDropPreviewWidgets;
705   Вызывает DetermineDragDropPreviewWidgets(DragDropPreviewWidgets, DragDropEvent)
707   Объявляет — UWidgetBlueprint* BP = Cast<UWidgetBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj());
708   Если (BP)
710     Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
712       Вызывает FHierarchyModel::RemovePreviewWidget(BP, Widget)
716 Возвращает Zone.IsSet() ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1110050"></a>

## FNamedSlotModelBase::FNamedSlotModelBase

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 721 · function

```
FNamedSlotModelBase::FNamedSlotModelBase(FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 721–725

```
722 Инициализирует — : FHierarchyModel(InBlueprintEditor) , SlotName(InSlotName)
724 Пустое тело функции.
```

<a id="sym-1110051"></a>

## FNamedSlotModelBase::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 727 · function

```
const FSlateBrush * FNamedSlotModelBase::GetImage() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 727–730

```
729 Возвращает nullptr
```

<a id="sym-1110052"></a>

## FNamedSlotModelBase::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 732 · function

```
FSlateFontInfo FNamedSlotModelBase::GetFont() const
```

Возвращает результат FCoreStyle::GetDefaultFontStyle с аргументами "Bold", 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
```

<a id="sym-1110053"></a>

## FNamedSlotModelBase::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 737 · function

```
FText FNamedSlotModelBase::GetText() const
```

AST · строки 737–749

```
739 Если (INamedSlotInterface* NamedSlotHost = GetNamedSlotHost())
741   Объявляет — TSet<FWidgetReference> SelectedWidgets;
742   Если ( UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName) )
744     Возвращает FText::Format(LOCTEXT("NamedSlotTextFormat", "{0} ({1})"), FText::FromName(SlotName), FText::FromName(SlotContent->GetFName()))
748 Возвращает FText::FromName(SlotName)
```

<a id="sym-1110054"></a>

## FNamedSlotModelBase::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 752 · function

```
void FNamedSlotModelBase::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

AST · строки 752–764

```
754 Если (INamedSlotInterface* NamedSlotHost = GetNamedSlotHost())
756   Объявляет — TSet<FWidgetReference> SelectedWidgets;
757   Если ( UWidget* TemplateSlotContent = NamedSlotHost->GetContentForSlot(SlotName) )
759     Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
760     Объявляет — TSharedPtr<FHierarchyWidget> RootChild = MakeShareable(new FHierarchyWidget(BPEd->GetReferenceFromTemplate(TemplateSlotContent), BPEd));
761     Вызывает Children.Add(RootChild)
```

<a id="sym-1110055"></a>

## FNamedSlotModelBase::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 766 · function

```
void FNamedSlotModelBase::OnSelection()
```

AST · строки 766–769

```
767 Пустое тело функции.
```

<a id="sym-1110056"></a>

## FNamedSlotModelBase::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 771 · function

```
void FNamedSlotModelBase::UpdateSelection()
```

AST · строки 771–774

```
772 Пустое тело функции.
```

<a id="sym-1110057"></a>

## FNamedSlotModelBase::AsDraggedWidgetReference

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 776 · function

```
FWidgetReference FNamedSlotModelBase::AsDraggedWidgetReference() const
```

AST · строки 776–788

```
778 Если (INamedSlotInterface* NamedSlotHost = GetNamedSlotHost())
781   Если (UWidget* Content = NamedSlotHost->GetContentForSlot(SlotName))
783     Возвращает BlueprintEditor.Pin()->GetReferenceFromTemplate(Content)
787 Возвращает FWidgetReference()
```

<a id="sym-1110058"></a>

## FNamedSlotModelBase::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 790 · function

```
TOptional<EItemDropZone> FNamedSlotModelBase::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 790–868

```
792 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
794 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
795 Если (DragDropOp.IsValid() && !DragDropOp->IsOfType<FHierarchyWidgetDragDropOpImpl>())
797   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = nullptr;
798   Если (DragDropOp->IsOfType<FDecoratedDragDropOp>())
800     Записывает в DecoratedDragDropOp значение StaticCastSharedPtr<FDecoratedDragDropOp>(DragDropOp)
801     Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
804   Если (INamedSlotInterface* NamedSlotHost = GetNamedSlotHost())
807     Если (NamedSlotHost->GetContentForSlot(SlotName) != nullptr)
809       Если (DecoratedDragDropOp.IsValid())
811         Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
812         Записывает в DecoratedDragDropOp->CurrentHoverText значение LOCTEXT("NamedSlotAlreadyFull", "Named Slot already has a child.")
814       Возвращает TOptional<EItemDropZone>()
817     Если (UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp))
819       Объявляет — const bool bIsFreeFromCircularReferences = !HasCircularReferences(Blueprint, Widget, DragDropOp);
820       Если (DecoratedDragDropOp.IsValid())
822         Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
824       Возвращает bIsFreeFromCircularReferences ? EItemDropZone::OntoItem : TOptional<EItemDropZone>()
829 Объявляет — TSharedPtr<FHierarchyWidgetDragDropOpImpl> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyWidgetDragDropOpImpl>();
830 Если (HierarchyDragDropOp.IsValid() && HierarchyDragDropOp->DraggedWidgets.Num() == 1)
832   Вызывает HierarchyDragDropOp->ResetToDefaultToolTip()
834   Если (INamedSlotInterface* NamedSlotHost = GetNamedSlotHost())
837     Если (NamedSlotHost->GetContentForSlot(SlotName) != nullptr)
839       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
840       Записывает в HierarchyDragDropOp->CurrentHoverText значение LOCTEXT("NamedSlotAlreadyFull", "Named Slot already has a child.")
841       Возвращает TOptional<EItemDropZone>()
844     Объявляет — bool bFoundNewParentInChildSet = false;
845     Объявляет — UWidget* TemplateWidget = HierarchyDragDropOp->DraggedWidgets[0].Widget.GetTemplate();
848     Вызывает Blueprint->WidgetTree->ForWidgetAndChildren(TemplateWidget, [&](UWidget* Widget) { if (GetNamedSlotHostWidget() == Widget) { bFoundNewParentInChildSet = true; } })
855     Если (bFoundNewParentInChildSet)
857       Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
858       Записывает в HierarchyDragDropOp->CurrentHoverText значение LOCTEXT("CantMakeWidgetChildOfChildren", "Can't make widget a child of its children.")
859       Возвращает TOptional<EItemDropZone>()
862     Записывает в HierarchyDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
863     Возвращает EItemDropZone::OntoItem
867 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1110059"></a>

## FNamedSlotModelBase::HandleCanAcceptDrop::__anon60c2965f0302

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 848 · function

```
FNamedSlotModelBase::HandleCanAcceptDrop::__anon60c2965f0302(UWidget* Widget)
```

Лямбда AST · строки 848–853

```
848 Захват лямбды — [&]
849 Если (GetNamedSlotHostWidget() == Widget)
851   Записывает в bFoundNewParentInChildSet значение true
```

<a id="sym-1110060"></a>

## FNamedSlotModelBase::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 870 · function

```
FReply FNamedSlotModelBase::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 870–939

```
872 Объявляет — INamedSlotInterface* NamedSlotHost = GetNamedSlotHost();
873 Если (NamedSlotHost == nullptr)
875   Возвращает FReply::Unhandled()
877 Если (NamedSlotHost->GetContentForSlot(SlotName) != nullptr)
879   Возвращает FReply::Unhandled()
882 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
883 Если (DragDropOp.IsValid() && !DragDropOp->IsOfType<FHierarchyWidgetDragDropOpImpl>())
885   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddWidgetFromTemplate", "Add Widget"));
887   Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
888   Вызывает Blueprint->WidgetTree->SetFlags(RF_Transactional)
889   Вызывает Blueprint->WidgetTree->Modify()
891   Если (UWidget* DroppingWidget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp))
893     Вызывает Blueprint->OnVariableAdded(DroppingWidget->GetFName())
894     Вызывает DoDrop(NamedSlotHost, DroppingWidget)
895     Возвращает FReply::Handled()
897   Иначе
899     Возвращает FReply::Unhandled()
903 Объявляет — TSharedPtr<FHierarchyWidgetDragDropOpImpl> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyWidgetDragDropOpImpl>();
904 Если (HierarchyDragDropOp.IsValid() && HierarchyDragDropOp->DraggedWidgets.Num() == 1)
906   Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
907   Вызывает Blueprint->WidgetTree->SetFlags(RF_Transactional)
908   Вызывает Blueprint->WidgetTree->Modify()
910   Объявляет — UWidget* DroppingWidget = HierarchyDragDropOp->DraggedWidgets[0].Widget.GetTemplate();
913   Если (UWidget* SourceNamedSlotHostWidget = FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent(DroppingWidget, Blueprint->WidgetTree))
915     Если (TScriptInterface<INamedSlotInterface> SourceNamedSlotHost = TScriptInterface<INamedSlotInterface>(SourceNamedSlotHostWidget))
917       Вызывает SourceNamedSlotHostWidget->SetFlags(RF_Transactional)
918       Вызывает SourceNamedSlotHostWidget->Modify()
919       Вызывает FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent(DroppingWidget, SourceNamedSlotHost)
922   Иначе
924     Объявляет — FName SourceSlotName = Blueprint->WidgetTree->FindSlotForContent(DroppingWidget);
925     Если (SourceSlotName != NAME_None)
927       Вызывает Blueprint->WidgetTree->SetContentForSlot(SourceSlotName, nullptr)
931   Вызывает DroppingWidget->RemoveFromParent()
933   Вызывает DoDrop(NamedSlotHost, DroppingWidget)
935   Возвращает FReply::Handled()
938 Возвращает FReply::Unhandled()
```

<a id="sym-1110061"></a>

## FNamedSlotModelBase::DoDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 941 · function

```
void FNamedSlotModelBase::DoDrop(INamedSlotInterface * NamedSlotHost,UWidget * DroppingWidget)
```

AST · строки 941–959

```
943 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
945 Если (UObject* NamedSlotHostObject = Cast<UObject>(NamedSlotHost))
947   Вызывает NamedSlotHostObject->SetFlags(RF_Transactional)
948   Вызывает NamedSlotHostObject->Modify()
951 Вызывает NamedSlotHost->SetContentForSlot(SlotName, DroppingWidget)
953 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
955 Объявляет — TSet<FWidgetReference> SelectedTemplates;
956 Вызывает SelectedTemplates.Add(BlueprintEditor.Pin()->GetReferenceFromTemplate(DroppingWidget))
958 Вызывает BlueprintEditor.Pin()->SelectWidgets(SelectedTemplates, false)
```

<a id="sym-1110062"></a>

## FNamedSlotModel::FNamedSlotModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 963 · function

```
FNamedSlotModel::FNamedSlotModel(FWidgetReference InItem,FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 963–998

```
964 Инициализирует — : FNamedSlotModelBase(InSlotName, InBlueprintEditor) , Item(InItem)
967 Ветка препроцессора — #if WITH_EDITOR
970   Если (INamedSlotInterface* TemplateWidget = Cast<INamedSlotInterface>(Item.GetTemplate()))
972     Если (UWidget* SlotContent = TemplateWidget->GetContentForSlot(SlotName))
974       Если (SlotContent->HasAllFlags(RF_Transient) && SlotContent->GetOuter() == GetTransientPackage() && SlotContent->GetFName().ToString().StartsWith("TRASH_") && BlueprintEditor.IsValid())
976         Если (UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj())
978           Объявляет — FString NewName = SlotContent->GetFName().ToString();
979           Вызывает NewName.RemoveFromStart("TRASH_")
980           Вызывает SlotContent->ClearFlags(RF_Transient)
981           Вызывает SlotContent->Rename(*NewName, Blueprint->WidgetTree)
982           Вызывает TemplateWidget->SetContentForSlot(SlotName, SlotContent)
989   Если (UUserWidget* TemplateWidget = Cast<UUserWidget>(Item.GetTemplate()))
991     Вызывает TemplateWidget->AssignGUIDToBindings()
992     Если (!TemplateWidget->GetContentForSlot(SlotName))
994       Вызывает TemplateWidget->UpdateBindingForSlot(SlotName)
```

<a id="sym-1110063"></a>

## FNamedSlotModel::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1000 · function

```
FName FNamedSlotModel::GetUniqueName() const
```

AST · строки 1000–1013

```
1002 Если ( const UWidget* WidgetTemplate = Item.GetTemplate() )
1004   Объявляет — TStringBuilder<256> StringBuilder;
1005   Вызывает StringBuilder.Append(WidgetTemplate->GetName())
1006   Вызывает StringBuilder.Append(TEXT("."))
1007   Вызывает SlotName.AppendString(StringBuilder)
1009   Возвращает FName(StringBuilder)
1012 Возвращает FName()
```

<a id="sym-1110064"></a>

## FNamedSlotModel::GetNamedSlotHost

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1015 · function

```
INamedSlotInterface * FNamedSlotModel::GetNamedSlotHost() const
```

AST · строки 1015–1018

```
1017 Возвращает Cast<INamedSlotInterface>(Item.GetTemplate())
```

<a id="sym-1110065"></a>

## FNamedSlotModel::GetNamedSlotHostWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1020 · function

```
UWidget * FNamedSlotModel::GetNamedSlotHostWidget() const
```

AST · строки 1020–1023

```
1022 Возвращает Cast<UWidget>(Item.GetTemplate())
```

<a id="sym-1110066"></a>

## FNamedSlotModel::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1025 · function

```
void FNamedSlotModel::OnSelection()
```

AST · строки 1025–1034

```
1027 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
1028 Вызывает check(Editor.IsValid())
1030 Объявляет — FNamedSlotSelection Selection;
1031 Записывает в Selection.NamedSlotHostWidget значение Item
1032 Записывает в Selection.SlotName значение SlotName
1033 Вызывает Editor->SetSelectedNamedSlot(Selection)
```

<a id="sym-1110067"></a>

## FNamedSlotModelSubclass::FNamedSlotModelSubclass

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1038 · function

```
FNamedSlotModelSubclass::FNamedSlotModelSubclass(UWidgetBlueprint * InBlueprint,FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 1038–1042

```
1039 Инициализирует — : FNamedSlotModelBase(InSlotName, InBlueprintEditor) , Blueprint(InBlueprint)
1041 Пустое тело функции.
```

<a id="sym-1110068"></a>

## FNamedSlotModelSubclass::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1044 · function

```
FName FNamedSlotModelSubclass::GetUniqueName() const
```

AST · строки 1044–1048

```
1046 Объявляет — const FString UniqueSlot = TEXT("This.") + SlotName.ToString();
1047 Возвращает FName(*UniqueSlot)
```

<a id="sym-1110069"></a>

## FNamedSlotModelSubclass::GetNamedSlotHost

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1050 · function

```
INamedSlotInterface * FNamedSlotModelSubclass::GetNamedSlotHost() const
```

AST · строки 1050–1053

```
1052 Возвращает Blueprint->WidgetTree
```

<a id="sym-1110070"></a>

## FNamedSlotModelSubclass::GetNamedSlotHostWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1055 · function

```
UWidget * FNamedSlotModelSubclass::GetNamedSlotHostWidget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1055–1059

```
1058 Возвращает nullptr
```

<a id="sym-1110071"></a>

## FNamedSlotModelSubclass::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1061 · function

```
void FNamedSlotModelSubclass::OnSelection()
```

AST · строки 1061–1068

```
1063 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
1065 Объявляет — FNamedSlotSelection Selection;
1066 Записывает в Selection.SlotName значение SlotName
1067 Вызывает Editor->SetSelectedNamedSlot(Selection)
```

<a id="sym-1110072"></a>

## FHierarchyWidget::FHierarchyWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1072 · function

```
FHierarchyWidget::FHierarchyWidget(FWidgetReference InItem,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 1072–1078

```
1073 Инициализирует — : FHierarchyModel(InBlueprintEditor) , Item(InItem) , bEditing(false) , bNameTextValid(false)
1077 Пустое тело функции.
```

<a id="sym-1110073"></a>

## FHierarchyWidget::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1080 · function

```
FName FHierarchyWidget::GetUniqueName() const
```

AST · строки 1080–1089

```
1082 Объявляет — UWidget* WidgetTemplate = Item.GetTemplate();
1083 Если ( WidgetTemplate )
1085   Возвращает WidgetTemplate->GetFName()
1088 Возвращает NAME_None
```

<a id="sym-1110074"></a>

## FHierarchyWidget::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1091 · function

```
FText FHierarchyWidget::GetText() const
```

AST · строки 1091–1100

```
1093 Объявляет — UWidget* WidgetTemplate = Item.GetTemplate();
1094 Если ( WidgetTemplate )
1096   Возвращает bEditing ? WidgetTemplate->GetLabelText() : WidgetTemplate->GetLabelTextWithMetadata()
1099 Возвращает FText::GetEmpty()
```

<a id="sym-1110075"></a>

## FHierarchyWidget::GetImageToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1102 · function

```
FText FHierarchyWidget::GetImageToolTipText() const
```

AST · строки 1102–1121

```
1104 Объявляет — UWidget* WidgetTemplate = Item.GetTemplate();
1105 Если ( WidgetTemplate )
1107   Объявляет — UClass* WidgetClass = WidgetTemplate->GetClass();
1108   Если ( WidgetClass->IsChildOf( UUserWidget::StaticClass() ) && WidgetClass->ClassGeneratedBy )
1110     Объявляет — auto& Description = Cast<UWidgetBlueprint>( WidgetClass->ClassGeneratedBy )->BlueprintDescription;
1111     Если ( Description.Len() > 0 )
1113       Возвращает FText::FromString( Description )
1117   Возвращает WidgetClass->GetToolTipText()
1120 Возвращает FText::GetEmpty()
```

<a id="sym-1110076"></a>

## FHierarchyWidget::GetLabelToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1123 · function

```
FText FHierarchyWidget::GetLabelToolTipText() const
```

AST · строки 1123–1157

```
1125 Объявляет — FText ToolTipText = FText::GetEmpty();
1127 Объявляет — auto AppendNewLineOrSetValue = [&ToolTipText](const FText& NewText) { static const FTextFormat ToolTipNewLineFormat = LOCTEXT("ToolTipNewLineFormat", "{0}\n\n{1}"); ToolTipText = ToolTipText.IsEmpty() ? NewText : FText::Format(ToolTipNewLineFormat, ToolTipText, NewText); };
1133 Если (UWidget* WidgetTemplate = Item.GetTemplate())
1136   Если (!WidgetTemplate->IsGeneratedName())
1138     Вызывает AppendNewLineOrSetValue(FText::FromString(TEXT( "[" ) + WidgetTemplate->GetClass()->GetDisplayNameText().ToString() + TEXT( "]" ) ))
1141   Если (UE::UMG::Editor::bDisplayWidgetVariableGuids)
1143     Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
1144     Если (WidgetBlueprintEditor.IsValid())
1146       Если (const UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj())
1148         Объявляет — static const FTextFormat VariableGUIDFormat = LOCTEXT("WidgetVariableGUIDFormat", "GUID: {0}");
1149         Объявляет — const FGuid VariableGuid = WidgetBlueprint->WidgetVariableNameToGuidMap.FindRef(WidgetTemplate->GetFName());
1150         Вызывает AppendNewLineOrSetValue(FText::Format(VariableGUIDFormat, FText::FromString(VariableGuid.ToString(EGuidFormats::DigitsWithHyphens))))
1156 Возвращает ToolTipText
```

<a id="sym-1110077"></a>

## FHierarchyWidget::GetLabelToolTipText::__anon60c2965f0402

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1128 · function

```
FHierarchyWidget::GetLabelToolTipText::__anon60c2965f0402(const FText& NewText)
```

Лямбда AST · строки 1128–1131

```
1127 Захват лямбды — [&ToolTipText]
1129 Объявляет — static const FTextFormat ToolTipNewLineFormat = LOCTEXT("ToolTipNewLineFormat", "{0}\n\n{1}");
1130 Записывает в ToolTipText значение ToolTipText.IsEmpty() ? NewText : FText::Format(ToolTipNewLineFormat, ToolTipText, NewText)
```

<a id="sym-1110078"></a>

## FHierarchyWidget::GetFilterStrings

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1159 · function

```
void FHierarchyWidget::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 1159–1169

```
1161 Вызывает FHierarchyModel::GetFilterStrings(OutStrings)
1163 Объявляет — UWidget* WidgetTemplate = Item.GetTemplate();
1164 Если (WidgetTemplate && !WidgetTemplate->IsGeneratedName())
1166   Вызывает OutStrings.Add(WidgetTemplate->GetClass()->GetName())
1167   Вызывает OutStrings.Add(WidgetTemplate->GetClass()->GetDisplayNameText().ToString())
```

<a id="sym-1110079"></a>

## FHierarchyWidget::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1171 · function

```
const FSlateBrush * FHierarchyWidget::GetImage() const
```

AST · строки 1171–1178

```
1173 Если (Item.GetTemplate())
1175   Возвращает FSlateIconFinder::FindIconBrushForClass(Item.GetTemplate()->GetClass())
1177 Возвращает nullptr
```

<a id="sym-1110080"></a>

## FHierarchyWidget::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1180 · function

```
FSlateFontInfo FHierarchyWidget::GetFont() const
```

AST · строки 1180–1194

```
1182 Объявляет — UWidget* WidgetTemplate = Item.GetTemplate();
1183 Если ( WidgetTemplate )
1185   Если ( !WidgetTemplate->IsGeneratedName() && WidgetTemplate->bIsVariable )
1188     Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
1192 Объявляет — static FName NormalFont("NormalFont");
1193 Возвращает FCoreStyle::Get().GetFontStyle(NormalFont)
```

<a id="sym-1110081"></a>

## FHierarchyWidget::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1196 · function

```
TOptional<EItemDropZone> FHierarchyWidget::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 1196–1214

```
1198 Объявляет — bool bIsFreeFromCircularReferences = true;
1200 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
1201 Если (DragDropOp.IsValid())
1203   Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
1204   Если (Blueprint)
1206     Если (UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, Blueprint->WidgetTree, DragDropOp))
1208       Записывает в bIsFreeFromCircularReferences значение !HasCircularReferences(Blueprint, Widget, DragDropOp)
1212 Объявляет — bool bIsDrop = false;
1213 Возвращает bIsFreeFromCircularReferences ? ProcessHierarchyDragDrop(DragDropEvent, DropZone, bIsDrop, BlueprintEditor.Pin(), Item) : TOptional<EItemDropZone>()
```

<a id="sym-1110082"></a>

## FHierarchyWidget::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1216 · function

```
void FHierarchyWidget::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1216–1224

```
1218 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
1219 Если ( DecoratedDragDropOp.IsValid() )
1221   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
1223 Вызывает FHierarchyModel::HandleDragLeave(DragDropEvent)
```

<a id="sym-1110083"></a>

## FHierarchyWidget::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1226 · function

```
FReply FHierarchyWidget::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 1226–1245

```
1228 Объявляет — bool bIsDrop = true;
1229 Объявляет — TOptional<EItemDropZone> Zone = ProcessHierarchyDragDrop(DragDropEvent, DropZone, bIsDrop, BlueprintEditor.Pin(), Item);
1230 Если (Zone.IsSet())
1232   Объявляет — TArray<UWidget*> DragDropPreviewWidgets;
1233   Вызывает DetermineDragDropPreviewWidgets(DragDropPreviewWidgets, DragDropEvent)
1235   Объявляет — UWidgetBlueprint* BP = Cast<UWidgetBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj());
1236   Если (BP)
1238     Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
1240       Вызывает FHierarchyModel::RemovePreviewWidget(BP, Widget)
1244 Возвращает Zone.IsSet() ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1110084"></a>

## FHierarchyWidget::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1247 · function

```
bool FHierarchyWidget::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 1247–1251

```
1249 Записывает в bNameTextValid значение FWidgetBlueprintEditorUtils::VerifyWidgetRename(BlueprintEditor.Pin().ToSharedRef(), Item, InText, OutErrorMessage)
1250 Возвращает bNameTextValid
```

<a id="sym-1110085"></a>

## FHierarchyWidget::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1253 · function

```
void FHierarchyWidget::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 1253–1260

```
1255 Если (CommitInfo == ETextCommit::OnEnter || bNameTextValid)
1257   Вызывает FWidgetBlueprintEditorUtils::RenameWidget(BlueprintEditor.Pin().ToSharedRef(), Item.GetTemplate()->GetFName(), InText.ToString())
1259 Записывает в bNameTextValid значение false
```

<a id="sym-1110086"></a>

## FHierarchyWidget::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1262 · function

```
void FHierarchyWidget::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

AST · строки 1262–1292

```
1264 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
1267 Если ( INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Item.GetTemplate()) )
1269   Объявляет — TArray<FName> SlotNames;
1270   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
1272   Перебор — for ( FName& SlotName : SlotNames )
1274     Объявляет — TSharedPtr<FNamedSlotModel> ChildItem = MakeShareable(new FNamedSlotModel(Item, SlotName, BPEd));
1275     Вызывает Children.Add(ChildItem)
1280 Если ( UPanelWidget* PanelWidget = Cast<UPanelWidget>(Item.GetTemplate()) )
1282   Цикл — for ( int32 i = 0; i < PanelWidget->GetChildrenCount(); i++ )
1284     Объявляет — UWidget* Child = PanelWidget->GetChildAt(i);
1285     Если ( Child )
1287       Объявляет — TSharedPtr<FHierarchyWidget> ChildItem = MakeShareable(new FHierarchyWidget(BPEd->GetReferenceFromTemplate(Child), BPEd));
1288       Вызывает Children.Add(ChildItem)
```

<a id="sym-1110087"></a>

## FHierarchyWidget::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1294 · function

```
void FHierarchyWidget::OnSelection()
```

AST · строки 1294–1300

```
1296 Объявляет — TSet<FWidgetReference> SelectedWidgets;
1297 Вызывает SelectedWidgets.Add(Item)
1299 Вызывает BlueprintEditor.Pin()->SelectWidgets(SelectedWidgets, true)
```

<a id="sym-1110088"></a>

## FHierarchyWidget::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1302 · function

```
void FHierarchyWidget::OnMouseEnter()
```

AST · строки 1302–1305

```
1304 Вызывает BlueprintEditor.Pin()->SetHoveredWidget(Item)
```

<a id="sym-1110089"></a>

## FHierarchyWidget::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1307 · function

```
void FHierarchyWidget::OnMouseLeave()
```

AST · строки 1307–1310

```
1309 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1110090"></a>

## FHierarchyWidget::IsHovered

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1312 · function

```
bool FHierarchyWidget::IsHovered() const
```

AST · строки 1312–1315

```
1314 Возвращает BlueprintEditor.Pin()->GetHoveredWidget() == Item
```

<a id="sym-1110091"></a>

## FHierarchyWidget::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1317 · function

```
void FHierarchyWidget::UpdateSelection()
```

AST · строки 1317–1321

```
1319 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
1320 Записывает в bIsSelected значение SelectedWidgets.Contains(Item)
```

<a id="sym-1110092"></a>

## FHierarchyWidget::CanRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1323 · function

```
bool FHierarchyWidget::CanRename() const
```

AST · строки 1323–1326

```
1325 Возвращает !IsLockedInDesigner()
```

<a id="sym-1110093"></a>

## FHierarchyWidget::RequestBeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1328 · function

```
void FHierarchyWidget::RequestBeginRename()
```

Передаёт управление RenameEvent.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1328–1331

```
1330 Вызывает RenameEvent.ExecuteIfBound()
```

<a id="sym-1110094"></a>

## FHierarchyWidget::OnBeginEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1333 · function

```
void FHierarchyWidget::OnBeginEditing()
```

Выполняет присваивание bEditing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1333–1336

```
1335 Записывает в bEditing значение true
```

<a id="sym-1110095"></a>

## FHierarchyWidget::OnEndEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1338 · function

```
void FHierarchyWidget::OnEndEditing()
```

Выполняет присваивание bEditing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1338–1341

```
1340 Записывает в bEditing значение false
```

<a id="sym-1110096"></a>

## SHierarchyViewItem::Construct

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1345 · function

```
void SHierarchyViewItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FHierarchyModel> InModel)
```

AST · строки 1345–1472

```
1347 Записывает в bHovered значение false
1348 Записывает в Model значение InModel
1349 Вызывает Model->RenameEvent.BindSP(this, &SHierarchyViewItem::OnRequestBeginRename)
1351 Вызывает SetHover(TAttribute<bool>::CreateSP(this, &SHierarchyViewItem::ShouldAppearHovered))
1353 Вызывает STableRow< TSharedPtr<FHierarchyModel> >::Construct( STableRow< TSharedPtr<FHierarchyModel> >::FArguments() .OnCanAcceptDrop(this, &SHierarchyViewItem::HandleCanAcceptDrop) .OnAcceptDrop(this, &SHierarchyViewItem::HandleAcceptDrop) .OnDragDetected(this, &SHierarchyViewItem::HandleDragDetected) .OnDragEnter(this, &SHierarchyViewItem::HandleDragEnter) .OnDragLeave(this, &SHierarchyViewItem::HandleDragLeave) .Padding(0.0f) .Content() [ SNew(SHorizontalBox) // Widget icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Model->GetImage()) .ToolTipText(Model->GetImageToolTipText()) ] // Name of the widget + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SAssignNew(EditBox, SInlineEditableTextBlock) .Font(this, &SHierarchyViewItem::GetItemFont) .Text(this, &SHierarchyViewItem::GetItemText) .ToolTipText(Model->GetLabelToolTipText()) .HighlightText(InArgs._HighlightText) .IsReadOnly(this, &SHierarchyViewItem::IsReadOnly) .OnEnterEditingMode(this, &SHierarchyViewItem::OnBeginNameTextEdit) .OnExitEditingMode(this, &SHierarchyViewItem::OnEndNameTextEdit) .OnVerifyTextChanged(this, &SHierarchyViewItem::OnVerifyNameTextChanged) .OnTextCommitted(this, &SHierarchyViewItem::OnNameTextCommited) .IsSelected(this, &SHierarchyViewItem::IsSelectedExclusively) ] // Flow Direction Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) // TODO Tooltip should tell you what the widget is setup to do .ToolTipText(LOCTEXT("NavigationHierarchyToolTip", "This widget overrides the navigation preference.")) .Visibility_Lambda([InModel] { return InModel->DoesWidgetOverrideNavigation() ? EVisibility::Visible : EVisibility::Collapsed; }) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Arrows) ] // Localization Flow Direction Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) // TODO Tooltip should tell you what the widget is setup to do .ToolTipText(LOCTEXT("FlowDirectionHierarchyToolTip", "This widget overrides the culture/localization flow direction preference.")) .Visibility_Lambda([InModel] { return InModel->DoesWidgetOverrideFlowDirection() ? EVisibility::Visible : EVisibility::Collapsed; }) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Exchange) ] // Locked Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(3, 1)) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .OnClicked(this, &SHierarchyViewItem::OnToggleLockedInDesigner) .Visibility(Model->CanControlLockedInDesigner() ? EVisibility::Visible : EVisibility::Hidden) .ToolTipText(LOCTEXT("WidgetLockedButtonToolTip", "Locks or Unlocks this widget and all children.  Locking a widget prevents it from being selected in the designer view by clicking on them.\n\nHolding [Shift] will only affect this widget and no children.")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ToggleLockedInDesigner"))) [ SNew(SBox) .MinDesiredWidth(12.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(this, &SHierarchyViewItem::GetLockBrushForWidget) ] ] ] // Visibility icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(3, 1)) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .OnClicked(this, &SHierarchyViewItem::OnToggleVisibility) .Visibility(Model->CanControlVisibility() ? EVisibility::Visible : EVisibility::Hidden) .ToolTipText(LOCTEXT("WidgetVisibilityButtonToolTip", "Toggle Widget's Editor Visibility")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(this, &SHierarchyViewItem::GetVisibilityBrushForWidget) ] ] ], InOwnerTableView)
```

<a id="sym-1110097"></a>

## SHierarchyViewItem::Construct::__anon60c2965f0502

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1403 · function

```
SHierarchyViewItem::Construct::__anon60c2965f0502
```

Лямбда AST · строки 1403–1403

```
1403 Захват лямбды — [InModel]
1403 Возвращает InModel->DoesWidgetOverrideNavigation() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1110098"></a>

## SHierarchyViewItem::Construct::__anon60c2965f0602

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1417 · function

```
SHierarchyViewItem::Construct::__anon60c2965f0602
```

Лямбда AST · строки 1417–1417

```
1417 Захват лямбды — [InModel]
1417 Возвращает InModel->DoesWidgetOverrideFlowDirection() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1110099"></a>

## SHierarchyViewItem::~SHierarchyViewItem

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1474 · function

```
SHierarchyViewItem::~SHierarchyViewItem()
```

Передаёт управление Model->RenameEvent.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1477

```
1476 Вызывает Model->RenameEvent.Unbind()
```

<a id="sym-1110100"></a>

## SHierarchyViewItem::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1479 · function

```
void SHierarchyViewItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1479–1485

```
1481 Записывает в bHovered значение true
1482 Вызывает STableRow< TSharedPtr<FHierarchyModel> >::OnMouseEnter(MyGeometry, MouseEvent)
1484 Вызывает Model->OnMouseEnter()
```

<a id="sym-1110101"></a>

## SHierarchyViewItem::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1487 · function

```
void SHierarchyViewItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1487–1493

```
1489 Записывает в bHovered значение false
1490 Вызывает STableRow< TSharedPtr<FHierarchyModel> >::OnMouseLeave(MouseEvent)
1492 Вызывает Model->OnMouseLeave()
```

<a id="sym-1110102"></a>

## SHierarchyViewItem::OnBeginNameTextEdit

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1495 · function

```
void SHierarchyViewItem::OnBeginNameTextEdit()
```

AST · строки 1495–1500

```
1497 Вызывает Model->OnBeginEditing()
1499 Записывает в InitialText значение Model->GetText()
```

<a id="sym-1110103"></a>

## SHierarchyViewItem::OnEndNameTextEdit

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1502 · function

```
void SHierarchyViewItem::OnEndNameTextEdit()
```

Передаёт управление Model->OnEndEditing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1502–1505

```
1504 Вызывает Model->OnEndEditing()
```

<a id="sym-1110104"></a>

## SHierarchyViewItem::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1507 · function

```
bool SHierarchyViewItem::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

Возвращает результат Model->OnVerifyNameTextChanged с аргументами InText, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1507–1510

```
1509 Возвращает Model->OnVerifyNameTextChanged(InText, OutErrorMessage)
```

<a id="sym-1110105"></a>

## SHierarchyViewItem::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1512 · function

```
void SHierarchyViewItem::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 1512–1523

```
1517 Если (InitialText.EqualToCaseIgnored(InText))
1519   Завершает вызов без значения
1522 Вызывает Model->OnNameTextCommited(InText, CommitInfo)
```

<a id="sym-1110106"></a>

## SHierarchyViewItem::IsReadOnly

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1525 · function

```
bool SHierarchyViewItem::IsReadOnly() const
```

AST · строки 1525–1528

```
1527 Возвращает !Model->CanRename()
```

<a id="sym-1110107"></a>

## SHierarchyViewItem::OnRequestBeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1530 · function

```
void SHierarchyViewItem::OnRequestBeginRename()
```

AST · строки 1530–1537

```
1532 Объявляет — TSharedPtr<SInlineEditableTextBlock> SafeEditBox = EditBox.Pin();
1533 Если ( SafeEditBox.IsValid() )
1535   Вызывает SafeEditBox->EnterEditingMode()
```

<a id="sym-1110108"></a>

## SHierarchyViewItem::GetItemFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1539 · function

```
FSlateFontInfo SHierarchyViewItem::GetItemFont() const
```

Возвращает результат Model->GetFont без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1542

```
1541 Возвращает Model->GetFont()
```

<a id="sym-1110109"></a>

## SHierarchyViewItem::GetItemText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1544 · function

```
FText SHierarchyViewItem::GetItemText() const
```

Возвращает результат Model->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1547

```
1546 Возвращает Model->GetText()
```

<a id="sym-1110110"></a>

## SHierarchyViewItem::ShouldAppearHovered

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1549 · function

```
bool SHierarchyViewItem::ShouldAppearHovered() const
```

AST · строки 1549–1552

```
1551 Возвращает bHovered || Model->IsHovered()
```

<a id="sym-1110111"></a>

## SHierarchyViewItem::HandleDragEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1554 · function

```
void SHierarchyViewItem::HandleDragEnter(FDragDropEvent const & DragDropEvent)
```

AST · строки 1554–1573

```
1556 Вызывает Model->HandleDragEnter(DragDropEvent)
1557 Если (DragHoverExpandTimer.IsValid())
1559   Вызывает UnRegisterActiveTimer(DragHoverExpandTimer.ToSharedRef())
1560   Вызывает DragHoverExpandTimer.Reset()
1562 Если (!IsItemExpanded())
1564   Записывает в DragHoverExpandTimer значение RegisterActiveTimer( 0.3f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { if (!IsItemExpanded()) { ToggleExpansion(); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1110112"></a>

## SHierarchyViewItem::HandleDragEnter::__anon60c2965f0702

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1565 · function

```
SHierarchyViewItem::HandleDragEnter::__anon60c2965f0702(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 1565–1571

```
1564 Захват лямбды — [this]
1566 Если (!IsItemExpanded())
1568   Вызывает ToggleExpansion()
1570 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1110113"></a>

## SHierarchyViewItem::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1575 · function

```
void SHierarchyViewItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1575–1583

```
1577 Вызывает Model->HandleDragLeave(DragDropEvent)
1578 Если (DragHoverExpandTimer.IsValid())
1580   Вызывает UnRegisterActiveTimer(DragHoverExpandTimer.ToSharedRef())
1581   Вызывает DragHoverExpandTimer.Reset()
```

<a id="sym-1110114"></a>

## SHierarchyViewItem::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1585 · function

```
TOptional<EItemDropZone> SHierarchyViewItem::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FHierarchyModel> TargetItem)
```

Возвращает результат Model->HandleCanAcceptDrop с аргументами DragDropEvent, DropZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1588

```
1587 Возвращает Model->HandleCanAcceptDrop(DragDropEvent, DropZone)
```

<a id="sym-1110115"></a>

## SHierarchyViewItem::HandleDragDetected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1590 · function

```
FReply SHierarchyViewItem::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат Model->HandleDragDetected с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1590–1593

```
1592 Возвращает Model->HandleDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-1110116"></a>

## SHierarchyViewItem::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1595 · function

```
FReply SHierarchyViewItem::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FHierarchyModel> TargetItem)
```

Возвращает результат Model->HandleAcceptDrop с аргументами DragDropEvent, DropZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1595–1598

```
1597 Возвращает Model->HandleAcceptDrop(DragDropEvent, DropZone)
```

<a id="sym-1110117"></a>

## SHierarchyViewItem::OnToggleVisibility

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1600 · function

```
FReply SHierarchyViewItem::OnToggleVisibility()
```

AST · строки 1600–1605

```
1602 Вызывает Model->SetIsVisible(!Model->IsVisible())
1604 Возвращает FReply::Handled()
```

<a id="sym-1110118"></a>

## SHierarchyViewItem::GetVisibilityBrushForWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1607 · function

```
FText SHierarchyViewItem::GetVisibilityBrushForWidget() const
```

AST · строки 1607–1610

```
1609 Возвращает Model->IsVisible() ? FEditorFontGlyphs::Eye : FEditorFontGlyphs::Eye_Slash
```

<a id="sym-1110119"></a>

## SHierarchyViewItem::ToggleLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1612 · function

```
void SHierarchyViewItem::ToggleLockedInDesigner(const bool bRecursive)
```

AST · строки 1612–1618

```
1614 Если (Model.IsValid())
1616   Вызывает Model->SetIsLockedInDesigner(!Model->IsLockedInDesigner(), bRecursive)
```

<a id="sym-1110120"></a>

## SHierarchyViewItem::OnToggleLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1620 · function

```
FReply SHierarchyViewItem::OnToggleLockedInDesigner()
```

AST · строки 1620–1629

```
1622 Если ( Model.IsValid() )
1624   Объявляет — const bool bRecursive = FSlateApplication::Get().GetModifierKeys().IsShiftDown() ? false : true;
1625   Вызывает ToggleLockedInDesigner(bRecursive)
1628 Возвращает FReply::Handled()
```

<a id="sym-1110121"></a>

## SHierarchyViewItem::GetLockBrushForWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.cpp, строка 1631 · function

```
FText SHierarchyViewItem::GetLockBrushForWidget() const
```

AST · строки 1631–1634

```
1633 Возвращает Model.IsValid() && Model->IsLockedInDesigner() ? FEditorFontGlyphs::Lock : FEditorFontGlyphs::Unlock
```

<a id="sym-1110122"></a>

## FHierarchyModel::FHierarchyModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 19 · prototype

```
FHierarchyModel::FHierarchyModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110023)

<a id="sym-1110123"></a>

## FHierarchyModel::~FHierarchyModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 20 · prototype

```
FHierarchyModel::~FHierarchyModel()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110124"></a>

## FHierarchyModel::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 23 · prototype

```
FName FHierarchyModel::GetUniqueName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110125"></a>

## FHierarchyModel::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 26 · prototype

```
FText FHierarchyModel::GetText() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110126"></a>

## FHierarchyModel::GetImageToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 29 · function

```
FText FHierarchyModel::GetImageToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FText::GetEmpty()
```

<a id="sym-1110127"></a>

## FHierarchyModel::GetLabelToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 32 · function

```
FText FHierarchyModel::GetLabelToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FText::GetEmpty()
```

<a id="sym-1110128"></a>

## FHierarchyModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 35 · function

```
void FHierarchyModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 35–35

```
35 Вызывает OutStrings.Add(GetText().ToString())
```

<a id="sym-1110129"></a>

## FHierarchyModel::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 37 · prototype

```
const FSlateBrush * FHierarchyModel::GetImage() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110130"></a>

## FHierarchyModel::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 39 · prototype

```
FSlateFontInfo FHierarchyModel::GetFont() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110131"></a>

## FHierarchyModel::HandleDragDetected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 41 · prototype

```
FReply FHierarchyModel::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110025)

<a id="sym-1110132"></a>

## FHierarchyModel::HandleDragEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 42 · prototype

```
void FHierarchyModel::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110026)

<a id="sym-1110133"></a>

## FHierarchyModel::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 43 · prototype

```
void FHierarchyModel::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110027)

<a id="sym-1110134"></a>

## FHierarchyModel::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 45 · prototype

```
TOptional<EItemDropZone> FHierarchyModel::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110024)

<a id="sym-1110135"></a>

## FHierarchyModel::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 46 · prototype

```
FReply FHierarchyModel::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110028)

<a id="sym-1110136"></a>

## FHierarchyModel::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 48 · prototype

```
bool FHierarchyModel::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110029)

<a id="sym-1110137"></a>

## FHierarchyModel::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 50 · prototype

```
void FHierarchyModel::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110030)

<a id="sym-1110138"></a>

## FHierarchyModel::GatherChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 52 · prototype

```
void FHierarchyModel::GatherChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110035)

<a id="sym-1110139"></a>

## FHierarchyModel::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 54 · prototype

```
void FHierarchyModel::OnSelection()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110140"></a>

## FHierarchyModel::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 56 · function

```
void FHierarchyModel::OnMouseEnter()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1110141"></a>

## FHierarchyModel::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 57 · function

```
void FHierarchyModel::OnMouseLeave()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1110142"></a>

## FHierarchyModel::RefreshSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 59 · prototype

```
void FHierarchyModel::RefreshSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110037)

<a id="sym-1110143"></a>

## FHierarchyModel::ContainsSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 60 · prototype

```
bool FHierarchyModel::ContainsSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110036)

<a id="sym-1110144"></a>

## FHierarchyModel::IsSelected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 61 · prototype

```
bool FHierarchyModel::IsSelected() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110038)

<a id="sym-1110145"></a>

## FHierarchyModel::IsHovered

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 63 · function

```
bool FHierarchyModel::IsHovered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1110146"></a>

## FHierarchyModel::IsVisible

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 64 · function

```
bool FHierarchyModel::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1110147"></a>

## FHierarchyModel::CanControlVisibility

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 65 · function

```
bool FHierarchyModel::CanControlVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1110148"></a>

## FHierarchyModel::SetIsVisible

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 66 · function

```
void FHierarchyModel::SetIsVisible(bool IsVisible)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1110149"></a>

## FHierarchyModel::CanControlLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 68 · function

```
bool FHierarchyModel::CanControlLockedInDesigner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1110150"></a>

## FHierarchyModel::IsLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 69 · function

```
bool FHierarchyModel::IsLockedInDesigner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1110151"></a>

## FHierarchyModel::SetIsLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 70 · function

```
void FHierarchyModel::SetIsLockedInDesigner(bool NewIsLocked,bool bRecursive)
```

AST · строки 70–84

```
72 Если (bRecursive)
74   Объявляет — TArray< TSharedPtr<FHierarchyModel> > Children;
75   Вызывает GetChildren(Children)
76   Перебор — for (TSharedPtr<FHierarchyModel>& child : Children)
78     Если (child.IsValid())
80       Вызывает child->SetIsLockedInDesigner(NewIsLocked, bRecursive)
```

<a id="sym-1110152"></a>

## FHierarchyModel::DoesWidgetOverrideNavigation

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 86 · function

```
bool FHierarchyModel::DoesWidgetOverrideNavigation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-1110153"></a>

## FHierarchyModel::DoesWidgetOverrideFlowDirection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 87 · function

```
bool FHierarchyModel::DoesWidgetOverrideFlowDirection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-1110154"></a>

## FHierarchyModel::IsExpanded

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 89 · function

```
bool FHierarchyModel::IsExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-1110155"></a>

## FHierarchyModel::SetExpanded

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 90 · function

```
void FHierarchyModel::SetExpanded(bool bIsExpanded)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1110156"></a>

## FHierarchyModel::CanRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 92 · function

```
bool FHierarchyModel::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1110157"></a>

## FHierarchyModel::RequestBeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 93 · function

```
void FHierarchyModel::RequestBeginRename()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1110158"></a>

## FHierarchyModel::OnBeginEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 95 · function

```
void FHierarchyModel::OnBeginEditing()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1110159"></a>

## FHierarchyModel::OnEndEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 96 · function

```
void FHierarchyModel::OnEndEditing()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1110160"></a>

## FHierarchyModel::IsRoot

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 98 · function

```
bool FHierarchyModel::IsRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1110161"></a>

## FHierarchyModel::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 104 · prototype

```
void FHierarchyModel::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110162"></a>

## FHierarchyModel::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 105 · prototype

```
void FHierarchyModel::UpdateSelection()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110163"></a>

## FHierarchyModel::AsDraggedWidgetReference

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 106 · function

```
FWidgetReference FHierarchyModel::AsDraggedWidgetReference() const
```

Возвращает результат FWidgetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FWidgetReference()
```

<a id="sym-1110164"></a>

## FHierarchyModel::HasCircularReferences

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 107 · prototype

```
bool FHierarchyModel::HasCircularReferences(class UWidgetBlueprint * Blueprint,class UWidget * Widget,TSharedPtr<class FDragDropOperation> & DragDropOp)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110031)

<a id="sym-1110165"></a>

## FHierarchyModel::DetermineDragDropPreviewWidgets

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 108 · prototype

```
void FHierarchyModel::DetermineDragDropPreviewWidgets(TArray<class UWidget * > & OutWidgets,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110032)

<a id="sym-1110166"></a>

## FHierarchyModel::RemovePreviewWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 109 · prototype

```
void FHierarchyModel::RemovePreviewWidget(class UWidgetBlueprint * Blueprint,class UWidget * Widget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110033)

<a id="sym-1110167"></a>

## FHierarchyModel::InitializeChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 112 · prototype

```
void FHierarchyModel::InitializeChildren()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110034)

<a id="sym-1110168"></a>

## FHierarchyRoot::FHierarchyRoot

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 125 · prototype

```
FHierarchyRoot::FHierarchyRoot(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110039)

<a id="sym-1110169"></a>

## FHierarchyRoot::~FHierarchyRoot

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 127 · prototype

```
FHierarchyRoot::~FHierarchyRoot()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110170"></a>

## FHierarchyRoot::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 129 · prototype

```
FName FHierarchyRoot::GetUniqueName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110040)

<a id="sym-1110171"></a>

## FHierarchyRoot::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 132 · prototype

```
FText FHierarchyRoot::GetText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110041)

Комментарий исходника

```
@returns the widget name to use for the tree item
```

<a id="sym-1110172"></a>

## FHierarchyRoot::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 134 · prototype

```
const FSlateBrush * FHierarchyRoot::GetImage() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110042)

<a id="sym-1110173"></a>

## FHierarchyRoot::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 136 · prototype

```
FSlateFontInfo FHierarchyRoot::GetFont() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110043)

<a id="sym-1110174"></a>

## FHierarchyRoot::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 138 · prototype

```
void FHierarchyRoot::OnSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110045)

<a id="sym-1110175"></a>

## FHierarchyRoot::DoesWidgetOverrideFlowDirection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 140 · prototype

```
bool FHierarchyRoot::DoesWidgetOverrideFlowDirection() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110047)

<a id="sym-1110176"></a>

## FHierarchyRoot::DoesWidgetOverrideNavigation

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 141 · function

```
bool FHierarchyRoot::DoesWidgetOverrideNavigation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1110177"></a>

## FHierarchyRoot::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 143 · prototype

```
TOptional<EItemDropZone> FHierarchyRoot::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110048)

<a id="sym-1110178"></a>

## FHierarchyRoot::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 144 · prototype

```
FReply FHierarchyRoot::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110049)

<a id="sym-1110179"></a>

## FHierarchyRoot::IsRoot

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 146 · function

```
bool FHierarchyRoot::IsRoot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–146

```
146 Возвращает true
```

<a id="sym-1110180"></a>

## FHierarchyRoot::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 149 · prototype

```
void FHierarchyRoot::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110044)

<a id="sym-1110181"></a>

## FHierarchyRoot::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 150 · prototype

```
void FHierarchyRoot::UpdateSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110046)

<a id="sym-1110182"></a>

## FNamedSlotModelBase::FNamedSlotModelBase

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 159 · prototype

```
FNamedSlotModelBase::FNamedSlotModelBase(FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110050)

<a id="sym-1110183"></a>

## FNamedSlotModelBase::~FNamedSlotModelBase

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 161 · prototype

```
FNamedSlotModelBase::~FNamedSlotModelBase()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110184"></a>

## FNamedSlotModelBase::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 163 · prototype

```
FName FNamedSlotModelBase::GetUniqueName() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110185"></a>

## FNamedSlotModelBase::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 164 · prototype

```
FText FNamedSlotModelBase::GetText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110053)

<a id="sym-1110186"></a>

## FNamedSlotModelBase::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 166 · prototype

```
const FSlateBrush * FNamedSlotModelBase::GetImage() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110051)

<a id="sym-1110187"></a>

## FNamedSlotModelBase::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 167 · prototype

```
FSlateFontInfo FNamedSlotModelBase::GetFont() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110052)

<a id="sym-1110188"></a>

## FNamedSlotModelBase::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 169 · prototype

```
void FNamedSlotModelBase::OnSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110055)

<a id="sym-1110189"></a>

## FNamedSlotModelBase::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 171 · prototype

```
TOptional<EItemDropZone> FNamedSlotModelBase::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110058)

<a id="sym-1110190"></a>

## FNamedSlotModelBase::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 172 · prototype

```
FReply FNamedSlotModelBase::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110060)

<a id="sym-1110191"></a>

## FNamedSlotModelBase::GetNamedSlotHost

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 175 · prototype

```
INamedSlotInterface * FNamedSlotModelBase::GetNamedSlotHost() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110192"></a>

## FNamedSlotModelBase::GetNamedSlotHostWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 176 · prototype

```
UWidget * FNamedSlotModelBase::GetNamedSlotHostWidget() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110193"></a>

## FNamedSlotModelBase::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 178 · prototype

```
void FNamedSlotModelBase::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110054)

<a id="sym-1110194"></a>

## FNamedSlotModelBase::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 179 · prototype

```
void FNamedSlotModelBase::UpdateSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110056)

<a id="sym-1110195"></a>

## FNamedSlotModelBase::AsDraggedWidgetReference

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 180 · prototype

```
FWidgetReference FNamedSlotModelBase::AsDraggedWidgetReference() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110057)

<a id="sym-1110196"></a>

## FNamedSlotModelBase::DoDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 182 · prototype

```
void FNamedSlotModelBase::DoDrop(INamedSlotInterface * NamedSlotHost,UWidget * DroppingWidget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110061)

<a id="sym-1110197"></a>

## FNamedSlotModel::FNamedSlotModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 192 · prototype

```
FNamedSlotModel::FNamedSlotModel(FWidgetReference InItem,FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110062)

<a id="sym-1110198"></a>

## FNamedSlotModel::~FNamedSlotModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 194 · prototype

```
FNamedSlotModel::~FNamedSlotModel()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110199"></a>

## FNamedSlotModel::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 196 · prototype

```
FName FNamedSlotModel::GetUniqueName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110063)

<a id="sym-1110200"></a>

## FNamedSlotModel::GetNamedSlotHost

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 197 · prototype

```
INamedSlotInterface * FNamedSlotModel::GetNamedSlotHost() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110064)

<a id="sym-1110201"></a>

## FNamedSlotModel::GetNamedSlotHostWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 198 · prototype

```
UWidget * FNamedSlotModel::GetNamedSlotHostWidget() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110065)

<a id="sym-1110202"></a>

## FNamedSlotModel::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 201 · prototype

```
void FNamedSlotModel::OnSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110066)

<a id="sym-1110203"></a>

## FNamedSlotModelSubclass::FNamedSlotModelSubclass

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 211 · prototype

```
FNamedSlotModelSubclass::FNamedSlotModelSubclass(UWidgetBlueprint * Blueprint,FName InSlotName,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110067)

<a id="sym-1110204"></a>

## FNamedSlotModelSubclass::~FNamedSlotModelSubclass

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 213 · prototype

```
FNamedSlotModelSubclass::~FNamedSlotModelSubclass()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110205"></a>

## FNamedSlotModelSubclass::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 215 · prototype

```
FName FNamedSlotModelSubclass::GetUniqueName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110068)

<a id="sym-1110206"></a>

## FNamedSlotModelSubclass::GetNamedSlotHost

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 216 · prototype

```
INamedSlotInterface * FNamedSlotModelSubclass::GetNamedSlotHost() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110069)

<a id="sym-1110207"></a>

## FNamedSlotModelSubclass::GetNamedSlotHostWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 217 · prototype

```
UWidget * FNamedSlotModelSubclass::GetNamedSlotHostWidget() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110070)

<a id="sym-1110208"></a>

## FNamedSlotModelSubclass::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 220 · prototype

```
void FNamedSlotModelSubclass::OnSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110071)

<a id="sym-1110209"></a>

## FHierarchyWidget::FHierarchyWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 229 · prototype

```
FHierarchyWidget::FHierarchyWidget(FWidgetReference InItem,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110072)

<a id="sym-1110210"></a>

## FHierarchyWidget::~FHierarchyWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 231 · prototype

```
FHierarchyWidget::~FHierarchyWidget()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110211"></a>

## FHierarchyWidget::GetUniqueName

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 233 · prototype

```
FName FHierarchyWidget::GetUniqueName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110073)

<a id="sym-1110212"></a>

## FHierarchyWidget::GetText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 236 · prototype

```
FText FHierarchyWidget::GetText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110074)

Комментарий исходника

```
@returns the widget name to use for the tree item
```

<a id="sym-1110213"></a>

## FHierarchyWidget::GetImageToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 237 · prototype

```
FText FHierarchyWidget::GetImageToolTipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110075)

<a id="sym-1110214"></a>

## FHierarchyWidget::GetLabelToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 238 · prototype

```
FText FHierarchyWidget::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110076)

<a id="sym-1110215"></a>

## FHierarchyWidget::GetFilterStrings

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 240 · prototype

```
void FHierarchyWidget::GetFilterStrings(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110078)

<a id="sym-1110216"></a>

## FHierarchyWidget::GetImage

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 242 · prototype

```
const FSlateBrush * FHierarchyWidget::GetImage() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110079)

<a id="sym-1110217"></a>

## FHierarchyWidget::GetFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 244 · prototype

```
FSlateFontInfo FHierarchyWidget::GetFont() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110080)

<a id="sym-1110218"></a>

## FHierarchyWidget::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 246 · prototype

```
TOptional<EItemDropZone> FHierarchyWidget::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110081)

<a id="sym-1110219"></a>

## FHierarchyWidget::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 248 · prototype

```
void FHierarchyWidget::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110082)

<a id="sym-1110220"></a>

## FHierarchyWidget::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 249 · prototype

```
FReply FHierarchyWidget::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1110221"></a>

## FHierarchyWidget::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 251 · prototype

```
bool FHierarchyWidget::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110084)

<a id="sym-1110222"></a>

## FHierarchyWidget::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 253 · prototype

```
void FHierarchyWidget::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110085)

<a id="sym-1110223"></a>

## FHierarchyWidget::OnSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 255 · prototype

```
void FHierarchyWidget::OnSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110087)

<a id="sym-1110224"></a>

## FHierarchyWidget::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 257 · prototype

```
void FHierarchyWidget::OnMouseEnter()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110088)

<a id="sym-1110225"></a>

## FHierarchyWidget::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 258 · prototype

```
void FHierarchyWidget::OnMouseLeave()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110089)

<a id="sym-1110226"></a>

## FHierarchyWidget::IsHovered

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 260 · prototype

```
bool FHierarchyWidget::IsHovered() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110090)

<a id="sym-1110227"></a>

## FHierarchyWidget::IsVisible

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 262 · function

```
bool FHierarchyWidget::IsVisible() const
```

AST · строки 262–270

```
264 Если ( UWidget* TemplateWidget = Item.GetTemplate() )
266   Возвращает !TemplateWidget->bHiddenInDesigner
269 Возвращает true
```

<a id="sym-1110228"></a>

## FHierarchyWidget::CanControlVisibility

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 272 · function

```
bool FHierarchyWidget::CanControlVisibility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–275

```
274 Возвращает true
```

<a id="sym-1110229"></a>

## FHierarchyWidget::SetIsVisible

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 277 · function

```
void FHierarchyWidget::SetIsVisible(bool IsVisible)
```

AST · строки 277–285

```
279 Записывает в Item.GetTemplate()->bHiddenInDesigner значение !IsVisible
281 Если ( UWidget* PreviewWidget = Item.GetPreview() )
283   Записывает в PreviewWidget->bHiddenInDesigner значение !IsVisible
```

<a id="sym-1110230"></a>

## FHierarchyWidget::CanControlLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 287 · function

```
bool FHierarchyWidget::CanControlLockedInDesigner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 287–290

```
289 Возвращает true
```

<a id="sym-1110231"></a>

## FHierarchyWidget::IsLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 292 · function

```
bool FHierarchyWidget::IsLockedInDesigner() const
```

AST · строки 292–301

```
294 Объявляет — UWidget* TemplateWidget = Item.GetTemplate();
295 Если (TemplateWidget)
297   Возвращает TemplateWidget->IsLockedInDesigner()
300 Возвращает false
```

<a id="sym-1110232"></a>

## FHierarchyWidget::SetIsLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 303 · function

```
void FHierarchyWidget::SetIsLockedInDesigner(bool NewIsLocked,bool bRecursive)
```

AST · строки 303–312

```
305 Вызывает FHierarchyModel::SetIsLockedInDesigner(NewIsLocked, bRecursive)
307 Если (Item.GetTemplate() && Item.GetPreview())
309   Вызывает Item.GetTemplate()->SetLockedInDesigner(NewIsLocked)
310   Вызывает Item.GetPreview()->SetLockedInDesigner(NewIsLocked)
```

<a id="sym-1110233"></a>

## FHierarchyWidget::DoesWidgetOverrideFlowDirection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 314 · function

```
bool FHierarchyWidget::DoesWidgetOverrideFlowDirection() const
```

AST · строки 314–323

```
316 Объявляет — UWidget* TemplateWidget = Item.GetTemplate();
317 Если (TemplateWidget)
319   Возвращает TemplateWidget->GetFlowDirectionPreference() != EFlowDirectionPreference::Inherit
322 Возвращает false
```

<a id="sym-1110234"></a>

## FHierarchyWidget::DoesWidgetOverrideNavigation

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 325 · function

```
bool FHierarchyWidget::DoesWidgetOverrideNavigation() const
```

AST · строки 325–334

```
327 Объявляет — UWidget* TemplateWidget = Item.GetTemplate();
328 Если (TemplateWidget)
330   Возвращает TemplateWidget->Navigation != nullptr
333 Возвращает false
```

<a id="sym-1110235"></a>

## FHierarchyWidget::IsExpanded

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 336 · function

```
bool FHierarchyWidget::IsExpanded() const
```

AST · строки 336–344

```
338 Если (UWidget* Template = Item.GetTemplate())
340   Возвращает Template->bExpandedInDesigner
343 Возвращает false
```

<a id="sym-1110236"></a>

## FHierarchyWidget::SetExpanded

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 346 · function

```
void FHierarchyWidget::SetExpanded(bool bIsExpanded)
```

AST · строки 346–352

```
348 Если (UWidget* Template = Item.GetTemplate())
350   Записывает в Template->bExpandedInDesigner значение bIsExpanded
```

<a id="sym-1110237"></a>

## FHierarchyWidget::CanRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 354 · prototype

```
bool FHierarchyWidget::CanRename() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110092)

<a id="sym-1110238"></a>

## FHierarchyWidget::RequestBeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 355 · prototype

```
void FHierarchyWidget::RequestBeginRename()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110093)

<a id="sym-1110239"></a>

## FHierarchyWidget::OnBeginEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 357 · prototype

```
void FHierarchyWidget::OnBeginEditing()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110094)

<a id="sym-1110240"></a>

## FHierarchyWidget::OnEndEditing

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 358 · prototype

```
void FHierarchyWidget::OnEndEditing()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110095)

<a id="sym-1110241"></a>

## FHierarchyWidget::GetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 361 · prototype

```
void FHierarchyWidget::GetChildren(TArray<TSharedPtr<FHierarchyModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110086)

<a id="sym-1110242"></a>

## FHierarchyWidget::UpdateSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 362 · prototype

```
void FHierarchyWidget::UpdateSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110091)

<a id="sym-1110243"></a>

## FHierarchyWidget::AsDraggedWidgetReference

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 363 · function

```
FWidgetReference FHierarchyWidget::AsDraggedWidgetReference() const
```

AST · строки 363–363

```
363 Возвращает Item
```

<a id="sym-1110244"></a>

## SHierarchyViewItem::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 377 · function

```
SHierarchyViewItem::SLATE_BEGIN_ARGS(SHierarchyViewItem)
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-1110245"></a>

## SHierarchyViewItem::SLATE_ATTRIBUTE

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 380 · prototype

```
SHierarchyViewItem::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current text to highlight
```

<a id="sym-1110246"></a>

## SHierarchyViewItem::~SHierarchyViewItem

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 385 · prototype

```
SHierarchyViewItem::~SHierarchyViewItem()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110099)

<a id="sym-1110247"></a>

## SHierarchyViewItem::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 388 · prototype

```
void SHierarchyViewItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110100)

Комментарий исходника

```
Begin SWidget
```

<a id="sym-1110248"></a>

## SHierarchyViewItem::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 389 · prototype

```
void SHierarchyViewItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110101)

<a id="sym-1110249"></a>

## SHierarchyViewItem::HandleDragDetected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 393 · prototype

```
FReply SHierarchyViewItem::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110115)

<a id="sym-1110250"></a>

## SHierarchyViewItem::HandleDragEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 394 · prototype

```
void SHierarchyViewItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1110251"></a>

## SHierarchyViewItem::HandleDragLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 395 · prototype

```
void SHierarchyViewItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110113)

<a id="sym-1110252"></a>

## SHierarchyViewItem::HandleCanAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 397 · prototype

```
TOptional<EItemDropZone> SHierarchyViewItem::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FHierarchyModel> TargetItem)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110114)

<a id="sym-1110253"></a>

## SHierarchyViewItem::HandleAcceptDrop

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 398 · prototype

```
FReply SHierarchyViewItem::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FHierarchyModel> TargetItem)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110116)

<a id="sym-1110254"></a>

## SHierarchyViewItem::OnBeginNameTextEdit

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 402 · prototype

```
void SHierarchyViewItem::OnBeginNameTextEdit()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110102)

<a id="sym-1110255"></a>

## SHierarchyViewItem::OnEndNameTextEdit

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 403 · prototype

```
void SHierarchyViewItem::OnEndNameTextEdit()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110103)

<a id="sym-1110256"></a>

## SHierarchyViewItem::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 406 · prototype

```
bool SHierarchyViewItem::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110104)

Комментарий исходника

```
Called when text is being committed to check for validity
```

<a id="sym-1110257"></a>

## SHierarchyViewItem::OnNameTextCommited

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 409 · prototype

```
void SHierarchyViewItem::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110105)

Комментарий исходника

```
Called when text is committed on the node
```

<a id="sym-1110258"></a>

## SHierarchyViewItem::IsReadOnly

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 411 · prototype

```
bool SHierarchyViewItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110106)

<a id="sym-1110259"></a>

## SHierarchyViewItem::OnRequestBeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 412 · prototype

```
void SHierarchyViewItem::OnRequestBeginRename()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110107)

<a id="sym-1110260"></a>

## SHierarchyViewItem::ShouldAppearHovered

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 413 · prototype

```
bool SHierarchyViewItem::ShouldAppearHovered() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110110)

<a id="sym-1110261"></a>

## SHierarchyViewItem::GetItemFont

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 416 · prototype

```
FSlateFontInfo SHierarchyViewItem::GetItemFont() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110108)

Комментарий исходника

```
Gets the font to use for the text item, bold for customized named items
```

<a id="sym-1110262"></a>

## SHierarchyViewItem::GetItemText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 419 · prototype

```
FText SHierarchyViewItem::GetItemText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110109)

Комментарий исходника

```
@returns the widget name to use for the tree item
```

<a id="sym-1110263"></a>

## SHierarchyViewItem::OnToggleVisibility

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 422 · prototype

```
FReply SHierarchyViewItem::OnToggleVisibility()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110117)

Комментарий исходника

```
Handles clicking the visibility toggle
```

<a id="sym-1110264"></a>

## SHierarchyViewItem::ToggleLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 425 · prototype

```
void SHierarchyViewItem::ToggleLockedInDesigner(const bool bRecursive)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110119)

Комментарий исходника

```
Toggles lock status
```

<a id="sym-1110265"></a>

## SHierarchyViewItem::OnToggleLockedInDesigner

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 428 · prototype

```
FReply SHierarchyViewItem::OnToggleLockedInDesigner()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110120)

Комментарий исходника

```
Handles clicking the locked toggle
```

<a id="sym-1110266"></a>

## SHierarchyViewItem::GetLockBrushForWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 431 · prototype

```
FText SHierarchyViewItem::GetLockBrushForWidget() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110121)

Комментарий исходника

```
Returns a brush representing the lock item of the widget's lock button
```

<a id="sym-1110267"></a>

## SHierarchyViewItem::GetVisibilityBrushForWidget

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyViewItem.h, строка 434 · prototype

```
FText SHierarchyViewItem::GetVisibilityBrushForWidget() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110118)

Комментарий исходника

```
Returns a brush representing the visibility item of the widget's visibility button
```

<a id="sym-1110268"></a>

## SReadOnlyHierarchyView::Construct

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 15 · function

```
void SReadOnlyHierarchyView::Construct(const FArguments & InArgs,const UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 15–65

```
17 Записывает в OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
18 Записывает в WidgetBlueprint значение InWidgetBlueprint
19 Записывает в ShowOnly значение InArgs._ShowOnly
20 Записывает в RootSelectionMode значение InArgs._RootSelectionMode
21 Записывает в InheritedNamedSlotSelectionMode значение InArgs._InheritedNamedSlotSelectionMode
22 Записывает в bExpandAll значение InArgs._ExpandAll
24 Записывает в SearchFilter значение MakeShared<FTextFilter>(FTextFilter::FItemToStringArray::CreateSP(this, &SReadOnlyHierarchyView::GetFilterStringsForItem))
25 Записывает в FilterHandler значение MakeShared<FTreeFilterHandler>()
26 Вызывает FilterHandler->SetFilter(SearchFilter.Get())
27 Вызывает FilterHandler->SetRootItems(&RootWidgets, &FilteredRootWidgets)
28 Вызывает FilterHandler->SetGetChildrenDelegate(FTreeFilterHandler::FOnGetChildren::CreateSP(this, &SReadOnlyHierarchyView::GetItemChildren))
30 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FItem>>) .OnGenerateRow(this, &SReadOnlyHierarchyView::GenerateRow) .OnGetChildren(FilterHandler.ToSharedRef(), &FTreeFilterHandler::OnGetFilteredChildren) .OnSelectionChanged(this, &SReadOnlyHierarchyView::OnSelectionChanged) .SelectionMode(InArgs._SelectionMode) .TreeItemsSource(&FilteredRootWidgets) .ClearSelectionOnClick(false) .OnSetExpansionRecursive(this, &SReadOnlyHierarchyView::SetItemExpansionRecursive)
39 Вызывает FilterHandler->SetTreeView(TreeView.Get())
41 Вызывает Refresh()
43 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox);
45 Если (InArgs._ShowSearch)
47   Операция — ContentBox->AddSlot() .Padding(2.0f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SReadOnlyHierarchyView::SetRawFilterText) ]
56 Операция — ContentBox->AddSlot() [ TreeView.ToSharedRef() ]
61 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-1110269"></a>

## SReadOnlyHierarchyView::~SReadOnlyHierarchyView

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 67 · function

```
SReadOnlyHierarchyView::~SReadOnlyHierarchyView()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1110270"></a>

## SReadOnlyHierarchyView::GetItemName

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 71 · function

```
FName SReadOnlyHierarchyView::GetItemName(const TSharedPtr<FItem> & Item) const
```

AST · строки 71–95

```
73 Если (!Item.IsValid())
75   Возвращает FName()
78 Если (const UWidgetBlueprint* WidgetBP = Item->WidgetBlueprint.Get())
80   Возвращает WidgetBP->GetFName()
83 Если (const UWidget* Widget = Item->Widget.Get())
85   Возвращает Widget->GetFName()
88 Объявляет — const FName NamedSlotName = Item->InheritedNamedSlotName;
89 Если (!NamedSlotName.IsNone())
91   Возвращает NamedSlotName
94 Возвращает FName()
```

<a id="sym-1110271"></a>

## SReadOnlyHierarchyView::OnSelectionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 97 · function

```
void SReadOnlyHierarchyView::OnSelectionChanged(TSharedPtr<FItem> Selected,ESelectInfo::Type SelectionType)
```

AST · строки 97–100

```
99 Вызывает OnSelectionChangedDelegate.ExecuteIfBound(GetItemName(Selected), SelectionType)
```

<a id="sym-1110272"></a>

## SReadOnlyHierarchyView::Refresh

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 102 · function

```
void SReadOnlyHierarchyView::Refresh()
```

AST · строки 102–112

```
104 Вызывает RootWidgets.Reset()
105 Вызывает FilteredRootWidgets.Reset()
106 Вызывает RebuildTree()
107 Вызывает FilterHandler->RefreshAndFilterTree()
108 Если (bExpandAll)
110   Вызывает ExpandAll()
```

<a id="sym-1110273"></a>

## SReadOnlyHierarchyView::SetItemExpansionRecursive

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 114 · function

```
void SReadOnlyHierarchyView::SetItemExpansionRecursive(TSharedPtr<FItem> Item,bool bShouldBeExpanded)
```

AST · строки 114–122

```
116 Вызывает TreeView->SetItemExpansion(Item, bShouldBeExpanded)
118 Перебор — for (const TSharedPtr<FItem>& Child : Item->Children)
120   Вызывает SetItemExpansionRecursive(Child, bShouldBeExpanded)
```

<a id="sym-1110274"></a>

## SReadOnlyHierarchyView::SetRawFilterText

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 124 · function

```
void SReadOnlyHierarchyView::SetRawFilterText(const FText & Text)
```

AST · строки 124–129

```
126 Вызывает FilterHandler->SetIsEnabled(!Text.IsEmpty())
127 Вызывает SearchFilter->SetRawFilterText(Text)
128 Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1110275"></a>

## SReadOnlyHierarchyView::GetItemText

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 131 · function

```
FText SReadOnlyHierarchyView::GetItemText(TSharedPtr<FItem> Item) const
```

AST · строки 131–157

```
133 Если (Item)
136   Если (const UWidget* Widget = Item->Widget.Get())
138     Возвращает Widget->GetLabelTextWithMetadata()
142   Если (const UWidgetBlueprint* Blueprint = Item->WidgetBlueprint.Get())
145     Объявляет — FText RootWidgetName = RootSelectionMode == ERootSelectionMode::Self ? FText(LOCTEXT("SelfText", "Self")) : FText::FromString(Blueprint->GetName());
147     Объявляет — static const FText RootWidgetFormat = LOCTEXT("WidgetNameFormat", "[{0}]");
148     Возвращает FText::Format(RootWidgetFormat, RootWidgetName)
150   Объявляет — const FName NamedSlotName = Item->InheritedNamedSlotName;
151   Если (!NamedSlotName.IsNone())
153     Возвращает FText::FromName(NamedSlotName)
156 Возвращает FText::GetEmpty()
```

<a id="sym-1110276"></a>

## SReadOnlyHierarchyView::GetIconBrush

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 159 · function

```
const FSlateBrush * SReadOnlyHierarchyView::GetIconBrush(TSharedPtr<FItem> Item) const
```

AST · строки 159–166

```
161 Если (const UWidget* Widget = Item->Widget.Get())
163   Возвращает FSlateIconFinder::FindIconBrushForClass(Widget->GetClass())
165 Возвращает nullptr
```

<a id="sym-1110277"></a>

## SReadOnlyHierarchyView::GetIconToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 168 · function

```
FText SReadOnlyHierarchyView::GetIconToolTipText(TSharedPtr<FItem> Item) const
```

AST · строки 168–186

```
170 Если (const UWidget* Widget = Item->Widget.Get())
172   Объявляет — UClass* WidgetClass = Widget->GetClass();
173   Если (WidgetClass->IsChildOf(UUserWidget::StaticClass()) && WidgetClass->ClassGeneratedBy)
175     Объявляет — const FString& Description = Cast<UWidgetBlueprint>(WidgetClass->ClassGeneratedBy)->BlueprintDescription;
176     Если (Description.Len() > 0)
178       Возвращает FText::FromString(Description)
182   Возвращает WidgetClass->GetToolTipText()
185 Возвращает FText::GetEmpty()
```

<a id="sym-1110278"></a>

## SReadOnlyHierarchyView::GetWidgetToolTipText

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 188 · function

```
FText SReadOnlyHierarchyView::GetWidgetToolTipText(TSharedPtr<FItem> Item) const
```

AST · строки 188–199

```
190 Если (const UWidget* Widget = Item->Widget.Get())
192   Если (!Widget->IsGeneratedName())
194     Возвращает FText::FromString(TEXT("[") + Widget->GetClass()->GetDisplayNameText().ToString() + TEXT("]"))
198 Возвращает FText::GetEmpty()
```

<a id="sym-1110279"></a>

## SReadOnlyHierarchyView::GenerateRow

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 201 · function

```
TSharedRef<ITableRow> SReadOnlyHierarchyView::GenerateRow(TSharedPtr<FItem> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 201–248

```
203 Объявляет — bool bIsEnabled = true;
205 Если (RootSelectionMode == ERootSelectionMode::Disabled)
208   Если (const UWidgetBlueprint* Blueprint = Item->WidgetBlueprint.Get())
210     Записывает в bIsEnabled значение false
214 Объявляет — const FName NamedSlotName = Item->InheritedNamedSlotName;
215 Если (!NamedSlotName.IsNone() && InheritedNamedSlotSelectionMode == EInheritedNamedSlotSelectionMode::Disabled)
217   Записывает в bIsEnabled значение false
220 Возвращает SNew(STableRow<TSharedPtr<FItem>>, OwnerTable) .IsEnabled(bIsEnabled) [ SNew(SHorizontalBox) // Widget icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4, 3, 0, 3) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GetIconBrush(Item)) .ToolTipText(this, &SReadOnlyHierarchyView::GetIconToolTipText, Item) ] // Name of the widget + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(Item->Widget.Get() == nullptr ? FCoreStyle::GetDefaultFontStyle("Bold", 10) : FCoreStyle::Get().GetFontStyle("NormalFont")) .Text(this, &SReadOnlyHierarchyView::GetItemText, Item) .ToolTipText(this, &SReadOnlyHierarchyView::GetWidgetToolTipText, Item) .HighlightText_Lambda([this]() { return SearchFilter->GetRawFilterText(); }) ] ]
```

<a id="sym-1110280"></a>

## SReadOnlyHierarchyView::GenerateRow::__anon59956d6e0102

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 245 · function

```
SReadOnlyHierarchyView::GenerateRow::__anon59956d6e0102()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Возвращает SearchFilter->GetRawFilterText()
```

<a id="sym-1110281"></a>

## SReadOnlyHierarchyView::GetFilterStringsForItem

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 250 · function

```
void SReadOnlyHierarchyView::GetFilterStringsForItem(TSharedPtr<FItem> Item,TArray<FString> & OutStrings) const
```

AST · строки 250–269

```
252 Если (const UWidget* Widget = Item->Widget.Get())
254   Вызывает OutStrings.Add(Widget->GetName())
255   Вызывает OutStrings.Add(Widget->GetLabelTextWithMetadata().ToString())
257 Иначе
257   Если (const UWidgetBlueprint* Blueprint = Item->WidgetBlueprint.Get())
259     Вызывает OutStrings.Add(Blueprint->GetName())
261   Иначе
263     Объявляет — const FName NamedSlotName = Item->InheritedNamedSlotName;
264     Если (!NamedSlotName.IsNone())
266       Вызывает OutStrings.Add(NamedSlotName.ToString())
```

<a id="sym-1110282"></a>

## SReadOnlyHierarchyView::SetSelectedWidget

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 271 · function

```
void SReadOnlyHierarchyView::SetSelectedWidget(FName WidgetName)
```

AST · строки 271–281

```
273 Если (TSharedPtr<FItem> Found = FindItem(RootWidgets, WidgetName))
275   Вызывает TreeView->SetSelection(Found)
277 Иначе
279   Вызывает TreeView->ClearSelection()
```

<a id="sym-1110283"></a>

## SReadOnlyHierarchyView::GetSelectedWidgets

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 283 · function

```
TArray<FName> SReadOnlyHierarchyView::GetSelectedWidgets() const
```

AST · строки 283–299

```
285 Объявляет — TArray<TSharedPtr<FItem>> SelectedItems = TreeView->GetSelectedItems();
287 Объявляет — TArray<FName> SelectedNames;
288 Вызывает Algo::TransformIf(SelectedItems, SelectedNames, [this](const TSharedPtr<FItem>& Item) { return !GetItemName(Item).IsNone(); }, [this](const TSharedPtr<FItem>& Item) { return GetItemName(Item); })
298 Возвращает SelectedNames
```

<a id="sym-1110284"></a>

## SReadOnlyHierarchyView::GetSelectedWidgets::__anon59956d6e0202

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 290 · function

```
SReadOnlyHierarchyView::GetSelectedWidgets::__anon59956d6e0202(const TSharedPtr<FItem>& Item)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Возвращает !GetItemName(Item).IsNone()
```

<a id="sym-1110285"></a>

## SReadOnlyHierarchyView::GetSelectedWidgets::__anon59956d6e0302

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 294 · function

```
SReadOnlyHierarchyView::GetSelectedWidgets::__anon59956d6e0302(const TSharedPtr<FItem>& Item)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [this]
295 Возвращает GetItemName(Item)
```

<a id="sym-1110286"></a>

## SReadOnlyHierarchyView::ClearSelection

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 301 · function

```
void SReadOnlyHierarchyView::ClearSelection()
```

Передаёт управление TreeView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает TreeView->ClearSelection()
```

<a id="sym-1110287"></a>

## SReadOnlyHierarchyView::GetItemChildren

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 306 · function

```
void SReadOnlyHierarchyView::GetItemChildren(TSharedPtr<FItem> Item,TArray<TSharedPtr<FItem>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами Item->Children. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает OutChildren.Append(Item->Children)
```

<a id="sym-1110288"></a>

## SReadOnlyHierarchyView::BuildWidgetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 311 · function

```
void SReadOnlyHierarchyView::BuildWidgetChildren(const UWidget * Widget,TSharedPtr<FItem> Parent)
```

AST · строки 311–354

```
314 Если (ShowOnly.Num() == 0 || ShowOnly.Contains(Widget->GetFName()))
316   Объявляет — TSharedRef<FItem> WidgetItem = MakeShared<FItem>(Widget);
317   Если (Parent.IsValid())
319     Вызывает Parent->Children.Add(WidgetItem)
321   Иначе
323     Вызывает RootWidgets.Add(WidgetItem)
326   Записывает в Parent значение WidgetItem
331 Если (const INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Widget))
333   Объявляет — TArray<FName> SlotNames;
334   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
336   Перебор — for (FName SlotName : SlotNames)
338     Если (const UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName))
340       Вызывает BuildWidgetChildren(SlotContent, Parent)
347 Если (const UPanelWidget* PanelWidget = Cast<UPanelWidget>(Widget))
349   Перебор — for (const UWidget* Child : PanelWidget->GetAllChildren())
351     Вызывает BuildWidgetChildren(Child, Parent)
```

<a id="sym-1110289"></a>

## SReadOnlyHierarchyView::RebuildTree

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 356 · function

```
void SReadOnlyHierarchyView::RebuildTree()
```

AST · строки 356–401

```
358 Объявляет — const UWidgetBlueprint* WidgetBP = WidgetBlueprint.Get();
359 Если (WidgetBP == nullptr)
361   Завершает вызов без значения
365 Объявляет — TSharedPtr<FItem> RootItem;
366 Если (ShowOnly.Num() == 0 || ShowOnly.Contains(WidgetBP->GetFName()))
368   Записывает в RootItem значение MakeShared<FItem>(WidgetBP)
369   Вызывает RootWidgets.Add(RootItem)
372 Если (const UWidget* RootWidget = WidgetBP->WidgetTree->RootWidget.Get())
374   Вызывает BuildWidgetChildren(RootWidget, RootItem)
379 Перебор — for (const FName& SlotName : WidgetBP->GetInheritedAvailableNamedSlots())
381   Объявляет — TSharedRef<FItem> NamedSlotItem = MakeShared<FItem>(SlotName);
382   Если (RootItem.IsValid())
384     Вызывает RootItem->Children.Add(NamedSlotItem)
386   Иначе
388     Вызывает RootWidgets.Add(NamedSlotItem)
391   Если (const UWidget* SlotContent = WidgetBP->WidgetTree->GetContentForSlot(SlotName))
393     Вызывает BuildWidgetChildren(SlotContent, NamedSlotItem)
397 Если (bExpandAll)
399   Вызывает ExpandAll()
```

<a id="sym-1110290"></a>

## SReadOnlyHierarchyView::ExpandAll

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 403 · function

```
void SReadOnlyHierarchyView::ExpandAll()
```

AST · строки 403–409

```
405 Перебор — for (const TSharedPtr<FItem>& Item : FilteredRootWidgets)
407   Вызывает SetItemExpansionRecursive(Item, true)
```

<a id="sym-1110291"></a>

## SReadOnlyHierarchyView::FindItem

Source/Editor/UMGEditor/Private/Hierarchy/SReadOnlyHierarchyView.cpp, строка 411 · function

```
TSharedPtr<SReadOnlyHierarchyView::FItem> SReadOnlyHierarchyView::FindItem(const TArray<TSharedPtr<SReadOnlyHierarchyView::FItem>> & RootItems,FName Name) const
```

AST · строки 411–447

```
413 Объявляет — TArray<TSharedPtr<FItem>> Items;
414 Вызывает Items.Append(RootItems)
416 Цикл — for (int32 Idx = 0; Idx < Items.Num(); ++Idx)
418   Объявляет — TSharedPtr<FItem> Item = Items[Idx];
420   Если (const UWidgetBlueprint* WidgetBP = Item->WidgetBlueprint.Get())
422     Если (WidgetBP->GetFName() == Name)
424       Возвращает Item
427   Иначе
427     Если (const UWidget* Widget = Item->Widget.Get())
429       Если (Widget->GetFName() == Name)
431         Возвращает Item
434     Иначе
436       Объявляет — const FName NamedSlotName = Item->InheritedNamedSlotName;
437       Если (!NamedSlotName.IsNone() && NamedSlotName == Name)
439         Возвращает Item
443   Вызывает GetItemChildren(Item, Items)
446 Возвращает TSharedPtr<FItem>()
```

<a id="sym-1110292"></a>

## UK2Node_WidgetAnimationEvent::UK2Node_WidgetAnimationEvent

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 19 · function

```
UK2Node_WidgetAnimationEvent::UK2Node_WidgetAnimationEvent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bInternalEvent значение true
24 Вызывает EventReference.SetExternalDelegateMember(FName(TEXT("OnWidgetAnimationPlaybackStatusChanged__DelegateSignature")))
```

<a id="sym-1110293"></a>

## UK2Node_WidgetAnimationEvent::Initialize

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 27 · function

```
void UK2Node_WidgetAnimationEvent::Initialize(const UWidgetBlueprint * InSourceBlueprint,UWidgetAnimation * InAnimation,EWidgetAnimationEvent InAction)
```

AST · строки 27–35

```
29 Записывает в SourceWidgetBlueprint значение InSourceBlueprint
31 Записывает в AnimationPropertyName значение InAnimation->GetMovieScene()->GetFName()
32 Записывает в Action значение InAction
34 Вызывает MarkDirty()
```

<a id="sym-1110294"></a>

## UK2Node_WidgetAnimationEvent::PostDuplicate

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 37 · function

```
void UK2Node_WidgetAnimationEvent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 37–42

```
39 Вызывает Super::PostDuplicate(bDuplicateForPIE)
41 Вызывает MarkDirty()
```

<a id="sym-1110295"></a>

## UK2Node_WidgetAnimationEvent::MarkDirty

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 44 · function

```
void UK2Node_WidgetAnimationEvent::MarkDirty()
```

AST · строки 44–49

```
46 Вызывает CachedNodeTitle.MarkDirty()
48 Записывает в CustomFunctionName значение FName(*FString::Printf(TEXT("WidgetAnimationEvt_%s_%s"), *AnimationPropertyName.ToString(), *GetName()))
```

<a id="sym-1110296"></a>

## UK2Node_WidgetAnimationEvent::GetNodeTitle

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 51 · function

```
FText UK2Node_WidgetAnimationEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 51–76

```
53 Если (CachedNodeTitle.IsOutOfDate(this))
55   Объявляет — FText ActionText = UEnum::GetDisplayValueAsText(TEXT("UMG.EWidgetAnimationEvent"), Action);
57   Объявляет — FFormatNamedArguments Args;
58   Вызывает Args.Add(TEXT("ActionName"), ActionText)
59   Вызывает Args.Add(TEXT("AnimationName"), FText::FromName(AnimationPropertyName))
61   Если (UserTag == NAME_None)
64     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("AnimationBoundEvent_Title", "Animation {ActionName} ({AnimationName})"), Args), this)
66   Иначе
68     Вызывает Args.Add(TEXT("UserTag"), FText::FromName(UserTag))
71     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("AnimationBoundEventWithName_Title", "Animation {ActionName} Tag:{UserTag} ({AnimationName})"), Args), this)
75 Возвращает CachedNodeTitle
```

<a id="sym-1110297"></a>

## UK2Node_WidgetAnimationEvent::GetTooltipText

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 78 · function

```
FText UK2Node_WidgetAnimationEvent::GetTooltipText() const
```

AST · строки 78–86

```
80 Если (CachedTooltip.IsOutOfDate(this))
83   Вызывает CachedTooltip.SetCachedText(LOCTEXT("AnimationBoundEvent_Tooltip", "Called when the corresponding animation event fires.  Can also have a tag configured to only be called under certain conditions."), this)
85 Возвращает CachedTooltip
```

<a id="sym-1110298"></a>

## UK2Node_WidgetAnimationEvent::ValidateNodeDuringCompilation

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 88 · function

```
void UK2Node_WidgetAnimationEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

Передаёт управление Super::ValidateNodeDuringCompilation с аргументами MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
```

<a id="sym-1110299"></a>

## UK2Node_WidgetAnimationEvent::GetDynamicBindingClass

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 93 · function

```
UClass * UK2Node_WidgetAnimationEvent::GetDynamicBindingClass() const
```

Возвращает результат UWidgetAnimationDelegateBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UWidgetAnimationDelegateBinding::StaticClass()
```

<a id="sym-1110300"></a>

## UK2Node_WidgetAnimationEvent::RegisterDynamicBinding

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 98 · function

```
void UK2Node_WidgetAnimationEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

AST · строки 98–109

```
100 Объявляет — UWidgetAnimationDelegateBinding* WidgetAnimationBindingObject = CastChecked<UWidgetAnimationDelegateBinding>(BindingObject);
102 Объявляет — FBlueprintWidgetAnimationDelegateBinding Binding;
103 Записывает в Binding.Action значение Action
104 Записывает в Binding.AnimationToBind значение AnimationPropertyName
105 Записывает в Binding.FunctionNameToBind значение CustomFunctionName
106 Записывает в Binding.UserTag значение UserTag
108 Вызывает WidgetAnimationBindingObject->WidgetAnimationDelegateBindings.Add(Binding)
```

<a id="sym-1110301"></a>

## UK2Node_WidgetAnimationEvent::HandleVariableRenamed

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 111 · function

```
void UK2Node_WidgetAnimationEvent::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 111–118

```
113 Если (InOldVarName == AnimationPropertyName && InVariableClass->IsChildOf(InBlueprint->GeneratedClass))
115   Вызывает Modify()
116   Записывает в AnimationPropertyName значение InNewVarName
```

<a id="sym-1110302"></a>

## UK2Node_WidgetAnimationEvent::IsCompatibleWithGraph

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 120 · function

```
bool UK2Node_WidgetAnimationEvent::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 120–137

```
123 Объявляет — bool bIsCompatible = false;
126 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
127 Если (Blueprint != nullptr)
129   Записывает в bIsCompatible значение Blueprint->IsA<UWidgetBlueprint>()
132 Объявляет — UEdGraphSchema_K2 const* K2Schema = Cast<UEdGraphSchema_K2>(TargetGraph->GetSchema());
133 Объявляет — bool const bIsConstructionScript = (K2Schema != nullptr) ? K2Schema->IsConstructionScript(TargetGraph) : false;
134 Обновляет bIsCompatible операцией &= с !bIsConstructionScript
136 Возвращает bIsCompatible && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-1110303"></a>

## UK2Node_WidgetAnimationEvent::IsActionFilteredOut

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 139 · function

```
bool UK2Node_WidgetAnimationEvent::IsActionFilteredOut(FBlueprintActionFilter const & Filter)
```

AST · строки 139–156

```
141 Если (Filter.Context.Graphs.Num() > 0)
143   Если (Filter.Context.Blueprints.Num() > 0)
145     Объявляет — UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(Filter.Context.Blueprints[0]);
146     Вызывает check(WidgetBlueprint)
148     Если (SourceWidgetBlueprint == WidgetBlueprint)
150       Возвращает false
155 Возвращает true
```

<a id="sym-1110304"></a>

## UK2Node_WidgetAnimationEvent::GetMenuActions

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 158 · function

```
void UK2Node_WidgetAnimationEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 158–183

```
160 Объявляет — auto CustomizeInputNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, const UWidgetBlueprint* InSourceBlueprint, UWidgetAnimation* Key, EWidgetAnimationEvent InAction) { UK2Node_WidgetAnimationEvent* InputNode = CastChecked<UK2Node_WidgetAnimationEvent>(NewNode); InputNode->Initialize(InSourceBlueprint, Key, InAction); };
166 Объявляет — const UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(ActionRegistrar.GetActionKeyFilter());
167 Если (WidgetBlueprint && ActionRegistrar.IsOpenForRegistration(WidgetBlueprint))
169   Перебор — for (UWidgetAnimation* WidgetAnimation : WidgetBlueprint->Animations)
171     Объявляет — auto Spawner = [&](EWidgetAnimationEvent InAction) { UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass()); check(NodeSpawner != nullptr); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, WidgetBlueprint, WidgetAnimation, InAction); ActionRegistrar.AddBlueprintAction(WidgetBlueprint, NodeSpawner); };
179     Вызывает Spawner(EWidgetAnimationEvent::Started)
180     Вызывает Spawner(EWidgetAnimationEvent::Finished)
```

<a id="sym-1110305"></a>

## UK2Node_WidgetAnimationEvent::GetMenuActions::__anon35f152bd0102

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 161 · function

```
UK2Node_WidgetAnimationEvent::GetMenuActions::__anon35f152bd0102(UEdGraphNode* NewNode, bool bIsTemplateNode, const UWidgetBlueprint* InSourceBlueprint, UWidgetAnimation* Key, EWidgetAnimationEvent InAction)
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — []
162 Объявляет — UK2Node_WidgetAnimationEvent* InputNode = CastChecked<UK2Node_WidgetAnimationEvent>(NewNode);
163 Вызывает InputNode->Initialize(InSourceBlueprint, Key, InAction)
```

<a id="sym-1110306"></a>

## UK2Node_WidgetAnimationEvent::GetMenuActions::__anon35f152bd0202

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 171 · function

```
UK2Node_WidgetAnimationEvent::GetMenuActions::__anon35f152bd0202(EWidgetAnimationEvent InAction)
```

Лямбда AST · строки 171–177

```
171 Захват лямбды — [&]
172 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
173 Вызывает check(NodeSpawner != nullptr)
175 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, WidgetBlueprint, WidgetAnimation, InAction)
176 Вызывает ActionRegistrar.AddBlueprintAction(WidgetBlueprint, NodeSpawner)
```

<a id="sym-1110307"></a>

## UK2Node_WidgetAnimationEvent::GetMenuCategory

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 185 · function

```
FText UK2Node_WidgetAnimationEvent::GetMenuCategory() const
```

AST · строки 185–200

```
187 Объявляет — static TMap<FName, FNodeTextCache> CachedCategories;
189 Объявляет — const FName KeyCategory = TEXT("WidgetAnimations");
190 Объявляет — const FText SubCategoryDisplayName = LOCTEXT("EventsCategory", "Widget Animation Events");
191 Объявляет — FNodeTextCache& NodeTextCache = CachedCategories.FindOrAdd(KeyCategory);
193 Если (NodeTextCache.IsOutOfDate(this))
196   Вызывает NodeTextCache.SetCachedText(FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Input, SubCategoryDisplayName), this)
199 Возвращает NodeTextCache
```

<a id="sym-1110308"></a>

## UK2Node_WidgetAnimationEvent::GetSignature

Source/Editor/UMGEditor/Private/K2Node_WidgetAnimationEvent.cpp, строка 202 · function

```
FBlueprintNodeSignature UK2Node_WidgetAnimationEvent::GetSignature() const
```

AST · строки 202–210

```
204 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
205 Вызывает NodeSignature.AddKeyValue(AnimationPropertyName.ToString())
206 Вызывает NodeSignature.AddKeyValue(UEnum::GetValueAsString(TEXT("UMG.EWidgetAnimationEvent"), Action))
207 Вызывает NodeSignature.AddKeyValue(UserTag.ToString())
209 Возвращает NodeSignature
```

<a id="sym-1110309"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 40 · function

```
bool UE::Editor::ContentBrowser::IsNewStyleEnabled()
```

AST · строки 40–53

```
42 Объявляет — static bool bIsNewStyleEnabled = false;
43 Вызывает UE_CALL_ONCE([&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); bIsNewStyleEnabled = CVar->GetBool(); } })
52 Возвращает bIsNewStyleEnabled
```

<a id="sym-1110310"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon8dce57bc0102

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 44 · function

```
UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon8dce57bc0102()
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — [&]
45 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
47   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
48   Записывает в bIsNewStyleEnabled значение CVar->GetBool()
```

<a id="sym-1110311"></a>

## SLibraryViewItem::GetFavoriteToggleToolTipText

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 56 · function

```
FText SLibraryViewItem::GetFavoriteToggleToolTipText() const
```

AST · строки 56–63

```
58 Если (GetFavoritedState() == ECheckBoxState::Checked)
60   Возвращает LOCTEXT("Unfavorite", "Click to remove this widget from your favorites.")
62 Возвращает LOCTEXT("Favorite", "Click to add this widget to your favorites.")
```

<a id="sym-1110312"></a>

## SLibraryViewItem::GetFavoritedState

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 65 · function

```
ECheckBoxState SLibraryViewItem::GetFavoritedState() const
```

AST · строки 65–75

```
67 Если (WidgetViewModel->IsFavorite())
69   Возвращает ECheckBoxState::Checked
71 Иначе
73   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1110313"></a>

## SLibraryViewItem::OnFavoriteToggled

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 77 · function

```
void SLibraryViewItem::OnFavoriteToggled(ECheckBoxState InNewState)
```

AST · строки 77–89

```
79 Если (InNewState == ECheckBoxState::Checked)
82   Вызывает WidgetViewModel->AddToFavorites()
84 Иначе
87   Вызывает WidgetViewModel->RemoveFromFavorites()
```

<a id="sym-1110314"></a>

## SLibraryViewItem::GetFavoritedStateVisibility

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 91 · function

```
EVisibility SLibraryViewItem::GetFavoritedStateVisibility() const
```

AST · строки 91–94

```
93 Возвращает GetFavoritedState() == ECheckBoxState::Checked || IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1110315"></a>

## SLibraryViewItem::Construct

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 96 · function

```
void SLibraryViewItem::Construct(const FArguments & InArgs,TSharedPtr<FWidgetTemplateViewModel> InWidgetViewModel)
```

AST · строки 96–134

```
98 Записывает в WidgetViewModel значение InWidgetViewModel
100 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTip(WidgetViewModel->Template->GetToolTip()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(this, &SLibraryViewItem::GetFavoriteToggleToolTipText) .IsChecked(this, &SLibraryViewItem::GetFavoritedState) .OnCheckStateChanged(this, &SLibraryViewItem::OnFavoriteToggled) .Style(FAppStyle::Get(), "UMGEditor.Library.FavoriteToggleStyle") .Visibility(this, &SLibraryViewItem::GetFavoritedStateVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(WidgetViewModel->Template->GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InWidgetViewModel->GetName()) .HighlightText(InArgs._HighlightText) ] ]
```

<a id="sym-1110316"></a>

## SLibraryView::ConstructViewOptions

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 136 · function

```
TSharedRef<SWidget> SLibraryView::ConstructViewOptions()
```

AST · строки 136–209

```
138 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
141 Вызывает ViewOptions.BeginSection("AssetViewType", LOCTEXT("ViewTypeHeading", "View Type"))
142 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("TileViewOption", "Tiles"), LOCTEXT("TileViewOptionToolTip", "View assets as tiles in a grid."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLibraryView::SetCurrentViewTypeFromMenu, EAssetViewType::Tile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLibraryView::IsCurrentViewType, EAssetViewType::Tile) ), "TileView", EUserInterfaceActionType::RadioButton )
155 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ListViewOption", "List"), LOCTEXT("ListViewOptionToolTip", "View assets in a list with thumbnails."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLibraryView::SetCurrentViewTypeFromMenu, EAssetViewType::List), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLibraryView::IsCurrentViewType, EAssetViewType::List) ), "ListView", EUserInterfaceActionType::RadioButton )
167 Вызывает ViewOptions.EndSection()
171 Вызывает ViewOptions.BeginSection("AssetThumbnails", LOCTEXT("ThumbnailsHeading", "Thumbnails"))
173 Объявляет — auto CreateThumbnailSizeSubMenu = [this](FMenuBuilder& SubMenu) { for (int32 EnumValue = (int32)EThumbnailSize::Tiny; EnumValue < (int32)EThumbnailSize::MAX; ++EnumValue) { if (UE::Editor::ContentBrowser::IsNewStyleEnabled()) { if ((EThumbnailSize)EnumValue == EThumbnailSize::XLarge) { continue; } } SubMenu.AddMenuEntry( SAssetView::ThumbnailSizeToDisplayName((EThumbnailSize)EnumValue), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLibraryView::OnThumbnailSizeChanged, (EThumbnailSize)EnumValue), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLibraryView::IsThumbnailSizeChecked, (EThumbnailSize)EnumValue) ), NAME_None, EUserInterfaceActionType::RadioButton ); } };
200 Вызывает ViewOptions.AddSubMenu( LOCTEXT("ThumbnailSize", "Thumbnail Size"), LOCTEXT("ThumbnailSizeToolTip", "Adjust the size of thumbnails."), FNewMenuDelegate::CreateLambda(CreateThumbnailSizeSubMenu) )
205 Вызывает ViewOptions.EndSection()
208 Возвращает ViewOptions.MakeWidget()
```

<a id="sym-1110317"></a>

## SLibraryView::ConstructViewOptions::__anon8dce57bc0202

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 174 · function

```
SLibraryView::ConstructViewOptions::__anon8dce57bc0202(FMenuBuilder& SubMenu)
```

Лямбда AST · строки 174–198

```
173 Захват лямбды — [this]
175 Цикл — for (int32 EnumValue = (int32)EThumbnailSize::Tiny; EnumValue < (int32)EThumbnailSize::MAX; ++EnumValue)
177   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
179     Если ((EThumbnailSize)EnumValue == EThumbnailSize::XLarge)
181       Переходит к следующей итерации — continue;
185   Вызывает SubMenu.AddMenuEntry( SAssetView::ThumbnailSizeToDisplayName((EThumbnailSize)EnumValue), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLibraryView::OnThumbnailSizeChanged, (EThumbnailSize)EnumValue), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLibraryView::IsThumbnailSizeChecked, (EThumbnailSize)EnumValue) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1110318"></a>

## SLibraryView::Construct

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 211 · function

```
void SLibraryView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 211–306

```
213 Записывает в BlueprintEditor значение InBlueprintEditor
215 Объявляет — UBlueprint* BP = InBlueprintEditor->GetBlueprintObj();
216 Записывает в LibraryViewModel значение InBlueprintEditor->GetLibraryViewModel()
219 Вызывает LibraryViewModel->OnUpdating.AddRaw(this, &SLibraryView::OnViewModelUpdating)
220 Вызывает LibraryViewModel->OnUpdated.AddRaw(this, &SLibraryView::OnViewModelUpdated)
222 Записывает в WidgetFilter значение MakeShared<WidgetViewModelDelegateFilter>( WidgetViewModelDelegateFilter::FPredicate::CreateSP(this, &SLibraryView::HandleFilterWidgetView))
225 Записывает в FilterHandler значение MakeShared<LibraryFilterHandler>()
226 Вызывает FilterHandler->SetFilter(WidgetFilter.Get())
227 Вызывает FilterHandler->SetRootItems(&(LibraryViewModel->GetWidgetViewModels()), &TreeWidgetViewModels)
228 Вызывает FilterHandler->SetGetChildrenDelegate(LibraryFilterHandler::FOnGetChildren::CreateRaw(this, &SLibraryView::OnGetChildren))
230 Вызывает SAssignNew(WidgetTemplatesView, STreeView< TSharedPtr<FWidgetViewModel> >) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SLibraryView::OnGenerateWidgetTemplateLibrary) .OnGetChildren(FilterHandler.ToSharedRef(), &LibraryFilterHandler::OnGetFilteredChildren) .OnMouseButtonClick(this, &SLibraryView::WidgetLibrary_OnClick) .TreeItemsSource(&TreeWidgetViewModels)
237 Вызывает FilterHandler->SetTreeView(WidgetTemplatesView.Get())
239 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("SearchTemplates", "Search Library")) .OnTextChanged(this, &SLibraryView::OnSearchChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .ContentPadding(0.0f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] .MenuContent() [ ConstructViewOptions() ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0.0f) [ SNew(SScrollBox) .ScrollBarPadding(FMargin(2.0f, 0.0f)) +SScrollBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0.0f) [ WidgetTemplatesView.ToSharedRef() ] ] ] ] ]
300 Записывает в bRefreshRequested значение true
301 Записывает в LastViewType значение EAssetViewType::Type::Tile
302 Записывает в LastThumbnailSize значение EThumbnailSize::Small
304 Вызывает LibraryViewModel->Update()
305 Вызывает LoadItemExpansion()
```

<a id="sym-1110319"></a>

## SLibraryView::~SLibraryView

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 308 · function

```
SLibraryView::~SLibraryView()
```

AST · строки 308–323

```
311 Вызывает LibraryViewModel->OnUpdating.RemoveAll(this)
312 Вызывает LibraryViewModel->OnUpdated.RemoveAll(this)
316 Если (FilterHandler->GetIsEnabled())
318   Вызывает FilterHandler->SetIsEnabled(false)
319   Вызывает FilterHandler->RefreshAndFilterTree()
322 Вызывает SaveItemExpansion()
```

<a id="sym-1110320"></a>

## SLibraryView::OnSearchChanged

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 325 · function

```
void SLibraryView::OnSearchChanged(const FText & InFilterText)
```

AST · строки 325–330

```
327 Записывает в bRefreshRequested значение true
328 Вызывает FilterHandler->SetIsEnabled(!InFilterText.IsEmpty())
329 Вызывает LibraryViewModel->SetSearchText(InFilterText)
```

<a id="sym-1110321"></a>

## SLibraryView::LoadItemExpansion

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 332 · function

```
void SLibraryView::LoadItemExpansion()
```

AST · строки 332–343

```
335 Перебор — for ( TSharedPtr<FWidgetViewModel>& ViewModel : LibraryViewModel->GetWidgetViewModels())
337   Объявляет — bool IsExpanded;
338   Если ( GConfig->GetBool(TEXT("WidgetTemplatesExpanded"), *ViewModel->GetName().ToString(), IsExpanded, GEditorPerProjectIni) && IsExpanded )
340     Вызывает WidgetTemplatesView->SetItemExpansion(ViewModel, true)
```

<a id="sym-1110322"></a>

## SLibraryView::SaveItemExpansion

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 345 · function

```
void SLibraryView::SaveItemExpansion()
```

AST · строки 345–353

```
348 Перебор — for ( TSharedPtr<FWidgetViewModel>& ViewModel : LibraryViewModel->GetWidgetViewModels() )
350   Объявляет — const bool IsExpanded = WidgetTemplatesView->IsItemExpanded(ViewModel);
351   Вызывает GConfig->SetBool(TEXT("WidgetTemplatesExpanded"), *ViewModel->GetName().ToString(), IsExpanded, GEditorPerProjectIni)
```

<a id="sym-1110323"></a>

## SLibraryView::HandleFilterWidgetView

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 355 · function

```
bool SLibraryView::HandleFilterWidgetView(TSharedPtr<FWidgetViewModel> WidgetViewModel)
```

Возвращает результат WidgetViewModel->HasFilteredChildTemplates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает WidgetViewModel->HasFilteredChildTemplates()
```

<a id="sym-1110324"></a>

## SLibraryView::SetCurrentViewTypeFromMenu

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 360 · function

```
void SLibraryView::SetCurrentViewTypeFromMenu(EAssetViewType::Type ViewType)
```

AST · строки 360–369

```
362 Записывает в LastViewType значение ViewType
364 Перебор — for (TSharedPtr<FWidgetViewModel>& ViewModel : LibraryViewModel->GetWidgetTemplateListViewModels())
366   Объявляет — TSharedPtr<FWidgetTemplateListViewModel> TemplateListViewModel = StaticCastSharedPtr<FWidgetTemplateListViewModel>(ViewModel);
367   Вызывает TemplateListViewModel->SetViewType(ViewType)
```

<a id="sym-1110325"></a>

## SLibraryView::IsCurrentViewType

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 371 · function

```
bool SLibraryView::IsCurrentViewType(EAssetViewType::Type ViewType)
```

Результат определяет оператор == для левого операнда LastViewType и правого операнда ViewType.

AST · строки 371–374

```
373 Возвращает LastViewType == ViewType
```

<a id="sym-1110326"></a>

## SLibraryView::OnThumbnailSizeChanged

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 376 · function

```
void SLibraryView::OnThumbnailSizeChanged(EThumbnailSize ThumbnailSize)
```

AST · строки 376–385

```
378 Записывает в LastThumbnailSize значение ThumbnailSize
380 Перебор — for (TSharedPtr<FWidgetViewModel>& ViewModel : LibraryViewModel->GetWidgetTemplateListViewModels())
382   Объявляет — TSharedPtr<FWidgetTemplateListViewModel> TemplateListViewModel = StaticCastSharedPtr<FWidgetTemplateListViewModel>(ViewModel);
383   Вызывает TemplateListViewModel->SetThumbnailSize(ThumbnailSize)
```

<a id="sym-1110327"></a>

## SLibraryView::IsThumbnailSizeChecked

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 387 · function

```
bool SLibraryView::IsThumbnailSizeChecked(EThumbnailSize ThumbnailSize)
```

Результат определяет оператор == для левого операнда LastThumbnailSize и правого операнда ThumbnailSize.

AST · строки 387–390

```
389 Возвращает LastThumbnailSize == ThumbnailSize
```

<a id="sym-1110328"></a>

## SLibraryView::OnGetChildren

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 392 · function

```
void SLibraryView::OnGetChildren(TSharedPtr<FWidgetViewModel> Item,TArray<TSharedPtr<FWidgetViewModel>> & Children)
```

Возвращает результат Item->GetChildren с аргументами Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает Item->GetChildren(Children)
```

<a id="sym-1110329"></a>

## SLibraryView::OnGenerateWidgetTemplateLibrary

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 397 · function

```
TSharedRef<ITableRow> SLibraryView::OnGenerateWidgetTemplateLibrary(TSharedPtr<FWidgetViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат Item->BuildRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает Item->BuildRow(OwnerTable)
```

<a id="sym-1110330"></a>

## SLibraryView::OnViewModelUpdating

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 402 · function

```
void SLibraryView::OnViewModelUpdating()
```

Передаёт управление WidgetTemplatesView->GetExpandedItems с аргументами ExpandedItems. Сам вызов записан как отдельная инструкция.

AST · строки 402–406

```
405 Вызывает WidgetTemplatesView->GetExpandedItems(ExpandedItems)
```

<a id="sym-1110331"></a>

## SLibraryView::OnViewModelUpdated

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 408 · function

```
void SLibraryView::OnViewModelUpdated()
```

AST · строки 408–424

```
410 Записывает в bRefreshRequested значение true
413 Перебор — for (TSharedPtr<FWidgetViewModel>& ExpandedItem : ExpandedItems)
415   Перебор — for (TSharedPtr<FWidgetViewModel>& ViewModel : LibraryViewModel->GetWidgetViewModels())
417     Если (ViewModel->GetName().EqualTo(ExpandedItem->GetName()) || ViewModel->ShouldForceExpansion())
419       Вызывает WidgetTemplatesView->SetItemExpansion(ViewModel, true)
423 Вызывает ExpandedItems.Reset()
```

<a id="sym-1110332"></a>

## SLibraryView::Tick

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 426 · function

```
void SLibraryView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 426–433

```
428 Если (bRefreshRequested)
430   Записывает в bRefreshRequested значение false
431   Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1110333"></a>

## SLibraryView::WidgetLibrary_OnClick

Source/Editor/UMGEditor/Private/Library/SLibraryView.cpp, строка 435 · function

```
void SLibraryView::WidgetLibrary_OnClick(TSharedPtr<FWidgetViewModel> SelectedItem)
```

AST · строки 435–454

```
437 Если (!SelectedItem.IsValid())
439   Завершает вызов без значения
443 Если (SelectedItem->IsCategory())
445   Если (TSharedPtr<FWidgetHeaderViewModel> CategoryHeader = StaticCastSharedPtr<FWidgetHeaderViewModel>(SelectedItem))
447     Если (TSharedPtr<ITableRow> TableRow = WidgetTemplatesView->WidgetFromItem(CategoryHeader))
449       Вызывает TableRow->ToggleExpansion()
452   Завершает вызов без значения
```

<a id="sym-1110334"></a>

## SLibraryViewItem::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 26 · function

```
SLibraryViewItem::SLATE_BEGIN_ARGS(SLibraryViewItem)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1110335"></a>

## SLibraryViewItem::SLATE_ATTRIBUTE

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 29 · prototype

```
SLibraryViewItem::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current text to highlight
```

<a id="sym-1110336"></a>

## SLibraryViewItem::GetFavoriteToggleToolTipText

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 46 · prototype

```
FText SLibraryViewItem::GetFavoriteToggleToolTipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110311)

Комментарий исходника

```
Retrieves tooltip that describes the current favorited state 

@return Text describing what this toggle will do when you click on it.
```

<a id="sym-1110337"></a>

## SLibraryViewItem::GetFavoritedState

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 54 · prototype

```
ECheckBoxState SLibraryViewItem::GetFavoritedState() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110312)

Комментарий исходника

```
Checks on the associated action's favorite state, and returns a
corresponding checkbox state to match.

@return ECheckBoxState::Checked if the associated action is already favorited, ECheckBoxState::Unchecked if not.
```

<a id="sym-1110338"></a>

## SLibraryViewItem::OnFavoriteToggled

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 62 · prototype

```
void SLibraryViewItem::OnFavoriteToggled(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110313)

Комментарий исходника

```
Triggers when the user clicks this toggle, adds or removes the associated
action to the user's favorites.

@param  InNewState	The new state that the user set the checkbox to.
```

<a id="sym-1110339"></a>

## SLibraryViewItem::GetFavoritedStateVisibility

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 64 · prototype

```
EVisibility SLibraryViewItem::GetFavoritedStateVisibility() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110314)

<a id="sym-1110340"></a>

## SLibraryView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 77 · function

```
SLibraryView::SLATE_BEGIN_ARGS(SLibraryView)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1110341"></a>

## SLibraryView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 78 · prototype

```
SLibraryView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1110342"></a>

## SLibraryView::~SLibraryView

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 81 · prototype

```
SLibraryView::~SLibraryView()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110319)

<a id="sym-1110343"></a>

## SLibraryView::Tick

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 83 · prototype

```
void SLibraryView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110332)

<a id="sym-1110344"></a>

## SLibraryView::WidgetLibrary_OnClick

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 86 · prototype

```
void SLibraryView::WidgetLibrary_OnClick(TSharedPtr<FWidgetViewModel> SelectedItem)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110333)

Комментарий исходника

```
On item clicked in palette view
```

<a id="sym-1110345"></a>

## SLibraryView::ConstructViewOptions

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 91 · prototype

```
TSharedRef<SWidget> SLibraryView::ConstructViewOptions()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110316)

Комментарий исходника

```
Builds settings menu.
```

<a id="sym-1110346"></a>

## SLibraryView::OnGetChildren

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 93 · prototype

```
void SLibraryView::OnGetChildren(TSharedPtr<FWidgetViewModel> Item,TArray<TSharedPtr<FWidgetViewModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110328)

<a id="sym-1110347"></a>

## SLibraryView::OnGenerateWidgetTemplateLibrary

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 94 · prototype

```
TSharedRef<ITableRow> SLibraryView::OnGenerateWidgetTemplateLibrary(TSharedPtr<FWidgetViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110329)

<a id="sym-1110348"></a>

## SLibraryView::OnSearchChanged

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 97 · prototype

```
void SLibraryView::OnSearchChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110320)

Комментарий исходника

```
Called when the filter text is changed.
```

<a id="sym-1110349"></a>

## SLibraryView::OnViewModelUpdating

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 99 · prototype

```
void SLibraryView::OnViewModelUpdating()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110330)

<a id="sym-1110350"></a>

## SLibraryView::OnViewModelUpdated

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 100 · prototype

```
void SLibraryView::OnViewModelUpdated()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110331)

<a id="sym-1110351"></a>

## SLibraryView::LoadItemExpansion

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 104 · prototype

```
void SLibraryView::LoadItemExpansion()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110321)

Комментарий исходника

```
Load the expansion state for the TreeView
```

<a id="sym-1110352"></a>

## SLibraryView::SaveItemExpansion

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 107 · prototype

```
void SLibraryView::SaveItemExpansion()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110322)

Комментарий исходника

```
Save the expansion state for the TreeView
```

<a id="sym-1110353"></a>

## SLibraryView::HandleFilterWidgetView

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 110 · prototype

```
bool SLibraryView::HandleFilterWidgetView(TSharedPtr<FWidgetViewModel> WidgetViewModel)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110323)

Комментарий исходника

```
Callback to determine if a particular library view passes filtering
```

<a id="sym-1110354"></a>

## SLibraryView::SetCurrentViewTypeFromMenu

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 113 · prototype

```
void SLibraryView::SetCurrentViewTypeFromMenu(EAssetViewType::Type ViewType)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110324)

Комментарий исходника

```
Callback to set library asset view type
```

<a id="sym-1110355"></a>

## SLibraryView::IsCurrentViewType

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 116 · prototype

```
bool SLibraryView::IsCurrentViewType(EAssetViewType::Type ViewType)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110325)

Комментарий исходника

```
Callback to determine library asset view type
```

<a id="sym-1110356"></a>

## SLibraryView::OnThumbnailSizeChanged

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 119 · prototype

```
void SLibraryView::OnThumbnailSizeChanged(EThumbnailSize InThumbnailSize)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110326)

Комментарий исходника

```
Callback to set library asset thumbnail size
```

<a id="sym-1110357"></a>

## SLibraryView::IsThumbnailSizeChecked

Source/Editor/UMGEditor/Private/Library/SLibraryView.h, строка 122 · prototype

```
bool SLibraryView::IsThumbnailSizeChecked(EThumbnailSize InThumbnailSize)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110327)

Комментарий исходника

```
Callback to determine library asset thumbnail size
```

<a id="sym-1110358"></a>

## FLibraryViewModel::BuildWidgetTemplateCategory

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 33 · function

```
void FLibraryViewModel::BuildWidgetTemplateCategory(FString & Category,TArray<TSharedPtr<FWidgetTemplate>> & Templates,TArray<FString> & FavoritesList)
```

AST · строки 33–49

```
36 Вызывает FavoritesList.Empty()
38 Объявляет — TSharedPtr<FWidgetHeaderViewModel> Header = MakeShareable(new FWidgetHeaderViewModel());
39 Записывает в Header->GroupName значение FText::FromString(Category)
41 Объявляет — TSharedPtr<FWidgetTemplateListViewModel> TemplateViewModel = MakeShared<FWidgetTemplateListViewModel>();
42 Вызывает TemplateViewModel->ConstructListView(Templates)
43 Вызывает Header->Children.Add(TemplateViewModel)
44 Вызывает WidgetTemplateListViewModels.Add(TemplateViewModel)
46 Вызывает Header->Children.Sort([](const TSharedPtr<FWidgetViewModel>& L, const TSharedPtr<FWidgetViewModel>& R) { return R->GetName().CompareTo(L->GetName()) > 0; })
48 Вызывает AddHeader(Header)
```

<a id="sym-1110359"></a>

## FLibraryViewModel::BuildWidgetTemplateCategory::__anon8667e2cd0102

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 46 · function

```
FLibraryViewModel::BuildWidgetTemplateCategory::__anon8667e2cd0102(const TSharedPtr<FWidgetViewModel>& L, const TSharedPtr<FWidgetViewModel>& R)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает R->GetName().CompareTo(L->GetName()) > 0
```

<a id="sym-1110360"></a>

## FLibraryViewModel::SetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 51 · function

```
void FLibraryViewModel::SetSearchText(const FText & InSearchText)
```

AST · строки 51–60

```
53 Вызывает FWidgetCatalogViewModel::SetSearchText(InSearchText)
55 Перебор — for (TSharedPtr<FWidgetViewModel>& WidgetTemplateListViewModel : WidgetTemplateListViewModels)
57   Объявляет — TSharedPtr<FWidgetTemplateListViewModel> WidgetLibrary = StaticCastSharedPtr<FWidgetTemplateListViewModel>(WidgetTemplateListViewModel);
58   Вызывает WidgetLibrary->SetSearchText(InSearchText)
```

<a id="sym-1110361"></a>

## FLibraryViewModel::BuildWidgetList

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 62 · function

```
void FLibraryViewModel::BuildWidgetList()
```

AST · строки 62–66

```
64 Вызывает WidgetTemplateListViewModels.Reset()
65 Вызывает FWidgetCatalogViewModel::BuildWidgetList()
```

<a id="sym-1110362"></a>

## FWidgetTemplateListViewModel::FWidgetTemplateListViewModel

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 68 · function

```
FWidgetTemplateListViewModel::FWidgetTemplateListViewModel()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1110363"></a>

## FWidgetTemplateListViewModel::ConstructListView

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 72 · function

```
void FWidgetTemplateListViewModel::ConstructListView(TArray<TSharedPtr<FWidgetTemplate>> InTemplates)
```

AST · строки 72–144

```
74 Записывает в Templates значение InTemplates
76 Если (!TemplatesFilter)
78   Записывает в NumAssets значение 0
79   Записывает в NumClasses значение 0
82   Объявляет — bool bHasFilters = false;
83   Объявляет — TStringBuilder<2048> FilterString;
84   Перебор — for (TSharedPtr<FWidgetTemplate> Template : Templates)
86     Если (TSharedPtr<FWidgetTemplateClass> TemplateClass = StaticCastSharedPtr<FWidgetTemplateClass>(Template))
88       Объявляет — FString TemplateString;
89       Объявляет — FString TemplatePath;
91       Если (TemplateClass->GetWidgetAssetData().IsValid())
93         Записывает в TemplateString значение TemplateClass->GetWidgetAssetData().AssetName.ToString()
94         Операция — NumAssets++
96       Иначе
96         Если (UClass* WidgetClass = TemplateClass->GetWidgetClass().Get())
98           Записывает в TemplateString значение WidgetClass->GetFName().ToString()
99           Операция — NumClasses++
102       Если (!TemplateString.IsEmpty())
104         Вызывает TemplateString.RemoveFromEnd(TEXT("_C"))
105         Обновляет FilterString операцией += с bHasFilters ? "|+" : "+"
106         Обновляет FilterString операцией += с TemplateString
107         Записывает в bHasFilters значение false
113   Записывает в LibraryContentSources значение MakeShared<FAssetViewContentSources>(FName(TEXT("/UMGWidgetTemplateListViewModel")))
115   Записывает в LibraryContentSources->bIncludeVirtualPaths значение false
117   Вызывает LibraryContentSources->OnEnumerateCustomSourceItemDatas.BindSP(this, &FWidgetTemplateListViewModel::EnumerateCustomSourceItemDatas)
119   Записывает в CachedLowercaseWidgetFilter значение FString(FilterString.ToString()).ToLower()
121   Записывает в SearchFilter значение MakeShared<FAssetTextFilter>()
123   Записывает в TemplatesFilter значение MakeShared<FAssetFilterCollectionType>()
126 Если (!AssetViewPtr)
128   Записывает в AssetViewPtr значение SNew(SAssetView) .InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAssets | EContentBrowserItemCategoryFilter::IncludeClasses) .InitialContentSources(*LibraryContentSources) .InitialThumbnailSize(EThumbnailSize::Small) .FrontendFilters(TemplatesFilter) .TextFilter(SearchFilter) .ForceShowEngineContent(true) .ForceShowPluginContent(true) .ForceHideScrollbar(true) .ShowTypeInTileView(false) .ShowViewOptions(false) .HighlightedText(this, &FWidgetTemplateListViewModel::GetSearchText)
143 Вызывает AssetViewPtr->RequestSlowFullListRefresh()
```

<a id="sym-1110364"></a>

## FWidgetTemplateListViewModel::EnumerateCustomSourceItemDatas

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 146 · function

```
bool FWidgetTemplateListViewModel::EnumerateCustomSourceItemDatas(TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 146–188

```
148 Вызывает SourceItemPaths.Reset()
149 Вызывает SourceItemPaths.Reserve(NumAssets)
151 Объявляет — TArray<UObject*> ClassObjects;
152 Вызывает ClassObjects.Reserve(NumClasses)
154 Перебор — for (TSharedPtr<FWidgetTemplate> Template : Templates)
156   Если (TSharedPtr<FWidgetTemplateClass> TemplateClass = StaticCastSharedPtr<FWidgetTemplateClass>(Template))
158     Если (TemplateClass->GetWidgetAssetData().IsValid())
160       Вызывает SourceItemPaths.Add(FContentBrowserItemPath(TemplateClass->GetWidgetAssetData().PackageName, EContentBrowserPathType::Internal))
162     Иначе
162       Если (UClass* WidgetClass = TemplateClass->GetWidgetClass().Get())
164         Вызывает ClassObjects.Add(WidgetClass)
169 Объявляет — UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
171 Если (!SourceItemPaths.IsEmpty())
173   Если (!ContentBrowserDataSubsystem->EnumerateItemsAtPaths(SourceItemPaths, EContentBrowserItemTypeFilter::IncludeFiles, InCallback))
175     Возвращает false
179 Если (!ClassObjects.IsEmpty())
181   Если (!ContentBrowserDataSubsystem->EnumerateItemsForObjects(ClassObjects, InCallback))
183     Возвращает false
187 Возвращает true
```

<a id="sym-1110365"></a>

## FWidgetTemplateListViewModel::GetName

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 190 · function

```
FText FWidgetTemplateListViewModel::GetName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FText()
```

<a id="sym-1110366"></a>

## FWidgetTemplateListViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 195 · function

```
bool FWidgetTemplateListViewModel::IsTemplate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–198

```
197 Возвращает false
```

<a id="sym-1110367"></a>

## FWidgetTemplateListViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 200 · function

```
void FWidgetTemplateListViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1110368"></a>

## FWidgetTemplateListViewModel::HasFilteredChildTemplates

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 204 · function

```
bool FWidgetTemplateListViewModel::HasFilteredChildTemplates() const
```

AST · строки 204–208

```
206 Объявляет — FText SearchText = SearchFilter->GetRawFilterText();
207 Возвращает SearchText.IsEmpty() || CachedLowercaseWidgetFilter.Contains(SearchText.ToString().ToLower())
```

<a id="sym-1110369"></a>

## FWidgetTemplateListViewModel::BuildRow

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 210 · function

```
TSharedRef<ITableRow> FWidgetTemplateListViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 210–220

```
212 Возвращает SNew(STableRow<TSharedPtr<FWidgetViewModel>>, OwnerTable) .Padding(2.0f) .ShowSelection(false) .ShowWires(false) .Style(FAppStyle::Get(), "UMGEditor.LibraryView") [ AssetViewPtr.ToSharedRef() ]
```

<a id="sym-1110370"></a>

## FWidgetTemplateListViewModel::SetViewType

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 222 · function

```
void FWidgetTemplateListViewModel::SetViewType(EAssetViewType::Type ViewType)
```

AST · строки 222–228

```
224 Если (AssetViewPtr)
226   Вызывает AssetViewPtr->SetCurrentViewType(ViewType)
```

<a id="sym-1110371"></a>

## FWidgetTemplateListViewModel::SetThumbnailSize

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 230 · function

```
void FWidgetTemplateListViewModel::SetThumbnailSize(EThumbnailSize ThumbnailSize)
```

AST · строки 230–236

```
232 Если (AssetViewPtr)
234   Вызывает AssetViewPtr->SetCurrentThumbnailSize(ThumbnailSize)
```

<a id="sym-1110372"></a>

## FWidgetTemplateListViewModel::SetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 238 · function

```
void FWidgetTemplateListViewModel::SetSearchText(const FText & InSearchText)
```

AST · строки 238–246

```
240 Если (SearchFilter && AssetViewPtr)
242   Вызывает SearchFilter->SetRawFilterText(InSearchText)
244   Вызывает AssetViewPtr->SetUserSearching(!InSearchText.IsEmpty())
```

<a id="sym-1110373"></a>

## FWidgetTemplateListViewModel::GetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.cpp, строка 248 · function

```
FText FWidgetTemplateListViewModel::GetSearchText() const
```

AST · строки 248–256

```
250 Если (SearchFilter)
252   Возвращает SearchFilter->GetRawFilterText()
255 Возвращает FText::GetEmpty()
```

<a id="sym-1110374"></a>

## FWidgetTemplateListViewModel::FWidgetTemplateListViewModel

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 23 · prototype

```
FWidgetTemplateListViewModel::FWidgetTemplateListViewModel()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110362)

<a id="sym-1110375"></a>

## FWidgetTemplateListViewModel::ConstructListView

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 26 · prototype

```
void FWidgetTemplateListViewModel::ConstructListView(TArray<TSharedPtr<FWidgetTemplate>> InTemplates)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110363)

Комментарий исходника

```
Builds list view for given templates
```

<a id="sym-1110376"></a>

## FWidgetTemplateListViewModel::GetName

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 29 · prototype

```
FText FWidgetTemplateListViewModel::GetName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110365)

Комментарий исходника

```
~ Begin FWidgetViewModel Interface
```

<a id="sym-1110377"></a>

## FWidgetTemplateListViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 30 · prototype

```
bool FWidgetTemplateListViewModel::IsTemplate() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110366)

<a id="sym-1110378"></a>

## FWidgetTemplateListViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 31 · prototype

```
void FWidgetTemplateListViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110367)

<a id="sym-1110379"></a>

## FWidgetTemplateListViewModel::HasFilteredChildTemplates

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 32 · prototype

```
bool FWidgetTemplateListViewModel::HasFilteredChildTemplates() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110368)

<a id="sym-1110380"></a>

## FWidgetTemplateListViewModel::BuildRow

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 33 · prototype

```
TSharedRef<ITableRow> FWidgetTemplateListViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110369)

<a id="sym-1110381"></a>

## FWidgetTemplateListViewModel::SetViewType

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 36 · prototype

```
void FWidgetTemplateListViewModel::SetViewType(EAssetViewType::Type ViewType)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110370)

<a id="sym-1110382"></a>

## FWidgetTemplateListViewModel::SetThumbnailSize

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 38 · prototype

```
void FWidgetTemplateListViewModel::SetThumbnailSize(EThumbnailSize ThumbnailSize)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110371)

<a id="sym-1110383"></a>

## FWidgetTemplateListViewModel::SetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 40 · prototype

```
void FWidgetTemplateListViewModel::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110372)

<a id="sym-1110384"></a>

## FWidgetTemplateListViewModel::GetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 41 · prototype

```
FText FWidgetTemplateListViewModel::GetSearchText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110373)

<a id="sym-1110385"></a>

## FWidgetTemplateListViewModel::EnumerateCustomSourceItemDatas

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 47 · prototype

```
bool FWidgetTemplateListViewModel::EnumerateCustomSourceItemDatas(TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110364)

<a id="sym-1110386"></a>

## FLibraryViewModel::FLibraryViewModel

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 74 · function

```
FLibraryViewModel::FLibraryViewModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 74–74

```
74 Инициализирует — : FWidgetCatalogViewModel(InBlueprintEditor)
74 Пустое тело функции.
```

<a id="sym-1110387"></a>

## FLibraryViewModel::BuildWidgetTemplateCategory

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 77 · prototype

```
void FLibraryViewModel::BuildWidgetTemplateCategory(FString & Category,TArray<TSharedPtr<FWidgetTemplate>> & Templates,TArray<FString> & FavoritesList)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110358)

Комментарий исходника

```
~ Begin FWidgetCatalogViewModel Interface
```

<a id="sym-1110388"></a>

## FLibraryViewModel::SetSearchText

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 78 · prototype

```
void FLibraryViewModel::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110360)

<a id="sym-1110389"></a>

## FLibraryViewModel::GetWidgetTemplateListViewModels

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 81 · function

```
ViewModelsArray & FLibraryViewModel::GetWidgetTemplateListViewModels()
```

Границы Ctags · строки 81–81

```
81 Возвращает WidgetTemplateListViewModels
```

<a id="sym-1110390"></a>

## FLibraryViewModel::BuildWidgetList

Source/Editor/UMGEditor/Private/Library/SLibraryViewModel.h, строка 85 · prototype

```
void FLibraryViewModel::BuildWidgetList()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110361)

Комментарий исходника

```
~ Begin FWidgetCatalogViewModel Interface
```

<a id="sym-1110391"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::FNavigationExtensionFactory

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 46 · prototype

```
WidgetDesignerNavigation::FNavigationExtensionFactory::FNavigationExtensionFactory()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110392"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::~FNavigationExtensionFactory

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 47 · prototype

```
WidgetDesignerNavigation::FNavigationExtensionFactory::~FNavigationExtensionFactory()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110393"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::CreateDesignerExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 49 · function

```
TSharedRef<FDesignerExtension> WidgetDesignerNavigation::FNavigationExtensionFactory::CreateDesignerExtension() const
```

AST · строки 49–52

```
51 Возвращает StaticCastSharedRef<FDesignerExtension>(MakeShared<FNavigationExtension>())
```

<a id="sym-1110394"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::PreviewContentChanged

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 54 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::PreviewContentChanged(const TSharedRef<FNavigationExtension> Extension,TSharedRef<SWidget> NewContent)
```

AST · строки 54–64

```
56 Объявляет — int32 FoundIndex = IndexOfItem(Extension);
57 Если (Items.IsValidIndex(FoundIndex))
59   Если (Items[FoundIndex].WidgetDesigner)
61     Вызывает Items[FoundIndex].WidgetDesigner->HandleWidgetPreviewUpdated(NewContent)
```

<a id="sym-1110395"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::Paint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 66 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::Paint(const TSharedRef<const FNavigationExtension> Extension,IUMGDesigner * Designer,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 66–76

```
68 Объявляет — int32 FoundIndex = IndexOfItem(Extension);
69 Если (Items.IsValidIndex(FoundIndex))
71   Если (Items[FoundIndex].WidgetDesigner)
73     Вызывает Items[FoundIndex].WidgetDesigner->HandlePaint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1110396"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::AddExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 78 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::AddExtension(UWidgetBlueprint * WidgetBlueprint,TSharedRef<FNavigationExtension> Extension)
```

AST · строки 78–87

```
80 Объявляет — int32 FoundIndex = IndexOfItem(WidgetBlueprint);
81 Если (!Items.IsValidIndex(FoundIndex))
83   Записывает в FoundIndex значение Items.AddDefaulted()
84   Записывает в Items[FoundIndex].WidgetBlueprint значение WidgetBlueprint
86 Записывает в Items[FoundIndex].Extension значение Extension
```

<a id="sym-1110397"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::RemoveExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 89 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::RemoveExtension(TSharedRef<FNavigationExtension> Extension)
```

AST · строки 89–103

```
91 Объявляет — int32 FoundIndex = IndexOfItem(Extension);
92 Если (Items.IsValidIndex(FoundIndex))
94   Если (Items[FoundIndex].WidgetDesigner)
96     Вызывает Items[FoundIndex].Extension.Reset()
98   Иначе
100     Вызывает Items.RemoveAtSwap(FoundIndex)
```

<a id="sym-1110398"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::AddDesigner

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 105 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::AddDesigner(UWidgetBlueprint * WidgetBlueprint,SWidgetDesignerNavigation * WidgetDesigner)
```

AST · строки 105–114

```
107 Объявляет — int32 FoundIndex = IndexOfItem(WidgetBlueprint);
108 Если (!Items.IsValidIndex(FoundIndex))
110   Записывает в FoundIndex значение Items.AddDefaulted()
111   Записывает в Items[FoundIndex].WidgetBlueprint значение WidgetBlueprint
113 Записывает в Items[FoundIndex].WidgetDesigner значение WidgetDesigner
```

<a id="sym-1110399"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::RemoveDesigner

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 116 · function

```
void WidgetDesignerNavigation::FNavigationExtensionFactory::RemoveDesigner(SWidgetDesignerNavigation * WidgetDesigner)
```

AST · строки 116–130

```
118 Объявляет — int32 FoundIndex = IndexOfItem(WidgetDesigner);
119 Если (Items.IsValidIndex(FoundIndex))
121   Если (Items[FoundIndex].Extension.IsValid())
123     Записывает в Items[FoundIndex].WidgetDesigner значение nullptr
125   Иначе
127     Вызывает Items.RemoveAtSwap(FoundIndex)
```

<a id="sym-1110400"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 140 · function

```
int32 WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 140–143

```
142 Возвращает Items.IndexOfByPredicate([WidgetBlueprint](const FItem& Item) { return Item.WidgetBlueprint == WidgetBlueprint; })
```

<a id="sym-1110401"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0102

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 142 · function

```
WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0102(const FItem& Item)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [WidgetBlueprint]
142 Возвращает Item.WidgetBlueprint == WidgetBlueprint
```

<a id="sym-1110402"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 145 · function

```
int32 WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem(const TSharedRef<const FNavigationExtension> & Extension) const
```

AST · строки 145–148

```
147 Возвращает Items.IndexOfByPredicate([Extension](const FItem& Item) { return Item.Extension == Extension; })
```

<a id="sym-1110403"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0202

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 147 · function

```
WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0202(const FItem& Item)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [Extension]
147 Возвращает Item.Extension == Extension
```

<a id="sym-1110404"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 150 · function

```
int32 WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem(const SWidgetDesignerNavigation * Designer) const
```

AST · строки 150–153

```
152 Возвращает Items.IndexOfByPredicate([Designer](const FItem& Item) { return Item.WidgetDesigner == Designer; })
```

<a id="sym-1110405"></a>

## WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0302

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 152 · function

```
WidgetDesignerNavigation::FNavigationExtensionFactory::IndexOfItem::__anoncac471cc0302(const FItem& Item)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [Designer]
152 Возвращает Item.WidgetDesigner == Designer
```

<a id="sym-1110406"></a>

## WidgetDesignerNavigation::FNavigationExtension::FNavigationExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 165 · function

```
WidgetDesignerNavigation::FNavigationExtension::FNavigationExtension()
```

AST · строки 165–168

```
167 Записывает в ExtensionId значение FName(TEXT("NavigationSimulation"))
```

<a id="sym-1110407"></a>

## WidgetDesignerNavigation::FNavigationExtension::Initialize

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 170 · function

```
void WidgetDesignerNavigation::FNavigationExtension::Initialize(IUMGDesigner * InDesigner,UWidgetBlueprint * InBlueprint)
```

AST · строки 170–179

```
172 Вызывает Super::Initialize(InDesigner, InBlueprint)
174 Объявляет — TSharedPtr<FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
175 Если (ensure(FactoryPinned))
177   Вызывает FactoryPinned->AddExtension(InBlueprint, SharedThis(this))
```

<a id="sym-1110408"></a>

## WidgetDesignerNavigation::FNavigationExtension::Uninitialize

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 181 · function

```
void WidgetDesignerNavigation::FNavigationExtension::Uninitialize()
```

AST · строки 181–189

```
183 Объявляет — TSharedPtr<FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
184 Если (ensure(FactoryPinned))
186   Вызывает FactoryPinned->RemoveExtension(SharedThis(this))
188 Вызывает Super::Uninitialize()
```

<a id="sym-1110409"></a>

## WidgetDesignerNavigation::FNavigationExtension::PreviewContentChanged

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 191 · function

```
void WidgetDesignerNavigation::FNavigationExtension::PreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 191–198

```
193 Объявляет — TSharedPtr<FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
194 Если (ensure(FactoryPinned))
196   Вызывает FactoryPinned->PreviewContentChanged(SharedThis(this), NewContent)
```

<a id="sym-1110410"></a>

## WidgetDesignerNavigation::FNavigationExtension::Paint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 200 · function

```
void WidgetDesignerNavigation::FNavigationExtension::Paint(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 200–208

```
202 Объявляет — TSharedPtr<FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
203 Если (ensure(FactoryPinned))
205   Объявляет — TSharedRef<const FNavigationExtension> Shared = SharedThis<FNavigationExtension>(this);
206   Вызывает FactoryPinned->Paint(Shared, Designer, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1110411"></a>

## SWidgetDesignerNavigation::MakeDesignerExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 213 · function

```
TSharedRef<IDesignerExtensionFactory> SWidgetDesignerNavigation::MakeDesignerExtension()
```

AST · строки 213–225

```
215 Объявляет — TSharedPtr<WidgetDesignerNavigation::FNavigationExtensionFactory> Pinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
216 Если (Pinned)
218   Вызывает ensure(false)
219   Возвращает StaticCastSharedRef<IDesignerExtensionFactory>(Pinned.ToSharedRef())
222 Объявляет — TSharedRef<WidgetDesignerNavigation::FNavigationExtensionFactory> Temp = MakeShareable(new WidgetDesignerNavigation::FNavigationExtensionFactory);
223 Записывает в WidgetDesignerNavigation::NavigationExtensionFactory значение Temp
224 Возвращает StaticCastSharedRef<IDesignerExtensionFactory>(Temp)
```

<a id="sym-1110412"></a>

## SWidgetDesignerNavigation::Construct

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 227 · function

```
void SWidgetDesignerNavigation::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 227–311

```
229 Записывает в BlueprintEditor значение InBlueprintEditor
230 Записывает в SimulationWidgetRequested значение 0
231 Записывает в bIsInSelection значение false
233 Объявляет — TSharedPtr<WidgetDesignerNavigation::FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
234 Если (ensure(FactoryPinned))
236   Вызывает FactoryPinned->AddDesigner(GetBlueprint(), this)
239 Объявляет — ISlateReflectorModule& ReflectorModule = FModuleManager::LoadModuleChecked<ISlateReflectorModule>(WidgetDesignerNavigation::SlateReflectorModuleName);
240 Объявляет — FNavigationEventSimulationViewArgs ViewArgs;
241 Записывает в ViewArgs.OnWidgetSelected значение FSimpleWidgetDelegate::CreateSP(this, &SWidgetDesignerNavigation::HandleSelectWidget)
242 Записывает в ViewArgs.OnNavigateToWidget значение FSimpleWidgetDelegate::CreateSP(this, &SWidgetDesignerNavigation::HandleSelectWidget)
243 Записывает в NavigationEventSimulationView значение ReflectorModule.CreateNavigationEventSimulationView(ViewArgs)
245 Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanged.AddRaw(this, &SWidgetDesignerNavigation::HandleEditorSelectionChanged)
247 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
248 Объявляет — FDetailsViewArgs DetailsViewArgs;
249 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
250 Записывает в DetailsViewArgs.bShowOptions значение false
251 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
252 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
253 Записывает в DetailsViewArgs.bAllowSearch значение false
254 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
255 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
256 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FNavigationSimulationArguments::StaticStruct(), (uint8*)&SimulationArguments);
257 Объявляет — TSharedRef<IStructureDetailsView> DetailView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, StructOnScope);
259 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f) .FillHeight(1.f) [ NavigationEventSimulationView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ DetailView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ SNew(SButton) .ContentPadding(3.0f) .OnClicked(this, &SWidgetDesignerNavigation::HandleRefreshClicked) .IsEnabled(this, &SWidgetDesignerNavigation::HandleRefreshEnabled) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Refresh) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) .FillWidth(1.f) [ SNew(STextBlock) .Text(LOCTEXT("Refresh", "Refresh")) ] ] ] ] ]
```

<a id="sym-1110413"></a>

## SWidgetDesignerNavigation::~SWidgetDesignerNavigation

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 313 · function

```
SWidgetDesignerNavigation::~SWidgetDesignerNavigation()
```

AST · строки 313–325

```
315 Объявляет — TSharedPtr<WidgetDesignerNavigation::FNavigationExtensionFactory> FactoryPinned = WidgetDesignerNavigation::NavigationExtensionFactory.Pin();
316 Если (ensure(FactoryPinned))
318   Вызывает FactoryPinned->RemoveDesigner(this)
321 Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin())
323   Вызывает BlueprintEditorPinned->OnSelectedWidgetsChanged.RemoveAll(this)
```

<a id="sym-1110414"></a>

## SWidgetDesignerNavigation::GetBlueprint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 327 · function

```
UWidgetBlueprint * SWidgetDesignerNavigation::GetBlueprint() const
```

AST · строки 327–331

```
329 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin();
330 Возвращает BlueprintEditorPinned ? CastChecked<UWidgetBlueprint>(BlueprintEditorPinned->GetBlueprintObj()) : nullptr
```

<a id="sym-1110415"></a>

## SWidgetDesignerNavigation::HandleWidgetPreviewUpdated

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 333 · function

```
void SWidgetDesignerNavigation::HandleWidgetPreviewUpdated(TSharedRef<SWidget> NewContent)
```

AST · строки 333–357

```
335 Операция — ++SimulationWidgetRequested
337 Объявляет — TWeakPtr<SWidgetDesignerNavigation> AsWeak = SharedThis(this);
338 Объявляет — TWeakPtr<SWidget> WeakRequest = NewContent;
339 Вызывает AsyncTask(ENamedThreads::GameThread, [AsWeak, WeakRequest]() { if (TSharedPtr<SWidgetDesignerNavigation> AsPinned = AsWeak.Pin()) { --(AsPinned->SimulationWidgetRequested); if (AsPinned->SimulationWidgetRequested == 0) { if (TSharedPtr<SWidget> RequestPin = WeakRequest.Pin()) { AsPinned->RunNewSimulation(RequestPin.ToSharedRef()); } else { AsPinned->ClearSimulationResult(); } } } })
```

<a id="sym-1110416"></a>

## SWidgetDesignerNavigation::HandleWidgetPreviewUpdated::__anoncac471cc0402

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 340 · function

```
SWidgetDesignerNavigation::HandleWidgetPreviewUpdated::__anoncac471cc0402()
```

Лямбда AST · строки 340–356

```
339 Захват лямбды — [AsWeak, WeakRequest]
341 Если (TSharedPtr<SWidgetDesignerNavigation> AsPinned = AsWeak.Pin())
343   Операция — --(AsPinned->SimulationWidgetRequested)
344   Если (AsPinned->SimulationWidgetRequested == 0)
346     Если (TSharedPtr<SWidget> RequestPin = WeakRequest.Pin())
348       Вызывает AsPinned->RunNewSimulation(RequestPin.ToSharedRef())
350     Иначе
352       Вызывает AsPinned->ClearSimulationResult()
```

<a id="sym-1110417"></a>

## SWidgetDesignerNavigation::RunNewSimulation

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 359 · function

```
void SWidgetDesignerNavigation::RunNewSimulation(TSharedRef<SWidget> NewContent)
```

AST · строки 359–413

```
361 Если (!FSlateApplication::IsInitialized() || !FApp::CanEverRender())
363   Вызывает LastSimulationContent.Reset()
364   Завершает вызов без значения
367 Записывает в LastSimulationContent значение NewContent
370 Объявляет — const FVector2D WidgetSize{ 1024, 1024 };
371 Объявляет — const float Scale = 1.f;
372 Объявляет — const float DeltaTime = 0.1f;
374 Объявляет — TSharedPtr<SWidget> OldParent = NewContent->GetParentWidget();
375 Объявляет — TSharedRef<SVirtualWindow> VirtualWindow = SNew(SVirtualWindow) .Size(WidgetSize);
377 Вызывает VirtualWindow->AddMetadata<FReflectionMetaData>(MakeShared<FReflectionMetaData>(TEXT("Simulation Window"), nullptr, nullptr, nullptr))
378 Вызывает VirtualWindow->SetContent(NewContent)
380 Вызывает FWidgetBlueprintEditorUtils::UpdateHittestGrid(VirtualWindow->GetHittestGrid(), VirtualWindow, Scale, WidgetSize, DeltaTime)
383 Объявляет — FWidgetPath FoundWidgetPath;
385 Объявляет — TArray<TSharedRef<SWindow>> SearchWindow;
386 Вызывает SearchWindow.Add(VirtualWindow)
387 Вызывает FSlateWindowHelper::FindPathToWidget(SearchWindow, NewContent, FoundWidgetPath)
391 Объявляет — TArray<FSlateNavigationEventSimulator::FSimulationResult> SimulationResult;
392 Если (FoundWidgetPath.IsValid())
394   Объявляет — FSlateNavigationEventSimulator* Simulator = FModuleManager::GetModulePtr<ISlateReflectorModule>(WidgetDesignerNavigation::SlateReflectorModuleName)->GetNavigationEventSimulator();
395   Вызывает check(Simulator)
396   Если (SimulationArguments.bOverrideUINavigation)
398     Записывает в SimulationResult значение Simulator->SimulateForEachWidgets(FoundWidgetPath, SimulationArguments.UserIndex, SimulationArguments.NavigationGenesis, SimulationArguments.UINavigation)
400   Иначе
402     Записывает в SimulationResult значение Simulator->SimulateForEachWidgets(FoundWidgetPath, SimulationArguments.UserIndex, SimulationArguments.NavigationGenesis, FSlateNavigationEventSimulator::ENavigationStyle::FourCardinalDirections)
406 Вызывает NavigationEventSimulationView->SetSimulationResult(SimulationResult)
409 Если (OldParent.IsValid())
411   Вызывает NewContent->AssignParentWidget(OldParent)
```

<a id="sym-1110418"></a>

## SWidgetDesignerNavigation::ClearSimulationResult

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 415 · function

```
void SWidgetDesignerNavigation::ClearSimulationResult()
```

AST · строки 415–419

```
417 Объявляет — TArray<FSlateNavigationEventSimulator::FSimulationResult> SimulationResult;
418 Вызывает NavigationEventSimulationView->SetSimulationResult(SimulationResult)
```

<a id="sym-1110419"></a>

## SWidgetDesignerNavigation::HandleEditorSelectionChanged

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 421 · function

```
void SWidgetDesignerNavigation::HandleEditorSelectionChanged()
```

AST · строки 421–443

```
423 Если (bIsInSelection)
425   Завершает вызов без значения
428 Объявляет — TGuardValue<bool> Tmp(bIsInSelection, true);
429 Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin())
431   Объявляет — const TSet<FWidgetReference>& SelectedWidgetReferences = BlueprintEditorPinned->GetSelectedWidgets();
432   Если (SelectedWidgetReferences.Num() > 0)
434     Объявляет — auto It = SelectedWidgetReferences.CreateConstIterator();
435     Объявляет — const FWidgetReference& WidgetReference = *It;
436     Вызывает NavigationEventSimulationView->SelectWidget(WidgetReference.GetPreviewSlate())
438   Иначе
440     Вызывает NavigationEventSimulationView->SelectWidget(TSharedPtr<SWidget>())
```

<a id="sym-1110420"></a>

## SWidgetDesignerNavigation::HandleSelectWidget

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 445 · function

```
void SWidgetDesignerNavigation::HandleSelectWidget(TWeakPtr<const SWidget> WeakWidget)
```

AST · строки 445–471

```
447 Если (bIsInSelection)
449   Завершает вызов без значения
452 Объявляет — TGuardValue<bool> Tmp(bIsInSelection, true);
453 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin();
454 Объявляет — TSharedPtr<const SWidget> WidgetPinned = WeakWidget.Pin();
455 Если (BlueprintEditorPinned && WidgetPinned)
457   Если (UUserWidget* PreviewUserWidget = BlueprintEditorPinned->GetPreview())
459     Если (UWidget* UMGWidget = PreviewUserWidget->GetWidgetHandle(ConstCastSharedRef<SWidget>(WidgetPinned.ToSharedRef())))
461       Объявляет — FWidgetReference Reference = BlueprintEditorPinned->GetReferenceFromPreview(UMGWidget);
462       Если (Reference.IsValid())
464         Объявляет — TSet<FWidgetReference> WidgetReferences;
465         Вызывает WidgetReferences.Add(Reference)
466         Вызывает BlueprintEditorPinned->SelectWidgets(WidgetReferences, false)
```

<a id="sym-1110421"></a>

## SWidgetDesignerNavigation::HandlePaint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 473 · function

```
void SWidgetDesignerNavigation::HandlePaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 473–485

```
475 Если (SimulationArguments.bShowPreview)
477   Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin())
479     Если (UUserWidget* PreviewUserWidget = BlueprintEditorPinned->GetPreview())
481       Вызывает NavigationEventSimulationView->PaintSimuationResult(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1110422"></a>

## SWidgetDesignerNavigation::HandleRefreshClicked

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 487 · function

```
FReply SWidgetDesignerNavigation::HandleRefreshClicked()
```

AST · строки 487–497

```
489 Если (SimulationWidgetRequested == 0)
491   Если (TSharedPtr<SWidget> NewConent = LastSimulationContent.Pin())
493     Вызывает HandleWidgetPreviewUpdated(NewConent.ToSharedRef())
496 Возвращает FReply::Handled()
```

<a id="sym-1110423"></a>

## SWidgetDesignerNavigation::HandleRefreshEnabled

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.cpp, строка 499 · function

```
bool SWidgetDesignerNavigation::HandleRefreshEnabled() const
```

Возвращает результат LastSimulationContent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает LastSimulationContent.IsValid()
```

<a id="sym-1110424"></a>

## SWidgetDesignerNavigation::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 47 · function

```
SWidgetDesignerNavigation::SLATE_BEGIN_ARGS(SWidgetDesignerNavigation)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1110425"></a>

## SWidgetDesignerNavigation::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 48 · prototype

```
SWidgetDesignerNavigation::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1110426"></a>

## SWidgetDesignerNavigation::~SWidgetDesignerNavigation

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 51 · prototype

```
SWidgetDesignerNavigation::~SWidgetDesignerNavigation()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110413)

<a id="sym-1110427"></a>

## SWidgetDesignerNavigation::MakeDesignerExtension

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 53 · prototype

```
TSharedRef<IDesignerExtensionFactory> SWidgetDesignerNavigation::MakeDesignerExtension()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110411)

<a id="sym-1110428"></a>

## SWidgetDesignerNavigation::GetBlueprint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 56 · prototype

```
UWidgetBlueprint * SWidgetDesignerNavigation::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110414)

<a id="sym-1110429"></a>

## SWidgetDesignerNavigation::RunNewSimulation

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 57 · prototype

```
void SWidgetDesignerNavigation::RunNewSimulation(TSharedRef<SWidget> NewContent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110417)

<a id="sym-1110430"></a>

## SWidgetDesignerNavigation::ClearSimulationResult

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 58 · prototype

```
void SWidgetDesignerNavigation::ClearSimulationResult()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110418)

<a id="sym-1110431"></a>

## SWidgetDesignerNavigation::HandleWidgetPreviewUpdated

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 60 · prototype

```
void SWidgetDesignerNavigation::HandleWidgetPreviewUpdated(TSharedRef<SWidget> NewContent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110415)

<a id="sym-1110432"></a>

## SWidgetDesignerNavigation::HandleEditorSelectionChanged

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 61 · prototype

```
void SWidgetDesignerNavigation::HandleEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110419)

<a id="sym-1110433"></a>

## SWidgetDesignerNavigation::HandleSelectWidget

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 62 · prototype

```
void SWidgetDesignerNavigation::HandleSelectWidget(TWeakPtr<const SWidget> Widget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110420)

<a id="sym-1110434"></a>

## SWidgetDesignerNavigation::HandlePaint

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 63 · prototype

```
void SWidgetDesignerNavigation::HandlePaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110421)

<a id="sym-1110435"></a>

## SWidgetDesignerNavigation::HandleRefreshClicked

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 64 · prototype

```
FReply SWidgetDesignerNavigation::HandleRefreshClicked()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110422)

<a id="sym-1110436"></a>

## SWidgetDesignerNavigation::HandleRefreshEnabled

Source/Editor/UMGEditor/Private/Navigation/SWidgetDesignerNavigation.h, строка 65 · prototype

```
bool SWidgetDesignerNavigation::HandleRefreshEnabled() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110423)

<a id="sym-1110437"></a>

## UK2Node_CreateDragDropOperation::UK2Node_CreateDragDropOperation

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 17 · function

```
UK2Node_CreateDragDropOperation::UK2Node_CreateDragDropOperation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в NodeTooltip значение LOCTEXT("DragDropNodeTooltip", "Creates a new drag drop operation")
```

<a id="sym-1110438"></a>

## UK2Node_CreateDragDropOperation::GetBaseNodeTitle

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 23 · function

```
FText UK2Node_CreateDragDropOperation::GetBaseNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "CreateDragDropWidget_BaseTitle", "Create Drag & Drop Operation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("CreateDragDropWidget_BaseTitle", "Create Drag & Drop Operation")
```

<a id="sym-1110439"></a>

## UK2Node_CreateDragDropOperation::GetNodeTitleFormat

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 28 · function

```
FText UK2Node_CreateDragDropOperation::GetNodeTitleFormat() const
```

Возвращает результат LOCTEXT с аргументами "CreateDragDropWidget", "Create {ClassName}". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("CreateDragDropWidget", "Create {ClassName}")
```

<a id="sym-1110440"></a>

## UK2Node_CreateDragDropOperation::GetClassPinBaseClass

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 33 · function

```
UClass * UK2Node_CreateDragDropOperation::GetClassPinBaseClass() const
```

Возвращает результат UDragDropOperation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UDragDropOperation::StaticClass()
```

<a id="sym-1110441"></a>

## UK2Node_CreateDragDropOperation::GetMenuCategory

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 38 · function

```
FText UK2Node_CreateDragDropOperation::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::UserInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::UserInterface)
```

<a id="sym-1110442"></a>

## UK2Node_CreateDragDropOperation::GetCornerIcon

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 43 · function

```
FName UK2Node_CreateDragDropOperation::GetCornerIcon() const
```

Возвращает результат TEXT с аргументами "Graph.Replication.ClientEvent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает TEXT("Graph.Replication.ClientEvent")
```

<a id="sym-1110443"></a>

## UK2Node_CreateDragDropOperation::AllocateDefaultPins

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 48 · function

```
void UK2Node_CreateDragDropOperation::AllocateDefaultPins()
```

AST · строки 48–63

```
50 Вызывает Super::AllocateDefaultPins()
52 Объявляет — UEdGraphPin* ClassPin = GetClassPin();
53 Если ( ClassPin->DefaultObject == NULL )
55   Записывает в ClassPin->DefaultObject значение UDragDropOperation::StaticClass()
57   Объявляет — UClass* UseSpawnClass = GetClassToSpawn();
58   Если ( UseSpawnClass != NULL )
60     Вызывает CreatePinsForClass(UseSpawnClass)
```

<a id="sym-1110444"></a>

## UK2Node_CreateDragDropOperation::ExpandNode

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.cpp, строка 65 · function

```
void UK2Node_CreateDragDropOperation::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 65–133

```
67 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
69 Объявляет — static FName Create_FunctionName = GET_FUNCTION_NAME_CHECKED(UWidgetBlueprintLibrary, CreateDragDropOperation);
70 Объявляет — static FName OperationClass_ParamName(TEXT("OperationClass"));
72 Объявляет — UK2Node_CreateDragDropOperation* CreateOpNode = this;
73 Объявляет — UEdGraphPin* SpawnNodeExec = CreateOpNode->GetExecPin();
74 Объявляет — UEdGraphPin* SpawnClassPin = CreateOpNode->GetClassPin();
75 Объявляет — UEdGraphPin* SpawnNodeThen = CreateOpNode->GetThenPin();
76 Объявляет — UEdGraphPin* SpawnNodeResult = CreateOpNode->GetResultPin();
78 Если (!SpawnNodeExec || !SpawnClassPin || !SpawnNodeThen || !SpawnNodeResult)
80   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("CreateDragDropOperation_InternalError", "Invalid Drag/Drop node @@").ToString(), CreateOpNode)
81   Вызывает CreateOpNode->BreakAllNodeLinks()
82   Завершает вызов без значения
85 Объявляет — UClass* SpawnClass = ( SpawnClassPin != NULL ) ? Cast<UClass>(SpawnClassPin->DefaultObject) : NULL;
96 Объявляет — UK2Node_CallFunction* CallCreateNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(CreateOpNode, SourceGraph);
97 Вызывает CallCreateNode->FunctionReference.SetExternalMember(Create_FunctionName, UWidgetBlueprintLibrary::StaticClass())
98 Вызывает CallCreateNode->AllocateDefaultPins()
100 Объявляет — UEdGraphPin* CallCreateExec = CallCreateNode->GetExecPin();
101 Объявляет — UEdGraphPin* CallCreateOperationClassPin = CallCreateNode->FindPinChecked(OperationClass_ParamName);
102 Объявляет — UEdGraphPin* CallCreateResult = CallCreateNode->GetReturnValuePin();
105 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeExec, *CallCreateExec)
107 Если ( SpawnClassPin->LinkedTo.Num() > 0 )
110   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnClassPin, *CallCreateOperationClassPin)
112 Иначе
115   Записывает в CallCreateOperationClassPin->DefaultObject значение SpawnClass
119 Записывает в CallCreateResult->PinType значение SpawnNodeResult->PinType
120 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeResult, *CallCreateResult)
126 Объявляет — UEdGraphPin* LastThen = FKismetCompilerUtilities::GenerateAssignmentNodes(CompilerContext, SourceGraph, CallCreateNode, CreateOpNode, CallCreateResult, GetClassToSpawn(), CallCreateOperationClassPin);
129 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeThen, *LastThen)
132 Вызывает CreateOpNode->BreakAllNodeLinks()
```

<a id="sym-1110445"></a>

## UK2Node_CreateDragDropOperation::AllocateDefaultPins

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 20 · prototype

```
UE_API void UK2Node_CreateDragDropOperation::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110443)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1110446"></a>

## UK2Node_CreateDragDropOperation::ExpandNode

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 21 · prototype

```
UE_API void UK2Node_CreateDragDropOperation::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110444)

<a id="sym-1110447"></a>

## UK2Node_CreateDragDropOperation::GetMenuCategory

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 25 · prototype

```
UE_API FText UK2Node_CreateDragDropOperation::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110441)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1110448"></a>

## UK2Node_CreateDragDropOperation::GetCornerIcon

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 26 · prototype

```
UE_API FName UK2Node_CreateDragDropOperation::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110442)

<a id="sym-1110449"></a>

## UK2Node_CreateDragDropOperation::GetBaseNodeTitle

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 31 · prototype

```
UE_API FText UK2Node_CreateDragDropOperation::GetBaseNodeTitle() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110438)

Комментарий исходника

```
Gets the default node title when no class is selected
```

<a id="sym-1110450"></a>

## UK2Node_CreateDragDropOperation::GetNodeTitleFormat

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 33 · prototype

```
UE_API FText UK2Node_CreateDragDropOperation::GetNodeTitleFormat() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110439)

Комментарий исходника

```
Gets the node title when a class has been selected.
```

<a id="sym-1110451"></a>

## UK2Node_CreateDragDropOperation::GetClassPinBaseClass

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateDragDropOperation.h, строка 35 · prototype

```
UE_API UClass * UK2Node_CreateDragDropOperation::GetClassPinBaseClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110440)

Комментарий исходника

```
Gets base class to use for the 'class' pin.  UObject by default.
```

<a id="sym-1110452"></a>

## UK2Node_CreateWidget::UK2Node_CreateWidget

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 30 · function

```
UK2Node_CreateWidget::UK2Node_CreateWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–34

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в NodeTooltip значение LOCTEXT("NodeTooltip", "Creates a new widget")
```

<a id="sym-1110453"></a>

## UK2Node_CreateWidget::AllocateDefaultPins

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 36 · function

```
void UK2Node_CreateWidget::AllocateDefaultPins()
```

AST · строки 36–43

```
38 Вызывает Super::AllocateDefaultPins()
41 Объявляет — UEdGraphPin* OwningPlayerPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, APlayerController::StaticClass(), FK2Node_CreateWidgetHelper::OwningPlayerPinName);
42 Вызывает SetPinToolTip(*OwningPlayerPin, LOCTEXT("OwningPlayerPinDescription", "The player that 'owns' the widget."))
```

<a id="sym-1110454"></a>

## UK2Node_CreateWidget::GetBaseNodeTitle

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 45 · function

```
FText UK2Node_CreateWidget::GetBaseNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "CreateWidget_BaseTitle", "Create Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("CreateWidget_BaseTitle", "Create Widget")
```

<a id="sym-1110455"></a>

## UK2Node_CreateWidget::GetNodeTitleFormat

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 50 · function

```
FText UK2Node_CreateWidget::GetNodeTitleFormat() const
```

Возвращает результат LOCTEXT с аргументами "CreateWidget", "Create {ClassName} Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("CreateWidget", "Create {ClassName} Widget")
```

<a id="sym-1110456"></a>

## UK2Node_CreateWidget::GetClassPinBaseClass

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 55 · function

```
UClass * UK2Node_CreateWidget::GetClassPinBaseClass() const
```

Возвращает результат UUserWidget::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает UUserWidget::StaticClass()
```

<a id="sym-1110457"></a>

## UK2Node_CreateWidget::GetMenuCategory

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 60 · function

```
FText UK2Node_CreateWidget::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::UserInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::UserInterface)
```

<a id="sym-1110458"></a>

## UK2Node_CreateWidget::GetCornerIcon

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 65 · function

```
FName UK2Node_CreateWidget::GetCornerIcon() const
```

Возвращает результат TEXT с аргументами "Graph.Replication.ClientEvent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TEXT("Graph.Replication.ClientEvent")
```

<a id="sym-1110459"></a>

## UK2Node_CreateWidget::GetOwningPlayerPin

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 70 · function

```
UEdGraphPin * UK2Node_CreateWidget::GetOwningPlayerPin() const
```

AST · строки 70–75

```
72 Объявляет — UEdGraphPin* Pin = FindPin(FK2Node_CreateWidgetHelper::OwningPlayerPinName);
73 Вызывает check(Pin == NULL || Pin->Direction == EGPD_Input)
74 Возвращает Pin
```

<a id="sym-1110460"></a>

## UK2Node_CreateWidget::IsSpawnVarPin

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 77 · function

```
bool UK2Node_CreateWidget::IsSpawnVarPin(UEdGraphPin * Pin) const
```

AST · строки 77–81

```
79 Возвращает ( Super::IsSpawnVarPin(Pin) && Pin->PinName != FK2Node_CreateWidgetHelper::OwningPlayerPinName )
```

<a id="sym-1110461"></a>

## UK2Node_CreateWidget::ExpandNode

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 83 · function

```
void UK2Node_CreateWidget::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 83–162

```
85 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
87 Объявляет — static const FName Create_FunctionName = GET_FUNCTION_NAME_CHECKED(UWidgetBlueprintLibrary, Create);
88 Объявляет — static const FName WorldContextObject_ParamName(TEXT("WorldContextObject"));
89 Объявляет — static const FName WidgetType_ParamName(TEXT("WidgetType"));
90 Объявляет — static const FName OwningPlayer_ParamName(TEXT("OwningPlayer"));
92 Объявляет — UK2Node_CreateWidget* CreateWidgetNode = this;
93 Объявляет — UEdGraphPin* SpawnNodeExec = CreateWidgetNode->GetExecPin();
94 Объявляет — UEdGraphPin* SpawnWorldContextPin = CreateWidgetNode->GetWorldContextPin();
95 Объявляет — UEdGraphPin* SpawnOwningPlayerPin = CreateWidgetNode->GetOwningPlayerPin();
96 Объявляет — UEdGraphPin* SpawnClassPin = CreateWidgetNode->GetClassPin();
97 Объявляет — UEdGraphPin* SpawnNodeThen = CreateWidgetNode->GetThenPin();
98 Объявляет — UEdGraphPin* SpawnNodeResult = CreateWidgetNode->GetResultPin();
100 Объявляет — UClass* SpawnClass = ( SpawnClassPin != NULL ) ? Cast<UClass>(SpawnClassPin->DefaultObject) : NULL;
101 Если ( !SpawnClassPin || ((0 == SpawnClassPin->LinkedTo.Num()) && (NULL == SpawnClass)))
103   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("CreateWidgetNodeMissingClass_Error", "Spawn node @@ must have a class specified.").ToString(), CreateWidgetNode)
105   Вызывает CreateWidgetNode->BreakAllNodeLinks()
106   Завершает вызов без значения
111 Объявляет — UK2Node_CallFunction* CallCreateNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(CreateWidgetNode, SourceGraph);
112 Вызывает CallCreateNode->FunctionReference.SetExternalMember(Create_FunctionName, UWidgetBlueprintLibrary::StaticClass())
113 Вызывает CallCreateNode->AllocateDefaultPins()
116 Объявляет — UClass* ClassToSpawn = GetClassToSpawn();
118 Объявляет — UEdGraphPin* CallCreateExec = CallCreateNode->GetExecPin();
119 Объявляет — UEdGraphPin* CallCreateWorldContextPin = CallCreateNode->FindPinChecked(WorldContextObject_ParamName);
120 Объявляет — UEdGraphPin* CallCreateWidgetTypePin = CallCreateNode->FindPinChecked(WidgetType_ParamName);
121 Объявляет — UEdGraphPin* CallCreateOwningPlayerPin = CallCreateNode->FindPinChecked(OwningPlayer_ParamName);
122 Объявляет — UEdGraphPin* CallCreateResult = CallCreateNode->GetReturnValuePin();
125 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeExec, *CallCreateExec)
127 Если ( SpawnClassPin->LinkedTo.Num() > 0 )
130   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnClassPin, *CallCreateWidgetTypePin)
132 Иначе
135   Записывает в CallCreateWidgetTypePin->DefaultObject значение SpawnClass
139 Если ( SpawnWorldContextPin )
141   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnWorldContextPin, *CallCreateWorldContextPin)
145 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnOwningPlayerPin, *CallCreateOwningPlayerPin)
148 Записывает в CallCreateResult->PinType значение SpawnNodeResult->PinType
149 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeResult, *CallCreateResult)
155 Объявляет — UEdGraphPin* LastThen = FKismetCompilerUtilities::GenerateAssignmentNodes(CompilerContext, SourceGraph, CallCreateNode, CreateWidgetNode, CallCreateResult, ClassToSpawn, CallCreateWidgetTypePin);
158 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeThen, *LastThen)
161 Вызывает CreateWidgetNode->BreakAllNodeLinks()
```

<a id="sym-1110462"></a>

## UK2Node_CreateWidget::CreateVisualWidget

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.cpp, строка 164 · function

```
TSharedPtr<SGraphNode> UK2Node_CreateWidget::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeCreateWidget, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает SNew(SGraphNodeCreateWidget, this)
```

<a id="sym-1110463"></a>

## UK2Node_CreateWidget::AllocateDefaultPins

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 20 · prototype

```
UE_API void UK2Node_CreateWidget::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110453)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1110464"></a>

## UK2Node_CreateWidget::ExpandNode

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 21 · prototype

```
UE_API void UK2Node_CreateWidget::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110461)

<a id="sym-1110465"></a>

## UK2Node_CreateWidget::CreateVisualWidget

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 22 · prototype

```
UE_API TSharedPtr<SGraphNode> UK2Node_CreateWidget::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110462)

<a id="sym-1110466"></a>

## UK2Node_CreateWidget::GetMenuCategory

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 26 · prototype

```
UE_API FText UK2Node_CreateWidget::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110457)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1110467"></a>

## UK2Node_CreateWidget::GetCornerIcon

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 27 · prototype

```
UE_API FName UK2Node_CreateWidget::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110458)

<a id="sym-1110468"></a>

## UK2Node_CreateWidget::GetOwningPlayerPin

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 31 · prototype

```
UE_API UEdGraphPin * UK2Node_CreateWidget::GetOwningPlayerPin() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110459)

Комментарий исходника

```
Get the owning player pin
```

<a id="sym-1110469"></a>

## UK2Node_CreateWidget::GetBaseNodeTitle

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 35 · prototype

```
UE_API FText UK2Node_CreateWidget::GetBaseNodeTitle() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110454)

Комментарий исходника

```
Gets the default node title when no class is selected
```

<a id="sym-1110470"></a>

## UK2Node_CreateWidget::GetNodeTitleFormat

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 37 · prototype

```
UE_API FText UK2Node_CreateWidget::GetNodeTitleFormat() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110455)

Комментарий исходника

```
Gets the node title when a class has been selected.
```

<a id="sym-1110471"></a>

## UK2Node_CreateWidget::GetClassPinBaseClass

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 39 · prototype

```
UE_API UClass * UK2Node_CreateWidget::GetClassPinBaseClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110456)

Комментарий исходника

```
Gets base class to use for the 'class' pin.  UObject by default.
```

<a id="sym-1110472"></a>

## UK2Node_CreateWidget::IsSpawnVarPin

Source/Editor/UMGEditor/Private/Nodes/K2Node_CreateWidget.h, строка 41 · prototype

```
UE_API bool UK2Node_CreateWidget::IsSpawnVarPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110460)

<a id="sym-1110473"></a>

## UK2Node_PlayAnimation::UK2Node_PlayAnimation

Source/Editor/UMGEditor/Private/Nodes/K2Node_PlayAnimation.cpp, строка 10 · function

```
UK2Node_PlayAnimation::UK2Node_PlayAnimation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UWidgetAnimationPlayCallbackProxy, CreatePlayAnimationProxyObject)
14 Записывает в ProxyFactoryClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
15 Записывает в ProxyClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
```

<a id="sym-1110474"></a>

## UK2Node_PlayAnimationTimeRange::UK2Node_PlayAnimationTimeRange

Source/Editor/UMGEditor/Private/Nodes/K2Node_PlayAnimation.cpp, строка 18 · function

```
UK2Node_PlayAnimationTimeRange::UK2Node_PlayAnimationTimeRange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UWidgetAnimationPlayCallbackProxy, CreatePlayAnimationTimeRangeProxyObject)
22 Записывает в ProxyFactoryClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
23 Записывает в ProxyClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
```

<a id="sym-1110475"></a>

## UK2Node_PlayAnimation2::UK2Node_PlayAnimation2

Source/Editor/UMGEditor/Private/Nodes/K2Node_PlayAnimation.cpp, строка 26 · function

```
UK2Node_PlayAnimation2::UK2Node_PlayAnimation2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–32

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UWidgetAnimationPlayCallbackProxy, NewPlayAnimationProxyObject)
30 Записывает в ProxyFactoryClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
31 Записывает в ProxyClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
```

<a id="sym-1110476"></a>

## UK2Node_PlayAnimationTimeRange2::UK2Node_PlayAnimationTimeRange2

Source/Editor/UMGEditor/Private/Nodes/K2Node_PlayAnimation.cpp, строка 34 · function

```
UK2Node_PlayAnimationTimeRange2::UK2Node_PlayAnimationTimeRange2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–40

```
35 Инициализирует — : Super(ObjectInitializer)
37 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UWidgetAnimationPlayCallbackProxy, NewPlayAnimationTimeRangeProxyObject)
38 Записывает в ProxyFactoryClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
39 Записывает в ProxyClass значение UWidgetAnimationPlayCallbackProxy::StaticClass()
```

<a id="sym-1110477"></a>

## SPaletteViewItem::GetFavoriteToggleToolTipText

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 36 · function

```
FText SPaletteViewItem::GetFavoriteToggleToolTipText() const
```

AST · строки 36–43

```
38 Если (GetFavoritedState() == ECheckBoxState::Checked)
40   Возвращает LOCTEXT("Unfavorite", "Click to remove this widget from your favorites.")
42 Возвращает LOCTEXT("Favorite", "Click to add this widget to your favorites.")
```

<a id="sym-1110478"></a>

## SPaletteViewItem::GetFavoritedState

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 45 · function

```
ECheckBoxState SPaletteViewItem::GetFavoritedState() const
```

AST · строки 45–55

```
47 Если (WidgetViewModel->IsFavorite())
49   Возвращает ECheckBoxState::Checked
51 Иначе
53   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1110479"></a>

## SPaletteViewItem::OnFavoriteToggled

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 57 · function

```
void SPaletteViewItem::OnFavoriteToggled(ECheckBoxState InNewState)
```

AST · строки 57–69

```
59 Если (InNewState == ECheckBoxState::Checked)
62   Вызывает WidgetViewModel->AddToFavorites()
64 Иначе
67   Вызывает WidgetViewModel->RemoveFromFavorites()
```

<a id="sym-1110480"></a>

## SPaletteViewItem::GetFavoritedStateVisibility

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 71 · function

```
EVisibility SPaletteViewItem::GetFavoritedStateVisibility() const
```

AST · строки 71–74

```
73 Возвращает GetFavoritedState() == ECheckBoxState::Checked || IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1110481"></a>

## SPaletteViewItem::Construct

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 76 · function

```
void SPaletteViewItem::Construct(const FArguments & InArgs,TSharedPtr<FWidgetTemplateViewModel> InWidgetViewModel)
```

AST · строки 76–114

```
78 Записывает в WidgetViewModel значение InWidgetViewModel
80 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTip(WidgetViewModel->Template->GetToolTip()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(this, &SPaletteViewItem::GetFavoriteToggleToolTipText) .IsChecked(this, &SPaletteViewItem::GetFavoritedState) .OnCheckStateChanged(this, &SPaletteViewItem::OnFavoriteToggled) .Style(FAppStyle::Get(), "UMGEditor.Palette.FavoriteToggleStyle") .Visibility(this, &SPaletteViewItem::GetFavoritedStateVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(WidgetViewModel->Template->GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InWidgetViewModel->GetName()) .HighlightText(InArgs._HighlightText) ] ]
```

<a id="sym-1110482"></a>

## SPaletteViewItem::OnMouseButtonDoubleClick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 116 · function

```
FReply SPaletteViewItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат WidgetViewModel->Template->OnDoubleClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает WidgetViewModel->Template->OnDoubleClicked()
```

<a id="sym-1110483"></a>

## SPaletteView::Construct

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 121 · function

```
void SPaletteView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 121–183

```
123 Записывает в BlueprintEditor значение InBlueprintEditor
125 Объявляет — UBlueprint* BP = InBlueprintEditor->GetBlueprintObj();
126 Записывает в PaletteViewModel значение InBlueprintEditor->GetPaletteViewModel()
129 Вызывает PaletteViewModel->OnUpdating.AddRaw(this, &SPaletteView::OnViewModelUpdating)
130 Вызывает PaletteViewModel->OnUpdated.AddRaw(this, &SPaletteView::OnViewModelUpdated)
132 Записывает в WidgetFilter значение MakeShareable(new WidgetViewModelTextFilter( WidgetViewModelTextFilter::FItemToStringArray::CreateSP(this, &SPaletteView::GetWidgetFilterStrings)))
135 Записывает в FilterHandler значение MakeShareable(new PaletteFilterHandler())
136 Вызывает FilterHandler->SetFilter(WidgetFilter.Get())
137 Вызывает FilterHandler->SetRootItems(&(PaletteViewModel->GetWidgetViewModels()), &TreeWidgetViewModels)
138 Вызывает FilterHandler->SetGetChildrenDelegate(PaletteFilterHandler::FOnGetChildren::CreateRaw(this, &SPaletteView::OnGetChildren))
140 Вызывает SAssignNew(WidgetTemplatesView, STreeView< TSharedPtr<FWidgetViewModel> >) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SPaletteView::OnGenerateWidgetTemplateItem) .OnGetChildren(FilterHandler.ToSharedRef(), &PaletteFilterHandler::OnGetFilteredChildren) .OnSelectionChanged(this, &SPaletteView::WidgetPalette_OnSelectionChanged) .OnMouseButtonClick(this, &SPaletteView::WidgetPalette_OnClick) .TreeItemsSource(&TreeWidgetViewModels)
149 Вызывает FilterHandler->SetTreeView(WidgetTemplatesView.Get())
151 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) .AutoHeight() [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("SearchPalette", "Search Palette")) .OnTextChanged(this, &SPaletteView::OnSearchChanged) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, WidgetTemplatesView.ToSharedRef()) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ WidgetTemplatesView.ToSharedRef() ] ] ] ]
179 Записывает в bRefreshRequested значение true
181 Вызывает PaletteViewModel->Update()
182 Вызывает LoadItemExpansion()
```

<a id="sym-1110484"></a>

## SPaletteView::~SPaletteView

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 185 · function

```
SPaletteView::~SPaletteView()
```

AST · строки 185–200

```
188 Вызывает PaletteViewModel->OnUpdating.RemoveAll(this)
189 Вызывает PaletteViewModel->OnUpdated.RemoveAll(this)
193 Если (FilterHandler->GetIsEnabled())
195   Вызывает FilterHandler->SetIsEnabled(false)
196   Вызывает FilterHandler->RefreshAndFilterTree()
199 Вызывает SaveItemExpansion()
```

<a id="sym-1110485"></a>

## SPaletteView::OnSearchChanged

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 202 · function

```
void SPaletteView::OnSearchChanged(const FText & InFilterText)
```

AST · строки 202–209

```
204 Записывает в bRefreshRequested значение true
205 Вызывает FilterHandler->SetIsEnabled(!InFilterText.IsEmpty())
206 Вызывает WidgetFilter->SetRawFilterText(InFilterText)
207 Вызывает SearchBoxPtr->SetError(WidgetFilter->GetFilterErrorText())
208 Вызывает PaletteViewModel->SetSearchText(InFilterText)
```

<a id="sym-1110486"></a>

## SPaletteView::WidgetPalette_OnClick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 211 · function

```
void SPaletteView::WidgetPalette_OnClick(TSharedPtr<FWidgetViewModel> SelectedItem)
```

AST · строки 211–230

```
213 Если (!SelectedItem.IsValid())
215   Завершает вызов без значения
219 Если (SelectedItem->IsCategory())
221   Если (TSharedPtr<FWidgetHeaderViewModel> CategoryHeader = StaticCastSharedPtr<FWidgetHeaderViewModel>(SelectedItem))
223     Если (TSharedPtr<ITableRow> TableRow = WidgetTemplatesView->WidgetFromItem(CategoryHeader))
225       Вызывает TableRow->ToggleExpansion()
228   Завершает вызов без значения
```

<a id="sym-1110487"></a>

## SPaletteView::WidgetPalette_OnSelectionChanged

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 232 · function

```
void SPaletteView::WidgetPalette_OnSelectionChanged(TSharedPtr<FWidgetViewModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 232–271

```
234 Если (!SelectedItem.IsValid())
236   Завершает вызов без значения
240 Вызывает BlueprintEditor.Pin()->SetSelectedTemplate(nullptr)
241 Вызывает BlueprintEditor.Pin()->SetSelectedUserWidget(FAssetData())
244 Если (!SelectedItem->IsTemplate())
246   Завершает вызов без значения
249 Объявляет — TSharedPtr<FWidgetTemplateViewModel> SelectedTemplate = StaticCastSharedPtr<FWidgetTemplateViewModel>(SelectedItem);
250 Если (SelectedTemplate.IsValid())
252   Объявляет — TSharedPtr<FWidgetTemplateClass> TemplateClass = StaticCastSharedPtr<FWidgetTemplateClass>(SelectedTemplate->Template);
253   Если (TemplateClass.IsValid())
255     Если (TemplateClass->GetWidgetClass().IsValid())
257       Вызывает BlueprintEditor.Pin()->SetSelectedTemplate(TemplateClass->GetWidgetClass())
259     Иначе
261       Объявляет — TSharedPtr<FWidgetTemplateBlueprintClass> UserCreatedTemplate = StaticCastSharedPtr<FWidgetTemplateBlueprintClass>(TemplateClass);
262       Если (UserCreatedTemplate.IsValid())
265         Объявляет — FAssetData UserCreatedWidget = UserCreatedTemplate->GetWidgetAssetData();
266         Вызывает BlueprintEditor.Pin()->SetSelectedUserWidget(UserCreatedWidget)
```

<a id="sym-1110488"></a>

## SPaletteView::GetSelectedTemplateWidget

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 273 · function

```
TSharedPtr<FWidgetTemplate> SPaletteView::GetSelectedTemplateWidget() const
```

AST · строки 273–285

```
275 Объявляет — TArray<TSharedPtr<FWidgetViewModel>> SelectedTemplates = WidgetTemplatesView.Get()->GetSelectedItems();
276 Если (SelectedTemplates.Num() == 1)
278   Объявляет — TSharedPtr<FWidgetTemplateViewModel> TemplateViewModel = StaticCastSharedPtr<FWidgetTemplateViewModel>(SelectedTemplates[0]);
279   Если (TemplateViewModel.IsValid())
281     Возвращает TemplateViewModel->Template
284 Возвращает nullptr
```

<a id="sym-1110489"></a>

## SPaletteView::LoadItemExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 287 · function

```
void SPaletteView::LoadItemExpansion()
```

AST · строки 287–298

```
290 Перебор — for ( TSharedPtr<FWidgetViewModel>& ViewModel : PaletteViewModel->GetWidgetViewModels())
292   Объявляет — bool IsExpanded;
293   Если ( GConfig->GetBool(TEXT("WidgetTemplatesExpanded"), *ViewModel->GetName().ToString(), IsExpanded, GEditorPerProjectIni) && IsExpanded )
295     Вызывает WidgetTemplatesView->SetItemExpansion(ViewModel, true)
```

<a id="sym-1110490"></a>

## SPaletteView::SaveItemExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 300 · function

```
void SPaletteView::SaveItemExpansion()
```

AST · строки 300–308

```
303 Перебор — for ( TSharedPtr<FWidgetViewModel>& ViewModel : PaletteViewModel->GetWidgetViewModels() )
305   Объявляет — const bool IsExpanded = WidgetTemplatesView->IsItemExpanded(ViewModel);
306   Вызывает GConfig->SetBool(TEXT("WidgetTemplatesExpanded"), *ViewModel->GetName().ToString(), IsExpanded, GEditorPerProjectIni)
```

<a id="sym-1110491"></a>

## SPaletteView::OnGetChildren

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 310 · function

```
void SPaletteView::OnGetChildren(TSharedPtr<FWidgetViewModel> Item,TArray<TSharedPtr<FWidgetViewModel>> & Children)
```

Возвращает результат Item->GetChildren с аргументами Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает Item->GetChildren(Children)
```

<a id="sym-1110492"></a>

## SPaletteView::OnGenerateWidgetTemplateItem

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 315 · function

```
TSharedRef<ITableRow> SPaletteView::OnGenerateWidgetTemplateItem(TSharedPtr<FWidgetViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат Item->BuildRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает Item->BuildRow(OwnerTable)
```

<a id="sym-1110493"></a>

## SPaletteView::OnViewModelUpdating

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 320 · function

```
void SPaletteView::OnViewModelUpdating()
```

Передаёт управление WidgetTemplatesView->GetExpandedItems с аргументами ExpandedItems. Сам вызов записан как отдельная инструкция.

AST · строки 320–324

```
323 Вызывает WidgetTemplatesView->GetExpandedItems(ExpandedItems)
```

<a id="sym-1110494"></a>

## SPaletteView::OnViewModelUpdated

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 326 · function

```
void SPaletteView::OnViewModelUpdated()
```

AST · строки 326–342

```
328 Записывает в bRefreshRequested значение true
331 Перебор — for (TSharedPtr<FWidgetViewModel>& ExpandedItem : ExpandedItems)
333   Перебор — for (TSharedPtr<FWidgetViewModel>& ViewModel : PaletteViewModel->GetWidgetViewModels())
335     Если (ViewModel->GetName().EqualTo(ExpandedItem->GetName()) || ViewModel->ShouldForceExpansion())
337       Вызывает WidgetTemplatesView->SetItemExpansion(ViewModel, true)
341 Вызывает ExpandedItems.Reset()
```

<a id="sym-1110495"></a>

## SPaletteView::Tick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 344 · function

```
void SPaletteView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 344–351

```
346 Если (bRefreshRequested)
348   Записывает в bRefreshRequested значение false
349   Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1110496"></a>

## SPaletteView::GetWidgetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteView.cpp, строка 353 · function

```
void SPaletteView::GetWidgetFilterStrings(TSharedPtr<FWidgetViewModel> WidgetViewModel,TArray<FString> & OutStrings)
```

Передаёт управление WidgetViewModel->GetFilterStrings с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает WidgetViewModel->GetFilterStrings(OutStrings)
```

<a id="sym-1110497"></a>

## SPaletteViewItem::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 25 · function

```
SPaletteViewItem::SLATE_BEGIN_ARGS(SPaletteViewItem)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1110498"></a>

## SPaletteViewItem::SLATE_ATTRIBUTE

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 28 · prototype

```
SPaletteViewItem::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current text to highlight
```

<a id="sym-1110499"></a>

## SPaletteViewItem::GetFavoriteToggleToolTipText

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 45 · prototype

```
FText SPaletteViewItem::GetFavoriteToggleToolTipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110477)

Комментарий исходника

```
Retrieves tooltip that describes the current favorited state 

@return Text describing what this toggle will do when you click on it.
```

<a id="sym-1110500"></a>

## SPaletteViewItem::GetFavoritedState

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 53 · prototype

```
ECheckBoxState SPaletteViewItem::GetFavoritedState() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110478)

Комментарий исходника

```
Checks on the associated action's favorite state, and returns a
corresponding checkbox state to match.

@return ECheckBoxState::Checked if the associated action is already favorited, ECheckBoxState::Unchecked if not.
```

<a id="sym-1110501"></a>

## SPaletteViewItem::OnFavoriteToggled

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 61 · prototype

```
void SPaletteViewItem::OnFavoriteToggled(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110479)

Комментарий исходника

```
Triggers when the user clicks this toggle, adds or removes the associated
action to the user's favorites.

@param  InNewState	The new state that the user set the checkbox to.
```

<a id="sym-1110502"></a>

## SPaletteViewItem::GetFavoritedStateVisibility

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 63 · prototype

```
EVisibility SPaletteViewItem::GetFavoritedStateVisibility() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110480)

<a id="sym-1110503"></a>

## SPaletteViewItem::OnMouseButtonDoubleClick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 65 · prototype

```
FReply SPaletteViewItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110482)

<a id="sym-1110504"></a>

## SPaletteView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 78 · function

```
SPaletteView::SLATE_BEGIN_ARGS(SPaletteView)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1110505"></a>

## SPaletteView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 79 · prototype

```
SPaletteView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1110506"></a>

## SPaletteView::~SPaletteView

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 82 · prototype

```
SPaletteView::~SPaletteView()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110484)

<a id="sym-1110507"></a>

## SPaletteView::Tick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 84 · prototype

```
void SPaletteView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110495)

<a id="sym-1110508"></a>

## SPaletteView::GetSearchText

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 87 · prototype

```
FText SPaletteView::GetSearchText() const
```

Комментарий исходника

```
Gets the text currently displayed in the search box.
```

<a id="sym-1110509"></a>

## SPaletteView::WidgetPalette_OnClick

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 90 · prototype

```
void SPaletteView::WidgetPalette_OnClick(TSharedPtr<FWidgetViewModel> SelectedItem)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110486)

Комментарий исходника

```
On item clicked in palette view
```

<a id="sym-1110510"></a>

## SPaletteView::WidgetPalette_OnSelectionChanged

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 93 · prototype

```
void SPaletteView::WidgetPalette_OnSelectionChanged(TSharedPtr<FWidgetViewModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110487)

Комментарий исходника

```
On Selected template widget changed in palette view
```

<a id="sym-1110511"></a>

## SPaletteView::GetSelectedTemplateWidget

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 96 · prototype

```
TSharedPtr<FWidgetTemplate> SPaletteView::GetSelectedTemplateWidget() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110488)

Комментарий исходника

```
Gets the selected template widget in palette
```

<a id="sym-1110512"></a>

## SPaletteView::OnGetChildren

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 100 · prototype

```
void SPaletteView::OnGetChildren(TSharedPtr<FWidgetViewModel> Item,TArray<TSharedPtr<FWidgetViewModel>> & Children)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110491)

<a id="sym-1110513"></a>

## SPaletteView::OnGenerateWidgetTemplateItem

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 101 · prototype

```
TSharedRef<ITableRow> SPaletteView::OnGenerateWidgetTemplateItem(TSharedPtr<FWidgetViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110492)

<a id="sym-1110514"></a>

## SPaletteView::OnSearchChanged

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 104 · prototype

```
void SPaletteView::OnSearchChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110485)

Комментарий исходника

```
Called when the filter text is changed.
```

<a id="sym-1110515"></a>

## SPaletteView::OnViewModelUpdating

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 106 · prototype

```
void SPaletteView::OnViewModelUpdating()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110493)

<a id="sym-1110516"></a>

## SPaletteView::OnViewModelUpdated

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 107 · prototype

```
void SPaletteView::OnViewModelUpdated()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110494)

<a id="sym-1110517"></a>

## SPaletteView::LoadItemExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 111 · prototype

```
void SPaletteView::LoadItemExpansion()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110489)

Комментарий исходника

```
Load the expansion state for the TreeView
```

<a id="sym-1110518"></a>

## SPaletteView::SaveItemExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 114 · prototype

```
void SPaletteView::SaveItemExpansion()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110490)

Комментарий исходника

```
Save the expansion state for the TreeView
```

<a id="sym-1110519"></a>

## SPaletteView::GetWidgetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteView.h, строка 117 · prototype

```
void SPaletteView::GetWidgetFilterStrings(TSharedPtr<FWidgetViewModel> WidgetViewModel,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110496)

Комментарий исходника

```
Gets an array of strings used for filtering/searching the specified widget.
```

<a id="sym-1110520"></a>

## FWidgetTemplateViewModel::FWidgetTemplateViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 36 · function

```
FWidgetTemplateViewModel::FWidgetTemplateViewModel()
```

AST · строки 36–40

```
37 Инициализирует — : FavortiesViewModel(nullptr), bIsFavorite(false)
39 Пустое тело функции.
```

<a id="sym-1110521"></a>

## FWidgetTemplateViewModel::GetName

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 42 · function

```
FText FWidgetTemplateViewModel::GetName() const
```

AST · строки 42–45

```
44 Возвращает Template->Name
```

<a id="sym-1110522"></a>

## FWidgetTemplateViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 47 · function

```
bool FWidgetTemplateViewModel::IsTemplate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-1110523"></a>

## FWidgetTemplateViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 52 · function

```
void FWidgetTemplateViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

Передаёт управление Template->GetFilterStrings с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Template->GetFilterStrings(OutStrings)
```

<a id="sym-1110524"></a>

## FWidgetTemplateViewModel::BuildRow

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 57 · function

```
TSharedRef<ITableRow> FWidgetTemplateViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 57–66

```
59 Возвращает SNew(STableRow<TSharedPtr<FWidgetViewModel>>, OwnerTable) .Padding(2.0f) .OnDragDetected(this, &FWidgetTemplateViewModel::OnDraggingWidgetTemplateItem) [ SNew(SPaletteViewItem, SharedThis(this)) .HighlightText(FavortiesViewModel, &FWidgetCatalogViewModel::GetSearchText) ]
```

<a id="sym-1110525"></a>

## FWidgetTemplateViewModel::OnDraggingWidgetTemplateItem

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 68 · function

```
FReply FWidgetTemplateViewModel::OnDraggingWidgetTemplateItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 68–71

```
70 Возвращает FReply::Handled().BeginDragDrop(FWidgetTemplateDragDropOp::New(Template))
```

<a id="sym-1110526"></a>

## FWidgetTemplateViewModel::AddToFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 73 · function

```
void FWidgetTemplateViewModel::AddToFavorites()
```

AST · строки 73–77

```
75 Записывает в bIsFavorite значение true
76 Вызывает FavortiesViewModel->AddToFavorites(this)
```

<a id="sym-1110527"></a>

## FWidgetTemplateViewModel::RemoveFromFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 79 · function

```
void FWidgetTemplateViewModel::RemoveFromFavorites()
```

AST · строки 79–83

```
81 Записывает в bIsFavorite значение false
82 Вызывает FavortiesViewModel->RemoveFromFavorites(this)
```

<a id="sym-1110528"></a>

## FWidgetHeaderViewModel::BuildRow

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 85 · function

```
TSharedRef<ITableRow> FWidgetHeaderViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 85–97

```
87 Возвращает SNew(STableRow<TSharedPtr<FWidgetViewModel>>, OwnerTable) .Style(FAppStyle::Get(), "UMGEditor.PaletteHeader") .Padding(5.0f) .ShowSelection(false) [ SNew(STextBlock) .TransformPolicy(ETextTransformPolicy::ToUpper) .Text(GroupName) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) ]
```

<a id="sym-1110529"></a>

## FWidgetHeaderViewModel::GetChildren

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 99 · function

```
void FWidgetHeaderViewModel::GetChildren(TArray<TSharedPtr<FWidgetViewModel>> & OutChildren)
```

AST · строки 99–105

```
101 Перебор — for (TSharedPtr<FWidgetViewModel>& Child : Children)
103   Вызывает OutChildren.Add(Child)
```

<a id="sym-1110530"></a>

## FWidgetCatalogViewModel::FWidgetCatalogViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 107 · function

```
FWidgetCatalogViewModel::FWidgetCatalogViewModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 107–114

```
108 Инициализирует — : bRebuildRequested(true)
110 Записывает в BlueprintEditor значение InBlueprintEditor
112 Записывает в FavoriteHeader значение MakeShareable(new FWidgetHeaderViewModel())
113 Записывает в FavoriteHeader->GroupName значение LOCTEXT("Favorites", "Favorites")
```

<a id="sym-1110531"></a>

## FWidgetCatalogViewModel::RegisterToEvents

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 116 · function

```
void FWidgetCatalogViewModel::RegisterToEvents()
```

AST · строки 116–129

```
119 Вызывает GEditor->OnBlueprintReinstanced().AddRaw(this, &FWidgetCatalogViewModel::OnBlueprintReinstanced)
120 Вызывает FEditorDelegates::OnAssetsDeleted.AddSP(this, &FWidgetCatalogViewModel::HandleOnAssetsDeleted)
121 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddSP(this, &FWidgetCatalogViewModel::OnReloadComplete)
124 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FWidgetCatalogViewModel::OnObjectsReplaced)
127 Объявляет — UWidgetPaletteFavorites* Favorites = GetDefault<UWidgetDesignerSettings>()->Favorites;
128 Вызывает Favorites->OnFavoritesUpdated.AddSP(this, &FWidgetCatalogViewModel::OnFavoritesUpdated)
```

<a id="sym-1110532"></a>

## FWidgetCatalogViewModel::~FWidgetCatalogViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 131 · function

```
FWidgetCatalogViewModel::~FWidgetCatalogViewModel()
```

AST · строки 131–140

```
133 Вызывает GEditor->OnBlueprintReinstanced().RemoveAll(this)
134 Вызывает FEditorDelegates::OnAssetsDeleted.RemoveAll(this)
135 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
136 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
138 Объявляет — UWidgetPaletteFavorites* Favorites = GetDefault<UWidgetDesignerSettings>()->Favorites;
139 Вызывает Favorites->OnFavoritesUpdated.RemoveAll(this)
```

<a id="sym-1110533"></a>

## FWidgetCatalogViewModel::Update

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 142 · function

```
void FWidgetCatalogViewModel::Update()
```

AST · строки 142–151

```
144 Если (bRebuildRequested)
146   Вызывает OnUpdating.Broadcast()
147   Вызывает BuildWidgetList()
148   Записывает в bRebuildRequested значение false
149   Вызывает OnUpdated.Broadcast()
```

<a id="sym-1110534"></a>

## FWidgetCatalogViewModel::GetBlueprint

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 153 · function

```
UWidgetBlueprint * FWidgetCatalogViewModel::GetBlueprint() const
```

AST · строки 153–162

```
155 Если (BlueprintEditor.IsValid())
157   Объявляет — UBlueprint* BP = BlueprintEditor.Pin()->GetBlueprintObj();
158   Возвращает Cast<UWidgetBlueprint>(BP)
161 Возвращает NULL
```

<a id="sym-1110535"></a>

## FWidgetCatalogViewModel::BuildWidgetList

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 164 · function

```
void FWidgetCatalogViewModel::BuildWidgetList()
```

AST · строки 164–216

```
167 Вызывает WidgetViewModels.Reset()
168 Вызывает WidgetTemplateCategories.Reset()
171 Вызывает BuildClassWidgetList()
174 Объявляет — bool bHasFavorites = FavoriteHeader->Children.Num() != 0;
175 Вызывает FavoriteHeader->Children.Reset()
180 Объявляет — UWidgetPaletteFavorites* FavoritesPalette = GetDefault<UWidgetDesignerSettings>()->Favorites;
181 Объявляет — TArray<FString> FavoritesList = FavoritesPalette->GetFavorites();
184 Перебор — for (auto& Entry : WidgetTemplateCategories)
186   Вызывает BuildWidgetTemplateCategory(Entry.Key, Entry.Value, FavoritesList)
190 Перебор — for (const FString& FavoriteName : FavoritesList)
192   Вызывает FavoritesPalette->Remove(FavoriteName)
197 Вызывает WidgetViewModels.Sort([] (TSharedPtr<FWidgetViewModel> L, TSharedPtr<FWidgetViewModel> R) { return R->GetName().CompareTo(L->GetName()) > 0; })
200 Если (FavoriteHeader->Children.Num() != 0)
203   Вызывает FavoriteHeader->SetForceExpansion(!bHasFavorites)
204   Вызывает FavoriteHeader->Children.Sort([](TSharedPtr<FWidgetViewModel> L, TSharedPtr<FWidgetViewModel> R) { return R->GetName().CompareTo(L->GetName()) > 0; })
205   Вызывает WidgetViewModels.Insert(FavoriteHeader, 0)
209 Объявляет — TSharedPtr<FWidgetViewModel>* advancedSectionPtr = WidgetViewModels.FindByPredicate([](TSharedPtr<FWidgetViewModel> widget) {return widget->GetName().CompareTo(LOCTEXT("Advanced", "Advanced")) == 0; });
210 Если (advancedSectionPtr)
212   Объявляет — TSharedPtr<FWidgetViewModel> advancedSection = *advancedSectionPtr;
213   Вызывает WidgetViewModels.Remove(advancedSection)
214   Вызывает WidgetViewModels.Push(advancedSection)
```

<a id="sym-1110536"></a>

## FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10102

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 197 · function

```
FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10102(TSharedPtr<FWidgetViewModel> L, TSharedPtr<FWidgetViewModel> R)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает R->GetName().CompareTo(L->GetName()) > 0
```

<a id="sym-1110537"></a>

## FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10202

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 204 · function

```
FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10202(TSharedPtr<FWidgetViewModel> L, TSharedPtr<FWidgetViewModel> R)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает R->GetName().CompareTo(L->GetName()) > 0
```

<a id="sym-1110538"></a>

## FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10302

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 209 · function

```
FWidgetCatalogViewModel::BuildWidgetList::__anonf672a2c10302(TSharedPtr<FWidgetViewModel> widget)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает widget->GetName().CompareTo(LOCTEXT("Advanced", "Advanced")) == 0
```

<a id="sym-1110539"></a>

## FWidgetCatalogViewModel::BuildClassWidgetList

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 218 · function

```
void FWidgetCatalogViewModel::BuildClassWidgetList()
```

AST · строки 218–358

```
220 Объявляет — const UClass* ActiveWidgetBlueprintClass = GetBlueprint()->GeneratedClass;
221 Объявляет — FName ActiveWidgetBlueprintClassName = ActiveWidgetBlueprintClass->GetFName();
222 Объявляет — TSharedPtr<FWidgetBlueprintEditor> PinnedBPEditor = BlueprintEditor.Pin();
224 Если (!PinnedBPEditor)
226   Завершает вызов без значения
230 Объявляет — TArray<UClass*> Widgets;
231 Вызывает GetDerivedClasses(UWidget::StaticClass(), Widgets)
232 Объявляет — TSet<FName> ProcessedPackages;
233 Перебор — for (UClass* WidgetClass : Widgets)
235   Объявляет — const bool bIsSameClass = WidgetClass->GetFName() == ActiveWidgetBlueprintClassName;
236   Если (bIsSameClass)
238     Переходит к следующей итерации — continue;
242   Вызывает ProcessedPackages.Add(WidgetClass->GetPackage()->GetFName())
243   Если (!FWidgetBlueprintEditorUtils::IsUsableWidgetClass(WidgetClass, PinnedBPEditor.ToSharedRef()))
245     Переходит к следующей итерации — continue;
248   Если (WidgetClass->HasAnyClassFlags(CLASS_HideDropDown | CLASS_Hidden))
250     Переходит к следующей итерации — continue;
253   Если (WidgetClass->IsChildOf(UUserWidget::StaticClass()))
255     Вызывает AddWidgetTemplate(MakeShared<FWidgetTemplateBlueprintClass>(FAssetData(WidgetClass), WidgetClass))
257   Иначе
260     Вызывает AddWidgetTemplate(MakeShared<FWidgetTemplateClass>(WidgetClass))
265 Объявляет — const FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"));
266 Если (!AssetRegistryModule)
268   Завершает вызов без значения
271 Объявляет — TArray<FAssetData> AllWidgetClassAssetData;
272 Вызывает UAssetRegistryHelpers::GetDerivedClassAssetData( { UWidget::StaticClass()->GetClassPathName() }, AllWidgetClassAssetData )
283 Перебор — for (const FAssetData& BPAssetData : AllWidgetClassAssetData)
285   Объявляет — const bool bIsSameClass = BPAssetData.AssetName == ActiveWidgetBlueprintClassName;
286   Если (bIsSameClass)
288     Переходит к следующей итерации — continue;
292   Если (ProcessedPackages.Contains(BPAssetData.PackageName))
294     Переходит к следующей итерации — continue;
297   Вызывает ProcessedPackages.Add(BPAssetData.PackageName)
298   Объявляет — TValueOrError<FWidgetBlueprintEditorUtils::FUsableWidgetClassResult, void> Usable = FWidgetBlueprintEditorUtils::IsUsableWidgetClass(BPAssetData, PinnedBPEditor.ToSharedRef());
299   Если (Usable.HasError())
301     Переходит к следующей итерации — continue;
304   Если ((Usable.GetValue().AssetClassFlags & (CLASS_Hidden | CLASS_HideDropDown)) != 0)
306     Переходит к следующей итерации — continue;
309   Если (Usable.GetValue().NativeParentClass->IsChildOf(UUserWidget::StaticClass()))
311     Вызывает AddWidgetTemplate(MakeShared<FWidgetTemplateBlueprintClass>(BPAssetData, nullptr))
313   Иначе
315     Вызывает AddWidgetTemplate(MakeShared<FWidgetTemplateClass>(BPAssetData, nullptr))
319 Объявляет — TArray<FAssetData> AllGeneratedBPsAssetData;
325 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(BlueprintEditor)->bUseEditorConfigPaletteFiltering)
327   Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule->Get();
328   Вызывает AssetRegistry.GetAssetsByClass(UBlueprintGeneratedClass::StaticClass()->GetClassPathName(), AllGeneratedBPsAssetData, true)
331 Перебор — for (const FAssetData& BPAssetData : AllGeneratedBPsAssetData)
333   Объявляет — const bool bIsSameClass = BPAssetData.AssetName == ActiveWidgetBlueprintClassName;
334   Если (bIsSameClass)
336     Переходит к следующей итерации — continue;
340   Если (BPAssetData.IsAssetLoaded())
342     Переходит к следующей итерации — continue;
345   Объявляет — TValueOrError<FWidgetBlueprintEditorUtils::FUsableWidgetClassResult, void> Usable = FWidgetBlueprintEditorUtils::IsUsableWidgetClass(BPAssetData, PinnedBPEditor.ToSharedRef());
346   Если (Usable.HasError())
348     Переходит к следующей итерации — continue;
351   Если ((Usable.GetValue().AssetClassFlags & (CLASS_Hidden | CLASS_HideDropDown)) != 0)
353     Переходит к следующей итерации — continue;
356   Вызывает AddWidgetTemplate(MakeShared<FWidgetTemplateBlueprintClass>(BPAssetData, nullptr))
```

<a id="sym-1110540"></a>

## FWidgetCatalogViewModel::AddHeader

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 360 · function

```
void FWidgetCatalogViewModel::AddHeader(TSharedPtr<FWidgetHeaderViewModel> & Header)
```

Передаёт управление WidgetViewModels.Add с аргументами Header. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает WidgetViewModels.Add(Header)
```

<a id="sym-1110541"></a>

## FWidgetCatalogViewModel::AddToFavoriteHeader

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 365 · function

```
void FWidgetCatalogViewModel::AddToFavoriteHeader(TSharedPtr<FWidgetTemplateViewModel> & Favorite)
```

AST · строки 365–371

```
367 Если (FavoriteHeader)
369   Вызывает FavoriteHeader->Children.Add(Favorite)
```

<a id="sym-1110542"></a>

## FWidgetCatalogViewModel::AddWidgetTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 373 · function

```
void FWidgetCatalogViewModel::AddWidgetTemplate(TSharedPtr<FWidgetTemplate> Template)
```

AST · строки 373–389

```
375 Объявляет — FString Category = *Template->GetCategory().ToString();
378 Объявляет — const TArray<FString>& CategoriesToHide = FWidgetBlueprintEditorUtils::GetRelevantSettings(BlueprintEditor)->CategoriesToHide;
380 Перебор — for (const FString& CategoryName : CategoriesToHide)
382   Если (Category == CategoryName)
384     Завершает вызов без значения
387 Объявляет — WidgetTemplateArray& Group = WidgetTemplateCategories.FindOrAdd(Category);
388 Вызывает Group.Add(Template)
```

<a id="sym-1110543"></a>

## FWidgetCatalogViewModel::OnObjectsReplaced

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 391 · function

```
void FWidgetCatalogViewModel::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-1110544"></a>

## FWidgetCatalogViewModel::OnBlueprintReinstanced

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 395 · function

```
void FWidgetCatalogViewModel::OnBlueprintReinstanced()
```

Выполняет присваивание bRebuildRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в bRebuildRequested значение true
```

<a id="sym-1110545"></a>

## FWidgetCatalogViewModel::OnFavoritesUpdated

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 400 · function

```
void FWidgetCatalogViewModel::OnFavoritesUpdated()
```

Выполняет присваивание bRebuildRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–403

```
402 Записывает в bRebuildRequested значение true
```

<a id="sym-1110546"></a>

## FWidgetCatalogViewModel::OnReloadComplete

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 405 · function

```
void FWidgetCatalogViewModel::OnReloadComplete(EReloadCompleteReason Reason)
```

Выполняет присваивание bRebuildRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в bRebuildRequested значение true
```

<a id="sym-1110547"></a>

## FWidgetCatalogViewModel::HandleOnAssetsDeleted

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 410 · function

```
void FWidgetCatalogViewModel::HandleOnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

AST · строки 410–419

```
412 Перебор — for (const UClass* DeletedAssetClass : DeletedAssetClasses)
414   Если ((DeletedAssetClass == nullptr) || DeletedAssetClass->IsChildOf(UWidgetBlueprint::StaticClass()))
416     Записывает в bRebuildRequested значение true
```

<a id="sym-1110548"></a>

## FPaletteViewModel::BuildWidgetTemplateCategory

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 421 · function

```
void FPaletteViewModel::BuildWidgetTemplateCategory(FString & Category,TArray<TSharedPtr<FWidgetTemplate>> & Templates,TArray<FString> & FavoritesList)
```

AST · строки 421–455

```
423 Объявляет — TSharedPtr<FWidgetHeaderViewModel> Header = MakeShareable(new FWidgetHeaderViewModel());
424 Записывает в Header->GroupName значение FText::FromString(Category)
425 Перебор — for (auto& Template : Templates)
427   Объявляет — TSharedPtr<FWidgetTemplateViewModel> TemplateViewModel = MakeShareable(new FWidgetTemplateViewModel());
428   Записывает в TemplateViewModel->Template значение Template
429   Записывает в TemplateViewModel->FavortiesViewModel значение this
430   Вызывает Header->Children.Add(TemplateViewModel)
433   Объявляет — int32 index = FavoritesList.Find(Template->Name.ToString());
434   Если (index != INDEX_NONE)
436     Вызывает TemplateViewModel->SetFavorite()
439     Объявляет — TSharedPtr<FWidgetTemplateViewModel> FavoriteTemplateViewModel = MakeShareable(new FWidgetTemplateViewModel());
440     Записывает в FavoriteTemplateViewModel->Template значение Template
441     Записывает в FavoriteTemplateViewModel->FavortiesViewModel значение this
442     Вызывает FavoriteTemplateViewModel->SetFavorite()
444     Вызывает AddToFavoriteHeader(FavoriteTemplateViewModel)
447     Вызывает FavoritesList.RemoveAt(index)
452 Вызывает Header->Children.Sort([](const TSharedPtr<FWidgetViewModel>& L, const TSharedPtr<FWidgetViewModel>& R) { return R->GetName().CompareTo(L->GetName()) > 0; })
454 Вызывает AddHeader(Header)
```

<a id="sym-1110549"></a>

## FPaletteViewModel::BuildWidgetTemplateCategory::__anonf672a2c10402

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 452 · function

```
FPaletteViewModel::BuildWidgetTemplateCategory::__anonf672a2c10402(const TSharedPtr<FWidgetViewModel>& L, const TSharedPtr<FWidgetViewModel>& R)
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — []
452 Возвращает R->GetName().CompareTo(L->GetName()) > 0
```

<a id="sym-1110550"></a>

## FWidgetCatalogViewModel::AddToFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 457 · function

```
void FWidgetCatalogViewModel::AddToFavorites(const FWidgetTemplateViewModel * WidgetTemplateViewModel)
```

AST · строки 457–461

```
459 Объявляет — UWidgetPaletteFavorites* Favorites = GetDefault<UWidgetDesignerSettings>()->Favorites;
460 Вызывает Favorites->Add(WidgetTemplateViewModel->GetName().ToString())
```

<a id="sym-1110551"></a>

## FWidgetCatalogViewModel::RemoveFromFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.cpp, строка 463 · function

```
void FWidgetCatalogViewModel::RemoveFromFavorites(const FWidgetTemplateViewModel * WidgetTemplateViewModel)
```

AST · строки 463–467

```
465 Объявляет — UWidgetPaletteFavorites* Favorites = GetDefault<UWidgetDesignerSettings>()->Favorites;
466 Вызывает Favorites->Remove(WidgetTemplateViewModel->GetName().ToString())
```

<a id="sym-1110552"></a>

## FWidgetViewModel::~FWidgetViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 22 · prototype

```
FWidgetViewModel::~FWidgetViewModel()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110553"></a>

## FWidgetViewModel::GetName

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 24 · prototype

```
FText FWidgetViewModel::GetName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110554"></a>

## FWidgetViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 26 · prototype

```
bool FWidgetViewModel::IsTemplate() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110555"></a>

## FWidgetViewModel::IsCategory

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 28 · function

```
bool FWidgetViewModel::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-1110556"></a>

## FWidgetViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 34 · prototype

```
void FWidgetViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110557"></a>

## FWidgetViewModel::HasFilteredChildTemplates

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 36 · function

```
bool FWidgetViewModel::HasFilteredChildTemplates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1110558"></a>

## FWidgetViewModel::BuildRow

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 41 · prototype

```
TSharedRef<ITableRow> FWidgetViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110559"></a>

## FWidgetViewModel::GetChildren

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 43 · function

```
void FWidgetViewModel::GetChildren(TArray<TSharedPtr<FWidgetViewModel>> & OutChildren)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1110560"></a>

## FWidgetViewModel::IsFavorite

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 48 · function

```
bool FWidgetViewModel::IsFavorite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1110561"></a>

## FWidgetViewModel::SetFavorite

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 51 · function

```
void FWidgetViewModel::SetFavorite()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1110562"></a>

## FWidgetViewModel::ShouldForceExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 55 · function

```
bool FWidgetViewModel::ShouldForceExpansion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1110563"></a>

## FWidgetTemplateViewModel::FWidgetTemplateViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 61 · prototype

```
FWidgetTemplateViewModel::FWidgetTemplateViewModel()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110520)

<a id="sym-1110564"></a>

## FWidgetTemplateViewModel::GetName

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 63 · prototype

```
FText FWidgetTemplateViewModel::GetName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110521)

<a id="sym-1110565"></a>

## FWidgetTemplateViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 65 · prototype

```
bool FWidgetTemplateViewModel::IsTemplate() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110522)

<a id="sym-1110566"></a>

## FWidgetTemplateViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 67 · prototype

```
void FWidgetTemplateViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110523)

<a id="sym-1110567"></a>

## FWidgetTemplateViewModel::BuildRow

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 69 · prototype

```
TSharedRef<ITableRow> FWidgetTemplateViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110524)

<a id="sym-1110568"></a>

## FWidgetTemplateViewModel::OnDraggingWidgetTemplateItem

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 71 · prototype

```
FReply FWidgetTemplateViewModel::OnDraggingWidgetTemplateItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110525)

<a id="sym-1110569"></a>

## FWidgetTemplateViewModel::AddToFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 74 · prototype

```
void FWidgetTemplateViewModel::AddToFavorites()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110526)

Комментарий исходника

```
Add the widget template to the list of favorites
```

<a id="sym-1110570"></a>

## FWidgetTemplateViewModel::RemoveFromFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 77 · prototype

```
void FWidgetTemplateViewModel::RemoveFromFavorites()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110527)

Комментарий исходника

```
Remove the widget template from the list of favorites
```

<a id="sym-1110571"></a>

## FWidgetTemplateViewModel::IsFavorite

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 80 · function

```
bool FWidgetTemplateViewModel::IsFavorite() const
```

AST · строки 80–80

```
80 Возвращает bIsFavorite
```

<a id="sym-1110572"></a>

## FWidgetTemplateViewModel::SetFavorite

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 83 · function

```
void FWidgetTemplateViewModel::SetFavorite()
```

Выполняет присваивание bIsFavorite из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в bIsFavorite значение true
```

<a id="sym-1110573"></a>

## FWidgetHeaderViewModel::~FWidgetHeaderViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 95 · prototype

```
FWidgetHeaderViewModel::~FWidgetHeaderViewModel()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1110574"></a>

## FWidgetHeaderViewModel::GetName

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 97 · function

```
FText FWidgetHeaderViewModel::GetName() const
```

AST · строки 97–100

```
99 Возвращает GroupName
```

<a id="sym-1110575"></a>

## FWidgetHeaderViewModel::IsTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 102 · function

```
bool FWidgetHeaderViewModel::IsTemplate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-1110576"></a>

## FWidgetHeaderViewModel::IsCategory

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 107 · function

```
bool FWidgetHeaderViewModel::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–110

```
109 Возвращает true
```

<a id="sym-1110577"></a>

## FWidgetHeaderViewModel::GetFilterStrings

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 112 · function

```
void FWidgetHeaderViewModel::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 112–116

```
113 Пустое тело функции.
```

<a id="sym-1110578"></a>

## FWidgetHeaderViewModel::HasFilteredChildTemplates

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 118 · function

```
bool FWidgetHeaderViewModel::HasFilteredChildTemplates() const
```

AST · строки 118–128

```
120 Перебор — for (const TSharedPtr<FWidgetViewModel>& Child : Children)
122   Если (Child && Child->HasFilteredChildTemplates())
124     Возвращает true
127 Возвращает false
```

<a id="sym-1110579"></a>

## FWidgetHeaderViewModel::BuildRow

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 130 · prototype

```
TSharedRef<ITableRow> FWidgetHeaderViewModel::BuildRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110528)

<a id="sym-1110580"></a>

## FWidgetHeaderViewModel::GetChildren

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 132 · prototype

```
void FWidgetHeaderViewModel::GetChildren(TArray<TSharedPtr<FWidgetViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110529)

<a id="sym-1110581"></a>

## FWidgetHeaderViewModel::ShouldForceExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 134 · function

```
bool FWidgetHeaderViewModel::ShouldForceExpansion() const
```

AST · строки 134–134

```
134 Возвращает bForceExpansion
```

<a id="sym-1110582"></a>

## FWidgetHeaderViewModel::SetForceExpansion

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 136 · function

```
void FWidgetHeaderViewModel::SetForceExpansion(bool bInForceExpansion)
```

Выполняет присваивание bForceExpansion из bInForceExpansion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в bForceExpansion значение bInForceExpansion
```

<a id="sym-1110583"></a>

## FWidgetCatalogViewModel::FWidgetCatalogViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 154 · prototype

```
FWidgetCatalogViewModel::FWidgetCatalogViewModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110530)

<a id="sym-1110584"></a>

## FWidgetCatalogViewModel::~FWidgetCatalogViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 155 · prototype

```
FWidgetCatalogViewModel::~FWidgetCatalogViewModel()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110532)

<a id="sym-1110585"></a>

## FWidgetCatalogViewModel::RegisterToEvents

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 158 · prototype

```
void FWidgetCatalogViewModel::RegisterToEvents()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110531)

Комментарий исходника

```
Register the View Model to events that should trigger a update
```

<a id="sym-1110586"></a>

## FWidgetCatalogViewModel::Update

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 161 · prototype

```
void FWidgetCatalogViewModel::Update()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110533)

Комментарий исходника

```
Update the view model if needed and returns true if it did.
```

<a id="sym-1110587"></a>

## FWidgetCatalogViewModel::NeedUpdate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 164 · function

```
bool FWidgetCatalogViewModel::NeedUpdate() const
```

AST · строки 164–164

```
164 Возвращает bRebuildRequested
```

<a id="sym-1110588"></a>

## FWidgetCatalogViewModel::AddToFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 167 · prototype

```
void FWidgetCatalogViewModel::AddToFavorites(const FWidgetTemplateViewModel * WidgetTemplateViewModel)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110550)

Комментарий исходника

```
Add the widget template to the list of favorites
```

<a id="sym-1110589"></a>

## FWidgetCatalogViewModel::RemoveFromFavorites

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 170 · prototype

```
void FWidgetCatalogViewModel::RemoveFromFavorites(const FWidgetTemplateViewModel * WidgetTemplateViewModel)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110551)

Комментарий исходника

```
Remove the widget template to the list of favorites
```

<a id="sym-1110590"></a>

## FWidgetCatalogViewModel::GetWidgetViewModels

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 173 · function

```
ViewModelsArray & FWidgetCatalogViewModel::GetWidgetViewModels()
```

Границы Ctags · строки 173–173

```
173 Возвращает WidgetViewModels
```

<a id="sym-1110591"></a>

## FWidgetCatalogViewModel::SetSearchText

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 181 · function

```
void FWidgetCatalogViewModel::SetSearchText(const FText & InSearchText)
```

Выполняет присваивание SearchText из InSearchText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в SearchText значение InSearchText
```

<a id="sym-1110592"></a>

## FWidgetCatalogViewModel::GetSearchText

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 182 · function

```
FText FWidgetCatalogViewModel::GetSearchText() const
```

AST · строки 182–182

```
182 Возвращает SearchText
```

<a id="sym-1110593"></a>

## FWidgetCatalogViewModel::BuildWidgetList

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 185 · prototype

```
void FWidgetCatalogViewModel::BuildWidgetList()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110535)

<a id="sym-1110594"></a>

## FWidgetCatalogViewModel::AddHeader

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 187 · prototype

```
void FWidgetCatalogViewModel::AddHeader(TSharedPtr<FWidgetHeaderViewModel> & Header)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110540)

<a id="sym-1110595"></a>

## FWidgetCatalogViewModel::AddToFavoriteHeader

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 188 · prototype

```
void FWidgetCatalogViewModel::AddToFavoriteHeader(TSharedPtr<FWidgetTemplateViewModel> & Favorite)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110541)

<a id="sym-1110596"></a>

## FWidgetCatalogViewModel::FWidgetCatalogViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 191 · function

```
FWidgetCatalogViewModel::FWidgetCatalogViewModel()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1110597"></a>

## FWidgetCatalogViewModel::GetBlueprint

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 193 · prototype

```
UWidgetBlueprint * FWidgetCatalogViewModel::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110534)

<a id="sym-1110598"></a>

## FWidgetCatalogViewModel::BuildWidgetTemplateCategory

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 194 · prototype

```
void FWidgetCatalogViewModel::BuildWidgetTemplateCategory(FString & Category,TArray<TSharedPtr<FWidgetTemplate>> & Templates,TArray<FString> & FavoritesList)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1110599"></a>

## FWidgetCatalogViewModel::BuildClassWidgetList

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 195 · prototype

```
void FWidgetCatalogViewModel::BuildClassWidgetList()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110539)

<a id="sym-1110600"></a>

## FWidgetCatalogViewModel::AddWidgetTemplate

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 197 · prototype

```
void FWidgetCatalogViewModel::AddWidgetTemplate(TSharedPtr<FWidgetTemplate> Template)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110542)

<a id="sym-1110601"></a>

## FWidgetCatalogViewModel::OnObjectsReplaced

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 200 · prototype

```
void FWidgetCatalogViewModel::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110543)

Комментарий исходника

```
Called when a Blueprint is recompiled and live objects are swapped out for replacements
```

<a id="sym-1110602"></a>

## FWidgetCatalogViewModel::OnBlueprintReinstanced

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 203 · prototype

```
void FWidgetCatalogViewModel::OnBlueprintReinstanced()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110544)

Комментарий исходника

```
Requests a rebuild of the widget list if a widget blueprint was compiled
```

<a id="sym-1110603"></a>

## FWidgetCatalogViewModel::OnFavoritesUpdated

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 206 · prototype

```
void FWidgetCatalogViewModel::OnFavoritesUpdated()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110545)

Комментарий исходника

```
Called when the favorite list is changed
```

<a id="sym-1110604"></a>

## FWidgetCatalogViewModel::OnReloadComplete

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 209 · prototype

```
void FWidgetCatalogViewModel::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110546)

Комментарий исходника

```
Requests a rebuild of the widget list
```

<a id="sym-1110605"></a>

## FWidgetCatalogViewModel::HandleOnAssetsDeleted

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 212 · prototype

```
void FWidgetCatalogViewModel::HandleOnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110547)

Комментарий исходника

```
Requests a rebuild of the widget list if a widget blueprint was deleted
```

<a id="sym-1110606"></a>

## FPaletteViewModel::FPaletteViewModel

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 233 · function

```
FPaletteViewModel::FPaletteViewModel(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 233–233

```
233 Инициализирует — : FWidgetCatalogViewModel(InBlueprintEditor)
233 Пустое тело функции.
```

<a id="sym-1110607"></a>

## FPaletteViewModel::BuildWidgetTemplateCategory

Source/Editor/UMGEditor/Private/Palette/SPaletteViewModel.h, строка 236 · prototype

```
void FPaletteViewModel::BuildWidgetTemplateCategory(FString & Category,TArray<TSharedPtr<FWidgetTemplate>> & Templates,TArray<FString> & FavoritesList)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110548)

Комментарий исходника

```
~ Begin FWidgetCatalogViewModel Interface
```

<a id="sym-1110608"></a>

## UE::UMG::Editor::FPreviewMode::SetSelectedObject

Source/Editor/UMGEditor/Private/Preview/PreviewMode.cpp, строка 9 · function

```
void UE::UMG::Editor::FPreviewMode::SetSelectedObject(TArray<TWeakObjectPtr<UObject>> Objects)
```

AST · строки 9–13

```
11 Записывает в SelectedObjects значение MoveTemp(Objects)
12 Вызывает SelectedObjectChangedDelegate.Broadcast()
```

<a id="sym-1110609"></a>

## UE::UMG::Editor::FPreviewMode::SetSelectedObject

Source/Editor/UMGEditor/Private/Preview/PreviewMode.cpp, строка 15 · function

```
void UE::UMG::Editor::FPreviewMode::SetSelectedObject(TArrayView<UObject * > Objects)
```

AST · строки 15–23

```
17 Вызывает SelectedObjects.Reset(Objects.Num())
18 Перебор — for (UObject* Obj : Objects)
20   Вызывает SelectedObjects.Emplace(Obj)
22 Вызывает SelectedObjectChangedDelegate.Broadcast()
```

<a id="sym-1110610"></a>

## UE::UMG::Editor::FPreviewMode::GetSelectedObjectList

Source/Editor/UMGEditor/Private/Preview/PreviewMode.cpp, строка 25 · function

```
TArray<UObject * > UE::UMG::Editor::FPreviewMode::GetSelectedObjectList() const
```

AST · строки 25–37

```
27 Объявляет — TArray<UObject*> Result;
28 Вызывает Result.Reset(SelectedObjects.Num())
29 Перебор — for (TWeakObjectPtr<UObject> Obj : SelectedObjects)
31   Если (UObject* Ptr = Obj.Get())
33     Вызывает Result.Add(Ptr)
36 Возвращает Result
```

<a id="sym-1110611"></a>

## UE::UMG::Editor::FPreviewMode::SetPreviewWidget

Source/Editor/UMGEditor/Private/Preview/PreviewMode.cpp, строка 39 · function

```
void UE::UMG::Editor::FPreviewMode::SetPreviewWidget(UUserWidget * Widget)
```

AST · строки 39–52

```
41 Объявляет — UUserWidget* Previous = PreviewWidget.Get();
42 Если (Previous != Widget)
44   Записывает в PreviewWidget значение Widget
45   Вызывает PreviewWidgetChangedDelegate.Broadcast()
46   Если (SelectedObjects.ContainsByPredicate([Previous](const TWeakObjectPtr<UObject>& Other){ return Other.Get() == Previous; }))
48     Вызывает SelectedObjects.Reset()
49     Вызывает SelectedObjectChangedDelegate.Broadcast()
```

<a id="sym-1110612"></a>

## UE::UMG::Editor::FPreviewMode::SetPreviewWidget::__anon500100cd0102

Source/Editor/UMGEditor/Private/Preview/PreviewMode.cpp, строка 46 · function

```
UE::UMG::Editor::FPreviewMode::SetPreviewWidget::__anon500100cd0102(const TWeakObjectPtr<UObject>& Other)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [Previous]
46 Возвращает Other.Get() == Previous
```

<a id="sym-1110613"></a>

## UE::UMG::Editor::SPreviewDetails::Construct

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.cpp, строка 16 · function

```
void UE::UMG::Editor::SPreviewDetails::Construct(const FArguments & Args,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 16–44

```
18 Записывает в WeakEditor значение InBlueprintEditor
20 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.bShowOptions значение false
24 Записывает в DetailsViewArgs.bAllowSearch значение true
25 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
26 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
27 Записывает в DetailsViewArgs.bLockable значение false
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
29 Записывает в DetailsViewArgs.NotifyHook значение this
31 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
33 Объявляет — TSharedPtr<FPreviewMode> Context = InBlueprintEditor && InBlueprintEditor->GetPreviewMode() ? InBlueprintEditor->GetPreviewMode() : TSharedPtr<FPreviewMode>();
34 Если (Context)
36   Вызывает Context->OnSelectedObjectChanged().AddSP(this, &SPreviewDetails::HandleSelectedObjectChanged)
38 Вызывает HandleSelectedObjectChanged()
40 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-1110614"></a>

## UE::UMG::Editor::SPreviewDetails::NotifyPostChange

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.cpp, строка 47 · function

```
void UE::UMG::Editor::SPreviewDetails::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 47–69

```
50 Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); ++Index)
52   Если (const UObject* Object = PropertyChangedEvent.GetObjectBeingEdited(Index))
54     Если (PropertyThatChanged->GetActiveMemberNode())
56       Объявляет — FProperty* Property = PropertyThatChanged->GetActiveMemberNode()->GetValue();
57       Если (Property && Object->GetClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
59         Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = const_cast<UObject*>(Object);
60         Объявляет — UE::FieldNotification::FFieldId FieldId = Interface->GetFieldNotificationDescriptor().GetField(Object->GetClass(), Property->GetFName());
61         Если (FieldId.IsValid())
63           Вызывает Interface->BroadcastFieldValueChanged(FieldId)
```

<a id="sym-1110615"></a>

## UE::UMG::Editor::SPreviewDetails::HandleSelectedObjectChanged

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.cpp, строка 72 · function

```
void UE::UMG::Editor::SPreviewDetails::HandleSelectedObjectChanged()
```

AST · строки 72–97

```
74 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = WeakEditor.Pin();
75 Если (!Editor)
77   Завершает вызов без значения
80 Объявляет — TSharedPtr<FPreviewMode> Context = Editor && Editor->GetPreviewMode() ? Editor->GetPreviewMode() : TSharedPtr<FPreviewMode>();
81 Если (Context)
83   Объявляет — TArray<UObject*> Objects = Context->GetSelectedObjectList();
84   Если (Objects.Num() == 0)
86     Если (Context->GetPreviewWidget())
88       Вызывает Objects.Add(Context->GetPreviewWidget())
91   Вызывает DetailsView->SetObjects(Objects)
93 Иначе
95   Вызывает DetailsView->SetObject(nullptr)
```

<a id="sym-1110616"></a>

## UE::UMG::Editor::SPreviewDetails::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.h, строка 16 · function

```
UE::UMG::Editor::SPreviewDetails::SLATE_BEGIN_ARGS(SPreviewDetails)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1110617"></a>

## UE::UMG::Editor::SPreviewDetails::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.h, строка 17 · prototype

```
UE::UMG::Editor::SPreviewDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1110618"></a>

## UE::UMG::Editor::SPreviewDetails::NotifyPostChange

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.h, строка 21 · prototype

```
void UE::UMG::Editor::SPreviewDetails::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110614)

<a id="sym-1110619"></a>

## UE::UMG::Editor::SPreviewDetails::HandleSelectedObjectChanged

Source/Editor/UMGEditor/Private/Preview/SPreviewDetails.h, строка 24 · prototype

```
void UE::UMG::Editor::SPreviewDetails::HandleSelectedObjectChanged()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110615)

<a id="sym-1110620"></a>

## UE::UMG::Editor::SWidgetPreview::Construct

Source/Editor/UMGEditor/Private/Preview/SWidgetPreview.cpp, строка 17 · function

```
void UE::UMG::Editor::SWidgetPreview::Construct(const FArguments & Args,TSharedPtr<FWidgetBlueprintEditor> InWidgetBlueprintEditor)
```

AST · строки 17–49

```
19 Записывает в WeakEditor значение InWidgetBlueprintEditor
21 Объявляет — TSharedPtr<SWidget> SlateWidget;
23 Объявляет — UWidgetBlueprint* WidgetBlueprint = InWidgetBlueprintEditor->GetWidgetBlueprintObj();
24 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
25 Если (WidgetBlueprint && WidgetBlueprint->GeneratedClass && World)
27   Если (UWidgetBlueprintGeneratedClass* WidgetClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBlueprint->GeneratedClass))
29     Вызывает CreatedWidget.Reset(CreateWidget(World, WidgetClass, WidgetClass->GetFName()))
30     Если (CreatedWidget.Get())
32       Вызывает CreatedWidget->SetDesignerFlags(EWidgetDesignFlags::Previewing)
33       Записывает в SlateWidget значение CreatedWidget->TakeWidget()
38 Если (InWidgetBlueprintEditor->GetPreviewMode())
40   Вызывает InWidgetBlueprintEditor->GetPreviewMode()->SetPreviewWidget(CreatedWidget.Get())
45 Операция — ChildSlot [ SlateWidget.IsValid() ? SlateWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-1110621"></a>

## UE::UMG::Editor::SWidgetPreview::~SWidgetPreview

Source/Editor/UMGEditor/Private/Preview/SWidgetPreview.cpp, строка 51 · function

```
UE::UMG::Editor::SWidgetPreview::~SWidgetPreview()
```

AST · строки 51–60

```
53 Если (TSharedPtr<FWidgetBlueprintEditor> Editor = WeakEditor.Pin())
55   Если (Editor->GetPreviewMode())
57     Вызывает Editor->GetPreviewMode()->SetPreviewWidget(nullptr)
```

<a id="sym-1110622"></a>

## UE::UMG::Editor::SWidgetPreview::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Preview/SWidgetPreview.h, строка 18 · function

```
UE::UMG::Editor::SWidgetPreview::SLATE_BEGIN_ARGS(SWidgetPreview)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1110623"></a>

## UE::UMG::Editor::SWidgetPreview::~SWidgetPreview

Source/Editor/UMGEditor/Private/Preview/SWidgetPreview.h, строка 21 · prototype

```
SLATE_END_ARGS () UE::UMG::Editor::SWidgetPreview::~SWidgetPreview()
```

Реализация для этой записи пока не установлена.

<a id="sym-1110624"></a>

## UE::UMG::Editor::SWidgetPreview::Construct

Source/Editor/UMGEditor/Private/Preview/SWidgetPreview.h, строка 23 · prototype

```
void UE::UMG::Editor::SWidgetPreview::Construct(const FArguments & Args,TSharedPtr<FWidgetBlueprintEditor> InWidgetBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110620)

<a id="sym-1110625"></a>

## UUMGEditorProjectSettings::UUMGEditorProjectSettings

Source/Editor/UMGEditor/Private/Settings/UMGEditorProjectSettings.cpp, строка 17 · function

```
UUMGEditorProjectSettings::UUMGEditorProjectSettings()
```

AST · строки 17–50

```
19 Записывает в Version значение 0
20 Записывает в CurrentVersion значение 1
21 Записывает в bShowWidgetsFromEngineContent значение false
22 Записывает в bShowWidgetsFromDeveloperContent значение true
24 Записывает в bEnableMakeVariable значение true
25 Записывает в bEnableWidgetAnimationEditor значение true
26 Записывает в bEnablePaletteWindow значение true
27 Записывает в bEnableLibraryWindow значение true
28 Записывает в bEnableHierarchyWindow значение true
29 Записывает в bEnableBindWidgetWindow значение true
30 Записывает в bEnableNavigationSimulationWindow значение true
31 Записывает в bEnableUIComponentsProperty значение true
33 Записывает в bUseEditorConfigPaletteFiltering значение false
34 Записывает в bUseUserWidgetParentClassViewerSelector значение true
35 Записывает в bUseUserWidgetParentDefaultClassViewerSelector значение true
39 Записывает в bCanCallInitializedWithoutPlayerContext значение true
41 Записывает в bUseWidgetTemplateSelector значение false
42 Записывает в CommonRootWidgetClasses значение { UHorizontalBox::StaticClass(), UVerticalBox::StaticClass(), UGridPanel::StaticClass(), UCanvasPanel::StaticClass() }
48 Записывает в DefaultRootWidget значение nullptr
49 Вызывает FavoriteWidgetParentClasses.Add(UUserWidget::StaticClass())
```

<a id="sym-1110626"></a>

## UUMGEditorProjectSettings::GetSectionText

Source/Editor/UMGEditor/Private/Settings/UMGEditorProjectSettings.cpp, строка 54 · function

```
FText UUMGEditorProjectSettings::GetSectionText() const
```

AST · строки 54–57

```
56 Возвращает NSLOCTEXT("UMG", "WidgetDesignerTeamSettingsName", "Widget Designer (Team)")
```

<a id="sym-1110627"></a>

## UUMGEditorProjectSettings::GetSectionDescription

Source/Editor/UMGEditor/Private/Settings/UMGEditorProjectSettings.cpp, строка 59 · function

```
FText UUMGEditorProjectSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "UMG", "WidgetDesignerTeamSettingsDescription", "Configure options for the Widget Designer that affect the whole team.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает NSLOCTEXT("UMG", "WidgetDesignerTeamSettingsDescription", "Configure options for the Widget Designer that affect the whole team.")
```

<a id="sym-1110628"></a>

## UUMGEditorProjectSettings::PostEditChangeChainProperty

Source/Editor/UMGEditor/Private/Settings/UMGEditorProjectSettings.cpp, строка 67 · function

```
void UUMGEditorProjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 67–88

```
69 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
71 Вызывает DirectoryCompilerOptions.StableSort([](const FDirectoryWidgetCompilerOptions& A, const FDirectoryWidgetCompilerOptions& B) { return A.Directory.Path < B.Directory.Path; })
77 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
79   Цикл — for (TObjectIterator<UWidgetBlueprint> BlueprintIt; BlueprintIt; ++BlueprintIt)
81     Объявляет — UWidgetBlueprint* Blueprint = *BlueprintIt;
82     Если (Blueprint->Status == BS_Error || Blueprint->Status == BS_UpToDateWithWarnings)
84       Записывает в Blueprint->Status значение BS_Dirty
```

<a id="sym-1110629"></a>

## UUMGEditorProjectSettings::PostEditChangeChainProperty::__anon18b9eb4d0102

Source/Editor/UMGEditor/Private/Settings/UMGEditorProjectSettings.cpp, строка 71 · function

```
UUMGEditorProjectSettings::PostEditChangeChainProperty::__anon18b9eb4d0102(const FDirectoryWidgetCompilerOptions& A, const FDirectoryWidgetCompilerOptions& B)
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — []
72 Возвращает A.Directory.Path < B.Directory.Path
```

<a id="sym-1110630"></a>

## UWidgetDesignerSettings::UWidgetDesignerSettings

Source/Editor/UMGEditor/Private/Settings/WidgetDesignerSettings.cpp, строка 7 · function

```
UWidgetDesignerSettings::UWidgetDesignerSettings()
```

AST · строки 7–22

```
10 Записывает в Favorites значение CreateDefaultSubobject<UWidgetPaletteFavorites>(TEXT("WidgetPaletteFavorites"))
12 Записывает в CategoryName значение TEXT("ContentEditors")
14 Записывает в GridSnapEnabled значение true
15 Записывает в GridSnapSize значение 4
16 Записывает в bShowOutlines значение true
17 Записывает в bExecutePreConstructEvent значение true
18 Записывает в bRespectLocks значение true
19 Записывает в CreateOnCompile значение EDisplayOnCompile::DoC_ErrorsOrWarnings
20 Записывает в DismissOnCompile значение EDisplayOnCompile::DoC_ErrorsOrWarnings
21 Записывает в DefaultPreviewResolution значение FUintVector2(1280, 720)
```

<a id="sym-1110631"></a>

## UWidgetDesignerSettings::GetSectionText

Source/Editor/UMGEditor/Private/Settings/WidgetDesignerSettings.cpp, строка 26 · function

```
FText UWidgetDesignerSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "UMG", "WidgetDesignerSettingsName", "Widget Designer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает NSLOCTEXT("UMG", "WidgetDesignerSettingsName", "Widget Designer")
```

<a id="sym-1110632"></a>

## UWidgetDesignerSettings::GetSectionDescription

Source/Editor/UMGEditor/Private/Settings/WidgetDesignerSettings.cpp, строка 31 · function

```
FText UWidgetDesignerSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "UMG", "WidgetDesignerSettingsDescription", "Configure options for the Widget Designer.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает NSLOCTEXT("UMG", "WidgetDesignerSettingsDescription", "Configure options for the Widget Designer.")
```

<a id="sym-1110633"></a>

## UWidgetEditingProjectSettings::UWidgetEditingProjectSettings

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 17 · function

```
UWidgetEditingProjectSettings::UWidgetEditingProjectSettings()
```

AST · строки 17–38

```
19 Записывает в Version значение 0
20 Записывает в CurrentVersion значение 1
22 Записывает в bEnableMakeVariable значение true
23 Записывает в bEnableWidgetAnimationEditor значение true
24 Записывает в bEnablePaletteWindow значение true
25 Записывает в bEnableLibraryWindow значение true
26 Записывает в bEnableHierarchyWindow значение true
27 Записывает в bEnableBindWidgetWindow значение true
28 Записывает в bEnableNavigationSimulationWindow значение true
29 Записывает в bEnableUIComponentsProperty значение true
31 Записывает в bUseEditorConfigPaletteFiltering значение false
32 Записывает в bUseUserWidgetParentClassViewerSelector значение true
33 Записывает в bUseUserWidgetParentDefaultClassViewerSelector значение true
35 Записывает в DefaultWidgetAnimationFrameRate значение 20
37 Записывает в bUseWidgetTemplateSelector значение false
```

<a id="sym-1110634"></a>

## UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintTick

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 40 · function

```
bool UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintTick(const class UWidgetBlueprint * WidgetBlueprint) const
```

Возвращает результат GetFirstCompilerOption с аргументами WidgetBlueprint, &FWidgetCompilerOptions::bAllowBlueprintTick, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GetFirstCompilerOption(WidgetBlueprint, &FWidgetCompilerOptions::bAllowBlueprintTick, true)
```

<a id="sym-1110635"></a>

## UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintPaint

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 45 · function

```
bool UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintPaint(const class UWidgetBlueprint * WidgetBlueprint) const
```

Возвращает результат GetFirstCompilerOption с аргументами WidgetBlueprint, &FWidgetCompilerOptions::bAllowBlueprintPaint, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetFirstCompilerOption(WidgetBlueprint, &FWidgetCompilerOptions::bAllowBlueprintPaint, true)
```

<a id="sym-1110636"></a>

## UWidgetEditingProjectSettings::CompilerOption_PropertyBindingRule

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 50 · function

```
EPropertyBindingPermissionLevel UWidgetEditingProjectSettings::CompilerOption_PropertyBindingRule(const class UWidgetBlueprint * WidgetBlueprint) const
```

Возвращает результат GetFirstCompilerOption с аргументами WidgetBlueprint, &FWidgetCompilerOptions::PropertyBindingRule, EPropertyBindingPermissionLevel::Allow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetFirstCompilerOption(WidgetBlueprint, &FWidgetCompilerOptions::PropertyBindingRule, EPropertyBindingPermissionLevel::Allow)
```

<a id="sym-1110637"></a>

## UWidgetEditingProjectSettings::CompilerOption_Rules

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 55 · function

```
TArray<UWidgetCompilerRule * > UWidgetEditingProjectSettings::CompilerOption_Rules(const class UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 55–75

```
57 Объявляет — TArray<UWidgetCompilerRule*> Rules;
58 Вызывает GetCompilerOptionsForWidget(WidgetBlueprint, [&Rules](const FWidgetCompilerOptions& Options) { for (const TSoftClassPtr<UWidgetCompilerRule>& RuleClassPtr : Options.Rules) { // The compiling rule may not be loaded yet in early loading phases, we'll // just have to skip the rules in those cases. RuleClassPtr.LoadSynchronous(LOAD_Quiet); if (RuleClassPtr) { if (UWidgetCompilerRule* Rule = RuleClassPtr->GetDefaultObject<UWidgetCompilerRule>()) { Rules.Add(Rule); } } } return false; })
74 Возвращает Rules
```

<a id="sym-1110638"></a>

## UWidgetEditingProjectSettings::CompilerOption_Rules::__anon1366eba50102

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 58 · function

```
UWidgetEditingProjectSettings::CompilerOption_Rules::__anon1366eba50102(const FWidgetCompilerOptions& Options)
```

Лямбда AST · строки 58–73

```
58 Захват лямбды — [&Rules]
59 Перебор — for (const TSoftClassPtr<UWidgetCompilerRule>& RuleClassPtr : Options.Rules)
63   Вызывает RuleClassPtr.LoadSynchronous(LOAD_Quiet)
64   Если (RuleClassPtr)
66     Если (UWidgetCompilerRule* Rule = RuleClassPtr->GetDefaultObject<UWidgetCompilerRule>())
68       Вызывает Rules.Add(Rule)
72 Возвращает false
```

<a id="sym-1110639"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteCategories

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 77 · function

```
FNamePermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteCategories()
```

Границы Ctags · строки 77–80

```
79 Возвращает AllowedPaletteCategories
```

<a id="sym-1110640"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteCategories

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 82 · function

```
const FNamePermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteCategories() const
```

Границы Ctags · строки 82–85

```
84 Возвращает AllowedPaletteCategories
```

<a id="sym-1110641"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteWidgets

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 87 · function

```
FPathPermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteWidgets()
```

Границы Ctags · строки 87–90

```
89 Возвращает AllowedPaletteWidgets
```

<a id="sym-1110642"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteWidgets

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 92 · function

```
const FPathPermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteWidgets() const
```

Границы Ctags · строки 92–95

```
94 Возвращает AllowedPaletteWidgets
```

<a id="sym-1110643"></a>

## UWidgetEditingProjectSettings::GetCompilerOptionsForWidget

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 97 · function

```
void UWidgetEditingProjectSettings::GetCompilerOptionsForWidget(const UWidgetBlueprint * WidgetBlueprint,TFunctionRef<bool (const FWidgetCompilerOptions &)> Operator) const
```

AST · строки 97–135

```
99 Объявляет — FString AssetPath = WidgetBlueprint->GetOutermost()->GetName();
100 Объявляет — FSoftObjectPath SoftObjectPath = WidgetBlueprint->GetPathName();
103 Если (AssetPath.StartsWith(TEXT("/Engine")))
105   Завершает вызов без значения
108 Цикл — for (int32 DirectoryIndex = DirectoryCompilerOptions.Num() - 1; DirectoryIndex >= 0; DirectoryIndex--)
110   Объявляет — const FDirectoryWidgetCompilerOptions& CompilerOptions = DirectoryCompilerOptions[DirectoryIndex];
112   Объявляет — const FString& DirectoryPath = CompilerOptions.Directory.Path;
113   Если (!DirectoryPath.IsEmpty())
115     Если (AssetPath.StartsWith(DirectoryPath))
117       Объявляет — const bool bIgnoreWidget = CompilerOptions.IgnoredWidgets.ContainsByPredicate([&SoftObjectPath](const TSoftObjectPtr<UWidgetBlueprint>& IgnoredWidget) { return IgnoredWidget.ToSoftObjectPath() == SoftObjectPath; });
121       Если (bIgnoreWidget)
123         Переходит к следующей итерации — continue;
126       Если (Operator(CompilerOptions.Options))
128         Завершает вызов без значения
134 Вызывает Operator(DefaultCompilerOptions)
```

<a id="sym-1110644"></a>

## UWidgetEditingProjectSettings::GetCompilerOptionsForWidget::__anon1366eba50202

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 117 · function

```
UWidgetEditingProjectSettings::GetCompilerOptionsForWidget::__anon1366eba50202(const TSoftObjectPtr<UWidgetBlueprint>& IgnoredWidget)
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — [&SoftObjectPath]
118 Возвращает IgnoredWidget.ToSoftObjectPath() == SoftObjectPath
```

<a id="sym-1110645"></a>

## UWidgetEditingProjectSettings::PostInitProperties

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 137 · function

```
void UWidgetEditingProjectSettings::PostInitProperties()
```

AST · строки 137–150

```
139 Вызывает Super::PostInitProperties()
141 Если (Version < CurrentVersion)
143   Цикл — for (int32 FromVersion = Version + 1; FromVersion <= CurrentVersion; FromVersion++)
145     Вызывает PerformUpgradeStepForVersion(FromVersion)
148   Записывает в Version значение CurrentVersion
```

<a id="sym-1110646"></a>

## UWidgetEditingProjectSettings::PerformUpgradeStepForVersion

Source/Editor/UMGEditor/Private/Settings/WidgetEditingProjectSettings.cpp, строка 152 · function

```
void UWidgetEditingProjectSettings::PerformUpgradeStepForVersion(int32 ForVersion)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1110647"></a>

## USlateVectorArtDataFactory::USlateVectorArtDataFactory

Source/Editor/UMGEditor/Private/SlateVectorArtDataFactory.cpp, строка 15 · function

```
USlateVectorArtDataFactory::USlateVectorArtDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в SupportedClass значение USlateVectorArtData::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
```

<a id="sym-1110648"></a>

## USlateVectorArtDataFactory::FactoryCreateNew

Source/Editor/UMGEditor/Private/SlateVectorArtDataFactory.cpp, строка 23 · function

```
UObject * USlateVectorArtDataFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–30

```
25 Вызывает check(Class == USlateVectorArtData::StaticClass())
27 Объявляет — USlateVectorArtData* SlateVectorArtData = NewObject<USlateVectorArtData>(InParent, Name, Flags);
29 Возвращает SlateVectorArtData
```

<a id="sym-1110649"></a>

## FAnimationTabSummoner::FAnimationTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 51 · function

```
FAnimationTabSummoner::FAnimationTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor,bool bInIsDrawerTab)
```

AST · строки 51–63

```
52 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor) , bIsDrawerTab(bInIsDrawerTab)
56 Записывает в TabLabel значение LOCTEXT("AnimationsTabLabel", "Animations")
57 Записывает в TabIcon значение FSlateIcon(FUMGStyle::GetStyleSetName(), "Animations.TabIcon")
59 Записывает в bIsSingleton значение true
61 Записывает в ViewMenuDescription значение LOCTEXT("Animations_ViewMenu_Desc", "Animations")
62 Записывает в ViewMenuTooltip значение LOCTEXT("Animations_ViewMenu_ToolTip", "Opens a tab to manage animations")
```

<a id="sym-1110650"></a>

## VerifyAnimationRename

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 66 · function

```
bool VerifyAnimationRename(FWidgetBlueprintEditor & BlueprintEditor,UWidgetAnimation * Animation,FString NewAnimationName,FText & OutErrorMessage)
```

AST · строки 66–132

```
68 Если (NewAnimationName != SlugStringForValidName(NewAnimationName))
70   Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS;
71   Объявляет — FString CurrentInvalidCharacter;
72   Объявляет — FString FoundInvalidCharacters;
75   Цикл — for (int32 StringIndex = 0; StringIndex < InvalidCharacters.Len(); ++StringIndex)
77     Записывает в CurrentInvalidCharacter значение InvalidCharacters.Mid(StringIndex, 1)
79     Если (NewAnimationName.Contains(CurrentInvalidCharacter))
81       Обновляет FoundInvalidCharacters операцией += с CurrentInvalidCharacter
85   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("NameContainsInvalidCharacters", "The object name may not contain the following characters:  {0}"), FText::FromString(FoundInvalidCharacters))
86   Возвращает false
89 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.GetWidgetBlueprintObj();
90 Если (Blueprint && FindObject<UWidgetAnimation>( Blueprint, *NewAnimationName, EFindObjectFlags::ExactClass ) )
92   Записывает в OutErrorMessage значение LOCTEXT( "NameInUseByAnimation", "An animation with this name already exists" )
93   Возвращает false
96 Объявляет — FName NewAnimationNameAsName( *NewAnimationName );
97 Если ( Blueprint && Blueprint->WidgetTree->FindWidget<UWidget>( NewAnimationNameAsName ) != nullptr )
99   Записывает в OutErrorMessage значение LOCTEXT( "NameInUseByWidget", "A widget with this name already exists" )
100   Возвращает false
103 Объявляет — UUserWidget* PreviewWidget = BlueprintEditor.GetPreview();
104 Объявляет — FName FunctionName(*NewAnimationName);
105 Если (PreviewWidget && PreviewWidget->FindFunction(FunctionName))
107   Записывает в OutErrorMessage значение LOCTEXT("NameInUseByFunction", "A function with this name already exists")
108   Возвращает false
112 Если (Blueprint)
114   Объявляет — FProperty* Property = Blueprint->ParentClass->FindPropertyByName(NewAnimationNameAsName);
115   Если (Property && FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(Property))
117     Возвращает true
121 Объявляет — FKismetNameValidator Validator( Blueprint );
122 Объявляет — EValidatorResult ValidationResult = Validator.IsValid( NewAnimationName );
124 Если ( ValidationResult != EValidatorResult::Ok )
126   Объявляет — FString ErrorString = FKismetNameValidator::GetErrorString( NewAnimationName, ValidationResult );
127   Записывает в OutErrorMessage значение FText::FromString( ErrorString )
128   Возвращает false
131 Возвращает true
```

<a id="sym-1110651"></a>

## FWidgetAnimationListItem::FWidgetAnimationListItem

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 137 · function

```
FWidgetAnimationListItem::FWidgetAnimationListItem(UWidgetAnimation * InAnimation,bool bInRenameRequestPending=false,bool bInNewAnimation=false)
```

AST · строки 137–141

```
138 Инициализирует — : Animation(InAnimation) , bRenameRequestPending(bInRenameRequestPending) , bNewAnimation( bInNewAnimation )
141 Пустое тело функции.
```

<a id="sym-1110652"></a>

## FWidgetAnimationDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 154 · prototype

```
FWidgetAnimationDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWidgetAnimationDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1110653"></a>

## FWidgetAnimationDragDropOp::New

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 160 · function

```
TSharedRef<FWidgetAnimationDragDropOp> FWidgetAnimationDragDropOp::New(const TSharedPtr<FWidgetAnimationListItem> & InListItem,FText InDragText)
```

AST · строки 160–169

```
162 Объявляет — TSharedRef<FWidgetAnimationDragDropOp> Operation = MakeShared<FWidgetAnimationDragDropOp>();
163 Записывает в Operation->ListItem значение InListItem
164 Записывает в Operation->DefaultHoverText значение InDragText
165 Записывает в Operation->CurrentHoverText значение InDragText
166 Вызывает Operation->Construct()
168 Возвращает Operation
```

<a id="sym-1110654"></a>

## SWidgetAnimationListItem::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 177 · function

```
SWidgetAnimationListItem::SLATE_BEGIN_ARGS(SWidgetAnimationListItem)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1110655"></a>

## SWidgetAnimationListItem::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 178 · function

```
SWidgetAnimationListItem::SLATE_END_ARGS()
```

Границы Ctags · строки 178–203

```
182 Записывает в ListItem значение InListItem
183 Записывает в BlueprintEditor значение InBlueprintEditor
185 Вызывает STableRow<TSharedPtr<FWidgetAnimationListItem>>::Construct( STableRow<TSharedPtr<FWidgetAnimationListItem>>::FArguments() .Padding(FMargin(3.0f, 2.0f)) .OnDragDetected(this, &SWidgetAnimationListItem::OnDragDetected) .OnCanAcceptDrop(this, &SWidgetAnimationListItem::OnCanAcceptDrop) .OnAcceptDrop(this, &SWidgetAnimationListItem::OnAcceptDrop) .Content() [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .Text(this, &SWidgetAnimationListItem::GetMovieSceneText) .ToolTipText(this, &SWidgetAnimationListItem::GetMovieSceneToolTipText) //.HighlightText(InArgs._HighlightText) .OnVerifyTextChanged(this, &SWidgetAnimationListItem::OnVerifyNameTextChanged) .OnTextCommitted(this, &SWidgetAnimationListItem::OnNameTextCommited) .IsSelected(this, &SWidgetAnimationListItem::IsSelectedExclusively) ], InOwnerTableView)
```

<a id="sym-1110656"></a>

## SWidgetAnimationListItem::BeginRename

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 205 · function

```
void SWidgetAnimationListItem::BeginRename()
```

Передаёт управление InlineTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-1110657"></a>

## SWidgetAnimationListItem::GetMovieSceneText

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 211 · function

```
FText SWidgetAnimationListItem::GetMovieSceneText() const
```

AST · строки 211–219

```
213 Если ( ListItem.IsValid() )
215   Возвращает ListItem.Pin()->Animation->GetDisplayName()
218 Возвращает FText::GetEmpty()
```

<a id="sym-1110658"></a>

## SWidgetAnimationListItem::GetMovieSceneToolTipText

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 221 · function

```
FText SWidgetAnimationListItem::GetMovieSceneToolTipText() const
```

AST · строки 221–236

```
223 Если (UE::UMG::Editor::bDisplayWidgetVariableGuids && ListItem.IsValid() && BlueprintEditor.IsValid())
225   Объявляет — const UWidgetAnimation* WidgetAnimation = ListItem.Pin()->Animation;
226   Объявляет — const UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
227   Если (WidgetAnimation && Blueprint)
229     Объявляет — static const FTextFormat VariableGUIDFormat = LOCTEXT("WidgetVariableGUIDFormat", "GUID: {0}");
230     Объявляет — const FGuid VariableGuid = Blueprint->WidgetVariableNameToGuidMap.FindRef(WidgetAnimation->GetFName());
231     Возвращает FText::Format(VariableGUIDFormat, FText::FromString(VariableGuid.ToString(EGuidFormats::DigitsWithHyphens)))
235 Возвращает FText::GetEmpty()
```

<a id="sym-1110659"></a>

## SWidgetAnimationListItem::OnVerifyNameTextChanged

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 238 · function

```
bool SWidgetAnimationListItem::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 238–251

```
240 Объявляет — UWidgetAnimation* Animation = ListItem.Pin()->Animation;
242 Объявляет — const FName NewName = *InText.ToString().Left(NAME_SIZE - 1);
244 Если ( Animation->GetFName() != NewName )
246   Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
247   Возвращает Editor.IsValid() && VerifyAnimationRename( *Editor, Animation, NewName.ToString(), OutErrorMessage )
250 Возвращает true
```

<a id="sym-1110660"></a>

## SWidgetAnimationListItem::OnNameTextCommited

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 253 · function

```
void SWidgetAnimationListItem::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 253–319

```
255 Объявляет — UWidgetAnimation* WidgetAnimation = ListItem.Pin()->Animation;
256 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
259 Объявляет — const FName NewFName = *InText.ToString();
260 Объявляет — const FName OldFName = WidgetAnimation->GetFName();
262 Объявляет — FObjectPropertyBase* ExistingProperty = CastField<FObjectPropertyBase>(Blueprint->ParentClass->FindPropertyByName(NewFName));
263 Объявляет — const bool bBindWidgetAnim = ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(ExistingProperty) && ExistingProperty->PropertyClass->IsChildOf(UWidgetAnimation::StaticClass());
265 Объявляет — const bool bValidName = !OldFName.IsEqual(NewFName) && !InText.IsEmpty();
266 Объявляет — const bool bCanRename = (bValidName || bBindWidgetAnim);
268 Объявляет — const bool bNewAnimation = ListItem.Pin()->bNewAnimation;
269 Если (bCanRename)
271   Объявляет — const FString NewNameStr = NewFName.ToString();
272   Объявляет — const FString OldNameStr = OldFName.ToString();
274   Объявляет — FText TransactionName = bNewAnimation ? LOCTEXT("NewAnimation", "New Animation") : LOCTEXT("RenameAnimation", "Rename Animation");
276   Объявляет — const FScopedTransaction Transaction(TransactionName);
277   Вызывает WidgetAnimation->Modify()
278   Вызывает WidgetAnimation->GetMovieScene()->Modify()
280   Вызывает WidgetAnimation->SetDisplayLabel(InText.ToString())
281   Вызывает WidgetAnimation->Rename(*NewNameStr)
282   Вызывает WidgetAnimation->GetMovieScene()->Rename(*NewNameStr)
284   Если (bNewAnimation)
286     Вызывает Blueprint->Modify()
287     Вызывает Blueprint->Animations.Add(WidgetAnimation)
288     Вызывает Blueprint->OnVariableAdded(WidgetAnimation->GetFName())
289     Записывает в ListItem.Pin()->bNewAnimation значение false
291     Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
293       Вызывает WidgetBlueprintEditorPin->NotifyWidgetAnimListChanged()
296   Иначе
298     Вызывает Blueprint->OnVariableRenamed(OldFName, NewFName)
302   Вызывает FBlueprintEditorUtils::ReplaceVariableReferences(Blueprint, OldFName, NewFName)
303   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
305 Иначе
305   Если (bNewAnimation)
307     Объявляет — const FScopedTransaction Transaction(LOCTEXT("NewAnimation", "New Animation"));
308     Вызывает Blueprint->Modify()
309     Вызывает Blueprint->Animations.Add(WidgetAnimation)
310     Вызывает Blueprint->OnVariableAdded(WidgetAnimation->GetFName())
311     Записывает в ListItem.Pin()->bNewAnimation значение false
312     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
314     Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
316       Вызывает WidgetBlueprintEditorPin->NotifyWidgetAnimListChanged()
```

<a id="sym-1110661"></a>

## SWidgetAnimationListItem::OnDragDetected

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 322 · function

```
FReply SWidgetAnimationListItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 322–331

```
324 Объявляет — TSharedPtr<FWidgetAnimationListItem> ListItemPinned = ListItem.Pin();
325 Если (ListItemPinned.IsValid())
327   Объявляет — FText DefaultText = LOCTEXT("DefaultDragDropFormat", "Move 1 item(s)");
328   Возвращает FReply::Handled().BeginDragDrop(FWidgetAnimationDragDropOp::New(ListItemPinned, DefaultText))
330 Возвращает FReply::Unhandled()
```

<a id="sym-1110662"></a>

## SWidgetAnimationListItem::OnCanAcceptDrop

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 334 · function

```
TOptional<EItemDropZone> SWidgetAnimationListItem::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FWidgetAnimationListItem> InListItem)
```

AST · строки 334–350

```
336 Объявляет — TSharedPtr<FWidgetAnimationDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FWidgetAnimationDragDropOp>();
337 Если (DragDropOp.IsValid())
339   Если (InItemDropZone == EItemDropZone::OntoItem)
341     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
343   Иначе
345     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok"))
347   Возвращает InItemDropZone
349 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1110663"></a>

## SWidgetAnimationListItem::OnAcceptDrop

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 353 · function

```
FReply SWidgetAnimationListItem::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FWidgetAnimationListItem> InListItem)
```

AST · строки 353–380

```
355 Объявляет — TSharedPtr<FWidgetAnimationDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FWidgetAnimationDragDropOp>();
356 Если (DragDropOp.IsValid() && DragDropOp->ListItem.IsValid() && DragDropOp->ListItem->Animation && InListItem.IsValid() && InListItem->Animation && DragDropOp->ListItem->Animation != InListItem->Animation)
361   Если (UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj())
363     Вызывает Blueprint->Modify()
364     Вызывает Blueprint->Animations.Remove(DragDropOp->ListItem->Animation)
366     Объявляет — int32 RelativeNewIndex = Blueprint->Animations.IndexOfByKey(InListItem->Animation);
367     Обновляет RelativeNewIndex операцией += с InItemDropZone == EItemDropZone::BelowItem ? 1 : 0
369     Вызывает Blueprint->Animations.Insert(DragDropOp->ListItem->Animation, RelativeNewIndex)
370     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
372     Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
374       Вызывает WidgetBlueprintEditorPin->NotifyWidgetAnimListChanged()
376     Возвращает FReply::Handled()
379 Возвращает FReply::Unhandled()
```

<a id="sym-1110664"></a>

## SUMGAnimationList::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 392 · function

```
SUMGAnimationList::SLATE_BEGIN_ARGS(SUMGAnimationList)
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-1110665"></a>

## SUMGAnimationList::~SUMGAnimationList

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 395 · function

```
SLATE_END_ARGS () SUMGAnimationList::~SUMGAnimationList()
```

AST · строки 395–402

```
397 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
399   Вызывает WidgetBlueprintEditorPin->OnWidgetAnimationsUpdated.RemoveAll(this)
400   Вызывает WidgetBlueprintEditorPin->OnSelectedAnimationChanged.RemoveAll(this)
```

<a id="sym-1110666"></a>

## SUMGAnimationList::Construct

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 404 · function

```
void SUMGAnimationList::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor,bool bInIsDrawerTab)
```

AST · строки 404–489

```
406 Записывает в BlueprintEditor значение InBlueprintEditor
407 Записывает в bIsDrawerTab значение bInIsDrawerTab
409 Вызывает InBlueprintEditor->GetOnWidgetBlueprintTransaction().AddSP( this, &SUMGAnimationList::OnWidgetBlueprintTransaction )
410 Вызывает InBlueprintEditor->OnEnterWidgetDesigner.AddSP(this, &SUMGAnimationList::OnEnteringDesignerMode)
411 Вызывает InBlueprintEditor->OnWidgetAnimationsUpdated.AddSP(this, &SUMGAnimationList::OnUpdatedAnimationList)
412 Вызывает InBlueprintEditor->OnSelectedAnimationChanged.AddSP(this, &SUMGAnimationList::AnimationListSelelctionSync)
414 Вызывает SAssignNew(AnimationListView, SWidgetAnimationListView) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SUMGAnimationList::OnGenerateWidgetForMovieScene) .OnItemScrolledIntoView(this, &SUMGAnimationList::OnItemScrolledIntoView) .OnSelectionChanged(this, &SUMGAnimationList::OnSelectionChanged) .OnContextMenuOpening(this, &SUMGAnimationList::OnContextMenuOpening) .ListItemsSource(&Animations)
422 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding( FMargin(bIsDrawerTab ? 8.0f : 2.0f, 2.0f) ) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SSplitter) + SSplitter::Slot() .Value(0.15f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding( 2 ) .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(0) .VAlign( VAlign_Center ) .AutoWidth() [ SNew(SPositiveActionButton) .OnClicked( this, &SUMGAnimationList::OnNewAnimationClicked ) .Text( LOCTEXT("NewAnimationButtonText", "Animation") ) ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .VAlign( VAlign_Center ) [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("Search Animations", "Search Animations")) .OnTextChanged(this, &SUMGAnimationList::OnSearchChanged) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, AnimationListView.ToSharedRef()) [ AnimationListView.ToSharedRef() ] ] ] + SSplitter::Slot() .Value(0.85f) [ bIsDrawerTab ? BlueprintEditor.Pin()->CreateSequencerDrawerWidget() : BlueprintEditor.Pin()->CreateSequencerTabWidget() ] ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(24.0, 10.0)) [ CreateDrawerDockButton() ] ] ]
486 Вызывает UpdateAnimationList()
488 Вызывает CreateCommandList()
```

<a id="sym-1110667"></a>

## SUMGAnimationList::OnKeyDown

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 491 · function

```
FReply SUMGAnimationList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 491–500

```
493 Объявляет — FReply Reply = FReply::Unhandled();
494 Если ( CommandList->ProcessCommandBindings( InKeyEvent ) )
496   Записывает в Reply значение FReply::Handled()
499 Возвращает Reply
```

<a id="sym-1110668"></a>

## SUMGAnimationList::RefreshCurrentAnimationSelection

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 504 · function

```
void SUMGAnimationList::RefreshCurrentAnimationSelection()
```

AST · строки 504–514

```
506 Если (const UWidgetAnimation* CurrentAnim = BlueprintEditor.Pin()->RefreshCurrentAnimation())
508   Объявляет — const TSharedPtr<FWidgetAnimationListItem>* FoundListItemPtr = Animations.FindByPredicate([&](const TSharedPtr<FWidgetAnimationListItem>& ListItem) { return ListItem->Animation == CurrentAnim; });
509   Если (FoundListItemPtr != nullptr)
511     Вызывает AnimationListView->SetSelection(*FoundListItemPtr)
```

<a id="sym-1110669"></a>

## SUMGAnimationList::RefreshCurrentAnimationSelection::__anond3fc38e00102

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 508 · function

```
SUMGAnimationList::RefreshCurrentAnimationSelection::__anond3fc38e00102(const TSharedPtr<FWidgetAnimationListItem>& ListItem)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — [&]
508 Возвращает ListItem->Animation == CurrentAnim
```

<a id="sym-1110670"></a>

## SUMGAnimationList::OnUpdatedAnimationList

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 516 · function

```
void SUMGAnimationList::OnUpdatedAnimationList()
```

AST · строки 516–530

```
518 Вызывает Animations.Empty()
520 Объявляет — const TArray<UWidgetAnimation*>& WidgetAnimations = BlueprintEditor.Pin()->GetWidgetBlueprintObj()->Animations;
522 Перебор — for (UWidgetAnimation* Animation : WidgetAnimations)
524   Вызывает Animations.Add(MakeShareable(new FWidgetAnimationListItem(Animation)))
527 Вызывает RefreshCurrentAnimationSelection()
529 Вызывает AnimationListView->RequestListRefresh()
```

<a id="sym-1110671"></a>

## SUMGAnimationList::AnimationListSelelctionSync

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 532 · function

```
void SUMGAnimationList::AnimationListSelelctionSync()
```

AST · строки 532–558

```
534 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
536   Объявляет — UWidgetAnimation* CurrentSelectedAnimation = WidgetBlueprintEditorPin->GetCurrentAnimation();
539   Перебор — for (const TSharedPtr<FWidgetAnimationListItem>& SelectedAnimItem : AnimationListView->GetSelectedItems())
541     Если (SelectedAnimItem->Animation == CurrentSelectedAnimation)
543       Завершает вызов без значения
548   Перебор — for (const TSharedPtr<FWidgetAnimationListItem>& AnimItem : Animations)
550     Если (AnimItem->Animation == CurrentSelectedAnimation)
552       Вызывает AnimationListView->SetSelection(AnimItem)
553       Завершает вызов без значения
556   Вызывает AnimationListView->ClearSelection()
```

<a id="sym-1110672"></a>

## SUMGAnimationList::UpdateAnimationList

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 560 · function

```
void SUMGAnimationList::UpdateAnimationList()
```

AST · строки 560–568

```
564 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
566   Вызывает WidgetBlueprintEditorPin->NotifyWidgetAnimListChanged()
```

<a id="sym-1110673"></a>

## SUMGAnimationList::OnEnteringDesignerMode

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 570 · function

```
void SUMGAnimationList::OnEnteringDesignerMode()
```

AST · строки 570–581

```
572 Вызывает UpdateAnimationList()
575 Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin();
577 Вызывает RefreshCurrentAnimationSelection()
579 Объявляет — UWidgetAnimation* CurrentAnim = WidgetBlueprintEditorPin->GetCurrentAnimation();
580 Вызывает WidgetBlueprintEditorPin->ChangeViewedAnimation(*CurrentAnim)
```

<a id="sym-1110674"></a>

## SUMGAnimationList::OnWidgetBlueprintTransaction

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 583 · function

```
void SUMGAnimationList::OnWidgetBlueprintTransaction()
```

AST · строки 583–601

```
585 Вызывает UpdateAnimationList()
588 Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin();
589 Объявляет — const UWidgetAnimation* ViewedAnim = WidgetBlueprintEditorPin->RefreshCurrentAnimation();
591 Если (ViewedAnim)
593   Объявляет — const TSharedPtr<FWidgetAnimationListItem>* FoundListItemPtr = Animations.FindByPredicate( [&](const TSharedPtr<FWidgetAnimationListItem>& ListItem ) { return ListItem->Animation == ViewedAnim; } );
595   Если (FoundListItemPtr != nullptr)
597     Вызывает AnimationListView->SetSelection(*FoundListItemPtr)
```

<a id="sym-1110675"></a>

## SUMGAnimationList::OnWidgetBlueprintTransaction::__anond3fc38e00202

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 593 · function

```
SUMGAnimationList::OnWidgetBlueprintTransaction::__anond3fc38e00202(const TSharedPtr<FWidgetAnimationListItem>& ListItem )
```

Лямбда AST · строки 593–593

```
593 Захват лямбды — [&]
593 Возвращает ListItem->Animation == ViewedAnim
```

<a id="sym-1110676"></a>

## SUMGAnimationList::OnItemScrolledIntoView

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 603 · function

```
void SUMGAnimationList::OnItemScrolledIntoView(TSharedPtr<FWidgetAnimationListItem> InListItem,const TSharedPtr<ITableRow> & InWidget) const
```

AST · строки 603–610

```
605 Если ( InListItem->bRenameRequestPending )
607   Вызывает StaticCastSharedPtr<SWidgetAnimationListItem>( InWidget )->BeginRename()
608   Записывает в InListItem->bRenameRequestPending значение false
```

<a id="sym-1110677"></a>

## SUMGAnimationList::OnNewAnimationClicked

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 612 · function

```
FReply SUMGAnimationList::OnNewAnimationClicked()
```

AST · строки 612–660

```
614 Объявляет — const float InTime = 0.f;
615 Объявляет — const float OutTime = 5.0f;
617 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
618 Если (!Editor.IsValid())
620   Возвращает FReply::Handled()
623 Объявляет — UWidgetBlueprint* WidgetBlueprint = Editor->GetWidgetBlueprintObj();
625 Объявляет — FString BaseName = "NewAnimation";
626 Объявляет — UWidgetAnimation* NewAnimation = NewObject<UWidgetAnimation>(WidgetBlueprint, FName(), RF_Transactional);
628 Объявляет — FString UniqueName = BaseName;
629 Объявляет — int32 NameIndex = 1;
630 Объявляет — FText Unused;
631 Цикл с условием — while ( VerifyAnimationRename( *Editor, NewAnimation, UniqueName, Unused ) == false )
633   Записывает в UniqueName значение FString::Printf( TEXT( "%s_%i" ), *BaseName, NameIndex )
634   Операция — NameIndex++
637 Объявляет — const FName NewFName = FName(*UniqueName);
638 Вызывает NewAnimation->SetDisplayLabel( UniqueName )
639 Вызывает NewAnimation->Rename(*UniqueName)
641 Записывает в NewAnimation->MovieScene значение NewObject<UMovieScene>(NewAnimation, NewFName, RF_Transactional)
643 Объявляет — const UUMGEditorProjectSettings* UMGEditorSettings = GetDefault<UUMGEditorProjectSettings>();
644 Вызывает NewAnimation->MovieScene->SetDisplayRate(FFrameRate(UMGEditorSettings->DefaultWidgetAnimationFrameRate, 1))
646 Объявляет — const FFrameTime InFrame = InTime * NewAnimation->MovieScene->GetTickResolution();
647 Объявляет — const FFrameTime OutFrame = OutTime * NewAnimation->MovieScene->GetTickResolution();
648 Вызывает NewAnimation->MovieScene->SetPlaybackRange(TRange<FFrameNumber>(InFrame.FrameNumber, OutFrame.FrameNumber+1))
649 Записывает в NewAnimation->MovieScene->GetEditorData().WorkStart значение InTime
650 Записывает в NewAnimation->MovieScene->GetEditorData().WorkEnd значение OutTime
652 Объявляет — bool bRequestRename = true;
653 Объявляет — bool bNewAnimation = true;
655 Объявляет — int32 NewIndex = Animations.Add( MakeShareable( new FWidgetAnimationListItem( NewAnimation, bRequestRename, bNewAnimation ) ) );
657 Вызывает AnimationListView->RequestScrollIntoView( Animations[NewIndex] )
659 Возвращает FReply::Handled()
```

<a id="sym-1110678"></a>

## SUMGAnimationList::OnSearchChanged

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 662 · function

```
void SUMGAnimationList::OnSearchChanged(const FText & InSearchText)
```

AST с фрагментами · строки 662–700

```
664 Объявляет — const TArray<UWidgetAnimation*>& WidgetAnimations = BlueprintEditor.Pin()->GetWidgetBlueprintObj()->Animations;
666 Если ( !InSearchText.IsEmpty() )
668   Операция — struct Local { static void UpdateFilterStrings(UWidgetAnimation* InAnimation, OUT TArray< FString >& OutFilterStrings) { OutFilterStrings.Add(InAnimation->GetName()); } }
676   Объявляет — TTextFilter<UWidgetAnimation*> TextFilter(TTextFilter<UWidgetAnimation*>::FItemToStringArray::CreateStatic(&Local::UpdateFilterStrings));
678   Вызывает TextFilter.SetRawFilterText(InSearchText)
679   Вызывает SearchBoxPtr->SetError(TextFilter.GetFilterErrorText())
681   Вызывает Animations.Reset()
683   Перебор — for(UWidgetAnimation* Animation : WidgetAnimations)
685     Если (TextFilter.PassesFilter(Animation))
687       Вызывает Animations.Add(MakeShareable(new FWidgetAnimationListItem(Animation)))
691   Вызывает AnimationListView->RequestListRefresh()
693 Иначе
695   Вызывает SearchBoxPtr->SetError(FText::GetEmpty())
698   Вызывает UpdateAnimationList()
```

<a id="sym-1110679"></a>

## SUMGAnimationList::OnSearchChanged::Local::UpdateFilterStrings

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 670 · function

```
void SUMGAnimationList::OnSearchChanged::Local::UpdateFilterStrings(UWidgetAnimation * InAnimation,OUT TArray<FString> & OutFilterStrings)
```

AST · строки 670–673

```
672 Вызывает OutFilterStrings.Add(InAnimation->GetName())
```

<a id="sym-1110680"></a>

## SUMGAnimationList::OnSelectionChanged

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 702 · function

```
void SUMGAnimationList::OnSelectionChanged(TSharedPtr<FWidgetAnimationListItem> InSelectedItem,ESelectInfo::Type SelectionInfo)
```

AST · строки 702–719

```
704 Объявляет — UWidgetAnimation* WidgetAnimation;
705 Если ( InSelectedItem.IsValid() )
707   Записывает в WidgetAnimation значение InSelectedItem->Animation
709 Иначе
711   Записывает в WidgetAnimation значение UWidgetAnimation::GetNullAnimation()
714 Объявляет — const UWidgetAnimation* CurrentWidgetAnimation = BlueprintEditor.Pin()->RefreshCurrentAnimation();
715 Если (WidgetAnimation != CurrentWidgetAnimation)
717   Вызывает BlueprintEditor.Pin()->ChangeViewedAnimation( *WidgetAnimation )
```

<a id="sym-1110681"></a>

## SUMGAnimationList::OnContextMenuOpening

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 721 · function

```
TSharedPtr<SWidget> SUMGAnimationList::OnContextMenuOpening()
```

AST · строки 721–736

```
723 Объявляет — FMenuBuilder MenuBuilder( true, CommandList.ToSharedRef() );
725 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
727 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
728 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
729 Вызывает MenuBuilder.AddMenuSeparator()
730 Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferences)
731 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
733 Вызывает MenuBuilder.EndSection()
735 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1110682"></a>

## SUMGAnimationList::FindReferencesToSelectedAnimation

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 738 · function

```
void SUMGAnimationList::FindReferencesToSelectedAnimation()
```

AST · строки 738–756

```
740 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetEditor = BlueprintEditor.Pin())
742   Объявляет — TArray< TSharedPtr<FWidgetAnimationListItem> > SelectedAnimations = AnimationListView->GetSelectedItems();
743   Если (SelectedAnimations.Num() == 1)
745     Объявляет — TSharedPtr<FWidgetAnimationListItem> SelectedAnimation = SelectedAnimations[0];
746     Объявляет — const FString VariableName = SelectedAnimation->Animation->GetName();
748     Объявляет — FMemberReference MemberReference;
749     Вызывает MemberReference.SetSelfMember(*VariableName)
750     Объявляет — const FString SearchTerm = MemberReference.GetReferenceSearchString(WidgetEditor->GetWidgetBlueprintObj()->SkeletonGeneratedClass);
752     Вызывает WidgetEditor->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
753     Вызывает WidgetEditor->SummonSearchUI(true, SearchTerm)
```

<a id="sym-1110683"></a>

## SUMGAnimationList::OnGenerateWidgetForMovieScene

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 758 · function

```
TSharedRef<ITableRow> SUMGAnimationList::OnGenerateWidgetForMovieScene(TSharedPtr<FWidgetAnimationListItem> InListItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 758–761

```
760 Возвращает SNew( SWidgetAnimationListItem, InOwnerTableView, BlueprintEditor.Pin(), InListItem )
```

<a id="sym-1110684"></a>

## SUMGAnimationList::CreateCommandList

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 763 · function

```
void SUMGAnimationList::CreateCommandList()
```

AST · строки 763–794

```
765 Записывает в CommandList значение MakeShareable(new FUICommandList)
767 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SUMGAnimationList::OnDuplicateAnimation), FCanExecuteAction::CreateSP(this, &SUMGAnimationList::CanExecuteContextMenuAction) )
773 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SUMGAnimationList::OnDeleteAnimation), FCanExecuteAction::CreateSP(this, &SUMGAnimationList::CanExecuteContextMenuAction) )
779 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SUMGAnimationList::OnRenameAnimation), FCanExecuteAction::CreateSP(this, &SUMGAnimationList::CanExecuteContextMenuAction) )
785 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferences, FExecuteAction::CreateSP(this, &SUMGAnimationList::FindReferencesToSelectedAnimation), FCanExecuteAction::CreateSP(this, &SUMGAnimationList::CanExecuteContextMenuAction) )
791 Вызывает CommandList->MapAction(FUMGEditorCommands::Get().OpenAnimDrawer, FExecuteAction::CreateSP(this, &SUMGAnimationList::ToggleAnimDrawer) )
```

<a id="sym-1110685"></a>

## SUMGAnimationList::CreateDrawerDockButtonClicked

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 796 · function

```
FReply SUMGAnimationList::CreateDrawerDockButtonClicked()
```

AST · строки 796–804

```
798 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetEditor = BlueprintEditor.Pin())
800   Вызывает WidgetEditor->DockInLayoutClicked()
803 Возвращает FReply::Handled()
```

<a id="sym-1110686"></a>

## SUMGAnimationList::CreateDrawerDockButton

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 806 · function

```
TSharedRef<SWidget> SUMGAnimationList::CreateDrawerDockButton()
```

AST · строки 806–839

```
808 Если (bIsDrawerTab)
810   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayout_Tooltip", "Docks animation drawer in tab.")) .ContentPadding(FMargin(1, 0)) .OnClicked(this, &SUMGAnimationList::CreateDrawerDockButtonClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DockInLayout", "Dock in Layout")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
838 Возвращает SNullWidget::NullWidget
```

<a id="sym-1110687"></a>

## SUMGAnimationList::CanExecuteContextMenuAction

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 841 · function

```
bool SUMGAnimationList::CanExecuteContextMenuAction() const
```

AST · строки 841–844

```
843 Возвращает AnimationListView->GetNumItemsSelected() == 1 && !BlueprintEditor.Pin()->IsPlayInEditorActive()
```

<a id="sym-1110688"></a>

## SUMGAnimationList::OnDuplicateAnimation

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 846 · function

```
void SUMGAnimationList::OnDuplicateAnimation()
```

AST · строки 846–871

```
848 Объявляет — TArray< TSharedPtr<FWidgetAnimationListItem> > SelectedAnimations = AnimationListView->GetSelectedItems();
849 Вызывает check(SelectedAnimations.Num() == 1)
851 Объявляет — TSharedPtr<FWidgetAnimationListItem> SelectedAnimation = SelectedAnimations[0];
853 Объявляет — UWidgetBlueprint* WidgetBlueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
855 Объявляет — UWidgetAnimation* NewAnimation = DuplicateObject<UWidgetAnimation> ( SelectedAnimation->Animation, WidgetBlueprint, MakeUniqueObjectName( WidgetBlueprint, UWidgetAnimation::StaticClass(), SelectedAnimation->Animation->GetFName() ) );
863 Вызывает NewAnimation->MovieScene->Rename(*NewAnimation->GetName(), nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
864 Вызывает NewAnimation->SetDisplayLabel(NewAnimation->GetName())
866 Объявляет — bool bRenameRequestPending = true;
867 Объявляет — bool bNewAnimation = true;
868 Объявляет — int32 NewIndex = Animations.Add(MakeShareable(new FWidgetAnimationListItem(NewAnimation,bRenameRequestPending,bNewAnimation)));
870 Вызывает AnimationListView->RequestScrollIntoView(Animations[NewIndex])
```

<a id="sym-1110689"></a>

## SUMGAnimationList::OnDeleteAnimation

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 874 · function

```
void SUMGAnimationList::OnDeleteAnimation()
```

AST · строки 874–902

```
876 Объявляет — TArray< TSharedPtr<FWidgetAnimationListItem> > SelectedAnimations = AnimationListView->GetSelectedItems();
877 Вызывает check(SelectedAnimations.Num() == 1)
879 Объявляет — TSharedPtr<FWidgetAnimationListItem> SelectedAnimation = SelectedAnimations[0];
881 Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin();
883 Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditorPin->GetWidgetBlueprintObj();
885 Объявляет — TArray<TObjectPtr<UWidgetAnimation>>& WidgetAnimations = WidgetBlueprint->Animations;
888 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteAnimationTransaction", "Delete Animation"));
889 Вызывает WidgetBlueprint->Modify()
890 Объявляет — const FName RemovedAnimationName = SelectedAnimation->Animation->GetFName();
892 Вызывает SelectedAnimation->Animation->Rename( NULL, GetTransientPackage() )
893 Вызывает WidgetAnimations.Remove(SelectedAnimation->Animation)
894 Вызывает WidgetBlueprint->OnVariableRemoved(RemovedAnimationName)
896 Вызывает UpdateAnimationList()
899 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
901 Вызывает WidgetBlueprintEditorPin->ChangeViewedAnimation(*UWidgetAnimation::GetNullAnimation())
```

<a id="sym-1110690"></a>

## SUMGAnimationList::OnRenameAnimation

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 904 · function

```
void SUMGAnimationList::OnRenameAnimation()
```

AST · строки 904–913

```
906 Объявляет — TArray< TSharedPtr<FWidgetAnimationListItem> > SelectedAnimations = AnimationListView->GetSelectedItems();
907 Вызывает check( SelectedAnimations.Num() == 1 )
909 Объявляет — TSharedPtr<FWidgetAnimationListItem> SelectedAnimation = SelectedAnimations[0];
910 Записывает в SelectedAnimation->bRenameRequestPending значение true
912 Вызывает AnimationListView->RequestScrollIntoView( SelectedAnimation )
```

<a id="sym-1110691"></a>

## SUMGAnimationList::ToggleAnimDrawer

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 915 · function

```
void SUMGAnimationList::ToggleAnimDrawer()
```

AST · строки 915–921

```
917 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetEditor = BlueprintEditor.Pin())
919   Вызывает WidgetEditor->ToggleAnimDrawer()
```

<a id="sym-1110692"></a>

## FAnimationTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 934 · function

```
TSharedRef<SWidget> FAnimationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 934–939

```
936 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin();
938 Возвращает SNew( SUMGAnimationList, BlueprintEditorPinned, bIsDrawerTab)
```

<a id="sym-1110693"></a>

## FAnimationTabSummoner::SpawnTab

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.cpp, строка 941 · function

```
TSharedRef<SDockTab> FAnimationTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 941–950

```
943 Объявляет — TSharedRef<SDockTab> NewTab = FWorkflowTabFactory::SpawnTab(Info);
944 Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPinned = BlueprintEditor.Pin())
946   Вызывает NewTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(BlueprintEditorPinned.ToSharedRef(), &FWidgetBlueprintEditor::OnWidgetAnimTabSequencerClosed))
947   Вызывает BlueprintEditorPinned->OnWidgetAnimTabSequencerOpened()
949 Возвращает NewTab
```

<a id="sym-1110694"></a>

## FAnimationTabSummoner::FAnimationTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.h, строка 19 · prototype

```
FAnimationTabSummoner::FAnimationTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor,bool bInIsDrawerTab=false)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110649)

<a id="sym-1110695"></a>

## FAnimationTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110692)

<a id="sym-1110696"></a>

## FAnimationTabSummoner::SpawnTab

Source/Editor/UMGEditor/Private/TabFactory/AnimationTabSummoner.h, строка 22 · prototype

```
TSharedRef<SDockTab> FAnimationTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110693)

<a id="sym-1110697"></a>

## FBindWidgetTabSummoner::FBindWidgetTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/BindWidgetTabSummoner.cpp, строка 11 · function

```
FBindWidgetTabSummoner::FBindWidgetTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 11–22

```
12 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
15 Записывает в TabLabel значение LOCTEXT("SlateBindWidgetTabLabel", "Bind Widgets")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("SlateHierarchy_ViewMenu_Desc", "Bind Widgets")
21 Записывает в ViewMenuTooltip значение LOCTEXT("SlateHierarchy_ViewMenu_ToolTip", "Show the list of widgets that needs to be binded.")
```

<a id="sym-1110698"></a>

## FBindWidgetTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/BindWidgetTabSummoner.cpp, строка 24 · function

```
TSharedRef<SWidget> FBindWidgetTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–30

```
26 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
28 Возвращает SNew(SBindWidgetView, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("BindWidget")))
```

<a id="sym-1110699"></a>

## FBindWidgetTabSummoner::FBindWidgetTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/BindWidgetTabSummoner.h, строка 18 · prototype

```
FBindWidgetTabSummoner::FBindWidgetTabSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110697)

<a id="sym-1110700"></a>

## FBindWidgetTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/BindWidgetTabSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> FBindWidgetTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110698)

<a id="sym-1110701"></a>

## FDesignerTabSummoner::FDesignerTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/DesignerTabSummoner.cpp, строка 21 · function

```
FDesignerTabSummoner::FDesignerTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 21–32

```
22 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
25 Записывает в TabLabel значение LOCTEXT("DesignerTabLabel", "Designer")
26 Записывает в TabIcon значение FSlateIcon(FUMGStyle::GetStyleSetName(), "Designer.TabIcon")
28 Записывает в bIsSingleton значение true
30 Записывает в ViewMenuDescription значение LOCTEXT("SlatePreview_ViewMenu_Desc", "Designer")
31 Записывает в ViewMenuTooltip значение LOCTEXT("SlatePreview_ViewMenu_ToolTip", "Show the Designer")
```

<a id="sym-1110702"></a>

## FDesignerTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/DesignerTabSummoner.cpp, строка 34 · function

```
TSharedRef<SWidget> FDesignerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 34–49

```
36 Если (!bEnableWidgetDesignerTools)
38   Возвращает SNew(SDesignerView, BlueprintEditor.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Designer")))
42 Объявляет — TSharedRef<TToolCompatibleMixin<SDesignerView>> DesignerView = SNew(TToolCompatibleMixin<SDesignerView>, BlueprintEditor.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Designer")));
44 Вызывает DesignerView->SetParentToolkit(BlueprintEditor.Pin())
47 Вызывает DesignerView->GetWidgetModeManger()->SetManagedWidget(DesignerView)
48 Возвращает DesignerView
```

<a id="sym-1110703"></a>

## FDesignerTabSummoner::FDesignerTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/DesignerTabSummoner.h, строка 17 · prototype

```
FDesignerTabSummoner::FDesignerTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110701)

<a id="sym-1110704"></a>

## FDesignerTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/DesignerTabSummoner.h, строка 19 · prototype

```
TSharedRef<SWidget> FDesignerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110702)

<a id="sym-1110705"></a>

## FDetailsTabSummoner::FDetailsTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/DetailsTabSummoner.cpp, строка 14 · function

```
FDetailsTabSummoner::FDetailsTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 14–25

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
18 Записывает в TabLabel значение LOCTEXT("WidgetDetails_TabLabel", "Details")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
21 Записывает в bIsSingleton значение true
23 Записывает в ViewMenuDescription значение LOCTEXT("WidgetDetails_ViewMenu_Desc", "Details")
24 Записывает в ViewMenuTooltip значение LOCTEXT("WidgetDetails_ViewMenu_ToolTip", "Show the Details")
```

<a id="sym-1110706"></a>

## FDetailsTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/DetailsTabSummoner.cpp, строка 27 · function

```
TSharedRef<SWidget> FDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–33

```
29 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
31 Возвращает SNew(SWidgetDetailsView, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Details")))
```

<a id="sym-1110707"></a>

## FDetailsTabSummoner::FDetailsTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/DetailsTabSummoner.h, строка 16 · prototype

```
FDetailsTabSummoner::FDetailsTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110705)

<a id="sym-1110708"></a>

## FDetailsTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/DetailsTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110706)

<a id="sym-1110709"></a>

## FHierarchyTabSummoner::FHierarchyTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/HierarchyTabSummoner.cpp, строка 16 · function

```
FHierarchyTabSummoner::FHierarchyTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 16–27

```
17 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
20 Записывает в TabLabel значение LOCTEXT("SlateHierarchyTabLabel", "Hierarchy")
21 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette")
23 Записывает в bIsSingleton значение true
25 Записывает в ViewMenuDescription значение LOCTEXT("SlateHierarchy_ViewMenu_Desc", "Hierarchy")
26 Записывает в ViewMenuTooltip значение LOCTEXT("SlateHierarchy_ViewMenu_ToolTip", "Show the Hierarchy")
```

<a id="sym-1110710"></a>

## FHierarchyTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/HierarchyTabSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> FHierarchyTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–35

```
31 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
33 Возвращает SNew(SHierarchyView, BlueprintEditorPtr, BlueprintEditorPtr->GetBlueprintObj()->SimpleConstructionScript) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Hierarchy")))
```

<a id="sym-1110711"></a>

## FHierarchyTabSummoner::FHierarchyTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/HierarchyTabSummoner.h, строка 16 · prototype

```
FHierarchyTabSummoner::FHierarchyTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110709)

<a id="sym-1110712"></a>

## FHierarchyTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/HierarchyTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FHierarchyTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110710)

<a id="sym-1110713"></a>

## FLibraryTabSummoner::FLibraryTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/LibraryTabSummoner.cpp, строка 11 · function

```
FLibraryTabSummoner::FLibraryTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 11–22

```
12 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
15 Записывает в TabLabel значение LOCTEXT("WidgetLibraryTabLabel", "Library")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("WidgetLibrary_ViewMenu_Desc", "Library")
21 Записывает в ViewMenuTooltip значение LOCTEXT("WidgetLibrary_ViewMenu_ToolTip", "Show the Widget Library")
```

<a id="sym-1110714"></a>

## FLibraryTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/LibraryTabSummoner.cpp, строка 24 · function

```
TSharedRef<SWidget> FLibraryTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–30

```
26 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
28 Возвращает SNew(SLibraryView, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Library")))
```

<a id="sym-1110715"></a>

## FLibraryTabSummoner::FLibraryTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/LibraryTabSummoner.h, строка 16 · prototype

```
FLibraryTabSummoner::FLibraryTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110713)

<a id="sym-1110716"></a>

## FLibraryTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/LibraryTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FLibraryTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110714)

<a id="sym-1110717"></a>

## FNavigationTabSummoner::FNavigationTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/NavigationTabSummoner.cpp, строка 14 · function

```
FNavigationTabSummoner::FNavigationTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 14–25

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
18 Записывает в TabLabel значение LOCTEXT("NavigationSimulationTabLabel", "Navigation Simulation")
19 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "SoftwareCursor_CardinalCross")
21 Записывает в bIsSingleton значение true
23 Записывает в ViewMenuDescription значение LOCTEXT("NavigationSimulation_ViewMenu_Desc", "Navigation Simulation")
24 Записывает в ViewMenuTooltip значение LOCTEXT("NavigationSimulation_ViewMenu_ToolTip", "Show the Navigation Simulation")
```

<a id="sym-1110718"></a>

## FNavigationTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/NavigationTabSummoner.cpp, строка 27 · function

```
TSharedRef<SWidget> FNavigationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–33

```
29 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
31 Возвращает SNew(SWidgetDesignerNavigation, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("WidgetDesignerNavigation")))
```

<a id="sym-1110719"></a>

## FNavigationTabSummoner::FNavigationTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/NavigationTabSummoner.h, строка 16 · prototype

```
FNavigationTabSummoner::FNavigationTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110717)

<a id="sym-1110720"></a>

## FNavigationTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/NavigationTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FNavigationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110718)

<a id="sym-1110721"></a>

## FPaletteTabSummoner::FPaletteTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PaletteTabSummoner.cpp, строка 11 · function

```
FPaletteTabSummoner::FPaletteTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 11–22

```
12 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
15 Записывает в TabLabel значение LOCTEXT("WidgetTemplatesTabLabel", "Palette")
16 Записывает в TabIcon значение FSlateIcon(FUMGStyle::GetStyleSetName(), "Palette.TabIcon")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("WidgetTemplates_ViewMenu_Desc", "Palette")
21 Записывает в ViewMenuTooltip значение LOCTEXT("WidgetTemplates_ViewMenu_ToolTip", "Show the Palette")
```

<a id="sym-1110722"></a>

## FPaletteTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PaletteTabSummoner.cpp, строка 24 · function

```
TSharedRef<SWidget> FPaletteTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–30

```
26 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
28 Возвращает SNew(SPaletteView, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Palette")))
```

<a id="sym-1110723"></a>

## FPaletteTabSummoner::FPaletteTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PaletteTabSummoner.h, строка 16 · prototype

```
FPaletteTabSummoner::FPaletteTabSummoner(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110721)

<a id="sym-1110724"></a>

## FPaletteTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PaletteTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FPaletteTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110722)

<a id="sym-1110725"></a>

## UE::UMG::Editor::FPreviewDetailsTabSummoner::FPreviewDetailsTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PreviewDetailsTabSummoner.cpp, строка 16 · function

```
UE::UMG::Editor::FPreviewDetailsTabSummoner::FPreviewDetailsTabSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 16–27

```
17 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
20 Записывает в TabLabel значение LOCTEXT("DebugDetails_TabLabel", "Detail View")
21 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDebugger.TabIcon")
23 Записывает в bIsSingleton значение true
25 Записывает в ViewMenuDescription значение LOCTEXT("DebugDetails_ViewMenu_Desc", "Detail View")
26 Записывает в ViewMenuTooltip значение LOCTEXT("DebugDetails_ViewMenu_ToolTip", "Show the Detail View")
```

<a id="sym-1110726"></a>

## UE::UMG::Editor::FPreviewDetailsTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PreviewDetailsTabSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> UE::UMG::Editor::FPreviewDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–32

```
31 Возвращает SNew(SPreviewDetails, BlueprintEditor.Pin())
```

<a id="sym-1110727"></a>

## UE::UMG::Editor::FPreviewDetailsTabSummoner::FPreviewDetailsTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PreviewDetailsTabSummoner.h, строка 19 · prototype

```
UE::UMG::Editor::FPreviewDetailsTabSummoner::FPreviewDetailsTabSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110725)

<a id="sym-1110728"></a>

## UE::UMG::Editor::FPreviewDetailsTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PreviewDetailsTabSummoner.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::UMG::Editor::FPreviewDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110726)

<a id="sym-1110729"></a>

## UE::UMG::Editor::FWidgetPreviewTabSummoner::FWidgetPreviewTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PreviewTabSummoner.cpp, строка 17 · function

```
UE::UMG::Editor::FWidgetPreviewTabSummoner::FWidgetPreviewTabSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 17–28

```
18 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
21 Записывает в TabLabel значение LOCTEXT("DebugPreview_TabLabel", "Preview")
22 Записывает в TabIcon значение FSlateIcon(FUMGStyle::GetStyleSetName(), "BlueprintDebugger.TabIcon")
24 Записывает в bIsSingleton значение true
26 Записывает в ViewMenuDescription значение LOCTEXT("DebugPreview_ViewMenu_Desc", "Preview")
27 Записывает в ViewMenuTooltip значение LOCTEXT("DebugPreview_ViewMenu_ToolTip", "Show the Preview")
```

<a id="sym-1110730"></a>

## UE::UMG::Editor::FWidgetPreviewTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PreviewTabSummoner.cpp, строка 30 · function

```
TSharedRef<SWidget> UE::UMG::Editor::FWidgetPreviewTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 30–34

```
32 Возвращает SNew(SWidgetPreview, BlueprintEditor.Pin()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Preview")))
```

<a id="sym-1110731"></a>

## UE::UMG::Editor::FWidgetPreviewTabSummoner::FWidgetPreviewTabSummoner

Source/Editor/UMGEditor/Private/TabFactory/PreviewTabSummoner.h, строка 18 · prototype

```
UE::UMG::Editor::FWidgetPreviewTabSummoner::FWidgetPreviewTabSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110729)

<a id="sym-1110732"></a>

## UE::UMG::Editor::FWidgetPreviewTabSummoner::CreateTabBody

Source/Editor/UMGEditor/Private/TabFactory/PreviewTabSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::UMG::Editor::FWidgetPreviewTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110730)

<a id="sym-1110733"></a>

## FWidgetTemplate::FWidgetTemplate

Source/Editor/UMGEditor/Private/Templates/WidgetTemplate.cpp, строка 5 · function

```
FWidgetTemplate::FWidgetTemplate()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1110734"></a>

## FWidgetTemplateBlueprintClass::FWidgetTemplateBlueprintClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 23 · function

```
FWidgetTemplateBlueprintClass::FWidgetTemplateBlueprintClass(const FAssetData & InWidgetAssetData,TSubclassOf<UUserWidget> InUserWidgetClass)
```

AST · строки 23–46

```
24 Инициализирует — : FWidgetTemplateClass(InWidgetAssetData, InUserWidgetClass)
27 Объявляет — static const FTopLevelAssetPath WidgetBlueprintGeneratedClassAssetPath = UWidgetBlueprintGeneratedClass::StaticClass()->GetClassPathName();
28 Объявляет — static const FTopLevelAssetPath BlueprintGeneratedClassAssetPath = UBlueprintGeneratedClass::StaticClass()->GetClassPathName();
29 Объявляет — bool bClassIsUWidgetBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(InUserWidgetClass.Get()) != nullptr;
30 Записывает в bIsBlueprintGeneratedClass значение WidgetBlueprintGeneratedClassAssetPath == InWidgetAssetData.AssetClassPath || BlueprintGeneratedClassAssetPath == InWidgetAssetData.AssetClassPath || bClassIsUWidgetBlueprintGeneratedClass
33 Если (bIsBlueprintGeneratedClass && !InUserWidgetClass && InWidgetAssetData.IsValid())
35   Объявляет — FString ParentClassName;
36   Если (!WidgetAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
38     Вызывает WidgetAssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
40   Если (!ParentClassName.IsEmpty())
42     Объявляет — const FString RedirectedClassPath = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(ParentClassName)).ToString();
43     Записывает в CachedParentClass значение UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(RedirectedClassPath))
```

<a id="sym-1110735"></a>

## FWidgetTemplateBlueprintClass::~FWidgetTemplateBlueprintClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 48 · function

```
FWidgetTemplateBlueprintClass::~FWidgetTemplateBlueprintClass()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1110736"></a>

## FWidgetTemplateBlueprintClass::GetCategory

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 52 · function

```
FText FWidgetTemplateBlueprintClass::GetCategory() const
```

AST · строки 52–62

```
54 Если (WidgetClass.Get())
56   Возвращает FWidgetBlueprintEditorUtils::GetPaletteCategory(WidgetClass.Get())
58 Иначе
60   Возвращает FWidgetBlueprintEditorUtils::GetPaletteCategory(WidgetAssetData, CachedParentClass.Get())
```

<a id="sym-1110737"></a>

## FWidgetTemplateBlueprintClass::Create

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 64 · function

```
UWidget * FWidgetTemplateBlueprintClass::Create(UWidgetTree * Tree)
```

AST · строки 64–82

```
67 Если (!WidgetClass.Get())
69   Объявляет — FString AssetPath = WidgetAssetData.GetObjectPathString();
71   Если (bIsBlueprintGeneratedClass)
73     Записывает в WidgetClass значение LoadObject<UBlueprintGeneratedClass>(nullptr, *AssetPath)
75   Иначе
75     Если (UBlueprint* LoadedWidget = LoadObject<UBlueprint>(nullptr, *AssetPath))
77       Записывает в WidgetClass значение *LoadedWidget->GeneratedClass
81 Возвращает FWidgetTemplateClass::CreateNamed(Tree, FName(*FBlueprintEditorUtils::GetClassNameWithoutSuffix(WidgetClass.Get())))
```

<a id="sym-1110738"></a>

## FWidgetTemplateBlueprintClass::GetIcon

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 84 · function

```
const FSlateBrush * FWidgetTemplateBlueprintClass::GetIcon() const
```

AST · строки 84–95

```
86 Если (CachedParentClass.IsValid() && CachedParentClass->IsChildOf(UWidget::StaticClass()) && !CachedParentClass->IsChildOf(UUserWidget::StaticClass()))
88   Возвращает FSlateIconFinder::FindIconBrushForClass(CachedParentClass.Get())
90 Иначе
92   Возвращает FSlateIconFinder::FindIconBrushForClass(UUserWidget::StaticClass())
```

<a id="sym-1110739"></a>

## FWidgetTemplateBlueprintClass::GetToolTip

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 97 · function

```
TSharedRef<IToolTip> FWidgetTemplateBlueprintClass::GetToolTip() const
```

AST · строки 97–113

```
99 Объявляет — FText Description;
101 Объявляет — FString DescriptionStr = WidgetAssetData.GetTagValueRef<FString>( GET_MEMBER_NAME_CHECKED( UBlueprint, BlueprintDescription ) );
102 Если ( !DescriptionStr.IsEmpty() )
104   Вызывает DescriptionStr.ReplaceInline( TEXT( "\\n" ), TEXT( "\n" ) )
105   Записывает в Description значение FText::FromString( MoveTemp(DescriptionStr) )
107 Иначе
109   Записывает в Description значение Name
112 Возвращает IDocumentation::Get()->CreateToolTip( Description, nullptr, FString( TEXT( "Shared/Types/" ) ) + Name.ToString(), TEXT( "Class" ) )
```

<a id="sym-1110740"></a>

## FWidgetTemplateBlueprintClass::OnDoubleClicked

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 115 · function

```
FReply FWidgetTemplateBlueprintClass::OnDoubleClicked()
```

AST · строки 115–119

```
117 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset( WidgetAssetData.GetAsset() )
118 Возвращает FReply::Handled()
```

<a id="sym-1110741"></a>

## FWidgetTemplateBlueprintClass::Supports

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateBlueprintClass.cpp, строка 121 · function

```
bool FWidgetTemplateBlueprintClass::Supports(UClass * InClass)
```

AST · строки 121–124

```
123 Возвращает InClass != nullptr && InClass->IsChildOf(UWidgetBlueprint::StaticClass())
```

<a id="sym-1110742"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 20 · function

```
FWidgetTemplateClass::FWidgetTemplateClass()
```

AST · строки 20–25

```
21 Инициализирует — : WidgetClass(nullptr)
24 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FWidgetTemplateClass::OnObjectsReplaced)
```

<a id="sym-1110743"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 27 · function

```
FWidgetTemplateClass::FWidgetTemplateClass(TSubclassOf<UWidget> InWidgetClass)
```

AST · строки 27–34

```
28 Инициализирует — : WidgetClass(InWidgetClass.Get())
30 Записывает в Name значение WidgetClass->GetDisplayNameText()
33 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FWidgetTemplateClass::OnObjectsReplaced)
```

<a id="sym-1110744"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 36 · function

```
FWidgetTemplateClass::FWidgetTemplateClass(const FAssetData & InWidgetAssetData,TSubclassOf<UWidget> InWidgetClass)
```

AST · строки 36–66

```
37 Инициализирует — : WidgetAssetData(InWidgetAssetData)
39 Если (InWidgetClass)
41   Записывает в WidgetClass значение *InWidgetClass
42   Записывает в Name значение WidgetClass->GetDisplayNameText()
44 Иначе
46   Объявляет — FString AssetName = WidgetAssetData.AssetName.ToString();
47   Вызывает AssetName.RemoveFromEnd(TEXT("_C"), ESearchCase::CaseSensitive)
48   Записывает в Name значение FText::FromString(FName::NameToDisplayString(AssetName, false))
51   Если (InWidgetAssetData.IsValid())
53     Объявляет — FString ParentClassName;
54     Если (!WidgetAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
56       Вызывает WidgetAssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
58     Если (!ParentClassName.IsEmpty())
60       Объявляет — const FString RedirectedClassPath = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(ParentClassName)).ToString();
61       Записывает в CachedParentClass значение UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(RedirectedClassPath))
62       Вызывает ensure(CachedParentClass == nullptr || CachedParentClass->IsChildOf(UWidget::StaticClass()))
```

<a id="sym-1110745"></a>

## FWidgetTemplateClass::~FWidgetTemplateClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 68 · function

```
FWidgetTemplateClass::~FWidgetTemplateClass()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1110746"></a>

## FWidgetTemplateClass::GetCategory

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 73 · function

```
FText FWidgetTemplateClass::GetCategory() const
```

AST · строки 73–83

```
75 Если (WidgetClass.Get())
77   Возвращает FWidgetBlueprintEditorUtils::GetPaletteCategory(WidgetClass.Get())
79 Иначе
81   Возвращает FWidgetBlueprintEditorUtils::GetPaletteCategory(WidgetAssetData, CachedParentClass.Get())
```

<a id="sym-1110747"></a>

## FWidgetTemplateClass::Create

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 85 · function

```
UWidget * FWidgetTemplateClass::Create(UWidgetTree * Tree)
```

AST · строки 85–96

```
88 Если (!WidgetClass.Get())
90   Объявляет — FString AssetPath = WidgetAssetData.GetObjectPathString();
91   Объявляет — UBlueprint* LoadedBP = LoadObject<UBlueprint>(nullptr, *AssetPath);
92   Записывает в WidgetClass значение *LoadedBP->GeneratedClass
95 Возвращает CreateNamed(Tree, NAME_None)
```

<a id="sym-1110748"></a>

## FWidgetTemplateClass::GetIcon

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 98 · function

```
const FSlateBrush * FWidgetTemplateClass::GetIcon() const
```

AST · строки 98–112

```
100 Если (WidgetClass.IsValid())
102   Возвращает FSlateIconFinder::FindIconBrushForClass(WidgetClass.Get())
104 Иначе
104   Если (CachedParentClass.IsValid() && CachedParentClass->IsChildOf(UWidget::StaticClass()) && !CachedParentClass->IsChildOf(UUserWidget::StaticClass()))
106     Возвращает FSlateIconFinder::FindIconBrushForClass(CachedParentClass.Get())
108   Иначе
110     Возвращает FSlateIconFinder::FindIconBrushForClass(UWidget::StaticClass())
```

<a id="sym-1110749"></a>

## FWidgetTemplateClass::GetToolTip

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 114 · function

```
TSharedRef<IToolTip> FWidgetTemplateClass::GetToolTip() const
```

AST · строки 114–118

```
116 Объявляет — const FString ExcerptName = WidgetClass.IsValid() ? WidgetClass->GetName() : Name.ToString();
117 Возвращает IDocumentation::Get()->CreateToolTip(GetToolTipText(), nullptr, FString(TEXT("Shared/Types/")) + ExcerptName, TEXT("Class"))
```

<a id="sym-1110750"></a>

## FWidgetTemplateClass::GetToolTipText

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 120 · function

```
FText FWidgetTemplateClass::GetToolTipText() const
```

AST · строки 120–135

```
122 Если (WidgetClass.IsValid())
124   Возвращает WidgetClass->GetToolTipText()
127 Объявляет — FString DescriptionStr = WidgetAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDescription));
128 Если (!DescriptionStr.IsEmpty())
130   Вызывает DescriptionStr.ReplaceInline(TEXT("\\n"), TEXT("\n"))
131   Возвращает FText::FromString(MoveTemp(DescriptionStr))
134 Возвращает Name
```

<a id="sym-1110751"></a>

## FWidgetTemplateClass::GetFilterStrings

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 137 · function

```
void FWidgetTemplateClass::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 137–148

```
139 Вызывает FWidgetTemplate::GetFilterStrings(OutStrings)
140 Если (WidgetClass.IsValid())
142   Вызывает OutStrings.Add(WidgetClass->GetName())
144 Если (WidgetAssetData.IsValid())
146   Вызывает OutStrings.Add(WidgetAssetData.AssetName.ToString())
```

<a id="sym-1110752"></a>

## FWidgetTemplateClass::OnObjectsReplaced

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 150 · function

```
void FWidgetTemplateClass::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 150–157

```
152 Объявляет — UObject* const* NewObject = ReplacementMap.Find(WidgetClass.Get());
153 Если (NewObject)
155   Записывает в WidgetClass значение CastChecked<UClass>(*NewObject)
```

<a id="sym-1110753"></a>

## FWidgetTemplateClass::CreateNamed

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateClass.cpp, строка 159 · function

```
UWidget * FWidgetTemplateClass::CreateNamed(class UWidgetTree * Tree,FName NameOverride)
```

AST · строки 159–194

```
161 Если (Tree == nullptr || !WidgetClass.IsValid() || WidgetClass.Get()->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
163   Возвращает nullptr
168 Если (Tree->RootWidget == nullptr)
170   Если (const UWidgetBlueprint* WidgetBP = Cast<UWidgetBlueprint>(Tree->GetOuter()))
172     Объявляет — const UWidgetBlueprintGeneratedClass* BaseWidgetClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBP->GeneratedClass);
173     Объявляет — const UWidgetBlueprintGeneratedClass* ParentWidgetClass = BaseWidgetClass ? BaseWidgetClass->FindWidgetTreeOwningClass() : nullptr;
174     Если (ParentWidgetClass != BaseWidgetClass && ParentWidgetClass != nullptr)
176       Записывает в NameOverride значение MakeUniqueObjectName(ParentWidgetClass->GetWidgetTreeArchetype(), WidgetClass.Get(), NameOverride)
181 Если (NameOverride != NAME_None)
183   Объявляет — UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Tree, *NameOverride.ToString());
184   Если (ExistingObject != nullptr)
186     Записывает в NameOverride значение MakeUniqueObjectName(Tree, WidgetClass.Get(), NameOverride)
190 Объявляет — UWidget* NewWidget = Tree->ConstructWidget<UWidget>(WidgetClass.Get(), NameOverride);
191 Вызывает NewWidget->CreatedFromPalette()
193 Возвращает NewWidget
```

<a id="sym-1110754"></a>

## FWidgetTemplateImageClass::FWidgetTemplateImageClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateImageClass.cpp, строка 8 · function

```
FWidgetTemplateImageClass::FWidgetTemplateImageClass(const FAssetData & InAssetData)
```

AST · строки 8–11

```
9 Инициализирует — : FWidgetTemplateClass(InAssetData, UImage::StaticClass())
10 Пустое тело функции.
```

<a id="sym-1110755"></a>

## FWidgetTemplateImageClass::~FWidgetTemplateImageClass

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateImageClass.cpp, строка 13 · function

```
FWidgetTemplateImageClass::~FWidgetTemplateImageClass()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1110756"></a>

## FWidgetTemplateImageClass::Create

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateImageClass.cpp, строка 17 · function

```
UWidget * FWidgetTemplateImageClass::Create(UWidgetTree * WidgetTree)
```

AST · строки 17–30

```
19 Объявляет — UWidget* Widget = FWidgetTemplateClass::Create(WidgetTree);
21 Если (Cast<UImage>(Widget) != nullptr && Supports(FindObject<UClass>(WidgetAssetData.AssetClassPath)) )
23   Объявляет — UImage* ImageWidget = Cast<UImage>(Widget);
25   Объявляет — UObject* ImageResource = FindObject<UObject>(nullptr, *WidgetAssetData.GetObjectPathString());
26   Вызывает ImageWidget->SetBrushResourceObject(ImageResource)
29 Возвращает Widget
```

<a id="sym-1110757"></a>

## FWidgetTemplateImageClass::Supports

Source/Editor/UMGEditor/Private/Templates/WidgetTemplateImageClass.cpp, строка 32 · function

```
bool FWidgetTemplateImageClass::Supports(UClass * InClass)
```

AST · строки 32–39

```
34 Объявляет — static const UClass* SlateTextureAtlasInterface = FindObject<UClass>(nullptr, TEXT("/Script/Engine.SlateTextureAtlasInterface"));
36 Возвращает InClass != nullptr && ( InClass->IsChildOf(UTexture::StaticClass()) || InClass->IsChildOf(UMaterialInterface::StaticClass()) || InClass->ImplementsInterface(SlateTextureAtlasInterface) )
```

<a id="sym-1110758"></a>

## UWidgetEditorModeUISubsystem::Initialize

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 12 · function

```
void UWidgetEditorModeUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–16

```
14 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::GetModuleChecked<IUMGEditorModule>("UMGEditor");
15 Вызывает UMGEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UWidgetEditorModeUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-1110759"></a>

## UWidgetEditorModeUISubsystem::Deinitialize

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 18 · function

```
void UWidgetEditorModeUISubsystem::Deinitialize()
```

AST · строки 18–22

```
20 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::GetModuleChecked<IUMGEditorModule>("UMGEditor");
21 Вызывает UMGEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-1110760"></a>

## UWidgetEditorModeUISubsystem::RegisterLayoutExtensions

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 24 · function

```
void UWidgetEditorModeUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 24–28

```
26 Объявляет — FTabManager::FTab NewTab(FTabId(UAssetEditorUISubsystem::TopLeftTabID, ETabIdFlags::SaveLayout), ETabState::ClosedTab);
27 Вызывает Extender.ExtendLayout(FDesignerTabSummoner::ToolPaletteTabID, ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-1110761"></a>

## FWidgetEditorModeUILayer::FWidgetEditorModeUILayer

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 30 · function

```
FWidgetEditorModeUILayer::FWidgetEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 30–32

```
30 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
32 Пустое тело функции.
```

<a id="sym-1110762"></a>

## FWidgetEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 34 · function

```
void FWidgetEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 34–45

```
36 Если (!Toolkit->IsAssetEditor())
38   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
39   Записывает в HostedToolkit значение Toolkit
40   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
41   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
42   Вызывает RegisterModeTabSpawners()
43   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
```

<a id="sym-1110763"></a>

## FWidgetEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 47 · function

```
void FWidgetEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 47–53

```
49 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
51   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1110764"></a>

## FWidgetEditorModeUILayer::GetModeMenuCategory

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.cpp, строка 55 · function

```
TSharedPtr<FWorkspaceItem> FWidgetEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 55–59

```
57 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
58 Возвращает MenuStructure.GetLevelEditorModesCategory()
```

<a id="sym-1110765"></a>

## UWidgetEditorModeUISubsystem::Initialize

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 14 · prototype

```
void UWidgetEditorModeUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110758)

<a id="sym-1110766"></a>

## UWidgetEditorModeUISubsystem::Deinitialize

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 15 · prototype

```
void UWidgetEditorModeUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110759)

<a id="sym-1110767"></a>

## UWidgetEditorModeUISubsystem::RegisterLayoutExtensions

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 16 · prototype

```
void UWidgetEditorModeUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110760)

<a id="sym-1110768"></a>

## FWidgetEditorModeUILayer::FWidgetEditorModeUILayer

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 24 · prototype

```
FWidgetEditorModeUILayer::FWidgetEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110761)

<a id="sym-1110769"></a>

## FWidgetEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 26 · prototype

```
void FWidgetEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110762)

<a id="sym-1110770"></a>

## FWidgetEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 27 · prototype

```
void FWidgetEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110763)

<a id="sym-1110771"></a>

## FWidgetEditorModeUILayer::GetModeMenuCategory

Source/Editor/UMGEditor/Private/ToolPalette/WidgetEditorModeUILayer.h, строка 29 · prototype

```
TSharedPtr<FWorkspaceItem> FWidgetEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110764)

<a id="sym-1110772"></a>

## FUIComponentClipboardExtension::AppendToClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 12 · function

```
void FUIComponentClipboardExtension::AppendToClipboard(const UWidget * Widget,const FExportArgs & ExportArgs)
```

AST · строки 12–30

```
14 Вызывает check(ExportArgs.Out)
16 Если (const UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
18   Если (const UUIComponentWidgetBlueprintExtension* ComponentExtension = UUIComponentWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
20     Перебор — for (const UUIComponent* Component : ComponentExtension->GetComponentsFor(Widget))
22       Объявляет — UUIComponentWidgetPair* ComponentWidgetPair = NewObject<UUIComponentWidgetPair>();
23       Записывает в ComponentWidgetPair->WidgetName значение Widget->GetFName()
24       Записывает в ComponentWidgetPair->Component значение CastChecked<UUIComponent>(StaticDuplicateObject(Component, ComponentWidgetPair))
26       Вызывает UExporter::ExportToOutputDevice(ExportArgs.Context, ComponentWidgetPair, ExportArgs.Exporter, *ExportArgs.Out, ExportArgs.FileType, ExportArgs.Indent, ExportArgs.PortFlags, ExportArgs.bSelectedOnly, ExportArgs.ExportRootScope)
```

<a id="sym-1110773"></a>

## FUIComponentClipboardExtension::CanAppendToClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 32 · function

```
bool FUIComponentClipboardExtension::CanAppendToClipboard(const UWidget * Widget) const
```

AST · строки 32–39

```
34 Если (FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
36   Возвращает true
38 Возвращает false
```

<a id="sym-1110774"></a>

## FUIComponentClipboardExtension::ProcessImportedText

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 41 · function

```
void FUIComponentClipboardExtension::ProcessImportedText(const UWidgetBlueprint * WidgetBlueprint,const FString & TextToImport,UPackage * & TempPackage)
```

AST · строки 41–45

```
43 Вызывает Factory.Reinit()
44 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
```

<a id="sym-1110775"></a>

## FUIComponentClipboardExtension::CanImportFromClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 47 · function

```
bool FUIComponentClipboardExtension::CanImportFromClipboard(const UWidget * Widget) const
```

AST · строки 47–50

```
49 Возвращает !Factory.IsEmpty()
```

<a id="sym-1110776"></a>

## FUIComponentClipboardExtension::ImportDataToWidget

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 52 · function

```
void FUIComponentClipboardExtension::ImportDataToWidget(const UWidget * Widget,FName OldWidgetName)
```

Передаёт управление Factory.AddProcessedComponentsTo с аргументами Widget, OldWidgetName. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Factory.AddProcessedComponentsTo(Widget, OldWidgetName)
```

<a id="sym-1110777"></a>

## FUIComponentClipboardExtension::CanWidgetAcceptPaste

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 57 · function

```
bool FUIComponentClipboardExtension::CanWidgetAcceptPaste(const UWidget * Widget) const
```

AST · строки 57–61

```
59 Объявляет — constexpr bool bCanWidgetAcceptPaste = true;
60 Возвращает bCanWidgetAcceptPaste
```

<a id="sym-1110778"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::FExtensionTextFactory

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 63 · function

```
FUIComponentClipboardExtension::FExtensionTextFactory::FExtensionTextFactory()
```

Границы Ctags · строки 63–66

```
65 Пустое тело функции.
```

<a id="sym-1110779"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::CanCreateClass

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 68 · function

```
bool FUIComponentClipboardExtension::FExtensionTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

Границы Ctags · строки 68–72

```
70 Объявляет — const bool bIsComponentWidgetPair = ObjectClass->IsChildOf(UUIComponentWidgetPair::StaticClass());
71 Возвращает bIsComponentWidgetPair
```

<a id="sym-1110780"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::ProcessConstructedObject

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 74 · function

```
void FUIComponentClipboardExtension::FExtensionTextFactory::ProcessConstructedObject(UObject * NewObject)
```

Границы Ctags · строки 74–82

```
76 Вызывает check(NewObject)
78 Если (UUIComponentWidgetPair* ComponentWidgetPair = Cast<UUIComponentWidgetPair>(NewObject))
80   Вызывает NewComponentWidgetPairs.Add(ComponentWidgetPair)
```

<a id="sym-1110781"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::AddProcessedComponentsTo

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.cpp, строка 83 · function

```
void FUIComponentClipboardExtension::FExtensionTextFactory::AddProcessedComponentsTo(const UWidget * Widget,FName OldWidgetName)
```

Границы Ctags · строки 83–103

```
85 Если (IsEmpty())
87   Завершает вызов без значения
90 Объявляет — UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget);
92 Если (UUIComponentWidgetBlueprintExtension* ComponentExtension = WidgetBlueprint ? UUIComponentWidgetBlueprintExtension::RequestExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint) : nullptr)
94   Перебор — for (const UUIComponentWidgetPair* Pair : NewComponentWidgetPairs)
96     Объявляет — UUIComponent* NewComponent = Pair->Component;
97     Если (NewComponent && Pair->WidgetName == OldWidgetName)
99       Вызывает ComponentExtension->AddOrReplaceComponent(NewComponent, Widget->GetFName())
```

<a id="sym-1110782"></a>

## UUIComponentWidgetPair::UUIComponentWidgetPair

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 20 · function

```
UUIComponentWidgetPair::UUIComponentWidgetPair()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1110783"></a>

## FUIComponentClipboardExtension::AppendToClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 33 · prototype

```
void FUIComponentClipboardExtension::AppendToClipboard(const UWidget * Widget,const FExportArgs & ExportArgs)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110772)

Комментарий исходника

```
~ Begin IClipboardExtension overrides
```

<a id="sym-1110784"></a>

## FUIComponentClipboardExtension::CanAppendToClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 34 · prototype

```
bool FUIComponentClipboardExtension::CanAppendToClipboard(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110773)

<a id="sym-1110785"></a>

## FUIComponentClipboardExtension::ProcessImportedText

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 35 · prototype

```
void FUIComponentClipboardExtension::ProcessImportedText(const UWidgetBlueprint * WidgetBlueprint,const FString & TextToImport,UPackage * & TempPackage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110774)

<a id="sym-1110786"></a>

## FUIComponentClipboardExtension::CanImportFromClipboard

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 36 · prototype

```
bool FUIComponentClipboardExtension::CanImportFromClipboard(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110775)

<a id="sym-1110787"></a>

## FUIComponentClipboardExtension::ImportDataToWidget

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 37 · prototype

```
void FUIComponentClipboardExtension::ImportDataToWidget(const UWidget * Widget,FName OldWidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110776)

<a id="sym-1110788"></a>

## FUIComponentClipboardExtension::CanWidgetAcceptPaste

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 38 · prototype

```
bool FUIComponentClipboardExtension::CanWidgetAcceptPaste(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110777)

<a id="sym-1110789"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::FExtensionTextFactory

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 46 · prototype

```
FUIComponentClipboardExtension::FExtensionTextFactory::FExtensionTextFactory()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110778)

<a id="sym-1110790"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::CanCreateClass

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 49 · prototype

```
bool FUIComponentClipboardExtension::FExtensionTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110779)

Комментарий исходника

```
~ Begin FCustomizableTextObjectFactory overrides
```

<a id="sym-1110791"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::ProcessConstructedObject

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 50 · prototype

```
void FUIComponentClipboardExtension::FExtensionTextFactory::ProcessConstructedObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110780)

<a id="sym-1110792"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::AddProcessedComponentsTo

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 53 · prototype

```
void FUIComponentClipboardExtension::FExtensionTextFactory::AddProcessedComponentsTo(const UWidget * Widget,FName OldWidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110781)

<a id="sym-1110793"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::Reinit

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 55 · function

```
void FUIComponentClipboardExtension::FExtensionTextFactory::Reinit()
```

Передаёт управление NewComponentWidgetPairs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает NewComponentWidgetPairs.Empty()
```

<a id="sym-1110794"></a>

## FUIComponentClipboardExtension::FExtensionTextFactory::IsEmpty

Source/Editor/UMGEditor/Private/UIComponentClipboardExtension.h, строка 60 · function

```
bool FUIComponentClipboardExtension::FExtensionTextFactory::IsEmpty() const
```

Возвращает результат NewComponentWidgetPairs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает NewComponentWidgetPairs.IsEmpty()
```

<a id="sym-1110795"></a>

## FUIComponentUtils::CreateClassViewerInitializationOptions

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 19 · function

```
FClassViewerInitializationOptions FUIComponentUtils::CreateClassViewerInitializationOptions(const TSet<const UClass * > & ExistingComponentClasses)
```

AST · строки 19–34

```
21 Объявляет — FClassViewerInitializationOptions Options;
22 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
23 Объявляет — TSharedPtr<FUIComponentUtils::FUIComponentClassFilter> Filter = MakeShared<FUIComponentUtils::FUIComponentClassFilter>();
24 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
26 Записывает в Filter->DisallowedClassFlags значение CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown | CLASS_Abstract
27 Вызывает Filter->AllowedChildrenOfClasses.Add(UUIComponent::StaticClass())
31 Записывает в Filter->ExcludedHierarchyClasses значение ExistingComponentClasses
33 Возвращает Options
```

<a id="sym-1110796"></a>

## FUIComponentUtils::OnWidgetRenamed

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 36 · function

```
void FUIComponentUtils::OnWidgetRenamed(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const FName & OldVarName,const FName & NewVarName)
```

AST · строки 36–54

```
39 Если (UUIComponentWidgetBlueprintExtension* Extension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
41   Вызывает Extension->RenameWidget(OldVarName, NewVarName)
44 Если (BlueprintEditor)
46   Если (const UUserWidget* PreviewWidget = BlueprintEditor->GetPreview())
48     Если (UUIComponentUserWidgetExtension* UserWidgetExtension = PreviewWidget->GetExtension<UUIComponentUserWidgetExtension>())
50       Вызывает UserWidgetExtension->RenameWidget(OldVarName, NewVarName)
```

<a id="sym-1110797"></a>

## FUIComponentUtils::ReplaceComponentVariableReferences

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 56 · function

```
void FUIComponentUtils::ReplaceComponentVariableReferences(UWidgetBlueprint * WidgetBlueprint,const FName & OldWidgetName,const FName & NewWidgetName)
```

AST · строки 56–62

```
58 Если (UUIComponentWidgetBlueprintExtension* Extension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
60   Вызывает Extension->ReplaceComponentVariableReferences(OldWidgetName, NewWidgetName)
```

<a id="sym-1110798"></a>

## FUIComponentUtils::AddComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 64 · function

```
UWidget * FUIComponentUtils::AddComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClass,const FName WidgetName,FText & OutErrorMessage)
```

AST · строки 64–97

```
66 Если (ComponentClass == nullptr)
68   Записывает в OutErrorMessage значение LOCTEXT("AddComponentMissingComponentClass", "Failed to create UI component: missing ComponentClass.")
69   Возвращает nullptr
71 Объявляет — const FScopedTransaction Transaction( FText::Format( LOCTEXT("AddComponentTransaction", "Add Component {0} to {1}"), FText::FromString(ComponentClass->GetName()), FText::FromName(WidgetName)));
72 Объявляет — UUIComponentWidgetBlueprintExtension* WidgetBlueprintExtension = UUIComponentWidgetBlueprintExtension::RequestExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint);
73 Если (!WidgetBlueprintExtension)
75   Записывает в OutErrorMessage значение LOCTEXT("AddComponentExtensionFailed", "Failed to create UI component: request extension failed.")
76   Возвращает nullptr
79 Объявляет — UUIComponent* ComponentArchetype = WidgetBlueprintExtension->AddComponent(ComponentClass, WidgetName, OutErrorMessage);
80 Если (!ComponentArchetype)
82   Возвращает nullptr
85 Объявляет — UUserWidget* PreviewWidget = BlueprintEditor ? BlueprintEditor->GetPreview() : nullptr;
86 Если (PreviewWidget)
89   Если (UUIComponentUserWidgetExtension* UserWidgetExtension = WidgetBlueprintExtension->GetOrCreateExtension(PreviewWidget))
91     Вызывает UserWidgetExtension->CreateAndAddComponent(ComponentArchetype, WidgetName)
95 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
96 Возвращает WidgetBlueprint->WidgetTree->FindWidget(WidgetName)
```

<a id="sym-1110799"></a>

## FUIComponentUtils::RemoveComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 99 · function

```
bool FUIComponentUtils::RemoveComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClass,const FName WidgetName,FText & OutErrorMessage)
```

AST · строки 99–138

```
101 Если (ComponentClass == nullptr)
103   Записывает в OutErrorMessage значение LOCTEXT("RemoveComponentMissingComponentClass", "Failed to Remove UI component: missing ComponentClass.")
104   Возвращает false
107 Объявляет — UUIComponentWidgetBlueprintExtension* WidgetBlueprintExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint);
108 Если (!WidgetBlueprintExtension)
110   Записывает в OutErrorMessage значение LOCTEXT("RemoveComponentNoExtension", "No UI components found on this widget blueprint.")
111   Возвращает false
114 Если (!WidgetBlueprintExtension->GetComponent(ComponentClass, WidgetName))
116   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("RemoveComponentNotFound", "UI component '{0}' not found on widget '{1}'."), FText::FromString(ComponentClass->GetName()), FText::FromName(WidgetName))
119   Возвращает false
122 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveComponentTransaction", "Remove Component {0} from {1}"), FText::FromString(ComponentClass->GetName()), FText::FromName(WidgetName)));
123 Вызывает WidgetBlueprintExtension->RemoveComponent(ComponentClass, WidgetName)
126 Если (BlueprintEditor)
128   Если (const UUserWidget* PreviewWidget = BlueprintEditor->GetPreview())
130     Если (UUIComponentUserWidgetExtension* UserWidgetExtension = PreviewWidget->GetExtension<UUIComponentUserWidgetExtension>())
132       Вызывает UserWidgetExtension->RemoveComponent(ComponentClass, WidgetName)
136 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
137 Возвращает true
```

<a id="sym-1110800"></a>

## FUIComponentUtils::MoveComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 140 · function

```
bool FUIComponentUtils::MoveComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClassToMove,const UClass * RelativeToComponentClass,const FName WidgetName,bool bMoveAfter,FText & OutErrorMessage)
```

AST · строки 140–181

```
142 Объявляет — UUIComponentWidgetBlueprintExtension* WidgetBlueprintExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint);
143 Если (!WidgetBlueprintExtension)
145   Записывает в OutErrorMessage значение LOCTEXT("MoveComponentNoExtension", "No UI components found on this widget blueprint.")
146   Возвращает false
149 Если (!WidgetBlueprintExtension->GetComponent(ComponentClassToMove, WidgetName))
151   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MoveComponentToMoveNotFound", "UI component '{0}' not found on widget '{1}'."), FText::FromString(ComponentClassToMove->GetName()), FText::FromName(WidgetName))
154   Возвращает false
157 Если (!WidgetBlueprintExtension->GetComponent(RelativeToComponentClass, WidgetName))
159   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MoveComponentRelativeNotFound", "Relative UI component '{0}' not found on widget '{1}'."), FText::FromString(RelativeToComponentClass->GetName()), FText::FromName(WidgetName))
162   Возвращает false
165 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("MoveComponentTransaction", "Move Component {0} in {1}"), FText::FromString(ComponentClassToMove->GetName()), FText::FromName(WidgetName)));
166 Вызывает WidgetBlueprintExtension->MoveComponent(WidgetName, ComponentClassToMove, RelativeToComponentClass, bMoveAfter)
169 Если (BlueprintEditor)
171   Если (const UUserWidget* PreviewWidget = BlueprintEditor->GetPreview())
173     Если (UUIComponentUserWidgetExtension* UserWidgetExtension = PreviewWidget->GetExtension<UUIComponentUserWidgetExtension>())
175       Вызывает UserWidgetExtension->MoveComponent(WidgetName, ComponentClassToMove, RelativeToComponentClass, bMoveAfter)
179 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
180 Возвращает true
```

<a id="sym-1110801"></a>

## FUIComponentUtils::FUIComponentClassFilter::IsClassAllowed

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 183 · function

```
bool FUIComponentUtils::FUIComponentClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Границы Ctags · строки 183–202

```
185 Если (InClass->HasAnyClassFlags(DisallowedClassFlags))
187   Возвращает false
189 Если (InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) == EFilterReturn::Failed)
191   Возвращает false
194 Перебор — for (const UClass* ExistingClass : ExcludedHierarchyClasses)
196   Если (InClass->IsChildOf(ExistingClass) || ExistingClass->IsChildOf(InClass))
198     Возвращает false
201 Возвращает true
```

<a id="sym-1110802"></a>

## FUIComponentUtils::FUIComponentClassFilter::IsUnloadedClassAllowed

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 204 · function

```
bool FUIComponentUtils::FUIComponentClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Границы Ctags · строки 204–210

```
208 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1110803"></a>

## FUIComponentUtils::AddComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 213 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FUIComponentUtils::AddComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClass,const FName WidgetName)
```

AST · строки 213–220

```
215 Объявляет — FText OutErrorMessage;
216 Если (!AddComponent(&BlueprintEditor.Get(), BlueprintEditor->GetWidgetBlueprintObj(), ComponentClass, WidgetName, OutErrorMessage))
218   Вызывает UE_LOGF(LogUMGEditor, Warning, "%ls", *OutErrorMessage.ToString())
```

<a id="sym-1110804"></a>

## FUIComponentUtils::RemoveComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 222 · function

```
void FUIComponentUtils::RemoveComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClass,const FName WidgetName)
```

AST · строки 222–229

```
224 Объявляет — FText OutErrorMessage;
225 Если (!RemoveComponent(&BlueprintEditor.Get(), BlueprintEditor->GetWidgetBlueprintObj(), ComponentClass, WidgetName, OutErrorMessage))
227   Вызывает UE_LOGF(LogUMGEditor, Warning, "%ls", *OutErrorMessage.ToString())
```

<a id="sym-1110805"></a>

## FUIComponentUtils::MoveComponent

Source/Editor/UMGEditor/Private/UIComponentUtils.cpp, строка 231 · function

```
void FUIComponentUtils::MoveComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClassToMove,const UClass * RelativeToComponentClass,const FName WidgetName,bool bMoveAfter)
```

AST · строки 231–238

```
233 Объявляет — FText OutErrorMessage;
234 Если (!MoveComponent(&BlueprintEditor.Get(), BlueprintEditor->GetWidgetBlueprintObj(), ComponentClassToMove, RelativeToComponentClass, WidgetName, bMoveAfter, OutErrorMessage))
236   Вызывает UE_LOGF(LogUMGEditor, Warning, "%ls", *OutErrorMessage.ToString())
```

<a id="sym-1110806"></a>

## UUIComponentWidgetBlueprintExtension::UUIComponentWidgetBlueprintExtension

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 22 · function

```
UUIComponentWidgetBlueprintExtension::UUIComponentWidgetBlueprintExtension(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–27

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в ComponentContainer значение CreateDefaultSubobject<UUIComponentContainer>(TEXT("ComponentContainer"))
26 Вызывает ComponentContainer->SetFlags(RF_Transactional | RF_ArchetypeObject)
```

<a id="sym-1110807"></a>

## UUIComponentWidgetBlueprintExtension::DuplicateContainer

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 29 · function

```
UUIComponentContainer * UUIComponentWidgetBlueprintExtension::DuplicateContainer(UObject * Outer) const
```

AST · строки 29–36

```
31 Вызывает ensure(ComponentContainer->HasAnyFlags(RF_ArchetypeObject))
33 Объявляет — FObjectInstancingGraph ObjectInstancingGraph;
34 Объявляет — UUIComponentContainer* NewContainer = NewObject<UUIComponentContainer>(Outer, ComponentContainer->GetClass(), NAME_None, RF_Transactional, ComponentContainer, false);
35 Возвращает NewContainer
```

<a id="sym-1110808"></a>

## UUIComponentWidgetBlueprintExtension::RemoveComponent

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 38 · function

```
void UUIComponentWidgetBlueprintExtension::RemoveComponent(const UClass * ComponentClass,FName OwnerName)
```

AST · строки 38–45

```
41 Если (ensure(ComponentContainer))
43   Вызывает ComponentContainer->RemoveAllComponentsOfType(ComponentClass, OwnerName)
```

<a id="sym-1110809"></a>

## UUIComponentWidgetBlueprintExtension::MoveComponent

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 47 · function

```
void UUIComponentWidgetBlueprintExtension::MoveComponent(FName OwnerName,const UClass * ComponentClass,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

AST · строки 47–54

```
50 Если (ensure(ComponentContainer))
52   Вызывает ComponentContainer->MoveComponent(OwnerName, ComponentClass, RelativeToComponentClass, bMoveAfter)
```

<a id="sym-1110810"></a>

## UUIComponentWidgetBlueprintExtension::GetComponentsFor

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 56 · function

```
TArray<UUIComponent * > UUIComponentWidgetBlueprintExtension::GetComponentsFor(const UWidget * Target) const
```

AST · строки 56–69

```
58 Объявляет — TArray<UUIComponent*> Components;
59 Если (ensure(Target))
61   Вызывает ComponentContainer->ForEachComponentTarget([Target, &Components](const FUIComponentTarget& ComponentTarget){ if (ComponentTarget.GetTargetName() == Target->GetFName()) { Components.Push(ComponentTarget.GetComponent()); } })
68 Возвращает Components
```

<a id="sym-1110811"></a>

## UUIComponentWidgetBlueprintExtension::GetComponentsFor::__anonee46a65c0102

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 61 · function

```
UUIComponentWidgetBlueprintExtension::GetComponentsFor::__anonee46a65c0102(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 61–66

```
61 Захват лямбды — [Target, &Components]
62 Если (ComponentTarget.GetTargetName() == Target->GetFName())
64   Вызывает Components.Push(ComponentTarget.GetComponent())
```

<a id="sym-1110812"></a>

## UUIComponentWidgetBlueprintExtension::GetComponent

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 71 · function

```
UUIComponent * UUIComponentWidgetBlueprintExtension::GetComponent(const UClass * ComponentClass,FName OwnerName) const
```

AST · строки 71–78

```
73 Если (ComponentContainer)
75   Возвращает ComponentContainer->GetComponent(ComponentClass, OwnerName)
77 Возвращает nullptr
```

<a id="sym-1110813"></a>

## UUIComponentWidgetBlueprintExtension::ValidateComponents

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 80 · function

```
EDataValidationResult UUIComponentWidgetBlueprintExtension::ValidateComponents(FDataValidationContext & Context) const
```

AST · строки 80–113

```
82 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
84 Если (!ComponentContainer)
86   Возвращает Result
89 Объявляет — const UWidgetTree* WidgetTree = nullptr;
90 Если (const UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprint())
92   Записывает в WidgetTree значение WidgetBlueprint->WidgetTree
95 Вызывает ComponentContainer->ForEachComponentTarget([&](const FUIComponentTarget& ComponentTarget) { UUIComponent* Component = ComponentTarget.GetComponent(); if (!Component) { return; } UWidget* OwnerWidget = nullptr; if (WidgetTree) { OwnerWidget = const_cast<FUIComponentTarget&>(ComponentTarget).Resolve(WidgetTree); } Result = CombineDataValidationResults(Result, Component->IsDataValidForOwner(OwnerWidget, Context)); })
112 Возвращает Result
```

<a id="sym-1110814"></a>

## UUIComponentWidgetBlueprintExtension::ValidateComponents::__anonee46a65c0202

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 96 · function

```
UUIComponentWidgetBlueprintExtension::ValidateComponents::__anonee46a65c0202(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 96–110

```
95 Захват лямбды — [&]
97 Объявляет — UUIComponent* Component = ComponentTarget.GetComponent();
98 Если (!Component)
100   Завершает вызов без значения
103 Объявляет — UWidget* OwnerWidget = nullptr;
104 Если (WidgetTree)
106   Записывает в OwnerWidget значение const_cast<FUIComponentTarget&>(ComponentTarget).Resolve(WidgetTree)
109 Записывает в Result значение CombineDataValidationResults(Result, Component->IsDataValidForOwner(OwnerWidget, Context))
```

<a id="sym-1110815"></a>

## UUIComponentWidgetBlueprintExtension::RenameWidget

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 115 · function

```
void UUIComponentWidgetBlueprintExtension::RenameWidget(const FName & OldVarName,const FName & NewVarName)
```

AST · строки 115–121

```
117 Если (ensure(ComponentContainer))
119   Вызывает ComponentContainer->RenameWidget(OldVarName, NewVarName)
```

<a id="sym-1110816"></a>

## UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 123 · function

```
void UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences(const FName & OldWidgetName,const FName & NewWidgetName)
```

AST · строки 123–144

```
129 Если (ensure(ComponentContainer))
131   Если (UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprint())
133     Вызывает ComponentContainer->ForEachComponentTarget([&](const FUIComponentTarget& ComponentTarget) { if (ComponentTarget.GetTargetName() == NewWidgetName && ComponentTarget.GetComponent()) { const FName OldCompVarName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), OldWidgetName); const FName NewCompVarName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), NewWidgetName); FBlueprintEditorUtils::ReplaceVariableReferences(WidgetBlueprint, OldCompVarName, NewCompVarName); } })
```

<a id="sym-1110817"></a>

## UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences::__anonee46a65c0302

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 134 · function

```
UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences::__anonee46a65c0302(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — [&]
135 Если (ComponentTarget.GetTargetName() == NewWidgetName && ComponentTarget.GetComponent())
137   Объявляет — const FName OldCompVarName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), OldWidgetName);
138   Объявляет — const FName NewCompVarName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), NewWidgetName);
139   Вызывает FBlueprintEditorUtils::ReplaceVariableReferences(WidgetBlueprint, OldCompVarName, NewCompVarName)
```

<a id="sym-1110818"></a>

## UUIComponentWidgetBlueprintExtension::VerifyContainer

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 146 · function

```
bool UUIComponentWidgetBlueprintExtension::VerifyContainer(UUserWidget * UserWidget) const
```

AST · строки 146–173

```
148 Объявляет — UUIComponentUserWidgetExtension* UserWidgetExtension = UserWidget->GetExtension<UUIComponentUserWidgetExtension>();
149 Если (UserWidgetExtension)
151   Вызывает UserWidgetExtension->CleanupComponents()
153   Объявляет — TArray<FUIComponentTarget> Components;
154   Вызывает ComponentContainer->ForEachComponentTarget([&Components](const FUIComponentTarget& ComponentTarget){ Components.Push(ComponentTarget); })
158   Цикл с условием — while(Components.Num() > 0)
160     Объявляет — FUIComponentTarget& Target = Components[Components.Num()-1];
161     Если (!UserWidgetExtension->GetComponent(Target.GetComponent()->GetClass(), Target.GetTargetName()))
163       Возвращает false
165     Иначе
167       Вызывает Components.RemoveAt(Components.Num()-1)
170   Возвращает true
172 Возвращает false
```

<a id="sym-1110819"></a>

## UUIComponentWidgetBlueprintExtension::VerifyContainer::__anonee46a65c0402

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 154 · function

```
UUIComponentWidgetBlueprintExtension::VerifyContainer::__anonee46a65c0402(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 154–156

```
154 Захват лямбды — [&Components]
155 Вызывает Components.Push(ComponentTarget)
```

<a id="sym-1110820"></a>

## UUIComponentWidgetBlueprintExtension::GetOrCreateExtension

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 175 · function

```
UUIComponentUserWidgetExtension * UUIComponentWidgetBlueprintExtension::GetOrCreateExtension(UUserWidget * PreviewWidget)
```

AST · строки 175–190

```
177 Объявляет — UUIComponentUserWidgetExtension* UserWidgetExtension = PreviewWidget->GetExtension<UUIComponentUserWidgetExtension>();
179 Если (!UserWidgetExtension)
181   Записывает в UserWidgetExtension значение PreviewWidget->AddExtension<UUIComponentUserWidgetExtension>()
182   Вызывает UserWidgetExtension->InitializeContainer(DuplicateContainer(UserWidgetExtension))
184 Иначе
186   Вызывает VerifyContainer(PreviewWidget)
189 Возвращает UserWidgetExtension
```

<a id="sym-1110821"></a>

## UUIComponentWidgetBlueprintExtension::AddComponent

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 192 · function

```
UUIComponent * UUIComponentWidgetBlueprintExtension::AddComponent(const UClass * ComponentClass,FName OwnerName,FText & OutErrorMessage)
```

AST · строки 192–240

```
195 Вызывает check(ComponentContainer)
198 Объявляет — bool bHierarchyConflict = false;
199 Вызывает ComponentContainer->ForEachComponentTarget([&](const FUIComponentTarget& Target) { if (Target.GetTargetName() == OwnerName && Target.GetComponent()) { const UClass* ExistingClass = Target.GetComponent()->GetClass(); if (ExistingClass->IsChildOf(ComponentClass) || ComponentClass->IsChildOf(ExistingClass)) { if (ExistingClass == ComponentClass) { OutErrorMessage = FText::Format( LOCTEXT("ComponentAlreadyPresent", "Cannot add UI component '{0}' to widget '{1}': an instance of this component is already present."), FText::FromString(ComponentClass->GetName()), FText::FromName(OwnerName)); } else { OutErrorMessage = FText::Format( LOCTEXT("ComponentWithSameClassHierarchyAlreadyExist", "Cannot add UI component '{0}' to widget '{1}': a component in the same class hierarchy ('{2}') is already present. Adding both a base and derived UIComponent to the same widget is not supported."), FText::FromString(ComponentClass->GetName()), FText::FromName(OwnerName), FText::FromString(ExistingClass->GetName())); } bHierarchyConflict = true; } } })
225 Если (bHierarchyConflict)
227   Возвращает nullptr
230 Если (UUIComponent* NewComponent = NewObject<UUIComponent>(ComponentContainer, ComponentClass, NAME_None, RF_ArchetypeObject))
232   Вызывает Modify()
233   Вызывает ComponentContainer->AddComponent(OwnerName, NewComponent)
234   Возвращает NewComponent
236 Записывает в OutErrorMessage значение FText::Format( LOCTEXT("NewComponentFailed", "Cannot add UI component '{0}' to widget '{1}': failed to create the UI component."), FText::FromString(ComponentClass->GetName()), FText::FromName(OwnerName))
239 Возвращает nullptr
```

<a id="sym-1110822"></a>

## UUIComponentWidgetBlueprintExtension::AddComponent::__anonee46a65c0502

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 200 · function

```
UUIComponentWidgetBlueprintExtension::AddComponent::__anonee46a65c0502(const FUIComponentTarget& Target)
```

Лямбда AST · строки 200–223

```
199 Захват лямбды — [&]
201 Если (Target.GetTargetName() == OwnerName && Target.GetComponent())
203   Объявляет — const UClass* ExistingClass = Target.GetComponent()->GetClass();
204   Если (ExistingClass->IsChildOf(ComponentClass) || ComponentClass->IsChildOf(ExistingClass))
207     Если (ExistingClass == ComponentClass)
209       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("ComponentAlreadyPresent", "Cannot add UI component '{0}' to widget '{1}': an instance of this component is already present."), FText::FromString(ComponentClass->GetName()), FText::FromName(OwnerName))
213     Иначе
215       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("ComponentWithSameClassHierarchyAlreadyExist", "Cannot add UI component '{0}' to widget '{1}': a component in the same class hierarchy ('{2}') is already present. Adding both a base and derived UIComponent to the same widget is not supported."), FText::FromString(ComponentClass->GetName()), FText::FromName(OwnerName), FText::FromString(ExistingClass->GetName()))
220     Записывает в bHierarchyConflict значение true
```

<a id="sym-1110823"></a>

## UUIComponentWidgetBlueprintExtension::AddOrReplaceComponent

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 242 · function

```
UUIComponent * UUIComponentWidgetBlueprintExtension::AddOrReplaceComponent(UUIComponent * Component,FName OwnerName)
```

AST · строки 242–252

```
245 Вызывает check(ComponentContainer)
246 Вызывает Modify()
248 Вызывает ComponentContainer->RemoveAllComponentsOfType(Component->GetClass(), OwnerName)
249 Вызывает ComponentContainer->AddComponent(OwnerName, Component)
250 Вызывает Component->Rename(nullptr, ComponentContainer, RF_ArchetypeObject)
251 Возвращает Component
```

<a id="sym-1110824"></a>

## UUIComponentWidgetBlueprintExtension::HandleBeginCompilation

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 254 · function

```
void UUIComponentWidgetBlueprintExtension::HandleBeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

AST · строки 254–259

```
256 Вызывает Super::HandleBeginCompilation(InCreationContext)
258 Записывает в CompilerContext значение &InCreationContext
```

<a id="sym-1110825"></a>

## UUIComponentWidgetBlueprintExtension::HandleCleanAndSanitizeClass

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 261 · function

```
void UUIComponentWidgetBlueprintExtension::HandleCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

AST · строки 261–270

```
264 Объявляет — const UWidgetTree* WidgetTree = GetWidgetBlueprint()->WidgetTree;
266 Если (ComponentContainer && WidgetTree)
268   Вызывает ComponentContainer->CleanupUIComponents(WidgetTree)
```

<a id="sym-1110826"></a>

## UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 272 · function

```
void UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 272–290

```
274 Вызывает ComponentContainer->ForEachComponentTarget([this, &Context](const FUIComponentTarget& ComponentTarget) { if (ensure(ComponentTarget.GetComponent())) { FBPVariableDescription ComponentVariableDesc; ComponentVariableDesc.VarName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), ComponentTarget.GetTargetName()); ComponentVariableDesc.VarGuid = FGuid::NewGuid(); ComponentVariableDesc.VarType = FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, ComponentTarget.GetComponent()->GetClass(), EPinContainerType::None, true, FEdGraphTerminalType()); ComponentVariableDesc.FriendlyName = ComponentTarget.GetComponent()->GetName(); ComponentVariableDesc.PropertyFlags = (CPF_PersistentInstance | CPF_InstancedReference | CPF_BlueprintVisible | CPF_BlueprintReadOnly | CPF_Transient | CPF_RepSkip); ComponentVariableDesc.SetMetaData(UUIComponentWidgetBlueprintExtension::MD_ComponentVariable, TEXT("true")); ComponentVariableDesc.SetMetaData(FBlueprintMetadata::MD_FieldNotify, TEXT("true")); ComponentVariableDesc.Category = FText::FromString(TEXT("Component")); Context.AddGeneratedVariable(MoveTemp(ComponentVariableDesc)); } })
```

<a id="sym-1110827"></a>

## UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables::__anonee46a65c0602

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 275 · function

```
UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables::__anonee46a65c0602(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 275–289

```
274 Захват лямбды — [this, &Context]
276 Если (ensure(ComponentTarget.GetComponent()))
278   Объявляет — FBPVariableDescription ComponentVariableDesc;
279   Записывает в ComponentVariableDesc.VarName значение UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), ComponentTarget.GetTargetName())
280   Записывает в ComponentVariableDesc.VarGuid значение FGuid::NewGuid()
281   Записывает в ComponentVariableDesc.VarType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, ComponentTarget.GetComponent()->GetClass(), EPinContainerType::None, true, FEdGraphTerminalType())
282   Записывает в ComponentVariableDesc.FriendlyName значение ComponentTarget.GetComponent()->GetName()
283   Записывает в ComponentVariableDesc.PropertyFlags значение (CPF_PersistentInstance | CPF_InstancedReference | CPF_BlueprintVisible | CPF_BlueprintReadOnly | CPF_Transient | CPF_RepSkip)
284   Вызывает ComponentVariableDesc.SetMetaData(UUIComponentWidgetBlueprintExtension::MD_ComponentVariable, TEXT("true"))
285   Вызывает ComponentVariableDesc.SetMetaData(FBlueprintMetadata::MD_FieldNotify, TEXT("true"))
286   Записывает в ComponentVariableDesc.Category значение FText::FromString(TEXT("Component"))
287   Вызывает Context.AddGeneratedVariable(MoveTemp(ComponentVariableDesc))
```

<a id="sym-1110828"></a>

## UUIComponentWidgetBlueprintExtension::HandleFinishCompilingClass

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 292 · function

```
void UUIComponentWidgetBlueprintExtension::HandleFinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 292–306

```
294 Вызывает Super::HandleFinishCompilingClass(Class)
297 Если (ensure(CompilerContext) && !ComponentContainer->IsEmpty())
299   Если (UWidgetBlueprintGeneratedClass* NewWidgetGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(CompilerContext->NewClass))
301     Объявляет — UUIComponentWidgetBlueprintGeneratedClassExtension* NewExtension = NewObject<UUIComponentWidgetBlueprintGeneratedClassExtension>(NewWidgetGeneratedClass);
302     Вызывает CompilerContext->AddExtension(NewWidgetGeneratedClass, NewExtension)
303     Вызывает NewExtension->InitializeContainer(DuplicateContainer(NewExtension))
```

<a id="sym-1110829"></a>

## UUIComponentWidgetBlueprintExtension::HandleValidateGeneratedClass

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 308 · function

```
bool UUIComponentWidgetBlueprintExtension::HandleValidateGeneratedClass(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 308–331

```
310 Объявляет — const UWidgetBlueprintGeneratedClass* GeneratedClass = Class;
311 Если ( !ensure(GeneratedClass) )
313   Возвращает false
315 Объявляет — const UWidgetBlueprint* Blueprint = GetWidgetBlueprint();
316 Если ( !ensure(Blueprint) )
318   Возвращает false
322 Если (UWidgetBlueprintGeneratedClass* NewWidgetGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(CompilerContext->NewClass))
324   Если (const UUIComponentWidgetBlueprintGeneratedClassExtension* Extension = NewWidgetGeneratedClass->GetExtension<UUIComponentWidgetBlueprintGeneratedClassExtension>())
326     Возвращает Extension->VerifyAllWidgetsExists(NewWidgetGeneratedClass->GetWidgetTreeArchetype())
330 Возвращает true
```

<a id="sym-1110830"></a>

## UUIComponentWidgetBlueprintExtension::HandleEndCompilation

Source/Editor/UMGEditor/Private/UIComponentWidgetBlueprintExtension.cpp, строка 333 · function

```
void UUIComponentWidgetBlueprintExtension::HandleEndCompilation()
```

Выполняет присваивание CompilerContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в CompilerContext значение nullptr
```

<a id="sym-1110831"></a>

## FUMGEditorCommands::RegisterCommands

Source/Editor/UMGEditor/Private/UMGEditorActions.cpp, строка 7 · function

```
void FUMGEditorCommands::RegisterCommands()
```

AST · строки 7–30

```
9 Вызывает UI_COMMAND(CreateNativeBaseClass, "Create Native Base Class", "Create a native base class for this widget, using the current parent as the parent of the native class.", EUserInterfaceActionType::Button, FInputChord() )
10 Вызывает UI_COMMAND(ExportAsPNG, "Export as Image", "Export the current widget blueprint as .png format.", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(SetImageAsThumbnail, "Capture and Set as Thumbnail", "Captures the current state of the widget blueprint and sets it as the thumbnail for this asset.", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(ClearCustomThumbnail, "Clear Thumbnail", "Removes the image used as thumbnail and enables automatic thumbnail generation.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(DismissOnCompile_ErrorsAndWarnings, "No Errors or Warnings", "Automatically dismiss compile tab when no errors or warnings occur", EUserInterfaceActionType::RadioButton, FInputChord())
15 Вызывает UI_COMMAND(DismissOnCompile_Errors, "No Errors", "Automatically dismiss compile tab when no errors occur", EUserInterfaceActionType::RadioButton, FInputChord())
16 Вызывает UI_COMMAND(DismissOnCompile_Warnings, "No Warnings", "Automatically dismiss compile tab when no warnings occur (even if there are errors)", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND(DismissOnCompile_Never, "Never", "Never automatically dismiss the compile tab", EUserInterfaceActionType::RadioButton, FInputChord())
19 Вызывает UI_COMMAND(CreateOnCompile_ErrorsAndWarnings, "On Errors or Warnings", "Automatically create compile tab when errors or warnings occur", EUserInterfaceActionType::RadioButton, FInputChord())
20 Вызывает UI_COMMAND(CreateOnCompile_Errors, "On Errors", "Automatically create compile tab when errors occur", EUserInterfaceActionType::RadioButton, FInputChord())
21 Вызывает UI_COMMAND(CreateOnCompile_Warnings, "On Warnings", "Automatically create compile tab when warnings occur (but not errors)", EUserInterfaceActionType::RadioButton, FInputChord())
22 Вызывает UI_COMMAND(CreateOnCompile_Never, "Never", "Never automatically create the compile tab", EUserInterfaceActionType::RadioButton, FInputChord())
24 Ветка препроцессора — #if PLATFORM_MAC
26   Вызывает UI_COMMAND(OpenAnimDrawer, "Open Animation Browser Drawer", "Opens the animation drawer from the status bar", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command | EModifierKey::Shift, EKeys::SpaceBar))
27   Ветка препроцессора — #else
28     Вызывает UI_COMMAND(OpenAnimDrawer, "Open Animation Browser Drawer", "Opens the animation drawer from the status bar", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::SpaceBar))
```

<a id="sym-1110832"></a>

## FUMGEditorCommands::FUMGEditorCommands

Source/Editor/UMGEditor/Private/UMGEditorActions.h, строка 20 · function

```
FUMGEditorCommands::FUMGEditorCommands()
```

AST · строки 20–28

```
20 Инициализирует — : TCommands<FUMGEditorCommands> ( "UMGEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "UMGEditor", "UMG Editor"), // Localized context name for displaying "EditorViewport", // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
27 Пустое тело функции.
```

<a id="sym-1110833"></a>

## FUMGEditorCommands::RegisterCommands

Source/Editor/UMGEditor/Private/UMGEditorActions.h, строка 52 · prototype

```
void FUMGEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110831)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1110834"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY(LogUMGEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1110835"></a>

## FUMGEditorModule::FUMGEditorModule

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 72 · function

```
FUMGEditorModule::FUMGEditorModule()
```

AST · строки 72–78

```
73 Инициализирует — : Settings(nullptr) , bThumbnailRenderersRegistered(false) , bOnPostEngineInitHandled(false) , bCachedArePostBuffersEnabled(false)
77 Пустое тело функции.
```

<a id="sym-1110836"></a>

## FUMGEditorModule::StartupModule

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 81 · function

```
void FUMGEditorModule::StartupModule()
```

AST · строки 81–157

```
83 Вызывает FModuleManager::LoadModuleChecked<IEditorStyleModule>("EditorStyle")
84 Вызывает FModuleManager::LoadModuleChecked<IUMGModule>("UMG")
87 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FUMGEditorModule::OnPostEngineInit)
88 Вызывает FEditorDelegates::StartPIE.AddRaw(this, &FUMGEditorModule::OnStartPIE)
89 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FUMGEditorModule::OnEndPIE)
91 Если (GIsEditor)
93   Вызывает FDesignerCommands::Register()
94   Вызывает FBindWidgetCommands::Register()
97 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
98 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
99 Записывает в DesignerExtensibilityManager значение MakeShared<FDesignerExtensibilityManager>()
101 Вызывает DesignerExtensibilityManager->AddDesignerExtensionFactory(SWidgetDesignerNavigation::MakeDesignerExtension())
102 Вызывает DesignerExtensibilityManager->AddDesignerExtensionFactory(MakeShared<FUIComponentContainerDesignerExtensionFactory>())
104 Записывает в PropertyBindingExtensibilityManager значение MakeShared<FPropertyBindingExtensibilityManager>()
105 Записывает в ClipboardExtensibilityManager значение MakeShared<FClipboardExtensibilityManager>()
107 Записывает в ComponentClipboardExtension значение MakeShared<FUIComponentClipboardExtension>()
108 Вызывает GetClipboardExtensibilityManager()->AddExtension(ComponentClipboardExtension.ToSharedRef())
110 Записывает в WidgetDragDropExtensibilityManager значение MakeShared<FWidgetDragDropExtensibilityManager>()
111 Записывает в WidgetContextMenuExtensibilityManager значение MakeShared<FWidgetContextMenuExtensibilityManager >()
113 Записывает в UIComponentCustomizationExtender значение FUIComponentCustomizationExtender::MakeInstance()
114 Вызывает AddWidgetCustomizationExtender(UIComponentCustomizationExtender.ToSharedRef())
117 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
118 Вызывает KismetCompilerModule.GetCompilers().Add(&WidgetBlueprintCompiler)
119 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UUserWidget::StaticClass(), UWidgetBlueprint::StaticClass())
122 Если (FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>("Kismet"))
127 Иначе
129   Записывает в ModuleChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FUMGEditorModule::HandleModuleChanged)
132 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UWidgetBlueprint::StaticClass(), &UWidgetBlueprint::GetCompilerForWidgetBP )
135 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
136 Записывает в SequenceEditorHandle значение SequencerModule.RegisterSequenceEditor(UWidgetAnimation::StaticClass(), MakeUnique<FMovieSceneSequenceEditor_WidgetAnimation>())
137 Записывает в MarginTrackEditorCreateTrackEditorHandle значение SequencerModule.RegisterPropertyTrackEditor<FMarginTrackEditor>()
138 Записывает в TransformTrackEditorCreateTrackEditorHandle значение SequencerModule.RegisterPropertyTrackEditor<F2DTransformTrackEditor>()
139 Записывает в WidgetMaterialTrackEditorCreateTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FWidgetMaterialTrackEditor::CreateTrackEditor))
141 Вызывает RegisterSettings()
144 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
145 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("DynamicEntryBoxBase"), FOnGetDetailCustomizationInstance::CreateStatic(&FDynamicEntryBoxBaseDetails::MakeInstance))
146 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("DynamicEntryBox"), FOnGetDetailCustomizationInstance::CreateStatic(&FDynamicEntryBoxDetails::MakeInstance))
147 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("ListViewBase"), FOnGetDetailCustomizationInstance::CreateStatic(&FListViewBaseDetails::MakeInstance))
148 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("WidgetBlueprint"), FOnGetDetailCustomizationInstance::CreateStatic(&FWidgetThumbnailCustomization::MakeInstance))
150 Записывает в GraphPanelPinFactory значение MakeShared<FUMGGraphPanelPinFactory>()
151 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
153 Вызывает CVarThumbnailRenderEnable->AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&FUMGEditorModule::ThumbnailRenderingEnabled))
155 Записывает в FixupDynamicBindingPayloadParameterNameHandle значение UMovieScene::FixupDynamicBindingPayloadParameterNameEvent.AddStatic(FixupPayloadParameterNameForDynamicBinding)
156 Записывает в FixupWidgetDynamicBindingsHandle значение UWidgetAnimation::FixupWidgetDynamicBindingsEvent.AddStatic(FixupWidgetDynamicBindings)
```

<a id="sym-1110837"></a>

## FUMGEditorModule::ShutdownModule

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 160 · function

```
void FUMGEditorModule::ShutdownModule()
```

AST · строки 160–243

```
162 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
163 Вызывает FEditorDelegates::StartPIE.RemoveAll(this)
164 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
166 Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
168 Если (UObjectInitialized() && bThumbnailRenderersRegistered && IConsoleManager::Get().FindConsoleVariable(TEXT("UMGEditor.ThumbnailRenderer.Enable"))->GetBool())
170   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UWidgetBlueprint::StaticClass())
173 Вызывает MenuExtensibilityManager.Reset()
174 Вызывает ToolBarExtensibilityManager.Reset()
175 Вызывает FBlueprintEditorUtils::OnRenameVariableReferencesEvent.RemoveAll(this)
177 Если (IKismetCompilerInterface* KismetCompilerModule = FModuleManager::GetModulePtr<IKismetCompilerInterface>("KismetCompiler"))
179   Вызывает KismetCompilerModule->GetCompilers().Remove(&WidgetBlueprintCompiler)
183 Если (BlueprintVariableCustomizationHandle.IsValid() || BlueprintFunctionCustomizationHandle.IsValid())
185   Если (FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>("Kismet"))
193 Если ( FModuleManager::Get().IsModuleLoaded("AssetTools") )
195   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
196   Цикл — for ( int32 Index = 0; Index < CreatedAssetTypeActions.Num(); ++Index )
198     Вызывает AssetTools.UnregisterAssetTypeActions(CreatedAssetTypeActions[Index].ToSharedRef())
201 Вызывает CreatedAssetTypeActions.Empty()
204 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>( "Sequencer" );
205 Если ( SequencerModule != nullptr )
207   Вызывает SequencerModule->UnregisterSequenceEditor(SequenceEditorHandle)
209   Вызывает SequencerModule->UnRegisterTrackEditor( MarginTrackEditorCreateTrackEditorHandle )
210   Вызывает SequencerModule->UnRegisterTrackEditor( TransformTrackEditorCreateTrackEditorHandle )
211   Вызывает SequencerModule->UnRegisterTrackEditor( WidgetMaterialTrackEditorCreateTrackEditorHandle )
214 Вызывает UnregisterSettings()
216 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
217 Если (PropertyModule != nullptr)
219   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("DynamicEntryBoxBase"))
220   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("DynamicEntryBox"))
221   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("ListViewBase"))
222   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("WidgetBlueprint"))
225 Если (UObjectInitialized() && !IsEngineExitRequested())
227   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
230 Вызывает RemoveWidgetCustomizationExtender(UIComponentCustomizationExtender.ToSharedRef())
241 Вызывает UMovieScene::FixupDynamicBindingPayloadParameterNameEvent.Remove(FixupDynamicBindingPayloadParameterNameHandle)
242 Вызывает UWidgetAnimation::FixupWidgetDynamicBindingsEvent.Remove(FixupWidgetDynamicBindingsHandle)
```

<a id="sym-1110838"></a>

## FUMGEditorModule::GetMenuExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 246 · function

```
TSharedPtr<FExtensibilityManager> FUMGEditorModule::GetMenuExtensibilityManager()
```

AST · строки 246–246

```
246 Возвращает MenuExtensibilityManager
```

<a id="sym-1110839"></a>

## FUMGEditorModule::GetToolBarExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 247 · function

```
TSharedPtr<FExtensibilityManager> FUMGEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 247–247

```
247 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1110840"></a>

## FUMGEditorModule::GetDesignerExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 248 · function

```
TSharedPtr<FDesignerExtensibilityManager> FUMGEditorModule::GetDesignerExtensibilityManager()
```

AST · строки 248–248

```
248 Возвращает DesignerExtensibilityManager
```

<a id="sym-1110841"></a>

## FUMGEditorModule::GetPropertyBindingExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 249 · function

```
TSharedPtr<FPropertyBindingExtensibilityManager> FUMGEditorModule::GetPropertyBindingExtensibilityManager()
```

AST · строки 249–249

```
249 Возвращает PropertyBindingExtensibilityManager
```

<a id="sym-1110842"></a>

## FUMGEditorModule::GetClipboardExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 250 · function

```
TSharedPtr<FClipboardExtensibilityManager> FUMGEditorModule::GetClipboardExtensibilityManager()
```

AST · строки 250–250

```
250 Возвращает ClipboardExtensibilityManager
```

<a id="sym-1110843"></a>

## FUMGEditorModule::GetWidgetDragDropExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 251 · function

```
TSharedPtr<FWidgetDragDropExtensibilityManager> FUMGEditorModule::GetWidgetDragDropExtensibilityManager()
```

AST · строки 251–251

```
251 Возвращает WidgetDragDropExtensibilityManager
```

<a id="sym-1110844"></a>

## FUMGEditorModule::GetWidgetContextMenuExtensibilityManager

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 252 · function

```
TSharedPtr<FWidgetContextMenuExtensibilityManager> FUMGEditorModule::GetWidgetContextMenuExtensibilityManager()
```

AST · строки 252–252

```
252 Возвращает WidgetContextMenuExtensibilityManager
```

<a id="sym-1110845"></a>

## FUMGEditorModule::RegisterSettings

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 255 · function

```
void FUMGEditorModule::RegisterSettings()
```

AST · строки 255–268

```
257 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
259 Если (SettingsModule != nullptr)
261   Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("UMGSequencerSettings"))
263   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "UMGSequencerSettings", LOCTEXT("UMGSequencerSettingsSettingsName", "UMG Sequence Editor"), LOCTEXT("UMGSequencerSettingsSettingsDescription", "Configure the look and feel of the UMG Sequence Editor."), Settings)
```

<a id="sym-1110846"></a>

## FUMGEditorModule::UnregisterSettings

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 271 · function

```
void FUMGEditorModule::UnregisterSettings()
```

AST · строки 271–279

```
273 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
275 Если (SettingsModule != nullptr)
277   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "UMGSequencerSettings")
```

<a id="sym-1110847"></a>

## FUMGEditorModule::AddReferencedObjects

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 282 · function

```
void FUMGEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 282–288

```
284 Если (Settings)
286   Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-1110848"></a>

## FUMGEditorModule::GetReferencerName

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 290 · function

```
FString FUMGEditorModule::GetReferencerName() const
```

AST · строки 290–293

```
292 Возвращает "UMGEditorModule"
```

<a id="sym-1110849"></a>

## FUMGEditorModule::GetRegisteredCompiler

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 295 · function

```
FWidgetBlueprintCompiler * FUMGEditorModule::GetRegisteredCompiler()
```

Применяет унарный оператор & к WidgetBlueprintCompiler и возвращает результат.

AST · строки 295–298

```
297 Возвращает &WidgetBlueprintCompiler
```

<a id="sym-1110850"></a>

## FUMGEditorModule::OnRegisterTabsForEditor

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 301 · function

```
FOnRegisterTabs & FUMGEditorModule::OnRegisterTabsForEditor()
```

Границы Ctags · строки 301–304

```
303 Возвращает RegisterTabsForEditor
```

<a id="sym-1110851"></a>

## FUMGEditorModule::AddWidgetEditorToolbarExtender

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 306 · function

```
void FUMGEditorModule::AddWidgetEditorToolbarExtender(FWidgetEditorToolbarExtender && InToolbarExtender)
```

AST · строки 306–309

```
308 Вызывает WidgetEditorToolbarExtenders.Add(MoveTemp(InToolbarExtender))
```

<a id="sym-1110852"></a>

## FUMGEditorModule::GetAllWidgetEditorToolbarExtenders

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 311 · function

```
TArrayView<FWidgetEditorToolbarExtender> FUMGEditorModule::GetAllWidgetEditorToolbarExtenders()
```

AST · строки 311–314

```
313 Возвращает WidgetEditorToolbarExtenders
```

<a id="sym-1110853"></a>

## FUMGEditorModule::AddWidgetCustomizationExtender

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 316 · function

```
void FUMGEditorModule::AddWidgetCustomizationExtender(const TSharedRef<IBlueprintWidgetCustomizationExtender> & WidgetCustomizationExtender)
```

Передаёт управление WidgetCustomizationExtenders.AddUnique с аргументами WidgetCustomizationExtender. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает WidgetCustomizationExtenders.AddUnique(WidgetCustomizationExtender)
```

<a id="sym-1110854"></a>

## FUMGEditorModule::RemoveWidgetCustomizationExtender

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 321 · function

```
void FUMGEditorModule::RemoveWidgetCustomizationExtender(const TSharedRef<IBlueprintWidgetCustomizationExtender> & WidgetCustomizationExtender)
```

Передаёт управление WidgetCustomizationExtenders.RemoveSingleSwap с аргументами WidgetCustomizationExtender, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает WidgetCustomizationExtenders.RemoveSingleSwap(WidgetCustomizationExtender, EAllowShrinking::No)
```

<a id="sym-1110855"></a>

## FUMGEditorModule::GetAllWidgetCustomizationExtenders

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 326 · function

```
TArrayView<TSharedRef<IBlueprintWidgetCustomizationExtender>> FUMGEditorModule::GetAllWidgetCustomizationExtenders()
```

AST · строки 326–329

```
328 Возвращает WidgetCustomizationExtenders
```

<a id="sym-1110856"></a>

## FUMGEditorModule::OnRegisterLayoutExtensions

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 331 · function

```
FOnRegisterLayoutExtensions & FUMGEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 331–334

```
333 Возвращает RegisterLayoutExtensions
```

<a id="sym-1110857"></a>

## FUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 336 · function

```
void FUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout(FTopLevelAssetPath Type,FOnGetInstancePropertyTypeCustomizationInstance Delegate)
```

AST · строки 336–345

```
338 Объявляет — bool bIncluded = CustomPropertyTypeLayout.ContainsByPredicate([Type](const FCustomPropertyTypeLayout& Element) { return Element.Type == Type; });
339 Если (ensure(!bIncluded))
341   Объявляет — FCustomPropertyTypeLayout& Layout = CustomPropertyTypeLayout.AddDefaulted_GetRef();
342   Записывает в Layout.Type значение Type
343   Записывает в Layout.Delegate значение MoveTemp(Delegate)
```

<a id="sym-1110858"></a>

## FUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout::__anonedf9ad6b0102

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 338 · function

```
FUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout::__anonedf9ad6b0102(const FCustomPropertyTypeLayout& Element)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [Type]
338 Возвращает Element.Type == Type
```

<a id="sym-1110859"></a>

## FUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 347 · function

```
void FUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout(FTopLevelAssetPath Type)
```

AST · строки 347–354

```
349 Объявляет — int32 IndexOf = CustomPropertyTypeLayout.IndexOfByPredicate([Type](const FCustomPropertyTypeLayout& Element){ return Element.Type == Type; });
350 Если (CustomPropertyTypeLayout.IsValidIndex(IndexOf))
352   Вызывает CustomPropertyTypeLayout.RemoveAtSwap(IndexOf)
```

<a id="sym-1110860"></a>

## FUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout::__anonedf9ad6b0202

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 349 · function

```
FUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout::__anonedf9ad6b0202(const FCustomPropertyTypeLayout& Element)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [Type]
349 Возвращает Element.Type == Type
```

<a id="sym-1110861"></a>

## FUMGEditorModule::GetAllInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 356 · function

```
TArrayView<const FCustomPropertyTypeLayout> FUMGEditorModule::GetAllInstancedCustomPropertyTypeLayout() const
```

AST · строки 356–359

```
358 Возвращает CustomPropertyTypeLayout
```

<a id="sym-1110862"></a>

## FUMGEditorModule::OnWidgetBlueprintCreated

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 361 · function

```
FOnWidgetBlueprintCreated & FUMGEditorModule::OnWidgetBlueprintCreated()
```

Границы Ctags · строки 361–364

```
363 Возвращает BlueprintCreatedEvent
```

<a id="sym-1110863"></a>

## FUMGEditorModule::RegisterAssetTypeAction

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 367 · function

```
void FUMGEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 367–371

```
369 Вызывает AssetTools.RegisterAssetTypeActions(Action)
370 Вызывает CreatedAssetTypeActions.Add(Action)
```

<a id="sym-1110864"></a>

## FUMGEditorModule::HandleModuleChanged

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 373 · function

```
void FUMGEditorModule::HandleModuleChanged(FName ModuleName,EModuleChangeReason ChangeReason)
```

AST · строки 373–389

```
375 Объявляет — const FName KismetModule = "Kismet";
376 Если (ModuleName == KismetModule && ChangeReason == EModuleChangeReason::ModuleLoaded)
378   Если (!BlueprintVariableCustomizationHandle.IsValid())
380     Если (FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>(KismetModule))
386   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
387   Вызывает ModuleChangedHandle.Reset()
```

<a id="sym-1110865"></a>

## FUMGEditorModule::OnPostEngineInit

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 391 · function

```
void FUMGEditorModule::OnPostEngineInit()
```

AST · строки 391–402

```
393 Если (GIsEditor)
395   Если (IConsoleManager::Get().FindConsoleVariable(TEXT("UMG.ThumbnailRenderer.Enable"))->GetBool())
397     Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UWidgetBlueprint::StaticClass(), UWidgetBlueprintThumbnailRenderer::StaticClass())
398     Записывает в bThumbnailRenderersRegistered значение true
401 Записывает в bOnPostEngineInitHandled значение true
```

<a id="sym-1110866"></a>

## FUMGEditorModule::OnStartPIE

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 404 · function

```
void FUMGEditorModule::OnStartPIE(const bool bIsSimulating)
```

AST · строки 404–430

```
406 Если (UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine))
408   Если (TOptional<FRequestPlaySessionParams> PlayRequest = EditorEngine->GetPlaySessionRequest())
410     Если (!PlayRequest.GetValue().EditorPlaySettings)
412       Завершает вызов без значения
415     Объявляет — int32 NumClients;
416     Вызывает PlayRequest.GetValue().EditorPlaySettings->GetPlayNumberOfClients(NumClients)
418     Если (NumClients > 1)
420       Если (IConsoleVariable* PostBuffersEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.CopyBackbufferToSlatePostRenderTargets")))
422         Вызывает UE_LOGF(LogUMGEditor, Log, "Disabling Slate Post Buffers for multi-window PIE session, currently not supported.")
424         Записывает в bCachedArePostBuffersEnabled значение PostBuffersEnabled->GetBool()
425         Вызывает PostBuffersEnabled->Set(false)
```

<a id="sym-1110867"></a>

## FUMGEditorModule::OnEndPIE

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 432 · function

```
void FUMGEditorModule::OnEndPIE(const bool bIsSimulating)
```

AST · строки 432–446

```
434 Если (bCachedArePostBuffersEnabled)
436   Если (IConsoleVariable* PostBuffersEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.CopyBackbufferToSlatePostRenderTargets")))
438     Если (!PostBuffersEnabled->GetBool())
440       Вызывает UE_LOGF(LogUMGEditor, Warning, "Restoring Slate Post Buffers, previously disabled due to multi-window PIE session.")
442       Вызывает PostBuffersEnabled->Set(bCachedArePostBuffersEnabled)
```

<a id="sym-1110868"></a>

## FUMGEditorModule::ThumbnailRenderingEnabled

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 448 · function

```
void FUMGEditorModule::ThumbnailRenderingEnabled(IConsoleVariable * Variable)
```

AST · строки 448–462

```
450 Объявляет — FUMGEditorModule* UMGEditorModule = FModuleManager::GetModulePtr<FUMGEditorModule>(TEXT("UMGEditor"));
451 Если (UObjectInitialized() && UMGEditorModule && UMGEditorModule->bOnPostEngineInitHandled)
453   Если (Variable->GetBool())
455     Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UWidgetBlueprint::StaticClass(), UWidgetBlueprintThumbnailRenderer::StaticClass())
457   Иначе
459     Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UWidgetBlueprint::StaticClass())
```

<a id="sym-1110869"></a>

## FUMGEditorModule::FixupPayloadParameterNameForDynamicBinding

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 464 · function

```
void FUMGEditorModule::FixupPayloadParameterNameForDynamicBinding(UMovieScene * MovieScene,UK2Node * InNode,FName OldPinName,FName NewPinName)
```

AST · строки 464–492

```
466 Объявляет — using namespace UE::MovieScene;
468 Вызывает check(MovieScene)
470 Объявляет — auto FixupPayloadParameterName = [InNode, OldPinName, NewPinName](FMovieSceneDynamicBinding& DynamicBinding) { if (DynamicBinding.WeakEndpoint.Get() == InNode) { if (FMovieSceneDynamicBindingPayloadVariable* Variable = DynamicBinding.PayloadVariables.Find(OldPinName)) { DynamicBinding.PayloadVariables.Add(NewPinName, MoveTemp(*Variable)); DynamicBinding.PayloadVariables.Remove(OldPinName); } } };
482 Объявляет — UMovieSceneSequence* ThisSequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
483 Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(GEditor->GetEditorWorldContext().World(), ThisSequence);
485 Если (UWidgetAnimation* WidgetAnimation = MovieScene->GetTypedOuter<UWidgetAnimation>())
487   Перебор — for (FWidgetAnimationBinding& WidgetAnimationBinding : WidgetAnimation->AnimationBindings)
489     Вызывает FixupPayloadParameterName(WidgetAnimationBinding.DynamicBinding)
```

<a id="sym-1110870"></a>

## FUMGEditorModule::FixupPayloadParameterNameForDynamicBinding::__anonedf9ad6b0302

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 471 · function

```
FUMGEditorModule::FixupPayloadParameterNameForDynamicBinding::__anonedf9ad6b0302(FMovieSceneDynamicBinding& DynamicBinding)
```

Лямбда AST · строки 471–480

```
470 Захват лямбды — [InNode, OldPinName, NewPinName]
472 Если (DynamicBinding.WeakEndpoint.Get() == InNode)
474   Если (FMovieSceneDynamicBindingPayloadVariable* Variable = DynamicBinding.PayloadVariables.Find(OldPinName))
476     Вызывает DynamicBinding.PayloadVariables.Add(NewPinName, MoveTemp(*Variable))
477     Вызывает DynamicBinding.PayloadVariables.Remove(OldPinName)
```

<a id="sym-1110871"></a>

## FUMGEditorModule::FixupWidgetDynamicBindings

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 494 · function

```
void FUMGEditorModule::FixupWidgetDynamicBindings(UWidgetAnimation * WidgetAnimation)
```

AST · строки 494–513

```
496 Если (WidgetAnimation)
498   Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(WidgetAnimation);
499   Если (!SequenceEditor)
501     Завершает вызов без значения
504   Объявляет — UBlueprint* SequenceDirectorBP = SequenceEditor->GetOrCreateDirectorBlueprint(WidgetAnimation);
505   Если (!SequenceDirectorBP)
507     Завершает вызов без значения
510   Вызывает FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated(WidgetAnimation, SequenceDirectorBP)
511   Вызывает FKismetEditorUtilities::CompileBlueprint(SequenceDirectorBP)
```

<a id="sym-1110872"></a>

## IMPLEMENT_MODULE

Source/Editor/UMGEditor/Private/UMGEditorModule.cpp, строка 570 · prototype

```
IMPLEMENT_MODULE(FUMGEditorModule,UMGEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1110873"></a>

## UWidgetSlotPair::UWidgetSlotPair

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.cpp, строка 9 · function

```
UWidgetSlotPair::UWidgetSlotPair()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1110874"></a>

## UWidgetSlotPair::SetWidgetName

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.cpp, строка 13 · function

```
void UWidgetSlotPair::SetWidgetName(FName InWidgetName)
```

Выполняет присваивание WidgetName из InWidgetName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в WidgetName значение InWidgetName
```

<a id="sym-1110875"></a>

## UWidgetSlotPair::SetWidget

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.cpp, строка 18 · function

```
void UWidgetSlotPair::SetWidget(UWidget * InWidget)
```

AST · строки 18–30

```
20 Записывает в WidgetName значение InWidget->GetFName()
22 Объявляет — TMap<FName, FString> ExportedSlotProperties;
23 Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(InWidget->Slot, ExportedSlotProperties)
25 Перебор — for ( const auto& Entry : ExportedSlotProperties )
27   Вызывает SlotPropertyNames.Add(Entry.Key)
28   Вызывает SlotPropertyValues.Add(Entry.Value)
```

<a id="sym-1110876"></a>

## UWidgetSlotPair::GetWidgetName

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.cpp, строка 32 · function

```
FName UWidgetSlotPair::GetWidgetName() const
```

AST · строки 32–35

```
34 Возвращает WidgetName
```

<a id="sym-1110877"></a>

## UWidgetSlotPair::GetSlotProperties

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.cpp, строка 37 · function

```
void UWidgetSlotPair::GetSlotProperties(TMap<FName,FString> & OutSlotProperties) const
```

AST · строки 37–45

```
39 Вызывает checkSlow(SlotPropertyNames.Num() == SlotPropertyValues.Num())
41 Цикл — for ( int32 PropertyIndex = 0; PropertyIndex < SlotPropertyNames.Num(); PropertyIndex++ )
43   Вызывает OutSlotProperties.Add(SlotPropertyNames[PropertyIndex], SlotPropertyValues[PropertyIndex])
```

<a id="sym-1110878"></a>

## UWidgetSlotPair::UWidgetSlotPair

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.h, строка 19 · prototype

```
UWidgetSlotPair::UWidgetSlotPair()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110873)

<a id="sym-1110879"></a>

## UWidgetSlotPair::SetWidget

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.h, строка 21 · prototype

```
void UWidgetSlotPair::SetWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110875)

<a id="sym-1110880"></a>

## UWidgetSlotPair::SetWidgetName

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.h, строка 23 · prototype

```
void UWidgetSlotPair::SetWidgetName(FName WidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110874)

<a id="sym-1110881"></a>

## UWidgetSlotPair::GetWidgetName

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.h, строка 24 · prototype

```
FName UWidgetSlotPair::GetWidgetName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110876)

<a id="sym-1110882"></a>

## UWidgetSlotPair::GetSlotProperties

Source/Editor/UMGEditor/Private/Utility/WidgetSlotPair.h, строка 26 · prototype

```
void UWidgetSlotPair::GetSlotProperties(TMap<FName,FString> & OutSlotProperties) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110877)

<a id="sym-1110883"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 56 · function

```
FEditorPropertyPathSegment::FEditorPropertyPathSegment()
```

AST · строки 56–62

```
57 Инициализирует — : Struct(nullptr) , MemberName(NAME_None) , MemberGuid() , IsProperty(true)
61 Пустое тело функции.
```

<a id="sym-1110884"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 64 · function

```
FEditorPropertyPathSegment::FEditorPropertyPathSegment(const FProperty * InProperty)
```

AST · строки 64–83

```
66 Записывает в IsProperty значение true
67 Записывает в MemberName значение InProperty->GetFName()
68 Если ( InProperty->GetOwnerStruct() )
70   Записывает в Struct значение InProperty->GetOwnerStruct()
71   Записывает в MemberGuid значение FStructureEditorUtils::GetGuidForProperty(InProperty)
73 Иначе
73   Если ( InProperty->GetOwnerClass() )
75     Записывает в Struct значение InProperty->GetOwnerClass()
76     Вызывает UBlueprint::GetGuidFromClassByFieldName<FProperty>(InProperty->GetOwnerClass(), InProperty->GetFName(), MemberGuid)
78   Иначе
81     Вызывает check(false)
```

<a id="sym-1110885"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 85 · function

```
FEditorPropertyPathSegment::FEditorPropertyPathSegment(const UFunction * InFunction)
```

AST · строки 85–99

```
87 Записывает в IsProperty значение false
88 Записывает в MemberName значение InFunction->GetFName()
89 Если ( InFunction->GetOwnerClass() )
91   Записывает в Struct значение InFunction->GetOwnerClass()
92   Вызывает UBlueprint::GetGuidFromClassByFieldName<UFunction>(InFunction->GetOwnerClass(), InFunction->GetFName(), MemberGuid)
94 Иначе
97   Вызывает check(false)
```

<a id="sym-1110886"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 101 · function

```
FEditorPropertyPathSegment::FEditorPropertyPathSegment(const UEdGraph * InFunctionGraph)
```

AST · строки 101–109

```
103 Записывает в IsProperty значение false
104 Записывает в MemberName значение InFunctionGraph->GetFName()
105 Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(InFunctionGraph->GetOuter());
106 Записывает в Struct значение Blueprint->GeneratedClass
107 Вызывает check(Struct)
108 Записывает в MemberGuid значение InFunctionGraph->GraphGuid
```

<a id="sym-1110887"></a>

## FEditorPropertyPathSegment::Rebase

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 111 · function

```
void FEditorPropertyPathSegment::Rebase(UBlueprint * SegmentBase)
```

Выполняет присваивание Struct из SegmentBase->GeneratedClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в Struct значение SegmentBase->GeneratedClass
```

<a id="sym-1110888"></a>

## FEditorPropertyPathSegment::ValidateMember

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 116 · function

```
bool FEditorPropertyPathSegment::ValidateMember(FDelegateProperty * DelegateProperty,FText & OutError) const
```

AST · строки 116–215

```
121 Если ( UFunction* Function = GetMember().Get<UFunction>() )
124   Если ( Function->IsSignatureCompatibleWith(DelegateProperty->SignatureFunction, UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) )
126     Возвращает true
131 Если ( DelegateProperty->SignatureFunction->NumParms == 1 )
133   Если ( FProperty* ReturnProperty = DelegateProperty->SignatureFunction->GetReturnProperty() )
139     Объявляет — TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(ReturnProperty);
140     Если ( Binder == nullptr )
142       Записывает в OutError значение FText::Format(LOCTEXT("Binding_Binder_NotFound", "Member:{0}: No binding exists for {1}."), GetMemberDisplayText(), ReturnProperty->GetClass()->GetDisplayNameText())
145       Возвращает false
148     Объявляет — FFieldVariant Field = GetMember();
149     Если (Field.IsValid())
151       Если ( FProperty* Property = Field.Get<FProperty>() )
154         Если ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(Property) )
156           Возвращает true
158         Иначе
160           Записывает в OutError значение FText::Format(LOCTEXT("Binding_UnsupportedType_Property", "Member:{0} Unable to bind {1}, unsupported type."), GetMemberDisplayText(), Property->GetClass()->GetDisplayNameText())
163           Возвращает false
166       Иначе
166         Если ( UFunction* Function = Field.Get<UFunction>() )
168           Если ( Function->NumParms == 1 )
170             Если ( Function->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure) )
172               Если ( FProperty* MemberReturn = Function->GetReturnProperty() )
175                 Если ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(MemberReturn) )
177                   Возвращает true
179                 Иначе
181                   Записывает в OutError значение FText::Format(LOCTEXT("Binding_UnsupportedType_Function", "Member:{0} Unable to bind {1}, unsupported type."), GetMemberDisplayText(), MemberReturn->GetClass()->GetDisplayNameText())
184                   Возвращает false
187               Иначе
189                 Записывает в OutError значение FText::Format(LOCTEXT("Binding_NoReturn", "Member:{0} Has no return value, unable to bind."), GetMemberDisplayText())
191                 Возвращает false
194             Иначе
196               Записывает в OutError значение FText::Format(LOCTEXT("Binding_Pure", "Member:{0} Unable to bind, the function is not marked as pure."), GetMemberDisplayText())
198               Возвращает false
201           Иначе
203             Записывает в OutError значение FText::Format(LOCTEXT("Binding_NumArgs", "Member:{0} Has the wrong number of arguments, it needs to return 1 value and take no parameters."), GetMemberDisplayText())
205             Возвращает false
212 Записывает в OutError значение LOCTEXT("Binding_UnknownError", "Unknown Error")
214 Возвращает false
```

<a id="sym-1110889"></a>

## FEditorPropertyPathSegment::GetMember

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 217 · function

```
FFieldVariant FEditorPropertyPathSegment::GetMember() const
```

AST · строки 217–241

```
219 Объявляет — FName FieldName = GetMemberName();
220 Если ( FieldName != NAME_None )
222   Объявляет — FFieldVariant Field = FindUFieldOrFProperty(Struct, FieldName);
237   Возвращает Field
240 Возвращает FFieldVariant()
```

<a id="sym-1110890"></a>

## FEditorPropertyPathSegment::GetMemberName

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 243 · function

```
FName FEditorPropertyPathSegment::GetMemberName() const
```

AST · строки 243–277

```
245 Если ( MemberGuid.IsValid() )
247   Объявляет — FName NameFromGuid = NAME_None;
249   Если ( UClass* Class = Cast<UClass>(Struct) )
251     Если ( UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy) )
253       Если ( IsProperty )
255         Записывает в NameFromGuid значение UBlueprint::GetFieldNameFromClassByGuid<FProperty>(Class, MemberGuid)
257       Иначе
259         Записывает в NameFromGuid значение UBlueprint::GetFieldNameFromClassByGuid<UFunction>(Class, MemberGuid)
263   Иначе
263     Если ( UUserDefinedStruct* UserStruct = Cast<UUserDefinedStruct>(Struct) )
265       Если ( FProperty* Property = FStructureEditorUtils::GetPropertyByGuid(UserStruct, MemberGuid) )
267         Записывает в NameFromGuid значение Property->GetFName()
272   Возвращает NameFromGuid
276 Возвращает MemberName
```

<a id="sym-1110891"></a>

## FEditorPropertyPathSegment::GetMemberDisplayText

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 279 · function

```
FText FEditorPropertyPathSegment::GetMemberDisplayText() const
```

AST · строки 279–307

```
281 Если ( MemberGuid.IsValid() )
283   Если ( UClass* Class = Cast<UClass>(Struct) )
285     Если ( UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy) )
287       Если ( IsProperty )
289         Возвращает FText::FromName(UBlueprint::GetFieldNameFromClassByGuid<FProperty>(Class, MemberGuid))
291       Иначе
293         Возвращает FText::FromName(UBlueprint::GetFieldNameFromClassByGuid<UFunction>(Class, MemberGuid))
297   Иначе
297     Если ( UUserDefinedStruct* UserStruct = Cast<UUserDefinedStruct>(Struct) )
299       Если ( FProperty* Property = FStructureEditorUtils::GetPropertyByGuid(UserStruct, MemberGuid) )
301         Возвращает Property->GetDisplayNameText()
306 Возвращает FText::FromName(MemberName)
```

<a id="sym-1110892"></a>

## FEditorPropertyPathSegment::GetMemberGuid

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 309 · function

```
FGuid FEditorPropertyPathSegment::GetMemberGuid() const
```

AST · строки 309–312

```
311 Возвращает MemberGuid
```

<a id="sym-1110893"></a>

## FEditorPropertyPath::FEditorPropertyPath

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 314 · function

```
FEditorPropertyPath::FEditorPropertyPath()
```

AST · строки 314–316

```
315 Пустое тело функции.
```

<a id="sym-1110894"></a>

## FEditorPropertyPath::FEditorPropertyPath

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 318 · function

```
FEditorPropertyPath::FEditorPropertyPath(const TArray<FFieldVariant> & BindingChain)
```

AST · строки 318–336

```
320 Перебор — for ( FFieldVariant Field : BindingChain )
322   Если ( const FProperty* Property = Field.Get<FProperty>())
324     Вызывает Segments.Add(FEditorPropertyPathSegment(Property))
326   Иначе
326     Если ( const UFunction* Function = Field.Get<UFunction>())
328       Вызывает Segments.Add(FEditorPropertyPathSegment(Function))
330     Иначе
333       Вызывает check(false)
```

<a id="sym-1110895"></a>

## FEditorPropertyPath::Rebase

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 338 · function

```
bool FEditorPropertyPath::Rebase(UBlueprint * SegmentBase)
```

AST · строки 338–347

```
340 Если ( !IsEmpty() )
342   Вызывает Segments[0].Rebase(SegmentBase)
343   Возвращает true
346 Возвращает false
```

<a id="sym-1110896"></a>

## FEditorPropertyPath::Validate

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 349 · function

```
bool FEditorPropertyPath::Validate(FDelegateProperty * Destination,FText & OutError) const
```

AST · строки 349–385

```
351 Если ( IsEmpty() )
353   Записывает в OutError значение LOCTEXT("Binding_Empty", "The binding is empty.")
354   Возвращает false
357 Цикл — for ( int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); SegmentIndex++ )
359   Объявляет — const FEditorPropertyPathSegment& Segment = Segments[SegmentIndex];
360   Если ( UStruct* OwnerStruct = Segment.GetStruct() )
362     Если ( Segment.GetMember() == nullptr )
364       Записывает в OutError значение FText::Format(LOCTEXT("Binding_MemberNotFound", "Binding: '{0}' : '{1}' was not found on '{2}'."), GetDisplayText(), Segment.GetMemberDisplayText(), OwnerStruct->GetDisplayNameText())
369       Возвращает false
372   Иначе
374     Записывает в OutError значение FText::Format(LOCTEXT("Binding_StructNotFound", "Binding: '{0}' : Unable to locate owner class or struct for '{1}'"), GetDisplayText(), Segment.GetMemberDisplayText())
378     Возвращает false
383 Объявляет — const FEditorPropertyPathSegment& LastSegment = Segments[Segments.Num() - 1];
384 Возвращает LastSegment.ValidateMember(Destination, OutError)
```

<a id="sym-1110897"></a>

## FEditorPropertyPath::GetDisplayText

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 387 · function

```
FText FEditorPropertyPath::GetDisplayText() const
```

AST · строки 387–402

```
389 Объявляет — FString DisplayText;
391 Цикл — for ( int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); SegmentIndex++ )
393   Объявляет — const FEditorPropertyPathSegment& Segment = Segments[SegmentIndex];
394   Вызывает DisplayText.Append(Segment.GetMemberDisplayText().ToString())
395   Если ( SegmentIndex < ( Segments.Num() - 1 ) )
397     Вызывает DisplayText.Append(TEXT("."))
401 Возвращает FText::FromString(DisplayText)
```

<a id="sym-1110898"></a>

## FEditorPropertyPath::ToPropertyPath

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 404 · function

```
FDynamicPropertyPath FEditorPropertyPath::ToPropertyPath() const
```

AST · строки 404–420

```
406 Объявляет — TArray<FString> PropertyChain;
407 Перебор — for (const FEditorPropertyPathSegment& Segment : Segments)
409   Объявляет — FName SegmentName = Segment.GetMemberName();
410   Если (SegmentName != NAME_None)
412     Вызывает PropertyChain.Add(SegmentName.ToString())
414   Иначе
416     Возвращает FDynamicPropertyPath()
419 Возвращает FDynamicPropertyPath(PropertyChain)
```

<a id="sym-1110899"></a>

## FDelegateEditorBinding::IsAttributePropertyBinding

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 422 · function

```
bool FDelegateEditorBinding::IsAttributePropertyBinding(UWidgetBlueprint * Blueprint) const
```

AST · строки 422–434

```
425 Если (UWidget* TargetWidget = Blueprint->WidgetTree->FindWidget(FName(*ObjectName)))
429   Объявляет — FDelegateProperty* BindableProperty = FindFProperty<FDelegateProperty>(TargetWidget->GetClass(), FName(*(PropertyName.ToString() + TEXT("Delegate"))));
430   Возвращает BindableProperty != nullptr
433 Возвращает false
```

<a id="sym-1110900"></a>

## FDelegateEditorBinding::DoesBindingTargetExist

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 436 · function

```
bool FDelegateEditorBinding::DoesBindingTargetExist(UWidgetBlueprint * Blueprint) const
```

AST · строки 436–445

```
439 Если (UWidget* TargetWidget = Blueprint->WidgetTree->FindWidget(FName(*ObjectName)))
441   Возвращает true
444 Возвращает false
```

<a id="sym-1110901"></a>

## FDelegateEditorBinding::IsBindingValid

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 447 · function

```
bool FDelegateEditorBinding::IsBindingValid(UClass * BlueprintGeneratedClass,UWidgetBlueprint * Blueprint,FCompilerResultsLog & MessageLog) const
```

AST · строки 447–542

```
449 Объявляет — FDelegateRuntimeBinding RuntimeBinding = ToRuntimeBinding(Blueprint);
452 Если ( UWidget* TargetWidget = Blueprint->WidgetTree->FindWidget(FName(*ObjectName)) )
456   Объявляет — FDelegateProperty* BindableProperty = FindFProperty<FDelegateProperty>(TargetWidget->GetClass(), FName(*( PropertyName.ToString() + TEXT("Delegate") )));
457   Объявляет — FDelegateProperty* EventProperty = FindFProperty<FDelegateProperty>(TargetWidget->GetClass(), PropertyName);
459   Объявляет — bool bNeedsToBePure = BindableProperty ? true : false;
460   Объявляет — FDelegateProperty* DelegateProperty = BindableProperty ? BindableProperty : EventProperty;
463   Если ( DelegateProperty )
465     Если ( !SourcePath.IsEmpty() )
467       Объявляет — FText ValidationError;
468       Если ( SourcePath.Validate(DelegateProperty, ValidationError) == false )
470         Вызывает MessageLog.Error( *FText::Format( LOCTEXT("BindingErrorFmt", "Binding: Property '@@' on Widget '@@': {0}"), ValidationError ).ToString(), DelegateProperty, TargetWidget )
479         Возвращает false
484       Объявляет — FString DeprecationWarning = DelegateProperty->GetMetaData("DeprecationMessage");
485       Если (!DeprecationWarning.IsEmpty())
487         Вызывает MessageLog.Warning( *FText::Format( LOCTEXT("BindingWarningDeprecated", "Binding: Deprecated property '@@' on Widget '@@': {0}"), FText::FromString(DeprecationWarning) ).ToString(), DelegateProperty, TargetWidget )
497       Возвращает true
499     Иначе
503       Если ( UFunction* Function = BlueprintGeneratedClass->FindFunctionByName(RuntimeBinding.FunctionName, EIncludeSuperFlag::IncludeSuper) )
506         Если ( Function->IsSignatureCompatibleWith(DelegateProperty->SignatureFunction, UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) )
509           Если ( bNeedsToBePure && !Function->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure) )
511             Объявляет — FText const ErrorFormat = LOCTEXT("BindingNotBoundToPure", "Binding: property '@@' on widget '@@' needs to be bound to a pure function, '@@' is not pure.");
512             Вызывает MessageLog.Error(*ErrorFormat.ToString(), DelegateProperty, TargetWidget, Function)
514             Возвращает false
517           Возвращает true
519         Иначе
521           Объявляет — FText const ErrorFormat = LOCTEXT("BindingFunctionSigDontMatch", "Binding: property '@@' on widget '@@' bound to function '@@', but the sigatnures don't match.  The function must return the same type as the property and have no parameters.");
522           Вызывает MessageLog.Error(*ErrorFormat.ToString(), DelegateProperty, TargetWidget, Function)
525       Иначе
531   Иначе
536 Иначе
541 Возвращает false
```

<a id="sym-1110902"></a>

## FDelegateEditorBinding::ToRuntimeBinding

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 544 · function

```
FDelegateRuntimeBinding FDelegateEditorBinding::ToRuntimeBinding(UWidgetBlueprint * Blueprint) const
```

AST · строки 544–561

```
546 Объявляет — FDelegateRuntimeBinding Binding;
547 Записывает в Binding.ObjectName значение ObjectName
548 Записывает в Binding.PropertyName значение PropertyName
549 Если ( Kind == EBindingKind::Function )
551   Записывает в Binding.FunctionName значение ( MemberGuid.IsValid() ) ? Blueprint->GetFieldNameFromClassByGuid<UFunction>(Blueprint->SkeletonGeneratedClass, MemberGuid) : FunctionName
553 Иначе
555   Записывает в Binding.FunctionName значение FunctionName
557 Записывает в Binding.Kind значение Kind
558 Записывает в Binding.SourcePath значение SourcePath.ToPropertyPath()
560 Возвращает Binding
```

<a id="sym-1110903"></a>

## UWidgetBlueprint::UWidgetBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 566 · function

```
UWidgetBlueprint::UWidgetBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 566–573

```
567 Инициализирует — : Super(ObjectInitializer) , bCanCallInitializedWithoutPlayerContext(false) , TickFrequency(EWidgetTickFrequency::Auto)
572 Записывает в ShouldCookPropertyGuidsValue значение EShouldCookBlueprintPropertyGuids::Yes
```

<a id="sym-1110904"></a>

## UWidgetBlueprint::ReplaceDeprecatedNodes

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 575 · function

```
void UWidgetBlueprint::ReplaceDeprecatedNodes()
```

AST · строки 575–702

```
577 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WidgetStopDuplicatingAnimations)
580   Объявляет — TArray<UEdGraph*> Graphs;
581   Вызывает GetAllGraphs(Graphs)
583   Перебор — for (UEdGraph* Graph : Graphs)
585     Записывает в Graph->Schema значение UWidgetGraphSchema::StaticClass()
589 Ветка препроцессора — #if WITH_EDITORONLY_DATA
590   Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::BlueprintPinsUseRealNumbers)
604     Объявляет — TArray<UEdGraph*> Graphs;
605     Вызывает GetAllGraphs(Graphs)
607     Перебор — for (const FDelegateEditorBinding& Binding : Bindings)
609       Если (Binding.IsAttributePropertyBinding(this))
611         Вызывает check(WidgetTree)
612         Если (UWidget* TargetWidget = WidgetTree->FindWidget(FName(*Binding.ObjectName)))
614           Объявляет — const FDelegateProperty* BindableProperty = FindFProperty<FDelegateProperty>(TargetWidget->GetClass(), FName(*(Binding.PropertyName.ToString() + TEXT("Delegate"))));
617           Если (BindableProperty)
619             Объявляет — FName FunctionName = Binding.FunctionName;
621             Если (!Binding.SourcePath.IsEmpty())
623               Вызывает check(Binding.SourcePath.Segments.Num() > 0)
624               Объявляет — const FEditorPropertyPathSegment& LastSegment = Binding.SourcePath.Segments[Binding.SourcePath.Segments.Num() - 1];
625               Записывает в FunctionName значение LastSegment.GetMemberName()
628             Объявляет — auto GraphMatchesBindingPredicate = [FunctionName](const UEdGraph* Graph) { check(Graph); return (FunctionName == Graph->GetFName()); };
633             Если (UEdGraph** GraphEntry = Graphs.FindByPredicate(GraphMatchesBindingPredicate))
635               Объявляет — UEdGraph* CurrentGraph = *GraphEntry;
636               Вызывает check(CurrentGraph)
638               Перебор — for (UEdGraphNode* Node : CurrentGraph->Nodes)
640                 Вызывает check(Node)
641                 Если (Node->IsA<UK2Node_FunctionResult>())
643                   Перебор — for (UEdGraphPin* Pin : Node->Pins)
645                     Вызывает check(Pin)
646                     Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
648                       Объявляет — FName PinName = Pin->GetFName();
650                       Объявляет — const UFunction* DelegateFunction = BindableProperty->SignatureFunction;
651                       Вызывает check(DelegateFunction)
653                       Объявляет — auto OutputParameterMatchesPin = [PinName](FFloatProperty* FloatParam) { check(FloatParam); bool bHasMatch = (FloatParam->PropertyFlags & CPF_OutParm) && (FloatParam->GetFName() == PinName); return bHasMatch; };
662                       Объявляет — bool bFoundMatchingParam = false;
663                       Цикл — for (TFieldIterator<FFloatProperty> It(DelegateFunction); It; ++It)
665                         Если (OutputParameterMatchesPin(*It))
667                           Записывает в Pin->PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
668                           Записывает в bFoundMatchingParam значение true
669                           Выходит из ближайшего цикла или switch — break;
673                       Если (bFoundMatchingParam)
675                         Объявляет — UK2Node_FunctionResult* FunctionResultNode = CastChecked<UK2Node_FunctionResult>(Node);
676                         Перебор — for (TSharedPtr<FUserPinInfo>& UserPin : FunctionResultNode->UserDefinedPins)
678                           Вызывает check(UserPin)
679                           Если (UserPin->PinName == PinName)
681                             Вызывает check(UserPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
682                             Записывает в UserPin->PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
683                             Выходит из ближайшего цикла или switch — break;
688                       Выходит из ближайшего цикла или switch — break;
701 Вызывает Super::ReplaceDeprecatedNodes()
```

<a id="sym-1110905"></a>

## UWidgetBlueprint::ReplaceDeprecatedNodes::__anon72a083ce0102

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 628 · function

```
UWidgetBlueprint::ReplaceDeprecatedNodes::__anon72a083ce0102(const UEdGraph* Graph)
```

Лямбда AST · строки 628–631

```
628 Захват лямбды — [FunctionName]
629 Вызывает check(Graph)
630 Возвращает (FunctionName == Graph->GetFName())
```

<a id="sym-1110906"></a>

## UWidgetBlueprint::ReplaceDeprecatedNodes::__anon72a083ce0202

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 653 · function

```
UWidgetBlueprint::ReplaceDeprecatedNodes::__anon72a083ce0202(FFloatProperty* FloatParam)
```

Лямбда AST · строки 653–660

```
653 Захват лямбды — [PinName]
654 Вызывает check(FloatParam)
655 Объявляет — bool bHasMatch = (FloatParam->PropertyFlags & CPF_OutParm) && (FloatParam->GetFName() == PinName);
659 Возвращает bHasMatch
```

<a id="sym-1110907"></a>

## UWidgetBlueprint::PreSave

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 705 · function

```
void UWidgetBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 705–714

```
707 Вызывает Super::PreSave(ObjectSaveContext)
709 Если (UWidgetBlueprintGeneratedClass* BPGC = Cast< UWidgetBlueprintGeneratedClass>(GeneratedClass))
711   Вызывает FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree(BPGC, false)
712   Вызывает FWidgetBlueprintCompilerContext::UpdateGeneratedClassWidgetTree(this, BPGC, BPGC->GetWidgetTreeArchetype(), nullptr)
```

<a id="sym-1110908"></a>

## UWidgetBlueprint::GetAssetRegistryTags

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 717 · function

```
void UWidgetBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 717–740

```
719 Вызывает Super::GetAssetRegistryTags(Context)
722 Если (const UWidgetBlueprintGeneratedClass* WidgetBPGeneratedClass = Cast<const UWidgetBlueprintGeneratedClass>(GeneratedClass))
724   Объявляет — TStringBuilder<512> Builder;
725   Перебор — for (FName NamedSlot : WidgetBPGeneratedClass->AvailableNamedSlots)
727     Если (!NamedSlot.IsNone())
729       Если (Builder.Len() > 0)
731         Операция — Builder << TEXT(',')
733       Операция — Builder << NamedSlot
736   Вызывает Context.AddTag(FAssetRegistryTag(FName("AvailableNamedSlots"), Builder.ToString(), FAssetRegistryTag::TT_Hidden))
739 Вызывает FWidgetBlueprintDelegates::GetAssetTagsWithContext.Broadcast(this, Context)
```

<a id="sym-1110909"></a>

## UWidgetBlueprint::NotifyGraphRenamed

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 742 · function

```
void UWidgetBlueprint::NotifyGraphRenamed(class UEdGraph * Graph,FName OldName,FName NewName)
```

AST · строки 742–775

```
744 Вызывает Super::NotifyGraphRenamed(Graph, OldName, NewName)
746 Объявляет — const TObjectPtr<UBlueprintExtension>* UIComponentExtensionPtr = GetExtensions().FindByPredicate([](const UBlueprintExtension* Other) { return Other && Other->GetClass() == UUIComponentWidgetBlueprintExtension::StaticClass(); });
750 Объявляет — UUIComponentWidgetBlueprintExtension* UIComponentExtension = nullptr;
751 Если (UIComponentExtensionPtr)
753   Записывает в UIComponentExtension значение CastChecked<UUIComponentWidgetBlueprintExtension>(*UIComponentExtensionPtr)
757 Вызывает WidgetTree->ForEachWidget([Graph, OldName, NewName, UIComponentExtension](UWidget* Widget) { if (Widget->Navigation) { Widget->Navigation->SetFlags(RF_Transactional); Widget->Navigation->Modify(); Widget->Navigation->TryToRenameBinding(OldName, NewName); } if (UIComponentExtension != nullptr) { for (UUIComponent* Component : UIComponentExtension->GetComponentsFor(Widget)) { Component->SetFlags(RF_Transactional); Component->Modify(); Component->GraphRenamed(Graph, OldName, NewName); } } })
```

<a id="sym-1110910"></a>

## UWidgetBlueprint::NotifyGraphRenamed::__anon72a083ce0302

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 746 · function

```
UWidgetBlueprint::NotifyGraphRenamed::__anon72a083ce0302(const UBlueprintExtension* Other)
```

Лямбда AST · строки 746–748

```
746 Захват лямбды — []
747 Возвращает Other && Other->GetClass() == UUIComponentWidgetBlueprintExtension::StaticClass()
```

<a id="sym-1110911"></a>

## UWidgetBlueprint::NotifyGraphRenamed::__anon72a083ce0402

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 757 · function

```
UWidgetBlueprint::NotifyGraphRenamed::__anon72a083ce0402(UWidget* Widget)
```

Лямбда AST · строки 757–774

```
757 Захват лямбды — [Graph, OldName, NewName, UIComponentExtension]
758 Если (Widget->Navigation)
760   Вызывает Widget->Navigation->SetFlags(RF_Transactional)
761   Вызывает Widget->Navigation->Modify()
762   Вызывает Widget->Navigation->TryToRenameBinding(OldName, NewName)
765 Если (UIComponentExtension != nullptr)
767   Перебор — for (UUIComponent* Component : UIComponentExtension->GetComponentsFor(Widget))
769     Вызывает Component->SetFlags(RF_Transactional)
770     Вызывает Component->Modify()
771     Вызывает Component->GraphRenamed(Graph, OldName, NewName)
```

<a id="sym-1110912"></a>

## UWidgetBlueprint::IsDataValid

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 777 · function

```
EDataValidationResult UWidgetBlueprint::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 777–798

```
779 Объявляет — EDataValidationResult Result = UBlueprint::IsDataValid(Context);
782 Если (IsInGameThread())
784   Если (DetectSlateWidgetLeaks(Context))
786     Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Invalid)
791 Если (const UUIComponentWidgetBlueprintExtension* UIExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(this))
794   Записывает в Result значение CombineDataValidationResults(Result, UIExtension->ValidateComponents(Context))
797 Возвращает Result
```

<a id="sym-1110913"></a>

## UWidgetBlueprint::DetectSlateWidgetLeaks

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 800 · function

```
bool UWidgetBlueprint::DetectSlateWidgetLeaks(FDataValidationContext & Context) const
```

AST · строки 800–879

```
804 Если (IsRunningCommandlet())
806   Возвращает false
811 Если (GeneratedClass == nullptr || GeneratedClass->HasAnyClassFlags(CLASS_Abstract))
813   Возвращает false
816 Объявляет — UWorld* DummyWorld = NewObject<UWorld>();
817 Объявляет — UUserWidget* TempUserWidget = NewObject<UUserWidget>(DummyWorld, GeneratedClass);
818 Вызывает TempUserWidget->ClearFlags(RF_Transactional)
819 Вызывает TempUserWidget->SetDesignerFlags(EWidgetDesignFlags::Designing)
822 Если (WidgetTree == nullptr)
824   Возвращает false
829 Вызывает TempUserWidget->DuplicateAndInitializeFromWidgetTree(WidgetTree, TMap<FName, UWidget*>())
833 Вызывает TempUserWidget->SetDesignerFlags(EWidgetDesignFlags::Designing)
836 Объявляет — TWeakPtr<SWidget> PreviewSlateWidgetWeak = TempUserWidget->TakeWidget();
838 Объявляет — bool bFoundLeak = false;
844 Вызывает TempUserWidget->WidgetTree->ForEachWidget([&Context, &bFoundLeak](UWidget* Widget) { if (!bFoundLeak) { TWeakPtr<SWidget> PreviewChildWidget = Widget->GetCachedWidget(); if (PreviewChildWidget.IsValid()) { bFoundLeak = true; if (const UPanelWidget* ParentWidget = Widget->GetParent()) { Context.AddError( FText::Format( LOCTEXT("LeakingWidgetsWithParent_WarningFmt", "Leak Detected!  {0} ({1}) still has living Slate widgets, it or the parent {2} ({3}) is keeping them in memory.  Make sure all Slate resources (TSharedPtr<SWidget>'s) are being released in the UWidget's ReleaseSlateResources().  Also check the USlot's ReleaseSlateResources()."), FText::FromString(Widget->GetName()), FText::FromString(Widget->GetClass()->GetName()), FText::FromString(ParentWidget->GetName()), FText::FromString(ParentWidget->GetClass()->GetName()) ) ); } else { Context.AddError( FText::Format( LOCTEXT("LeakingWidgetsWithoutParent_WarningFmt", "Leak Detected!  {0} ({1}) still has living Slate widgets, it or the parent widget is keeping them in memory.  Make sure all Slate resources (TSharedPtr<SWidget>'s) are being released in the UWidget's ReleaseSlateResources().  Also check the USlot's ReleaseSlateResources()."), FText::FromString(Widget->GetName()), FText::FromString(Widget->GetClass()->GetName()) ) ); } } } })
877 Вызывает DummyWorld->MarkObjectsPendingKill()
878 Возвращает bFoundLeak
```

<a id="sym-1110914"></a>

## UWidgetBlueprint::DetectSlateWidgetLeaks::__anon72a083ce0502

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 844 · function

```
UWidgetBlueprint::DetectSlateWidgetLeaks::__anon72a083ce0502(UWidget* Widget)
```

Лямбда AST · строки 844–875

```
844 Захват лямбды — [&Context, &bFoundLeak]
845 Если (!bFoundLeak)
847   Объявляет — TWeakPtr<SWidget> PreviewChildWidget = Widget->GetCachedWidget();
848   Если (PreviewChildWidget.IsValid())
850     Записывает в bFoundLeak значение true
851     Если (const UPanelWidget* ParentWidget = Widget->GetParent())
853       Вызывает Context.AddError( FText::Format( LOCTEXT("LeakingWidgetsWithParent_WarningFmt", "Leak Detected!  {0} ({1}) still has living Slate widgets, it or the parent {2} ({3}) is keeping them in memory.  Make sure all Slate resources (TSharedPtr<SWidget>'s) are being released in the UWidget's ReleaseSlateResources().  Also check the USlot's ReleaseSlateResources()."), FText::FromString(Widget->GetName()), FText::FromString(Widget->GetClass()->GetName()), FText::FromString(ParentWidget->GetName()), FText::FromString(ParentWidget->GetClass()->GetName()) ) )
863     Иначе
865       Вызывает Context.AddError( FText::Format( LOCTEXT("LeakingWidgetsWithoutParent_WarningFmt", "Leak Detected!  {0} ({1}) still has living Slate widgets, it or the parent widget is keeping them in memory.  Make sure all Slate resources (TSharedPtr<SWidget>'s) are being released in the UWidget's ReleaseSlateResources().  Also check the USlot's ReleaseSlateResources()."), FText::FromString(Widget->GetName()), FText::FromString(Widget->GetClass()->GetName()) ) )
```

<a id="sym-1110915"></a>

## UWidgetBlueprint::FindDiffs

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 881 · function

```
bool UWidgetBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

AST · строки 881–1023

```
883 Объявляет — const UWidgetBlueprint* OtherWidgetBP = Cast<UWidgetBlueprint>(OtherBlueprint);
884 Если (!OtherWidgetBP)
886   Возвращает false
890 Объявляет — TMap<FString, UWidget*> WidgetMap;
891 Объявляет — TMap<FString, UWidget*> OtherWidgetMap;
893 Вызывает WidgetTree->ForEachWidget([&](UWidget* Widget) { FString WidgetPath = Widget->GetPathName(this); WidgetMap.Add(WidgetPath, Widget); })
899 Вызывает OtherWidgetBP->WidgetTree->ForEachWidget([&](UWidget* Widget) { FString WidgetPath = Widget->GetPathName(OtherWidgetBP); OtherWidgetMap.Add(WidgetPath, Widget); })
905 Перебор — for (TPair<FString, UWidget*> Pair : WidgetMap)
907   Объявляет — UWidget** FoundOtherWidget = OtherWidgetMap.Find(Pair.Key);
908   Объявляет — UWidget* Widget = Pair.Value;
910   Если (FoundOtherWidget)
912     Если (Results.CanStoreResults())
915       Объявляет — FDiffSingleResult Diff;
916       Записывает в Diff.Diff значение EDiffType::OBJECT_REQUEST_DIFF
917       Записывает в Diff.Object1 значение Widget
918       Записывает в Diff.Object2 значение *FoundOtherWidget
919       Записывает в Diff.OwningObjectPath значение Pair.Key
920       Объявляет — FFormatNamedArguments Args;
921       Вызывает Args.Add(TEXT("WidgetTitle"), Widget->GetLabelTextWithMetadata())
922       Вызывает Args.Add(TEXT("WidgetPath"), FText::FromString(Pair.Key))
923       Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_RequestWidgetTooltip", "Widget {WidgetTitle}\nPath: {WidgetPath}"), Args)
924       Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_RequestWidgetLabel", "Widget {WidgetTitle}"), Args)
925       Записывает в Diff.Category значение EDiffType::CONTROL
927       Вызывает Results.Add(Diff)
929       Объявляет — UPanelSlot* Slot = Widget->Slot;
930       Объявляет — UPanelSlot* OtherSlot = (*FoundOtherWidget)->Slot;
932       Если (Slot && OtherSlot)
934         Объявляет — FDiffSingleResult SlotDiff;
935         Записывает в SlotDiff.Diff значение EDiffType::OBJECT_REQUEST_DIFF
936         Записывает в SlotDiff.Object1 значение Slot
937         Записывает в SlotDiff.Object2 значение OtherSlot
938         Записывает в SlotDiff.OwningObjectPath значение Pair.Key
939         Объявляет — FFormatNamedArguments SlotArgs;
940         Вызывает SlotArgs.Add(TEXT("WidgetTitle"), Widget->GetLabelTextWithMetadata())
941         Вызывает SlotArgs.Add(TEXT("WidgetPath"), FText::FromString(Pair.Key))
942         Записывает в SlotDiff.ToolTip значение FText::Format(LOCTEXT("DIF_RequestSlotTooltip", "Slot for {WidgetTitle}\nPath: {WidgetPath}"), SlotArgs)
943         Записывает в SlotDiff.DisplayString значение FText::Format(LOCTEXT("DIF_RequestSlotLabel", "Slot for {WidgetTitle}"), SlotArgs)
944         Записывает в Diff.Category значение EDiffType::CONTROL
946         Вызывает Results.Add(SlotDiff)
950   Иначе
953     Объявляет — FDiffSingleResult Diff;
954     Записывает в Diff.Diff значение EDiffType::OBJECT_ADDED
955     Записывает в Diff.Object1 значение Widget
956     Записывает в Diff.OwningObjectPath значение Pair.Key
958     Если (Results.CanStoreResults())
960       Объявляет — FFormatNamedArguments Args;
961       Вызывает Args.Add(TEXT("WidgetTitle"), Widget->GetLabelTextWithMetadata())
962       Вызывает Args.Add(TEXT("WidgetPath"), FText::FromString(Pair.Key))
963       Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_AddedWidgetTooltip", "Added Widget {WidgetTitle}\nPath: {WidgetPath}"), Args)
964       Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_AddedWidgetLabel", "Added Widget {WidgetTitle}"), Args)
965       Записывает в Diff.Category значение EDiffType::ADDITION
968     Вызывает Results.Add(Diff)
972 Перебор — for (TPair<FString, UWidget*> Pair : OtherWidgetMap)
974   Объявляет — UWidget** FoundMyWidget = WidgetMap.Find(Pair.Key);
975   Объявляет — UWidget* OtherWidget = Pair.Value;
977   Если (!FoundMyWidget)
980     Объявляет — FDiffSingleResult Diff;
981     Записывает в Diff.Diff значение EDiffType::OBJECT_REMOVED
982     Записывает в Diff.Object1 значение OtherWidget
983     Записывает в Diff.OwningObjectPath значение Pair.Key
985     Если (Results.CanStoreResults())
987       Объявляет — FFormatNamedArguments Args;
988       Вызывает Args.Add(TEXT("WidgetTitle"), OtherWidget->GetLabelTextWithMetadata())
989       Вызывает Args.Add(TEXT("WidgetPath"), FText::FromString(Pair.Key))
990       Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_RemovedWidgetTooltip", "Removed Widget {WidgetTitle}\nPath:{WidgetPath}"), Args)
991       Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_RemovedWidgetLabel", "Removed Widget {WidgetTitle}"), Args)
992       Записывает в Diff.Category значение EDiffType::SUBTRACTION
995     Вызывает Results.Add(Diff)
999 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : GetExtensions())
1001   Если (Extension->IsA<UWidgetBlueprintExtension>())
1003     Если (UWidgetBlueprintExtension* WidgetExtension = StaticCast<UWidgetBlueprintExtension*>(Extension.Get()))
1005       Вызывает WidgetExtension->FindDiffs(this, OtherWidgetBP, Results)
1011 Если (Results.CanStoreResults())
1013   Объявляет — FDiffSingleResult Diff;
1014   Записывает в Diff.Diff значение EDiffType::INFO_MESSAGE
1015   Записывает в Diff.Category значение EDiffType::CONTROL
1016   Записывает в Diff.ToolTip значение LOCTEXT("DIF_WidgetWarningMessage", "Warning: This may be missing changes to Animations and Bindings")
1017   Записывает в Diff.DisplayString значение Diff.ToolTip
1019   Вызывает Results.Add(Diff)
1022 Возвращает true
```

<a id="sym-1110916"></a>

## UWidgetBlueprint::FindDiffs::__anon72a083ce0602

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 894 · function

```
UWidgetBlueprint::FindDiffs::__anon72a083ce0602(UWidget* Widget)
```

Лямбда AST · строки 894–897

```
893 Захват лямбды — [&]
895 Объявляет — FString WidgetPath = Widget->GetPathName(this);
896 Вызывает WidgetMap.Add(WidgetPath, Widget)
```

<a id="sym-1110917"></a>

## UWidgetBlueprint::FindDiffs::__anon72a083ce0702

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 900 · function

```
UWidgetBlueprint::FindDiffs::__anon72a083ce0702(UWidget* Widget)
```

Лямбда AST · строки 900–903

```
899 Захват лямбды — [&]
901 Объявляет — FString WidgetPath = Widget->GetPathName(OtherWidgetBP);
902 Вызывает OtherWidgetMap.Add(WidgetPath, Widget)
```

<a id="sym-1110918"></a>

## UWidgetBlueprint::OnVariableAdded

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1025 · function

```
void UWidgetBlueprint::OnVariableAdded(const FName & VariableName)
```

AST · строки 1025–1030

```
1027 Вызывает ensure(!WidgetVariableNameToGuidMap.Contains(VariableName))
1028 Вызывает Modify()
1029 Вызывает WidgetVariableNameToGuidMap.Emplace(VariableName, FGuid::NewGuid())
```

<a id="sym-1110919"></a>

## UWidgetBlueprint::OnVariableRenamed

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1032 · function

```
void UWidgetBlueprint::OnVariableRenamed(const FName & OldName,const FName & NewName)
```

AST · строки 1032–1052

```
1034 Если (OldName == NewName)
1036   Завершает вызов без значения
1040 Вызывает ensure(!WidgetVariableNameToGuidMap.Contains(NewName))
1042 Объявляет — FGuid VariableGuid;
1043 Если (ensure(WidgetVariableNameToGuidMap.RemoveAndCopyValue(OldName, VariableGuid)))
1045   Вызывает Modify()
1046   Вызывает WidgetVariableNameToGuidMap.Emplace(NewName, VariableGuid)
1048 Иначе
1050   Вызывает OnVariableAdded(NewName)
```

<a id="sym-1110920"></a>

## UWidgetBlueprint::OnVariableRemoved

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1054 · function

```
void UWidgetBlueprint::OnVariableRemoved(const FName & VariableName)
```

AST · строки 1054–1058

```
1056 Вызывает Modify()
1057 Вызывает WidgetVariableNameToGuidMap.Remove(VariableName)
```

<a id="sym-1110921"></a>

## UWidgetBlueprint::Serialize

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1061 · function

```
void UWidgetBlueprint::Serialize(FArchive & Ar)
```

AST · строки 1061–1068

```
1063 Вызывает Super::Serialize(Ar)
1065 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
1066 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1067 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
```

<a id="sym-1110922"></a>

## UWidgetBlueprint::PostLoad

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1070 · function

```
void UWidgetBlueprint::PostLoad()
```

AST · строки 1070–1110

```
1072 Вызывает Super::PostLoad()
1074 Вызывает WidgetTree->ClearFlags(RF_ArchetypeObject)
1076 Вызывает WidgetTree->ForEachWidget([&] (UWidget* Widget) { Widget->ConnectEditorData(); })
1080 Если ( GetLinkerUEVersion() < VER_UE4_RENAME_WIDGET_VISIBILITY )
1082   Объявляет — static const FName Visiblity(TEXT("Visiblity"));
1083   Объявляет — static const FName Visibility(TEXT("Visibility"));
1085   Перебор — for ( FDelegateEditorBinding& Binding : Bindings )
1087     Если ( Binding.PropertyName == Visiblity )
1089       Записывает в Binding.PropertyName значение Visibility
1094 Если ( GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::WidgetGraphSchema )
1097   Объявляет — TArray<UEdGraph*> Graphs;
1098   Вызывает GetAllGraphs(Graphs)
1100   Перебор — for ( UEdGraph* Graph : Graphs )
1102     Записывает в Graph->Schema значение UWidgetGraphSchema::StaticClass()
1106 Если ( GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UpgradeWidgetBlueprintLegacySequencePlayer )
1108   Вызывает FixupLegacySequencePlayerCalls()
```

<a id="sym-1110923"></a>

## UWidgetBlueprint::PostLoad::__anon72a083ce0802

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1076 · function

```
UWidgetBlueprint::PostLoad::__anon72a083ce0802(UWidget* Widget)
```

Лямбда AST · строки 1076–1078

```
1076 Захват лямбды — [&]
1077 Вызывает Widget->ConnectEditorData()
```

<a id="sym-1110924"></a>

## UWidgetBlueprint::FixupLegacySequencePlayerCalls

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1112 · function

```
void UWidgetBlueprint::FixupLegacySequencePlayerCalls()
```

AST · строки 1112–1170

```
1114 Объявляет — TArray<UEdGraph*> Graphs;
1115 Вызывает GetAllGraphs(Graphs)
1116 Перебор — for (UEdGraph* Graph : Graphs)
1118   Объявляет — TArray<UK2Node_CallFunction*> CallFunctionNodes;
1119   Вызывает Graph->GetNodesOfClass(CallFunctionNodes)
1120   Перебор — for (UK2Node_CallFunction* CallFunctionNode : CallFunctionNodes)
1135     Объявляет — const FName FunctionName = CallFunctionNode->GetFunctionName();
1136     Объявляет — const bool bMatchesAnimationFunctionName = ( FunctionName == GET_FUNCTION_NAME_CHECKED(UUMGSequencePlayer, GetUserTag) || FunctionName == GET_FUNCTION_NAME_CHECKED(UUMGSequencePlayer, SetUserTag));
1139     Если (!bMatchesAnimationFunctionName)
1141       Переходит к следующей итерации — continue;
1144     Объявляет — UEdGraphPin* SelfPin = GetDefault<UEdGraphSchema_K2>()->FindSelfPin(*CallFunctionNode, EGPD_Input);
1145     Объявляет — const bool bMatchesAnimationClass = ( SelfPin && SelfPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && SelfPin->PinType.PinSubCategoryObject == UUMGSequencePlayer::StaticClass());
1149     Если (!bMatchesAnimationClass)
1151       Переходит к следующей итерации — continue;
1155     Вызывает CallFunctionNode->FunctionReference.SetExternalMember( FunctionName, UWidgetAnimationHandleFunctionLibrary::StaticClass())
1160     Объявляет — UEdGraphPin* TargetPin = CallFunctionNode->FindPin(TEXT("Target"));
1161     Если (SelfPin && !SelfPin->LinkedTo.IsEmpty() && !TargetPin)
1163       Записывает в SelfPin->PinName значение TEXT("Target")
1164       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1165         Записывает в SelfPin->PinFriendlyName значение FText()
```

<a id="sym-1110925"></a>

## UWidgetBlueprint::PostDuplicate

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1172 · function

```
void UWidgetBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1172–1186

```
1174 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1176 Если ( !bDuplicatingReadOnly )
1181   Перебор — for ( FDelegateEditorBinding& Binding : Bindings )
1183     Вызывает Binding.SourcePath.Rebase(this)
```

<a id="sym-1110926"></a>

## UWidgetBlueprint::GetBlueprintClass

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1188 · function

```
UClass * UWidgetBlueprint::GetBlueprintClass() const
```

Возвращает результат UWidgetBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает UWidgetBlueprintGeneratedClass::StaticClass()
```

<a id="sym-1110927"></a>

## UWidgetBlueprint::AllowsDynamicBinding

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1193 · function

```
bool UWidgetBlueprint::AllowsDynamicBinding() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1193–1196

```
1195 Возвращает true
```

<a id="sym-1110928"></a>

## UWidgetBlueprint::SupportsInputEvents

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1198 · function

```
bool UWidgetBlueprint::SupportsInputEvents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1198–1201

```
1200 Возвращает true
```

<a id="sym-1110929"></a>

## UWidgetBlueprint::GatherDependencies

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1203 · function

```
void UWidgetBlueprint::GatherDependencies(TSet<TWeakObjectPtr<UBlueprint>> & InDependencies) const
```

AST · строки 1203–1222

```
1205 Вызывает Super::GatherDependencies(InDependencies)
1207 Если ( WidgetTree )
1209   Вызывает WidgetTree->ForEachWidget([&] (UWidget* Widget) { if ( UBlueprint* WidgetBlueprint = UBlueprint::GetBlueprintFromClass(Widget->GetClass()) ) { bool bWasAlreadyInSet; InDependencies.Add(WidgetBlueprint, &bWasAlreadyInSet); if ( !bWasAlreadyInSet ) { WidgetBlueprint->GatherDependencies(InDependencies); } } })
```

<a id="sym-1110930"></a>

## UWidgetBlueprint::GatherDependencies::__anon72a083ce0902

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1209 · function

```
UWidgetBlueprint::GatherDependencies::__anon72a083ce0902(UWidget* Widget)
```

Лямбда AST · строки 1209–1220

```
1209 Захват лямбды — [&]
1210 Если ( UBlueprint* WidgetBlueprint = UBlueprint::GetBlueprintFromClass(Widget->GetClass()) )
1212   Объявляет — bool bWasAlreadyInSet;
1213   Вызывает InDependencies.Add(WidgetBlueprint, &bWasAlreadyInSet)
1215   Если ( !bWasAlreadyInSet )
1217     Вызывает WidgetBlueprint->GatherDependencies(InDependencies)
```

<a id="sym-1110931"></a>

## UWidgetBlueprint::ValidateGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1224 · function

```
bool UWidgetBlueprint::ValidateGeneratedClass(const UClass * InClass)
```

AST · строки 1224–1274

```
1226 Объявляет — const UWidgetBlueprintGeneratedClass* GeneratedClass = Cast<const UWidgetBlueprintGeneratedClass>(InClass);
1227 Если ( !ensure(GeneratedClass) )
1229   Возвращает false
1231 Объявляет — const UWidgetBlueprint* Blueprint = Cast<UWidgetBlueprint>(GetBlueprintFromClass(GeneratedClass));
1232 Если ( !ensure(Blueprint) )
1234   Возвращает false
1237 Если ( !ensure(Blueprint->WidgetTree && ( Blueprint->WidgetTree->GetOuter() == Blueprint )) )
1239   Возвращает false
1241 Иначе
1243   Объявляет — TArray < UWidget* > AllWidgets;
1244   Вызывает Blueprint->WidgetTree->GetAllWidgets(AllWidgets)
1245   Перебор — for ( UWidget* Widget : AllWidgets )
1247     Если ( !ensure(Widget->GetOuter() == Blueprint->WidgetTree) )
1249       Возвращает false
1254 Объявляет — UWidgetTree* WidgetTree = GeneratedClass->GetWidgetTreeArchetype();
1256 Если ( !ensure(WidgetTree && (WidgetTree->GetOuter() == GeneratedClass )) )
1258   Возвращает false
1260 Иначе
1262   Объявляет — TArray<UWidget*> AllWidgets;
1263   Вызывает WidgetTree->GetAllWidgets(AllWidgets)
1264   Перебор — for ( UWidget* Widget : AllWidgets )
1266     Если ( !ensure(Widget->GetOuter() == WidgetTree) )
1268       Возвращает false
1273 Возвращает true
```

<a id="sym-1110932"></a>

## UWidgetBlueprint::GetCompilerForWidgetBP

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1276 · function

```
TSharedPtr<FKismetCompilerContext> UWidgetBlueprint::GetCompilerForWidgetBP(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

AST · строки 1276–1279

```
1278 Возвращает TSharedPtr<FKismetCompilerContext>(new FWidgetBlueprintCompilerContext(CastChecked<UWidgetBlueprint>(BP), InMessageLog, InCompileOptions))
```

<a id="sym-1110933"></a>

## UWidgetBlueprint::GetReparentingRules

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1281 · function

```
void UWidgetBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

AST · строки 1281–1284

```
1283 Вызывает AllowedChildrenOfClasses.Add( UUserWidget::StaticClass() )
```

<a id="sym-1110934"></a>

## UWidgetBlueprint::IsWidgetFreeFromCircularReferences

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1286 · function

```
bool UWidgetBlueprint::IsWidgetFreeFromCircularReferences(UUserWidget * UserWidget) const
```

AST · строки 1286–1335

```
1288 Если (UserWidget != nullptr)
1290   Если (UserWidget->GetClass() == GeneratedClass)
1294     Возвращает false
1296   Иначе
1296     Если (UWidgetBlueprint* GeneratedByBlueprint = Cast<UWidgetBlueprint>(UserWidget->WidgetGeneratedBy))
1299       Если (GeneratedByBlueprint->WidgetTree && GeneratedByBlueprint->WidgetTree->RootWidget)
1301         Объявляет — TArray<UWidget*> ChildWidgets;
1302         Вызывает GeneratedByBlueprint->WidgetTree->GetAllWidgets(ChildWidgets)
1303         Перебор — for (UWidget* ChildWidget : ChildWidgets)
1305           Если (UWidgetBlueprint* ChildGeneratedBlueprint = Cast<UWidgetBlueprint>(ChildWidget->WidgetGeneratedBy))
1307             Если (this == ChildGeneratedBlueprint)
1309               Возвращает false
1315     Иначе
1315       Если (UserWidget->WidgetTree)
1318         Объявляет — TArray<UWidget*> ChildWidgets;
1319         Вызывает UserWidget->WidgetTree->GetAllWidgets(ChildWidgets)
1321         Перебор — for (UWidget* Widget : ChildWidgets)
1323           Если (Cast<UUserWidget>(Widget) != nullptr)
1325             Если ( !IsWidgetFreeFromCircularReferences(Cast<UUserWidget>(Widget)) )
1327               Возвращает false
1334 Возвращает true
```

<a id="sym-1110935"></a>

## UE::UMG::Private::HasCircularReferences

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1339 · function

```
bool UE::UMG::Private::HasCircularReferences(const UClass * CurrentClass,TArray<const UClass *,TInlineAllocator<32>> DiscoveredBlueprint,UWidget * & OutResult)
```

AST · строки 1339–1377

```
1341 Если (DiscoveredBlueprint.ContainsByPredicate([CurrentClass](const UClass* Other) { return CurrentClass->IsChildOf(Other); }))
1343   Возвращает true
1345 Вызывает DiscoveredBlueprint.Add(CurrentClass)
1347 Если (const UWidgetBlueprintGeneratedClass* CurrentWidgetClass = Cast<const UWidgetBlueprintGeneratedClass>(CurrentClass))
1349   Объявляет — TArray<UWidget*> AllWidgets;
1350   Если (const UWidgetBlueprint* WidgetBP = Cast<const UWidgetBlueprint>(CurrentWidgetClass->ClassGeneratedBy))
1352     Если (WidgetBP->WidgetTree)
1354       Вызывает WidgetBP->WidgetTree->GetAllWidgets(AllWidgets)
1357   Иначе
1357     Если (UWidgetTree* CurrentWidgetTree = CurrentWidgetClass->GetWidgetTreeArchetype())
1359       Вызывает CurrentWidgetTree->GetAllWidgets(AllWidgets)
1363   Перебор — for (UWidget* Widget : AllWidgets)
1365     Если (UUserWidget* UserWidget = Cast<UUserWidget>(Widget))
1367       Если (HasCircularReferences(UserWidget->GetClass(), DiscoveredBlueprint, OutResult))
1369         Записывает в OutResult значение Widget
1370         Возвращает true
1376 Возвращает false
```

<a id="sym-1110936"></a>

## UE::UMG::Private::HasCircularReferences::__anon72a083ce0a02

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1341 · function

```
UE::UMG::Private::HasCircularReferences::__anon72a083ce0a02(const UClass* Other)
```

Лямбда AST · строки 1341–1341

```
1341 Захват лямбды — [CurrentClass]
1341 Возвращает CurrentClass->IsChildOf(Other)
```

<a id="sym-1110937"></a>

## UE::UMG::Private::GetGeneratedWidgetBlueprintFromClass

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1379 · function

```
const UWidgetBlueprint * UE::UMG::Private::GetGeneratedWidgetBlueprintFromClass(const UClass * CurrentClass)
```

AST · строки 1379–1386

```
1381 Если (const UWidgetBlueprintGeneratedClass* GeneratedClass = Cast<const UWidgetBlueprintGeneratedClass>(CurrentClass))
1383   Возвращает Cast<const UWidgetBlueprint>(GeneratedClass->ClassGeneratedBy)
1385 Возвращает nullptr
```

<a id="sym-1110938"></a>

## UE::UMG::Private::TryBuildSetNameForWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1388 · function

```
bool UE::UMG::Private::TryBuildSetNameForWidgets(const UClass * CurrentClass,TSet<FName> & InOutWidgetNames,TSet<UWidget * > & InOutConflictingWidgets)
```

AST · строки 1388–1417

```
1390 Если (const UWidgetBlueprint* WidgetBP = GetGeneratedWidgetBlueprintFromClass(CurrentClass))
1393   Если (WidgetBP->WidgetTree->RootWidget == nullptr)
1395     Если (!TryBuildSetNameForWidgets(WidgetBP->ParentClass, InOutWidgetNames, InOutConflictingWidgets))
1397       Возвращает false
1401   Если (WidgetBP->WidgetTree)
1403     Вызывает WidgetBP->WidgetTree->ForEachWidget([&InOutWidgetNames,&InOutConflictingWidgets](UWidget* Widget) { FName WidgetName = Widget->GetFName(); if (InOutWidgetNames.Contains(WidgetName)) { InOutConflictingWidgets.Add(Widget); } else { InOutWidgetNames.Add(Widget->GetFName()); } })
1416 Возвращает InOutConflictingWidgets.IsEmpty()
```

<a id="sym-1110939"></a>

## UE::UMG::Private::TryBuildSetNameForWidgets::__anon72a083ce0b02

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1403 · function

```
UE::UMG::Private::TryBuildSetNameForWidgets::__anon72a083ce0b02(UWidget* Widget)
```

Лямбда AST · строки 1403–1413

```
1403 Захват лямбды — [&InOutWidgetNames,&InOutConflictingWidgets]
1404 Объявляет — FName WidgetName = Widget->GetFName();
1405 Если (InOutWidgetNames.Contains(WidgetName))
1407   Вызывает InOutConflictingWidgets.Add(Widget)
1409 Иначе
1411   Вызывает InOutWidgetNames.Add(Widget->GetFName())
```

<a id="sym-1110940"></a>

## UWidgetBlueprint::HasCircularReferences

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1421 · function

```
TValueOrError<void,UWidget * > UWidgetBlueprint::HasCircularReferences() const
```

AST · строки 1421–1433

```
1423 Если (GeneratedClass)
1425   Объявляет — TArray<const UClass*, TInlineAllocator<32>> DiscoveredBlueprint;
1426   Объявляет — UWidget* Result = nullptr;
1427   Если (UE::UMG::Private::HasCircularReferences(GeneratedClass, DiscoveredBlueprint, Result))
1429     Возвращает MakeError(Result)
1432 Возвращает MakeValue()
```

<a id="sym-1110941"></a>

## UWidgetBlueprint::HasConflictingWidgetNamesFromInheritance

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1435 · function

```
TValueOrError<void,TSet<UWidget * >> UWidgetBlueprint::HasConflictingWidgetNamesFromInheritance() const
```

AST · строки 1435–1455

```
1437 Если (GeneratedClass)
1441   Если (const UWidgetBlueprint* WidgetBP = UE::UMG::Private::GetGeneratedWidgetBlueprintFromClass(GeneratedClass) )
1443     Если (Cast<const UWidgetBlueprintGeneratedClass>(WidgetBP->ParentClass) != nullptr)
1445       Объявляет — TSet<FName> WidgetNames;
1446       Объявляет — TSet<UWidget*> Result;
1447       Если (!UE::UMG::Private::TryBuildSetNameForWidgets(GeneratedClass, WidgetNames, Result))
1449         Возвращает MakeError(Result)
1454 Возвращает MakeValue()
```

<a id="sym-1110942"></a>

## UWidgetBlueprint::GetWidgetTemplatePackage

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1457 · function

```
UPackage * UWidgetBlueprint::GetWidgetTemplatePackage() const
```

Возвращает результат GetOutermost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1457–1460

```
1459 Возвращает GetOutermost()
```

<a id="sym-1110943"></a>

## HasLatentActions

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1462 · function

```
bool HasLatentActions(UEdGraph * Graph)
```

AST · строки 1462–1506

```
1464 Если (!Graph)
1466   Возвращает false
1469 Перебор — for (const UEdGraphNode* Node : Graph->Nodes)
1471   Если (const UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(Node))
1474     Объявляет — UFunction* TargetFunction = CallFunctionNode->GetTargetFunction();
1475     Если (TargetFunction && TargetFunction->HasMetaData(FBlueprintMetadata::MD_Latent))
1477       Возвращает true
1481   Иначе
1481     Если (const UK2Node_MacroInstance* MacroInstanceNode = Cast<UK2Node_MacroInstance>(Node))
1486       Если (HasLatentActions(MacroInstanceNode->GetMacroGraph()))
1488         Возвращает true
1492     Иначе
1492       Если (const UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(Node))
1497         Если (HasLatentActions(CompositeNode->BoundGraph))
1499           Возвращает true
1505 Возвращает false
```

<a id="sym-1110944"></a>

## UWidgetBlueprint::UpdateTickabilityStats

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1509 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWidgetBlueprint::UpdateTickabilityStats(bool & OutHasLatentActions,bool & OutHasAnimations,bool & OutClassRequiresNativeTick)
```

AST · строки 1509–1513

```
1511 Объявляет — bool bDummyFlag = false;
1512 Вызывает UpdateTickabilityStatsAndInputRegistration(OutHasLatentActions, OutHasAnimations, OutClassRequiresNativeTick, bDummyFlag)
```

<a id="sym-1110945"></a>

## UWidgetBlueprint::UpdateTickabilityStatsAndInputRegistration

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1516 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWidgetBlueprint::UpdateTickabilityStatsAndInputRegistration(bool & OutHasLatentActions,bool & OutHasAnimations,bool & OutClassRequiresNativeTick,bool & OutClassRequiresInputReg)
```

AST · строки 1516–1624

```
1518 Если (GeneratedClass && GeneratedClass->ClassConstructor)
1520   Объявляет — UWidgetBlueprintGeneratedClass* WidgetBPGeneratedClass = CastChecked<UWidgetBlueprintGeneratedClass>(GeneratedClass);
1521   Объявляет — UUserWidget* DefaultWidget = WidgetBPGeneratedClass->GetDefaultObject<UUserWidget>();
1523   Объявляет — TArray<UBlueprint*> BlueprintParents;
1524   Вызывает UBlueprint::GetBlueprintHierarchyFromClass(WidgetBPGeneratedClass, BlueprintParents)
1526   Объявляет — bool bHasLatentActions = false;
1527   Объявляет — bool bHasAnimations = false;
1528   Объявляет — const bool bHasScriptImplementedTick = DefaultWidget->bHasScriptImplementedTick;
1529   Объявляет — bool bParentsRequireInputReg = false;
1531   Перебор — for (UBlueprint* Blueprint : BlueprintParents)
1533     Объявляет — UWidgetBlueprint* WidgetBP = Cast<UWidgetBlueprint>(Blueprint);
1534     Если (WidgetBP)
1537       Объявляет — UWidgetBlueprintGeneratedClass* GenClass = CastChecked<UWidgetBlueprintGeneratedClass>(WidgetBP->GeneratedClass);
1538       Если (const UUserWidget* WidgetBPCDO = GenClass->GetDefaultObject<UUserWidget>())
1540         Обновляет bParentsRequireInputReg операцией |= с WidgetBPCDO->bAutomaticallyRegisterInputOnConstruction
1543       Обновляет bHasAnimations операцией |= с WidgetBP->Animations.Num() > 0
1545       Если (!bHasLatentActions)
1547         Объявляет — TArray<UEdGraph*> AllGraphs;
1548         Вызывает WidgetBP->GetAllGraphs(AllGraphs)
1550         Перебор — for (UEdGraph* Graph : AllGraphs)
1552           Если (HasLatentActions(Graph))
1554             Записывает в bHasLatentActions значение true
1561   Объявляет — UClass* NativeParent = FBlueprintEditorUtils::GetNativeParent(this);
1562   Объявляет — static const FName DisableNativeTickMetaTag("DisableNativeTick");
1563   Объявляет — const bool bClassRequiresNativeTick = !NativeParent->HasMetaData(DisableNativeTickMetaTag);
1565   Записывает в TickFrequency значение DefaultWidget->GetDesiredTickFrequency()
1566   Записывает в TickPredictionReason значение TEXT("")
1567   Записывает в TickPrediction значение EWidgetCompileTimeTickPrediction::WontTick
1568   Выбор ветви — switch (TickFrequency)
1570     Ветка EWidgetTickFrequency::Never
1571       Записывает в TickPrediction значение EWidgetCompileTimeTickPrediction::WontTick
1572       Выходит из ближайшего цикла или switch — break;
1573     Ветка EWidgetTickFrequency::Auto
1575       Объявляет — TArray<FString> Reasons;
1576       Если (bHasScriptImplementedTick)
1578         Вызывает Reasons.Add(TEXT("Script"))
1581       Если (bClassRequiresNativeTick)
1583         Вызывает Reasons.Add(TEXT("Native"))
1586       Если (bHasAnimations)
1588         Вызывает Reasons.Add(TEXT("Anim"))
1591       Если (bHasLatentActions)
1593         Вызывает Reasons.Add(TEXT("Latent"))
1596       Цикл — for (int32 ReasonIdx = 0; ReasonIdx < Reasons.Num(); ++ReasonIdx)
1598         Обновляет TickPredictionReason операцией += с Reasons[ReasonIdx]
1599         Если (ReasonIdx != Reasons.Num() - 1)
1601           Вызывает TickPredictionReason.AppendChar('|')
1605       Если (bHasScriptImplementedTick || bClassRequiresNativeTick)
1608         Записывает в TickPrediction значение EWidgetCompileTimeTickPrediction::WillTick
1610       Иначе
1610         Если (bHasAnimations || bHasLatentActions)
1613           Записывает в TickPrediction значение EWidgetCompileTimeTickPrediction::OnDemand
1616       Выходит из ближайшего цикла или switch — break;
1619   Записывает в OutHasLatentActions значение bHasLatentActions
1620   Записывает в OutHasAnimations значение bHasAnimations
1621   Записывает в OutClassRequiresNativeTick значение bClassRequiresNativeTick
1622   Записывает в OutClassRequiresInputReg значение bParentsRequireInputReg
```

<a id="sym-1110946"></a>

## UWidgetBlueprint::ArePropertyBindingsAllowed

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1626 · function

```
bool UWidgetBlueprint::ArePropertyBindingsAllowed() const
```

AST · строки 1626–1629

```
1628 Возвращает GetRelevantSettings()->CompilerOption_PropertyBindingRule(this) == EPropertyBindingPermissionLevel::Allow
```

<a id="sym-1110947"></a>

## UWidgetBlueprint::GetInheritedAvailableNamedSlots

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1631 · function

```
TArray<FName> UWidgetBlueprint::GetInheritedAvailableNamedSlots() const
```

AST · строки 1631–1639

```
1633 Если (const UWidgetBlueprintGeneratedClass* GeneratedBPClass = Cast<UWidgetBlueprintGeneratedClass>(GeneratedClass->GetSuperClass()))
1635   Возвращает GeneratedBPClass->AvailableNamedSlots
1638 Возвращает TArray<FName>()
```

<a id="sym-1110948"></a>

## UWidgetBlueprint::GetInheritedNamedSlotsWithContentInSameTree

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1641 · function

```
TSet<FName> UWidgetBlueprint::GetInheritedNamedSlotsWithContentInSameTree() const
```

AST · строки 1641–1649

```
1643 Если (const UWidgetBlueprintGeneratedClass* GeneratedBPClass = Cast<UWidgetBlueprintGeneratedClass>(GeneratedClass->GetSuperClass()))
1645   Возвращает GeneratedBPClass->NamedSlotsWithContentInSameTree
1648 Возвращает TSet<FName>()
```

<a id="sym-1110949"></a>

## UWidgetBlueprint::GetRelevantSettings

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1651 · function

```
UWidgetEditingProjectSettings * UWidgetBlueprint::GetRelevantSettings()
```

AST · строки 1651–1654

```
1653 Возвращает GetMutableDefault<UUMGEditorProjectSettings>()
```

<a id="sym-1110950"></a>

## UWidgetBlueprint::GetRelevantSettings

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1656 · function

```
const UWidgetEditingProjectSettings * UWidgetBlueprint::GetRelevantSettings() const
```

AST · строки 1656–1659

```
1658 Возвращает GetDefault<UUMGEditorProjectSettings>()
```

<a id="sym-1110951"></a>

## UWidgetBlueprint::LoadModulesRequiredForCompilation

Source/Editor/UMGEditor/Private/WidgetBlueprint.cpp, строка 1662 · function

```
void UWidgetBlueprint::LoadModulesRequiredForCompilation()
```

AST · строки 1662–1666

```
1664 Объявляет — static const FName ModuleName(TEXT("UMGEditor"));
1665 Вызывает FModuleManager::Get().LoadModule(ModuleName)
```

<a id="sym-1110952"></a>

## UE::WidgetBlueprintCompiler::Private::FindChildProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 38 · function

```
FProperty * UE::WidgetBlueprintCompiler::Private::FindChildProperty(const UStruct * Struct,const FName & PropertyName)
```

AST · строки 38–49

```
40 Цикл — for (FField* Field = Struct->ChildProperties; Field != nullptr; Field = Field->Next)
42   Если (Field->GetFName() == PropertyName)
44     Возвращает CastField<FProperty>(Field)
48 Возвращает nullptr
```

<a id="sym-1110953"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::FPopulateGeneratedVariablesContext

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 54 · function

```
FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::FPopulateGeneratedVariablesContext(FWidgetBlueprintCompilerContext & InContext)
```

Границы Ctags · строки 54–56

```
56 Пустое тело функции.
```

<a id="sym-1110954"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::AddGeneratedVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 58 · function

```
void FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::AddGeneratedVariable(FBPVariableDescription && VariableDescription) const
```

Границы Ctags · строки 58–61

```
60 Вызывает Context.AddGeneratedVariable(MoveTemp(VariableDescription))
```

<a id="sym-1110955"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::GetWidgetBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 63 · function

```
UWidgetBlueprint * FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::GetWidgetBlueprint() const
```

Возвращает результат Context.WidgetBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает Context.WidgetBlueprint()
```

<a id="sym-1110956"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::FCreateVariableContext

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 70 · function

```
FWidgetBlueprintCompilerContext::FCreateVariableContext::FCreateVariableContext(FWidgetBlueprintCompilerContext & InContext)
```

Границы Ctags · строки 70–72

```
72 Пустое тело функции.
```

<a id="sym-1110957"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 74 · function

```
FProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateVariable(const FName Name,const FEdGraphPinType & Type) const
```

Возвращает результат Context.CreateVariable с аргументами Name, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–77

```
76 Возвращает Context.CreateVariable(Name, Type)
```

<a id="sym-1110958"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 79 · function

```
FMulticastDelegateProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable(const FName Name,const FEdGraphPinType & Type) const
```

Возвращает результат Context.CreateMulticastDelegateVariable с аргументами Name, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–82

```
81 Возвращает Context.CreateMulticastDelegateVariable(Name, Type)
```

<a id="sym-1110959"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 84 · function

```
FMulticastDelegateProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable(const FName Name) const
```

Возвращает результат Context.CreateMulticastDelegateVariable с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–87

```
86 Возвращает Context.CreateMulticastDelegateVariable(Name)
```

<a id="sym-1110960"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::AddGeneratedFunctionGraph

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 89 · function

```
void FWidgetBlueprintCompilerContext::FCreateVariableContext::AddGeneratedFunctionGraph(UEdGraph * Graph) const
```

Передаёт управление Context.GeneratedFunctionGraphs.Add с аргументами Graph. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 89–92

```
91 Вызывает Context.GeneratedFunctionGraphs.Add(Graph)
```

<a id="sym-1110961"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetWidgetBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 94 · function

```
UWidgetBlueprint * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetWidgetBlueprint() const
```

Возвращает результат Context.WidgetBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–97

```
96 Возвращает Context.WidgetBlueprint()
```

<a id="sym-1110962"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetSkeletonGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 99 · function

```
UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetSkeletonGeneratedClass() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Context.NewWidgetBlueprintClass
```

<a id="sym-1110963"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 104 · function

```
UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetGeneratedClass() const
```

Границы Ctags · строки 104–107

```
106 Возвращает Context.NewWidgetBlueprintClass
```

<a id="sym-1110964"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetCompileType

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 110 · function

```
EKismetCompileType::Type FWidgetBlueprintCompilerContext::FCreateVariableContext::GetCompileType() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Context.CompileOptions.CompileType
```

<a id="sym-1110965"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::FCreateFunctionContext

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 118 · function

```
FWidgetBlueprintCompilerContext::FCreateFunctionContext::FCreateFunctionContext(FWidgetBlueprintCompilerContext & InContext)
```

Границы Ctags · строки 118–120

```
120 Пустое тело функции.
```

<a id="sym-1110966"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedFunctionGraph

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 122 · function

```
void FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedFunctionGraph(UEdGraph * Graph) const
```

Передаёт управление Context.GeneratedFunctionGraphs.Add с аргументами Graph. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 122–125

```
124 Вызывает Context.GeneratedFunctionGraphs.Add(Graph)
```

<a id="sym-1110967"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedUbergraphPage

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 127 · function

```
void FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedUbergraphPage(UEdGraph * Graph) const
```

Передаёт управление Context.GeneratedUbergraphPages.Add с аргументами Graph. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–130

```
129 Вызывает Context.GeneratedUbergraphPages.Add(Graph)
```

<a id="sym-1110968"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::GetGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 132 · function

```
UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateFunctionContext::GetGeneratedClass() const
```

Границы Ctags · строки 132–135

```
134 Возвращает Context.NewWidgetBlueprintClass
```

<a id="sym-1110969"></a>

## FWidgetBlueprintCompiler::FWidgetBlueprintCompiler

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 140 · function

```
FWidgetBlueprintCompiler::FWidgetBlueprintCompiler()
```

AST · строки 140–145

```
141 Инициализирует — : ReRegister(nullptr) , CompileCount(0)
143 Пустое тело функции.
```

<a id="sym-1110970"></a>

## FWidgetBlueprintCompiler::CanCompile

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 147 · function

```
bool FWidgetBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

AST · строки 147–150

```
149 Возвращает Cast<UWidgetBlueprint>(Blueprint) != nullptr
```

<a id="sym-1110971"></a>

## FWidgetBlueprintCompiler::PreCompile

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 153 · function

```
void FWidgetBlueprintCompiler::PreCompile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions)
```

AST · строки 153–163

```
155 Если (ReRegister == nullptr && CanCompile(Blueprint) && CompileOptions.CompileType == EKismetCompileType::Full)
159   Записывает в ReRegister значение new TComponentReregisterContext<UWidgetComponent>()
162 Операция — CompileCount++
```

<a id="sym-1110972"></a>

## FWidgetBlueprintCompiler::Compile

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 165 · function

```
void FWidgetBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

AST · строки 165–173

```
167 Если (UWidgetBlueprint* WidgetBlueprint = CastChecked<UWidgetBlueprint>(Blueprint))
169   Объявляет — FWidgetBlueprintCompilerContext Compiler(WidgetBlueprint, Results, CompileOptions);
170   Вызывает Compiler.Compile()
171   Вызывает check(Compiler.NewClass)
```

<a id="sym-1110973"></a>

## FWidgetBlueprintCompiler::PostCompile

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 175 · function

```
void FWidgetBlueprintCompiler::PostCompile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions)
```

AST · строки 175–189

```
177 Операция — CompileCount--
179 Если (CompileCount == 0 && ReRegister)
181   Операция — delete ReRegister
182   Записывает в ReRegister значение nullptr
184   Если (GIsEditor && GEditor)
186     Вызывает GEditor->RedrawAllViewports(true)
```

<a id="sym-1110974"></a>

## FWidgetBlueprintCompiler::GetBlueprintTypesForClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 191 · function

```
bool FWidgetBlueprintCompiler::GetBlueprintTypesForClass(UClass * ParentClass,UClass * & OutBlueprintClass,UClass * & OutBlueprintGeneratedClass) const
```

AST · строки 191–201

```
193 Если (ParentClass == UUserWidget::StaticClass() || ParentClass->IsChildOf(UUserWidget::StaticClass()))
195   Записывает в OutBlueprintClass значение UWidgetBlueprint::StaticClass()
196   Записывает в OutBlueprintGeneratedClass значение UWidgetBlueprintGeneratedClass::StaticClass()
197   Возвращает true
200 Возвращает false
```

<a id="sym-1110975"></a>

## FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 203 · function

```
FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext(UWidgetBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 203–213

```
204 Инициализирует — : Super(SourceSketch, InMessageLog, InCompilerOptions) , NewWidgetBlueprintClass(nullptr) , OldWidgetTree(nullptr) , WidgetSchema(nullptr)
209 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [this](UWidgetBlueprintExtension* InExtension) { InExtension->BeginCompilation(*this); })
```

<a id="sym-1110976"></a>

## FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext::__anon091ab6890102

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 210 · function

```
FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext::__anon091ab6890102(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Вызывает InExtension->BeginCompilation(*this)
```

<a id="sym-1110977"></a>

## FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 215 · function

```
FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext()
```

AST · строки 215–221

```
217 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [](UWidgetBlueprintExtension* InExtension) { InExtension->EndCompilation(); })
```

<a id="sym-1110978"></a>

## FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext::__anon091ab6890202

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 218 · function

```
FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext::__anon091ab6890202(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Вызывает InExtension->EndCompilation()
```

<a id="sym-1110979"></a>

## FWidgetBlueprintCompilerContext::CreateSchema

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 223 · function

```
UEdGraphSchema_K2 * FWidgetBlueprintCompilerContext::CreateSchema()
```

AST · строки 223–227

```
225 Записывает в WidgetSchema значение NewObject<UWidgetGraphSchema>()
226 Возвращает WidgetSchema
```

<a id="sym-1110980"></a>

## FWidgetBlueprintCompilerContext::CreateFunctionList

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 229 · function

```
void FWidgetBlueprintCompilerContext::CreateFunctionList()
```

AST · строки 229–301

```
231 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [Self = this](UWidgetBlueprintExtension* InExtension) { InExtension->CreateFunctionList(FCreateFunctionContext(*Self)); })
236 Вызывает Super::CreateFunctionList()
238 Перебор — for ( FDelegateEditorBinding& EditorBinding : WidgetBlueprint()->Bindings )
240   Если ( EditorBinding.SourcePath.IsEmpty() )
242     Объявляет — const FName PropertyName = EditorBinding.SourceProperty;
244     Объявляет — FProperty* Property = FindFProperty<FProperty>(Blueprint->SkeletonGeneratedClass, PropertyName);
245     Если ( Property )
248       Объявляет — FString FunctionName = FString(TEXT("__Get")) + PropertyName.ToString();
249       Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, FunctionName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
252       Записывает в EditorBinding.FunctionName значение FunctionGraph->GetFName()
254       Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(FunctionGraph->GetSchema());
256       Вызывает Schema->CreateDefaultNodesForGraph(*FunctionGraph)
258       Вызывает K2Schema->MarkFunctionEntryAsEditable(FunctionGraph, true)
261       Объявляет — FGraphNodeCreator<UK2Node_FunctionEntry> FunctionEntryCreator(*FunctionGraph);
262       Объявляет — UK2Node_FunctionEntry* EntryNode = FunctionEntryCreator.CreateNode();
263       Вызывает EntryNode->FunctionReference.SetSelfMember(FunctionGraph->GetFName())
264       Вызывает FunctionEntryCreator.Finalize()
266       Объявляет — FGraphNodeCreator<UK2Node_FunctionResult> FunctionReturnCreator(*FunctionGraph);
267       Объявляет — UK2Node_FunctionResult* ReturnNode = FunctionReturnCreator.CreateNode();
268       Вызывает ReturnNode->FunctionReference.SetSelfMember(FunctionGraph->GetFName())
269       Записывает в ReturnNode->NodePosX значение EntryNode->NodePosX + EntryNode->NodeWidth + 256
270       Записывает в ReturnNode->NodePosY значение EntryNode->NodePosY
271       Вызывает FunctionReturnCreator.Finalize()
273       Объявляет — FEdGraphPinType PinType;
274       Вызывает K2Schema->ConvertPropertyToPinType(Property, /*out*/ PinType)
276       Объявляет — UEdGraphPin* ReturnPin = ReturnNode->CreateUserDefinedPin(TEXT("ReturnValue"), PinType, EGPD_Input);
279       Объявляет — UEdGraphPin* EntryNodeExec = K2Schema->FindExecutionPin(*EntryNode, EGPD_Output);
280       Объявляет — UEdGraphPin* ResultNodeExec = K2Schema->FindExecutionPin(*ReturnNode, EGPD_Input);
281       Вызывает EntryNodeExec->MakeLinkTo(ResultNodeExec)
283       Объявляет — FGraphNodeCreator<UK2Node_VariableGet> MemberGetCreator(*FunctionGraph);
284       Объявляет — UK2Node_VariableGet* VarNode = MemberGetCreator.CreateNode();
285       Вызывает VarNode->VariableReference.SetSelfMember(PropertyName)
286       Вызывает MemberGetCreator.Finalize()
288       Вызывает ReturnPin->MakeLinkTo(VarNode->GetValuePin())
291       Объявляет — int32 ExtraFunctionFlags = ( FUNC_Private | FUNC_Const );
292       Вызывает K2Schema->AddExtraFunctionFlags(FunctionGraph, ExtraFunctionFlags)
296       Вызывает ProcessOneFunctionGraph(FunctionGraph, true)
```

<a id="sym-1110981"></a>

## FWidgetBlueprintCompilerContext::CreateFunctionList::__anon091ab6890302

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 232 · function

```
FWidgetBlueprintCompilerContext::CreateFunctionList::__anon091ab6890302(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [Self = this]
233 Вызывает InExtension->CreateFunctionList(FCreateFunctionContext(*Self))
```

<a id="sym-1110982"></a>

## FCullTemplateObjectsHelper::FCullTemplateObjectsHelper

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 308 · function

```
FCullTemplateObjectsHelper::FCullTemplateObjectsHelper(const TArray<TOBJ * > & InComponentTemplates)
```

AST · строки 308–310

```
309 Инициализирует — : Templates(InComponentTemplates)
310 Пустое тело функции.
```

<a id="sym-1110983"></a>

## FCullTemplateObjectsHelper::operator ()

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 312 · function

```
bool FCullTemplateObjectsHelper::operator ()(const UObject * const RemovalCandidate) const
```

AST · строки 312–315

```
314 Возвращает ( NULL != Templates.FindByKey(RemovalCandidate) )
```

<a id="sym-1110984"></a>

## FWidgetBlueprintCompilerContext::CleanAndSanitizeClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 319 · function

```
void FWidgetBlueprintCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOutOldCDO)
```

AST · строки 319–461

```
321 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
323 Объявляет — const bool bRecompilingOnLoad = Blueprint->bIsRegeneratingOnLoad;
324 Объявляет — auto RenameObjectToTransientPackage = [bRecompilingOnLoad](UObject* ObjectToRename, const FName BaseName, bool bClearFlags) { ObjectToRename->SetFlags(RF_Transient); if (bClearFlags) { ObjectToRename->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject); } // Rename will remove the renamed object's linker when moving to a new package so invalidate the export beforehand FLinkerLoad::InvalidateExport(ObjectToRename); const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty; if (BaseName.IsNone()) { ObjectToRename->Rename(nullptr, GetTransientPackage(), RenFlags); } else { FName TransientArchetypeName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), BaseName); ObjectToRename->Rename(*TransientArchetypeName.ToString(), GetTransientPackage(), RenFlags); } };
349 Если ( !Blueprint->bIsRegeneratingOnLoad && bIsFullCompile )
351   Если (UWidgetBlueprintGeneratedClass* WBC_ToClean = Cast<UWidgetBlueprintGeneratedClass>(ClassToClean))
353     Вызывает ClearGeneratedClassWidgetTree(WBC_ToClean, bRecompilingOnLoad)
359 Объявляет — TArray<UWidget*> OuterWidgets = WidgetBP->GetAllSourceWidgets();
360 Объявляет — TArray<UWidget*> TreeWidgets;
361 Если (WidgetBP->WidgetTree)
363   Вызывает WidgetBP->WidgetTree->GetAllWidgets(TreeWidgets)
366 Объявляет — FMemMark Mark(FMemStack::Get());
367 Объявляет — TArray<UWidget*, TMemStackAllocator<>> WidgetsToRemove;
368 Вызывает WidgetsToRemove.Reserve(OuterWidgets.Num())
370 Операция — struct FNameSlotInfo { TScriptInterface<INamedSlotInterface> NamedSlotHost; FName SlotName; }
375 Объявляет — TMap<UWidget*, FNameSlotInfo> WidgetToNamedSlotInfo;
376 Вызывает WidgetToNamedSlotInfo.Reserve(OuterWidgets.Num())
378 Перебор — for (UWidget* OuterWidget : OuterWidgets)
380   Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = TScriptInterface<INamedSlotInterface>(OuterWidget))
382     Объявляет — TArray<FName> SlotNames;
383     Вызывает NamedSlotHost->GetSlotNames(SlotNames)
384     Перебор — for (FName SlotName : SlotNames)
386       Если (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName))
388         Объявляет — FNameSlotInfo Info = { NamedSlotHost, SlotName };
389         Вызывает WidgetToNamedSlotInfo.Add(SlotContent, Info)
394   Если (!TreeWidgets.Contains(OuterWidget))
396     Вызывает WidgetsToRemove.Push(OuterWidget)
400 Если (WidgetsToRemove.Num() != 0)
402   Если (WidgetBP->WidgetTree->RootWidget == nullptr)
404     Вызывает MessageLog.Note(*LOCTEXT("RootWidgetEmpty", "There is no valid Widgets in this Widget Hierarchy.").ToString())
406   Иначе
408     Вызывает MessageLog.Note(*FText::Format(LOCTEXT("RootWidgetNamedMessage", "Some Widgets will be removed since they are not part of the Widget Hierarchy. Root Widget is  '{0}'."), FText::FromName(WidgetBP->WidgetTree->RootWidget->GetFName())).ToString())
412   Перебор — for (const UWidget* WidgetToClean : WidgetsToRemove)
414     Если (UPanelWidget* Parent = WidgetToClean->GetParent())
416       Вызывает MessageLog.Note(*FText::Format(LOCTEXT("UnusedWidgetFoundAndRemovedWithParent", "Removing unused widget '{0}' (Parent: '{1}')."), FText::FromName(WidgetToClean->GetFName()), FText::FromName(Parent->GetFName())).ToString())
418     Иначе
418       Если (const FNameSlotInfo* Info = WidgetToNamedSlotInfo.Find(WidgetToClean))
420         Объявляет — UObject* NamedSlotWidget = Info->NamedSlotHost.GetObject();
421         Если (ensure(NamedSlotWidget))
423           Вызывает MessageLog.Note(*FText::Format(LOCTEXT("UnusedWidgetFoundAndRemovedWithNamedSlot", "Removing unused widget '{0}' (Named Slot '{1} in '{2}')."), FText::FromName(WidgetToClean->GetFName()), FText::FromName(Info->SlotName), FText::FromName(NamedSlotWidget->GetFName())).ToString())
426       Иначе
428         Вызывает MessageLog.Note(*FText::Format(LOCTEXT("UnusedWidgetFoundAndRemoved", "Removing unused widget '{0}'."), FText::FromName(WidgetToClean->GetFName())).ToString())
433   Перебор — for (UWidget* WidgetToClean : WidgetsToRemove)
435     Объявляет — FString TransientCDOString = FString::Printf(TEXT("TRASH_%s"), *WidgetToClean->GetName());
436     Вызывает RenameObjectToTransientPackage(WidgetToClean, *TransientCDOString, true)
441 Вызывает Super::CleanAndSanitizeClass(ClassToClean, InOutOldCDO)
444 Вызывает check(ClassToClean == NewClass && NewWidgetBlueprintClass == NewClass)
446 Перебор — for (UWidgetAnimation* Animation : NewWidgetBlueprintClass->Animations)
448   Вызывает RenameObjectToTransientPackage(Animation, FName(), false)
450 Вызывает NewWidgetBlueprintClass->Animations.Empty()
451 Вызывает NewWidgetBlueprintClass->Bindings.Empty()
452 Вызывает NewWidgetBlueprintClass->Extensions.Empty()
454 Если (UWidgetBlueprintGeneratedClass* WidgetClassToClean = Cast<UWidgetBlueprintGeneratedClass>(ClassToClean))
456   Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [WidgetClassToClean, InOutOldCDO](UWidgetBlueprintExtension* InExtension) { InExtension->CleanAndSanitizeClass(WidgetClassToClean, InOutOldCDO); })
```

<a id="sym-1110985"></a>

## FWidgetBlueprintCompilerContext::CleanAndSanitizeClass::__anon091ab6890402

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 325 · function

```
FWidgetBlueprintCompilerContext::CleanAndSanitizeClass::__anon091ab6890402(UObject* ObjectToRename, const FName BaseName, bool bClearFlags)
```

Лямбда AST · строки 325–347

```
324 Захват лямбды — [bRecompilingOnLoad]
326 Вызывает ObjectToRename->SetFlags(RF_Transient)
328 Если (bClearFlags)
330   Вызывает ObjectToRename->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject)
334 Вызывает FLinkerLoad::InvalidateExport(ObjectToRename)
336 Объявляет — const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
338 Если (BaseName.IsNone())
340   Вызывает ObjectToRename->Rename(nullptr, GetTransientPackage(), RenFlags)
342 Иначе
344   Объявляет — FName TransientArchetypeName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), BaseName);
345   Вызывает ObjectToRename->Rename(*TransientArchetypeName.ToString(), GetTransientPackage(), RenFlags)
```

<a id="sym-1110986"></a>

## FWidgetBlueprintCompilerContext::CleanAndSanitizeClass::__anon091ab6890502

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 457 · function

```
FWidgetBlueprintCompilerContext::CleanAndSanitizeClass::__anon091ab6890502(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [WidgetClassToClean, InOutOldCDO]
458 Вызывает InExtension->CleanAndSanitizeClass(WidgetClassToClean, InOutOldCDO)
```

<a id="sym-1110987"></a>

## FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 463 · function

```
void FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & SubObjectsToSave,UBlueprintGeneratedClass * ClassToClean)
```

AST · строки 463–500

```
465 Вызывает Super::SaveSubObjectsFromCleanAndSanitizeClass(SubObjectsToSave, ClassToClean)
468 Вызывает check(ClassToClean == NewClass)
469 Записывает в NewWidgetBlueprintClass значение CastChecked<UWidgetBlueprintGeneratedClass>((UObject*)NewClass)
471 Записывает в OldWidgetTree значение nullptr
472 Вызывает OldWidgetAnimations.Empty()
473 Если (NewWidgetBlueprintClass)
475   Записывает в OldWidgetTree значение NewWidgetBlueprintClass->GetWidgetTreeArchetype()
476   Вызывает OldWidgetAnimations.Append(NewWidgetBlueprintClass->Animations)
479 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
483 Вызывает SubObjectsToSave.AddObject(WidgetBP->WidgetTree)
485 Если (UUserWidget* ClassDefaultWidgetToClean = Cast<UUserWidget>(ClassToClean->GetDefaultObject(false)))
490   Перебор — for (FNamedSlotBinding& CDONamedSlotBinding : ClassDefaultWidgetToClean->NamedSlotBindings)
492     Вызывает SubObjectsToSave.AddObject(CDONamedSlotBinding.Content)
496 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [&SubObjectsToSave, LocalClass = NewWidgetBlueprintClass](UWidgetBlueprintExtension* InExtension) { SubObjectsToSave.AddObjects(InExtension->SaveSubObjectsFromCleanAndSanitizeClass(LocalClass)); })
```

<a id="sym-1110988"></a>

## FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass::__anon091ab6890602

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 497 · function

```
FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass::__anon091ab6890602(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [&SubObjectsToSave, LocalClass = NewWidgetBlueprintClass]
498 Вызывает SubObjectsToSave.AddObjects(InExtension->SaveSubObjectsFromCleanAndSanitizeClass(LocalClass))
```

<a id="sym-1110989"></a>

## FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 502 · function

```
void FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint()
```

AST · строки 502–630

```
504 Вызывает Super::CreateClassVariablesFromBlueprint()
506 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
507 Если (WidgetBP == nullptr)
509   Завершает вызов без значения
512 Объявляет — UClass* ParentClass = WidgetBP->ParentClass;
516 Объявляет — TArray<UWidget*> Widgets;
517 Объявляет — UWidgetBlueprint* WidgetBPToScan = WidgetBP;
518 Цикл с условием — while (WidgetBPToScan != nullptr)
520   Записывает в Widgets значение WidgetBPToScan->GetAllSourceWidgets()
521   Если (Widgets.Num() != 0)
524     Объявляет — UWidgetBlueprint* ParentWidgetBP = WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr;
528     Если (ParentWidgetBP)
530       Объявляет — TArray<UWidget*> ParentOwnedWidgets = ParentWidgetBP->GetAllSourceWidgets();
531       Вызывает ParentOwnedWidgets.Sort([](const UWidget& Lhs, const UWidget& Rhs) { return Rhs.GetFName().LexicalLess(Lhs.GetFName()); })
533       Перебор — for (UWidget* ParentOwnedWidget : ParentOwnedWidgets)
536         Объявляет — FObjectPropertyBase* ExistingProperty = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(ParentOwnedWidget->GetFName()));
537         Если (ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetProperty(ExistingProperty) && ParentOwnedWidget->IsA(ExistingProperty->PropertyClass))
541           Вызывает ParentWidgetToBindWidgetMap.Add(ParentOwnedWidget, ExistingProperty)
546     Выходит из ближайшего цикла или switch — break;
550   Записывает в WidgetBPToScan значение WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr
556 Перебор — for ( UWidget* Widget : Widgets )
559   Объявляет — FObjectPropertyBase* ExistingProperty = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(Widget->GetFName()));
560   Если (ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetProperty(ExistingProperty) && Widget->IsA(ExistingProperty->PropertyClass))
564     Вызывает WidgetToMemberVariableMap.Add(Widget, ExistingProperty)
565     Переходит к следующей итерации — continue;
569   Перебор — for (const FBPVariableDescription& VarDesc : WidgetBP->GeneratedVariables)
571     Если (VarDesc.VarName == Widget->GetFName())
573       Объявляет — FProperty* WidgetProperty = UE::WidgetBlueprintCompiler::Private::FindChildProperty(NewClass, VarDesc.VarName);
574       Если (ensureMsgf(WidgetProperty, TEXT("The Widget Blueprint [%s] has a generated variable for the widget [%s] but we failed to find a property for it."), *WidgetBP->GetName(), *Widget->GetName()))
576         Вызывает WidgetToMemberVariableMap.Add(Widget, WidgetProperty)
579       Выходит из ближайшего цикла или switch — break;
584 Записывает в WidgetBPToScan значение WidgetBP
585 Цикл с условием — while (WidgetBPToScan != nullptr)
588   Перебор — for (UWidgetAnimation* Animation : WidgetBPToScan->Animations)
590     Объявляет — FObjectPropertyBase* ExistingProperty = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(Animation->GetFName()));
591     Если (ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(ExistingProperty) && ExistingProperty->PropertyClass->IsChildOf(UWidgetAnimation::StaticClass()))
595       Вызывает WidgetAnimToMemberVariableMap.Add(Animation, ExistingProperty)
596       Переходит к следующей итерации — continue;
600     Если (WidgetBPToScan == WidgetBP)
603       Перебор — for (const FBPVariableDescription& VarDesc : WidgetBP->GeneratedVariables)
605         Если (VarDesc.VarName == Animation->GetFName())
607           Объявляет — FProperty* AnimationProperty = UE::WidgetBlueprintCompiler::Private::FindChildProperty(NewClass, VarDesc.VarName);
608           Если (ensureMsgf(AnimationProperty, TEXT("The Widget Blueprint [%s] has a generated variable for the animation [%s] but we failed to find a property for it."), *WidgetBP->GetName(), *Animation->GetName()))
610             Вызывает WidgetAnimToMemberVariableMap.Add(Animation, AnimationProperty)
613           Выходит из ближайшего цикла или switch — break;
620   Записывает в WidgetBPToScan значение WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr
625 Объявляет — FWidgetBlueprintCompilerContext* Self = this;
626 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [Self](UWidgetBlueprintExtension* InExtension) { InExtension->CreateClassVariablesFromBlueprint(FCreateVariableContext(*Self)); })
```

<a id="sym-1110990"></a>

## FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anon091ab6890702

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 531 · function

```
FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anon091ab6890702(const UWidget& Lhs, const UWidget& Rhs)
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — []
531 Возвращает Rhs.GetFName().LexicalLess(Lhs.GetFName())
```

<a id="sym-1110991"></a>

## FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anon091ab6890802

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 627 · function

```
FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anon091ab6890802(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 627–629

```
626 Захват лямбды — [Self]
628 Вызывает InExtension->CreateClassVariablesFromBlueprint(FCreateVariableContext(*Self))
```

<a id="sym-1110992"></a>

## FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 632 · function

```
void FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

AST · строки 632–709

```
634 Вызывает FKismetCompilerContext::CopyTermDefaultsToDefaultObject(DefaultObject)
636 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
638 Объявляет — UUserWidget* DefaultWidget = CastChecked<UUserWidget>(DefaultObject);
639 Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = CastChecked<UWidgetBlueprintGeneratedClass>(DefaultObject->GetClass());
641 Объявляет — const bool bRequiresInputEvents = GetAutomaticallyRegisterInputEvents();
643 Если ( DefaultWidget )
646   Объявляет — const UFunction* ReceiveTickEvent = FKismetCompilerUtilities::FindOverriddenImplementableEvent(GET_FUNCTION_NAME_CHECKED(UUserWidget, Tick), NewWidgetBlueprintClass);
647   Если (ReceiveTickEvent)
649     Записывает в DefaultWidget->bHasScriptImplementedTick значение true
651   Иначе
653     Записывает в DefaultWidget->bHasScriptImplementedTick значение false
657   Если ( const UFunction* ReceivePaintEvent = FKismetCompilerUtilities::FindOverriddenImplementableEvent(GET_FUNCTION_NAME_CHECKED(UUserWidget, OnPaint), NewWidgetBlueprintClass) )
659     Записывает в DefaultWidget->bHasScriptImplementedPaint значение true
661   Иначе
663     Записывает в DefaultWidget->bHasScriptImplementedPaint значение false
667   Записывает в DefaultWidget->bAutomaticallyRegisterInputOnConstruction значение bRequiresInputEvents
670 Объявляет — bool bClassOrParentsHaveLatentActions = false;
671 Объявляет — bool bClassOrParentsHaveAnimations = false;
672 Объявляет — bool bClassRequiresNativeTick = false;
673 Объявляет — bool bParentRequiresInputReg = false;
675 Вызывает WidgetBP->UpdateTickabilityStatsAndInputRegistration(bClassOrParentsHaveLatentActions, bClassOrParentsHaveAnimations, bClassRequiresNativeTick, bParentRequiresInputReg)
676 Вызывает WidgetClass->SetClassRequiresNativeTick(bClassRequiresNativeTick)
679 Записывает в DefaultWidget->bAutomaticallyRegisterInputOnConstruction значение bRequiresInputEvents || bParentRequiresInputReg
682 Если (DefaultWidget->GetDesiredTickFrequency() == EWidgetTickFrequency::Never)
684   Если (bClassOrParentsHaveAnimations)
686     Вызывает MessageLog.Warning(*LOCTEXT("NonTickableButAnimationsFound", "This widget has animations but the widget is set to never tick.  These animations will not function correctly.").ToString())
689   Если (bClassOrParentsHaveLatentActions)
691     Вызывает MessageLog.Warning(*LOCTEXT("NonTickableButLatentActionsFound", "This widget has latent actions but the widget is set to never tick.  These latent actions will not function correctly.").ToString())
694   Если (bClassRequiresNativeTick)
696     Вызывает MessageLog.Warning(*LOCTEXT("NonTickableButNativeTickFound", "This widget may require a native tick but the widget is set to never tick.  Native tick will not be called.").ToString())
699   Если (DefaultWidget->bHasScriptImplementedTick)
701     Вызывает MessageLog.Warning(*LOCTEXT("NonTickableButTickFound", "This widget has a blueprint implemented Tick event but the widget is set to never tick.  This tick event will never be called.").ToString())
705 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [DefaultObject](UWidgetBlueprintExtension* InExtension) { InExtension->CopyTermDefaultsToDefaultObject(DefaultObject); })
```

<a id="sym-1110993"></a>

## FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject::__anon091ab6890902

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 706 · function

```
FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject::__anon091ab6890902(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [DefaultObject]
707 Вызывает InExtension->CopyTermDefaultsToDefaultObject(DefaultObject)
```

<a id="sym-1110994"></a>

## FWidgetBlueprintCompilerContext::SanitizeBindings

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 711 · function

```
void FWidgetBlueprintCompilerContext::SanitizeBindings(UBlueprintGeneratedClass * Class)
```

AST · строки 711–748

```
713 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
716 Перебор — for (FDelegateEditorBinding& Binding : WidgetBP->Bindings)
718   Вызывает Binding.SourcePath.Rebase(WidgetBP)
722 Объявляет — TArray<FDelegateEditorBinding> StaleBindings;
723 Перебор — for (const FDelegateEditorBinding& Binding : WidgetBP->Bindings)
725   Если (!Binding.DoesBindingTargetExist(WidgetBP))
727     Вызывает StaleBindings.Add(Binding)
732 Перебор — for (const FDelegateEditorBinding& Binding : StaleBindings)
734   Вызывает WidgetBP->Bindings.Remove(Binding)
738 Объявляет — int32 AttributeBindings = 0;
739 Перебор — for (const FDelegateEditorBinding& Binding : WidgetBP->Bindings)
741   Если (Binding.IsAttributePropertyBinding(WidgetBP))
743     Операция — AttributeBindings++
747 Записывает в WidgetBP->PropertyBindings значение AttributeBindings
```

<a id="sym-1110995"></a>

## FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 750 · function

```
void FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids()
```

AST · строки 750–821

```
752 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
756 Если (WidgetBP->WidgetVariableNameToGuidMap.IsEmpty())
758   Вызывает WidgetBP->ForEachSourceWidget([WidgetBP](UWidget* Widget) { ensureAlways(!WidgetBP->WidgetVariableNameToGuidMap.Contains(Widget->GetFName())); WidgetBP->WidgetVariableNameToGuidMap.Emplace(Widget->GetFName(), FGuid::NewDeterministicGuid(Widget->GetPathName())); })
764   Перебор — for (UWidgetAnimation* Animation : WidgetBP->Animations)
766     Если (Animation)
768       Вызывает ensureAlways(!WidgetBP->WidgetVariableNameToGuidMap.Contains(Animation->GetFName()))
769       Вызывает WidgetBP->WidgetVariableNameToGuidMap.Emplace(Animation->GetFName(), FGuid::NewDeterministicGuid(Animation->GetPathName()))
773 Иначе
778   Объявляет — TSet<FName> SeenVariableNames;
779   Вызывает WidgetBP->ForEachSourceWidget([WidgetBP, &SeenVariableNames](UWidget* Widget) { if (!ensureAlwaysMsgf(WidgetBP->WidgetVariableNameToGuidMap.Contains(Widget->GetFName()), TEXT("Widget [%s] was added but did not get a GUID"), *Widget->GetName())) { WidgetBP->WidgetVariableNameToGuidMap.Add(Widget->GetFName(), FGuid::NewGuid()); } SeenVariableNames.Add(Widget->GetFName()); })
788   Перебор — for (UWidgetAnimation* Animation : WidgetBP->Animations)
790     Если (Animation)
792       Если (!ensureAlwaysMsgf(WidgetBP->WidgetVariableNameToGuidMap.Contains(Animation->GetFName()), TEXT("Animation [%s] was added but did not get a GUID"), *Animation->GetName()))
794         Вызывает WidgetBP->WidgetVariableNameToGuidMap.Add(Animation->GetFName(), FGuid::NewGuid())
796       Вызывает SeenVariableNames.Add(Animation->GetFName())
800   Объявляет — TMap<FGuid, FName> GuidToVariableNameMap;
803   Цикл — for (auto It = WidgetBP->WidgetVariableNameToGuidMap.CreateIterator(); It; ++It)
805     Если (!ensureAlwaysMsgf(It.Value().IsValid(), TEXT("Variable [%s] has an invalid GUID"), *It.Key().ToString()))
807       Записывает в It.Value() значение FGuid::NewGuid()
810     Если (ensureAlwaysMsgf(!GuidToVariableNameMap.Contains(It.Value()), TEXT("The variables [%s] and [%s] have the same GUID, delete and recreate one of them to fix this error"), *It.Key().ToString(), *GuidToVariableNameMap[It.Value()].ToString()))
812       Вызывает GuidToVariableNameMap.Add(It.Value(), It.Key())
815     Если (!ensureAlwaysMsgf(SeenVariableNames.Contains(It.Key()), TEXT("Variable [%s] was deleted but still has a GUID referenced by WidgetBlueprint [%s]"), *It.Key().ToString(), *WidgetBP->GetName()))
817       Вызывает It.RemoveCurrent()
```

<a id="sym-1110996"></a>

## FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids::__anon091ab6890a02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 759 · function

```
FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids::__anon091ab6890a02(UWidget* Widget)
```

Лямбда AST · строки 759–762

```
758 Захват лямбды — [WidgetBP]
760 Вызывает ensureAlways(!WidgetBP->WidgetVariableNameToGuidMap.Contains(Widget->GetFName()))
761 Вызывает WidgetBP->WidgetVariableNameToGuidMap.Emplace(Widget->GetFName(), FGuid::NewDeterministicGuid(Widget->GetPathName()))
```

<a id="sym-1110997"></a>

## FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids::__anon091ab6890b02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 780 · function

```
FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids::__anon091ab6890b02(UWidget* Widget)
```

Лямбда AST · строки 780–786

```
779 Захват лямбды — [WidgetBP, &SeenVariableNames]
781 Если (!ensureAlwaysMsgf(WidgetBP->WidgetVariableNameToGuidMap.Contains(Widget->GetFName()), TEXT("Widget [%s] was added but did not get a GUID"), *Widget->GetName()))
783   Вызывает WidgetBP->WidgetVariableNameToGuidMap.Add(Widget->GetFName(), FGuid::NewGuid())
785 Вызывает SeenVariableNames.Add(Widget->GetFName())
```

<a id="sym-1110998"></a>

## FWidgetBlueprintCompilerContext::FixAbandonedWidgetTree

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 823 · function

```
void FWidgetBlueprintCompilerContext::FixAbandonedWidgetTree(UWidgetBlueprint * WidgetBP)
```

AST · строки 823–842

```
825 Объявляет — UWidgetTree* WidgetTree = WidgetBP->WidgetTree;
827 Если (ensure(WidgetTree))
829   Если (WidgetTree->GetName() != TEXT("WidgetTree"))
831     Если (UWidgetTree* AbandonedWidgetTree = static_cast<UWidgetTree*>(FindObjectWithOuter(WidgetBP, UWidgetTree::StaticClass(), TEXT("WidgetTree"))))
833       Вызывает AbandonedWidgetTree->ClearFlags(RF_DefaultSubObject)
834       Вызывает AbandonedWidgetTree->SetFlags(RF_Transient)
835       Вызывает AbandonedWidgetTree->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
838     Вызывает WidgetTree->Rename(TEXT("WidgetTree"), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
839     Вызывает WidgetTree->SetFlags(RF_DefaultSubObject)
```

<a id="sym-1110999"></a>

## FWidgetBlueprintCompilerContext::UpdateGeneratedClassWidgetTree

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 844 · function

```
void FWidgetBlueprintCompilerContext::UpdateGeneratedClassWidgetTree(UWidgetBlueprint * WidgetBP,UWidgetBlueprintGeneratedClass * BPGClass,UWidgetTree * OldWidgetTree,FCompilerResultsLog * MessageLog)
```

AST · строки 844–938

```
846 Вызывает FixAbandonedWidgetTree(WidgetBP)
849 Объявляет — TGuardValue<uint32> DisableInitializeFromWidgetTree(UUserWidget::GetInitializingFromWidgetTree(), 0);
852 Объявляет — EObjectFlags PreviousFlags = WidgetBP->WidgetTree->GetFlags();
853 Вызывает WidgetBP->WidgetTree->ClearFlags(RF_ArchetypeObject)
855 Объявляет — TMap<UObject*, UObject*> DupObjectsMap;
856 Объявляет — FObjectDuplicationParameters DupParams(WidgetBP->WidgetTree, BPGClass);
857 Записывает в DupParams.DestName значение DupParams.SourceObject->GetFName()
858 Записывает в DupParams.FlagMask значение RF_AllFlags & ~RF_DefaultSubObject
859 Обновляет DupParams.PortFlags операцией |= с PPF_DuplicateVerbatim
862 Объявляет — FUObjectSerializeContext* LinkerLoadingContext = nullptr;
863 Если (WidgetBP->bIsRegeneratingOnLoad)
865   Объявляет — FLinkerLoad* Linker = WidgetBP->GetLinker();
866   Записывает в LinkerLoadingContext значение Linker ? FUObjectThreadContext::Get().GetSerializeContext() : nullptr
867   Записывает в DupParams.bSkipPostLoad значение true
868   Записывает в DupParams.CreatedObjects значение &DupObjectsMap
871 Объявляет — UWidgetTree* NewWidgetTree = Cast<UWidgetTree>(StaticDuplicateObjectEx(DupParams));
874 Если (LinkerLoadingContext)
876   Объявляет — TArray<UObject*> DupObjects;
877   Вызывает DupObjectsMap.GenerateValueArray(DupObjects)
878   Вызывает LinkerLoadingContext->AddUniqueLoadedObjects(DupObjects)
881 Вызывает BPGClass->SetWidgetTreeArchetype(NewWidgetTree)
882 Если (OldWidgetTree)
884   Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldWidgetTree, NewWidgetTree)
886 Записывает в OldWidgetTree значение nullptr
888 Вызывает WidgetBP->WidgetTree->SetFlags(PreviousFlags)
892 Объявляет — TValueOrError<void, UWidget*> HasReference = WidgetBP->HasCircularReferences();
893 Если (HasReference.HasError())
895   Если (UWidget* FoundCircularWidget = BPGClass->GetWidgetTreeArchetype()->FindWidget(HasReference.GetError()->GetFName()))
897     Вызывает BPGClass->GetWidgetTreeArchetype()->RemoveWidget(FoundCircularWidget)
899   Если (MessageLog)
901     Вызывает MessageLog->Error(*FText::Format(LOCTEXT("WidgetTreeCircularReference", "The WidgetTree '{0}' Contains circular references. See widget '{1}'"), FText::FromString(WidgetBP->WidgetTree->GetPathName()), FText::FromString(HasReference.GetError()->GetName()) ).ToString())
910 Ветка препроцессора — #if WITH_EDITOR
911   Вызывает BPGClass->NameClashingInHierarchy.Reset()
913 Объявляет — TValueOrError<void, TSet<UWidget*>> HasConflictingWidgetNames = WidgetBP->HasConflictingWidgetNamesFromInheritance();
914 Если (HasConflictingWidgetNames.HasError())
916   Объявляет — TSet<UWidget*>& ConflictingNames = HasConflictingWidgetNames.GetError();
917   Перебор — for (UWidget* ConflictingWidget : ConflictingNames)
919     Ветка препроцессора — #if WITH_EDITOR
920       Объявляет — FName ConflictingWidgetName = ConflictingWidget->GetFName();
921       Вызывает BPGClass->NameClashingInHierarchy.Add(ConflictingWidgetName)
923     Если (UWidget* FoundConflictingWidget = BPGClass->GetWidgetTreeArchetype()->FindWidget(ConflictingWidget->GetFName()))
925       Вызывает BPGClass->GetWidgetTreeArchetype()->RemoveWidget(FoundConflictingWidget)
928     Если (MessageLog)
930       Вызывает MessageLog->Error(*FText::Format(LOCTEXT("WidgetTreeDuplicateNames", "The WidgetTree '{0}' already contains a widget named '{1}'."), FText::FromString(WidgetBP->WidgetTree->GetPathName()), FText::FromString(ConflictingWidget->GetName()) ).ToString())
```

<a id="sym-1111000"></a>

## FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 940 · function

```
void FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree(UWidgetBlueprintGeneratedClass * WBC_ToClean,bool bRecompilingOnLoad)
```

AST · строки 940–987

```
942 Объявляет — auto RenameObjectToTransientPackage = [bRecompilingOnLoad](UObject* ObjectToRename, const FName BaseName, bool bClearFlags) { ObjectToRename->SetFlags(RF_Transient); if (bClearFlags) { ObjectToRename->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject); } // Rename will remove the renamed object's linker when moving to a new package so invalidate the export beforehand FLinkerLoad::InvalidateExport(ObjectToRename); const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty; if (BaseName.IsNone()) { ObjectToRename->Rename(nullptr, GetTransientPackage(), RenFlags); } else { FName TransientArchetypeName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), BaseName); ObjectToRename->Rename(*TransientArchetypeName.ToString(), GetTransientPackage(), RenFlags); } };
967 Если (WBC_ToClean)
969   Если (UWidgetTree* OldArchetype = WBC_ToClean->GetWidgetTreeArchetype())
971     Объявляет — FString TransientArchetypeString = FString::Printf(TEXT("OLD_TEMPLATE_TREE%s"), *OldArchetype->GetName());
972     Вызывает RenameObjectToTransientPackage(OldArchetype, *TransientArchetypeString, true)
974     Объявляет — TArray<UObject*> Children;
975     Вызывает ForEachObjectWithOuter(OldArchetype, [&Children](UObject* Child) { Children.Add(Child); }, EGetObjectsFlags::None)
979     Перебор — for (UObject* Child : Children)
981       Вызывает RenameObjectToTransientPackage(Child, FName(), false)
984     Вызывает WBC_ToClean->SetWidgetTreeArchetype(nullptr)
```

