# Записи 1099001–1100000

[По модулям](README.md) · [Предыдущий том](symbols-1099.md) · [Следующий том](symbols-1101.md)

<a id="sym-1099001"></a>

## UE::Sequencer::SOutlinerView::ForceSetSelectedItems

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 221 · function

```
void UE::Sequencer::SOutlinerView::ForceSetSelectedItems(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InItems)
```

AST · строки 221–230

```
223 Вызывает Private_ClearSelection()
224 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& Item : InItems)
226   Вызывает Private_SetItemSelection(Item, true, false)
229 Вызывает Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-1099002"></a>

## UE::Sequencer::SOutlinerView::HitTestNode

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 232 · function

```
TViewModelPtr<IOutlinerExtension> UE::Sequencer::SOutlinerView::HitTestNode(float InPhysical) const
```

AST · строки 232–242

```
235 Объявляет — const int32 FoundIndex = Algo::UpperBoundBy(PhysicalNodes, InPhysical, &FCachedGeometry::PhysicalTop) - 1;
236 Если (FoundIndex >= 0)
238   Возвращает PhysicalNodes[FoundIndex].WeakItem.Pin()
241 Возвращает nullptr
```

<a id="sym-1099003"></a>

## UE::Sequencer::SOutlinerView::PhysicalToVirtual

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 244 · function

```
float UE::Sequencer::SOutlinerView::PhysicalToVirtual(float InPhysical) const
```

AST · строки 244–270

```
247 Объявляет — const int32 FoundIndex = Algo::UpperBoundBy(PhysicalNodes, InPhysical, &FCachedGeometry::PhysicalTop) - 1;
248 Если (FoundIndex >= 0)
250   Объявляет — FCachedGeometry Found = PhysicalNodes[FoundIndex];
251   Объявляет — const float FractionalHeight = (Found.PhysicalHeight != 0.f) ? (InPhysical - Found.PhysicalTop) / Found.PhysicalHeight : 0.f;
252   Возвращает Found.VirtualTop + Found.VirtualHeight * FractionalHeight
255 Если (PhysicalNodes.Num())
257   Объявляет — const FCachedGeometry& First = PhysicalNodes[0];
258   Если (InPhysical < First.PhysicalTop)
260     Возвращает First.VirtualTop + (InPhysical - First.PhysicalTop)
262   Иначе
264     Объявляет — const FCachedGeometry& Last = PhysicalNodes.Last();
265     Возвращает First.VirtualTop + (InPhysical - Last.PhysicalTop)
269 Возвращает InPhysical
```

<a id="sym-1099004"></a>

## UE::Sequencer::SOutlinerView::VirtualToPhysical

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 272 · function

```
float UE::Sequencer::SOutlinerView::VirtualToPhysical(float InVirtual) const
```

AST · строки 272–291

```
275 Объявляет — int32 FoundIndex = Algo::UpperBoundBy(PhysicalNodes, InVirtual, &FCachedGeometry::VirtualTop) - 1;
277 Если (FoundIndex >= 0)
279   Объявляет — const FCachedGeometry& Found = PhysicalNodes[FoundIndex];
280   Объявляет — const float FractionalHeight = (Found.VirtualHeight != 0.f) ? (InVirtual - Found.VirtualTop) / Found.VirtualHeight : 0.f;
281   Возвращает Found.PhysicalTop + Found.PhysicalHeight * FractionalHeight
284 Если (PhysicalNodes.Num())
286   Объявляет — const FCachedGeometry& Last = PhysicalNodes.Last();
287   Возвращает Last.PhysicalTop + (InVirtual - Last.VirtualTop)
290 Возвращает InVirtual
```

<a id="sym-1099005"></a>

## UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 293 · function

```
int32 UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup(int32 ColumnIndex,EOutlinerColumnGroup Group)
```

AST · строки 293–341

```
295 Объявляет — const int32 NumColumns = OutlinerColumns.Num();
297 Объявляет — int32 NumAdded = 0;
298 Цикл — for ( ; ColumnIndex < NumColumns; ++ColumnIndex, ++NumAdded)
300   Объявляет — const TSharedPtr<IOutlinerColumn>& Column = OutlinerColumns[ColumnIndex];
302   Объявляет — FOutlinerColumnPosition Position = Column->GetPosition();
303   Если (Position.Group != Group)
306     Выходит из ближайшего цикла или switch — break;
309   Объявляет — FName ColumnName = Column->GetColumnName();
310   Объявляет — FOutlinerColumnLayout Layout = Column->GetLayout();
313   Вызывает ColumnMetaData->Columns.Add(Layout)
317   Вызывает ColumnGenerators.Add(ColumnName, [Column, ColumnName](const FCreateOutlinerColumnParams& Params, const TSharedRef<SOutlinerViewRow>& Row){ return (Params.OutlinerExtension.IsValid() && Params.OutlinerExtension->SupportsOutlinerColumn(ColumnName) && Column->IsItemCompatibleWithColumn(Params)) ? Column->CreateColumnWidget(Params, Row) : nullptr; })
324   Если (Layout.SizeMode == EOutlinerColumnSizeMode::Fixed)
326     Вызывает HeaderRow->AddColumn( SHeaderRow::Column(ColumnName) .FixedWidth(Layout.Width) )
331   Иначе
333     Вызывает HeaderRow->AddColumn( SHeaderRow::Column(ColumnName) .FillWidth(Layout.Width) )
340 Возвращает NumAdded
```

<a id="sym-1099006"></a>

## UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup::__anon3e4184cb0202

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 317 · function

```
UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup::__anon3e4184cb0202(const FCreateOutlinerColumnParams& Params, const TSharedRef<SOutlinerViewRow>& Row)
```

Лямбда AST · строки 317–321

```
317 Захват лямбды — [Column, ColumnName]
318 Возвращает (Params.OutlinerExtension.IsValid() && Params.OutlinerExtension->SupportsOutlinerColumn(ColumnName) && Column->IsItemCompatibleWithColumn(Params)) ? Column->CreateColumnWidget(Params, Row) : nullptr
```

<a id="sym-1099007"></a>

## UE::Sequencer::SOutlinerView::InsertSeparatorColumn

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 343 · function

```
void UE::Sequencer::SOutlinerView::InsertSeparatorColumn(int32 InsertIndex,int32 SeparatorID)
```

AST · строки 343–375

```
345 Объявляет — static const FName NAME_Separator("Separator");
347 Объявляет — FOutlinerColumnLayout SeparatorLayout{ 1.f, /* Width */ FMargin(0.f), HAlign_Fill, VAlign_Fill, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::Hidden };
356 Объявляет — FName SeparatorName(NAME_Separator, SeparatorID);
359 Вызывает ColumnMetaData->Columns.Insert(SeparatorLayout, InsertIndex)
362 Вызывает ColumnGenerators.Add(SeparatorName, [](const FCreateOutlinerColumnParams&, const TSharedRef<SOutlinerViewRow>&)->TSharedPtr<SWidget> { return SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.Outliner.Separator")); } )
370 Вызывает HeaderRow->InsertColumn( SHeaderRow::Column(SeparatorName) .FixedWidth(1.f), InsertIndex )
```

<a id="sym-1099008"></a>

## UE::Sequencer::SOutlinerView::InsertSeparatorColumn::__anon3e4184cb0302

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 364 · function

```
TSharedPtr<SWidget> UE::Sequencer::SOutlinerView::InsertSeparatorColumn::__anon3e4184cb0302(const FCreateOutlinerColumnParams&, const TSharedRef<SOutlinerViewRow>&)
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — []
365 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.Outliner.Separator"))
```

<a id="sym-1099009"></a>

## UE::Sequencer::SOutlinerView::UpdateOutlinerColumns

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 377 · function

```
void UE::Sequencer::SOutlinerView::UpdateOutlinerColumns()
```

AST · строки 377–475

```
380 Вызывает Algo::SortBy(OutlinerColumns, &IOutlinerColumn::GetPosition)
383 Вызывает HeaderRow->ClearColumns()
384 Вызывает ColumnMetaData->Columns.Empty()
385 Вызывает ColumnGenerators.Empty()
389 Объявляет — int32 CurrentIndex = 0;
391 Объявляет — const int32 NumLeftGutter = CreateOutlinerColumnsForGroup(CurrentIndex, EOutlinerColumnGroup::LeftGutter);
392 Обновляет CurrentIndex операцией += с NumLeftGutter
394 Объявляет — const int32 NumToggles = CreateOutlinerColumnsForGroup(CurrentIndex, EOutlinerColumnGroup::AssetToggles);
395 Обновляет CurrentIndex операцией += с NumToggles
397 Объявляет — const int32 NumMuteSoloToggles = CreateOutlinerColumnsForGroup(CurrentIndex, EOutlinerColumnGroup::TransientToggles);
398 Обновляет CurrentIndex операцией += с NumMuteSoloToggles
400 Объявляет — const int32 NumCenter = CreateOutlinerColumnsForGroup(CurrentIndex, EOutlinerColumnGroup::Center);
401 Обновляет CurrentIndex операцией += с NumCenter
403 Объявляет — const int32 NumRightGutter = CreateOutlinerColumnsForGroup(CurrentIndex, EOutlinerColumnGroup::RightGutter);
404 Обновляет CurrentIndex операцией += с NumRightGutter
411 Объявляет — const float DefaultGroupPadding = 2.f;
412 Если (NumToggles > 0)
414   Объявляет — const int32 FirstIndex = NumLeftGutter;
415   Объявляет — const int32 LastIndex = FirstIndex + NumToggles - 1;
417   Обновляет ColumnMetaData->Columns[FirstIndex].CellPadding.Left операцией += с DefaultGroupPadding
418   Обновляет ColumnMetaData->Columns[LastIndex].CellPadding.Right операцией += с DefaultGroupPadding
421 Если (NumMuteSoloToggles > 0)
423   Объявляет — const int32 FirstIndex = NumLeftGutter + NumToggles;
424   Объявляет — const int32 LastIndex = FirstIndex + NumMuteSoloToggles - 1;
426   Обновляет ColumnMetaData->Columns[FirstIndex].CellPadding.Left операцией += с DefaultGroupPadding
427   Обновляет ColumnMetaData->Columns[LastIndex].CellPadding.Right операцией += с DefaultGroupPadding
430 Если (NumCenter > 0)
432   Объявляет — const int32 FirstIndex = NumLeftGutter + NumToggles + NumMuteSoloToggles;
433   Объявляет — const int32 LastIndex = FirstIndex + NumCenter - 1;
435   Обновляет ColumnMetaData->Columns[FirstIndex].CellPadding.Left операцией += с DefaultGroupPadding
436   Обновляет ColumnMetaData->Columns[LastIndex].CellPadding.Right операцией += с DefaultGroupPadding
444 Объявляет — int32 InsertIndex = NumLeftGutter;
445 Если (InsertIndex < ColumnMetaData->Columns.Num())
447   Объявляет — int32 NumSeparators = 0;
449   Вызывает InsertSeparatorColumn(InsertIndex++, ++NumSeparators)
451   Объявляет — auto InsertSeparatorAfterGroup = [this, &NumSeparators, &InsertIndex](const int32 InIndex) { InsertIndex += InIndex; if (InsertIndex < ColumnMetaData->Columns.Num()) { InsertSeparatorColumn(InsertIndex++, ++NumSeparators); } };
460   Если (NumToggles > 0)
462     Вызывает InsertSeparatorAfterGroup(NumToggles)
465   Если (NumMuteSoloToggles > 0)
467     Вызывает InsertSeparatorAfterGroup(NumMuteSoloToggles)
470   Если (NumCenter > 0)
472     Вызывает InsertSeparatorAfterGroup(NumCenter)
```

<a id="sym-1099010"></a>

## UE::Sequencer::SOutlinerView::UpdateOutlinerColumns::__anon3e4184cb0402

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 452 · function

```
UE::Sequencer::SOutlinerView::UpdateOutlinerColumns::__anon3e4184cb0402(const int32 InIndex)
```

Лямбда AST · строки 452–458

```
451 Захват лямбды — [this, &NumSeparators, &InsertIndex]
453 Обновляет InsertIndex операцией += с InIndex
454 Если (InsertIndex < ColumnMetaData->Columns.Num())
456   Вызывает InsertSeparatorColumn(InsertIndex++, ++NumSeparators)
```

<a id="sym-1099011"></a>

## UE::Sequencer::SOutlinerView::AddPinnedTreeView

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 477 · function

```
void UE::Sequencer::SOutlinerView::AddPinnedTreeView(TSharedPtr<SOutlinerView> PinnedTreeView)
```

AST · строки 477–481

```
479 Вызывает PinnedTreeViews.Add(PinnedTreeView)
480 Вызывает PinnedTreeView->SetPrimaryTreeView(SharedThis(this))
```

<a id="sym-1099012"></a>

## UE::Sequencer::SOutlinerView::SetOutlinerColumns

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 483 · function

```
void UE::Sequencer::SOutlinerView::SetOutlinerColumns(const TArray<TSharedPtr<IOutlinerColumn>> & InOutlinerColumns)
```

AST · строки 483–488

```
486 Записывает в OutlinerColumns значение InOutlinerColumns
487 Вызывает UpdateOutlinerColumns()
```

<a id="sym-1099013"></a>

## UE::Sequencer::SOutlinerView::OnRightMouseButtonDown

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 490 · function

```
void UE::Sequencer::SOutlinerView::OnRightMouseButtonDown(const FPointerEvent & MouseEvent)
```

AST · строки 490–494

```
492 Вызывает STreeView::OnRightMouseButtonDown(MouseEvent)
493 Записывает в bRightMouseButtonDown значение true
```

<a id="sym-1099014"></a>

## UE::Sequencer::SOutlinerView::OnRightMouseButtonUp

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 496 · function

```
void UE::Sequencer::SOutlinerView::OnRightMouseButtonUp(const FPointerEvent & MouseEvent)
```

AST · строки 496–500

```
498 Вызывает STreeView::OnRightMouseButtonUp(MouseEvent)
499 Записывает в bRightMouseButtonDown значение false
```

<a id="sym-1099015"></a>

## UE::Sequencer::SOutlinerView::OnDragOver

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 502 · function

```
FReply UE::Sequencer::SOutlinerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 502–518

```
504 Объявляет — FReply Result = STreeView::OnDragOver(MyGeometry, DragDropEvent);
506 Если (!Result.IsEventHandled())
508   Объявляет — TSharedPtr<FOutlinerViewModelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FOutlinerViewModelDragDropOp>();
509   Если (DragDropOp.IsValid())
512     Вызывает DragDropOp->ResetToDefaultToolTip()
515   Возвращает Result.Handled()
517 Возвращает Result
```

<a id="sym-1099016"></a>

## UE::Sequencer::SOutlinerView::OnDrop

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 520 · function

```
FReply UE::Sequencer::SOutlinerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 520–545

```
522 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
523 Если (!Outliner)
525   Возвращает FReply::Handled()
528 Объявляет — FReply Result = STreeView::OnDrop(MyGeometry, DragDropEvent);
530 Объявляет — TSharedPtr<FOutlinerViewModelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FOutlinerViewModelDragDropOp>();
531 Если (!Result.IsEventHandled() && DragDropOp.IsValid() && DragDropOp->GetDraggedViewModels().Num())
533   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "MoveItems", "Move items."));
535   Объявляет — TViewModelPtr<IDroppableExtension> Root = Outliner->GetRootItem().ImplicitCast();
536   Если (Root)
538     Вызывает Root->ProcessDragOperation(*DragDropOp)
541   Возвращает FReply::Handled()
544 Возвращает Result
```

<a id="sym-1099017"></a>

## UE::Sequencer::SOutlinerView::OnKeyDown

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 547 · function

```
FReply UE::Sequencer::SOutlinerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 547–738

```
549 Объявляет — const TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> ItemsSourceRef = SListView<TWeakViewModelPtr<IOutlinerExtension>>::GetItems();
551 Объявляет — auto IsSelectable = [](const TWeakViewModelPtr<IOutlinerExtension>& WeakModel) { TSharedPtr<ISelectableExtension> Selectable = WeakModel.ImplicitPin(); return !Selectable || EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::PersistentSelection); };
558 Если (ItemsSourceRef.Num() > 0 && !InKeyEvent.IsAltDown())
560   Объявляет — bool bWasHandled = false;
561   Объявляет — NullableItemType ItemNavigatedTo(nullptr);
564   Если (InKeyEvent.GetKey() == EKeys::Up)
566     Объявляет — int32 SelectionIndex = 0;
567     Если (TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::IsPtrValid(SelectorItem))
569       Записывает в SelectionIndex значение ItemsSourceRef.Find(TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::NullableItemTypeConvertToItemType(SelectorItem))
572     Операция — --SelectionIndex
574     Цикл — for (; SelectionIndex >=0; --SelectionIndex)
576       Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
578         Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
579         Выходит из ближайшего цикла или switch — break;
582     Записывает в bWasHandled значение true
584   Иначе
584     Если (InKeyEvent.GetKey() == EKeys::Down)
586       Объявляет — int32 SelectionIndex = 0;
587       Если (TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::IsPtrValid(SelectorItem))
589         Записывает в SelectionIndex значение ItemsSourceRef.Find(TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::NullableItemTypeConvertToItemType(SelectorItem))
592       Операция — ++SelectionIndex
594       Цикл — for (; SelectionIndex < ItemsSourceRef.Num(); ++SelectionIndex)
596         Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
598           Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
599           Выходит из ближайшего цикла или switch — break;
602       Записывает в bWasHandled значение true
604     Иначе
604       Если (InKeyEvent.GetKey() == EKeys::Home)
607         Цикл — for (int32 SelectionIndex = 0; SelectionIndex < ItemsSourceRef.Num(); ++SelectionIndex)
609           Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
611             Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
612             Выходит из ближайшего цикла или switch — break;
615         Записывает в bWasHandled значение true
617       Иначе
617         Если (InKeyEvent.GetKey() == EKeys::End)
620           Цикл — for (int32 SelectionIndex = ItemsSourceRef.Num() -1; SelectionIndex >=0 ; --SelectionIndex)
622             Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
624               Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
625               Выходит из ближайшего цикла или switch — break;
628           Записывает в bWasHandled значение true
630         Иначе
630           Если (InKeyEvent.GetKey() == EKeys::PageUp)
632             Объявляет — int32 SelectionIndex = 0;
633             Если (TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::IsPtrValid(SelectorItem))
635               Записывает в SelectionIndex значение ItemsSourceRef.Find(TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::NullableItemTypeConvertToItemType(SelectorItem))
638             Объявляет — int32 NumItemsInAPage = GetNumLiveWidgets();
639             Объявляет — int32 Remainder = NumItemsInAPage % GetNumItemsPerLine();
640             Обновляет NumItemsInAPage операцией -= с Remainder
642             Если (SelectionIndex >= NumItemsInAPage)
645               Записывает в SelectionIndex значение SelectionIndex - NumItemsInAPage
648               Цикл — for (; SelectionIndex >= 0; --SelectionIndex)
650                 Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
652                   Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
653                   Выходит из ближайшего цикла или switch — break;
660             Если (!ItemNavigatedTo.Pin())
662               Записывает в SelectionIndex значение 0
663               Цикл — for (; SelectionIndex < ItemsSourceRef.Num(); ++SelectionIndex)
665                 Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
667                   Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
668                   Выходит из ближайшего цикла или switch — break;
673             Записывает в bWasHandled значение true
675           Иначе
675             Если (InKeyEvent.GetKey() == EKeys::PageDown)
677               Объявляет — int32 SelectionIndex = 0;
678               Если (TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::IsPtrValid(SelectorItem))
680                 Записывает в SelectionIndex значение ItemsSourceRef.Find(TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::NullableItemTypeConvertToItemType(SelectorItem))
683               Объявляет — int32 NumItemsInAPage = GetNumLiveWidgets();
684               Объявляет — int32 Remainder = NumItemsInAPage % GetNumItemsPerLine();
685               Обновляет NumItemsInAPage операцией -= с Remainder
688               Если (SelectionIndex < ItemsSourceRef.Num() - NumItemsInAPage)
691                 Записывает в SelectionIndex значение SelectionIndex + NumItemsInAPage
693                 Цикл — for (; SelectionIndex < ItemsSourceRef.Num(); ++SelectionIndex)
695                   Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
697                     Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
698                     Выходит из ближайшего цикла или switch — break;
705               Если (!ItemNavigatedTo.Pin())
707                 Записывает в SelectionIndex значение ItemsSourceRef.Num() - 1
708                 Цикл — for (; SelectionIndex >= 0; --SelectionIndex)
710                   Если (IsSelectable(ItemsSourceRef[SelectionIndex]))
712                     Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex]
713                     Выходит из ближайшего цикла или switch — break;
717               Записывает в bWasHandled значение true
719             Иначе
719               Если (InKeyEvent.GetKey() == EKeys::SpaceBar)
722                 Возвращает FReply::Unhandled()
725   Если (TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::IsPtrValid(ItemNavigatedTo))
727     Объявляет — TWeakViewModelPtr<IOutlinerExtension> ItemToSelect(TListTypeTraits<TWeakViewModelPtr<IOutlinerExtension>>::NullableItemTypeConvertToItemType(ItemNavigatedTo));
728     Вызывает NavigationSelect(ItemToSelect, InKeyEvent)
731   Если (bWasHandled)
733     Возвращает FReply::Handled()
737 Возвращает STreeView<TWeakViewModelPtr<IOutlinerExtension>>::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1099018"></a>

## UE::Sequencer::SOutlinerView::OnKeyDown::__anon3e4184cb0502

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 552 · function

```
UE::Sequencer::SOutlinerView::OnKeyDown::__anon3e4184cb0502(const TWeakViewModelPtr<IOutlinerExtension>& WeakModel)
```

Лямбда AST · строки 552–555

```
551 Захват лямбды — []
553 Объявляет — TSharedPtr<ISelectableExtension> Selectable = WeakModel.ImplicitPin();
554 Возвращает !Selectable || EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::PersistentSelection)
```

<a id="sym-1099019"></a>

## UE::Sequencer::SOutlinerView::Private_UpdateParentHighlights

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 740 · function

```
void UE::Sequencer::SOutlinerView::Private_UpdateParentHighlights()
```

AST · строки 740–756

```
742 Вызывает this->ClearHighlightedItems()
745 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakSelectedItem : GetSelectedItems())
747   Объявляет — TViewModelPtr<IOutlinerExtension> SelectedItem = WeakSelectedItem.Pin();
748   Если (SelectedItem.IsValid())
750     Перебор — for (TViewModelPtr<IOutlinerExtension> Parent : SelectedItem.AsModel()->GetAncestorsOfType<IOutlinerExtension>())
752       Вызывает Private_SetItemHighlighted(Parent, true)
```

<a id="sym-1099020"></a>

## UE::Sequencer::SOutlinerView::Private_SetItemSelection

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 758 · function

```
void UE::Sequencer::SOutlinerView::Private_SetItemSelection(TWeakViewModelPtr<IOutlinerExtension> TheItem,bool bShouldBeSelected,bool bWasUserDirected)
```

AST · строки 758–766

```
760 Если (TSharedPtr<FOutlinerSpacer> Spacer = TheItem.ImplicitPin())
762   Завершает вызов без значения
765 Вызывает STreeView::Private_SetItemSelection( TheItem, bShouldBeSelected, bWasUserDirected )
```

<a id="sym-1099021"></a>

## UE::Sequencer::SOutlinerView::Private_ClearSelection

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 768 · function

```
void UE::Sequencer::SOutlinerView::Private_ClearSelection()
```

Передаёт управление STreeView::Private_ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает STreeView::Private_ClearSelection()
```

<a id="sym-1099022"></a>

## UE::Sequencer::SOutlinerView::Private_SelectRangeFromCurrentTo

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 773 · function

```
void UE::Sequencer::SOutlinerView::Private_SelectRangeFromCurrentTo(TWeakViewModelPtr<IOutlinerExtension> InRangeSelectionEnd)
```

Передаёт управление STreeView::Private_SelectRangeFromCurrentTo с аргументами InRangeSelectionEnd. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает STreeView::Private_SelectRangeFromCurrentTo(InRangeSelectionEnd)
```

<a id="sym-1099023"></a>

## UE::Sequencer::SOutlinerView::Private_SignalSelectionChanged

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 778 · function

```
void UE::Sequencer::SOutlinerView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 778–783

```
780 Вызывает STreeView::Private_SignalSelectionChanged(SelectInfo)
782 Вызывает UpdateModelSelectionFromView()
```

<a id="sym-1099024"></a>

## UE::Sequencer::SOutlinerView::UpdateViewSelectionFromModel

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 785 · function

```
void UE::Sequencer::SOutlinerView::UpdateViewSelectionFromModel()
```

AST · строки 785–804

```
787 Если (!Selection)
789   Завершает вызов без значения
792 Объявляет — TSharedPtr<const FOutlinerSelection> OutlinerSelection = Selection->GetOutlinerSelection();
793 Если (OutlinerSelection != nullptr)
795   Вызывает Private_ClearSelection()
797   Перебор — for (TViewModelPtr<IOutlinerExtension> SelectedItem : *OutlinerSelection)
799     Вызывает Private_SetItemSelection(SelectedItem, true, false)
802   Вызывает Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-1099025"></a>

## UE::Sequencer::SOutlinerView::UpdateModelSelectionFromView

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 806 · function

```
void UE::Sequencer::SOutlinerView::UpdateModelSelectionFromView()
```

AST · строки 806–832

```
808 Если (!Selection || Selection->IsTriggeringSelectionChangedEvents())
810   Завершает вызов без значения
813 Объявляет — TSharedPtr<FOutlinerSelection> OutlinerSelection = Selection->GetOutlinerSelection();
814 Если (OutlinerSelection == nullptr)
816   Завершает вызов без значения
819 Записывает в DelayedEventSuppressor значение Selection->SuppressEventsLongRunning()
821 Вызывает OutlinerSelection->Empty()
822 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> SelectedItem : GetSelectedItems())
824   Вызывает OutlinerSelection->Select(SelectedItem)
827 Если (bRightMouseButtonDown == false)
830   Записывает в DelayedEventSuppressor значение nullptr
```

<a id="sym-1099026"></a>

## UE::Sequencer::SOutlinerView::OnContextMenuOpening

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 834 · function

```
TSharedPtr<SWidget> UE::Sequencer::SOutlinerView::OnContextMenuOpening()
```

AST · строки 834–864

```
836 Объявляет — TSharedPtr<SWidget> ContextMenu;
839 Если (auto It = GetSelectedItems(); It.Num() > 0)
841   Объявляет — TWeakViewModelPtr<IOutlinerExtension> WeakSelectedItem = It[0];
842   Объявляет — TViewModelPtr<IOutlinerExtension> SelectedItem = WeakSelectedItem.Pin();
846   Объявляет — TViewModelPtr<ISelectableExtension> Selectable = WeakSelectedItem.ImplicitPin();
847   Объявляет — const bool bIsSelectable = !Selectable || EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::ContextMenu);
849   Если (bIsSelectable)
851     Объявляет — TSharedPtr<FEditorViewModel> EditorViewModel = GetOutlinerModel()->GetEditor();
852     Записывает в ContextMenu значение SelectedItem->CreateContextMenuWidget(EditorViewModel)
857 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
858 Если (Outliner && !ContextMenu)
860   Записывает в ContextMenu значение Outliner->CreateContextMenuWidget()
863 Возвращает ContextMenu
```

<a id="sym-1099027"></a>

## UE::Sequencer::SOutlinerView::Refresh

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 866 · function

```
void UE::Sequencer::SOutlinerView::Refresh()
```

AST · строки 866–948

```
868 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
870 Вызывает RootNodes.Reset()
871 Если (!Outliner)
873   Завершает вызов без значения
877 Объявляет — const bool bHierarchyChanged = Outliner->IsHierarchyInvalidated();
879 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakItem : Outliner->GetTopLevelItems())
881   Объявляет — TViewModelPtr<IOutlinerExtension> Extension = WeakItem.Pin();
882   Если (!Extension || Extension->IsFilteredOut())
884     Переходит к следующей итерации — continue;
888   Объявляет — bool bIsPinned = Extension->ShouldAnchorToTop();
890   Объявляет — constexpr bool bIncludeThis = true;
891   Если (!bIsPinned)
893     Перебор — for (const TViewModelPtr<IPinnableExtension>& Pinnable : Extension.AsModel()->GetAncestorsOfType<IPinnableExtension>(bIncludeThis))
895       Если (Pinnable->IsPinned())
897         Записывает в bIsPinned значение true
898         Выходит из ближайшего цикла или switch — break;
903   Если (bIsPinned == bShowPinnedNodes)
905     Вызывает RootNodes.Add(Extension)
911 Вызывает STreeView::OnExpansionChanged.Unbind()
913 Вызывает ClearExpandedItems()
915 Объявляет — FViewModelPtr RootItem = Outliner->GetRootItem();
916 Если (RootItem)
918   Перебор — for (TViewModelPtr<IOutlinerExtension> Child : RootItem->GetDescendantsOfType<IOutlinerExtension>())
920     Вызывает SetItemExpansion(Child, Child->IsExpanded())
924 Вызывает STreeView::OnExpansionChanged.BindSP(this, &SOutlinerView::OnExpansionChanged)
927 Если (bHierarchyChanged)
934   Вызывает RebuildList()
936 Иначе
941   Вызывает RequestListRefresh()
944 Перебор — for (TSharedPtr<SOutlinerView> PinnedTreeView : PinnedTreeViews)
946   Вызывает PinnedTreeView->Refresh()
```

<a id="sym-1099028"></a>

## UE::Sequencer::SOutlinerView::ScrollByDelta

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 950 · function

```
void UE::Sequencer::SOutlinerView::ScrollByDelta(float DeltaInSlateUnits)
```

AST · строки 950–953

```
952 Вызывает ScrollBy( GetCachedGeometry(), DeltaInSlateUnits, EAllowOverscroll::No )
```

<a id="sym-1099029"></a>

## UE::Sequencer::SOutlinerView::GetVirtualTop

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 955 · function

```
float UE::Sequencer::SOutlinerView::GetVirtualTop() const
```

AST · строки 955–958

```
957 Возвращает VirtualTop
```

<a id="sym-1099030"></a>

## UE::Sequencer::SOutlinerView::HandleTableViewScrolled

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 960 · function

```
void UE::Sequencer::SOutlinerView::HandleTableViewScrolled(double InScrollOffset)
```

AST · строки 960–970

```
962 Если (IsPendingRefresh())
964   Записывает в bRefreshPhysicalGeometry значение true
966 Иначе
968   Вызывает UpdatePhysicalGeometry(false)
```

<a id="sym-1099031"></a>

## UE::Sequencer::SOutlinerView::UpdatePhysicalGeometry

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 972 · function

```
void UE::Sequencer::SOutlinerView::UpdatePhysicalGeometry(bool bIsRefresh)
```

AST · строки 972–1048

```
974 Если (bIsRefresh)
978   Если (TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin())
980     Если (FViewModelPtr RootItem = Outliner->GetRootItem())
982       Вызывает IGeometryExtension::UpdateVirtualGeometry(0.f, RootItem)
987 Объявляет — const FChildren* Children = GetConstructedTableItems();
988 Объявляет — const int32 NumSlots = Children->Num();
990 Вызывает PhysicalNodes.Empty()
992 Если (NumSlots == 0)
994   Завершает вызов без значения
997 Объявляет — const float FirstLineScrollOffset = GetFirstLineScrollOffset();
998 Объявляет — float PhysicalOffset = 0.f;
1005 Объявляет — TSharedRef<SOutlinerViewRow> FirstTreeViewRow = StaticCastSharedRef<SOutlinerViewRow>(ConstCastSharedRef<SWidget>(Children->GetChildAt(0)));
1007 Записывает в PhysicalOffset значение -(FirstLineScrollOffset * FirstTreeViewRow->GetDesiredSize().Y)
1009 Если (TSharedPtr<STrackLane> FirstRowTrackLane = FirstTreeViewRow->GetTrackLane(false))
1011   Вызывает FirstRowTrackLane->PositionParentTrackLanes(FirstTreeViewRow->GetDataModel(), PhysicalOffset)
1016 Цикл — for (int32 Index = 0; Index < NumSlots; ++Index)
1018   Объявляет — TSharedRef<const SOutlinerViewRow> TreeViewRow = StaticCastSharedRef<const SOutlinerViewRow>(Children->GetChildAt(Index));
1022   Если (TSharedPtr<STrackLane> TrackLane = TreeViewRow->GetTrackLane(true))
1024     Вызывает TrackLane->SetVerticalPosition(PhysicalOffset)
1027   Объявляет — TViewModelPtr<IOutlinerExtension> DataModel = TreeViewRow->GetDataModel();
1028   Если (DataModel)
1030     Объявляет — TSharedPtr<IGeometryExtension> GeometryExtension = DataModel.ImplicitCast();
1032     Объявляет — const FVector2D TreeViewRowSize = TreeViewRow->GetDesiredSize();
1033     Объявляет — const float TreeViewRowHeight = TreeViewRowSize.Y > 0 ? TreeViewRowSize.Y : TreeViewRow->GetDesiredSize().Y;
1034     Объявляет — const FVirtualGeometry VirtualGeometry = GeometryExtension ? GeometryExtension->GetVirtualGeometry() : FVirtualGeometry();
1036     Вызывает PhysicalNodes.Add(FCachedGeometry{ DataModel, PhysicalOffset, TreeViewRowHeight, VirtualGeometry.GetTop(), VirtualGeometry.GetHeight(), VirtualGeometry.GetNestedHeight() })
1046   Обновляет PhysicalOffset операцией += с TreeViewRow->GetDesiredSize().Y
```

<a id="sym-1099032"></a>

## UE::Sequencer::ShouldExpand

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1050 · function

```
bool UE::Sequencer::ShouldExpand(const TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> & WeakSelectedItems,ETreeRecursion Recursion,TSharedPtr<FOutlinerViewModel> Outliner)
```

AST · строки 1050–1078

```
1052 Объявляет — bool bAllExpanded = true;
1053 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakItem : WeakSelectedItems)
1056   Объявляет — TViewModelPtr<IOutlinerExtension> SelectedItem = WeakItem.Pin();
1057   Если (!SelectedItem || !SelectedItem->IsExpanded())
1059     Возвращает true
1062   Если (Recursion == ETreeRecursion::Recursive)
1064     Перебор — for (const TViewModelPtr<IOutlinerExtension>& Child : SelectedItem.AsModel()->GetChildrenOfType<IOutlinerExtension>())
1066       Объявляет — FViewModelListIterator ChildChildren = Child.AsModel()->GetChildren(EViewModelListType::Outliner);
1067       Если (ChildChildren)
1069         Если (!Child->IsExpanded())
1071           Возвращает true
1077 Возвращает false
```

<a id="sym-1099033"></a>

## UE::Sequencer::SOutlinerView::ToggleExpandCollapseNodes

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1080 · function

```
void UE::Sequencer::SOutlinerView::ToggleExpandCollapseNodes(ETreeRecursion Recursion,bool bExpandAll,bool bCollapseAll)
```

AST · строки 1080–1124

```
1082 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
1083 Если (!Outliner)
1085   Завершает вызов без значения
1088 Объявляет — TArray<TWeakViewModelPtr<IOutlinerExtension>> WeakSelectedItems = GetSelectedItems();
1090 Если (WeakSelectedItems.Num() > 0 && !bExpandAll && !bCollapseAll)
1092   Объявляет — const bool bExpand = ShouldExpand(WeakSelectedItems, Recursion, Outliner);
1094   Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakItem : WeakSelectedItems)
1096     Объявляет — TViewModelPtr<IOutlinerExtension> Item = WeakItem.Pin();
1097     Если (Item)
1099       Вызывает ExpandCollapseNode(Item, bExpand, Recursion)
1103 Иначе
1103   Если (SListView<TWeakViewModelPtr<IOutlinerExtension>>::GetItems().Num() > 0)
1105     Объявляет — bool bExpand = ShouldExpand(SListView<TWeakViewModelPtr<IOutlinerExtension>>::GetItems(), Recursion, Outliner);
1107     Если (bExpandAll)
1109       Записывает в bExpand значение true
1111     Если (bCollapseAll)
1113       Записывает в bExpand значение false
1116     Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakItem : SListView<TWeakViewModelPtr<IOutlinerExtension>>::GetItems())
1118       Если (TViewModelPtr<IOutlinerExtension> Item = WeakItem.Pin())
1120         Вызывает ExpandCollapseNode(Item, bExpand, Recursion)
```

<a id="sym-1099034"></a>

## UE::Sequencer::SOutlinerView::ExpandCollapseNode

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1126 · function

```
void UE::Sequencer::SOutlinerView::ExpandCollapseNode(TViewModelPtr<IOutlinerExtension> InViewModel,bool bExpansionState,ETreeRecursion Recursion)
```

AST · строки 1126–1137

```
1128 Вызывает SetItemExpansion(InViewModel, bExpansionState)
1130 Если (Recursion == ETreeRecursion::Recursive)
1132   Перебор — for (TViewModelPtr<IOutlinerExtension> Child : InViewModel.AsModel()->GetChildrenOfType<IOutlinerExtension>())
1134     Вызывает ExpandCollapseNode(Child, bExpansionState, ETreeRecursion::Recursive)
```

<a id="sym-1099035"></a>

## UE::Sequencer::SOutlinerView::OnExpansionChanged

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1139 · function

```
void UE::Sequencer::SOutlinerView::OnExpansionChanged(TWeakViewModelPtr<IOutlinerExtension> InWeakItem,bool bIsExpanded)
```

AST · строки 1139–1171

```
1141 Объявляет — TViewModelPtr<IOutlinerExtension> SelectedItem = InWeakItem.Pin();
1142 Если (!SelectedItem)
1144   Завершает вызов без значения
1147 Вызывает SelectedItem->SetExpansion(bIsExpanded)
1150 Перебор — for (const TViewModelPtr<IOutlinerExtension>& Child : SelectedItem.AsModel()->GetChildrenOfType<IOutlinerExtension>())
1152   Если (Child->IsExpanded())
1154     Вызывает SetItemExpansion(Child, true)
1159 Объявляет — TArray<TWeakViewModelPtr<IOutlinerExtension>> WeakSelectedItems = GetSelectedItems();
1160 Если (WeakSelectedItems.Contains(InWeakItem))
1162   Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakItem : WeakSelectedItems)
1164     Объявляет — TViewModelPtr<IOutlinerExtension> Item = WeakItem.Pin();
1165     Если (Item && Item != InWeakItem)
1167       Вызывает SetItemExpansion(Item, bIsExpanded)
```

<a id="sym-1099036"></a>

## UE::Sequencer::SOutlinerView::SetItemExpansionRecursive

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1173 · function

```
void UE::Sequencer::SOutlinerView::SetItemExpansionRecursive(TWeakViewModelPtr<IOutlinerExtension> InItem,bool bIsExpanded)
```

AST · строки 1173–1179

```
1175 Если (TViewModelPtr<IOutlinerExtension> Item = InItem.Pin())
1177   Вызывает ExpandCollapseNode(Item, bIsExpanded, ETreeRecursion::Recursive)
```

<a id="sym-1099037"></a>

## UE::Sequencer::SOutlinerView::OnGetChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1181 · function

```
void UE::Sequencer::SOutlinerView::OnGetChildren(TWeakViewModelPtr<IOutlinerExtension> InParent,TArray<TWeakViewModelPtr<IOutlinerExtension>> & OutChildren) const
```

AST · строки 1181–1196

```
1183 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
1184 Объявляет — TViewModelPtr<IOutlinerExtension> DataModel = InParent.Pin();
1186 Если (Outliner && DataModel)
1188   Перебор — for (TViewModelPtr<IOutlinerExtension> Child : DataModel.AsModel()->GetChildrenOfType<IOutlinerExtension>())
1190     Если (!Child->IsFilteredOut())
1192       Вызывает OutChildren.Add(Child)
```

<a id="sym-1099038"></a>

## UE::Sequencer::SOutlinerView::FindOrCreateParentLane

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1198 · function

```
TSharedPtr<STrackLane> UE::Sequencer::SOutlinerView::FindOrCreateParentLane(TViewModelPtr<IOutlinerExtension> InDataModel)
```

AST · строки 1198–1236

```
1200 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
1201 Если (!Outliner)
1203   Возвращает nullptr
1207 Перебор — for (const TViewModelPtr<ITrackAreaExtension>& ParentTrackArea : InDataModel.AsModel()->GetAncestorsOfType<ITrackAreaExtension>())
1209   Объявляет — FTrackAreaParameters TrackAreaParameters = ParentTrackArea->GetTrackAreaParameters();
1210   Если (TrackAreaParameters.LaneType == ETrackAreaLaneType::Nested)
1213     Если (auto AncestorsIt = ParentTrackArea.AsModel()->GetAncestorsOfType<IOutlinerExtension>(true); AncestorsIt)
1215       Объявляет — const TViewModelPtr<IOutlinerExtension>& OutlinerExtItem = *AncestorsIt;
1216       Объявляет — TSharedPtr<STrackLane> TrackLane = TrackArea->FindTrackSlot(OutlinerExtItem);
1217       Если (!TrackLane)
1222         Объявляет — TSharedPtr<STrackLane> GrandparentLane = FindOrCreateParentLane(OutlinerExtItem);
1223         Записывает в TrackLane значение SNew(STrackLane, TrackArea, OutlinerExtItem, GrandparentLane, TrackAreaParameters, SharedThis(this))
1224         Вызывает TrackArea->AddTrackSlot(OutlinerExtItem, TrackLane)
1227       Возвращает TrackLane
1231     Выходит из ближайшего цикла или switch — break;
1235 Возвращает nullptr
```

<a id="sym-1099039"></a>

## UE::Sequencer::SOutlinerView::CreateTrackLanesForRow

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1238 · function

```
void UE::Sequencer::SOutlinerView::CreateTrackLanesForRow(TSharedRef<SOutlinerViewRow> InRow,TViewModelPtr<IOutlinerExtension> InDataModel)
```

AST · строки 1238–1266

```
1243 Объявляет — const bool bIncludeDataModel = true;
1244 Перебор — for (TViewModelPtr<IOutlinerExtension> CurDataModel : InDataModel.AsModel()->GetAncestorsOfType<IOutlinerExtension>(bIncludeDataModel))
1246   Если (TSharedPtr<ITrackAreaExtension> TrackAreaExtension = CurDataModel.ImplicitCast())
1248     Объявляет — FTrackAreaParameters Parameters = TrackAreaExtension->GetTrackAreaParameters();
1249     Если (Parameters.LaneType != ETrackAreaLaneType::None)
1251       Объявляет — TSharedPtr<STrackLane> TrackLane = TrackArea->FindTrackSlot(CurDataModel);
1252       Если (!TrackLane)
1255         Объявляет — TSharedPtr<STrackLane> ParentLane = FindOrCreateParentLane(CurDataModel);
1256         Записывает в TrackLane значение SNew(STrackLane, TrackArea, CurDataModel, ParentLane, Parameters, SharedThis(this))
1258         Вызывает TrackArea->AddTrackSlot(CurDataModel, TrackLane)
1260       Вызывает ensure(TrackLane)
1261       Вызывает InRow->SetTrackLane(TrackLane)
1262       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1099040"></a>

## UE::Sequencer::SOutlinerView::OnGenerateRow

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1268 · function

```
TSharedRef<ITableRow> UE::Sequencer::SOutlinerView::OnGenerateRow(TWeakViewModelPtr<IOutlinerExtension> InWeakModel,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1268–1281

```
1270 Объявляет — TSharedRef<SOutlinerViewRow> Row = SNew(SOutlinerViewRow, OwnerTable, InWeakModel) .OnDetectDrag(this, &SOutlinerView::OnDragRow) .OnGetColumnVisibility(this, &SOutlinerView::IsColumnVisible) .OnGenerateWidgetForColumn(this, &SOutlinerView::GenerateWidgetForColumn);
1276 Если (TViewModelPtr<IOutlinerExtension> ViewModel = InWeakModel.Pin())
1278   Вызывает CreateTrackLanesForRow(Row, ViewModel)
1280 Возвращает Row
```

<a id="sym-1099041"></a>

## UE::Sequencer::SOutlinerView::GenerateWidgetForColumn

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1283 · function

```
TSharedRef<SWidget> UE::Sequencer::SOutlinerView::GenerateWidgetForColumn(TViewModelPtr<IOutlinerExtension> InDataModel,const FName & ColumnId,const TSharedRef<SOutlinerViewRow> & Row) const
```

AST · строки 1283–1309

```
1285 Объявляет — TSharedPtr<FEditorViewModel> Editor = GetOutlinerModel()->GetEditor();
1286 Если (!Editor)
1288   Возвращает SNullWidget::NullWidget
1292 Объявляет — TSharedPtr<SWidget> ViewModelWidget = InDataModel->CreateOutlinerViewForColumn(FCreateOutlinerViewParams{ Row, Editor.ToSharedRef() }, ColumnId);
1293 Если (ViewModelWidget)
1295   Возвращает ViewModelWidget.ToSharedRef()
1299 Если (const FColumnGenerator* Generator = ColumnGenerators.Find(ColumnId))
1301   Объявляет — FCreateOutlinerColumnParams Params{ InDataModel, Editor };
1302   Если (TSharedPtr<SWidget> Result = (*Generator)(Params, Row))
1304     Возвращает Result.ToSharedRef()
1308 Возвращает SNullWidget::NullWidget
```

<a id="sym-1099042"></a>

## UE::Sequencer::SOutlinerView::IsColumnVisible

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerView.cpp, строка 1311 · function

```
bool UE::Sequencer::SOutlinerView::IsColumnVisible(const FName & InName) const
```

AST · строки 1311–1314

```
1313 Возвращает Algo::FindBy(OutlinerColumns, InName, &IOutlinerColumn::GetColumnName) != nullptr
```

<a id="sym-1099043"></a>

## UE::Sequencer::SOutlinerViewRow::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 18 · function

```
void UE::Sequencer::SOutlinerViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TWeakViewModelPtr<IOutlinerExtension> InWeakModel)
```

AST · строки 18–46

```
20 Записывает в WeakModel значение InWeakModel
22 Записывает в OnDetectDrag значение InArgs._OnDetectDrag
23 Записывает в OnGetColumnVisibility значение InArgs._OnGetColumnVisibility
24 Записывает в OnGenerateWidgetForColumn значение InArgs._OnGenerateWidgetForColumn
27 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = OwnerTableView->GetHeaderRow();
28 Вызывает check(HeaderRow.IsValid())
30 Записывает в SeparatorHeight значение InWeakModel.Pin()->GetOutlinerSizing().GetSeparatorHeight()
32 Вызывает STableRow::Construct( STableRow::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("Sequencer.Outliner.Row")) .OnDragDetected(this, &SOutlinerViewRow::OnDragDetected) .OnCanAcceptDrop(this, &SOutlinerViewRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SOutlinerViewRow::OnAcceptDrop) .ShowSelection(IsSelectable()) .Padding(FMargin(0.f)) .Content() [ SNew(SOutlinerViewRowPanel, HeaderRow.ToSharedRef()) .OnGenerateCellContent(this, &SOutlinerViewRow::GenerateWidgetForColumn) ], OwnerTableView)
```

<a id="sym-1099044"></a>

## UE::Sequencer::SOutlinerViewRow::~SOutlinerViewRow

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 48 · function

```
UE::Sequencer::SOutlinerViewRow::~SOutlinerViewRow()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1099045"></a>

## UE::Sequencer::SOutlinerViewRow::ConstructChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 52 · function

```
void UE::Sequencer::SOutlinerViewRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 52–60

```
54 Записывает в this->Content значение InContent
55 Операция — this->ChildSlot .Padding(InPadding) [ InContent ]
```

<a id="sym-1099046"></a>

## UE::Sequencer::SOutlinerViewRow::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 62 · function

```
void UE::Sequencer::SOutlinerViewRow::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 62–66

```
64 Объявляет — FVector2f Size = AllottedGeometry.GetLocalSize() - FVector2f(0.f, SeparatorHeight);
65 Вызывает ISequencerTreeViewRow::OnArrangeChildren(AllottedGeometry/*.MakeChild(Size, FSlateLayoutTransform())*/, ArrangedChildren)
```

<a id="sym-1099047"></a>

## UE::Sequencer::SOutlinerViewRow::OnPaint

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 68 · function

```
int32 UE::Sequencer::SOutlinerViewRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 68–92

```
70 Записывает в LayerId значение PaintBorder(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled) + 1
72 Если (SeparatorHeight > 0.f)
74   Объявляет — FVector2f Size = AllottedGeometry.GetLocalSize();
75   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry( FVector2f(Size.X, SeparatorHeight), FSlateLayoutTransform(FVector2f(0.f, Size.Y-SeparatorHeight)) ), FAppStyle::Get().GetBrush("WhiteTexture"), ESlateDrawEffect::None, FLinearColor(0.f, 0.f, 0.f, 1.f) )
88 Записывает в LayerId значение PaintSelection(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
89 Записывает в LayerId значение PaintDropIndicator(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
91 Возвращает LayerId
```

<a id="sym-1099048"></a>

## UE::Sequencer::SOutlinerViewRow::GenerateWidgetForColumn

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 94 · function

```
TSharedPtr<SWidget> UE::Sequencer::SOutlinerViewRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 94–101

```
96 Если (TViewModelPtr<IOutlinerExtension> DataModel = WeakModel.Pin())
98   Возвращает OnGenerateWidgetForColumn.Execute(DataModel, ColumnId, SharedThis(this))
100 Возвращает nullptr
```

<a id="sym-1099049"></a>

## UE::Sequencer::SOutlinerViewRow::IsColumnVisible

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 103 · function

```
bool UE::Sequencer::SOutlinerViewRow::IsColumnVisible(const FName & InColumnName) const
```

AST · строки 103–108

```
105 Возвращает OnGetColumnVisibility.IsBound() ? OnGetColumnVisibility.Execute(InColumnName) : true
```

<a id="sym-1099050"></a>

## UE::Sequencer::SOutlinerViewRow::Tick

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 110 · function

```
void UE::Sequencer::SOutlinerViewRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 110–113

```
112 Вызывает StaticCastSharedPtr<SOutlinerView>(OwnerTablePtr.Pin())->ReportChildRowGeometry(WeakModel.Pin(), AllottedGeometry)
```

<a id="sym-1099051"></a>

## UE::Sequencer::SOutlinerViewRow::IsSelectable

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 115 · function

```
bool UE::Sequencer::SOutlinerViewRow::IsSelectable() const
```

AST · строки 115–119

```
117 Объявляет — TSharedPtr<ISelectableExtension> Selectable = WeakModel.ImplicitPin();
118 Возвращает !Selectable || Selectable->IsSelectable() != ESelectionIntent::Never
```

<a id="sym-1099052"></a>

## UE::Sequencer::SOutlinerViewRow::OnDragDetected

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 121 · function

```
FReply UE::Sequencer::SOutlinerViewRow::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 121–128

```
123 Если (OnDetectDrag.IsBound())
125   Возвращает OnDetectDrag.Execute(InGeometry, InPointerEvent, SharedThis(this))
127 Возвращает FReply::Unhandled()
```

<a id="sym-1099053"></a>

## UE::Sequencer::SOutlinerViewRow::OnPaintDropIndicator

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 130 · function

```
int32 UE::Sequencer::SOutlinerViewRow::OnPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 130–149

```
133 Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InItemDropZone);
136 Объявляет — static float OffsetX = 10.0f;
137 Объявляет — FVector2D Offset(OffsetX * GetIndentLevel(), 0.f);
138 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset)), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
148 Возвращает LayerId
```

<a id="sym-1099054"></a>

## UE::Sequencer::SOutlinerViewRow::OnCanAcceptDrop

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 151 · function

```
TOptional<EItemDropZone> UE::Sequencer::SOutlinerViewRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TWeakViewModelPtr<IOutlinerExtension> InDataModel)
```

AST · строки 151–231

```
153 Объявляет — TViewModelPtr<IOutlinerExtension> ThisModel = InDataModel.Pin();
154 Если (!ThisModel)
156   Возвращает TOptional<EItemDropZone>()
158 Иначе
158   Если (InItemDropZone == EItemDropZone::BelowItem && ThisModel->IsExpanded())
163     Возвращает TOptional<EItemDropZone>()
167 Объявляет — FViewModelPtr DropModel = ThisModel;
169 Объявляет — FViewModelPtr TargetModel;
171 Объявляет — TSharedPtr<FOutlinerViewModelDragDropOp> OutlinerDragDropOp = DragDropEvent.GetOperationAs<FOutlinerViewModelDragDropOp>();
172 Если (OutlinerDragDropOp)
175   Вызывает OutlinerDragDropOp->GetTargetAndDropModel(ThisModel, InItemDropZone, DropModel, TargetModel)
177 Иначе
177   Если (InItemDropZone == EItemDropZone::AboveItem || InItemDropZone == EItemDropZone::BelowItem)
179     Записывает в TargetModel значение DropModel
180     Записывает в DropModel значение DropModel->CastParent<IOutlinerDropTargetOutlinerExtension>()
184 Если (OutlinerDragDropOp)
186   Объявляет — bool bSharedPinnedState = false;
188   Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakDraggedModel : OutlinerDragDropOp->GetDraggedViewModels())
190     Объявляет — FViewModelPtr DraggedModel = WeakDraggedModel.Pin();
191     Если (!DraggedModel)
193       Переходит к следующей итерации — continue;
195     Если (TSharedPtr<IPinnableExtension> DraggedPinnable = DraggedModel.ImplicitCast())
197       Если (TSharedPtr<IPinnableExtension> PinnableTarget = TargetModel.ImplicitCast())
199         Если (DraggedPinnable->IsPinned() == PinnableTarget->IsPinned())
201           Записывает в bSharedPinnedState значение true
202           Выходит из ближайшего цикла или switch — break;
205       Если (TSharedPtr<IPinnableExtension> PinnableDropModel = DropModel.ImplicitCast())
207         Если (DraggedPinnable->IsPinned() == PinnableDropModel->IsPinned())
209           Записывает в bSharedPinnedState значение true
210           Выходит из ближайшего цикла или switch — break;
218   Если (!bSharedPinnedState)
220     Возвращает TOptional<EItemDropZone>()
224 Объявляет — TViewModelPtr<IOutlinerDropTargetOutlinerExtension> DropTarget = DropModel.ImplicitCast();
225 Если (!DropTarget)
227   Возвращает TOptional<EItemDropZone>()
230 Возвращает DropTarget->CanAcceptDrop(TargetModel, DragDropEvent, InItemDropZone)
```

<a id="sym-1099055"></a>

## UE::Sequencer::SOutlinerViewRow::OnAcceptDrop

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 233 · function

```
FReply UE::Sequencer::SOutlinerViewRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TWeakViewModelPtr<IOutlinerExtension> InDataModel)
```

AST · строки 233–272

```
235 Объявляет — TViewModelPtr<IOutlinerExtension> ThisModel = InDataModel.Pin();
236 Если (!ThisModel)
238   Возвращает FReply::Unhandled()
240 Иначе
240   Если (InItemDropZone == EItemDropZone::BelowItem && ThisModel->IsExpanded())
245     Возвращает FReply::Unhandled()
249 Объявляет — FViewModelPtr DropModel = ThisModel;
251 Объявляет — FViewModelPtr TargetModel;
253 Если (TSharedPtr<FOutlinerViewModelDragDropOp> OutlinerDragDropOp = DragDropEvent.GetOperationAs<FOutlinerViewModelDragDropOp>())
256   Вызывает OutlinerDragDropOp->GetTargetAndDropModel(ThisModel, InItemDropZone, DropModel, TargetModel)
258 Иначе
258   Если (InItemDropZone == EItemDropZone::AboveItem || InItemDropZone == EItemDropZone::BelowItem)
260     Записывает в TargetModel значение DropModel
261     Записывает в DropModel значение DropModel->CastParent<IOutlinerDropTargetOutlinerExtension>()
264 Объявляет — TViewModelPtr<IOutlinerDropTargetOutlinerExtension> DropTarget = DropModel.ImplicitCast();
265 Если (DropTarget)
267   Вызывает DropTarget->PerformDrop(TargetModel, DragDropEvent, InItemDropZone)
268   Возвращает FReply::Handled()
271 Возвращает FReply::Unhandled()
```

<a id="sym-1099056"></a>

## UE::Sequencer::SOutlinerViewRow::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 274 · function

```
FVector2D UE::Sequencer::SOutlinerViewRow::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 274–283

```
276 Объявляет — FVector2D ReturnDesiredSize = SBorder::ComputeDesiredSize(LayoutScaleMultiplier);
277 Если (TrackLane && TrackLane->GetOutlinerItem())
280   Записывает в ReturnDesiredSize.Y значение TrackLane->GetOutlinerItem()->GetOutlinerSizing().GetTotalHeight()
282 Возвращает ReturnDesiredSize
```

<a id="sym-1099057"></a>

## UE::Sequencer::SOutlinerViewRow::GetDataModel

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 285 · function

```
TViewModelPtr<IOutlinerExtension> UE::Sequencer::SOutlinerViewRow::GetDataModel() const
```

Возвращает результат WeakModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает WeakModel.Pin()
```

<a id="sym-1099058"></a>

## UE::Sequencer::SOutlinerViewRow::OnMouseEnter

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 290 · function

```
void UE::Sequencer::SOutlinerViewRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 290–302

```
292 Объявляет — TViewModelPtr<IOutlinerExtension> DataModel = WeakModel.Pin();
293 Объявляет — TSharedPtr<FSharedViewModelData> SharedData = DataModel ? DataModel.AsModel()->GetSharedData() : nullptr;
294 Объявляет — TSharedPtr<FEditorSharedViewModelData> SharedEditorData = SharedData ? SharedData->CastThisShared<FEditorSharedViewModelData>() : nullptr;
295 Объявляет — TSharedPtr<FEditorViewModel> Editor = SharedEditorData ? SharedEditorData->GetEditor() : nullptr;
297 Если (DataModel && Editor)
299   Вызывает Editor->GetOutliner()->SetHoveredItem(DataModel)
301 Вызывает SWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1099059"></a>

## UE::Sequencer::SOutlinerViewRow::OnMouseLeave

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 304 · function

```
void UE::Sequencer::SOutlinerViewRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 304–317

```
306 Объявляет — TViewModelPtr<IOutlinerExtension> DataModel = WeakModel.Pin();
307 Объявляет — TSharedPtr<FSharedViewModelData> SharedData = DataModel ? DataModel.AsModel()->GetSharedData() : nullptr;
308 Объявляет — TSharedPtr<FEditorSharedViewModelData> SharedEditorData = SharedData ? SharedData->CastThisShared<FEditorSharedViewModelData>() : nullptr;
309 Объявляет — TSharedPtr<FEditorViewModel> Editor = SharedEditorData ? SharedEditorData->GetEditor() : nullptr;
311 Если (Editor)
313   Вызывает Editor->GetOutliner()->SetHoveredItem(nullptr)
316 Вызывает SWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1099060"></a>

## UE::Sequencer::SOutlinerViewRow::GetTrackLane

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 320 · function

```
TSharedPtr<STrackLane> UE::Sequencer::SOutlinerViewRow::GetTrackLane(bool bOnlyOwnTrackLane) const
```

AST · строки 320–334

```
322 Если (!bOnlyOwnTrackLane)
326   Возвращает TrackLane
328 Если (TrackLane && TrackLane->GetOutlinerItem() == GetDataModel())
331   Возвращает TrackLane
333 Возвращает nullptr
```

<a id="sym-1099061"></a>

## UE::Sequencer::SOutlinerViewRow::SetTrackLane

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 336 · function

```
void UE::Sequencer::SOutlinerViewRow::SetTrackLane(const TSharedPtr<STrackLane> & InTrackLane)
```

Выполняет присваивание TrackLane из InTrackLane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в TrackLane значение InTrackLane
```

<a id="sym-1099062"></a>

## UE::Sequencer::SOutlinerViewRow::GetBorder

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRow.cpp, строка 341 · function

```
const FSlateBrush * UE::Sequencer::SOutlinerViewRow::GetBorder() const
```

AST · строки 341–350

```
343 Объявляет — TSharedPtr<IOutlinerExtension> OutlinerItem = WeakModel.ImplicitPin();
344 Если (OutlinerItem && !OutlinerItem->HasBackground())
346   Возвращает nullptr
349 Возвращает STableRow::GetBorder()
```

<a id="sym-1099063"></a>

## UE::Sequencer::SOutlinerViewRowPanel::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 10 · function

```
void UE::Sequencer::SOutlinerViewRowPanel::Construct(const FArguments & InArgs,TSharedRef<SHeaderRow> InHeaderRow)
```

AST · строки 10–17

```
12 Записывает в WeakHeaderRow значение InHeaderRow
13 Записывает в GenerateCellContentEvent значение InArgs._OnGenerateCellContent
15 Вызывает InHeaderRow->OnColumnsChanged()->AddSP(this, &SOutlinerViewRowPanel::HandleColumnsUpdated)
16 Вызывает UpdateCells()
```

<a id="sym-1099064"></a>

## UE::Sequencer::SOutlinerViewRowPanel::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 19 · function

```
FVector2D UE::Sequencer::SOutlinerViewRowPanel::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 0.f, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FVector2D(0.f, 0.f)
```

<a id="sym-1099065"></a>

## UE::Sequencer::SOutlinerViewRowPanel::GetChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 24 · function

```
FChildren * UE::Sequencer::SOutlinerViewRowPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 24–27

```
26 Возвращает &Children
```

<a id="sym-1099066"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 29 · function

```
void UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 29–212

```
31 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = WeakHeaderRow.Pin();
32 Если (!HeaderRow)
34   Завершает вызов без значения
37 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRow->GetColumns();
38 Объявляет — TSharedPtr<FOutlinerHeaderRowWidgetMetaData> MetaDataEntry = HeaderRow->GetMetaData<FOutlinerHeaderRowWidgetMetaData>();
40 Вызывает check(MetaDataEntry && MetaDataEntry->Columns.Num() == Columns.Num())
42 Объявляет — const int32 NumColumns = Columns.Num();
43 Объявляет — const int32 NumSlots = Children.Num();
45 Объявляет — float RequiredFixedWidth = 0.f;
46 Объявляет — float TotalStretchCoefficient = 0.f;
48 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < NumColumns; ++ColumnIndex)
51   Объявляет — const SHeaderRow::FColumn& Column = Columns[ColumnIndex];
52   Объявляет — const FOutlinerColumnLayout& Layout = MetaDataEntry->Columns[ColumnIndex];
54   Если (Column.bIsVisible)
57     Обновляет RequiredFixedWidth операцией += с Layout.CellPadding.GetTotalSpaceAlong<Orient_Horizontal>()
59     Если (Layout.SizeMode == EOutlinerColumnSizeMode::Stretch)
61       Обновляет TotalStretchCoefficient операцией += с Layout.Width
63     Иначе
65       Обновляет RequiredFixedWidth операцией += с Layout.Width
70 Если (RequiredFixedWidth <= 0.f && TotalStretchCoefficient <= 0.f)
72   Завершает вызов без значения
75 Объявляет — const float AllottedStretchSpace = FMath::Max(0.f, AllottedGeometry.GetLocalSize().X - RequiredFixedWidth);
76 Объявляет — float HorizontalOffset = 0.f;
78 Объявляет — auto ComputeCellWidth = [AllottedStretchSpace, TotalStretchCoefficient](const SHeaderRow::FColumn& Column, const FOutlinerColumnLayout& Layout) { float CellWidth = Layout.CellPadding.Left + Layout.CellPadding.Right; if (Layout.SizeMode == EOutlinerColumnSizeMode::Stretch) { CellWidth += TotalStretchCoefficient > 0.0f ? AllottedStretchSpace * Layout.Width / TotalStretchCoefficient : 0.f; } else { CellWidth += Layout.Width; } return CellWidth; };
95 Цикл — for (int32 ColumnIndex = 0, SlotIndex = 0; ColumnIndex < NumColumns; ++ColumnIndex)
98   Объявляет — const SHeaderRow::FColumn& Column = Columns[ColumnIndex];
99   Объявляет — const FOutlinerColumnLayout& Layout = MetaDataEntry->Columns[ColumnIndex];
101   Если (!Column.bIsVisible)
103     Переходит к следующей итерации — continue;
106   Объявляет — float CellWidth = ComputeCellWidth(Column, Layout);
107   Объявляет — float PaddingEncroachment = 0.f;
110   Если (SlotIndex < NumSlots && Children[SlotIndex].ColumnId == Column.ColumnId)
112     Объявляет — const FSlot& Slot = Children[SlotIndex];
113     Объявляет — TSharedRef<SWidget> Widget = Slot.GetWidget();
115     Объявляет — EVisibility SlotVisibility = Widget->GetVisibility();
117     Объявляет — const bool bOverflowEmpty = EnumHasAnyFlags(Layout.Flags, EOutlinerColumnFlags::OverflowSubsequentEmptyCells);
118     Объявляет — const bool bForceOverflow = EnumHasAnyFlags(Layout.Flags, EOutlinerColumnFlags::OverflowOnHover) && Widget->IsHovered();
120     Если (bForceOverflow)
123       Объявляет — const float RequiredWidth = Widget->GetDesiredSize().X + Layout.CellPadding.Left + Layout.CellPadding.Right;
125       Цикл — for (int32 NextColumnIndex=ColumnIndex+1; CellWidth < RequiredWidth && NextColumnIndex < NumColumns; ++NextColumnIndex, ++ColumnIndex)
129         Объявляет — const SHeaderRow::FColumn& NextColumn = Columns[NextColumnIndex];
130         Объявляет — const FOutlinerColumnLayout& NextLayout = MetaDataEntry->Columns[NextColumnIndex];
133         Если (CellWidth + NextLayout.CellPadding.Left >= RequiredWidth)
135           Обновляет CellWidth операцией += с NextLayout.CellPadding.Left
136           Записывает в PaddingEncroachment значение NextLayout.CellPadding.Left
137           Выходит из ближайшего цикла или switch — break;
140         Обновляет CellWidth операцией += с ComputeCellWidth(NextColumn, NextLayout)
143         Если (SlotIndex+1 < NumSlots && NextColumn.ColumnId == Children[SlotIndex+1].ColumnId)
145           Операция — ++SlotIndex
150     Если (bOverflowEmpty)
153       Цикл — for (int32 NextColumnIndex=ColumnIndex+1; NextColumnIndex < NumColumns; ++NextColumnIndex, ++ColumnIndex)
157         Объявляет — const SHeaderRow::FColumn& NextColumn = Columns[NextColumnIndex];
158         Объявляет — const FOutlinerColumnLayout& NextLayout = MetaDataEntry->Columns[NextColumnIndex];
160         Если (SlotIndex+1 < NumSlots && NextColumn.ColumnId == Children[SlotIndex+1].ColumnId)
162           Объявляет — const FSlot& NextSlot = Children[SlotIndex+1];
163           Если (NextSlot.GetWidget() == SNullWidget::NullWidget || NextSlot.GetWidget()->GetVisibility() == EVisibility::Collapsed)
165             Обновляет CellWidth операцией += с ComputeCellWidth(NextColumn, NextLayout)
166             Операция — ++SlotIndex
168           Иначе
170             Выходит из ближайшего цикла или switch — break;
173         Иначе
176           Обновляет CellWidth операцией += с ComputeCellWidth(NextColumn, NextLayout)
181     Если (SlotVisibility != EVisibility::Collapsed)
184       Объявляет — FVector2f SlotSize(CellWidth, AllottedGeometry.GetLocalSize().Y);
186       Объявляет — struct { TSharedRef<SWidget> Widget; EHorizontalAlignment HAlign; EVerticalAlignment VAlign; TSharedRef<SWidget> GetWidget() const { return Widget; } EHorizontalAlignment GetHorizontalAlignment() const { return HAlign; } EVerticalAlignment GetVerticalAlignment() const { return VAlign; } } Child { Slot.GetWidget(), Layout.HAlign, Layout.VAlign };
198       Объявляет — AlignmentArrangeResult XAlignmentResult = AlignChild<Orient_Horizontal>(SlotSize.X, Child, Layout.CellPadding);
199       Объявляет — AlignmentArrangeResult YAlignmentResult = AlignChild<Orient_Vertical>(SlotSize.Y, Child, Layout.CellPadding);
201       Объявляет — FVector2f Offset(HorizontalOffset + XAlignmentResult.Offset, YAlignmentResult.Offset);
202       Объявляет — FVector2f Size(XAlignmentResult.Size, YAlignmentResult.Size);
204       Вызывает ArrangedChildren.AddWidget(SlotVisibility, AllottedGeometry.MakeChild(Slot.GetWidget(), Size, FSlateLayoutTransform(Offset)))
207     Операция — ++SlotIndex
210   Обновляет HorizontalOffset операцией += с CellWidth - PaddingEncroachment
```

<a id="sym-1099067"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30102

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 79 · function

```
UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30102(const SHeaderRow::FColumn& Column, const FOutlinerColumnLayout& Layout)
```

Лямбда AST · строки 79–92

```
78 Захват лямбды — [AllottedStretchSpace, TotalStretchCoefficient]
80 Объявляет — float CellWidth = Layout.CellPadding.Left + Layout.CellPadding.Right;
81 Если (Layout.SizeMode == EOutlinerColumnSizeMode::Stretch)
83   Обновляет CellWidth операцией += с TotalStretchCoefficient > 0.0f ? AllottedStretchSpace * Layout.Width / TotalStretchCoefficient : 0.f
87 Иначе
89   Обновляет CellWidth операцией += с Layout.Width
91 Возвращает CellWidth
```

<a id="sym-1099068"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetWidget

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 192 · function

```
TSharedRef<SWidget> UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetWidget() const
```

AST · строки 192–192

```
192 Возвращает Widget
```

<a id="sym-1099069"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetHorizontalAlignment

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 193 · function

```
EHorizontalAlignment UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetHorizontalAlignment() const
```

AST · строки 193–193

```
193 Возвращает HAlign
```

<a id="sym-1099070"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetVerticalAlignment

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 194 · function

```
EVerticalAlignment UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren::__anonb34ea7d30208::GetVerticalAlignment() const
```

AST · строки 194–194

```
194 Возвращает VAlign
```

<a id="sym-1099071"></a>

## UE::Sequencer::SOutlinerViewRowPanel::HandleColumnsUpdated

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 214 · function

```
void UE::Sequencer::SOutlinerViewRowPanel::HandleColumnsUpdated(const TSharedRef<SHeaderRow> &)
```

Передаёт управление UpdateCells без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает UpdateCells()
```

<a id="sym-1099072"></a>

## UE::Sequencer::SOutlinerViewRowPanel::UpdateCells

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.cpp, строка 219 · function

```
void UE::Sequencer::SOutlinerViewRowPanel::UpdateCells()
```

AST · строки 219–312

```
221 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = WeakHeaderRow.Pin();
223 Объявляет — int32 ColumnIndex = 0;
226 Если (HeaderRow && GenerateCellContentEvent.IsBound())
228   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRow->GetColumns();
229   Объявляет — TSharedPtr<FOutlinerHeaderRowWidgetMetaData> MetaDataEntry = HeaderRow->GetMetaData<FOutlinerHeaderRowWidgetMetaData>();
230   Если (!MetaDataEntry)
232     Вызывает Children.Empty()
233     Завершает вызов без значения
236   Если (MetaDataEntry->Columns.Num() != Columns.Num())
239     Вызывает ensureMsgf(Columns.Num() == 0, TEXT("Column meta-data mismatch!"))
241     Вызывает MetaDataEntry->Columns.SetNum(Columns.Num())
247   Объявляет — const int32 NumHeaderColumns = Columns.Num();
248   Цикл — for (int32 HeaderColumnIndex = 0; HeaderColumnIndex < NumHeaderColumns; ++HeaderColumnIndex)
250     Объявляет — const SHeaderRow::FColumn& Column = Columns[HeaderColumnIndex];
251     Объявляет — const FName ColumnId = Column.ColumnId;
252     Объявляет — const int32 NumChildren = Children.Num();
253     Объявляет — const bool bNeedsWidget = Column.bIsVisible && Column.ShouldGenerateWidget.Get(true);
256     Цикл — for (int32 NextColumnIndex = ColumnIndex; NextColumnIndex < NumChildren; ++NextColumnIndex)
258       Если (Children[NextColumnIndex].ColumnId == ColumnId)
260         Если (!bNeedsWidget)
263           Вызывает Children.Move(ColumnIndex, Children.Num()-1)
265         Иначе
265           Если (NextColumnIndex != ColumnIndex)
268             Вызывает Children.Move(NextColumnIndex, ColumnIndex)
270         Выходит из ближайшего цикла или switch — break;
274     Если (!bNeedsWidget)
276       Переходит к следующей итерации — continue;
280     Объявляет — const bool bReuseExisting = ColumnIndex < NumChildren && Children[ColumnIndex].ColumnId == ColumnId;
281     Если (bReuseExisting)
283       Операция — ++ColumnIndex
284       Переходит к следующей итерации — continue;
289     Объявляет — TSharedPtr<SWidget> CellContent = GenerateCellContentEvent.Execute(ColumnId);
290     Если (CellContent && CellContent != SNullWidget::NullWidget)
293       Объявляет — FSlot::FSlotArguments Args(MakeUnique<FSlot>());
294       Операция — Args.ColumnId(ColumnId) [ CellContent.ToSharedRef() ]
299       Вызывает Children.InsertSlot(MoveTemp(Args), ColumnIndex)
302       Операция — ++ColumnIndex
308 Цикл — for (int32 ExpiredChild = Children.Num()-1; ExpiredChild >= ColumnIndex; --ExpiredChild)
310   Вызывает Children.RemoveAt(ExpiredChild)
```

<a id="sym-1099073"></a>

## UE::Sequencer::SOutlinerViewRowPanel::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 19 · function

```
UE::Sequencer::SOutlinerViewRowPanel::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FOnGenerateCellContent,const FName &)
```

Границы Ctags · строки 19–21

```
21 Пустое тело функции.
```

<a id="sym-1099074"></a>

## UE::Sequencer::SOutlinerViewRowPanel::SLATE_EVENT

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 22 · function

```
UE::Sequencer::SOutlinerViewRowPanel::SLATE_EVENT(FOnGenerateCellContent,OnGenerateCellContent)
```

Границы Ctags · строки 22–27

```
27 Пустое тело функции.
```

<a id="sym-1099075"></a>

## UE::Sequencer::SOutlinerViewRowPanel::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 29 · prototype

```
void UE::Sequencer::SOutlinerViewRowPanel::Construct(const FArguments & InArgs,TSharedRef<SHeaderRow> InHeaderRow)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099063)

<a id="sym-1099076"></a>

## UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 33 · prototype

```
void UE::Sequencer::SOutlinerViewRowPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099066)

<a id="sym-1099077"></a>

## UE::Sequencer::SOutlinerViewRowPanel::HandleColumnsUpdated

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 35 · prototype

```
void UE::Sequencer::SOutlinerViewRowPanel::HandleColumnsUpdated(const TSharedRef<SHeaderRow> &)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099071)

<a id="sym-1099078"></a>

## UE::Sequencer::SOutlinerViewRowPanel::UpdateCells

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 37 · prototype

```
void UE::Sequencer::SOutlinerViewRowPanel::UpdateCells()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099072)

<a id="sym-1099079"></a>

## UE::Sequencer::SOutlinerViewRowPanel::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 42 · prototype

```
FVector2D UE::Sequencer::SOutlinerViewRowPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099064)

Комментарий исходника

```
~ SPanel Interface
```

<a id="sym-1099080"></a>

## UE::Sequencer::SOutlinerViewRowPanel::GetChildren

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 43 · prototype

```
FChildren * UE::Sequencer::SOutlinerViewRowPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099065)

<a id="sym-1099081"></a>

## UE::Sequencer::SOutlinerViewRowPanel::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 49 · prototype

```
UE::Sequencer::SOutlinerViewRowPanel::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TWidgetSlotWithAttributeSupport<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1099082"></a>

## UE::Sequencer::SOutlinerViewRowPanel::FSlot::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/SOutlinerViewRowPanel.h, строка 55 · function

```
void UE::Sequencer::SOutlinerViewRowPanel::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 55–59

```
57 Записывает в ColumnId значение InArgs._ColumnId
58 Вызывает TWidgetSlotWithAttributeSupport<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1099083"></a>

## UE::Sequencer::STrackAreaLaneView::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaLaneView.cpp, строка 15 · function

```
void UE::Sequencer::STrackAreaLaneView::Construct(const FArguments & InArgs,const FViewModelPtr & InViewModel,TSharedPtr<STrackAreaView> InTrackAreaView)
```

AST · строки 15–30

```
17 Записывает в WeakModel значение InViewModel
18 Записывает в WeakTrackAreaView значение InTrackAreaView
21 Объявляет — TSharedPtr<const IViewSpaceClientExtension> ViewSpaceClient = InViewModel->FindAncestorOfType<const IViewSpaceClientExtension>(true);
23 Объявляет — FGuid ViewSpaceID = ViewSpaceClient ? ViewSpaceClient->GetViewSpaceID() : FGuid();
24 Записывает в TrackAreaTimeToPixel значение InTrackAreaView->GetTimeToPixel(ViewSpaceID)
26 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1099084"></a>

## UE::Sequencer::STrackAreaLaneView::AsWidget

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaLaneView.cpp, строка 32 · function

```
TSharedRef<const SWidget> UE::Sequencer::STrackAreaLaneView::AsWidget() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает AsShared()
```

<a id="sym-1099085"></a>

## UE::Sequencer::STrackAreaLaneView::GetAlignment

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaLaneView.cpp, строка 37 · function

```
FTrackLaneScreenAlignment UE::Sequencer::STrackAreaLaneView::GetAlignment(const ITrackLaneWidgetSpace & InScreenSpace,const FGeometry & InParentGeometry) const
```

AST · строки 37–46

```
39 Объявляет — TSharedPtr<ITrackLaneExtension> TrackLaneExtension = WeakModel.ImplicitPin();
40 Если (TrackLaneExtension)
42   Объявляет — FTrackLaneVirtualAlignment VirtualAlignment = TrackLaneExtension->ArrangeVirtualTrackLaneView();
43   Возвращает VirtualAlignment.ToScreen(InScreenSpace.GetScreenSpace(VirtualAlignment.ViewSpaceID), InParentGeometry)
45 Возвращает FTrackLaneScreenAlignment()
```

<a id="sym-1099086"></a>

## UE::Sequencer::STrackAreaLaneView::GetRelativeTimeToPixel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaLaneView.cpp, строка 48 · function

```
FTimeToPixel UE::Sequencer::STrackAreaLaneView::GetRelativeTimeToPixel() const
```

AST · строки 48–63

```
50 Объявляет — FTimeToPixel RelativeTimeToPixel = *TrackAreaTimeToPixel;
52 Объявляет — TSharedPtr<ITrackLaneExtension> TrackLaneExtension = WeakModel.ImplicitPin();
53 Если (TrackLaneExtension)
55   Объявляет — FTrackLaneVirtualAlignment VirtualAlignment = TrackLaneExtension->ArrangeVirtualTrackLaneView();
56   Если (VirtualAlignment.Range.GetLowerBound().IsClosed())
58     Записывает в RelativeTimeToPixel значение TrackAreaTimeToPixel->RelativeTo(VirtualAlignment.Range.GetLowerBoundValue())
62 Возвращает RelativeTimeToPixel
```

<a id="sym-1099087"></a>

## UE::Sequencer::FTrackAreaSlot::FTrackAreaSlot

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 52 · function

```
UE::Sequencer::FTrackAreaSlot::FTrackAreaSlot(const TSharedPtr<STrackLane> & InSlotContent)
```

AST · строки 52–61

```
53 Инициализирует — : TAlignmentWidgetSlotMixin<FTrackAreaSlot>(HAlign_Fill, VAlign_Top)
55 Записывает в TrackLane значение InSlotContent
57 Вызывает this->AttachWidget( SNew(SWeakWidget) .PossiblyNullContent(InSlotContent) )
```

<a id="sym-1099088"></a>

## UE::Sequencer::STrackAreaView::STrackAreaView

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 63 · function

```
UE::Sequencer::STrackAreaView::STrackAreaView()
```

AST · строки 63–66

```
64 Инициализирует — : Children(this)
65 Пустое тело функции.
```

<a id="sym-1099089"></a>

## UE::Sequencer::STrackAreaView::~STrackAreaView

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 68 · function

```
UE::Sequencer::STrackAreaView::~STrackAreaView()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1099090"></a>

## UE::Sequencer::STrackAreaView::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 72 · function

```
void UE::Sequencer::STrackAreaView::Construct(const FArguments & InArgs,TWeakPtr<FTrackAreaViewModel> InWeakViewModel)
```

AST · строки 72–98

```
74 Записывает в VirtualTop значение 0.f
76 Записывает в WeakViewModel значение InWeakViewModel
78 Записывает в bShowPinnedNodes значение false
83 Вызывает InputStack.AddHandler(nullptr)
85 Объявляет — TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
86 Вызывает check(ViewModel)
88 Вызывает ViewModel->OnViewSpaceAdded.AddSP(this, &STrackAreaView::HandleViewSpaceAdded)
89 Вызывает ViewModel->OnViewSpaceRemoved.AddSP(this, &STrackAreaView::HandleViewSpaceRemoved)
91 Вызывает InputStack.OnBeginCapture.AddSP(ViewModel.Get(), &FTrackAreaViewModel::LockEditTool)
92 Вызывает InputStack.OnEndCapture.AddSP(ViewModel.Get(), &FTrackAreaViewModel::UnlockEditTool)
95 Записывает в TimeToPixel значение MakeShared<FTimeToPixel>(ViewModel->GetTimeToPixel(100.f))
97 Вызывает SetClipping(EWidgetClipping::ClipToBoundsAlways)
```

<a id="sym-1099091"></a>

## UE::Sequencer::STrackAreaView::GetPaintLayers

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 100 · function

```
const FTrackAreaViewLayers & UE::Sequencer::STrackAreaView::GetPaintLayers() const
```

Границы Ctags · строки 100–103

```
102 Возвращает LayerIds
```

<a id="sym-1099092"></a>

## UE::Sequencer::STrackAreaView::GetViewModel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 105 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::STrackAreaView::GetViewModel() const
```

Возвращает результат WeakViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает WeakViewModel.Pin()
```

<a id="sym-1099093"></a>

## UE::Sequencer::STrackAreaView::GetFallbackTimeToPixel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 110 · function

```
TSharedPtr<FTimeToPixel> UE::Sequencer::STrackAreaView::GetFallbackTimeToPixel() const
```

AST · строки 110–113

```
112 Возвращает TimeToPixel
```

<a id="sym-1099094"></a>

## UE::Sequencer::STrackAreaView::GetTimeToPixel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 115 · function

```
TSharedPtr<FTimeToPixel> UE::Sequencer::STrackAreaView::GetTimeToPixel(const FGuid & InViewSpaceID) const
```

AST · строки 115–119

```
117 Объявляет — TSharedPtr<FTimeToPixel> Result = ViewSpaceTimeToPixel.FindRef(InViewSpaceID);
118 Возвращает Result ? Result : TimeToPixel
```

<a id="sym-1099095"></a>

## UE::Sequencer::STrackAreaView::GetScreenSpace

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 121 · function

```
FTimeToPixel UE::Sequencer::STrackAreaView::GetScreenSpace(const FGuid & InViewSpaceID) const
```

AST · строки 121–124

```
123 Возвращает *GetTimeToPixel(InViewSpaceID)
```

<a id="sym-1099096"></a>

## UE::Sequencer::STrackAreaView::HandleViewSpaceAdded

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 126 · function

```
void UE::Sequencer::STrackAreaView::HandleViewSpaceAdded(const FGuid & InID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

AST · строки 126–131

```
128 Объявляет — TSharedPtr<FTimeToPixel> TTP = MakeShared<FTimeToPixel>(TimeToPixel->CreateNonLinear(ViewSpace));
129 Вызывает ensure(TTP->NonLinearTransform)
130 Вызывает ViewSpaceTimeToPixel.Add(InID, TTP)
```

<a id="sym-1099097"></a>

## UE::Sequencer::STrackAreaView::HandleViewSpaceRemoved

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 133 · function

```
void UE::Sequencer::STrackAreaView::HandleViewSpaceRemoved(const FGuid & InID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

Передаёт управление ViewSpaceTimeToPixel.Remove с аргументами InID. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ViewSpaceTimeToPixel.Remove(InID)
```

<a id="sym-1099098"></a>

## UE::Sequencer::STrackAreaView::BlendDefaultTrackColor

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 138 · function

```
FLinearColor UE::Sequencer::STrackAreaView::BlendDefaultTrackColor(FLinearColor InColor)
```

AST · строки 138–146

```
140 Объявляет — static FLinearColor BaseColor(FColor(71,71,71));
142 Объявляет — const float Alpha = InColor.A;
143 Записывает в InColor.A значение 1.f
145 Возвращает BaseColor * (1.f - Alpha) + InColor * Alpha
```

<a id="sym-1099099"></a>

## UE::Sequencer::STrackAreaView::SetOutliner

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 148 · function

```
void UE::Sequencer::STrackAreaView::SetOutliner(const TSharedPtr<SOutlinerView> & InOutliner)
```

Выполняет присваивание WeakOutliner из InOutliner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в WeakOutliner значение InOutliner
```

<a id="sym-1099100"></a>

## UE::Sequencer::STrackAreaView::Empty

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 153 · function

```
void UE::Sequencer::STrackAreaView::Empty()
```

AST · строки 153–157

```
155 Вызывает TrackSlots.Empty()
156 Вызывает Children.Empty()
```

<a id="sym-1099101"></a>

## UE::Sequencer::STrackAreaView::PurgeDeadTrackSlots

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 159 · function

```
void UE::Sequencer::STrackAreaView::PurgeDeadTrackSlots()
```

AST · строки 159–176

```
161 Цикл — for (auto It = TrackSlots.CreateIterator(); It; ++It)
163   Если (!It.Value().IsValid())
165     Вызывает It.RemoveCurrent()
169 Цикл — for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
171   Если (!Children[ChildIndex].TrackLane.IsValid())
173     Вызывает Children.RemoveAt(ChildIndex)
```

<a id="sym-1099102"></a>

## UE::Sequencer::STrackAreaView::AddTrackSlot

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 178 · function

```
void UE::Sequencer::STrackAreaView::AddTrackSlot(const TViewModelPtr<IOutlinerExtension> & InModel,const TSharedPtr<STrackLane> & InSlot)
```

AST · строки 178–182

```
180 Вызывает TrackSlots.Add(InModel, InSlot)
181 Вызывает Children.AddSlot(FTrackAreaSlot::FSlotArguments(MakeUnique<FTrackAreaSlot>(InSlot)))
```

<a id="sym-1099103"></a>

## UE::Sequencer::STrackAreaView::FindTrackSlot

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 185 · function

```
TSharedPtr<STrackLane> UE::Sequencer::STrackAreaView::FindTrackSlot(const TViewModelPtr<IOutlinerExtension> & InModel)
```

AST · строки 185–188

```
187 Возвращает TrackSlots.FindRef(InModel).Pin()
```

<a id="sym-1099104"></a>

## UE::Sequencer::STrackAreaView::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 191 · function

```
void UE::Sequencer::STrackAreaView::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 191–237

```
193 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
194 Если (!TrackArea)
196   Завершает вызов без значения
199 Записывает в *const_cast<STrackAreaView*>(this)->TimeToPixel значение FTimeToPixel(TrackArea->GetTimeToPixel(AllottedGeometry.GetLocalSize().X))
201 Перебор — for (TPair<FGuid, TSharedPtr<FTimeToPixel>>& Pair : ViewSpaceTimeToPixel)
203   Записывает в *Pair.Value значение TimeToPixel->CreateNonLinear(Pair.Value->NonLinearTransform)
206 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
208   Объявляет — const FTrackAreaSlot& CurChild = Children[ChildIndex];
210   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
211   Если (!ArrangedChildren.Accepts(ChildVisibility))
213     Переходит к следующей итерации — continue;
216   Объявляет — TSharedPtr<STrackLane> PinnedTrackLane = CurChild.TrackLane.Pin();
217   Если (!PinnedTrackLane.IsValid() || PinnedTrackLane->IsPinned() != bShowPinnedNodes)
219     Переходит к следующей итерации — continue;
223   Объявляет — const float PhysicalPosition = PinnedTrackLane->GetVerticalPosition();
224   Объявляет — const FMargin Padding(0, PhysicalPosition, 0, 0);
226   Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedGeometry.GetLocalSize().X, CurChild, Padding, 1.0f, false);
227   Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, CurChild, Padding, 1.0f, false);
229   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( CurChild.GetWidget(), FVector2D(XResult.Offset,YResult.Offset), FVector2D(XResult.Size, YResult.Size) ) )
```

<a id="sym-1099105"></a>

## UE::Sequencer::STrackAreaView::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 240 · function

```
FVector2D UE::Sequencer::STrackAreaView::ComputeDesiredSize(float) const
```

AST · строки 240–257

```
242 Объявляет — FVector2D MaxSize(0,0);
243 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
245   Объявляет — const FTrackAreaSlot& CurChild = Children[ChildIndex];
247   Объявляет — const EVisibility ChildVisibilty = CurChild.GetWidget()->GetVisibility();
248   Если (ChildVisibilty != EVisibility::Collapsed)
250     Объявляет — FVector2D ChildDesiredSize = CurChild.GetWidget()->GetDesiredSize();
251     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, ChildDesiredSize.X)
252     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, ChildDesiredSize.Y)
256 Возвращает MaxSize
```

<a id="sym-1099106"></a>

## UE::Sequencer::STrackAreaView::GetChildren

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 260 · function

```
FChildren * UE::Sequencer::STrackAreaView::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 260–263

```
262 Возвращает &Children
```

<a id="sym-1099107"></a>

## UE::Sequencer::STrackAreaView::OnPaint

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 266 · function

```
int32 UE::Sequencer::STrackAreaView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 266–374

```
268 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
269 Если (!TrackArea)
271   Возвращает LayerId
275 Записывает в *TimeToPixel значение TrackArea->GetTimeToPixel(AllottedGeometry.GetLocalSize().X)
276 Перебор — for (TPair<FGuid, TSharedPtr<FTimeToPixel>>& Pair : ViewSpaceTimeToPixel)
278   Записывает в *Pair.Value значение TimeToPixel->CreateNonLinear(Pair.Value->NonLinearTransform)
284 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
285 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
287 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
289 Записывает в LayerIds.LaneBackgrounds значение LayerId
291 Объявляет — float MaxLayerId = LayerId;
292 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
294   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
295   Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith( CurWidget.Geometry.GetLayoutBoundingRect() );
296   Объявляет — const int32 ThisWidgetLayerId = CurWidget.Widget->Paint( NewArgs, CurWidget.Geometry, ChildClipRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) );
298   Записывает в MaxLayerId значение FMath::Max(MaxLayerId, ThisWidgetLayerId)
301 Записывает в LayerId значение MaxLayerId
303 Если (const ISequencerEditTool* EditTool = TrackArea->GetEditTool())
305   Записывает в LayerId значение EditTool->OnPaint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 1)
310 Объявляет — TViewModelPtr<IOutlinerExtension> DroppedItem = WeakDroppedItem.Pin();
313 Если (DroppedItem && TrackSlots.Contains(DroppedItem))
315   Объявляет — TSharedPtr<STrackLane> TrackLane = TrackSlots.FindRef(DroppedItem).Pin();
317   Объявляет — FSlateColor DashColor = bAllowDrop ? FStyleColors::AccentBlue : FStyleColors::Error;
319   Объявляет — const FSlateBrush* HorizontalBrush = FAppStyle::GetBrush("WideDash.Horizontal");
320   Объявляет — const FSlateBrush* VerticalBrush = FAppStyle::GetBrush("WideDash.Vertical");
322   Объявляет — const float TrackPosition = TrackLane->GetVerticalPosition();
323   Объявляет — const float TrackHeight = TrackLane->GetDesiredSize().Y;
325   Объявляет — int32 DashLayer = LayerId + 1;
327   Объявляет — float DropMinX = 0.f;
328   Объявляет — float DropMaxX = TrackHeight;
330   Если (DropFrameRange.IsSet())
332     Записывает в DropMinX значение TimeToPixel->FrameToPixel(DropFrameRange.GetValue().GetLowerBoundValue())
333     Записывает в DropMaxX значение TimeToPixel->FrameToPixel(DropFrameRange.GetValue().GetUpperBoundValue())
337   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DashLayer, AllottedGeometry.ToPaintGeometry(FVector2f(DropMaxX-DropMinX, HorizontalBrush->ImageSize.Y), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition))), HorizontalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
346   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DashLayer, AllottedGeometry.ToPaintGeometry(FVector2f(DropMaxX-DropMinX, HorizontalBrush->ImageSize.Y), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition + (TrackHeight - HorizontalBrush->ImageSize.Y)))), HorizontalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
355   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DashLayer, AllottedGeometry.ToPaintGeometry(FVector2f(VerticalBrush->ImageSize.X, TrackHeight), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition))), VerticalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
364   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DashLayer, AllottedGeometry.ToPaintGeometry(FVector2f(VerticalBrush->ImageSize.X, TrackHeight), FSlateLayoutTransform(FVector2f(DropMaxX - VerticalBrush->ImageSize.X, TrackPosition))), VerticalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
373 Возвращает LayerId
```

<a id="sym-1099108"></a>

## UE::Sequencer::STrackAreaView::OnKeyDown

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 376 · function

```
FReply UE::Sequencer::STrackAreaView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 376–387

```
378 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
379 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
381 Если (EditTool)
384   Вызывает InputStack.SetHandlerAt(0, EditTool)
386 Возвращает InputStack.HandleKeyDown(*this, MyGeometry, InKeyEvent)
```

<a id="sym-1099109"></a>

## UE::Sequencer::STrackAreaView::OnKeyUp

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 389 · function

```
FReply UE::Sequencer::STrackAreaView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 389–400

```
391 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
392 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
394 Если (EditTool)
397   Вызывает InputStack.SetHandlerAt(0, EditTool)
399 Возвращает InputStack.HandleKeyUp(*this, MyGeometry, InKeyEvent)
```

<a id="sym-1099110"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonDown

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 402 · function

```
FReply UE::Sequencer::STrackAreaView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 402–413

```
404 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
405 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
407 Если (EditTool)
410   Вызывает InputStack.SetHandlerAt(0, EditTool)
412 Возвращает InputStack.HandleMouseButtonDown(*this, MyGeometry, MouseEvent)
```

<a id="sym-1099111"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonUp

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 416 · function

```
FReply UE::Sequencer::STrackAreaView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 416–427

```
418 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
419 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
421 Если (EditTool)
424   Вызывает InputStack.SetHandlerAt(0, EditTool)
426 Возвращает InputStack.HandleMouseButtonUp(*this, MyGeometry, MouseEvent)
```

<a id="sym-1099112"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonDoubleClick

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 429 · function

```
FReply UE::Sequencer::STrackAreaView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 429–440

```
431 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
432 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
434 Если (EditTool)
437   Вызывает InputStack.SetHandlerAt(0, EditTool)
439 Возвращает InputStack.HandleMouseDoubleClick(*this, MyGeometry, MouseEvent)
```

<a id="sym-1099113"></a>

## UE::Sequencer::STrackAreaView::UpdateHoverStates

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 442 · function

```
void UE::Sequencer::STrackAreaView::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 442–481

```
444 Объявляет — TSharedPtr<SOutlinerView> PinnedOutliner = WeakOutliner.Pin();
445 Объявляет — TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
448 Объявляет — TViewModelPtr<IOutlinerExtension> NewHoveredItem = PinnedOutliner->HitTestNode(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).Y);
450 Объявляет — TSharedPtr<FOutlinerViewModel> OutlinerModel = PinnedOutliner->GetOutlinerModel();
452 Объявляет — bool bHoveredItemChanging = OutlinerModel && (NewHoveredItem != OutlinerModel->GetHoveredItem());
454 Если (bHoveredItemChanging && NewHoveredItem && ViewModel)
456   Если (ISequencerEditTool* EditTool = ViewModel->GetEditTool())
458     Если (ISequencerEditToolDragOperation* DragOp = EditTool->GetCurrentDragOperation())
460       Если (TSharedPtr<FViewModel> DragOwner = DragOp->GetDragOwnerTrackModel())
462         Если (!DragOwner->IsAncestorOf(NewHoveredItem.AsModel(), /*bIncludeThis*/ true))
464           Записывает в NewHoveredItem значение nullptr
471 Если (OutlinerModel)
473   Вызывает OutlinerModel->SetHoveredItem(NewHoveredItem)
476 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = ViewModel->GetHotspot();
477 Если (Hotspot.IsValid())
479   Вызывает Hotspot->UpdateOnHover(*ViewModel)
```

<a id="sym-1099114"></a>

## UE::Sequencer::STrackAreaView::OnMouseMove

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 483 · function

```
FReply UE::Sequencer::STrackAreaView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 483–511

```
485 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
486 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
488 Вызывает UpdateHoverStates(MyGeometry, MouseEvent)
490 Если (EditTool)
493   Вызывает InputStack.SetHandlerAt(0, EditTool)
496 Объявляет — FReply Reply = InputStack.HandleMouseMove(*this, MyGeometry, MouseEvent);
499 Если (Reply.IsEventHandled() && InputStack.GetCapturedIndex() == 1)
501   Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
503     Если (const TSharedPtr<SOutlinerView> Outliner = WeakOutliner.Pin())
505       Вызывает Outliner->ScrollByDelta(-MouseEvent.GetCursorDelta().Y)
510 Возвращает Reply
```

<a id="sym-1099115"></a>

## UE::Sequencer::STrackAreaView::OnMouseWheel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 514 · function

```
FReply UE::Sequencer::STrackAreaView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 514–538

```
516 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
517 Объявляет — ISequencerEditTool* EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
519 Если (EditTool)
522   Вызывает InputStack.SetHandlerAt(0, EditTool)
525 Объявляет — FReply EditToolHandle = InputStack.HandleMouseWheel(*this, MyGeometry, MouseEvent);
526 Если (EditToolHandle.IsEventHandled())
528   Возвращает EditToolHandle
531 Если (const TSharedPtr<SOutlinerView> Outliner = WeakOutliner.Pin())
533   Объявляет — const float ScrollAmount = -MouseEvent.GetWheelDelta() * GetGlobalScrollAmount();
534   Вызывает Outliner->ScrollByDelta(ScrollAmount)
537 Возвращает FReply::Handled()
```

<a id="sym-1099116"></a>

## UE::Sequencer::STrackAreaView::OnMouseEnter

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 541 · function

```
void UE::Sequencer::STrackAreaView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 541–554

```
543 Записывает в WeakDroppedItem значение nullptr
544 Записывает в bAllowDrop значение false
545 Вызывает DropFrameRange.Reset()
547 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin();
548 Объявляет — ISequencerEditTool* const EditTool = TrackArea ? TrackArea->GetEditTool() : nullptr;
550 Если (ISequencerInputHandler* const InputHandler = EditTool)
552   Вызывает InputHandler->OnMouseEnter(*this, MyGeometry, MouseEvent)
```

<a id="sym-1099117"></a>

## UE::Sequencer::STrackAreaView::OnMouseLeave

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 557 · function

```
void UE::Sequencer::STrackAreaView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 557–575

```
559 Если (TSharedPtr<SOutlinerView> Outliner = WeakOutliner.Pin())
561   Объявляет — TSharedPtr<FOutlinerViewModel> OutlinerModel = Outliner->GetOutlinerModel();
562   Если (OutlinerModel)
564     Вызывает OutlinerModel->SetHoveredItem(nullptr)
568 Если (TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin())
570   Если (ISequencerInputHandler* const ToolInputHandler = TrackArea->GetEditTool())
572     Вызывает ToolInputHandler->OnMouseLeave(*this, MouseEvent)
```

<a id="sym-1099118"></a>

## UE::Sequencer::STrackAreaView::OnMouseCaptureLost

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 578 · function

```
void UE::Sequencer::STrackAreaView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 578–587

```
580 Если (TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin())
582   Если (ISequencerInputHandler* const ToolInputHandler = TrackArea->GetEditTool())
584     Вызывает ToolInputHandler->OnMouseCaptureLost()
```

<a id="sym-1099119"></a>

## UE::Sequencer::STrackAreaView::OnCursorQuery

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 590 · function

```
FCursorReply UE::Sequencer::STrackAreaView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 590–615

```
592 Если (CursorEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
594   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
597 Если (TSharedPtr<FTrackAreaViewModel> TrackArea = WeakViewModel.Pin())
599   Если (TSharedPtr<ITrackAreaHotspot> Hotspot = TrackArea->GetHotspot())
601     Объявляет — FCursorReply HotspotCursor = Hotspot->GetCursor();
602     Если (HotspotCursor.IsEventHandled())
604       Возвращает HotspotCursor
608   Если (ISequencerInputHandler* const ToolInputHandler = TrackArea->GetEditTool())
610     Возвращает ToolInputHandler->OnCursorQuery(*this, MyGeometry, CursorEvent)
614 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1099120"></a>

## UE::Sequencer::STrackAreaView::Tick

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 618 · function

```
void UE::Sequencer::STrackAreaView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 618–642

```
620 Объявляет — FVector2D Size = AllottedGeometry.GetLocalSize();
622 Если (!IsPinned() && SizeLastFrame.IsSet() && Size.X != SizeLastFrame->X)
624   Вызывает OnResized(SizeLastFrame.GetValue(), Size)
627 Записывает в SizeLastFrame значение AllottedGeometry.GetLocalSize()
631 Цикл — for (int32 Index = 0; Index < Children.Num();)
633   Если (!StaticCastSharedRef<SWeakWidget>(Children[Index].GetWidget())->ChildWidgetIsValid())
635     Вызывает Children.RemoveAt(Index)
637   Иначе
639     Операция — ++Index
```

<a id="sym-1099121"></a>

## UE::Sequencer::STrackAreaView::OnDragEnter

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 644 · function

```
void UE::Sequencer::STrackAreaView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление SPanel::OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает SPanel::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1099122"></a>

## UE::Sequencer::STrackAreaView::OnDragLeave

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 649 · function

```
void UE::Sequencer::STrackAreaView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 649–653

```
651 Записывает в WeakDroppedItem значение nullptr
652 Вызывает SPanel::OnDragLeave(DragDropEvent)
```

<a id="sym-1099123"></a>

## UE::Sequencer::STrackAreaView::OnDragOver

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 655 · function

```
FReply UE::Sequencer::STrackAreaView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SPanel::OnDragOver с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает SPanel::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1099124"></a>

## UE::Sequencer::STrackAreaView::OnDrop

Source/Editor/SequencerCore/Private/MVVM/Views/STrackAreaView.cpp, строка 660 · function

```
FReply UE::Sequencer::STrackAreaView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SPanel::OnDrop с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает SPanel::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-1099125"></a>

## UE::Sequencer::STrackLane::FSlot::FSlot

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 53 · function

```
UE::Sequencer::STrackLane::FSlot::FSlot(TSharedPtr<ITrackLaneWidget> InInterface)
```

Границы Ctags · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-1099126"></a>

## UE::Sequencer::STrackLane::FSlot::~FSlot

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 58 · function

```
UE::Sequencer::STrackLane::FSlot::~FSlot()
```

Границы Ctags · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1099127"></a>

## UE::Sequencer::STrackLane::STrackLane

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 62 · function

```
UE::Sequencer::STrackLane::STrackLane()
```

AST · строки 62–65

```
63 Инициализирует — : Children(this)
64 Пустое тело функции.
```

<a id="sym-1099128"></a>

## UE::Sequencer::STrackLane::~STrackLane

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 67 · function

```
UE::Sequencer::STrackLane::~STrackLane()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1099129"></a>

## UE::Sequencer::STrackLane::Construct

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 71 · function

```
void UE::Sequencer::STrackLane::Construct(const FArguments & InArgs,TWeakPtr<STrackAreaView> InTrackAreaView,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerItem,TSharedPtr<STrackLane> InParentLane,const FTrackAreaParameters & InTrackParams,const TSharedRef<SOutlinerView> & InTreeView)
```

AST · строки 71–99

```
73 Записывает в bWidgetsDirty значение true
75 Записывает в WeakTrackAreaView значение InTrackAreaView
76 Записывает в WeakOutlinerItem значение InWeakOutlinerItem
77 Записывает в TreeView значение InTreeView
78 Записывает в ParentLane значение InParentLane
80 Если (ParentLane)
82   Вызывает ParentLane->WeakChildLanes.Add(SharedThis(this))
85 Записывает в TrackParams значение InTrackParams
86 Записывает в TimeToPixel значение InTrackAreaView.Pin()->GetTimeToPixel()
88 Объявляет — FViewModelPtr OutlinerItem = GetOutlinerItem();
89 Если (ensure(OutlinerItem))
91   Объявляет — TSharedPtr<FSharedViewModelData> SharedData = OutlinerItem->GetSharedData();
92   Вызывает SharedData->SubscribeToHierarchyChanged(OutlinerItem) .AddSP(this, &STrackLane::OnHierarchyUpdated)
96 Вызывает RecreateWidgets()
98 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-1099130"></a>

## UE::Sequencer::STrackLane::GetOutlinerItem

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 101 · function

```
TViewModelPtr<IOutlinerExtension> UE::Sequencer::STrackLane::GetOutlinerItem() const
```

Возвращает результат WeakOutlinerItem.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает WeakOutlinerItem.Pin()
```

<a id="sym-1099131"></a>

## UE::Sequencer::STrackLane::GetParentLane

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 106 · function

```
TSharedPtr<STrackLane> UE::Sequencer::STrackLane::GetParentLane() const
```

AST · строки 106–109

```
108 Возвращает ParentLane
```

<a id="sym-1099132"></a>

## UE::Sequencer::STrackLane::GetTrackAreaView

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 111 · function

```
TSharedPtr<STrackAreaView> UE::Sequencer::STrackLane::GetTrackAreaView() const
```

Возвращает результат WeakTrackAreaView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает WeakTrackAreaView.Pin()
```

<a id="sym-1099133"></a>

## UE::Sequencer::STrackLane::GetTimeToPixel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 116 · function

```
TSharedPtr<FTimeToPixel> UE::Sequencer::STrackLane::GetTimeToPixel() const
```

AST · строки 116–119

```
118 Возвращает TimeToPixel
```

<a id="sym-1099134"></a>

## UE::Sequencer::STrackLane::GetChildLanes

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 121 · function

```
TArrayView<const TWeakPtr<STrackLane>> UE::Sequencer::STrackLane::GetChildLanes() const
```

AST · строки 121–124

```
123 Возвращает WeakChildLanes
```

<a id="sym-1099135"></a>

## UE::Sequencer::STrackLane::IsPinned

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 126 · function

```
bool UE::Sequencer::STrackLane::IsPinned() const
```

AST · строки 126–138

```
128 Объявляет — TSharedPtr<IOutlinerExtension> Outliner = WeakOutlinerItem.Pin();
129 Объявляет — TSharedPtr<IPinnableExtension> Pinnable = WeakOutlinerItem.ImplicitPin();
131 Если ((Pinnable && Pinnable->IsPinned()) || (Outliner && Outliner->ShouldAnchorToTop()))
133   Возвращает true
137 Возвращает ParentLane && ParentLane->IsPinned()
```

<a id="sym-1099136"></a>

## UE::Sequencer::STrackLane::OnHierarchyUpdated

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 140 · function

```
void UE::Sequencer::STrackLane::OnHierarchyUpdated()
```

Выполняет присваивание bWidgetsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в bWidgetsDirty значение true
```

<a id="sym-1099137"></a>

## UE::Sequencer::STrackLane::FindWidgetForModel

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 145 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::STrackLane::FindWidgetForModel(const FWeakViewModelPtr & InModel) const
```

Возвращает результат WidgetsByModel.FindRef с аргументами InModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает WidgetsByModel.FindRef(InModel)
```

<a id="sym-1099138"></a>

## UE::Sequencer::STrackLane::RecreateWidgets

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 150 · function

```
void UE::Sequencer::STrackLane::RecreateWidgets()
```

AST · строки 150–217

```
152 Если (!bWidgetsDirty)
154   Завершает вызов без значения
157 Записывает в bWidgetsDirty значение false
158 Вызывает Children.Empty()
159 Вызывает WidgetsByModel.Reset()
161 Вызывает WeakChildLanes.Remove(TWeakPtr<STrackLane>())
163 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
164 Объявляет — TSharedPtr<ITrackAreaExtension> TrackAreaExtension = WeakOutlinerItem.ImplicitPin();
165 Объявляет — TSharedPtr<SOutlinerView> PinnedTree = TreeView.Pin();
166 Если (!TrackAreaView || !TrackAreaExtension || !PinnedTree)
168   Завершает вызов без значения
171 Объявляет — FCreateTrackLaneViewParams ViewParams(TrackAreaView->GetViewModel()->GetEditor());
172 Записывает в ViewParams.OwningTrackLane значение SharedThis(this)
173 Записывает в ViewParams.TimeToPixel значение TimeToPixel
175 Объявляет — auto ConstructTrackLaneView = [&](TViewModelPtr<ITrackLaneExtension> Model) { TSharedPtr<ITrackLaneWidget> ParentView; if (ParentLane) { FViewModelPtr Parent = Model.AsModel()->GetParent(); // Find the parent model that exists in the parent lane while (Parent && !ParentView) { ParentView = ParentLane->FindWidgetForModel(Parent); Parent = Parent->GetParent(); } } TSharedPtr<ITrackLaneWidget> NewView = Model->CreateTrackLaneView(ViewParams); WidgetsByModel.Add(Model, NewView); // If we have a parent view, add the widget to that if (ParentView) { ParentView->AddChildView(NewView, SharedThis(this)); } // Otherwise we add it directly to this lane else { FSlot::FSlotArguments SlotArguments(MakeUnique<FSlot>(NewView)); SlotArguments.AttachWidget(NewView->AsWidget()); Children.AddSlot(MoveTemp(SlotArguments)); } };
208 Цикл — for (TTypedIterator<ITrackLaneExtension, FViewModelVariantIterator> It(TrackAreaExtension->GetTrackAreaModelList()); It; ++It)
210   Вызывает ConstructTrackLaneView(*It)
213 Цикл — for (TTypedIterator<ITrackLaneExtension, FViewModelVariantIterator> It(TrackAreaExtension->GetTopLevelChildTrackAreaModels()); It; ++It)
215   Вызывает ConstructTrackLaneView(*It)
```

<a id="sym-1099139"></a>

## UE::Sequencer::STrackLane::RecreateWidgets::__anonf528e1d30102

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 176 · function

```
UE::Sequencer::STrackLane::RecreateWidgets::__anonf528e1d30102(TViewModelPtr<ITrackLaneExtension> Model)
```

Лямбда AST · строки 176–205

```
175 Захват лямбды — [&]
177 Объявляет — TSharedPtr<ITrackLaneWidget> ParentView;
179 Если (ParentLane)
181   Объявляет — FViewModelPtr Parent = Model.AsModel()->GetParent();
183   Цикл с условием — while (Parent && !ParentView)
185     Записывает в ParentView значение ParentLane->FindWidgetForModel(Parent)
186     Записывает в Parent значение Parent->GetParent()
190 Объявляет — TSharedPtr<ITrackLaneWidget> NewView = Model->CreateTrackLaneView(ViewParams);
191 Вызывает WidgetsByModel.Add(Model, NewView)
194 Если (ParentView)
196   Вызывает ParentView->AddChildView(NewView, SharedThis(this))
199 Иначе
201   Объявляет — FSlot::FSlotArguments SlotArguments(MakeUnique<FSlot>(NewView));
202   Вызывает SlotArguments.AttachWidget(NewView->AsWidget())
203   Вызывает Children.AddSlot(MoveTemp(SlotArguments))
```

<a id="sym-1099140"></a>

## UE::Sequencer::STrackLane::OnArrangeChildren

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 219 · function

```
void UE::Sequencer::STrackLane::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 219–239

```
221 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
223 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
225   Объявляет — const FSlot& Slot = Children[WidgetIndex];
226   Объявляет — TSharedRef<SWidget> Widget = Slot.GetWidget();
228   Объявляет — EVisibility WidgetVisibility = Widget->GetVisibility();
229   Если (ArrangedChildren.Accepts(WidgetVisibility))
231     Объявляет — FTrackLaneScreenAlignment ScreenAlignment = Slot.Interface->GetAlignment(*TrackAreaView, AllottedGeometry);
232     Если (ScreenAlignment.IsVisible())
234       Объявляет — FArrangedWidget ArrangedWidget = ScreenAlignment.ArrangeWidget(Widget, AllottedGeometry);
235       Вызывает ArrangedChildren.AddWidget(WidgetVisibility, ArrangedWidget)
```

<a id="sym-1099141"></a>

## UE::Sequencer::STrackLane::OnPaint

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 241 · function

```
int32 UE::Sequencer::STrackLane::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 241–256

```
243 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
244 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
246 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
248   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
249   Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith( CurWidget.Geometry.GetLayoutBoundingRect() );
250   Записывает в LayerId значение CurWidget.Widget->Paint( Args.WithNewParent(this), CurWidget.Geometry, ChildClipRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) )
253 Записывает в LayerId значение PaintLaneForeground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle)
255 Возвращает LayerId + 1
```

<a id="sym-1099142"></a>

## UE::Sequencer::STrackLane::PaintLaneForeground

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 258 · function

```
int32 UE::Sequencer::STrackLane::PaintLaneForeground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 258–327

```
260 Объявляет — static const FName BorderName("Sequencer.AnimationOutliner.DefaultBorder");
261 Объявляет — static const FName SelectionColorName("SelectionColor");
263 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
263 Операция — ;
264 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerItem.Pin();
265 Если (!TrackAreaView || !OutlinerItem || OutlinerItem->IsFilteredOut())
267   Возвращает LayerId
270 Объявляет — TViewModelPtr<IHoveredExtension> Hoverable = OutlinerItem.ImplicitCast();
272 Объявляет — float TotalNodeHeight = OutlinerItem->GetOutlinerSizing().GetTotalHeight();
274 Объявляет — const EOutlinerSelectionState SelectionState = OutlinerItem->GetSelectionState();
277 Если (SelectionState == EOutlinerSelectionState::SelectedDirectly)
279   Объявляет — FLinearColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName).GetColor(InWidgetStyle);
281   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, TotalNodeHeight), FSlateLayoutTransform() ), FAppStyle::GetBrush(BorderName), ESlateDrawEffect::None, SelectionColor.CopyWithNewOpacity(0.2f) )
295 Иначе
297   Объявляет — FLinearColor HighlightColor;
298   Объявляет — bool bDrawHighlight = false;
299   Если (SelectionState != EOutlinerSelectionState::None)
301     Записывает в bDrawHighlight значение true
302     Записывает в HighlightColor значение FLinearColor(1.0f, 1.0f, 1.0f, 0.15f)
304   Иначе
304     Если (Hoverable && Hoverable->IsHovered())
306       Записывает в bDrawHighlight значение true
307       Записывает в HighlightColor значение FLinearColor(1.0f, 1.0f, 1.0f, 0.05f)
310   Если (bDrawHighlight)
312     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, TotalNodeHeight), FSlateLayoutTransform() ), FAppStyle::GetBrush(BorderName), ESlateDrawEffect::None, HighlightColor )
326 Возвращает LayerId
```

<a id="sym-1099143"></a>

## UE::Sequencer::STrackLane::Tick

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 329 · function

```
void UE::Sequencer::STrackLane::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 329–359

```
331 Если (bWidgetsDirty)
333   Вызывает RecreateWidgets()
337 Вызывает Children.StableSort([](const FSlot& A, const FSlot& B) { return A.Interface->GetOverlapPriority() < B.Interface->GetOverlapPriority(); })
342 Объявляет — FVector2D ThisFrameDesiredSize = GetDesiredSize();
344 Если (LastDesiredSize.IsSet() && ThisFrameDesiredSize.Y != LastDesiredSize.GetValue().Y)
346   Объявляет — TSharedPtr<SOutlinerView> PinnedTree = TreeView.Pin();
347   Если (PinnedTree.IsValid())
349     Вызывает PinnedTree->RequestTreeRefresh()
353 Записывает в LastDesiredSize значение ThisFrameDesiredSize
355 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
357   Вызывает Children[WidgetIndex].Interface->ReportParentGeometry(AllottedGeometry)
```

<a id="sym-1099144"></a>

## UE::Sequencer::STrackLane::Tick::__anonf528e1d30202

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 338 · function

```
UE::Sequencer::STrackLane::Tick::__anonf528e1d30202(const FSlot& A, const FSlot& B)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — []
339 Возвращает A.Interface->GetOverlapPriority() < B.Interface->GetOverlapPriority()
```

<a id="sym-1099145"></a>

## UE::Sequencer::STrackLane::ComputeDesiredSize

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 361 · function

```
FVector2D UE::Sequencer::STrackLane::ComputeDesiredSize(float LayoutScale) const
```

AST · строки 361–398

```
363 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerItem.Pin();
364 Объявляет — TViewModelPtr<ITrackAreaExtension> TrackArea = OutlinerItem.ImplicitCast();
366 Объявляет — float Height = 0.f;
368 Если (TrackArea && OutlinerItem)
370   Объявляет — FTrackAreaParameters Parameters = TrackArea->GetTrackAreaParameters();
372   Записывает в Height значение OutlinerItem->GetOutlinerSizing().GetTotalHeight()
375   Если (Parameters.LaneType == ETrackAreaLaneType::Nested && OutlinerItem->IsExpanded())
377     Цикл — for (auto It = OutlinerItem.AsModel()->GetDescendantsOfType<IOutlinerExtension>(); It; ++It)
379       Если ((*It)->IsFilteredOut())
381         Вызывает It.IgnoreCurrentChildren()
382         Переходит к следующей итерации — continue;
385       Обновляет Height операцией += с It->GetOutlinerSizing().GetTotalHeight()
387       Если (!(*It)->IsExpanded())
389         Вызывает It.IgnoreCurrentChildren()
394   Обновляет Height операцией -= с Parameters.TrackLanePadding.Top + Parameters.TrackLanePadding.Bottom
397 Возвращает FVector2D(100.f, Height)
```

<a id="sym-1099146"></a>

## UE::Sequencer::STrackLane::SetVerticalPosition

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 400 · function

```
void UE::Sequencer::STrackLane::SetVerticalPosition(float InPosition)
```

Выполняет присваивание Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–403

```
402 Записывает в Position значение InPosition
```

<a id="sym-1099147"></a>

## UE::Sequencer::STrackLane::GetVerticalPosition

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 405 · function

```
float UE::Sequencer::STrackLane::GetVerticalPosition() const
```

AST · строки 405–412

```
407 Если (TViewModelPtr<ITrackAreaExtension> TrackArea = WeakOutlinerItem.ImplicitPin())
409   Возвращает Position + TrackArea->GetTrackAreaParameters().TrackLanePadding.Top
411 Возвращает Position
```

<a id="sym-1099148"></a>

## UE::Sequencer::STrackLane::PositionParentTrackLanes

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 414 · function

```
void UE::Sequencer::STrackLane::PositionParentTrackLanes(TViewModelPtr<IOutlinerExtension> InItem,float InItemTop)
```

AST · строки 414–481

```
418 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerItem.Pin();
419 Если (InItem == OutlinerItem)
421   Вызывает SetVerticalPosition(InItemTop)
423   Если (ParentLane)
425     Вызывает ParentLane->PositionParentTrackLanes(OutlinerItem, InItemTop)
428   Завершает вызов без значения
435 Объявляет — float AccumulatedItemTop = InItemTop;
436 Объявляет — TSharedPtr<FViewModel> StopAtChild = InItem.AsModel();
437 Объявляет — TSharedPtr<FViewModel> ParentItem = StopAtChild->GetParent();
438 Цикл с условием — while (ParentItem)
440   Объявляет — constexpr bool bIncludeThis = true;
441   Цикл — for (FParentFirstChildIterator It(ParentItem, bIncludeThis); It; ++It)
443     Если (*It == StopAtChild)
445       Выходит из ближайшего цикла или switch — break;
448     Если (IOutlinerExtension* OutlinerExtension = It->CastThis<IOutlinerExtension>())
450       Объявляет — const bool bIsExpanded = OutlinerExtension->IsExpanded();
451       Объявляет — const bool bIsFilteredOut = OutlinerExtension->IsFilteredOut();
453       Если (!bIsFilteredOut)
455         Обновляет AccumulatedItemTop операцией -= с OutlinerExtension->GetOutlinerSizing().GetTotalHeight()
458       Если (bIsFilteredOut || !bIsExpanded)
460         Вызывает It.IgnoreCurrentChildren()
465   Если (OutlinerItem == ParentItem)
467     Выходит из ближайшего цикла или switch — break;
470   Записывает в StopAtChild значение ParentItem
471   Записывает в ParentItem значение ParentItem->GetParent()
472   Вызывает ensureMsgf(ParentItem, TEXT("We reached the root item without finding the one that owns this track lane!"))
475 Вызывает SetVerticalPosition(AccumulatedItemTop)
477 Если (ParentLane)
479   Вызывает ParentLane->PositionParentTrackLanes(GetOutlinerItem(), AccumulatedItemTop)
```

<a id="sym-1099149"></a>

## UE::Sequencer::STrackLane::OnMouseButtonDown

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 483 · function

```
FReply UE::Sequencer::STrackLane::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 483–506

```
485 Объявляет — static float HitThreshold = 5.f;
487 Объявляет — TViewModelPtr<IResizableExtension> ResizableExtension = WeakOutlinerItem.ImplicitPin();
489 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && ResizableExtension)
491   Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
492   Если (LocalPos.Y >= MyGeometry.GetLocalSize().Y - HitThreshold)
494     Если (ResizableExtension->IsResizable())
496       Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerItem.Pin();
497       Объявляет — const float OriginalHeight = OutlinerItem ? OutlinerItem->GetOutlinerSizing().GetTotalHeight() : 10.f;
499       Записывает в DragParameters значение FDragParameters(OriginalHeight, LocalPos.Y)
500       Возвращает FReply::Handled().CaptureMouse(AsShared())
505 Возвращает FReply::Unhandled()
```

<a id="sym-1099150"></a>

## UE::Sequencer::STrackLane::OnMouseButtonUp

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 508 · function

```
FReply UE::Sequencer::STrackLane::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 508–516

```
510 Если (DragParameters.IsSet() && HasMouseCapture())
512   Вызывает DragParameters.Reset()
513   Возвращает FReply::Handled().ReleaseMouseCapture()
515 Возвращает FReply::Unhandled()
```

<a id="sym-1099151"></a>

## UE::Sequencer::STrackLane::OnMouseMove

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 518 · function

```
FReply UE::Sequencer::STrackLane::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 518–536

```
520 Объявляет — TViewModelPtr<IResizableExtension> ResizableExtension = WeakOutlinerItem.ImplicitPin();
522 Если (DragParameters.IsSet() && HasMouseCapture() && ResizableExtension)
524   Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
526   Объявляет — float NewHeight = DragParameters->OriginalHeight + (LocalPos.Y - DragParameters->DragStartY);
528   Если (FMath::RoundToInt(NewHeight) != FMath::RoundToInt(DragParameters->OriginalHeight))
530     Вызывает ResizableExtension->Resize(NewHeight)
532   Возвращает FReply::Handled()
535 Возвращает FReply::Unhandled()
```

<a id="sym-1099152"></a>

## UE::Sequencer::STrackLane::OnCursorQuery

Source/Editor/SequencerCore/Private/MVVM/Views/STrackLane.cpp, строка 538 · function

```
FCursorReply UE::Sequencer::STrackLane::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 538–554

```
540 Объявляет — static float HitThreshold = 5.f;
542 Объявляет — TViewModelPtr<IResizableExtension> ResizableExtension = WeakOutlinerItem.ImplicitPin();
544 Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition());
545 Если ((LocalPos.Y >= MyGeometry.GetLocalSize().Y - HitThreshold) && ResizableExtension)
547   Если (ResizableExtension->IsResizable())
549     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
553 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1099153"></a>

## UE::Sequencer::MakeButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 17 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeButton(FText HoverText,const FSlateBrush * Image,const FOnClicked & HandleClicked,const FViewModelPtr & ViewModel)
```

AST · строки 17–41

```
19 Объявляет — TAttribute<bool> IsHovered;
20 Если (TSharedPtr<IHoveredExtension> Hoverable = ViewModel.ImplicitCast())
22   Записывает в IsHovered значение MakeAttributeSP(Hoverable.ToSharedRef(), &IHoveredExtension::IsHovered)
25 Объявляет — TSharedPtr<FSharedViewModelData> SharedData = ViewModel->GetSharedData();
26 Объявляет — TSharedPtr<FEditorSharedViewModelData> SharedEditorData = SharedData ? SharedData->CastThisShared<FEditorSharedViewModelData>() : nullptr;
27 Объявляет — TSharedPtr<FEditorViewModel> Editor = SharedEditorData ? SharedEditorData->GetEditor() : nullptr;
29 Объявляет — TAttribute<bool> IsEnabled;
30 Если (Editor)
32   Записывает в IsEnabled значение MakeAttributeSP(Editor.ToSharedRef(), &FEditorViewModel::IsEditable)
35 Возвращает SNew(SOutlinerColumnButton) .ToolTipText(HoverText) .OnClicked(HandleClicked) .IsEnabled(IsEnabled) .IsRowHovered(IsHovered) .Image(Image)
```

<a id="sym-1099154"></a>

## UE::Sequencer::MakeButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeButton(FText HoverText,const FSlateBrush * Image,const FOnGetContent & HandleGetMenuContent,const FViewModelPtr & ViewModel)
```

AST · строки 43–67

```
45 Объявляет — TAttribute<bool> IsHovered;
46 Если (TSharedPtr<IHoveredExtension> Hoverable = ViewModel.ImplicitCast())
48   Записывает в IsHovered значение MakeAttributeSP(Hoverable.ToSharedRef(), &IHoveredExtension::IsHovered)
51 Объявляет — TSharedPtr<FSharedViewModelData> SharedData = ViewModel->GetSharedData();
52 Объявляет — TSharedPtr<FEditorSharedViewModelData> SharedEditorData = SharedData ? SharedData->CastThisShared<FEditorSharedViewModelData>() : nullptr;
53 Объявляет — TSharedPtr<FEditorViewModel> Editor = SharedEditorData ? SharedEditorData->GetEditor() : nullptr;
55 Объявляет — TAttribute<bool> IsEnabled;
56 Если (Editor)
58   Записывает в IsEnabled значение MakeAttributeSP(Editor.ToSharedRef(), &FEditorViewModel::IsEditable)
61 Возвращает SNew(SOutlinerColumnButton) .ToolTipText(HoverText) .OnGetMenuContent(HandleGetMenuContent) .IsEnabled(IsEnabled) .IsRowHovered(IsHovered) .Image(Image)
```

<a id="sym-1099155"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 69 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnClicked & HandleClicked,const FViewModelPtr & ViewModel)
```

AST · строки 69–72

```
71 Возвращает MakeButton(HoverText, FAppStyle::GetBrush("Sequencer.Outliner.Plus"), HandleClicked, ViewModel)
```

<a id="sym-1099156"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 74 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnGetContent & HandleGetMenuContent,const FViewModelPtr & ViewModel)
```

AST · строки 74–77

```
76 Возвращает MakeButton(HoverText, FAppStyle::GetBrush("Sequencer.Outliner.Plus"), HandleGetMenuContent, ViewModel)
```

<a id="sym-1099157"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 79 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnGetContent & MenuContent,const TAttribute<bool> & HoverState,const TAttribute<bool> & IsEnabled)
```

AST · строки 79–87

```
81 Возвращает SNew(SOutlinerColumnButton) .ToolTipText(HoverText) .OnGetMenuContent(MenuContent) .IsEnabled(IsEnabled) .IsRowHovered(HoverState) .Image(FAppStyle::GetBrush("Sequencer.Outliner.Plus"))
```

<a id="sym-1099158"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Private/MVVM/Views/ViewUtilities.cpp, строка 89 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnClicked & OnClicked,const TAttribute<bool> & HoverState,const TAttribute<bool> & IsEnabled)
```

AST · строки 89–97

```
91 Возвращает SNew(SOutlinerColumnButton) .ToolTipText(HoverText) .OnClicked(OnClicked) .IsEnabled(IsEnabled) .IsRowHovered(HoverState) .Image(FAppStyle::GetBrush("Sequencer.Outliner.Plus"))
```

<a id="sym-1099159"></a>

## USequencerOutlinerScriptingObject::Initialize

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 29 · function

```
void USequencerOutlinerScriptingObject::Initialize(UE::Sequencer::TViewModelPtr<UE::Sequencer::FOutlinerViewModel> InOutliner)
```

AST · строки 29–35

```
31 Объявляет — using namespace UE::Sequencer;
33 Вызывает InOutliner->GetEditor()->GetSelection()->GetOutlinerSelection()->OnChanged.AddUObject(this, &USequencerOutlinerScriptingObject::BroadcastSelectionChanged)
34 Записывает в WeakOutliner значение InOutliner
```

<a id="sym-1099160"></a>

## USequencerOutlinerScriptingObject::BroadcastSelectionChanged

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 37 · function

```
void USequencerOutlinerScriptingObject::BroadcastSelectionChanged()
```

Передаёт управление OnSelectionChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-1099161"></a>

## USequencerOutlinerScriptingObject::GetRootNode

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 42 · function

```
FSequencerViewModelScriptingStruct USequencerOutlinerScriptingObject::GetRootNode() const
```

AST · строки 42–53

```
44 Объявляет — using namespace UE::Sequencer;
45 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
46 Если (!Outliner)
48   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
49   Возвращает FSequencerViewModelScriptingStruct()
52 Возвращает FSequencerViewModelScriptingStruct( Outliner->GetRootItem() )
```

<a id="sym-1099162"></a>

## USequencerOutlinerScriptingObject::GetChildren

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 55 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetChildren(FSequencerViewModelScriptingStruct InViewModel,FName TypeName) const
```

AST · строки 55–87

```
57 Объявляет — using namespace UE::Sequencer;
59 Объявляет — FViewModelPtr ViewModel = InViewModel.WeakViewModel.Pin();
60 Если (!ViewModel)
62   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("ViewModelNotValid", "View Model is no longer valid.").ToString(), ELogVerbosity::Error)
63   Возвращает TArray<FSequencerViewModelScriptingStruct>()
66 Объявляет — TArray<FSequencerViewModelScriptingStruct> ViewModels;
68 Объявляет — const FCastableTypeTable* TypeInfo = nullptr;
69 Если (TypeName != NAME_None)
71   Записывает в TypeInfo значение FCastableTypeTable::FindTypeByName(TypeName)
72   Если (!TypeInfo)
74     Вызывает FFrame::KismetExecutionMessage(*FText::Format(LOCTEXT("InvalidTypeName", "Invalid type name {0} specified."), FText::FromName(TypeName)).ToString(), ELogVerbosity::Error)
75     Возвращает TArray<FSequencerViewModelScriptingStruct>()
79 Перебор — for (FViewModelPtr Child : ViewModel->GetChildren(EViewModelListType::Outliner))
81   Если (!TypeInfo || Child->GetTypeTable().Cast(Child.Get(), TypeInfo->GetTypeID()))
83     Вызывает ViewModels.Add(Child)
86 Возвращает ViewModels
```

<a id="sym-1099163"></a>

## USequencerOutlinerScriptingObject::GetSelection

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 89 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetSelection() const
```

AST · строки 89–112

```
91 Объявляет — using namespace UE::Sequencer;
93 Объявляет — TArray<FSequencerViewModelScriptingStruct> SelectedNodes;
95 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
96 Если (!Outliner)
98   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
99   Возвращает SelectedNodes
102 Объявляет — TSharedPtr<FOutlinerSelection> OutlinerSelection = Outliner->GetEditor()->GetSelection()->GetOutlinerSelection();
103 Если (OutlinerSelection)
105   Вызывает SelectedNodes.Reserve(OutlinerSelection->Num())
106   Перебор — for (TViewModelPtr<IOutlinerExtension> OutlinerItem : *OutlinerSelection)
108     Вызывает SelectedNodes.Emplace(OutlinerItem)
111 Возвращает SelectedNodes
```

<a id="sym-1099164"></a>

## USequencerOutlinerScriptingObject::SetSelection

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 114 · function

```
void USequencerOutlinerScriptingObject::SetSelection(const TArray<FSequencerViewModelScriptingStruct> & InSelection)
```

AST · строки 114–149

```
116 Объявляет — using namespace UE::Sequencer;
118 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
119 Если (!Outliner)
121   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
122   Завершает вызов без значения
125 Объявляет — TSharedPtr<FSequencerCoreSelection> Selection = Outliner->GetEditor()->GetSelection();
126 Объявляет — TSharedPtr<FOutlinerSelection> OutlinerSelection = Selection->GetOutlinerSelection();
128 Если (OutlinerSelection)
130   Объявляет — FSelectionEventSuppressor Suppressor = Selection->SuppressEvents();
132   Вызывает OutlinerSelection->Empty()
133   Перебор — for (const FSequencerViewModelScriptingStruct& Item : InSelection)
135     Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Item.WeakViewModel.ImplicitPin();
136     Если (OutlinerItem)
138       Объявляет — TViewModelPtr<ISelectableExtension> Selectable = Item.WeakViewModel.ImplicitPin();
139       Если (Selectable && !EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::PersistentSelection))
141         Вызывает UE_LOGF(LogSequencerCore, Warning, "Refusing to select item %ls because it is not selectable.", *OutlinerItem->GetLabel().ToString())
142         Переходит к следующей итерации — continue;
145       Вызывает OutlinerSelection->Select(OutlinerItem)
```

<a id="sym-1099165"></a>

## USequencerOutlinerScriptingObject::GetMuteNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 151 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetMuteNodes()
```

AST · строки 151–172

```
153 Объявляет — TArray<FSequencerViewModelScriptingStruct> MutedNodes;
155 Объявляет — using namespace UE::Sequencer;
156 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
157 Если (!Outliner)
159   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
160   Возвращает MutedNodes
163 Перебор — for (const TViewModelPtr<IMutableExtension>& Extension : Outliner->GetRootItem()->GetDescendantsOfType<IMutableExtension>(true))
165   Если (Extension.IsValid() && Extension->IsMuted())
167     Вызывает MutedNodes.Add(FSequencerViewModelScriptingStruct(Extension.AsModel()))
171 Возвращает MutedNodes
```

<a id="sym-1099166"></a>

## USequencerOutlinerScriptingObject::SetMuteNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 174 · function

```
void USequencerOutlinerScriptingObject::SetMuteNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInMuted)
```

AST · строки 174–191

```
176 Объявляет — using namespace UE::Sequencer;
178 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
180   Объявляет — TViewModelPtr<IMutableExtension> MutableItem = Item.WeakViewModel.ImplicitPin();
181   Если (MutableItem)
183     Вызывает MutableItem->SetIsMuted(bInMuted)
187 Если (TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin())
189   Вызывает Outliner->RequestUpdate()
```

<a id="sym-1099167"></a>

## USequencerOutlinerScriptingObject::GetSoloNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 193 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetSoloNodes()
```

AST · строки 193–214

```
195 Объявляет — TArray<FSequencerViewModelScriptingStruct> SoloNodes;
197 Объявляет — using namespace UE::Sequencer;
198 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
199 Если (!Outliner)
201   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
202   Возвращает SoloNodes
205 Перебор — for (const TViewModelPtr<ISoloableExtension>& Extension : Outliner->GetRootItem()->GetDescendantsOfType<ISoloableExtension>(true))
207   Если (Extension.IsValid() && Extension->IsSolo())
209     Вызывает SoloNodes.Add(FSequencerViewModelScriptingStruct(Extension.AsModel()))
213 Возвращает SoloNodes
```

<a id="sym-1099168"></a>

## USequencerOutlinerScriptingObject::SetSoloNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 216 · function

```
void USequencerOutlinerScriptingObject::SetSoloNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInSoloed)
```

AST · строки 216–233

```
218 Объявляет — using namespace UE::Sequencer;
220 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
222   Объявляет — TViewModelPtr<ISoloableExtension> SoloableItem = Item.WeakViewModel.ImplicitPin();
223   Если (SoloableItem)
225     Вызывает SoloableItem->SetIsSoloed(bInSoloed)
229 Если (TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin())
231   Вызывает Outliner->RequestUpdate()
```

<a id="sym-1099169"></a>

## USequencerOutlinerScriptingObject::GetDeactivatedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 235 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetDeactivatedNodes()
```

AST · строки 235–256

```
237 Объявляет — TArray<FSequencerViewModelScriptingStruct> DeactivatedNodes;
239 Объявляет — using namespace UE::Sequencer;
240 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
241 Если (!Outliner)
243   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
244   Возвращает DeactivatedNodes
247 Перебор — for (const TViewModelPtr<IDeactivatableExtension>& Extension : Outliner->GetRootItem()->GetDescendantsOfType<IDeactivatableExtension>(true))
249   Если (Extension.IsValid() && Extension->IsDeactivated())
251     Вызывает DeactivatedNodes.Add(FSequencerViewModelScriptingStruct(Extension.AsModel()))
255 Возвращает DeactivatedNodes
```

<a id="sym-1099170"></a>

## USequencerOutlinerScriptingObject::SetDeactivatedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 258 · function

```
void USequencerOutlinerScriptingObject::SetDeactivatedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInDeactivated)
```

AST · строки 258–270

```
260 Объявляет — using namespace UE::Sequencer;
262 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
264   Объявляет — TViewModelPtr<IDeactivatableExtension> DeactivatableItem = Item.WeakViewModel.ImplicitPin();
265   Если (DeactivatableItem)
267     Вызывает DeactivatableItem->SetIsDeactivated(bInDeactivated)
```

<a id="sym-1099171"></a>

## USequencerOutlinerScriptingObject::GetLockedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 272 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetLockedNodes()
```

AST · строки 272–293

```
274 Объявляет — TArray<FSequencerViewModelScriptingStruct> LockedNodes;
276 Объявляет — using namespace UE::Sequencer;
277 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
278 Если (!Outliner)
280   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
281   Возвращает LockedNodes
284 Перебор — for (const TViewModelPtr<ILockableExtension>& Extension : Outliner->GetRootItem()->GetDescendantsOfType<ILockableExtension>(true))
286   Если (Extension.IsValid() && Extension->GetLockState() == ELockableLockState::Locked)
288     Вызывает LockedNodes.Add(FSequencerViewModelScriptingStruct(Extension.AsModel()))
292 Возвращает LockedNodes
```

<a id="sym-1099172"></a>

## USequencerOutlinerScriptingObject::SetLockedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 295 · function

```
void USequencerOutlinerScriptingObject::SetLockedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInLocked)
```

AST · строки 295–307

```
297 Объявляет — using namespace UE::Sequencer;
299 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
301   Объявляет — TViewModelPtr<ILockableExtension> LockableItem = Item.WeakViewModel.ImplicitPin();
302   Если (LockableItem)
304     Вызывает LockableItem->SetIsLocked(bInLocked)
```

<a id="sym-1099173"></a>

## USequencerOutlinerScriptingObject::GetPinnedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 309 · function

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetPinnedNodes()
```

AST · строки 309–330

```
311 Объявляет — TArray<FSequencerViewModelScriptingStruct> PinnedNodes;
313 Объявляет — using namespace UE::Sequencer;
314 Объявляет — TViewModelPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
315 Если (!Outliner)
317   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
318   Возвращает PinnedNodes
321 Перебор — for (const TViewModelPtr<IPinnableExtension>& Extension : Outliner->GetRootItem()->GetDescendantsOfType<IPinnableExtension>(true))
323   Если (Extension.IsValid() && Extension->IsPinned())
325     Вызывает PinnedNodes.Add(FSequencerViewModelScriptingStruct(Extension.AsModel()))
329 Возвращает PinnedNodes
```

<a id="sym-1099174"></a>

## USequencerOutlinerScriptingObject::SetPinnedNodes

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 332 · function

```
void USequencerOutlinerScriptingObject::SetPinnedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInPinned)
```

AST · строки 332–344

```
334 Объявляет — using namespace UE::Sequencer;
336 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
338   Объявляет — TViewModelPtr<IPinnableExtension> PinnableItem = Item.WeakViewModel.ImplicitPin();
339   Если (PinnableItem)
341     Вызывает PinnableItem->SetPinned(bInPinned)
```

<a id="sym-1099175"></a>

## USequencerOutlinerScriptingObject::SetExpansion

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 346 · function

```
void USequencerOutlinerScriptingObject::SetExpansion(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bExpanded)
```

AST · строки 346–358

```
348 Объявляет — using namespace UE::Sequencer;
350 Перебор — for (const FSequencerViewModelScriptingStruct& Item : InNodes)
352   Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Item.WeakViewModel.ImplicitPin();
353   Если (OutlinerItem)
355     Вызывает OutlinerItem->SetExpansion(bExpanded)
```

<a id="sym-1099176"></a>

## USequencerOutlinerScriptingObject::IsExpanded

Source/Editor/SequencerCore/Private/Scripting/OutlinerScriptingObject.cpp, строка 360 · function

```
bool USequencerOutlinerScriptingObject::IsExpanded(FSequencerViewModelScriptingStruct InNode) const
```

AST · строки 360–372

```
362 Объявляет — using namespace UE::Sequencer;
364 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = InNode.WeakViewModel.ImplicitPin();
365 Если (OutlinerItem)
367   Возвращает OutlinerItem->IsExpanded()
370 Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("ViewModelNotValid", "View Model is no longer valid.").ToString(), ELogVerbosity::Error)
371 Возвращает false
```

<a id="sym-1099177"></a>

## USequencerScriptingLayer::Initialize

Source/Editor/SequencerCore/Private/Scripting/SequencerScriptingLayer.cpp, строка 12 · function

```
void USequencerScriptingLayer::Initialize(TSharedPtr<UE::Sequencer::FEditorViewModel> InViewModel)
```

AST · строки 12–16

```
14 Записывает в Outliner значение NewObject<USequencerOutlinerScriptingObject>(this, "Outliner")
15 Вызывает Outliner->Initialize(InViewModel->GetOutliner())
```

<a id="sym-1099178"></a>

## FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct

Source/Editor/SequencerCore/Private/Scripting/ViewModelScriptingStruct.cpp, строка 8 · function

```
FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct()
```

AST · строки 8–11

```
10 Записывает в Type значение "null"
```

<a id="sym-1099179"></a>

## FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct

Source/Editor/SequencerCore/Private/Scripting/ViewModelScriptingStruct.cpp, строка 13 · function

```
FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct(UE::Sequencer::FViewModelPtr InViewModel)
```

AST · строки 13–24

```
15 Если (InViewModel)
17   Записывает в WeakViewModel значение InViewModel
18   Записывает в Type значение InViewModel->GetTypeTable().GetTypeName()
20 Иначе
22   Записывает в Type значение "null"
```

<a id="sym-1099180"></a>

## USequencerViewModelStructExtensions::GetLabel

Source/Editor/SequencerCore/Private/Scripting/ViewModelScriptingStruct.cpp, строка 26 · function

```
FString USequencerViewModelStructExtensions::GetLabel(const FSequencerViewModelScriptingStruct & ViewModel)
```

AST · строки 26–32

```
28 Объявляет — using namespace UE::Sequencer;
30 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = ViewModel.WeakViewModel.ImplicitPin();
31 Возвращает Outliner ? Outliner->GetLabel().ToString() : FString()
```

<a id="sym-1099181"></a>

## USequencerViewModelStructExtensions::GetPath

Source/Editor/SequencerCore/Private/Scripting/ViewModelScriptingStruct.cpp, строка 34 · function

```
FString USequencerViewModelStructExtensions::GetPath(const FSequencerViewModelScriptingStruct & ViewModel)
```

AST · строки 34–40

```
36 Объявляет — using namespace UE::Sequencer;
38 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = ViewModel.WeakViewModel.ImplicitPin();
39 Возвращает Outliner ? Outliner->GetPathName(Outliner.AsModel()) : FString()
```

<a id="sym-1099182"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SequencerCore/Private/SequencerCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSequencerCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1099183"></a>

## UE::Sequencer::FSequencerCoreModule::RegisterModelType

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 22 · function

```
FDelegateHandle UE::Sequencer::FSequencerCoreModule::RegisterModelType(const TWeakObjectPtr<UClass> & WeakClass,TFunction<TSharedPtr<FViewModel> (UObject *)> FactoryFunctor)
```

AST · строки 22–31

```
24 Объявляет — TObjectKey<UClass> Key = WeakClass.Get();
25 Вызывает ensureMsgf(!ModelFactories.Contains(Key), TEXT("Attempting to register a duplicate model factory type"))
27 Объявляет — FDelegateHandle Handle(FDelegateHandle::GenerateNewHandle);
29 Вызывает ModelFactories.Add(Key, FFactoryEntry{ FactoryFunctor, Handle })
30 Возвращает Handle
```

<a id="sym-1099184"></a>

## UE::Sequencer::FSequencerCoreModule::UnRegisterModelType

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 33 · function

```
void UE::Sequencer::FSequencerCoreModule::UnRegisterModelType(FDelegateHandle Handle)
```

AST · строки 33–43

```
35 Цикл — for (auto It = ModelFactories.CreateIterator(); It; ++It)
37   Если (It->Value.Handle == Handle)
39     Вызывает It.RemoveCurrent()
40     Завершает вызов без значения
```

<a id="sym-1099185"></a>

## UE::Sequencer::FSequencerCoreModule::FactoryNewModel

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 45 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FSequencerCoreModule::FactoryNewModel(UObject * Object) const
```

AST · строки 45–65

```
47 Вызывает check(Object)
49 Объявляет — UClass* Class = Object->GetClass();
50 Цикл с условием — while (Class && Class != UObject::StaticClass())
52   Если (const FFactoryEntry* Factory = ModelFactories.Find(Class))
54     Объявляет — TSharedPtr<FViewModel> NewModel = Factory->Functor(Object);
55     Если (NewModel)
57       Возвращает NewModel
61   Записывает в Class значение Class->GetSuperClass()
64 Возвращает nullptr
```

<a id="sym-1099186"></a>

## UE::Sequencer::ISequencerCoreModule::InitializeObjectModel

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 79 · function

```
void UE::Sequencer::ISequencerCoreModule::InitializeObjectModel(const FViewModelPtr & ViewModel,UObject * Object)
```

AST · строки 79–85

```
81 Если (TViewModelPtr<IObjectModelExtension> ObjectModel = ViewModel.ImplicitCast())
83   Вызывает ObjectModel->InitializeObject(Object)
```

<a id="sym-1099187"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 92 · prototype

```
DEFINE_LOG_CATEGORY(LogSequencerCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1099188"></a>

## IMPLEMENT_MODULE

Source/Editor/SequencerCore/Private/SequencerCoreModule.cpp, строка 93 · prototype

```
IMPLEMENT_MODULE(UE::Sequencer::FSequencerCoreModule,SequencerCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1099189"></a>

## UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 11 · function

```
UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace(const FGeometry & AllottedGeometry,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

AST · строки 11–13

```
12 Инициализирует — : FTimeToPixelSpace(AllottedGeometry.GetLocalSize().X, InLocalViewRange, InTickResolution)
13 Пустое тело функции.
```

<a id="sym-1099190"></a>

## UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 15 · function

```
UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace(float WidthPx,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

AST · строки 15–24

```
16 Инициализирует — : TickResolution( InTickResolution )
18 Вызывает ensureMsgf(WidthPx >= 0, TEXT("Got negative pixel width!"))
19 Объявляет — const double VisibleWidth = InLocalViewRange.Size<double>();
21 Объявляет — const float MaxPixelsPerSecond = 1000.f;
22 Записывает в PixelsPerSecond значение VisibleWidth > 0 ? static_cast<float>(WidthPx / VisibleWidth) : MaxPixelsPerSecond
23 Записывает в PixelOffset значение -InLocalViewRange.GetLowerBoundValue() * PixelsPerSecond
```

<a id="sym-1099191"></a>

## UE::Sequencer::FTimeToPixelSpace::CreateNonLinear

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 26 · function

```
FTimeToPixelSpace UE::Sequencer::FTimeToPixelSpace::CreateNonLinear(TSharedPtr<INonLinearTimeTransform> InNonLinearTransform) const
```

AST · строки 26–31

```
28 Объявляет — FTimeToPixelSpace Copy = *this;
29 Записывает в Copy.NonLinearTransform значение InNonLinearTransform
30 Возвращает Copy
```

<a id="sym-1099192"></a>

## UE::Sequencer::FTimeToPixelSpace::SecondsToPixel

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 33 · function

```
float UE::Sequencer::FTimeToPixelSpace::SecondsToPixel(double Time) const
```

AST · строки 33–41

```
35 Если (NonLinearTransform)
37   Записывает в Time значение NonLinearTransform->SourceToView(Time)
40 Возвращает static_cast<float>(Time * PixelsPerSecond) + PixelOffset
```

<a id="sym-1099193"></a>

## UE::Sequencer::FTimeToPixelSpace::SecondsDeltaToPixel

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 44 · function

```
float UE::Sequencer::FTimeToPixelSpace::SecondsDeltaToPixel(double TimeDelta) const
```

AST · строки 44–47

```
46 Возвращает static_cast<float>(TimeDelta * PixelsPerSecond)
```

<a id="sym-1099194"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelToSeconds

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 50 · function

```
double UE::Sequencer::FTimeToPixelSpace::PixelToSeconds(float PixelX) const
```

AST · строки 50–59

```
52 Обновляет PixelX операцией -= с PixelOffset
53 Объявляет — double Result = (PixelX/PixelsPerSecond);
54 Если (NonLinearTransform)
56   Записывает в Result значение NonLinearTransform->ViewToSource(Result)
58 Возвращает Result
```

<a id="sym-1099195"></a>

## UE::Sequencer::FTimeToPixelSpace::FrameToPixel

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 62 · function

```
float UE::Sequencer::FTimeToPixelSpace::FrameToPixel(const FFrameTime & Time) const
```

Возвращает результат SecondsToPixel с аргументами Time / TickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SecondsToPixel(Time / TickResolution)
```

<a id="sym-1099196"></a>

## UE::Sequencer::FTimeToPixelSpace::FrameDeltaToPixel

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 68 · function

```
float UE::Sequencer::FTimeToPixelSpace::FrameDeltaToPixel(const FFrameTime & TimeDelta) const
```

AST · строки 68–71

```
70 Возвращает static_cast<float>((TimeDelta / TickResolution) * PixelsPerSecond)
```

<a id="sym-1099197"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelToFrame

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 74 · function

```
FFrameTime UE::Sequencer::FTimeToPixelSpace::PixelToFrame(float PixelX) const
```

AST · строки 74–77

```
76 Возвращает PixelToSeconds(PixelX) * TickResolution
```

<a id="sym-1099198"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelDeltaToFrame

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 80 · function

```
FFrameTime UE::Sequencer::FTimeToPixelSpace::PixelDeltaToFrame(float PixelDelta) const
```

AST · строки 80–83

```
82 Возвращает ( PixelDelta / PixelsPerSecond ) * TickResolution
```

<a id="sym-1099199"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelDeltaToSeconds

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 86 · function

```
double UE::Sequencer::FTimeToPixelSpace::PixelDeltaToSeconds(float PixelDelta) const
```

AST · строки 86–89

```
88 Возвращает ( PixelDelta / PixelsPerSecond )
```

<a id="sym-1099200"></a>

## UE::Sequencer::FTimeToPixelSpace::GetTickResolution

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 92 · function

```
FFrameRate UE::Sequencer::FTimeToPixelSpace::GetTickResolution() const
```

AST · строки 92–95

```
94 Возвращает TickResolution
```

<a id="sym-1099201"></a>

## UE::Sequencer::FTimeToPixelSpace::RelativeTo

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 98 · function

```
FTimeToPixelSpace UE::Sequencer::FTimeToPixelSpace::RelativeTo(const FFrameTime & FrameZero) const
```

AST · строки 98–110

```
100 Объявляет — FTimeToPixelSpace Copy = *this;
102 Объявляет — double ViewRangeStart = FrameZero / TickResolution;
103 Если (Copy.NonLinearTransform)
105   Записывает в ViewRangeStart значение Copy.NonLinearTransform->SourceToView(ViewRangeStart)
108 Записывает в Copy.PixelOffset значение -ViewRangeStart*PixelsPerSecond
109 Возвращает Copy
```

<a id="sym-1099202"></a>

## FTimeToPixel::RelativeTo

Source/Editor/SequencerCore/Private/TimeToPixel.cpp, строка 115 · function

```
FTimeToPixel FTimeToPixel::RelativeTo(const FFrameTime & FrameZero) const
```

AST · строки 115–126

```
117 Объявляет — FTimeToPixel Copy = *this;
118 Объявляет — double ViewRangeStart = FrameZero / TickResolution;
119 Если (Copy.NonLinearTransform)
121   Записывает в ViewRangeStart значение Copy.NonLinearTransform->SourceToView(ViewRangeStart)
124 Записывает в Copy.PixelOffset значение -ViewRangeStart*PixelsPerSecond
125 Возвращает Copy
```

<a id="sym-1099203"></a>

## UE::Sequencer::ISequencerCoreModule::RegisterModelType

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 33 · prototype

```
FDelegateHandle UE::Sequencer::ISequencerCoreModule::RegisterModelType(const TWeakObjectPtr<UClass> & WeakClass,TFunction<TSharedPtr<FViewModel> (UObject *)> FactoryFunctor)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099204"></a>

## UE::Sequencer::ISequencerCoreModule::UnRegisterModelType

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 41 · prototype

```
void UE::Sequencer::ISequencerCoreModule::UnRegisterModelType(FDelegateHandle Handle)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099205"></a>

## UE::Sequencer::ISequencerCoreModule::FactoryNewModel

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 50 · prototype

```
TSharedPtr<FViewModel> UE::Sequencer::ISequencerCoreModule::FactoryNewModel(UObject * Object) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099206"></a>

## UE::Sequencer::ISequencerCoreModule::RegisterModelType

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 63 · function

```
FDelegateHandle UE::Sequencer::ISequencerCoreModule::RegisterModelType(const TWeakObjectPtr<UClass> & WeakClass,TViewModelTypeID<T> Type)
```

AST · строки 63–74

```
65 Объявляет — auto Factory = [this, Type](UObject* Object) { TSharedPtr<T> NewViewModel = MakeShared<T>(); this->InitializeObjectModel(NewViewModel, Object); return NewViewModel; };
73 Возвращает RegisterModelType(WeakClass, Factory)
```

<a id="sym-1099207"></a>

## UE::Sequencer::ISequencerCoreModule::RegisterModelType::__anone84988e50102

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 66 · function

```
UE::Sequencer::ISequencerCoreModule::RegisterModelType::__anone84988e50102(UObject* Object)
```

Лямбда AST · строки 66–72

```
65 Захват лямбды — [this, Type]
67 Объявляет — TSharedPtr<T> NewViewModel = MakeShared<T>();
69 Вызывает this->InitializeObjectModel(NewViewModel, Object)
71 Возвращает NewViewModel
```

<a id="sym-1099208"></a>

## UE::Sequencer::ISequencerCoreModule::InitializeObjectModel

Source/Editor/SequencerCore/Public/ISequencerCoreModule.h, строка 79 · prototype

```
void UE::Sequencer::ISequencerCoreModule::InitializeObjectModel(const FViewModelPtr & ViewModel,UObject * Object)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099186)

<a id="sym-1099209"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::OnBeginDrag

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 35 · prototype

```
void UE::Sequencer::ISequencerEditToolDragOperation::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099210"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::OnDrag

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 44 · prototype

```
void UE::Sequencer::ISequencerEditToolDragOperation::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099211"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::OnEndDrag

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 52 · prototype

```
void UE::Sequencer::ISequencerEditToolDragOperation::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099212"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::GetCursor

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 55 · prototype

```
FCursorReply UE::Sequencer::ISequencerEditToolDragOperation::GetCursor() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099213"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::OnPaint

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 58 · prototype

```
int32 UE::Sequencer::ISequencerEditToolDragOperation::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099214"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::GetDragOwnerTrackModel

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 61 · function

```
TSharedPtr<FViewModel> UE::Sequencer::ISequencerEditToolDragOperation::GetDragOwnerTrackModel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-1099215"></a>

## UE::Sequencer::ISequencerEditToolDragOperation::~ISequencerEditToolDragOperation

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 66 · prototype

```
UE::Sequencer::ISequencerEditToolDragOperation::~ISequencerEditToolDragOperation()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099216"></a>

## UE::Sequencer::ISequencerEditTool::~ISequencerEditTool

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 76 · prototype

```
UE::Sequencer::ISequencerEditTool::~ISequencerEditTool()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099217"></a>

## UE::Sequencer::ISequencerEditTool::OnMouseCaptureLost

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 79 · function

```
void UE::Sequencer::ISequencerEditTool::OnMouseCaptureLost()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1099218"></a>

## UE::Sequencer::ISequencerEditTool::OnCursorQuery

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 81 · function

```
FCursorReply UE::Sequencer::ISequencerEditTool::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

AST с фрагментами · строки 81–87

```
84 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnCursorQuery(InGeometry, InPointerEvent);
86 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1099219"></a>

## UE::Sequencer::ISequencerEditTool::OnCursorQuery

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 90 · function

```
FCursorReply UE::Sequencer::ISequencerEditTool::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1099220"></a>

## UE::Sequencer::ISequencerEditTool::OnMouseEnter

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 93 · function

```
void UE::Sequencer::ISequencerEditTool::OnMouseEnter(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1099221"></a>

## UE::Sequencer::ISequencerEditTool::OnMouseLeave

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 96 · function

```
void UE::Sequencer::ISequencerEditTool::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1099222"></a>

## UE::Sequencer::ISequencerEditTool::OnKeyDown

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 99 · function

```
FReply UE::Sequencer::ISequencerEditTool::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FReply::Unhandled()
```

<a id="sym-1099223"></a>

## UE::Sequencer::ISequencerEditTool::OnKeyUp

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 102 · function

```
FReply UE::Sequencer::ISequencerEditTool::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает FReply::Unhandled()
```

<a id="sym-1099224"></a>

## UE::Sequencer::ISequencerEditTool::GetIdentifier

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 104 · prototype

```
FName UE::Sequencer::ISequencerEditTool::GetIdentifier() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099225"></a>

## UE::Sequencer::ISequencerEditTool::CanDeactivate

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 106 · function

```
bool UE::Sequencer::ISequencerEditTool::CanDeactivate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1099226"></a>

## UE::Sequencer::ISequencerEditTool::OnPaint

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 108 · prototype

```
int32 UE::Sequencer::ISequencerEditTool::OnPaint(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099227"></a>

## UE::Sequencer::ISequencerEditTool::GetDragHotspot

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 110 · function

```
TSharedPtr<ITrackAreaHotspot> UE::Sequencer::ISequencerEditTool::GetDragHotspot() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–110

```
110 Возвращает nullptr
```

<a id="sym-1099228"></a>

## UE::Sequencer::ISequencerEditTool::GetCurrentDragOperation

Source/Editor/SequencerCore/Public/ISequencerEditTool.h, строка 111 · function

```
ISequencerEditToolDragOperation * UE::Sequencer::ISequencerEditTool::GetCurrentDragOperation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–111

```
111 Возвращает nullptr
```

<a id="sym-1099229"></a>

## ISequencerInputHandler::~ISequencerInputHandler

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 15 · prototype

```
ISequencerInputHandler::~ISequencerInputHandler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099230"></a>

## ISequencerInputHandler::OnCursorQuery

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 17 · function

```
FCursorReply ISequencerInputHandler::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1099231"></a>

## ISequencerInputHandler::OnMouseEnter

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 19 · function

```
void ISequencerInputHandler::OnMouseEnter(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1099232"></a>

## ISequencerInputHandler::OnMouseLeave

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 20 · function

```
void ISequencerInputHandler::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1099233"></a>

## ISequencerInputHandler::OnMouseMove

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 21 · function

```
FReply ISequencerInputHandler::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FReply::Unhandled()
```

<a id="sym-1099234"></a>

## ISequencerInputHandler::OnMouseCaptureLost

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 22 · function

```
void ISequencerInputHandler::OnMouseCaptureLost()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1099235"></a>

## ISequencerInputHandler::OnMouseButtonDown

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 24 · function

```
FReply ISequencerInputHandler::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FReply::Unhandled()
```

<a id="sym-1099236"></a>

## ISequencerInputHandler::OnMouseButtonUp

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 25 · function

```
FReply ISequencerInputHandler::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FReply::Unhandled()
```

<a id="sym-1099237"></a>

## ISequencerInputHandler::OnMouseButtonDoubleClick

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 26 · function

```
FReply ISequencerInputHandler::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FReply::Unhandled()
```

<a id="sym-1099238"></a>

## ISequencerInputHandler::OnMouseWheel

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 27 · function

```
FReply ISequencerInputHandler::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FReply::Unhandled()
```

<a id="sym-1099239"></a>

## ISequencerInputHandler::OnKeyDown

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 29 · function

```
FReply ISequencerInputHandler::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FReply::Unhandled()
```

<a id="sym-1099240"></a>

## ISequencerInputHandler::OnKeyUp

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 30 · function

```
FReply ISequencerInputHandler::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FReply::Unhandled()
```

<a id="sym-1099241"></a>

## ISequencerInputHandler::OnFocusLost

Source/Editor/SequencerCore/Public/ISequencerInputHandler.h, строка 32 · function

```
void ISequencerInputHandler::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1099242"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 27 · prototype

```
UE::Sequencer::FCastableTypeTable::FCastableTypeTable(uint8 * InTypeMaskStorage)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098607)

<a id="sym-1099243"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 29 · prototype

```
UE::Sequencer::FCastableTypeTable::FCastableTypeTable(const FCastableTypeTable &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099244"></a>

## UE::Sequencer::FCastableTypeTable::operator =

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 30 · prototype

```
void UE::Sequencer::FCastableTypeTable::operator =(const FCastableTypeTable &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099245"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 31 · prototype

```
UE::Sequencer::FCastableTypeTable::FCastableTypeTable(FCastableTypeTable &&)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099246"></a>

## UE::Sequencer::FCastableTypeTable::operator =

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 32 · prototype

```
void UE::Sequencer::FCastableTypeTable::operator =(FCastableTypeTable &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099247"></a>

## UE::Sequencer::FCastableTypeTable::MakeTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 39 · function

```
FCastableTypeTable * UE::Sequencer::FCastableTypeTable::MakeTypeTable(const void * Unused,uint32 TypeID,FName InName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-1099248"></a>

## UE::Sequencer::FCastableTypeTable::MakeTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 44 · function

```
FCastableTypeTable * UE::Sequencer::FCastableTypeTable::MakeTypeTable(const ICastable * Unused,uint32 TypeID,FName InName)
```

AST · строки 44–49

```
46 Объявляет — FCastableTypeTableGenerator Generator;
47 Вызывает Generator.Generate<T>()
48 Возвращает Generator.Commit(TypeID, InName)
```

<a id="sym-1099249"></a>

## UE::Sequencer::FCastableTypeTable::MakeTypeTable

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 51 · function

```
FCastableTypeTable * UE::Sequencer::FCastableTypeTable::MakeTypeTable(const IDynamicExtension * Unused,uint32 TypeID,FName InName)
```

AST · строки 51–56

```
53 Объявляет — FCastableTypeTableGenerator Generator;
54 Вызывает Generator.Generate<T>()
55 Возвращает Generator.Commit(TypeID, InName)
```

<a id="sym-1099250"></a>

## UE::Sequencer::FCastableTypeTable::FindTypeByName

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 61 · prototype

```
const FCastableTypeTable * UE::Sequencer::FCastableTypeTable::FindTypeByName(FName InName)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098609)

Комментарий исходника

```
Attempt to locate a type table by its C++ name
```

<a id="sym-1099251"></a>

## UE::Sequencer::FCastableTypeTable::Cast

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 70 · function

```
const void * UE::Sequencer::FCastableTypeTable::Cast(const ICastable * BasePtr,uint32 ToType) const
```

Возвращает результат CastImpl с аргументами BasePtr, ToType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает CastImpl(BasePtr, ToType)
```

<a id="sym-1099252"></a>

## UE::Sequencer::FCastableTypeTable::Cast

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 82 · function

```
const void * UE::Sequencer::FCastableTypeTable::Cast(const IDynamicExtension * BasePtr,uint32 ToType) const
```

Возвращает результат CastImpl с аргументами BasePtr, ToType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает CastImpl(BasePtr, ToType)
```

<a id="sym-1099253"></a>

## UE::Sequencer::FCastableTypeTable::GetTypeName

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 90 · function

```
FName UE::Sequencer::FCastableTypeTable::GetTypeName() const
```

AST · строки 90–93

```
92 Возвращает ThisTypeName
```

<a id="sym-1099254"></a>

## UE::Sequencer::FCastableTypeTable::GetTypeID

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 100 · function

```
uint32 UE::Sequencer::FCastableTypeTable::GetTypeID() const
```

AST · строки 100–103

```
102 Возвращает ThisTypeID
```

<a id="sym-1099255"></a>

## UE::Sequencer::FCastableTypeTable::CastImpl

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 110 · function

```
const void * UE::Sequencer::FCastableTypeTable::CastImpl(const void * BasePtr,uint32 ToType) const
```

AST · строки 110–118

```
112 Объявляет — const int32 SparseTypeIndex = TypeMask.GetSparseBucketIndex(ToType);
113 Если (SparseTypeIndex != INDEX_NONE)
115   Возвращает static_cast<const uint8*>(BasePtr) + StaticTypeOffsets[SparseTypeIndex]
117 Возвращает nullptr
```

<a id="sym-1099256"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Generate

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 129 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Generate()
```

AST · строки 129–136

```
133 Объявляет — const int16 StartOffset = ComputeStartOffset<T>((T*)0);
134 Вызывает AddStaticType<T>((T*)nullptr, StartOffset)
135 Вызывает ConsumeImplements<T>((T*)nullptr, StartOffset)
```

<a id="sym-1099257"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Commit

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 139 · prototype

```
FCastableTypeTable * UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::Commit(uint32 TypeID,FName InName)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098608)

Комментарий исходника

```
Commit this generator to its final form
```

<a id="sym-1099258"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ClassOffsetFrom

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 147 · function

```
int16 UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ClassOffsetFrom()
```

AST · строки 147–157

```
149 Объявляет — alignas(FromType) uint8 Buffer[sizeof(FromType)];
151 Объявляет — FromType* From = reinterpret_cast<FromType*>(Buffer);
152 Объявляет — ToType* To = static_cast<ToType*>(From);
154 Объявляет — const int32 Offset = static_cast<int32>((uint8*)To - (uint8*)From);
155 Вызывает checkf(Offset >= std::numeric_limits<int16>::lowest() && Offset <= std::numeric_limits<int16>::max(), TEXT("Class offset is too large to be supported by ICastable"))
156 Возвращает static_cast<int16>(Offset)
```

<a id="sym-1099259"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ComputeStartOffset

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 165 · function

```
int16 UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ComputeStartOffset(const ICastable *)
```

AST · строки 165–168

```
167 Возвращает ClassOffsetFrom<ICastable, T>()
```

<a id="sym-1099260"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ComputeStartOffset

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 176 · function

```
int16 UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ComputeStartOffset(const IDynamicExtension *)
```

AST · строки 176–179

```
178 Возвращает ClassOffsetFrom<IDynamicExtension, T>()
```

<a id="sym-1099261"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ByteSize

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 181 · function

```
uint32 UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ByteSize() const
```

AST · строки 181–184

```
183 Возвращает sizeof(FCastableTypeTable) + sizeof(int16)*StaticTypeOffsets.Num() + sizeof(uint8)*StaticTypeOffsets.Num()
```

<a id="sym-1099262"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 187 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements(T *,int16 StartOffset)
```

AST · строки 187–190

```
189 Вызывает ConsumeImplementsImpl<StartClass>((typename T::Implements*)nullptr, StartOffset)
```

<a id="sym-1099263"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 193 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements(...)
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-1099264"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplementsImpl

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 198 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplementsImpl(TImplements<Types...> *,int16 StartOffset)
```

AST · строки 198–202

```
200 Операция — (AddStaticType<StartClass>((Types*)nullptr, StartOffset), ...)
201 Операция — (ConsumeImplements<StartClass>((Types*)nullptr, StartOffset), ...)
```

<a id="sym-1099265"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 205 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::ConsumeImplements(void *,int16 StartOffset)
```

AST · строки 205–207

```
206 Пустое тело функции.
```

<a id="sym-1099266"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::AddStaticType

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 210 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::AddStaticType(T *,int16 StartOffset)
```

AST · строки 210–222

```
212 Объявляет — using namespace UE::MovieScene;
214 Объявляет — TViewModelTypeID<T>& ID = T::ID;
216 Объявляет — int16 OffsetFromBase = StartOffset + ClassOffsetFrom<StartClass, T>();
217 Если (TypeMask.SetBit(ID.GetTypeID()) == ESparseBitSetBitResult::NewlySet)
219   Объявляет — int32 SparseIndex = TypeMask.GetSparseBucketIndex(ID.GetTypeID());
220   Вызывает StaticTypeOffsets.Insert(OffsetFromBase, SparseIndex)
```

<a id="sym-1099267"></a>

## UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::AddStaticType

Source/Editor/SequencerCore/Public/MVVM/CastableTypeTable.h, строка 225 · function

```
void UE::Sequencer::FCastableTypeTable::FCastableTypeTableGenerator::AddStaticType(void *,int16 StartOffset)
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-1099268"></a>

## UE::Sequencer::IDynamicExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 39 · prototype

```
UE::Sequencer::IDynamicExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDynamicExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099269"></a>

## UE::Sequencer::IDynamicExtension::OnCreated

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 44 · function

```
void UE::Sequencer::IDynamicExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1099270"></a>

## UE::Sequencer::IDynamicExtension::OnPostInitialize

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 46 · function

```
void UE::Sequencer::IDynamicExtension::OnPostInitialize()
```

Передаёт управление OnReinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает OnReinitialize()
```

<a id="sym-1099271"></a>

## UE::Sequencer::IDynamicExtension::OnReinitialize

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 48 · function

```
void UE::Sequencer::IDynamicExtension::OnReinitialize()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1099272"></a>

## UE::Sequencer::DECLARE_DELEGATE_OneParam

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 51 · prototype

```
UE::Sequencer::DECLARE_DELEGATE_OneParam(FDynamicExtensionCallback,TSharedRef<FViewModel>)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FDynamicExtensionCallback,TSharedRef<FViewModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1099273"></a>

## UE::Sequencer::FDynamicExtensionContainer::~FDynamicExtensionContainer

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 61 · prototype

```
UE::Sequencer::FDynamicExtensionContainer::~FDynamicExtensionContainer()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099274"></a>

## UE::Sequencer::FDynamicExtensionContainer::FDynamicExtensionContainer

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 63 · prototype

```
UE::Sequencer::FDynamicExtensionContainer::FDynamicExtensionContainer()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099275"></a>

## UE::Sequencer::FDynamicExtensionContainer::FDynamicExtensionContainer

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 65 · prototype

```
UE::Sequencer::FDynamicExtensionContainer::FDynamicExtensionContainer(const FDynamicExtensionContainer &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099276"></a>

## UE::Sequencer::FDynamicExtensionContainer::operator =

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 66 · prototype

```
FDynamicExtensionContainer & UE::Sequencer::FDynamicExtensionContainer::operator =(const FDynamicExtensionContainer &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099277"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamic

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 73 · function

```
UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API (,FDynamicExtensionContainer)const T * UE::Sequencer::FDynamicExtensionContainer::CastDynamic() const
```

AST · строки 73–77

```
75 Объявляет — const void* Result = CastDynamic(T::ID);
76 Возвращает static_cast<const T*>(Result)
```

<a id="sym-1099278"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 80 · function

```
const T * UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked() const
```

AST · строки 80–84

```
82 Объявляет — const void* Result = CastDynamicChecked(T::ID);
83 Возвращает static_cast<const T*>(Result)
```

<a id="sym-1099279"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamic

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 87 · function

```
T * UE::Sequencer::FDynamicExtensionContainer::CastDynamic()
```

AST · строки 87–90

```
89 Возвращает const_cast<T*>(const_cast<const FDynamicExtensionContainer*>(this)->CastDynamic<T>())
```

<a id="sym-1099280"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 93 · function

```
T * UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked()
```

AST · строки 93–96

```
95 Возвращает const_cast<T*>(const_cast<const FDynamicExtensionContainer*>(this)->CastDynamicChecked<T>())
```

<a id="sym-1099281"></a>

## UE::Sequencer::FDynamicExtensionContainer::FilterDynamic

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 99 · function

```
TDynamicExtensionContainerIteratorProxy<T> UE::Sequencer::FDynamicExtensionContainer::FilterDynamic()
```

AST · строки 99–102

```
101 Возвращает TDynamicExtensionContainerIteratorProxy<T>(this)
```

<a id="sym-1099282"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamic

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 104 · prototype

```
const void * UE::Sequencer::FDynamicExtensionContainer::CastDynamic(FViewModelTypeID Type) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098529)

<a id="sym-1099283"></a>

## UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 105 · prototype

```
void UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension(FViewModelTypeID Type)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098530)

<a id="sym-1099284"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 107 · function

```
const void * UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked(FViewModelTypeID Type) const
```

AST · строки 107–112

```
109 Объявляет — const void* Result = CastDynamic(Type);
110 Вызывает check(Result)
111 Возвращает Result
```

<a id="sym-1099285"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamic

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 114 · function

```
void * UE::Sequencer::FDynamicExtensionContainer::CastDynamic(FViewModelTypeID Type)
```

AST · строки 114–117

```
116 Возвращает const_cast<void*>(const_cast<const FDynamicExtensionContainer*>(this)->CastDynamic(Type))
```

<a id="sym-1099286"></a>

## UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 119 · function

```
void * UE::Sequencer::FDynamicExtensionContainer::CastDynamicChecked(FViewModelTypeID Type)
```

AST · строки 119–124

```
121 Объявляет — void* Result = CastDynamic(Type);
122 Вызывает check(Result)
123 Возвращает Result
```

<a id="sym-1099287"></a>

## UE::Sequencer::FDynamicExtensionContainer::AddDynamicExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 129 · function

```
T & UE::Sequencer::FDynamicExtensionContainer::AddDynamicExtension(TSharedRef<FViewModel> InOwner,InArgTypes &&...Args)
```

Границы Ctags · строки 129–141

```
131 Объявляет — T* Existing = CastDynamic<T>();
132 Если (Existing)
134   Возвращает static_cast<T&>(*Existing)
137 Объявляет — TSharedRef<T> NewExtension = MakeShared<T>(Forward<InArgTypes>(Args)...);
138 Вызывает DynamicExtensions.Emplace(FDynamicExtensionInfo{ T::ID.GetTypeTable(), NewExtension })
139 Вызывает NewExtension->OnCreated(InOwner)
140 Возвращает NewExtension.Get()
```

<a id="sym-1099288"></a>

## UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 144 · function

```
void UE::Sequencer::FDynamicExtensionContainer::RemoveDynamicExtension()
```

Передаёт управление RemoveDynamicExtension с аргументами T::ID. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает RemoveDynamicExtension(T::ID)
```

<a id="sym-1099289"></a>

## UE::Sequencer::FDynamicExtensionContainer::PostInitializeExtensions

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 149 · function

```
void UE::Sequencer::FDynamicExtensionContainer::PostInitializeExtensions()
```

AST · строки 149–167

```
152 Цикл — for (int32 Index = 0; Index < DynamicExtensions.Num(); ++Index)
154   Если (DynamicExtensions[Index].Extension)
156     Вызывает DynamicExtensions[Index].Extension->OnPostInitialize()
160 Цикл — for (int32 Index = DynamicExtensions.Num()-1; Index >= 0; --Index)
162   Если (!DynamicExtensions[Index].Extension)
164     Вызывает DynamicExtensions.RemoveAtSwap(Index, 1)
```

<a id="sym-1099290"></a>

## UE::Sequencer::FDynamicExtensionContainer::ReinitializeExtensions

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 169 · function

```
void UE::Sequencer::FDynamicExtensionContainer::ReinitializeExtensions()
```

AST · строки 169–187

```
172 Цикл — for (int32 Index = 0; Index < DynamicExtensions.Num(); ++Index)
174   Если (DynamicExtensions[Index].Extension)
176     Вызывает DynamicExtensions[Index].Extension->OnReinitialize()
180 Цикл — for (int32 Index = DynamicExtensions.Num()-1; Index >= 0; --Index)
182   Если (!DynamicExtensions[Index].Extension)
184     Вызывает DynamicExtensions.RemoveAtSwap(Index, 1)
```

<a id="sym-1099291"></a>

## UE::Sequencer::FDynamicExtensionContainerIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 205 · function

```
UE::Sequencer::FDynamicExtensionContainerIterator::operator bool() const
```

Границы Ctags · строки 205–208

```
207 Возвращает (bool)Iterator
```

<a id="sym-1099292"></a>

## UE::Sequencer::FDynamicExtensionContainerIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 210 · prototype

```
FDynamicExtensionContainerIterator & UE::Sequencer::FDynamicExtensionContainerIterator::operator ++()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098532)

<a id="sym-1099293"></a>

## UE::Sequencer::FDynamicExtensionContainerIterator::FDynamicExtensionContainerIterator

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 219 · prototype

```
UE::Sequencer::FDynamicExtensionContainerIterator::FDynamicExtensionContainerIterator(IteratorType && InIterator,FViewModelTypeID InType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098531)

<a id="sym-1099294"></a>

## UE::Sequencer::TDynamicExtensionContainerIteratorProxy::begin

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 229 · function

```
TDynamicExtensionContainerIterator<T> UE::Sequencer::TDynamicExtensionContainerIteratorProxy::begin()
```

AST · строки 229–229

```
229 Возвращает TDynamicExtensionContainerIterator<T>(IteratorType(Container->DynamicExtensions))
```

<a id="sym-1099295"></a>

## UE::Sequencer::TDynamicExtensionContainerIteratorProxy::end

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 230 · function

```
TDynamicExtensionContainerIterator<T> UE::Sequencer::TDynamicExtensionContainerIteratorProxy::end()
```

AST · строки 230–230

```
230 Возвращает TDynamicExtensionContainerIterator<T>(IteratorType(Container->DynamicExtensions, Container->DynamicExtensions.Num()))
```

<a id="sym-1099296"></a>

## UE::Sequencer::TDynamicExtensionContainerIteratorProxy::TDynamicExtensionContainerIteratorProxy

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 237 · function

```
UE::Sequencer::TDynamicExtensionContainerIteratorProxy::TDynamicExtensionContainerIteratorProxy(FDynamicExtensionContainer * InContainer)
```

AST · строки 237–239

```
238 Инициализирует — : Container(InContainer)
239 Пустое тело функции.
```

<a id="sym-1099297"></a>

## UE::Sequencer::TDynamicExtensionContainerIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 247 · function

```
T & UE::Sequencer::TDynamicExtensionContainerIterator::operator *() const
```

Границы Ctags · строки 247–251

```
249 Вызывает check(CurrentExtension)
250 Возвращает *static_cast<T*>(CurrentExtension)
```

<a id="sym-1099298"></a>

## UE::Sequencer::TDynamicExtensionContainerIterator::TDynamicExtensionContainerIterator

Source/Editor/SequencerCore/Public/MVVM/Extensions/DynamicExtensionContainer.h, строка 256 · function

```
UE::Sequencer::TDynamicExtensionContainerIterator::TDynamicExtensionContainerIterator(FDynamicExtensionContainerIterator::IteratorType InIterator)
```

AST · строки 256–258

```
257 Инициализирует — : FDynamicExtensionContainerIterator(MoveTemp(InIterator), T::ID)
258 Пустое тело функции.
```

<a id="sym-1099299"></a>

## UE::Sequencer::CombinePropagatedChildFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 21 · function

```
EnumType UE::Sequencer::CombinePropagatedChildFlags(EnumType ParentFlags,EnumType CombinedChildFlags)
```

AST · строки 21–24

```
23 Возвращает ParentFlags | CombinedChildFlags
```

<a id="sym-1099300"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 26 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FPreUpdateCachesEvent,FViewModelPtr)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreUpdateCachesEvent,FViewModelPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1099301"></a>

## UE::Sequencer::IHierarchicalCache::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 32 · prototype

```
UE::Sequencer::IHierarchicalCache::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IHierarchicalCache)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099302"></a>

## UE::Sequencer::IHierarchicalCache::BeginUpdate

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 36 · prototype

```
void UE::Sequencer::IHierarchicalCache::BeginUpdate()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099303"></a>

## UE::Sequencer::IHierarchicalCache::PreVisitChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 37 · prototype

```
void UE::Sequencer::IHierarchicalCache::PreVisitChildren(const FViewModelPtr & ViewModel)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099304"></a>

## UE::Sequencer::IHierarchicalCache::PostVisitChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 38 · prototype

```
void UE::Sequencer::IHierarchicalCache::PostVisitChildren(const FViewModelPtr & ViewModel)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099305"></a>

## UE::Sequencer::IHierarchicalCache::EndUpdate

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 39 · prototype

```
void UE::Sequencer::IHierarchicalCache::EndUpdate()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099306"></a>

## UE::Sequencer::FHierarchicalCacheExtension::~FHierarchicalCacheExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 48 · prototype

```
UE_API UE::Sequencer::FHierarchicalCacheExtension::~FHierarchicalCacheExtension()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098534)

<a id="sym-1099307"></a>

## UE::Sequencer::FHierarchicalCacheExtension::Initialize

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 52 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::Initialize(const FViewModelPtr & InRootModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098536)

<a id="sym-1099308"></a>

## UE::Sequencer::FHierarchicalCacheExtension::OnCreated

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 54 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098535)

<a id="sym-1099309"></a>

## UE::Sequencer::FHierarchicalCacheExtension::OnHierarchyUpdated

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::OnHierarchyUpdated()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098537)

<a id="sym-1099310"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 58 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlags()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098538)

<a id="sym-1099311"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateAllCachedFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 59 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::UpdateAllCachedFlags(const FViewModelPtr & ViewModel,TArrayView<IHierarchicalCache * const> HierarchicalCaches)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098539)

<a id="sym-1099312"></a>

## UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 63 · prototype

```
UE_API void UE::Sequencer::FHierarchicalCacheExtension::UpdateCachedFlagsForModel(const FViewModelPtr & ViewModel,TArrayView<IHierarchicalCache * const> HierarchicalCaches)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098540)

<a id="sym-1099313"></a>

## UE::Sequencer::TFlagStateCacheExtension::~TFlagStateCacheExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 83 · prototype

```
UE::Sequencer::TFlagStateCacheExtension::~TFlagStateCacheExtension()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099314"></a>

## UE::Sequencer::TFlagStateCacheExtension::GetRootFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 85 · function

```
FlagsType UE::Sequencer::TFlagStateCacheExtension::GetRootFlags() const
```

AST · строки 85–88

```
87 Возвращает RootFlags
```

<a id="sym-1099315"></a>

## UE::Sequencer::TFlagStateCacheExtension::GetCachedFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 89 · function

```
FlagsType UE::Sequencer::TFlagStateCacheExtension::GetCachedFlags(const FViewModelPtr & ViewModel) const
```

AST · строки 89–92

```
91 Возвращает GetCachedFlags(ViewModel->GetModelID())
```

<a id="sym-1099316"></a>

## UE::Sequencer::TFlagStateCacheExtension::GetCachedFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 93 · function

```
FlagsType UE::Sequencer::TFlagStateCacheExtension::GetCachedFlags(uint32 InModelID) const
```

Возвращает результат CachedFlagsFromNodeID.FindRef с аргументами InModelID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает CachedFlagsFromNodeID.FindRef(InModelID)
```

<a id="sym-1099317"></a>

## UE::Sequencer::TFlagStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 100 · prototype

```
FlagsType UE::Sequencer::TFlagStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099318"></a>

## UE::Sequencer::TFlagStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 101 · function

```
void UE::Sequencer::TFlagStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,FlagsType & OutThisModelFlags,FlagsType & OutPropagateToParentFlags)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1099319"></a>

## UE::Sequencer::TFlagStateCacheExtension::BeginUpdate

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 105 · function

```
void UE::Sequencer::TFlagStateCacheExtension::BeginUpdate()
```

AST · строки 105–110

```
107 Вызывает CachedFlagsFromNodeID.Empty()
108 Вызывает IndividualItemFlags.Emplace(FlagsType::None)
109 Вызывает AccumulatedChildFlags.Emplace(FlagsType::None)
```

<a id="sym-1099320"></a>

## UE::Sequencer::TFlagStateCacheExtension::PreVisitChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 111 · function

```
void UE::Sequencer::TFlagStateCacheExtension::PreVisitChildren(const FViewModelPtr & ViewModel)
```

AST · строки 111–116

```
113 Объявляет — FlagsType ThisModelFlags = ComputeFlagsForModel(ViewModel);
114 Вызывает IndividualItemFlags.Emplace(ThisModelFlags)
115 Вызывает AccumulatedChildFlags.Emplace(FlagsType::None)
```

<a id="sym-1099321"></a>

## UE::Sequencer::TFlagStateCacheExtension::PostVisitChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 117 · function

```
void UE::Sequencer::TFlagStateCacheExtension::PostVisitChildren(const FViewModelPtr & ViewModel)
```

AST · строки 117–131

```
119 Объявляет — FlagsType ThisModelFlags = IndividualItemFlags.Pop();
120 Объявляет — FlagsType FlagsPropagatedFromChildren = AccumulatedChildFlags.Pop();
122 Записывает в ThisModelFlags значение CombinePropagatedChildFlags(ThisModelFlags, FlagsPropagatedFromChildren)
123 Вызывает PostComputeChildrenFlags(ViewModel, ThisModelFlags, AccumulatedChildFlags.Last())
125 Обновляет AccumulatedChildFlags.Last() операцией |= с (ThisModelFlags & FlagsType::InheritedFromChildren)
127 Если (ThisModelFlags != FlagsType::None)
129   Вызывает CachedFlagsFromNodeID.Add(ViewModel->GetModelID(), ThisModelFlags)
```

<a id="sym-1099322"></a>

## UE::Sequencer::TFlagStateCacheExtension::EndUpdate

Source/Editor/SequencerCore/Public/MVVM/Extensions/HierarchicalCacheExtension.h, строка 132 · function

```
void UE::Sequencer::TFlagStateCacheExtension::EndUpdate()
```

AST · строки 132–139

```
134 Записывает в RootFlags значение AccumulatedChildFlags.Last()
135 Вызывает AccumulatedChildFlags.Empty()
136 Вызывает IndividualItemFlags.Empty()
138 Вызывает CachedFlagsFromNodeID.Shrink()
```

<a id="sym-1099323"></a>

## UE::Sequencer::IDeactivatableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 26 · prototype

```
UE::Sequencer::IDeactivatableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDeactivatableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099324"></a>

## UE::Sequencer::IDeactivatableExtension::~IDeactivatableExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 28 · prototype

```
UE::Sequencer::IDeactivatableExtension::~IDeactivatableExtension()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099325"></a>

## UE::Sequencer::IDeactivatableExtension::IsDeactivated

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 31 · prototype

```
bool UE::Sequencer::IDeactivatableExtension::IsDeactivated() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099326"></a>

## UE::Sequencer::IDeactivatableExtension::SetIsDeactivated

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 34 · prototype

```
void UE::Sequencer::IDeactivatableExtension::SetIsDeactivated(const bool bInIsDeactivated)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099327"></a>

## UE::Sequencer::IDeactivatableExtension::IsInheritable

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 37 · function

```
bool UE::Sequencer::IDeactivatableExtension::IsInheritable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1099328"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 56 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(ECachedDeactiveState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099329"></a>

## UE::Sequencer::FDeactiveStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 64 · prototype

```
UE::Sequencer::FDeactiveStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FDeactiveStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099330"></a>

## UE::Sequencer::FDeactiveStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 67 · prototype

```
UE_API ECachedDeactiveState UE::Sequencer::FDeactiveStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098542)

<a id="sym-1099331"></a>

## UE::Sequencer::FDeactiveStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeactivatableExtension.h, строка 68 · prototype

```
UE_API void UE::Sequencer::FDeactiveStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedDeactiveState & OutThisModelFlags,ECachedDeactiveState & OutPropagateToParentFlags)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098543)

<a id="sym-1099332"></a>

## UE::Sequencer::IDeletableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeletableExtension.h, строка 20 · prototype

```
UE::Sequencer::IDeletableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDeletableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099333"></a>

## UE::Sequencer::IDeletableExtension::CanDelete

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeletableExtension.h, строка 24 · prototype

```
bool UE::Sequencer::IDeletableExtension::CanDelete(FText * OutErrorMessage) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099334"></a>

## UE::Sequencer::IDeletableExtension::Delete

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDeletableExtension.h, строка 25 · prototype

```
void UE::Sequencer::IDeletableExtension::Delete()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099335"></a>

## UE::Sequencer::IDimmableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDimmableExtension.h, строка 19 · prototype

```
UE::Sequencer::IDimmableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDimmableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099336"></a>

## UE::Sequencer::IDimmableExtension::IsDimmed

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDimmableExtension.h, строка 23 · prototype

```
bool UE::Sequencer::IDimmableExtension::IsDimmed() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099337"></a>

## UE::Sequencer::IDraggableOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableOutlinerExtension.h, строка 25 · prototype

```
UE::Sequencer::IDraggableOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDraggableOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099338"></a>

## UE::Sequencer::IDraggableOutlinerExtension::CanDrag

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableOutlinerExtension.h, строка 30 · prototype

```
bool UE::Sequencer::IDraggableOutlinerExtension::CanDrag() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099339"></a>

## UE::Sequencer::IDragOperation::~IDragOperation

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 26 · prototype

```
UE::Sequencer::IDragOperation::~IDragOperation()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099340"></a>

## UE::Sequencer::IDragOperation::AddSnapTime

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 29 · prototype

```
void UE::Sequencer::IDragOperation::AddSnapTime(FFrameNumber SnapTime)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099341"></a>

## UE::Sequencer::IDragOperation::AddModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 32 · prototype

```
void UE::Sequencer::IDragOperation::AddModel(TSharedPtr<FViewModel> Model)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099342"></a>

## UE::Sequencer::IDraggableTrackAreaExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 42 · prototype

```
UE::Sequencer::IDraggableTrackAreaExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDraggableTrackAreaExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099343"></a>

## UE::Sequencer::IDraggableTrackAreaExtension::CanDrag

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 47 · prototype

```
bool UE::Sequencer::IDraggableTrackAreaExtension::CanDrag() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099344"></a>

## UE::Sequencer::IDraggableTrackAreaExtension::OnBeginDrag

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 49 · prototype

```
void UE::Sequencer::IDraggableTrackAreaExtension::OnBeginDrag(IDragOperation & DragOperation)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099345"></a>

## UE::Sequencer::IDraggableTrackAreaExtension::OnEndDrag

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDraggableTrackAreaExtension.h, строка 51 · prototype

```
void UE::Sequencer::IDraggableTrackAreaExtension::OnEndDrag(IDragOperation & DragOperation)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099346"></a>

## UE::Sequencer::IDroppableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDroppableExtension.h, строка 25 · prototype

```
UE::Sequencer::IDroppableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IDroppableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099347"></a>

## UE::Sequencer::IDroppableExtension::CanAcceptDrag

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDroppableExtension.h, строка 30 · prototype

```
bool UE::Sequencer::IDroppableExtension::CanAcceptDrag(IDragOperation & DragOperation,FText * OutInfo) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099348"></a>

## UE::Sequencer::IDroppableExtension::OnHover

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDroppableExtension.h, строка 31 · prototype

```
void UE::Sequencer::IDroppableExtension::OnHover(IDragOperation & DragOperation)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099349"></a>

## UE::Sequencer::IDroppableExtension::ProcessDragOperation

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDroppableExtension.h, строка 32 · prototype

```
void UE::Sequencer::IDroppableExtension::ProcessDragOperation(IDragOperation & DragOperation)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099350"></a>

## UE::Sequencer::IDroppableExtension::OnUnhover

Source/Editor/SequencerCore/Public/MVVM/Extensions/IDroppableExtension.h, строка 33 · prototype

```
void UE::Sequencer::IDroppableExtension::OnUnhover(IDragOperation & DragOperation)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099351"></a>

## UE::Sequencer::FVirtualGeometry::FVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 22 · function

```
UE::Sequencer::FVirtualGeometry::FVirtualGeometry()
```

AST · строки 22–24

```
23 Инициализирует — : Top(0.f), Height(0.f), NestedBottom(0.f)
24 Пустое тело функции.
```

<a id="sym-1099352"></a>

## UE::Sequencer::FVirtualGeometry::FVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 26 · function

```
UE::Sequencer::FVirtualGeometry::FVirtualGeometry(float InTop,float InHeight,float InNestedBottom)
```

AST · строки 26–28

```
27 Инициализирует — : Top(InTop), Height(InHeight), NestedBottom(InNestedBottom)
28 Пустое тело функции.
```

<a id="sym-1099353"></a>

## UE::Sequencer::FVirtualGeometry::GetTop

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 30 · function

```
float UE::Sequencer::FVirtualGeometry::GetTop() const
```

AST · строки 30–33

```
32 Возвращает Top
```

<a id="sym-1099354"></a>

## UE::Sequencer::FVirtualGeometry::GetHeight

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 35 · function

```
float UE::Sequencer::FVirtualGeometry::GetHeight() const
```

AST · строки 35–38

```
37 Возвращает Height
```

<a id="sym-1099355"></a>

## UE::Sequencer::FVirtualGeometry::GetNestedHeight

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 40 · function

```
float UE::Sequencer::FVirtualGeometry::GetNestedHeight() const
```

AST · строки 40–43

```
42 Возвращает NestedBottom - Top
```

<a id="sym-1099356"></a>

## UE::Sequencer::FVirtualGeometry::GetTotalChildHeight

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 45 · function

```
float UE::Sequencer::FVirtualGeometry::GetTotalChildHeight() const
```

AST · строки 45–48

```
47 Возвращает NestedBottom - Top - Height
```

<a id="sym-1099357"></a>

## UE::Sequencer::IGeometryExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 62 · prototype

```
UE::Sequencer::IGeometryExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IGeometryExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099358"></a>

## UE::Sequencer::IGeometryExtension::GetVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 66 · prototype

```
FVirtualGeometry UE::Sequencer::IGeometryExtension::GetVirtualGeometry() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099359"></a>

## UE::Sequencer::IGeometryExtension::ReportVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 67 · prototype

```
void UE::Sequencer::IGeometryExtension::ReportVirtualGeometry(const FVirtualGeometry & VirtualGeometry)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099360"></a>

## UE::Sequencer::IGeometryExtension::UpdateVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 69 · prototype

```
UE_API float UE::Sequencer::IGeometryExtension::UpdateVirtualGeometry(float InitialVirtualPosition,TSharedPtr<FViewModel> InInitialItem)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098544)

<a id="sym-1099361"></a>

## UE::Sequencer::FGeometryExtensionShim::GetVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 79 · function

```
FVirtualGeometry UE::Sequencer::FGeometryExtensionShim::GetVirtualGeometry() const
```

AST · строки 79–82

```
81 Возвращает VirtualGeometry
```

<a id="sym-1099362"></a>

## UE::Sequencer::FGeometryExtensionShim::ReportVirtualGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGeometryExtension.h, строка 84 · function

```
void UE::Sequencer::FGeometryExtensionShim::ReportVirtualGeometry(const FVirtualGeometry & InVirtualGeometry)
```

Выполняет присваивание VirtualGeometry из InVirtualGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в VirtualGeometry значение InVirtualGeometry
```

<a id="sym-1099363"></a>

## UE::Sequencer::IGroupableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGroupableExtension.h, строка 22 · prototype

```
UE::Sequencer::IGroupableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IGroupableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099364"></a>

## UE::Sequencer::IGroupableExtension::GetIdentifierForGrouping

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGroupableExtension.h, строка 26 · prototype

```
void UE::Sequencer::IGroupableExtension::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099365"></a>

## UE::Sequencer::IGroupableExtension::GetIdentifierForGrouping

Source/Editor/SequencerCore/Public/MVVM/Extensions/IGroupableExtension.h, строка 28 · function

```
FString UE::Sequencer::IGroupableExtension::GetIdentifierForGrouping() const
```

AST · строки 28–33

```
30 Объявляет — TStringBuilder<128> Builder;
31 Вызывает GetIdentifierForGrouping(Builder)
32 Возвращает Builder.ToString()
```

<a id="sym-1099366"></a>

## UE::Sequencer::IHotspotExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHotspotExtension.h, строка 19 · prototype

```
UE::Sequencer::IHotspotExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IHotspotExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099367"></a>

## UE::Sequencer::IHoveredExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 19 · prototype

```
UE::Sequencer::IHoveredExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IHoveredExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099368"></a>

## UE::Sequencer::IHoveredExtension::IsHovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 23 · prototype

```
bool UE::Sequencer::IHoveredExtension::IsHovered() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099369"></a>

## UE::Sequencer::IHoveredExtension::OnHovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 25 · prototype

```
void UE::Sequencer::IHoveredExtension::OnHovered()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099370"></a>

## UE::Sequencer::IHoveredExtension::OnUnhovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 26 · prototype

```
void UE::Sequencer::IHoveredExtension::OnUnhovered()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099371"></a>

## UE::Sequencer::FHoveredExtensionShim::IsHovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 33 · function

```
bool UE::Sequencer::FHoveredExtensionShim::IsHovered() const
```

AST · строки 33–33

```
33 Возвращает bIsHovered
```

<a id="sym-1099372"></a>

## UE::Sequencer::FHoveredExtensionShim::OnHovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 35 · function

```
void UE::Sequencer::FHoveredExtensionShim::OnHovered()
```

Выполняет присваивание bIsHovered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bIsHovered значение true
```

<a id="sym-1099373"></a>

## UE::Sequencer::FHoveredExtensionShim::OnUnhovered

Source/Editor/SequencerCore/Public/MVVM/Extensions/IHoveredExtension.h, строка 36 · function

```
void UE::Sequencer::FHoveredExtensionShim::OnUnhovered()
```

Выполняет присваивание bIsHovered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bIsHovered значение false
```

<a id="sym-1099374"></a>

## UE::Sequencer::FCachedKeys::FCachedKey::IsValid

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 33 · prototype

```
bool UE::Sequencer::FCachedKeys::FCachedKey::IsValid() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098545)

<a id="sym-1099375"></a>

## UE::Sequencer::FCachedKeys::FCachedKey::Reset

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 34 · prototype

```
void UE::Sequencer::FCachedKeys::FCachedKey::Reset()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098546)

<a id="sym-1099376"></a>

## UE::Sequencer::FCachedKeys::GetKeysInRange

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 37 · prototype

```
void UE::Sequencer::FCachedKeys::GetKeysInRange(const TRange<FFrameTime> & Range,TArrayView<const FFrameTime> * OutKeyTimes,TArrayView<const FKeyHandle> * OutHandles) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098547)

<a id="sym-1099377"></a>

## UE::Sequencer::FCachedKeys::GetKeysInRangeWithBounds

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 38 · prototype

```
void UE::Sequencer::FCachedKeys::GetKeysInRangeWithBounds(const TRange<FFrameTime> & Range,TArrayView<const FFrameTime> * OutKeyTimes,TArrayView<const FKeyHandle> * OutHandles,FCachedKey * OutLeadingKey,FCachedKey * OutTrailingKey) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098548)

<a id="sym-1099378"></a>

## UE::Sequencer::IKeyExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 45 · prototype

```
UE::Sequencer::IKeyExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IKeyExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099379"></a>

## UE::Sequencer::IKeyExtension::UpdateCachedKeys

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 50 · prototype

```
bool UE::Sequencer::IKeyExtension::UpdateCachedKeys(TSharedPtr<FCachedKeys> & OutCachedKeys) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099380"></a>

## UE::Sequencer::IKeyExtension::GetFixedExtents

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 52 · prototype

```
bool UE::Sequencer::IKeyExtension::GetFixedExtents(double & OutFixedMin,double & OutFixedMax) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099381"></a>

## UE::Sequencer::IKeyExtension::DrawKeys

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 54 · prototype

```
void UE::Sequencer::IKeyExtension::DrawKeys(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099382"></a>

## UE::Sequencer::IKeyExtension::CreateCurveModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/IKeyExtension.h, строка 56 · prototype

```
TUniquePtr<FCurveModel> UE::Sequencer::IKeyExtension::CreateCurveModel()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099383"></a>

## UE::Sequencer::ILayerBarExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILayerBarExtension.h, строка 20 · prototype

```
UE::Sequencer::ILayerBarExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ILayerBarExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099384"></a>

## UE::Sequencer::ILayerBarExtension::GetLayerBarRange

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILayerBarExtension.h, строка 24 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ILayerBarExtension::GetLayerBarRange() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099385"></a>

## UE::Sequencer::ILayerBarExtension::OffsetLayerBar

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILayerBarExtension.h, строка 25 · prototype

```
void UE::Sequencer::ILayerBarExtension::OffsetLayerBar(FFrameNumber Amount)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099386"></a>

## UE::Sequencer::ILockableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 30 · prototype

```
UE::Sequencer::ILockableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ILockableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099387"></a>

## UE::Sequencer::ILockableExtension::GetLockState

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 35 · prototype

```
ELockableLockState UE::Sequencer::ILockableExtension::GetLockState() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099388"></a>

## UE::Sequencer::ILockableExtension::SetIsLocked

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 38 · prototype

```
void UE::Sequencer::ILockableExtension::SetIsLocked(bool bIsLocked)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099389"></a>

## UE::Sequencer::FLockStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 60 · prototype

```
UE::Sequencer::FLockStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FLockStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099390"></a>

## UE::Sequencer::FLockStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 64 · prototype

```
UE_API ECachedLockState UE::Sequencer::FLockStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098549)

<a id="sym-1099391"></a>

## UE::Sequencer::FLockStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/ILockableExtension.h, строка 65 · prototype

```
UE_API void UE::Sequencer::FLockStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedLockState & OutThisModelFlags,ECachedLockState & OutPropagateToParentFlags)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098550)

<a id="sym-1099392"></a>

## UE::Sequencer::IMutableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 23 · prototype

```
UE::Sequencer::IMutableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IMutableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099393"></a>

## UE::Sequencer::IMutableExtension::IsMuted

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 28 · prototype

```
bool UE::Sequencer::IMutableExtension::IsMuted() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099394"></a>

## UE::Sequencer::IMutableExtension::SetIsMuted

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 31 · prototype

```
void UE::Sequencer::IMutableExtension::SetIsMuted(bool bIsMuted)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099395"></a>

## UE::Sequencer::IMutableExtension::IsInheritable

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 34 · function

```
bool UE::Sequencer::IMutableExtension::IsInheritable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-1099396"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 53 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(ECachedMuteState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099397"></a>

## UE::Sequencer::FMuteStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 61 · prototype

```
UE::Sequencer::FMuteStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FMuteStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099398"></a>

## UE::Sequencer::FMuteStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 65 · prototype

```
UE_API ECachedMuteState UE::Sequencer::FMuteStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098552)

<a id="sym-1099399"></a>

## UE::Sequencer::FMuteStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/IMutableExtension.h, строка 66 · prototype

```
UE_API void UE::Sequencer::FMuteStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedMuteState & OutThisModelFlags,ECachedMuteState & OutPropagateToParentFlags)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098553)

<a id="sym-1099400"></a>

## UE::Sequencer::IObjectModelExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IObjectModelExtension.h, строка 21 · prototype

```
UE::Sequencer::IObjectModelExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IObjectModelExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099401"></a>

## UE::Sequencer::IObjectModelExtension::InitializeObject

Source/Editor/SequencerCore/Public/MVVM/Extensions/IObjectModelExtension.h, строка 25 · prototype

```
void UE::Sequencer::IObjectModelExtension::InitializeObject(TWeakObjectPtr<> InWeakObject)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099402"></a>

## UE::Sequencer::IObjectModelExtension::GetObject

Source/Editor/SequencerCore/Public/MVVM/Extensions/IObjectModelExtension.h, строка 26 · prototype

```
UObject * UE::Sequencer::IObjectModelExtension::GetObject() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099403"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 50 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EOutlinerSelectionState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099404"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 59 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EOutlinerSizingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099405"></a>

## UE::Sequencer::FOutlinerSizing::FOutlinerSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 63 · prototype

```
UE::Sequencer::FOutlinerSizing::FOutlinerSizing()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099406"></a>

## UE::Sequencer::FOutlinerSizing::FOutlinerSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 65 · function

```
UE::Sequencer::FOutlinerSizing::FOutlinerSizing(float InHeight)
```

AST · строки 65–67

```
66 Инициализирует — : Height(InHeight)
67 Пустое тело функции.
```

<a id="sym-1099407"></a>

## UE::Sequencer::FOutlinerSizing::FOutlinerSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 69 · function

```
UE::Sequencer::FOutlinerSizing::FOutlinerSizing(float InHeight,float UniformPadding)
```

AST · строки 69–73

```
70 Инициализирует — : Height(InHeight) , PaddingTop(UniformPadding) , PaddingBottom(UniformPadding)
73 Пустое тело функции.
```

<a id="sym-1099408"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 75 · function

```
bool UE::Sequencer::operator ==(const FOutlinerSizing & A,const FOutlinerSizing & B)
```

AST · строки 75–82

```
77 Возвращает A.Height == B.Height && A.PaddingTop == B.PaddingTop && A.PaddingBottom == B.PaddingBottom && A.Flags == B.Flags
```

<a id="sym-1099409"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 83 · function

```
bool UE::Sequencer::operator !=(const FOutlinerSizing & A,const FOutlinerSizing & B)
```

AST · строки 83–86

```
85 Возвращает !(A == B)
```

<a id="sym-1099410"></a>

## UE::Sequencer::FOutlinerSizing::GetSeparatorHeight

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 88 · function

```
float UE::Sequencer::FOutlinerSizing::GetSeparatorHeight() const
```

AST · строки 88–93

```
90 Возвращает EnumHasAnyFlags(Flags, EOutlinerSizingFlags::IncludeSeparator) ? 1.f : 0.f
```

<a id="sym-1099411"></a>

## UE::Sequencer::FOutlinerSizing::GetTotalHeight

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 95 · function

```
float UE::Sequencer::FOutlinerSizing::GetTotalHeight() const
```

AST · строки 95–98

```
97 Возвращает Height + PaddingTop + PaddingBottom + GetSeparatorHeight()
```

<a id="sym-1099412"></a>

## UE::Sequencer::FOutlinerSizing::Accumulate

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 100 · function

```
void UE::Sequencer::FOutlinerSizing::Accumulate(const FOutlinerSizing & Other)
```

AST · строки 100–111

```
102 Объявляет — const float ThisSeparatorHeight = GetSeparatorHeight();
103 Объявляет — const float OtherSeparatorHeight = Other.GetSeparatorHeight();
105 Записывает в Height значение FMath::Max(Height + ThisSeparatorHeight, Other.Height + OtherSeparatorHeight)
106 Записывает в PaddingTop значение FMath::Max(PaddingTop, Other.PaddingTop)
107 Записывает в PaddingBottom значение FMath::Max(PaddingBottom, Other.PaddingBottom)
108 Обновляет Flags операцией |= с Other.Flags
110 Обновляет Height операцией -= с GetSeparatorHeight()
```

<a id="sym-1099413"></a>

## UE::Sequencer::ISequencerTreeViewRow::IsColumnVisible

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 123 · prototype

```
bool UE::Sequencer::ISequencerTreeViewRow::IsColumnVisible(const FName & InColumnName) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099414"></a>

## UE::Sequencer::FCreateOutlinerViewParams::FCreateOutlinerViewParams

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 129 · function

```
UE::Sequencer::FCreateOutlinerViewParams::FCreateOutlinerViewParams(const TSharedRef<ISequencerTreeViewRow> & InTreeViewRow,const TSharedPtr<FEditorViewModel> & InEditor)
```

AST · строки 129–131

```
130 Инициализирует — : TreeViewRow(InTreeViewRow), Editor(InEditor)
131 Пустое тело функции.
```

<a id="sym-1099415"></a>

## UE::Sequencer::FCreateOutlinerContextMenuWidgetParams::FCreateOutlinerContextMenuWidgetParams

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 140 · function

```
UE::Sequencer::FCreateOutlinerContextMenuWidgetParams::FCreateOutlinerContextMenuWidgetParams(const TSharedPtr<FEditorViewModel> InEditor)
```

AST · строки 140–142

```
141 Инициализирует — : Editor(InEditor)
142 Пустое тело функции.
```

<a id="sym-1099416"></a>

## UE::Sequencer::IOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 154 · prototype

```
UE::Sequencer::IOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099417"></a>

## UE::Sequencer::IOutlinerExtension::GetIdentifier

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 159 · prototype

```
FName UE::Sequencer::IOutlinerExtension::GetIdentifier() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099418"></a>

## UE::Sequencer::IOutlinerExtension::GetOutlinerSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 162 · prototype

```
FOutlinerSizing UE::Sequencer::IOutlinerExtension::GetOutlinerSizing() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099419"></a>

## UE::Sequencer::IOutlinerExtension::IsExpanded

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 165 · prototype

```
bool UE::Sequencer::IOutlinerExtension::IsExpanded() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099420"></a>

## UE::Sequencer::IOutlinerExtension::SetExpansion

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 168 · prototype

```
void UE::Sequencer::IOutlinerExtension::SetExpansion(bool bIsExpanded)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099421"></a>

## UE::Sequencer::IOutlinerExtension::IsFilteredOut

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 171 · prototype

```
bool UE::Sequencer::IOutlinerExtension::IsFilteredOut() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099422"></a>

## UE::Sequencer::IOutlinerExtension::SetFilteredOut

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 174 · prototype

```
void UE::Sequencer::IOutlinerExtension::SetFilteredOut(bool bIsFilteredOut)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099423"></a>

## UE::Sequencer::IOutlinerExtension::ShouldAnchorToTop

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 176 · prototype

```
bool UE::Sequencer::IOutlinerExtension::ShouldAnchorToTop() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099424"></a>

## UE::Sequencer::IOutlinerExtension::GetSelectionState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 179 · prototype

```
EOutlinerSelectionState UE::Sequencer::IOutlinerExtension::GetSelectionState() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099425"></a>

## UE::Sequencer::IOutlinerExtension::SetSelectionState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 182 · prototype

```
void UE::Sequencer::IOutlinerExtension::SetSelectionState(EOutlinerSelectionState InState)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099426"></a>

## UE::Sequencer::IOutlinerExtension::ToggleSelectionState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 185 · prototype

```
UE_API void UE::Sequencer::IOutlinerExtension::ToggleSelectionState(EOutlinerSelectionState InState,bool bInValue)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098555)

Комментарий исходника

```
Toggles a bit in the outliner item's selection state
```

<a id="sym-1099427"></a>

## UE::Sequencer::IOutlinerExtension::CreateOutlinerView

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 188 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::IOutlinerExtension::CreateOutlinerView(const FCreateOutlinerViewParams & InParams)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098570)

Комментарий исходника

```
(deprecated) Create the outliner view for the label column
```

<a id="sym-1099428"></a>

## UE::Sequencer::IOutlinerExtension::CreateOutlinerViewForColumn

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 191 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::IOutlinerExtension::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098571)

Комментарий исходника

```
Create the visual outliner widget for the specified column
```

<a id="sym-1099429"></a>

## UE::Sequencer::IOutlinerExtension::SupportsOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 195 · function

```
bool UE::Sequencer::IOutlinerExtension::SupportsOutlinerColumn(const FName & InColumnName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 195–195

```
195 Возвращает true
```

<a id="sym-1099430"></a>

## UE::Sequencer::IOutlinerExtension::CreateContextMenuWidget

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 198 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::IOutlinerExtension::CreateContextMenuWidget(const FCreateOutlinerContextMenuWidgetParams & InParams)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099431"></a>

## UE::Sequencer::IOutlinerExtension::GetLabel

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 201 · prototype

```
UE_API FText UE::Sequencer::IOutlinerExtension::GetLabel() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098556)

Комментарий исходника

```
Gets the label for the outliner item
```

<a id="sym-1099432"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelFont

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 204 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::IOutlinerExtension::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098557)

Комментарий исходника

```
Gets the font for the outliner item
```

<a id="sym-1099433"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelColor

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 207 · prototype

```
UE_API FSlateColor UE::Sequencer::IOutlinerExtension::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098558)

Комментарий исходника

```
Gets the color for the outliner item label
```

<a id="sym-1099434"></a>

## UE::Sequencer::IOutlinerExtension::GetLabelToolTipText

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 210 · prototype

```
UE_API FText UE::Sequencer::IOutlinerExtension::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098559)

Комментарий исходника

```
Gets the tooltip text for the outliner item
```

<a id="sym-1099435"></a>

## UE::Sequencer::IOutlinerExtension::GetIconBrush

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 213 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::IOutlinerExtension::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098560)

Комментарий исходника

```
Gets the icon for the outliner item
```

<a id="sym-1099436"></a>

## UE::Sequencer::IOutlinerExtension::GetIconTint

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 216 · prototype

```
UE_API FSlateColor UE::Sequencer::IOutlinerExtension::GetIconTint() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098561)

Комментарий исходника

```
Gets the icon tint color for the outliner item
```

<a id="sym-1099437"></a>

## UE::Sequencer::IOutlinerExtension::GetIconOverlayBrush

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 219 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::IOutlinerExtension::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098562)

Комментарий исходника

```
Gets the overlay icon for the outliner item
```

<a id="sym-1099438"></a>

## UE::Sequencer::IOutlinerExtension::GetIconToolTipText

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 222 · prototype

```
UE_API FText UE::Sequencer::IOutlinerExtension::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098563)

Комментарий исходника

```
Gets the tooltip text for the outliner item icon
```

<a id="sym-1099439"></a>

## UE::Sequencer::IOutlinerExtension::HasBackground

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 225 · prototype

```
UE_API bool UE::Sequencer::IOutlinerExtension::HasBackground() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098564)

Комментарий исходника

```
Gets whether the outliner item has a background
```

<a id="sym-1099440"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 228 · prototype

```
UE_API FString UE::Sequencer::IOutlinerExtension::GetPathName(const FViewModel & Item)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098565)

Комментарий исходника

```
Utility method to get the full path name of the given model
```

<a id="sym-1099441"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 230 · prototype

```
UE_API FString UE::Sequencer::IOutlinerExtension::GetPathName(const TSharedPtr<FViewModel> Item)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098567)

Комментарий исходника

```
Utility method to get the full path name of the given model
```

<a id="sym-1099442"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 232 · prototype

```
UE_API FString UE::Sequencer::IOutlinerExtension::GetPathName(const TSharedPtr<const FViewModel> Item)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098566)

Комментарий исходника

```
Utility method to get the full path name of the given model
```

<a id="sym-1099443"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 234 · prototype

```
UE_API FString UE::Sequencer::IOutlinerExtension::GetPathName(const TWeakPtr<const FViewModel> Item)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098568)

Комментарий исходника

```
Utility method to get the full path name of the given model
```

<a id="sym-1099444"></a>

## UE::Sequencer::IOutlinerExtension::GetPathName

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 236 · prototype

```
UE_API void UE::Sequencer::IOutlinerExtension::GetPathName(const FViewModel & Item,FStringBuilderBase & OutString)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098569)

Комментарий исходника

```
Utility method to get the full path name of the given model
```

<a id="sym-1099445"></a>

## UE::Sequencer::FOutlinerExtensionShim::IsExpanded

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 246 · function

```
bool UE::Sequencer::FOutlinerExtensionShim::IsExpanded() const
```

AST · строки 246–246

```
246 Возвращает bIsExpanded
```

<a id="sym-1099446"></a>

## UE::Sequencer::FOutlinerExtensionShim::SetExpansion

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 247 · function

```
void UE::Sequencer::FOutlinerExtensionShim::SetExpansion(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-1099447"></a>

## UE::Sequencer::FOutlinerExtensionShim::IsFilteredOut

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 248 · function

```
bool UE::Sequencer::FOutlinerExtensionShim::IsFilteredOut() const
```

AST · строки 248–248

```
248 Возвращает bIsFilteredOut
```

<a id="sym-1099448"></a>

## UE::Sequencer::FOutlinerExtensionShim::SetFilteredOut

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 249 · function

```
void UE::Sequencer::FOutlinerExtensionShim::SetFilteredOut(bool bInIsFilteredOut)
```

Выполняет присваивание bIsFilteredOut из bInIsFilteredOut. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в bIsFilteredOut значение bInIsFilteredOut
```

<a id="sym-1099449"></a>

## UE::Sequencer::FOutlinerExtensionShim::GetSelectionState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 250 · function

```
EOutlinerSelectionState UE::Sequencer::FOutlinerExtensionShim::GetSelectionState() const
```

AST · строки 250–250

```
250 Возвращает SelectionState
```

<a id="sym-1099450"></a>

## UE::Sequencer::FOutlinerExtensionShim::SetSelectionState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 251 · function

```
void UE::Sequencer::FOutlinerExtensionShim::SetSelectionState(EOutlinerSelectionState InState)
```

Выполняет присваивание SelectionState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в SelectionState значение InState
```

<a id="sym-1099451"></a>

## UE::Sequencer::FOutlinerExtensionShim::ShouldAnchorToTop

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 252 · function

```
bool UE::Sequencer::FOutlinerExtensionShim::ShouldAnchorToTop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-1099452"></a>

## UE::Sequencer::IOutlinerDropTargetOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 268 · prototype

```
UE::Sequencer::IOutlinerDropTargetOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IOutlinerDropTargetOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099453"></a>

## UE::Sequencer::IOutlinerDropTargetOutlinerExtension::CanAcceptDrop

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 272 · prototype

```
TOptional<EItemDropZone> UE::Sequencer::IOutlinerDropTargetOutlinerExtension::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099454"></a>

## UE::Sequencer::IOutlinerDropTargetOutlinerExtension::PerformDrop

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 273 · prototype

```
void UE::Sequencer::IOutlinerDropTargetOutlinerExtension::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099455"></a>

## UE::Sequencer::ICompoundOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 283 · prototype

```
UE::Sequencer::ICompoundOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ICompoundOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099456"></a>

## UE::Sequencer::ICompoundOutlinerExtension::RecomputeSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/IOutlinerExtension.h, строка 287 · prototype

```
FOutlinerSizing UE::Sequencer::ICompoundOutlinerExtension::RecomputeSizing()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099457"></a>

## UE::Sequencer::IPinnableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 25 · prototype

```
UE::Sequencer::IPinnableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IPinnableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099458"></a>

## UE::Sequencer::IPinnableExtension::IsPinned

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 30 · prototype

```
bool UE::Sequencer::IPinnableExtension::IsPinned() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099459"></a>

## UE::Sequencer::IPinnableExtension::SetPinned

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 32 · prototype

```
void UE::Sequencer::IPinnableExtension::SetPinned(bool bInIsPinned)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099460"></a>

## UE::Sequencer::IPinnableExtension::ReportPinnedParent

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 34 · prototype

```
void UE::Sequencer::IPinnableExtension::ReportPinnedParent(bool bInIsInPinnedBranch)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099461"></a>

## UE::Sequencer::FPinnableExtensionShim::IsPinned

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 45 · prototype

```
UE_API bool UE::Sequencer::FPinnableExtensionShim::IsPinned() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098572)

<a id="sym-1099462"></a>

## UE::Sequencer::FPinnableExtensionShim::SetPinned

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 46 · prototype

```
UE_API void UE::Sequencer::FPinnableExtensionShim::SetPinned(bool bInIsPinned)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098573)

<a id="sym-1099463"></a>

## UE::Sequencer::FPinnableExtensionShim::ReportPinnedParent

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 47 · prototype

```
UE_API void UE::Sequencer::FPinnableExtensionShim::ReportPinnedParent(bool bInIsInPinnedBranch)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098574)

<a id="sym-1099464"></a>

## UE::Sequencer::FPinnableExtensionShim::UpdateCachedPinnedState

Source/Editor/SequencerCore/Public/MVVM/Extensions/IPinnableExtension.h, строка 55 · prototype

```
UE_API void UE::Sequencer::FPinnableExtensionShim::UpdateCachedPinnedState(TSharedPtr<FViewModel> RootModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098575)

Комментарий исходника

```
Looks for any direct child of RootModel that is pinnable, and reports all their descendants
that they are in a pinned branch, to make that lookup faster
```

<a id="sym-1099465"></a>

## UE::Sequencer::IRecyclableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRecyclableExtension.h, строка 20 · prototype

```
UE::Sequencer::IRecyclableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IRecyclableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099466"></a>

## UE::Sequencer::IRecyclableExtension::~IRecyclableExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRecyclableExtension.h, строка 24 · prototype

```
UE::Sequencer::IRecyclableExtension::~IRecyclableExtension()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099467"></a>

## UE::Sequencer::IRecyclableExtension::OnRecycle

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRecyclableExtension.h, строка 26 · prototype

```
void UE::Sequencer::IRecyclableExtension::OnRecycle()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099468"></a>

## UE::Sequencer::IRenameableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 21 · prototype

```
UE::Sequencer::IRenameableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IRenameableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099469"></a>

## UE::Sequencer::IRenameableExtension::OnRenameRequested

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 25 · function

```
FSimpleMulticastDelegate & UE::Sequencer::IRenameableExtension::OnRenameRequested()
```

Границы Ctags · строки 25–25

```
25 Возвращает RenameRequestedEvent
```

<a id="sym-1099470"></a>

## UE::Sequencer::IRenameableExtension::CanRename

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 27 · prototype

```
bool UE::Sequencer::IRenameableExtension::CanRename() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099471"></a>

## UE::Sequencer::IRenameableExtension::Rename

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 28 · prototype

```
void UE::Sequencer::IRenameableExtension::Rename(const FText & NewName)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099472"></a>

## UE::Sequencer::IRenameableExtension::IsRenameValid

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 30 · prototype

```
UE_API bool UE::Sequencer::IRenameableExtension::IsRenameValid(const FText & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098577)

<a id="sym-1099473"></a>

## UE::Sequencer::IRenameableExtension::IsRenameValidImpl

Source/Editor/SequencerCore/Public/MVVM/Extensions/IRenameableExtension.h, строка 34 · function

```
bool UE::Sequencer::IRenameableExtension::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1099474"></a>

## UE::Sequencer::IResizableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IResizableExtension.h, строка 19 · prototype

```
UE::Sequencer::IResizableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IResizableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099475"></a>

## UE::Sequencer::IResizableExtension::IsResizable

Source/Editor/SequencerCore/Public/MVVM/Extensions/IResizableExtension.h, строка 23 · prototype

```
bool UE::Sequencer::IResizableExtension::IsResizable() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099476"></a>

## UE::Sequencer::IResizableExtension::Resize

Source/Editor/SequencerCore/Public/MVVM/Extensions/IResizableExtension.h, строка 24 · prototype

```
void UE::Sequencer::IResizableExtension::Resize(float NewSize)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099477"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISelectableExtension.h, строка 39 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(ESelectionIntent)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099478"></a>

## UE::Sequencer::ISelectableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISelectableExtension.h, строка 45 · prototype

```
UE::Sequencer::ISelectableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISelectableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099479"></a>

## UE::Sequencer::ISelectableExtension::IsSelectable

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISelectableExtension.h, строка 49 · function

```
ESelectionIntent UE::Sequencer::ISelectableExtension::IsSelectable() const
```

AST · строки 49–49

```
49 Возвращает ESelectionIntent::Any
```

<a id="sym-1099480"></a>

## UE::Sequencer::ISoloableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 23 · prototype

```
UE::Sequencer::ISoloableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISoloableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099481"></a>

## UE::Sequencer::ISoloableExtension::IsSolo

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 28 · prototype

```
bool UE::Sequencer::ISoloableExtension::IsSolo() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099482"></a>

## UE::Sequencer::ISoloableExtension::SetIsSoloed

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 31 · prototype

```
void UE::Sequencer::ISoloableExtension::SetIsSoloed(bool bIsSoloed)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099483"></a>

## UE::Sequencer::FSoloStateCacheExtension::~FSoloStateCacheExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 57 · prototype

```
UE::Sequencer::FSoloStateCacheExtension::~FSoloStateCacheExtension()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099484"></a>

## UE::Sequencer::FSoloStateCacheExtension::ComputeFlagsForModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 61 · prototype

```
UE_API ECachedSoloState UE::Sequencer::FSoloStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098578)

<a id="sym-1099485"></a>

## UE::Sequencer::FSoloStateCacheExtension::PostComputeChildrenFlags

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISoloableExtension.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FSoloStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedSoloState & OutThisModelFlags,ECachedSoloState & OutPropagateToParentFlags)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098579)

<a id="sym-1099486"></a>

## UE::Sequencer::FSortingKey::FSortingKey

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 37 · function

```
UE::Sequencer::FSortingKey::FSortingKey()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-1099487"></a>

## UE::Sequencer::FSortingKey::PrioritizeBy

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 40 · function

```
FSortingKey & UE::Sequencer::FSortingKey::PrioritizeBy(int8 InOffset)
```

Границы Ctags · строки 40–44

```
42 Обновляет Priority операцией -= с InOffset
43 Возвращает *this
```

<a id="sym-1099488"></a>

## UE::Sequencer::FSortingKey::DeprioritizeBy

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 46 · function

```
FSortingKey & UE::Sequencer::FSortingKey::DeprioritizeBy(int8 InOffset)
```

Границы Ctags · строки 46–50

```
48 Обновляет Priority операцией += с InOffset
49 Возвращает *this
```

<a id="sym-1099489"></a>

## UE::Sequencer::FSortingKey::ComparePriorityFirst

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 53 · prototype

```
UE_API bool UE::Sequencer::FSortingKey::ComparePriorityFirst(const FSortingKey & A,const FSortingKey & B)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098580)

Комментарий исходника

```
Compare priorities, identifiers, and custom orders
```

<a id="sym-1099490"></a>

## UE::Sequencer::FSortingKey::CompareCustomOrderFirst

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 55 · prototype

```
UE_API bool UE::Sequencer::FSortingKey::CompareCustomOrderFirst(const FSortingKey & A,const FSortingKey & B)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098581)

Комментарий исходника

```
Compare custom orders (if both set), priorities, and identifiers
```

<a id="sym-1099491"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 57 · function

```
bool UE::Sequencer::operator ==(const FSortingKey & A,const FSortingKey & B)
```

AST · строки 57–62

```
59 Возвращает A.Priority == B.Priority && A.DisplayName.CompareToCaseIgnored(B.DisplayName) == 0 && A.CustomOrder == B.CustomOrder
```

<a id="sym-1099492"></a>

## UE::Sequencer::ISortableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 79 · prototype

```
UE::Sequencer::ISortableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISortableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099493"></a>

## UE::Sequencer::ISortableExtension::SortChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 84 · prototype

```
void UE::Sequencer::ISortableExtension::SortChildren()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099494"></a>

## UE::Sequencer::ISortableExtension::GetSortingKey

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 86 · prototype

```
FSortingKey UE::Sequencer::ISortableExtension::GetSortingKey() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099495"></a>

## UE::Sequencer::ISortableExtension::SetCustomOrder

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 88 · prototype

```
void UE::Sequencer::ISortableExtension::SetCustomOrder(int32 InCustomOrder)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099496"></a>

## UE::Sequencer::ISortableExtension::SortChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 91 · prototype

```
UE_API void UE::Sequencer::ISortableExtension::SortChildren(TSharedPtr<FViewModel> ParentModel,ESortingMode SortingMode)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098582)

Комментарий исходника

```
Utility function for sorting children based on their sorting key
```

<a id="sym-1099497"></a>

## UE::Sequencer::ISortableExtension::SortChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/ISortableExtension.h, строка 93 · prototype

```
UE_API void UE::Sequencer::ISortableExtension::SortChildren(FViewModelChildren & Children,ESortingMode SortingMode)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098583)

Комментарий исходника

```
Utility function for sorting children based on their sorting key
```

<a id="sym-1099498"></a>

## UE::Sequencer::FStretchParameters::IsValid

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 40 · function

```
bool UE::Sequencer::FStretchParameters::IsValid() const
```

Результат определяет оператор != для левого операнда Anchor и правого операнда Handle.

AST · строки 40–43

```
42 Возвращает Anchor != Handle
```

<a id="sym-1099499"></a>

## UE::Sequencer::IStretchableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 61 · prototype

```
UE::Sequencer::IStretchableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IStretchableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099500"></a>

## UE::Sequencer::IStretchableExtension::OnInitiateStretch

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 65 · function

```
void UE::Sequencer::IStretchableExtension::OnInitiateStretch(IStretchOperation & StretchOperation,EStretchConstraint Constraint,FStretchParameters * InOutGlobalParameters)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1099501"></a>

## UE::Sequencer::IStretchableExtension::OnBeginStretch

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 67 · function

```
EStretchResult UE::Sequencer::IStretchableExtension::OnBeginStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

AST · строки 67–67

```
67 Возвращает EStretchResult::Failure
```

<a id="sym-1099502"></a>

## UE::Sequencer::IStretchableExtension::OnStretch

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 68 · function

```
void UE::Sequencer::IStretchableExtension::OnStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1099503"></a>

## UE::Sequencer::IStretchableExtension::OnEndStretch

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 69 · function

```
void UE::Sequencer::IStretchableExtension::OnEndStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParametersm,FStretchParameters * InOutParameters)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1099504"></a>

## UE::Sequencer::IStretchOperation::~IStretchOperation

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 75 · prototype

```
UE::Sequencer::IStretchOperation::~IStretchOperation()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099505"></a>

## UE::Sequencer::IStretchOperation::DoNotSnapTo

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 77 · prototype

```
void UE::Sequencer::IStretchOperation::DoNotSnapTo(TSharedPtr<FViewModel> Model)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099506"></a>

## UE::Sequencer::IStretchOperation::InitiateStretch

Source/Editor/SequencerCore/Public/MVVM/Extensions/IStretchableExtension.h, строка 78 · prototype

```
bool UE::Sequencer::IStretchOperation::InitiateStretch(TSharedPtr<FViewModel> Controller,TSharedPtr<IStretchableExtension> Target,int32 Priority,const FStretchParameters & InParams)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099507"></a>

## UE::Sequencer::ITopTimeSliderOverlayExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITopTimeSliderOverlayExtension.h, строка 22 · prototype

```
UE::Sequencer::ITopTimeSliderOverlayExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITopTimeSliderOverlayExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099508"></a>

## UE::Sequencer::ITopTimeSliderOverlayExtension::~ITopTimeSliderOverlayExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITopTimeSliderOverlayExtension.h, строка 30 · prototype

```
UE::Sequencer::ITopTimeSliderOverlayExtension::~ITopTimeSliderOverlayExtension()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099509"></a>

## UE::Sequencer::ITrackAreaExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaExtension.h, строка 42 · prototype

```
UE::Sequencer::ITrackAreaExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackAreaExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099510"></a>

## UE::Sequencer::ITrackAreaExtension::GetTrackAreaParameters

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaExtension.h, строка 46 · prototype

```
FTrackAreaParameters UE::Sequencer::ITrackAreaExtension::GetTrackAreaParameters() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099511"></a>

## UE::Sequencer::ITrackAreaExtension::GetTrackAreaModelList

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaExtension.h, строка 47 · prototype

```
FViewModelVariantIterator UE::Sequencer::ITrackAreaExtension::GetTrackAreaModelList() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099512"></a>

## UE::Sequencer::ITrackAreaExtension::GetTopLevelChildTrackAreaModels

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaExtension.h, строка 48 · function

```
FViewModelVariantIterator UE::Sequencer::ITrackAreaExtension::GetTopLevelChildTrackAreaModels() const
```

Возвращает результат FViewModelVariantIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FViewModelVariantIterator()
```

<a id="sym-1099513"></a>

## UE::Sequencer::ITrackAreaExtension::GetTrackAreaModelListAs

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaExtension.h, строка 51 · function

```
TTypedIterator<T,FViewModelVariantIterator> UE::Sequencer::ITrackAreaExtension::GetTrackAreaModelListAs() const
```

AST · строки 51–54

```
53 Возвращает TTypedIterator<T, FViewModelVariantIterator>(this->GetTrackAreaModelList())
```

<a id="sym-1099514"></a>

## UE::Sequencer::ITrackAreaOverlayExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaOverlayExtension.h, строка 22 · prototype

```
UE::Sequencer::ITrackAreaOverlayExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackAreaOverlayExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099515"></a>

## UE::Sequencer::ITrackAreaOverlayExtension::~ITrackAreaOverlayExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaOverlayExtension.h, строка 30 · prototype

```
UE::Sequencer::ITrackAreaOverlayExtension::~ITrackAreaOverlayExtension()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099516"></a>

## UE::Sequencer::ITrackAreaViewSpaceProviderExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaViewSpaceProviderExtension.h, строка 23 · prototype

```
UE::Sequencer::ITrackAreaViewSpaceProviderExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackAreaViewSpaceProviderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099517"></a>

## UE::Sequencer::ITrackAreaViewSpaceProviderExtension::UpdateViewSpaces

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackAreaViewSpaceProviderExtension.h, строка 27 · prototype

```
void UE::Sequencer::ITrackAreaViewSpaceProviderExtension::UpdateViewSpaces(FTrackAreaViewModel & TrackAreaViewModel)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099518"></a>

## UE::Sequencer::FTrackLaneVerticalAlignment::ArrangeWithin

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 52 · prototype

```
UE_API FTrackLaneVerticalArrangement UE::Sequencer::FTrackLaneVerticalAlignment::ArrangeWithin(float LayoutHeight) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098586)

<a id="sym-1099519"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::IsVisible

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 61 · function

```
bool UE::Sequencer::FTrackLaneVirtualAlignment::IsVisible() const
```

AST · строки 61–64

```
63 Возвращает !Range.IsEmpty()
```

<a id="sym-1099520"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::Fixed

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 66 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FTrackLaneVirtualAlignment::Fixed(const TRange<FFrameNumber> & InRange,float InFixedHeight,EVerticalAlignment InVAlign=VAlign_Center,const FGuid & InViewSpaceID=FGuid ())
```

AST · строки 66–69

```
68 Возвращает FTrackLaneVirtualAlignment { InRange, { InFixedHeight, 0.f, InVAlign, FTrackLaneVerticalAlignment::ESizeMode::Fixed }, InViewSpaceID }
```

<a id="sym-1099521"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::Proportional

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 70 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FTrackLaneVirtualAlignment::Proportional(const TRange<FFrameNumber> & InRange,float InStretchFactor,EVerticalAlignment InVAlign=VAlign_Center,const FGuid & InViewSpaceID=FGuid ())
```

AST · строки 70–73

```
72 Возвращает FTrackLaneVirtualAlignment { InRange, { InStretchFactor, 0.f, InVAlign, FTrackLaneVerticalAlignment::ESizeMode::Proportional }, InViewSpaceID }
```

<a id="sym-1099522"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::GetFiniteLength

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 75 · prototype

```
UE_API TOptional<FFrameNumber> UE::Sequencer::FTrackLaneVirtualAlignment::GetFiniteLength() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098587)

<a id="sym-1099523"></a>

## UE::Sequencer::FTrackLaneVirtualAlignment::ToScreen

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 77 · prototype

```
UE_API FTrackLaneScreenAlignment UE::Sequencer::FTrackLaneVirtualAlignment::ToScreen(const FTimeToPixel & TimeToPixel,const FGeometry & ParentGeometry) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098588)

<a id="sym-1099524"></a>

## UE::Sequencer::FTrackLaneScreenAlignment::FTrackLaneScreenAlignment

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 82 · function

```
UE::Sequencer::FTrackLaneScreenAlignment::FTrackLaneScreenAlignment()
```

AST · строки 82–86

```
83 Инициализирует — : LeftPosPx(0.f) , WidthPx(0.f)
85 Пустое тело функции.
```

<a id="sym-1099525"></a>

## UE::Sequencer::FTrackLaneScreenAlignment::FTrackLaneScreenAlignment

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 88 · function

```
UE::Sequencer::FTrackLaneScreenAlignment::FTrackLaneScreenAlignment(float InLeftPosPx,float InWidthPx,FTrackLaneVerticalAlignment InVerticalAlignment)
```

AST · строки 88–91

```
89 Инициализирует — : LeftPosPx(InLeftPosPx), WidthPx(InWidthPx), VerticalAlignment(InVerticalAlignment)
90 Пустое тело функции.
```

<a id="sym-1099526"></a>

## UE::Sequencer::FTrackLaneScreenAlignment::IsVisible

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 98 · function

```
bool UE::Sequencer::FTrackLaneScreenAlignment::IsVisible() const
```

AST · строки 98–101

```
100 Возвращает WidthPx > 0.f
```

<a id="sym-1099527"></a>

## UE::Sequencer::FTrackLaneScreenAlignment::ArrangeWidget

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 103 · prototype

```
UE_API FArrangedWidget UE::Sequencer::FTrackLaneScreenAlignment::ArrangeWidget(TSharedRef<SWidget> InWidget,const FGeometry & ParentGeometry) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098589)

<a id="sym-1099528"></a>

## UE::Sequencer::ITrackLaneWidgetSpace::GetScreenSpace

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 116 · prototype

```
FTimeToPixel UE::Sequencer::ITrackLaneWidgetSpace::GetScreenSpace(const FGuid & ViewSpaceID=FGuid ()) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099529"></a>

## UE::Sequencer::ITrackLaneWidget::AsWidget

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 127 · prototype

```
TSharedRef<const SWidget> UE::Sequencer::ITrackLaneWidget::AsWidget() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099530"></a>

## UE::Sequencer::ITrackLaneWidget::AsWidget

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 129 · function

```
TSharedRef<SWidget> UE::Sequencer::ITrackLaneWidget::AsWidget()
```

AST · строки 129–133

```
131 Объявляет — TSharedRef<const SWidget> ConstWidget = const_cast<const ITrackLaneWidget*>(this)->AsWidget();
132 Возвращает ConstCastSharedRef<SWidget>(ConstWidget)
```

<a id="sym-1099531"></a>

## UE::Sequencer::ITrackLaneWidget::GetAlignment

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 139 · function

```
FTrackLaneScreenAlignment UE::Sequencer::ITrackLaneWidget::GetAlignment(const FTimeToPixel & TimeToPixel,const FGeometry & InParentGeometry) const
```

Возвращает результат FTrackLaneScreenAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FTrackLaneScreenAlignment()
```

<a id="sym-1099532"></a>

## UE::Sequencer::ITrackLaneWidget::GetAlignment

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 143 · prototype

```
UE_API FTrackLaneScreenAlignment UE::Sequencer::ITrackLaneWidget::GetAlignment(const ITrackLaneWidgetSpace & ScreenSpace,const FGeometry & InParentGeometry) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098590)

<a id="sym-1099533"></a>

## UE::Sequencer::ITrackLaneWidget::GetOverlapPriority

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 148 · function

```
int32 UE::Sequencer::ITrackLaneWidget::GetOverlapPriority() const
```

AST · строки 148–148

```
148 Возвращает 0
```

<a id="sym-1099534"></a>

## UE::Sequencer::ITrackLaneWidget::ReportParentGeometry

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 153 · function

```
void UE::Sequencer::ITrackLaneWidget::ReportParentGeometry(const FGeometry & InDesktopSpaceParentGeometry)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1099535"></a>

## UE::Sequencer::ITrackLaneWidget::AcceptsChildren

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 158 · function

```
bool UE::Sequencer::ITrackLaneWidget::AcceptsChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1099536"></a>

## UE::Sequencer::ITrackLaneWidget::AddChildView

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 163 · function

```
void UE::Sequencer::ITrackLaneWidget::AddChildView(TSharedPtr<ITrackLaneWidget> ChildWidget,TWeakPtr<STrackLane> InWeakOwningLane)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1099537"></a>

## UE::Sequencer::FCreateTrackLaneViewParams::FCreateTrackLaneViewParams

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 169 · function

```
UE::Sequencer::FCreateTrackLaneViewParams::FCreateTrackLaneViewParams(const TSharedPtr<FEditorViewModel> InEditor)
```

AST · строки 169–171

```
170 Инициализирует — : Editor(InEditor)
171 Пустое тело функции.
```

<a id="sym-1099538"></a>

## UE::Sequencer::ITrackLaneExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 187 · prototype

```
UE::Sequencer::ITrackLaneExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackLaneExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099539"></a>

## UE::Sequencer::ITrackLaneExtension::CreateTrackLaneView

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 191 · prototype

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::ITrackLaneExtension::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099540"></a>

## UE::Sequencer::ITrackLaneExtension::ArrangeVirtualTrackLaneView

Source/Editor/SequencerCore/Public/MVVM/Extensions/ITrackLaneExtension.h, строка 192 · prototype

```
FTrackLaneVirtualAlignment UE::Sequencer::ITrackLaneExtension::ArrangeVirtualTrackLaneView() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099541"></a>

## UE::Sequencer::IViewSpaceClientExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 24 · prototype

```
UE::Sequencer::IViewSpaceClientExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IViewSpaceClientExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099542"></a>

## UE::Sequencer::IViewSpaceClientExtension::GetViewSpaceID

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 28 · prototype

```
FGuid UE::Sequencer::IViewSpaceClientExtension::GetViewSpaceID() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099543"></a>

## UE::Sequencer::IViewSpaceClientExtension::SetViewSpaceID

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 29 · prototype

```
void UE::Sequencer::IViewSpaceClientExtension::SetViewSpaceID(const FGuid &)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099544"></a>

## UE::Sequencer::FViewSpaceClientExtensionShim::FViewSpaceClientExtensionShim

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 46 · function

```
UE::Sequencer::FViewSpaceClientExtensionShim::FViewSpaceClientExtensionShim(const FGuid & InViewSpaceID)
```

AST · строки 46–49

```
47 Инициализирует — : ViewSpaceID(InViewSpaceID)
48 Пустое тело функции.
```

<a id="sym-1099545"></a>

## UE::Sequencer::FViewSpaceClientExtensionShim::GetViewSpaceID

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 51 · function

```
FGuid UE::Sequencer::FViewSpaceClientExtensionShim::GetViewSpaceID() const
```

AST · строки 51–54

```
53 Возвращает ViewSpaceID
```

<a id="sym-1099546"></a>

## UE::Sequencer::FViewSpaceClientExtensionShim::SetViewSpaceID

Source/Editor/SequencerCore/Public/MVVM/Extensions/IViewSpaceClientExtension.h, строка 56 · function

```
void UE::Sequencer::FViewSpaceClientExtensionShim::SetViewSpaceID(const FGuid & InViewSpaceID)
```

Выполняет присваивание ViewSpaceID из InViewSpaceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в ViewSpaceID значение InViewSpaceID
```

<a id="sym-1099547"></a>

## UE::Sequencer::FLinkedOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 28 · prototype

```
UE::Sequencer::FLinkedOutlinerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FLinkedOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1099548"></a>

## UE::Sequencer::FLinkedOutlinerExtension::FLinkedOutlinerExtension

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 30 · prototype

```
UE_API UE::Sequencer::FLinkedOutlinerExtension::FLinkedOutlinerExtension()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098591)

<a id="sym-1099549"></a>

## UE::Sequencer::FLinkedOutlinerExtension::GetLinkedOutlinerItem

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 32 · prototype

```
UE_API TViewModelPtr<IOutlinerExtension> UE::Sequencer::FLinkedOutlinerExtension::GetLinkedOutlinerItem() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098592)

<a id="sym-1099550"></a>

## UE::Sequencer::FLinkedOutlinerExtension::SetLinkedOutlinerItem

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 34 · prototype

```
UE_API void UE::Sequencer::FLinkedOutlinerExtension::SetLinkedOutlinerItem(const TViewModelPtr<IOutlinerExtension> & InOutlinerItem)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098593)

<a id="sym-1099551"></a>

## UE::Sequencer::FLinkedOutlinerComputedSizingShim::GetComputedSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 50 · function

```
FOutlinerSizing UE::Sequencer::FLinkedOutlinerComputedSizingShim::GetComputedSizing() const
```

AST · строки 50–50

```
50 Возвращает ComputedSizing
```

<a id="sym-1099552"></a>

## UE::Sequencer::FLinkedOutlinerComputedSizingShim::SetComputedSizing

Source/Editor/SequencerCore/Public/MVVM/Extensions/LinkedOutlinerExtension.h, строка 51 · function

```
void UE::Sequencer::FLinkedOutlinerComputedSizingShim::SetComputedSizing(const FOutlinerSizing & InSizing)
```

Выполняет присваивание ComputedSizing из InSizing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в ComputedSizing значение InSizing
```

<a id="sym-1099553"></a>

## UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 34 · prototype

```
UE_API UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection(FViewModelTypeID InExtensionType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098594)

<a id="sym-1099554"></a>

## UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 35 · prototype

```
UE_API UE::Sequencer::FViewModelExtensionCollection::FViewModelExtensionCollection(FViewModelTypeID InExtensionType,TWeakPtr<FViewModel> InWeakModel,int32 InDesiredRecursionDepth=-1)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098595)

<a id="sym-1099555"></a>

## UE::Sequencer::FViewModelExtensionCollection::~FViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 37 · prototype

```
UE_API UE::Sequencer::FViewModelExtensionCollection::~FViewModelExtensionCollection()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098596)

<a id="sym-1099556"></a>

## UE::Sequencer::FViewModelExtensionCollection::OnExtensionsDirtied

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 41 · function

```
void UE::Sequencer::FViewModelExtensionCollection::OnExtensionsDirtied()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1099557"></a>

## UE::Sequencer::FViewModelExtensionCollection::Initialize

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 43 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::Initialize()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098597)

<a id="sym-1099558"></a>

## UE::Sequencer::FViewModelExtensionCollection::Reinitialize

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 44 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::Reinitialize(TWeakPtr<FViewModel> InWeakModel,int32 InDesiredRecursionDepth=-1)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098598)

<a id="sym-1099559"></a>

## UE::Sequencer::FViewModelExtensionCollection::Destroy

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 45 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::Destroy()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098602)

<a id="sym-1099560"></a>

## UE::Sequencer::FViewModelExtensionCollection::GetObservedModel

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 47 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModelExtensionCollection::GetObservedModel() const
```

Возвращает результат WeakModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает WeakModel.Pin()
```

<a id="sym-1099561"></a>

## UE::Sequencer::FViewModelExtensionCollection::Update

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 54 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::Update() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 93](symbols-1099.md#sym-1098599)

<a id="sym-1099562"></a>

## UE::Sequencer::FViewModelExtensionCollection::OnHierarchyUpdated

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::OnHierarchyUpdated()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098601)

<a id="sym-1099563"></a>

## UE::Sequencer::FViewModelExtensionCollection::ConditionalUpdate

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 58 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::ConditionalUpdate() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098599)

<a id="sym-1099564"></a>

## UE::Sequencer::FViewModelExtensionCollection::DestroyImpl

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 60 · prototype

```
UE_API void UE::Sequencer::FViewModelExtensionCollection::DestroyImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098603)

<a id="sym-1099565"></a>

## UE::Sequencer::FViewModelExtensionCollection::GetExtensions

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 63 · function

```
TArrayView<T * const> UE::Sequencer::FViewModelExtensionCollection::GetExtensions() const
```

AST · строки 63–71

```
66 Вызывает ConditionalUpdate()
68 Объявляет — void* const * BaseExtensions = ExtensionContainer.GetData();
69 Объявляет — T* const * Data = reinterpret_cast<T* const *>(BaseExtensions);
70 Возвращает MakeArrayView(Data, ExtensionContainer.Num())
```

<a id="sym-1099566"></a>

## UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 91 · function

```
UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection()
```

AST · строки 91–93

```
92 Инициализирует — : FViewModelExtensionCollection(T::ID)
93 Пустое тело функции.
```

<a id="sym-1099567"></a>

## UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 95 · function

```
UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection(TWeakPtr<FViewModel> InWeakModel)
```

AST · строки 95–97

```
96 Инициализирует — : FViewModelExtensionCollection(T::ID, InWeakModel)
97 Пустое тело функции.
```

<a id="sym-1099568"></a>

## UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 99 · function

```
UE::Sequencer::TViewModelExtensionCollection::TViewModelExtensionCollection(TWeakPtr<FViewModel> InWeakModel,int32 InDesiredRecursionDepth)
```

AST · строки 99–101

```
100 Инициализирует — : FViewModelExtensionCollection(T::ID, InWeakModel, InDesiredRecursionDepth)
101 Пустое тело функции.
```

<a id="sym-1099569"></a>

## UE::Sequencer::TViewModelExtensionCollection::GetExtensions

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 103 · function

```
TArrayView<T * const> UE::Sequencer::TViewModelExtensionCollection::GetExtensions() const
```

AST · строки 103–106

```
105 Возвращает FViewModelExtensionCollection::GetExtensions<T>()
```

<a id="sym-1099570"></a>

## UE::Sequencer::TViewModelExtensionCollection::FilterExtensions

Source/Editor/SequencerCore/Public/MVVM/Extensions/ViewModelExtensionCollection.h, строка 109 · function

```
void UE::Sequencer::TViewModelExtensionCollection::FilterExtensions(Predicate && InPredicate)
```

AST · строки 109–118

```
111 Цикл — for (int32 Index = ExtensionContainer.Num()-1; Index >= 0; --Index)
113   Если (!InPredicate(static_cast<T*>(ExtensionContainer[Index])))
115     Вызывает ExtensionContainer.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1099571"></a>

## UE::Sequencer::ICastable::CastedCall

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 28 · function

```
RetType UE::Sequencer::ICastable::CastedCall(RetType (InterfaceType::* MemberFunc)(ArgTypes...),ParamTypes &&...InArgs)
```

AST · строки 28–31

```
30 Возвращает Invoke(MemberFunc, this->CastThisChecked<InterfaceType>(), Forward<ParamTypes>(InArgs)...)
```

<a id="sym-1099572"></a>

## UE::Sequencer::ICastable::CastedCall

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 34 · function

```
RetType UE::Sequencer::ICastable::CastedCall(RetType (InterfaceType::* MemberFunc)(ArgTypes...),ParamTypes &&...InArgs) const
```

AST · строки 34–37

```
36 Возвращает Invoke(MemberFunc, this->CastThisChecked<InterfaceType>(), Forward<ParamTypes>(InArgs)...)
```

<a id="sym-1099573"></a>

## UE::Sequencer::ICastable::CastWeakPtr

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 40 · function

```
T * UE::Sequencer::ICastable::CastWeakPtr(const TWeakPtr<ICastable> & InWeakPtr)
```

AST · строки 40–47

```
42 Если (TSharedPtr<ICastable> Pinned = InWeakPtr.Pin())
44   Возвращает Pinned->CastThis<T>()
46 Возвращает nullptr
```

<a id="sym-1099574"></a>

## UE::Sequencer::ICastable::CastWeakPtrShared

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 50 · function

```
TSharedPtr<T> UE::Sequencer::ICastable::CastWeakPtrShared(const TWeakPtr<ICastable> & InWeakPtr)
```

AST · строки 50–57

```
52 Если (TSharedPtr<ICastable> Pinned = InWeakPtr.Pin())
54   Возвращает TSharedPtr<T>(Pinned, Pinned->CastThis<T>())
56 Возвращает nullptr
```

<a id="sym-1099575"></a>

## UE::Sequencer::ICastable::IsA

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 59 · function

```
bool UE::Sequencer::ICastable::IsA(FViewModelTypeID InType) const
```

AST · строки 59–62

```
61 Возвращает CastRaw(InType) != nullptr
```

<a id="sym-1099576"></a>

## UE::Sequencer::ICastable::IsA

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 65 · function

```
bool UE::Sequencer::ICastable::IsA() const
```

AST · строки 65–68

```
67 Возвращает CastThis<T>() != nullptr
```

<a id="sym-1099577"></a>

## UE::Sequencer::ICastable::CastRaw

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 70 · prototype

```
UE_API void * UE::Sequencer::ICastable::CastRaw(FViewModelTypeID InType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098605)

<a id="sym-1099578"></a>

## UE::Sequencer::ICastable::CastRaw

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 71 · prototype

```
UE_API const void * UE::Sequencer::ICastable::CastRaw(FViewModelTypeID InType) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098606)

<a id="sym-1099579"></a>

## UE::Sequencer::ICastable::CastThis

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 74 · function

```
T * UE::Sequencer::ICastable::CastThis()
```

AST · строки 74–77

```
76 Возвращает static_cast<T*>(const_cast<void*>(CastRaw(T::ID)))
```

<a id="sym-1099580"></a>

## UE::Sequencer::ICastable::CastThis

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 80 · function

```
const T * UE::Sequencer::ICastable::CastThis() const
```

AST · строки 80–83

```
82 Возвращает static_cast<const T*>(CastRaw(T::ID))
```

<a id="sym-1099581"></a>

## UE::Sequencer::ICastable::CastThisChecked

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 86 · function

```
T * UE::Sequencer::ICastable::CastThisChecked()
```

AST · строки 86–91

```
88 Объявляет — T* Result = CastThis<T>();
89 Вызывает check(Result)
90 Возвращает Result
```

<a id="sym-1099582"></a>

## UE::Sequencer::ICastable::CastThisChecked

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 94 · function

```
const T * UE::Sequencer::ICastable::CastThisChecked() const
```

AST · строки 94–99

```
96 Объявляет — const T* Result = CastThis<const T>();
97 Вызывает check(Result)
98 Возвращает Result
```

<a id="sym-1099583"></a>

## UE::Sequencer::ICastable::GetTypeTable

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 101 · function

```
const FCastableTypeTable & UE::Sequencer::ICastable::GetTypeTable() const
```

Границы Ctags · строки 101–106

```
104 Вызывает checkSlow(TypeTable)
105 Возвращает *TypeTable
```

<a id="sym-1099584"></a>

## UE::Sequencer::ICastable::FAutoRegisterTypeTable::FAutoRegisterTypeTable

Source/Editor/SequencerCore/Public/MVVM/ICastable.h, строка 114 · function

```
UE::Sequencer::ICastable::FAutoRegisterTypeTable::FAutoRegisterTypeTable(T * InThis)
```

AST · строки 114–118

```
116 Вызывает InThis->ID.Register()
117 Записывает в const_cast<const FCastableTypeTable*&>(InThis->TypeTable) значение InThis->ID.GetTypeTable()
```

<a id="sym-1099585"></a>

## UE::Sequencer::FSequencerCoreSelection::GetSerialNumber

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 39 · function

```
uint32 UE::Sequencer::FSequencerCoreSelection::GetSerialNumber() const
```

AST · строки 39–42

```
41 Возвращает SerialNumber
```

<a id="sym-1099586"></a>

## UE::Sequencer::FSequencerCoreSelection::IsTriggeringSelectionChangedEvents

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 47 · function

```
bool UE::Sequencer::FSequencerCoreSelection::IsTriggeringSelectionChangedEvents() const
```

AST · строки 47–50

```
49 Возвращает bTriggeringSelectionEvents
```

<a id="sym-1099587"></a>

## UE::Sequencer::FSequencerCoreSelection::SuppressEvents

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 55 · prototype

```
FSelectionEventSuppressor UE::Sequencer::FSequencerCoreSelection::SuppressEvents()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098611)

Комментарий исходника

```
Retrieve a scoped object that will suppress selection events for the duration of its lifetime on the stack
```

<a id="sym-1099588"></a>

## UE::Sequencer::FSequencerCoreSelection::SuppressEventsLongRunning

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 62 · prototype

```
TUniquePtr<FSelectionEventSuppressor> UE::Sequencer::FSequencerCoreSelection::SuppressEventsLongRunning()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098612)

Комментарий исходника

```
Retrieve a scoped object that will suppress selection events for the duration of its lifetime.
This function should only be used for longer running suppression such as those as part of a mouse-down operation.
The suppressor can be destroyed by resetting the unique pointer
```

<a id="sym-1099589"></a>

## UE::Sequencer::FSequencerCoreSelection::Empty

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 67 · prototype

```
void UE::Sequencer::FSequencerCoreSelection::Empty()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098610)

Комментарий исходника

```
Empty all the selection states within this selection class
```

<a id="sym-1099590"></a>

## UE::Sequencer::FSequencerCoreSelection::GetOutlinerSelection

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 71 · function

```
TSharedPtr<FOutlinerSelection> UE::Sequencer::FSequencerCoreSelection::GetOutlinerSelection()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–71

```
71 Возвращает nullptr
```

<a id="sym-1099591"></a>

## UE::Sequencer::FSequencerCoreSelection::GetOutlinerSelection

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 72 · function

```
TSharedPtr<const FOutlinerSelection> UE::Sequencer::FSequencerCoreSelection::GetOutlinerSelection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1099592"></a>

## UE::Sequencer::FSequencerCoreSelection::FSequencerCoreSelection

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 79 · function

```
UE::Sequencer::FSequencerCoreSelection::FSequencerCoreSelection()
```

AST · строки 79–83

```
80 Инициализирует — : ScopedSuppressionCount(0) , SerialNumber(0) , bTriggeringSelectionEvents(false)
83 Пустое тело функции.
```

<a id="sym-1099593"></a>

## UE::Sequencer::FSequencerCoreSelection::~FSequencerCoreSelection

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 85 · prototype

```
UE::Sequencer::FSequencerCoreSelection::~FSequencerCoreSelection()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099594"></a>

## UE::Sequencer::FSequencerCoreSelection::AddSelectionSet

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 91 · function

```
void UE::Sequencer::FSequencerCoreSelection::AddSelectionSet(FSelectionBase * InSelection)
```

AST · строки 91–95

```
93 Вызывает SelectionSets.Add(InSelection)
94 Записывает в InSelection->Owner значение this
```

<a id="sym-1099595"></a>

## UE::Sequencer::FSequencerCoreSelection::PreBroadcastChangeEvent

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 103 · function

```
void UE::Sequencer::FSequencerCoreSelection::PreBroadcastChangeEvent()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1099596"></a>

## UE::Sequencer::FSequencerCoreSelection::PreSelectionSetChangeEvent

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 109 · function

```
void UE::Sequencer::FSequencerCoreSelection::PreSelectionSetChangeEvent(FSelectionBase * InSelectionSet)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1099597"></a>

## UE::Sequencer::FSequencerCoreSelection::BroadcastSelectionChanged

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelection.h, строка 111 · prototype

```
void UE::Sequencer::FSequencerCoreSelection::BroadcastSelectionChanged()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098613)

<a id="sym-1099598"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::operator *

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 33 · function

```
const T & UE::Sequencer::TSelectionSetIteratorImpl::operator *() const
```

Границы Ctags · строки 33–36

```
35 Возвращает *IteratorBegin
```

<a id="sym-1099599"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 40 · function

```
UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl(typename TSet<T>::TRangedForConstIterator InIteratorBegin,typename TSet<T>::TRangedForConstIterator InIteratorEnd)
```

AST · строки 40–42

```
41 Инициализирует — : IteratorBegin(InIteratorBegin), IteratorEnd(InIteratorEnd)
42 Пустое тело функции.
```

<a id="sym-1099600"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 47 · function

```
void UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1099601"></a>

## UE::Sequencer::TSelectionSetIteratorState::TSelectionSetIteratorState

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 60 · function

```
UE::Sequencer::TSelectionSetIteratorState::TSelectionSetIteratorState(typename TSet<T>::TRangedForConstIterator InIteratorBegin,typename TSet<T>::TRangedForConstIterator InIteratorEnd)
```

AST · строки 60–64

```
61 Инициализирует — : ImplType(InIteratorBegin, InIteratorEnd)
63 Вызывает this->SkipInvalid()
```

<a id="sym-1099602"></a>

## UE::Sequencer::TSelectionSetIteratorState::operator ++

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 66 · function

```
void UE::Sequencer::TSelectionSetIteratorState::operator ++()
```

AST · строки 66–70

```
68 Операция — ++this->IteratorBegin
69 Вызывает this->SkipInvalid()
```

<a id="sym-1099603"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 72 · function

```
bool UE::Sequencer::operator !=(const TSelectionSetIteratorState<T,ImplType> & A,const TSelectionSetIteratorState<T,ImplType> & B)
```

AST · строки 72–75

```
74 Возвращает A.IteratorBegin != B.IteratorBegin && ensure(A.IteratorEnd == B.IteratorEnd)
```

<a id="sym-1099604"></a>

## UE::Sequencer::TFilteredSelectionSetIteratorImpl::operator *

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 85 · function

```
TViewModelPtr<FilterType> UE::Sequencer::TFilteredSelectionSetIteratorImpl::operator *() const
```

AST · строки 85–88

```
87 Возвращает CurrentValue
```

<a id="sym-1099605"></a>

## UE::Sequencer::TFilteredSelectionSetIteratorImpl::TFilteredSelectionSetIteratorImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 92 · function

```
UE::Sequencer::TFilteredSelectionSetIteratorImpl::TFilteredSelectionSetIteratorImpl(typename TSet<KeyType>::TRangedForConstIterator InIteratorBegin,typename TSet<KeyType>::TRangedForConstIterator InIteratorEnd)
```

AST · строки 92–94

```
93 Инициализирует — : IteratorBegin(InIteratorBegin), IteratorEnd(InIteratorEnd)
94 Пустое тело функции.
```

<a id="sym-1099606"></a>

## UE::Sequencer::TFilteredSelectionSetIteratorImpl::SkipInvalid

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 96 · function

```
void UE::Sequencer::TFilteredSelectionSetIteratorImpl::SkipInvalid()
```

AST · строки 96–108

```
98 Записывает в CurrentValue значение nullptr
99 Цикл с условием — while (IteratorBegin != IteratorEnd)
101   Записывает в CurrentValue значение CastViewModel<FilterType>(IteratorBegin->Pin())
102   Если (CurrentValue)
104     Выходит из ближайшего цикла или switch — break;
106   Операция — ++IteratorBegin
```

<a id="sym-1099607"></a>

## UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 127 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator ++()
```

AST · строки 127–130

```
129 Операция — ++Iterator
```

<a id="sym-1099608"></a>

## UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator KeyType

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 132 · function

```
UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator KeyType() const
```

Границы Ctags · строки 132–135

```
134 Возвращает *Iterator
```

<a id="sym-1099609"></a>

## UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 137 · function

```
KeyType UE::Sequencer::TUniqueFragmentSelectionSetIterator::operator *() const
```

AST · строки 137–140

```
139 Возвращает *Iterator
```

<a id="sym-1099610"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 142 · function

```
bool UE::Sequencer::operator !=(const TUniqueFragmentSelectionSetIterator<KeyType> & A,const TUniqueFragmentSelectionSetIterator<KeyType> & B)
```

Результат определяет оператор != для левого операнда A.Iterator и правого операнда B.Iterator.

AST · строки 142–145

```
144 Возвращает A.Iterator != B.Iterator
```

<a id="sym-1099611"></a>

## UE::Sequencer::TUniqueFragmentSelectionSetIterator::TUniqueFragmentSelectionSetIterator

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 152 · function

```
UE::Sequencer::TUniqueFragmentSelectionSetIterator::TUniqueFragmentSelectionSetIterator(typename TSet<KeyType>::TRangedForConstIterator InIterator)
```

AST · строки 152–154

```
153 Инициализирует — : Iterator(InIterator)
154 Пустое тело функции.
```

<a id="sym-1099612"></a>

## UE::Sequencer::TFilteredViewModelSelectionIterator::begin

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 164 · function

```
TFilteredViewModelSelectionIteratorState<StorageKeyType,FilterType> UE::Sequencer::TFilteredViewModelSelectionIterator::begin() const
```

AST · строки 164–164

```
164 Возвращает TFilteredViewModelSelectionIteratorState<StorageKeyType, FilterType>(SelectionSet->begin(), SelectionSet->end())
```

<a id="sym-1099613"></a>

## UE::Sequencer::TFilteredViewModelSelectionIterator::end

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 165 · function

```
TFilteredViewModelSelectionIteratorState<StorageKeyType,FilterType> UE::Sequencer::TFilteredViewModelSelectionIterator::end() const
```

AST · строки 165–165

```
165 Возвращает TFilteredViewModelSelectionIteratorState<StorageKeyType, FilterType>(SelectionSet->end(), SelectionSet->end())
```

<a id="sym-1099614"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::operator *

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 175 · function

```
TSharedPtr<T> UE::Sequencer::TSelectionSetIteratorImpl::operator *() const
```

Возвращает результат IteratorBegin->Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает IteratorBegin->Pin()
```

<a id="sym-1099615"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 182 · function

```
UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl(typename TSet<TWeakPtr<T>>::TRangedForConstIterator InIteratorBegin,typename TSet<TWeakPtr<T>>::TRangedForConstIterator InIteratorEnd)
```

AST · строки 182–184

```
183 Инициализирует — : IteratorBegin(InIteratorBegin), IteratorEnd(InIteratorEnd)
184 Пустое тело функции.
```

<a id="sym-1099616"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 186 · function

```
void UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid()
```

AST · строки 186–192

```
188 Цикл с условием — while (IteratorBegin != IteratorEnd && !IteratorBegin->Pin())
190   Операция — ++IteratorBegin
```

<a id="sym-1099617"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::operator *

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 205 · function

```
TViewModelPtr<T> UE::Sequencer::TSelectionSetIteratorImpl::operator *() const
```

Возвращает результат IteratorBegin->Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает IteratorBegin->Pin()
```

<a id="sym-1099618"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 212 · function

```
UE::Sequencer::TSelectionSetIteratorImpl::TSelectionSetIteratorImpl(typename TSet<TWeakViewModelPtr<T>>::TRangedForConstIterator InIteratorBegin,typename TSet<TWeakViewModelPtr<T>>::TRangedForConstIterator InIteratorEnd)
```

AST · строки 212–214

```
213 Инициализирует — : IteratorBegin(InIteratorBegin), IteratorEnd(InIteratorEnd)
214 Пустое тело функции.
```

<a id="sym-1099619"></a>

## UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionIterators.h, строка 216 · function

```
void UE::Sequencer::TSelectionSetIteratorImpl::SkipInvalid()
```

AST · строки 216–222

```
218 Цикл с условием — while (IteratorBegin != IteratorEnd && !IteratorBegin->Pin())
220   Операция — ++IteratorBegin
```

<a id="sym-1099620"></a>

## UE::Sequencer::FSelectionBase::Empty

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 33 · prototype

```
void UE::Sequencer::FSelectionBase::Empty()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098614)

Комментарий исходника

```
Empty this selection set
```

<a id="sym-1099621"></a>

## UE::Sequencer::FSelectionBase::HasPendingChanges

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 38 · function

```
bool UE::Sequencer::FSelectionBase::HasPendingChanges() const
```

AST · строки 38–41

```
40 Возвращает bSelectionChanged
```

<a id="sym-1099622"></a>

## UE::Sequencer::FSelectionBase::FSelectionBase

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 48 · function

```
UE::Sequencer::FSelectionBase::FSelectionBase()
```

AST · строки 48–51

```
49 Инициализирует — : Owner(nullptr) , bSelectionChanged(false)
51 Пустое тело функции.
```

<a id="sym-1099623"></a>

## UE::Sequencer::FSelectionBase::~FSelectionBase

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 53 · prototype

```
UE::Sequencer::FSelectionBase::~FSelectionBase()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099624"></a>

## UE::Sequencer::FSelectionBase::GetOwner

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 58 · function

```
FSequencerCoreSelection * UE::Sequencer::FSelectionBase::GetOwner() const
```

AST · строки 58–61

```
60 Возвращает Owner
```

<a id="sym-1099625"></a>

## UE::Sequencer::FSelectionBase::ReportChanges

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 66 · prototype

```
void UE::Sequencer::FSelectionBase::ReportChanges(bool bInSelectionChanged=true)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098615)

Комментарий исходника

```
Called by derived classes when they have changed
```

<a id="sym-1099626"></a>

## UE::Sequencer::FSelectionBase::EmptyImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 73 · prototype

```
void UE::Sequencer::FSelectionBase::EmptyImpl()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099627"></a>

## UE::Sequencer::TSelectionSetBase::Num

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 125 · function

```
int32 UE::Sequencer::TSelectionSetBase::Num() const
```

Возвращает результат SelectionSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает SelectionSet.Num()
```

<a id="sym-1099628"></a>

## UE::Sequencer::TSelectionSetBase::GetSelected

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 133 · function

```
const TSet<KeyType> & UE::Sequencer::TSelectionSetBase::GetSelected() const
```

Границы Ctags · строки 133–136

```
135 Возвращает SelectionSet
```

<a id="sym-1099629"></a>

## UE::Sequencer::TSelectionSetBase::IsSelected

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 141 · function

```
bool UE::Sequencer::TSelectionSetBase::IsSelected(KeyType InKey) const
```

Возвращает результат SelectionSet.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает SelectionSet.Contains(InKey)
```

<a id="sym-1099630"></a>

## UE::Sequencer::TSelectionSetBase::Select

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 152 · function

```
void UE::Sequencer::TSelectionSetBase::Select(KeyType InKey,bool * OutNewlySelected=nullptr)
```

AST · строки 152–165

```
154 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
156 Объявляет — const bool bAlreadySelected = SelectionSet.Contains(InKey);
157 Если (!bAlreadySelected)
159   Вызывает SelectRange(MakeArrayView(&InKey, 1), OutNewlySelected)
161 Иначе
161   Если (OutNewlySelected)
163     Записывает в *OutNewlySelected значение false
```

<a id="sym-1099631"></a>

## UE::Sequencer::TSelectionSetBase::SelectRange

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 174 · function

```
void UE::Sequencer::TSelectionSetBase::SelectRange(RangeType Range,bool * OutAnySelected=nullptr)
```

AST · строки 174–203

```
176 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
178 Объявляет — const int32 PreviousNum = SelectionSet.Num();
180 Объявляет — MixinType* This = static_cast<MixinType*>(this);
182 Перебор — for (const auto& Key : Range)
184   Если (static_cast<MixinType*>(this)->OnSelectItem(Key))
186     Вызывает SelectionSet.Add(Key)
190 Если (SelectionSet.Num() != PreviousNum)
192   Вызывает ReportChanges()
194   Если (OutAnySelected)
196     Записывает в *OutAnySelected значение true
199 Иначе
199   Если (OutAnySelected)
201     Записывает в *OutAnySelected значение false
```

<a id="sym-1099632"></a>

## UE::Sequencer::TSelectionSetBase::ReplaceWith

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 210 · function

```
void UE::Sequencer::TSelectionSetBase::ReplaceWith(TSelectionSetBase<MixinType,KeyType> && OtherSelection)
```

AST · строки 210–230

```
212 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
214 Объявляет — const int32 PreviousNum = SelectionSet.Num();
216 Перебор — for (const KeyType& Key : SelectionSet)
218   Вызывает static_cast<MixinType*>(this)->OnDeselectItem(Key)
221 Записывает в SelectionSet значение MoveTemp(OtherSelection.SelectionSet)
222 Вызывает OtherSelection.SelectionSet.Empty()
224 Перебор — for (const KeyType& Key : SelectionSet)
226   Вызывает static_cast<MixinType*>(this)->OnSelectItem(Key)
229 Вызывает ReportChanges()
```

<a id="sym-1099633"></a>

## UE::Sequencer::TSelectionSetBase::Deselect

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 235 · function

```
void UE::Sequencer::TSelectionSetBase::Deselect(KeyType InKey)
```

AST · строки 235–245

```
237 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
239 Объявляет — const int32 PreviousNum = SelectionSet.Num();
240 Вызывает static_cast<MixinType*>(this)->OnDeselectItem(InKey)
242 Вызывает SelectionSet.Remove(InKey)
244 Вызывает ReportChanges(SelectionSet.Num() != PreviousNum)
```

<a id="sym-1099634"></a>

## UE::Sequencer::TSelectionSetBase::Empty

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 250 · function

```
void UE::Sequencer::TSelectionSetBase::Empty()
```

AST · строки 250–264

```
252 Если (SelectionSet.Num() != 0)
254   Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
256   Перебор — for (const KeyType& Key : SelectionSet)
258     Вызывает static_cast<MixinType*>(this)->OnDeselectItem(Key)
261   Вызывает SelectionSet.Empty()
262   Вызывает ReportChanges()
```

<a id="sym-1099635"></a>

## UE::Sequencer::TSelectionSetBase::RemoveByPredicate

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 270 · function

```
void UE::Sequencer::TSelectionSetBase::RemoveByPredicate(Filter && InFilter)
```

AST · строки 270–289

```
272 Если (SelectionSet.Num() != 0)
274   Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
276   Объявляет — bool bChanged = false;
277   Цикл — for (auto It = SelectionSet.CreateIterator(); It; ++It)
279     Объявляет — const KeyType Key = *It;
280     Если (InFilter(Key))
282       Вызывает It.RemoveCurrent()
283       Записывает в bChanged значение true
287   Вызывает ReportChanges(bChanged)
```

<a id="sym-1099636"></a>

## UE::Sequencer::TSelectionSetBase::begin

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 294 · function

```
TSelectionSetIteratorState<KeyType> UE::Sequencer::TSelectionSetBase::begin() const
```

AST · строки 294–294

```
294 Возвращает TSelectionSetIteratorState<KeyType>(SelectionSet.begin(), SelectionSet.end())
```

<a id="sym-1099637"></a>

## UE::Sequencer::TSelectionSetBase::end

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 295 · function

```
TSelectionSetIteratorState<KeyType> UE::Sequencer::TSelectionSetBase::end() const
```

AST · строки 295–295

```
295 Возвращает TSelectionSetIteratorState<KeyType>(SelectionSet.end(), SelectionSet.end())
```

<a id="sym-1099638"></a>

## UE::Sequencer::TSelectionSetBase::OnSelectItem

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 298 · function

```
bool UE::Sequencer::TSelectionSetBase::OnSelectItem(const KeyType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–298

```
298 Возвращает true
```

<a id="sym-1099639"></a>

## UE::Sequencer::TSelectionSetBase::OnDeselectItem

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 299 · function

```
void UE::Sequencer::TSelectionSetBase::OnDeselectItem(const KeyType &)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1099640"></a>

## UE::Sequencer::TSelectionSetBase::EmptyImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 303 · function

```
void UE::Sequencer::TSelectionSetBase::EmptyImpl()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает Empty()
```

<a id="sym-1099641"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::Num

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 327 · function

```
int32 UE::Sequencer::TUniqueFragmentSelectionSet::Num() const
```

Возвращает результат SelectionSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает SelectionSet.Num()
```

<a id="sym-1099642"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::GetSelected

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 335 · function

```
const TSet<KeyType> & UE::Sequencer::TUniqueFragmentSelectionSet::GetSelected() const
```

Границы Ctags · строки 335–338

```
337 Возвращает SelectionSet
```

<a id="sym-1099643"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::GetModelForKey

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 343 · function

```
TViewModelPtr<ModelType> UE::Sequencer::TUniqueFragmentSelectionSet::GetModelForKey(KeyType InKey) const
```

AST · строки 343–346

```
345 Возвращает KeyToViewModel.FindRef(InKey).Pin()
```

<a id="sym-1099644"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::IsSelected

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 351 · function

```
bool UE::Sequencer::TUniqueFragmentSelectionSet::IsSelected(KeyType InKey) const
```

Возвращает результат SelectionSet.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает SelectionSet.Contains(InKey)
```

<a id="sym-1099645"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::Select

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 362 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::Select(TViewModelPtr<ModelType> InOwner,KeyType InKey,bool * OutNewlySelected=nullptr)
```

AST · строки 362–366

```
364 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
365 Вызывает SelectRange(InOwner, MakeArrayView(&InKey, 1), OutNewlySelected)
```

<a id="sym-1099646"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::SelectRange

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 375 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::SelectRange(TViewModelPtr<ModelType> InOwner,RangeType Range,bool * OutAnySelected=nullptr)
```

AST · строки 375–404

```
377 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
379 Объявляет — const int32 PreviousNum = SelectionSet.Num();
381 Перебор — for (const auto& Key : Range)
383   Объявляет — bool bAlreadySelected = false;
384   Вызывает SelectionSet.Add(Key, &bAlreadySelected)
385   Если (!bAlreadySelected)
387     Вызывает KeyToViewModel.Add(Key, InOwner)
391 Если (SelectionSet.Num() != PreviousNum)
393   Вызывает ReportChanges()
395   Если (OutAnySelected)
397     Записывает в *OutAnySelected значение true
400 Иначе
400   Если (OutAnySelected)
402     Записывает в *OutAnySelected значение false
```

<a id="sym-1099647"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::ReplaceWith

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 411 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::ReplaceWith(TUniqueFragmentSelectionSet<KeyType,ModelType> && OtherSelection)
```

AST · строки 411–424

```
413 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
415 Объявляет — const int32 PreviousNum = SelectionSet.Num();
417 Записывает в SelectionSet значение MoveTemp(OtherSelection.SelectionSet)
418 Записывает в KeyToViewModel значение MoveTemp(OtherSelection.KeyToViewModel)
420 Вызывает OtherSelection.SelectionSet.Empty()
421 Вызывает OtherSelection.KeyToViewModel.Empty()
423 Вызывает ReportChanges(SelectionSet.Num() != PreviousNum)
```

<a id="sym-1099648"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::Deselect

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 429 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::Deselect(KeyType InKey)
```

AST · строки 429–439

```
431 Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
433 Объявляет — const int32 PreviousNum = SelectionSet.Num();
435 Вызывает SelectionSet.Remove(InKey)
436 Вызывает KeyToViewModel.Remove(InKey)
438 Вызывает ReportChanges(SelectionSet.Num() != PreviousNum)
```

<a id="sym-1099649"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::Empty

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 444 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::Empty()
```

AST · строки 444–453

```
446 Если (SelectionSet.Num() != 0)
448   Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
449   Вызывает SelectionSet.Empty()
450   Вызывает KeyToViewModel.Empty()
451   Вызывает ReportChanges()
```

<a id="sym-1099650"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::RemoveByPredicate

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 459 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::RemoveByPredicate(Filter && InFilter)
```

AST · строки 459–479

```
461 Если (SelectionSet.Num() != 0)
463   Объявляет — FSelectionEventSuppressor Suppressor(GetOwner());
465   Объявляет — bool bChanged = false;
466   Цикл — for (auto It = SelectionSet.CreateIterator(); It; ++It)
468     Объявляет — const KeyType Key = *It;
469     Если (InFilter(Key))
471       Вызывает KeyToViewModel.Remove(Key)
472       Вызывает It.RemoveCurrent()
473       Записывает в bChanged значение true
477   Вызывает ReportChanges(bChanged)
```

<a id="sym-1099651"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::begin

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 483 · function

```
TUniqueFragmentSelectionSetIterator<KeyType> UE::Sequencer::TUniqueFragmentSelectionSet::begin() const
```

AST · строки 483–483

```
483 Возвращает TUniqueFragmentSelectionSetIterator<KeyType>(SelectionSet.begin())
```

<a id="sym-1099652"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::end

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 484 · function

```
TUniqueFragmentSelectionSetIterator<KeyType> UE::Sequencer::TUniqueFragmentSelectionSet::end() const
```

AST · строки 484–484

```
484 Возвращает TUniqueFragmentSelectionSetIterator<KeyType>(SelectionSet.end())
```

<a id="sym-1099653"></a>

## UE::Sequencer::TUniqueFragmentSelectionSet::EmptyImpl

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerCoreSelectionTypes.h, строка 488 · function

```
void UE::Sequencer::TUniqueFragmentSelectionSet::EmptyImpl()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает Empty()
```

<a id="sym-1099654"></a>

## UE::Sequencer::FOutlinerSelection::Filter

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerOutlinerSelection.h, строка 26 · function

```
TFilteredViewModelSelectionIterator<TWeakViewModelPtr<IOutlinerExtension>,FilterType> UE::Sequencer::FOutlinerSelection::Filter() const
```

AST · строки 26–29

```
28 Возвращает TFilteredViewModelSelectionIterator<TWeakViewModelPtr<IOutlinerExtension>, FilterType>{ &GetSelected() }
```

<a id="sym-1099655"></a>

## UE::Sequencer::FOutlinerSelection::OnSelectItem

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerOutlinerSelection.h, строка 35 · prototype

```
bool UE::Sequencer::FOutlinerSelection::OnSelectItem(const TWeakViewModelPtr<IOutlinerExtension> & WeakViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098616)

<a id="sym-1099656"></a>

## UE::Sequencer::FOutlinerSelection::OnDeselectItem

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerOutlinerSelection.h, строка 36 · prototype

```
void UE::Sequencer::FOutlinerSelection::OnDeselectItem(const TWeakViewModelPtr<IOutlinerExtension> & WeakViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098617)

<a id="sym-1099657"></a>

## UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 18 · prototype

```
UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor(FSequencerCoreSelection * InSelection)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098618)

<a id="sym-1099658"></a>

## UE::Sequencer::FSelectionEventSuppressor::~FSelectionEventSuppressor

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 19 · prototype

```
UE::Sequencer::FSelectionEventSuppressor::~FSelectionEventSuppressor()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098619)

<a id="sym-1099659"></a>

## UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 21 · prototype

```
UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor(const FSelectionEventSuppressor &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099660"></a>

## UE::Sequencer::FSelectionEventSuppressor::operator =

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 22 · prototype

```
void UE::Sequencer::FSelectionEventSuppressor::operator =(const FSelectionEventSuppressor &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099661"></a>

## UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 24 · prototype

```
UE::Sequencer::FSelectionEventSuppressor::FSelectionEventSuppressor(FSelectionEventSuppressor &&)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099662"></a>

## UE::Sequencer::FSelectionEventSuppressor::operator =

Source/Editor/SequencerCore/Public/MVVM/Selection/SequencerSelectionEventSuppressor.h, строка 25 · prototype

```
void UE::Sequencer::FSelectionEventSuppressor::operator =(FSelectionEventSuppressor &&)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099663"></a>

## UE::Sequencer::TSharedListItem::~TSharedListItem

Source/Editor/SequencerCore/Public/MVVM/SharedList.h, строка 16 · function

```
UE::Sequencer::TSharedListItem::~TSharedListItem()
```

Передаёт управление Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Unlink()
```

<a id="sym-1099664"></a>

## UE::Sequencer::TSharedListItem::Next

Source/Editor/SequencerCore/Public/MVVM/SharedList.h, строка 21 · function

```
TSharedPtr<T> UE::Sequencer::TSharedListItem::Next() const
```

AST · строки 21–24

```
23 Возвращает NextLink
```

<a id="sym-1099665"></a>

## UE::Sequencer::TSharedListItem::Link

Source/Editor/SequencerCore/Public/MVVM/SharedList.h, строка 26 · function

```
void UE::Sequencer::TSharedListItem::Link(TSharedPtr<T> & Head)
```

AST · строки 26–36

```
28 Если (Head)
30   Записывает в Head->PrevLink значение &NextLink
33 Записывает в NextLink значение Head
34 Записывает в PrevLink значение &Head
35 Записывает в Head значение this->AsShared()
```

<a id="sym-1099666"></a>

## UE::Sequencer::TSharedListItem::Unlink

Source/Editor/SequencerCore/Public/MVVM/SharedList.h, строка 38 · function

```
void UE::Sequencer::TSharedListItem::Unlink()
```

AST · строки 38–51

```
40 Если (NextLink)
42   Записывает в NextLink->PrevLink значение PrevLink
44 Если (PrevLink)
46   Записывает в *PrevLink значение NextLink
49 Записывает в NextLink значение nullptr
50 Записывает в PrevLink значение nullptr
```

<a id="sym-1099667"></a>

## UE::Sequencer::FSharedViewModelData::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 30 · prototype

```
UE::Sequencer::FSharedViewModelData::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FSharedViewModelData,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099668"></a>

## UE::Sequencer::FSharedViewModelData::PreHierarchicalChange

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 32 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::PreHierarchicalChange(const TSharedPtr<FViewModel> & InChangedModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098624)

<a id="sym-1099669"></a>

## UE::Sequencer::FSharedViewModelData::BroadcastHierarchicalChange

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 33 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::BroadcastHierarchicalChange(const TSharedPtr<FViewModel> & InChangedModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098625)

<a id="sym-1099670"></a>

## UE::Sequencer::FSharedViewModelData::ReportLatentHierarchicalOperations

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 35 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::ReportLatentHierarchicalOperations()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098626)

<a id="sym-1099671"></a>

## UE::Sequencer::FSharedViewModelData::SubscribeToHierarchyChanged

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 37 · prototype

```
UE_API FSimpleMulticastDelegate & UE::Sequencer::FSharedViewModelData::SubscribeToHierarchyChanged(const TSharedPtr<FViewModel> & InModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098620)

<a id="sym-1099672"></a>

## UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 38 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged(const TSharedPtr<FViewModel> & InModel,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098621)

<a id="sym-1099673"></a>

## UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 39 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::UnsubscribeFromHierarchyChanged(const TSharedPtr<FViewModel> & InModel,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098622)

<a id="sym-1099674"></a>

## UE::Sequencer::FSharedViewModelData::PurgeStaleHandlers

Source/Editor/SequencerCore/Public/MVVM/SharedViewModelData.h, строка 41 · prototype

```
UE_API void UE::Sequencer::FSharedViewModelData::PurgeStaleHandlers()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098623)

<a id="sym-1099675"></a>

## UE::Sequencer::TViewModelPtrStorage::Get

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 26 · function

```
T * UE::Sequencer::TViewModelPtrStorage::Get() const
```

AST · строки 26–29

```
28 Возвращает Extension
```

<a id="sym-1099676"></a>

## UE::Sequencer::TViewModelPtrStorage::GetModel

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 30 · function

```
const TSharedPtr<ViewModelType> & UE::Sequencer::TViewModelPtrStorage::GetModel() const
```

Границы Ctags · строки 30–33

```
32 Возвращает SharedModel
```

<a id="sym-1099677"></a>

## UE::Sequencer::TViewModelPtrStorage::Set

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 35 · function

```
void UE::Sequencer::TViewModelPtrStorage::Set(TSharedPtr<ViewModelType> InModel,T * ExtensionPtr)
```

AST · строки 35–47

```
37 Если (ExtensionPtr)
39   Записывает в SharedModel значение InModel
40   Записывает в Extension значение ExtensionPtr
42 Иначе
44   Записывает в SharedModel значение nullptr
45   Записывает в Extension значение nullptr
```

<a id="sym-1099678"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<ViewModelType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 59 · function

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<ViewModelType>() const
```

Границы Ctags · строки 59–62

```
61 Возвращает static_cast<const TViewModelPtr<T>*>(this)->Storage.GetModel()
```

<a id="sym-1099679"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<T>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 63 · function

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<T>() const
```

Границы Ctags · строки 63–67

```
65 Объявляет — const TViewModelPtr<T>* This = static_cast<const TViewModelPtr<T>*>(this);
66 Возвращает TSharedPtr<T>(This->Storage.SharedModel, This->Storage.Extension)
```

<a id="sym-1099680"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<ViewModelType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 68 · function

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<ViewModelType>() const
```

Границы Ctags · строки 68–71

```
70 Возвращает TSharedPtr<ViewModelType>(*this)
```

<a id="sym-1099681"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<T>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 72 · function

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<T>() const
```

Границы Ctags · строки 72–75

```
74 Возвращает TSharedPtr<T>(*this)
```

<a id="sym-1099682"></a>

## UE::Sequencer::TViewModelConversions::AsWeak

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 76 · function

```
TWeakViewModelPtr<T> UE::Sequencer::TViewModelConversions::AsWeak() const
```

AST · строки 76–79

```
78 Возвращает *static_cast<const TViewModelPtr<T>*>(this)
```

<a id="sym-1099683"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<FViewModel>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 84 · prototype

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<FViewModel>() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098627)

<a id="sym-1099684"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<FViewModel>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 85 · prototype

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<FViewModel>() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098628)

<a id="sym-1099685"></a>

## UE::Sequencer::TViewModelConversions::AsWeak

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 87 · prototype

```
TWeakViewModelPtr<FViewModel> UE::Sequencer::TViewModelConversions::AsWeak() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098629)

<a id="sym-1099686"></a>

## UE::Sequencer::TViewModelConversions::operator TSharedPtr<const FViewModel>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 92 · prototype

```
UE::Sequencer::TViewModelConversions::operator TSharedPtr<const FViewModel>() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098630)

<a id="sym-1099687"></a>

## UE::Sequencer::TViewModelConversions::operator TWeakPtr<const FViewModel>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 93 · prototype

```
UE::Sequencer::TViewModelConversions::operator TWeakPtr<const FViewModel>() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098631)

<a id="sym-1099688"></a>

## UE::Sequencer::TViewModelConversions::AsWeak

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 95 · prototype

```
TWeakViewModelPtr<const FViewModel> UE::Sequencer::TViewModelConversions::AsWeak() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098632)

<a id="sym-1099689"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 111 · prototype

```
UE::Sequencer::TViewModelPtr::TViewModelPtr()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099690"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 112 · prototype

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(const TViewModelPtr &)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099691"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 113 · prototype

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(const TViewModelPtr &)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1099692"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 114 · prototype

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(TViewModelPtr &&)
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099693"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 115 · prototype

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(TViewModelPtr &&)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1099694"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 117 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(T * InViewModelType)
```

AST · строки 117–120

```
119 Вызывает Storage.Set(InViewModelType->AsShared(), InViewModelType)
```

<a id="sym-1099695"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 122 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(TSharedPtr<ViewModelType> InModel,T * InExtension)
```

AST · строки 122–128

```
124 Если (InExtension)
126   Вызывает Storage.Set(InModel, InExtension)
```

<a id="sym-1099696"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 131 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(const TViewModelPtr<OtherType> & In)
```

AST · строки 131–141

```
133 Если (TPointerIsConvertibleFromTo<OtherType, T>::Value)
135   Вызывает Storage.Set(In.Storage.SharedModel, In.Storage.Get())
137 Иначе
139   Вызывает Storage.Set(In.Storage.SharedModel, In.Storage.SharedModel.Get())
```

<a id="sym-1099697"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 144 · function

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(const TViewModelPtr<OtherType> & In)
```

Границы Ctags · строки 144–155

```
146 Если (TPointerIsConvertibleFromTo<OtherType, T>::Value)
148   Вызывает Storage.Set(In.Storage.SharedModel, In.Storage.Get())
150 Иначе
152   Вызывает Storage.Set(In.Storage.SharedModel, In.Storage.SharedModel.Get())
154 Возвращает *this
```

<a id="sym-1099698"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 158 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(TYPE_OF_NULLPTR)
```

AST · строки 158–159

```
159 Пустое тело функции.
```

<a id="sym-1099699"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 162 · function

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 162–166

```
164 Вызывает Storage.Set(nullptr, nullptr)
165 Возвращает *this
```

<a id="sym-1099700"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 170 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(const TSharedPtr<ModelType> & InModel)
```

AST · строки 170–176

```
172 Операция — static_assert(TPointerIsConvertibleFromTo<ModelType, T>::Value && TPointerIsConvertibleFromTo<ModelType, ViewModelType>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
175 Вызывает Storage.Set(InModel, InModel.Get())
```

<a id="sym-1099701"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 179 · function

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(const TSharedPtr<ModelType> & InModel)
```

Границы Ctags · строки 179–186

```
181 Операция — static_assert(TPointerIsConvertibleFromTo<ModelType, T>::Value && TPointerIsConvertibleFromTo<ModelType, ViewModelType>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
184 Вызывает Storage.Set(InModel, InModel.Get())
185 Возвращает *this
```

<a id="sym-1099702"></a>

## UE::Sequencer::TViewModelPtr::TViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 190 · function

```
UE::Sequencer::TViewModelPtr::TViewModelPtr(const TSharedRef<ModelType> & InModel)
```

AST · строки 190–196

```
192 Операция — static_assert(TPointerIsConvertibleFromTo<ModelType, T>::Value && TPointerIsConvertibleFromTo<ModelType, ViewModelType>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
195 Вызывает Storage.Set(TSharedPtr<ModelType>(InModel), &InModel.Get())
```

<a id="sym-1099703"></a>

## UE::Sequencer::TViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 200 · function

```
TViewModelPtr & UE::Sequencer::TViewModelPtr::operator =(const TSharedRef<ModelType> & InModel)
```

Границы Ctags · строки 200–207

```
202 Операция — static_assert(TPointerIsConvertibleFromTo<ModelType, T>::Value && TPointerIsConvertibleFromTo<ModelType, ViewModelType>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
205 Вызывает Storage.Set(TSharedPtr<ModelType>(InModel), &InModel.Get())
206 Возвращает *this
```

<a id="sym-1099704"></a>

## UE::Sequencer::TViewModelPtr::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 215 · function

```
UE::Sequencer::TViewModelPtr::operator bool() const
```

Возвращает результат Storage.SharedModel.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает Storage.SharedModel.IsValid()
```

<a id="sym-1099705"></a>

## UE::Sequencer::TViewModelPtr::Reset

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 223 · function

```
void UE::Sequencer::TViewModelPtr::Reset()
```

Передаёт управление Storage.Set с аргументами nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Storage.Set(nullptr, nullptr)
```

<a id="sym-1099706"></a>

## UE::Sequencer::TViewModelPtr::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 231 · function

```
T * UE::Sequencer::TViewModelPtr::operator ->() const
```

AST · строки 231–236

```
233 Объявляет — T* Ptr = Storage.Get();
234 Вызывает checkf(Ptr, TEXT("Attempting to access a nullptr."))
235 Возвращает Ptr
```

<a id="sym-1099707"></a>

## UE::Sequencer::TViewModelPtr::Get

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 241 · function

```
T * UE::Sequencer::TViewModelPtr::Get() const
```

Возвращает результат Storage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Storage.Get()
```

<a id="sym-1099708"></a>

## UE::Sequencer::TViewModelPtr::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 249 · function

```
T & UE::Sequencer::TViewModelPtr::operator *() const
```

Границы Ctags · строки 249–254

```
251 Объявляет — T* Ptr = Storage.Get();
252 Вызывает checkf(Ptr, TEXT("Attempting to access a nullptr."))
253 Возвращает *Ptr
```

<a id="sym-1099709"></a>

## UE::Sequencer::TViewModelPtr::AsModel

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 259 · function

```
TSharedPtr<ViewModelType> UE::Sequencer::TViewModelPtr::AsModel() const
```

AST · строки 259–262

```
261 Возвращает Storage.SharedModel
```

<a id="sym-1099710"></a>

## UE::Sequencer::TViewModelPtr::ToSharedRef

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 263 · function

```
TSharedRef<T> UE::Sequencer::TViewModelPtr::ToSharedRef() const
```

AST · строки 263–266

```
265 Возвращает TSharedPtr<T>(*this).ToSharedRef()
```

<a id="sym-1099711"></a>

## UE::Sequencer::TViewModelPtr::IsValid

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 267 · function

```
bool UE::Sequencer::TViewModelPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Storage.Extension и правого операнда nullptr.

AST · строки 267–270

```
269 Возвращает Storage.Extension != nullptr
```

<a id="sym-1099712"></a>

## UE::Sequencer::TViewModelPtr::ImplicitCast

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 276 · prototype

```
TImplicitViewModelCast<ViewModelType> UE::Sequencer::TViewModelPtr::ImplicitCast() const
```

Комментарий исходника

```
Return a proxy type that is able to implicitly convert this view
model to any other TViewModel<IMyExtension> or TSharedPtr<IMyExtension>
```

<a id="sym-1099713"></a>

## UE::Sequencer::TViewModelPtr::ImplicitCastChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 277 · prototype

```
TImplicitViewModelCastChecked<ViewModelType> UE::Sequencer::TViewModelPtr::ImplicitCastChecked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1099714"></a>

## UE::Sequencer::GetTypeHash

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 282 · function

```
uint32 UE::Sequencer::GetTypeHash(const TViewModelPtr<T> & In)
```

Возвращает результат GetTypeHash с аргументами In.Storage.SharedModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает GetTypeHash(In.Storage.SharedModel)
```

<a id="sym-1099715"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 290 · function

```
bool UE::Sequencer::operator ==(const TViewModelPtr<T> & A,const TViewModelPtr<T> & B)
```

Результат определяет оператор == для левого операнда A.Storage.SharedModel и правого операнда B.Storage.SharedModel.

AST · строки 290–293

```
292 Возвращает A.Storage.SharedModel == B.Storage.SharedModel
```

<a id="sym-1099716"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 294 · function

```
bool UE::Sequencer::operator !=(const TViewModelPtr<T> & A,const TViewModelPtr<T> & B)
```

Результат определяет оператор != для левого операнда A.Storage.SharedModel и правого операнда B.Storage.SharedModel.

AST · строки 294–297

```
296 Возвращает A.Storage.SharedModel != B.Storage.SharedModel
```

<a id="sym-1099717"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 300 · function

```
bool UE::Sequencer::operator ==(const TViewModelPtr<T> & A,const TSharedPtr<SharedType> & B)
```

Результат определяет оператор == для левого операнда A.Storage.SharedModel и правого операнда B.

AST · строки 300–303

```
302 Возвращает A.Storage.SharedModel == B
```

<a id="sym-1099718"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 305 · function

```
bool UE::Sequencer::operator !=(const TViewModelPtr<T> & A,const TSharedPtr<SharedType> & B)
```

Результат определяет оператор != для левого операнда A.Storage.SharedModel и правого операнда B.

AST · строки 305–308

```
307 Возвращает A.Storage.SharedModel != B
```

<a id="sym-1099719"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 311 · function

```
bool UE::Sequencer::operator ==(const TViewModelPtr<T> & A,const TSharedRef<SharedType> & B)
```

Результат определяет оператор == для левого операнда A.Storage.SharedModel и правого операнда B.

AST · строки 311–314

```
313 Возвращает A.Storage.SharedModel == B
```

<a id="sym-1099720"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 316 · function

```
bool UE::Sequencer::operator !=(const TViewModelPtr<T> & A,const TSharedRef<SharedType> & B)
```

Результат определяет оператор != для левого операнда A.Storage.SharedModel и правого операнда B.

AST · строки 316–319

```
318 Возвращает A.Storage.SharedModel != B
```

<a id="sym-1099721"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 321 · function

```
bool UE::Sequencer::operator ==(const TViewModelPtr<T> & A,TYPE_OF_NULLPTR B)
```

Результат определяет оператор == для левого операнда A.Storage.SharedModel и правого операнда nullptr.

AST · строки 321–324

```
323 Возвращает A.Storage.SharedModel == nullptr
```

<a id="sym-1099722"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 325 · function

```
bool UE::Sequencer::operator !=(const TViewModelPtr<T> & A,TYPE_OF_NULLPTR B)
```

Результат определяет оператор != для левого операнда A.Storage.SharedModel и правого операнда nullptr.

AST · строки 325–328

```
327 Возвращает A.Storage.SharedModel != nullptr
```

<a id="sym-1099723"></a>

## UE::Sequencer::CastViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 340 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModel(const TSharedRef<InModelType> & InViewModel)
```

AST · строки 340–343

```
342 Возвращает TViewModelPtr<OutModelType>(InViewModel, InViewModel->template CastThis<OutModelType>())
```

<a id="sym-1099724"></a>

## UE::Sequencer::CastViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 345 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModel(const TSharedPtr<InModelType> & InViewModel)
```

AST · строки 345–352

```
347 Если (!InViewModel)
349   Возвращает nullptr
351 Возвращает TViewModelPtr<OutModelType>(InViewModel, InViewModel->template CastThis<OutModelType>())
```

<a id="sym-1099725"></a>

## UE::Sequencer::CastViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 354 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModel(const TViewModelPtr<InModelType> & InViewModel)
```

Возвращает результат InViewModel.ImplicitCast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает InViewModel.ImplicitCast()
```

<a id="sym-1099726"></a>

## UE::Sequencer::CastViewModelChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 360 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModelChecked(const TSharedRef<InModelType> & InViewModel)
```

AST · строки 360–365

```
362 Объявляет — OutModelType* Extension = InViewModel->template CastThis<OutModelType>();
363 Вызывает check(Extension)
364 Возвращает TViewModelPtr<OutModelType>(InViewModel, Extension)
```

<a id="sym-1099727"></a>

## UE::Sequencer::CastViewModelChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 367 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModelChecked(const TSharedPtr<InModelType> & InViewModel)
```

AST · строки 367–372

```
369 Объявляет — OutModelType* Extension = InViewModel ? InViewModel->template CastThis<OutModelType>() : nullptr;
370 Вызывает check(Extension)
371 Возвращает TViewModelPtr<OutModelType>(InViewModel, Extension)
```

<a id="sym-1099728"></a>

## UE::Sequencer::CastViewModelChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 374 · function

```
TViewModelPtr<OutModelType> UE::Sequencer::CastViewModelChecked(const TViewModelPtr<InModelType> & InViewModel)
```

AST · строки 374–379

```
376 Объявляет — TViewModelPtr<OutModelType> Result = InViewModel.ImplicitCast();
377 Вызывает check(Result)
378 Возвращает Result
```

<a id="sym-1099729"></a>

## UE::Sequencer::TWeakViewModelConversions::operator TWeakPtr<ViewModelType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 405 · function

```
UE::Sequencer::TWeakViewModelConversions::operator TWeakPtr<ViewModelType>() const
```

Границы Ctags · строки 405–408

```
407 Возвращает static_cast<const TWeakViewModelPtr<T>*>(this)->WeakModel
```

<a id="sym-1099730"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 420 · prototype

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr()
```

Явное объявление · строки 420–420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099731"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 421 · prototype

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(const TWeakViewModelPtr &)
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099732"></a>

## UE::Sequencer::TWeakViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 422 · prototype

```
TWeakViewModelPtr & UE::Sequencer::TWeakViewModelPtr::operator =(const TWeakViewModelPtr &)
```

Явное объявление · строки 422–422

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1099733"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 423 · prototype

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(TWeakViewModelPtr &&)
```

Явное объявление · строки 423–423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099734"></a>

## UE::Sequencer::TWeakViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 424 · prototype

```
TWeakViewModelPtr & UE::Sequencer::TWeakViewModelPtr::operator =(TWeakViewModelPtr &&)
```

Явное объявление · строки 424–424

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1099735"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 426 · function

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(TYPE_OF_NULLPTR)
```

AST · строки 426–427

```
427 Пустое тело функции.
```

<a id="sym-1099736"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 430 · function

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(const TWeakPtr<OtherType> & InModel)
```

AST · строки 430–436

```
432 Операция — static_assert(TPointerIsConvertibleFromTo<OtherType, T>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
435 Записывает в WeakModel значение InModel
```

<a id="sym-1099737"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 438 · function

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(const TSharedPtr<OtherType> & InModel)
```

AST · строки 438–444

```
440 Операция — static_assert(TPointerIsConvertibleFromTo<OtherType, T>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
443 Записывает в WeakModel значение InModel
```

<a id="sym-1099738"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 446 · function

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(const TSharedRef<OtherType> & InModel)
```

AST · строки 446–452

```
448 Операция — static_assert(TPointerIsConvertibleFromTo<OtherType, T>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
451 Записывает в WeakModel значение InModel
```

<a id="sym-1099739"></a>

## UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 455 · function

```
UE::Sequencer::TWeakViewModelPtr::TWeakViewModelPtr(const TViewModelPtr<OtherType> & InModel)
```

AST · строки 455–461

```
457 Операция — static_assert(std::is_same_v<T, ViewModelType> || TPointerIsConvertibleFromTo<OtherType, T>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
460 Записывает в WeakModel значение InModel.AsModel()
```

<a id="sym-1099740"></a>

## UE::Sequencer::TWeakViewModelPtr::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 464 · function

```
TWeakViewModelPtr & UE::Sequencer::TWeakViewModelPtr::operator =(const TViewModelPtr<OtherType> & InModel)
```

Границы Ctags · строки 464–471

```
466 Операция — static_assert(std::is_same_v<T, ViewModelType> || TPointerIsConvertibleFromTo<OtherType, T>::Value, "Construction from shared pointers is only supported for related types. Please use CastViewModel<> to cast to the correct type.");
469 Записывает в WeakModel значение InModel.AsModel()
470 Возвращает *this
```

<a id="sym-1099741"></a>

## UE::Sequencer::TWeakViewModelPtr::Pin

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 474 · function

```
TViewModelPtr<T> UE::Sequencer::TWeakViewModelPtr::Pin() const
```

AST · строки 474–478

```
476 Объявляет — TSharedPtr<ViewModelType> Model = WeakModel.Pin();
477 Возвращает CastViewModel<T>(Model)
```

<a id="sym-1099742"></a>

## UE::Sequencer::TWeakViewModelPtr::ImplicitPin

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 484 · prototype

```
TImplicitWeakViewModelPin<ViewModelType> UE::Sequencer::TWeakViewModelPtr::ImplicitPin() const
```

Комментарий исходника

```
Returns a proxy object that will simultaneously Pin() and Cast() this view model
to a particular view-model or extension type
```

<a id="sym-1099743"></a>

## UE::Sequencer::GetTypeHash

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 486 · function

```
uint32 UE::Sequencer::GetTypeHash(const TWeakViewModelPtr<T> & In)
```

Возвращает результат GetTypeHash с аргументами In.WeakModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает GetTypeHash(In.WeakModel)
```

<a id="sym-1099744"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 491 · function

```
bool UE::Sequencer::operator ==(const TWeakViewModelPtr<T> & A,const TWeakViewModelPtr<T> & B)
```

Результат определяет оператор == для левого операнда A.WeakModel и правого операнда B.WeakModel.

AST · строки 491–494

```
493 Возвращает A.WeakModel == B.WeakModel
```

<a id="sym-1099745"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 496 · function

```
bool UE::Sequencer::operator !=(const TWeakViewModelPtr<T> & A,const TWeakViewModelPtr<T> & B)
```

Результат определяет оператор != для левого операнда A.WeakModel и правого операнда B.WeakModel.

AST · строки 496–499

```
498 Возвращает A.WeakModel != B.WeakModel
```

<a id="sym-1099746"></a>

## UE::Sequencer::TImplicitViewModelCastImpl::TImplicitViewModelCastImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 520 · function

```
UE::Sequencer::TImplicitViewModelCastImpl::TImplicitViewModelCastImpl(const TSharedPtr<ViewModelType> & In)
```

AST · строки 520–522

```
521 Инициализирует — : ViewModel(In)
522 Пустое тело функции.
```

<a id="sym-1099747"></a>

## UE::Sequencer::TImplicitViewModelCastImpl::operator TSharedPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 529 · function

```
UE::Sequencer::TImplicitViewModelCastImpl::operator TSharedPtr<ExtensionType>() const
```

Границы Ctags · строки 529–539

```
531 Операция — using FinalExtensionType = std::conditional_t<std::is_const_v<ViewModelType>, const ExtensionType, ExtensionType>;
533 Объявляет — TViewModelPtr<FinalExtensionType> Result = ViewModel ? ViewModel->template CastThisShared<FinalExtensionType>() : nullptr;
534 Если (bChecked)
536   Вызывает checkf(Result, TEXT("Failed to cast view model"))
538 Возвращает Result
```

<a id="sym-1099748"></a>

## UE::Sequencer::TImplicitViewModelCastImpl::operator TViewModelPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 546 · function

```
UE::Sequencer::TImplicitViewModelCastImpl::operator TViewModelPtr<ExtensionType>() const
```

Границы Ctags · строки 546–556

```
548 Операция — using FinalExtensionType = std::conditional_t<std::is_const_v<ViewModelType>, const ExtensionType, ExtensionType>;
550 Объявляет — TViewModelPtr<FinalExtensionType> Result = ViewModel ? ViewModel->template CastThisShared<ExtensionType>() : nullptr;
551 Если (bChecked)
553   Вызывает checkf(Result, TEXT("Failed to cast view model"))
555 Возвращает Result
```

<a id="sym-1099749"></a>

## UE::Sequencer::TImplicitViewModelCastImpl::operator TWeakViewModelPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 563 · function

```
UE::Sequencer::TImplicitViewModelCastImpl::operator TWeakViewModelPtr<ExtensionType>() const
```

Границы Ctags · строки 563–566

```
565 Возвращает TViewModelPtr<ExtensionType>(*this)
```

<a id="sym-1099750"></a>

## UE::Sequencer::TImplicitWeakViewModelPin::TImplicitWeakViewModelPin

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 582 · function

```
UE::Sequencer::TImplicitWeakViewModelPin::TImplicitWeakViewModelPin(const TWeakPtr<ViewModelType> & In)
```

AST · строки 582–584

```
583 Инициализирует — : WeakModel(In)
584 Пустое тело функции.
```

<a id="sym-1099751"></a>

## UE::Sequencer::TImplicitWeakViewModelPin::operator TSharedPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 591 · function

```
UE::Sequencer::TImplicitWeakViewModelPin::operator TSharedPtr<ExtensionType>() const
```

Границы Ctags · строки 591–600

```
593 Операция — using FinalExtensionType = std::conditional_t<std::is_const_v<ViewModelType>, const ExtensionType, ExtensionType>;
594 Объявляет — TSharedPtr<ViewModelType> Pinned = WeakModel.Pin();
595 Если (Pinned)
597   Возвращает TSharedPtr<ExtensionType>(Pinned, Pinned->template CastThis<ExtensionType>())
599 Возвращает nullptr
```

<a id="sym-1099752"></a>

## UE::Sequencer::TImplicitWeakViewModelPin::operator TViewModelPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 607 · function

```
UE::Sequencer::TImplicitWeakViewModelPin::operator TViewModelPtr<ExtensionType>() const
```

Границы Ctags · строки 607–617

```
609 Операция — using FinalExtensionType = std::conditional_t<std::is_const_v<ViewModelType>, const ExtensionType, ExtensionType>;
611 Объявляет — TSharedPtr<ViewModelType> Pinned = WeakModel.Pin();
612 Если (Pinned)
614   Возвращает TViewModelPtr<FinalExtensionType>(Pinned, Pinned->template CastThis<FinalExtensionType>())
616 Возвращает nullptr
```

<a id="sym-1099753"></a>

## UE::Sequencer::TImplicitWeakViewModelPin::operator TWeakViewModelPtr<ExtensionType>

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 620 · function

```
UE::Sequencer::TImplicitWeakViewModelPin::operator TWeakViewModelPtr<ExtensionType>() const
```

Границы Ctags · строки 620–624

```
622 Объявляет — TViewModelPtr<ExtensionType> Pinned = *this;
623 Возвращает Pinned
```

<a id="sym-1099754"></a>

## UE::Sequencer::TViewModelPtr::ImplicitCast

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 632 · function

```
TImplicitViewModelCast<typename TViewModelPtr<T>::ViewModelType> UE::Sequencer::TViewModelPtr::ImplicitCast() const
```

AST · строки 632–635

```
634 Возвращает TImplicitViewModelCast<ViewModelType>{Storage.SharedModel}
```

<a id="sym-1099755"></a>

## UE::Sequencer::TViewModelPtr::ImplicitCastChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 637 · function

```
TImplicitViewModelCastChecked<typename TViewModelPtr<T>::ViewModelType> UE::Sequencer::TViewModelPtr::ImplicitCastChecked() const
```

AST · строки 637–640

```
639 Возвращает TImplicitViewModelCastChecked<ViewModelType>{Storage.SharedModel}
```

<a id="sym-1099756"></a>

## UE::Sequencer::TWeakViewModelPtr::ImplicitPin

Source/Editor/SequencerCore/Public/MVVM/ViewModelPtr.h, строка 643 · function

```
TImplicitWeakViewModelPin<typename TWeakViewModelPtr<T>::ViewModelType> UE::Sequencer::TWeakViewModelPtr::ImplicitPin() const
```

AST · строки 643–646

```
645 Возвращает TImplicitWeakViewModelPin<ViewModelType>{WeakModel}
```

<a id="sym-1099757"></a>

## UE::Sequencer::GetTypeHash

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 33 · function

```
uint32 UE::Sequencer::GetTypeHash(FViewModelTypeID In)
```

AST · строки 33–36

```
35 Возвращает In.ID
```

<a id="sym-1099758"></a>

## UE::Sequencer::operator <

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 38 · function

```
bool UE::Sequencer::operator <(FViewModelTypeID A,FViewModelTypeID B)
```

Результат определяет оператор < для левого операнда A.ID и правого операнда B.ID.

AST · строки 38–41

```
40 Возвращает A.ID < B.ID
```

<a id="sym-1099759"></a>

## UE::Sequencer::operator ==

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 43 · function

```
bool UE::Sequencer::operator ==(FViewModelTypeID A,FViewModelTypeID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 43–46

```
45 Возвращает A.ID == B.ID
```

<a id="sym-1099760"></a>

## UE::Sequencer::FViewModelTypeID::GetTypeID

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 48 · function

```
uint32 UE::Sequencer::FViewModelTypeID::GetTypeID() const
```

AST · строки 48–51

```
50 Возвращает ID
```

<a id="sym-1099761"></a>

## UE::Sequencer::FViewModelTypeID::RegisterNewID

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 53 · prototype

```
uint32 UE::Sequencer::FViewModelTypeID::RegisterNewID()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098633)

<a id="sym-1099762"></a>

## UE::Sequencer::FViewModelTypeID::FViewModelTypeID

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 55 · function

```
UE::Sequencer::FViewModelTypeID::FViewModelTypeID(FCastableTypeTable * InTypeTable,uint32 InID)
```

AST · строки 55–58

```
56 Инициализирует — : TypeTable(InTypeTable) , ID(InID)
58 Пустое тело функции.
```

<a id="sym-1099763"></a>

## UE::Sequencer::TViewModelTypeID::operator FViewModelTypeID

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 69 · function

```
UE::Sequencer::TViewModelTypeID::operator FViewModelTypeID() const
```

Границы Ctags · строки 69–73

```
71 Вызывает Register()
72 Возвращает FViewModelTypeID{ TypeTable, ID }
```

<a id="sym-1099764"></a>

## UE::Sequencer::TViewModelTypeID::GetTypeID

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 75 · function

```
uint32 UE::Sequencer::TViewModelTypeID::GetTypeID() const
```

AST · строки 75–79

```
77 Вызывает Register()
78 Возвращает ID
```

<a id="sym-1099765"></a>

## UE::Sequencer::TViewModelTypeID::GetTypeTable

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 81 · function

```
FCastableTypeTable * UE::Sequencer::TViewModelTypeID::GetTypeTable() const
```

AST · строки 81–85

```
83 Вызывает Register()
84 Возвращает TypeTable
```

<a id="sym-1099766"></a>

## UE::Sequencer::TViewModelTypeID::Register

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 87 · function

```
void UE::Sequencer::TViewModelTypeID::Register() const
```

AST · строки 87–93

```
89 Если (!IsRegistered())
91   Вызывает T::RegisterTypeID()
```

<a id="sym-1099767"></a>

## UE::Sequencer::TViewModelTypeID::IsRegistered

Source/Editor/SequencerCore/Public/MVVM/ViewModelTypeID.h, строка 98 · function

```
bool UE::Sequencer::TViewModelTypeID::IsRegistered() const
```

AST · строки 98–101

```
100 Возвращает ID != ~0u
```

<a id="sym-1099768"></a>

## UE::Sequencer::FEditorSharedViewModelData::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorSharedViewModelData.h, строка 19 · prototype

```
UE::Sequencer::FEditorSharedViewModelData::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FEditorSharedViewModelData,FSharedViewModelData)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099769"></a>

## UE::Sequencer::FEditorSharedViewModelData::FEditorSharedViewModelData

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorSharedViewModelData.h, строка 21 · function

```
UE::Sequencer::FEditorSharedViewModelData::FEditorSharedViewModelData(TSharedRef<FEditorViewModel> InEditor)
```

AST · строки 21–24

```
22 Инициализирует — : WeakEditor(InEditor)
23 Пустое тело функции.
```

<a id="sym-1099770"></a>

## UE::Sequencer::FEditorSharedViewModelData::GetEditor

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorSharedViewModelData.h, строка 26 · function

```
TSharedPtr<FEditorViewModel> UE::Sequencer::FEditorSharedViewModelData::GetEditor() const
```

Возвращает результат WeakEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WeakEditor.Pin()
```

<a id="sym-1099771"></a>

## UE::Sequencer::FEditorViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 46 · prototype

```
UE::Sequencer::FEditorViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FEditorViewModel,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099772"></a>

## UE::Sequencer::FEditorViewModel::GetEditorPanelType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 49 · prototype

```
UE_API EViewModelListType UE::Sequencer::FEditorViewModel::GetEditorPanelType()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098684)

Комментарий исходника

```
Children type for editor panels
```

<a id="sym-1099773"></a>

## UE::Sequencer::FEditorViewModel::FEditorViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 52 · prototype

```
UE_API UE::Sequencer::FEditorViewModel::FEditorViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098685)

Комментарий исходника

```
Builds a new editor view model.
```

<a id="sym-1099774"></a>

## UE::Sequencer::FEditorViewModel::~FEditorViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 54 · prototype

```
UE_API UE::Sequencer::FEditorViewModel::~FEditorViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098686)

Комментарий исходника

```
Destroys this editor view model.
```

<a id="sym-1099775"></a>

## UE::Sequencer::FEditorViewModel::InitializeEditor

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 57 · prototype

```
UE_API void UE::Sequencer::FEditorViewModel::InitializeEditor()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098687)

Комментарий исходника

```
Initializes the outliner and track-area for this editor.
```

<a id="sym-1099776"></a>

## UE::Sequencer::FEditorViewModel::GetRootModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 60 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FEditorViewModel::GetRootModel() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098688)

Комментарий исходника

```
Gets the root view-model of the sequence being edited.
```

<a id="sym-1099777"></a>

## UE::Sequencer::FEditorViewModel::GetEditorPanels

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 63 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FEditorViewModel::GetEditorPanels()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098689)

Комментарий исходника

```
Gets the editor panels' view models.
```

<a id="sym-1099778"></a>

## UE::Sequencer::FEditorViewModel::GetOutliner

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 66 · prototype

```
UE_API TSharedPtr<FOutlinerViewModel> UE::Sequencer::FEditorViewModel::GetOutliner() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098690)

Комментарий исходника

```
Gets the outliner view-model.
```

<a id="sym-1099779"></a>

## UE::Sequencer::FEditorViewModel::GetTrackArea

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 69 · prototype

```
UE_API TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FEditorViewModel::GetTrackArea() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098691)

Комментарий исходника

```
Gets the track area view-model.
```

<a id="sym-1099780"></a>

## UE::Sequencer::FEditorViewModel::GetSelection

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 72 · prototype

```
UE_API TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FEditorViewModel::GetSelection() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098692)

Комментарий исходника

```
Gets the selection class
```

<a id="sym-1099781"></a>

## UE::Sequencer::FEditorViewModel::GetScriptingLayer

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 75 · prototype

```
UE_API USequencerScriptingLayer * UE::Sequencer::FEditorViewModel::GetScriptingLayer() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098693)

Комментарий исходника

```
Gets the scripting layer
```

<a id="sym-1099782"></a>

## UE::Sequencer::FEditorViewModel::GetViewDensity

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 78 · prototype

```
UE_API FViewDensityInfo UE::Sequencer::FEditorViewModel::GetViewDensity() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098700)

Комментарий исходника

```
Returns the current view density for this editor
```

<a id="sym-1099783"></a>

## UE::Sequencer::FEditorViewModel::SetViewDensity

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 81 · prototype

```
UE_API void UE::Sequencer::FEditorViewModel::SetViewDensity(const FViewDensityInfo & InViewDensity)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098701)

Комментарий исходника

```
Returns the current view density for this editor
```

<a id="sym-1099784"></a>

## UE::Sequencer::FEditorViewModel::IsReadOnly

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 84 · prototype

```
UE_API bool UE::Sequencer::FEditorViewModel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098699)

Комментарий исходника

```
Returns whether this editor is currently read-only
```

<a id="sym-1099785"></a>

## UE::Sequencer::FEditorViewModel::IsEditable

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 87 · function

```
bool UE::Sequencer::FEditorViewModel::IsEditable() const
```

AST · строки 87–90

```
89 Возвращает !IsReadOnly()
```

<a id="sym-1099786"></a>

## UE::Sequencer::FEditorViewModel::PreInitializeEditorImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 95 · function

```
void UE::Sequencer::FEditorViewModel::PreInitializeEditorImpl()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1099787"></a>

## UE::Sequencer::FEditorViewModel::CreateRootModelImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 97 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FEditorViewModel::CreateRootModelImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098694)

Комментарий исходника

```
Creates the root data model for this editor.
```

<a id="sym-1099788"></a>

## UE::Sequencer::FEditorViewModel::CreateOutlinerImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 99 · prototype

```
UE_API TSharedPtr<FOutlinerViewModel> UE::Sequencer::FEditorViewModel::CreateOutlinerImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098695)

Комментарий исходника

```
Creates the outliner for this editor.
```

<a id="sym-1099789"></a>

## UE::Sequencer::FEditorViewModel::CreateTrackAreaImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 101 · prototype

```
UE_API TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FEditorViewModel::CreateTrackAreaImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098696)

Комментарий исходника

```
Creates the track-area for this editor.
```

<a id="sym-1099790"></a>

## UE::Sequencer::FEditorViewModel::CreateSelectionImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 103 · prototype

```
UE_API TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FEditorViewModel::CreateSelectionImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098697)

Комментарий исходника

```
Creates the selection class for this editor.
```

<a id="sym-1099791"></a>

## UE::Sequencer::FEditorViewModel::CreateScriptingLayerImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 105 · prototype

```
UE_API USequencerScriptingLayer * UE::Sequencer::FEditorViewModel::CreateScriptingLayerImpl()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098698)

Комментарий исходника

```
Creates the scripting layer class for this editor.
```

<a id="sym-1099792"></a>

## UE::Sequencer::FEditorViewModel::InitializeEditorImpl

Source/Editor/SequencerCore/Public/MVVM/ViewModels/EditorViewModel.h, строка 107 · function

```
void UE::Sequencer::FEditorViewModel::InitializeEditorImpl()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1099793"></a>

## UE::Sequencer::FAddOutlinerColumn::FAddOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/AddOutlinerColumn.h, строка 15 · prototype

```
UE::Sequencer::FAddOutlinerColumn::FAddOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098702)

<a id="sym-1099794"></a>

## UE::Sequencer::FColorPickerOutlinerColumn::FColorPickerOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/ColorPickerOutlinerColumn.h, строка 15 · prototype

```
UE::Sequencer::FColorPickerOutlinerColumn::FColorPickerOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098703)

<a id="sym-1099795"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::FDeactivateOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.h, строка 17 · prototype

```
UE::Sequencer::FDeactivateOutlinerColumn::FDeactivateOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098704)

<a id="sym-1099796"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.h, строка 19 · prototype

```
bool UE::Sequencer::FDeactivateOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098705)

<a id="sym-1099797"></a>

## UE::Sequencer::FDeactivateOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/DeactivateOutlinerColumn.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FDeactivateOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098706)

<a id="sym-1099798"></a>

## UE::Sequencer::FEditOutlinerColumn::FEditOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/EditOutlinerColumn.h, строка 15 · prototype

```
UE::Sequencer::FEditOutlinerColumn::FEditOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098707)

<a id="sym-1099799"></a>

## UE::Sequencer::FCreateOutlinerColumnParams::FCreateOutlinerColumnParams

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 26 · function

```
UE::Sequencer::FCreateOutlinerColumnParams::FCreateOutlinerColumnParams(const TViewModelPtr<IOutlinerExtension> & InOutlinerExtension,const TSharedPtr<FEditorViewModel> InEditor)
```

AST · строки 26–29

```
27 Инициализирует — : OutlinerExtension(InOutlinerExtension) , Editor(InEditor)
29 Пустое тело функции.
```

<a id="sym-1099800"></a>

## UE::Sequencer::IOutlinerColumn::GetColumnName

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 44 · prototype

```
FName UE::Sequencer::IOutlinerColumn::GetColumnName() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099801"></a>

## UE::Sequencer::IOutlinerColumn::GetColumnLabel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 47 · prototype

```
FText UE::Sequencer::IOutlinerColumn::GetColumnLabel() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099802"></a>

## UE::Sequencer::IOutlinerColumn::GetPosition

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 50 · prototype

```
FOutlinerColumnPosition UE::Sequencer::IOutlinerColumn::GetPosition() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099803"></a>

## UE::Sequencer::IOutlinerColumn::GetLayout

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 53 · prototype

```
FOutlinerColumnLayout UE::Sequencer::IOutlinerColumn::GetLayout() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099804"></a>

## UE::Sequencer::IOutlinerColumn::IsColumnVisibleByDefault

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 56 · function

```
bool UE::Sequencer::IOutlinerColumn::IsColumnVisibleByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1099805"></a>

## UE::Sequencer::IOutlinerColumn::SupportsSequence

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 59 · function

```
bool UE::Sequencer::IOutlinerColumn::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1099806"></a>

## UE::Sequencer::IOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 62 · prototype

```
bool UE::Sequencer::IOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099807"></a>

## UE::Sequencer::IOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 65 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::IOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099808"></a>

## UE::Sequencer::IOutlinerColumn::~IOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/IOutlinerColumn.h, строка 70 · prototype

```
UE::Sequencer::IOutlinerColumn::~IOutlinerColumn()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099809"></a>

## UE::Sequencer::FKeyFrameOutlinerColumn::FKeyFrameOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/KeyFrameOutlinerColumn.h, строка 15 · prototype

```
UE::Sequencer::FKeyFrameOutlinerColumn::FKeyFrameOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098708)

<a id="sym-1099810"></a>

## UE::Sequencer::FKeyFrameOutlinerColumn::IsColumnVisibleByDefault

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/KeyFrameOutlinerColumn.h, строка 17 · prototype

```
bool UE::Sequencer::FKeyFrameOutlinerColumn::IsColumnVisibleByDefault() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098709)

<a id="sym-1099811"></a>

## UE::Sequencer::FLabelOutlinerColumn::FLabelOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/LabelOutlinerColumn.h, строка 18 · prototype

```
UE::Sequencer::FLabelOutlinerColumn::FLabelOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098710)

<a id="sym-1099812"></a>

## UE::Sequencer::FLabelOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/LabelOutlinerColumn.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FLabelOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098711)

<a id="sym-1099813"></a>

## UE::Sequencer::FLockOutlinerColumn::FLockOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.h, строка 18 · prototype

```
UE::Sequencer::FLockOutlinerColumn::FLockOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098712)

<a id="sym-1099814"></a>

## UE::Sequencer::FLockOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.h, строка 20 · prototype

```
bool UE::Sequencer::FLockOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098713)

<a id="sym-1099815"></a>

## UE::Sequencer::FLockOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/LockOutlinerColumn.h, строка 21 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FLockOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098714)

<a id="sym-1099816"></a>

## UE::Sequencer::FMuteOutlinerColumn::FMuteOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.h, строка 18 · prototype

```
UE::Sequencer::FMuteOutlinerColumn::FMuteOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098715)

<a id="sym-1099817"></a>

## UE::Sequencer::FMuteOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.h, строка 20 · prototype

```
bool UE::Sequencer::FMuteOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098716)

<a id="sym-1099818"></a>

## UE::Sequencer::FMuteOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/MuteOutlinerColumn.h, строка 21 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FMuteOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098717)

<a id="sym-1099819"></a>

## UE::Sequencer::FNavOutlinerColumn::FNavOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/NavOutlinerColumn.h, строка 15 · prototype

```
UE::Sequencer::FNavOutlinerColumn::FNavOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098718)

<a id="sym-1099820"></a>

## UE::Sequencer::FOutlinerColumnBase::FOutlinerColumnBase

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 16 · function

```
UE::Sequencer::FOutlinerColumnBase::FOutlinerColumnBase()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1099821"></a>

## UE::Sequencer::FOutlinerColumnBase::FOutlinerColumnBase

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 20 · function

```
UE::Sequencer::FOutlinerColumnBase::FOutlinerColumnBase(FName InName,FText InLabel,FOutlinerColumnPosition InPosition,FOutlinerColumnLayout InLayout)
```

AST · строки 20–23

```
21 Инициализирует — : Name(InName), Label(InLabel), Position(InPosition), Layout(InLayout)
22 Пустое тело функции.
```

<a id="sym-1099822"></a>

## UE::Sequencer::FOutlinerColumnBase::GetColumnName

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 25 · function

```
FName UE::Sequencer::FOutlinerColumnBase::GetColumnName() const
```

AST · строки 25–28

```
27 Возвращает Name
```

<a id="sym-1099823"></a>

## UE::Sequencer::FOutlinerColumnBase::GetColumnLabel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 30 · function

```
FText UE::Sequencer::FOutlinerColumnBase::GetColumnLabel() const
```

AST · строки 30–33

```
32 Возвращает Label
```

<a id="sym-1099824"></a>

## UE::Sequencer::FOutlinerColumnBase::GetPosition

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 35 · function

```
FOutlinerColumnPosition UE::Sequencer::FOutlinerColumnBase::GetPosition() const
```

AST · строки 35–38

```
37 Возвращает Position
```

<a id="sym-1099825"></a>

## UE::Sequencer::FOutlinerColumnBase::GetLayout

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 40 · function

```
FOutlinerColumnLayout UE::Sequencer::FOutlinerColumnBase::GetLayout() const
```

AST · строки 40–43

```
42 Возвращает Layout
```

<a id="sym-1099826"></a>

## UE::Sequencer::FOutlinerColumnBase::IsColumnVisibleByDefault

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 45 · function

```
bool UE::Sequencer::FOutlinerColumnBase::IsColumnVisibleByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1099827"></a>

## UE::Sequencer::FOutlinerColumnBase::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 50 · function

```
bool UE::Sequencer::FOutlinerColumnBase::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-1099828"></a>

## UE::Sequencer::FOutlinerColumnBase::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnBase.h, строка 55 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerColumnBase::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–58

```
57 Возвращает nullptr
```

<a id="sym-1099829"></a>

## UE::Sequencer::operator <

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/OutlinerColumnTypes.h, строка 53 · function

```
bool UE::Sequencer::operator <(FOutlinerColumnPosition A,FOutlinerColumnPosition B)
```

AST · строки 53–60

```
55 Если (A.Group == B.Group)
57   Возвращает A.SortOrder < B.SortOrder
59 Возвращает A.Group < B.Group
```

<a id="sym-1099830"></a>

## UE::Sequencer::FSoloOutlinerColumn::FSoloOutlinerColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.h, строка 18 · prototype

```
UE::Sequencer::FSoloOutlinerColumn::FSoloOutlinerColumn()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098720)

<a id="sym-1099831"></a>

## UE::Sequencer::FSoloOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.h, строка 20 · prototype

```
bool UE::Sequencer::FSoloOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098721)

<a id="sym-1099832"></a>

## UE::Sequencer::FSoloOutlinerColumn::CreateColumnWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerColumns/SoloOutlinerColumn.h, строка 21 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FSoloOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098722)

<a id="sym-1099833"></a>

## UE::Sequencer::IOutlinerIndicatorBuilder::GetIndicatorName

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/IOutlinerIndicatorBuilder.h, строка 26 · prototype

```
FName UE::Sequencer::IOutlinerIndicatorBuilder::GetIndicatorName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099834"></a>

## UE::Sequencer::IOutlinerIndicatorBuilder::SupportsSequence

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/IOutlinerIndicatorBuilder.h, строка 29 · function

```
bool UE::Sequencer::IOutlinerIndicatorBuilder::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1099835"></a>

## UE::Sequencer::IOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/IOutlinerIndicatorBuilder.h, строка 31 · prototype

```
bool UE::Sequencer::IOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099836"></a>

## UE::Sequencer::IOutlinerIndicatorBuilder::CreateIndicatorWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/IOutlinerIndicatorBuilder.h, строка 32 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::IOutlinerIndicatorBuilder::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1099837"></a>

## UE::Sequencer::IOutlinerIndicatorBuilder::~IOutlinerIndicatorBuilder

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/IOutlinerIndicatorBuilder.h, строка 37 · prototype

```
UE::Sequencer::IOutlinerIndicatorBuilder::~IOutlinerIndicatorBuilder()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099838"></a>

## UE::Sequencer::FOutlinerIndicatorBuilderBase::FOutlinerIndicatorBuilderBase

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/OutlinerIndicatorBuilderBase.h, строка 15 · function

```
UE::Sequencer::FOutlinerIndicatorBuilderBase::FOutlinerIndicatorBuilderBase()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1099839"></a>

## UE::Sequencer::FOutlinerIndicatorBuilderBase::IsItemCompatibleWithIndicator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/OutlinerIndicatorBuilderBase.h, строка 21 · function

```
bool UE::Sequencer::FOutlinerIndicatorBuilderBase::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1099840"></a>

## UE::Sequencer::FOutlinerIndicatorBuilderBase::CreateIndicatorWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerIndicators/OutlinerIndicatorBuilderBase.h, строка 22 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerIndicatorBuilderBase::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-1099841"></a>

## UE::Sequencer::FOutlinerSpacer::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 37 · prototype

```
UE::Sequencer::FOutlinerSpacer::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FOutlinerSpacer,FViewModel,IGeometryExtension,IOutlinerExtension,ISortableExtension,IOutlinerDropTargetOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099842"></a>

## UE::Sequencer::FOutlinerSpacer::FOutlinerSpacer

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 39 · prototype

```
UE_API UE::Sequencer::FOutlinerSpacer::FOutlinerSpacer(float InDesiredSpacerHeight)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098723)

<a id="sym-1099843"></a>

## UE::Sequencer::FOutlinerSpacer::~FOutlinerSpacer

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 40 · prototype

```
UE_API UE::Sequencer::FOutlinerSpacer::~FOutlinerSpacer()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098724)

<a id="sym-1099844"></a>

## UE::Sequencer::FOutlinerSpacer::SetDesiredHeight

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 42 · function

```
void UE::Sequencer::FOutlinerSpacer::SetDesiredHeight(float InDesiredSpacerHeight)
```

Выполняет присваивание DesiredSpacerHeight из InDesiredSpacerHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в DesiredSpacerHeight значение InDesiredSpacerHeight
```

<a id="sym-1099845"></a>

## UE::Sequencer::FOutlinerSpacer::HasBackground

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 50 · prototype

```
UE_API bool UE::Sequencer::FOutlinerSpacer::HasBackground() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098725)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1099846"></a>

## UE::Sequencer::FOutlinerSpacer::GetIdentifier

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 51 · prototype

```
UE_API FName UE::Sequencer::FOutlinerSpacer::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098726)

<a id="sym-1099847"></a>

## UE::Sequencer::FOutlinerSpacer::GetOutlinerSizing

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 52 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FOutlinerSpacer::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098727)

<a id="sym-1099848"></a>

## UE::Sequencer::FOutlinerSpacer::CreateContextMenuWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 53 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FOutlinerSpacer::CreateContextMenuWidget(const FCreateOutlinerContextMenuWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098728)

<a id="sym-1099849"></a>

## UE::Sequencer::FOutlinerSpacer::SortChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FOutlinerSpacer::SortChildren()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098729)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-1099850"></a>

## UE::Sequencer::FOutlinerSpacer::GetSortingKey

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 57 · prototype

```
UE_API FSortingKey UE::Sequencer::FOutlinerSpacer::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098730)

<a id="sym-1099851"></a>

## UE::Sequencer::FOutlinerSpacer::SetCustomOrder

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 58 · prototype

```
UE_API void UE::Sequencer::FOutlinerSpacer::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098731)

<a id="sym-1099852"></a>

## UE::Sequencer::FOutlinerSpacer::CanAcceptDrop

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 61 · prototype

```
UE_API TOptional<EItemDropZone> UE::Sequencer::FOutlinerSpacer::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098732)

Комментарий исходника

```
~ IOutlinerDropTargetOutlinerExtension
```

<a id="sym-1099853"></a>

## UE::Sequencer::FOutlinerSpacer::PerformDrop

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerSpacer.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FOutlinerSpacer::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098733)

<a id="sym-1099854"></a>

## UE::Sequencer::FOutlinerViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 33 · prototype

```
UE::Sequencer::FOutlinerViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FOutlinerViewModel,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099855"></a>

## UE::Sequencer::FOutlinerViewModel::FOutlinerViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 40 · prototype

```
UE_API UE::Sequencer::FOutlinerViewModel::FOutlinerViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098734)

Комментарий исходника

```
Constructor
```

<a id="sym-1099856"></a>

## UE::Sequencer::FOutlinerViewModel::~FOutlinerViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 45 · prototype

```
UE::Sequencer::FOutlinerViewModel::~FOutlinerViewModel()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099857"></a>

## UE::Sequencer::FOutlinerViewModel::Initialize

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 50 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModel::Initialize(const FWeakViewModelPtr & InWeakRootDataModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098735)

Комментарий исходника

```
Initialize the view model with a given root model
```

<a id="sym-1099858"></a>

## UE::Sequencer::FOutlinerViewModel::GetEditor

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 55 · prototype

```
UE_API TSharedPtr<FEditorViewModel> UE::Sequencer::FOutlinerViewModel::GetEditor() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098737)

Комментарий исходника

```
Get the editor view-model provided by the creation context
```

<a id="sym-1099859"></a>

## UE::Sequencer::FOutlinerViewModel::GetRootItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 60 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FOutlinerViewModel::GetRootItem() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098742)

Комментарий исходника

```
Get the logical root item of the outliner hierarchy
```

<a id="sym-1099860"></a>

## UE::Sequencer::FOutlinerViewModel::GetTopLevelItems

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 65 · prototype

```
UE_API TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FOutlinerViewModel::GetTopLevelItems() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098743)

Комментарий исходника

```
Retrieve a flat list of the root items in this outliner model
```

<a id="sym-1099861"></a>

## UE::Sequencer::FOutlinerViewModel::SetHoveredItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 70 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModel::SetHoveredItem(TViewModelPtr<IOutlinerExtension> InHoveredModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098738)

Комментарий исходника

```
Set the single hovered model in the tree
```

<a id="sym-1099862"></a>

## UE::Sequencer::FOutlinerViewModel::GetHoveredItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 75 · prototype

```
UE_API TViewModelPtr<IOutlinerExtension> UE::Sequencer::FOutlinerViewModel::GetHoveredItem() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098739)

Комментарий исходника

```
Get the single hovered model in the tree, possibly nullptr
```

<a id="sym-1099863"></a>

## UE::Sequencer::FOutlinerViewModel::UnpinAllNodes

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 80 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModel::UnpinAllNodes()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098744)

Комментарий исходника

```
Unpins any pinned nodes in this tree
```

<a id="sym-1099864"></a>

## UE::Sequencer::FOutlinerViewModel::CreateContextMenuWidget

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 85 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FOutlinerViewModel::CreateContextMenuWidget()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098740)

Комментарий исходника

```
Called when the default context menu is opened
```

<a id="sym-1099865"></a>

## UE::Sequencer::FOutlinerViewModel::InitiateDrag

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 90 · prototype

```
UE_API TSharedRef<FDragDropOperation> UE::Sequencer::FOutlinerViewModel::InitiateDrag(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedModels)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098745)

Комментарий исходника

```
Initate a new drag operation from the specified dragged models.
```

<a id="sym-1099866"></a>

## UE::Sequencer::FOutlinerViewModel::RequestUpdate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 95 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModel::RequestUpdate()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098741)

Комментарий исходника

```
Request that this tree be updated
```

<a id="sym-1099867"></a>

## UE::Sequencer::FOutlinerViewModel::IsHierarchyInvalidated

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 102 · function

```
bool UE::Sequencer::FOutlinerViewModel::IsHierarchyInvalidated() const
```

AST · строки 102–102

```
102 Возвращает bRootItemsInvalidated
```

<a id="sym-1099868"></a>

## UE::Sequencer::FOutlinerViewModel::HandleDataHierarchyChanged

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModel.h, строка 106 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModel::HandleDataHierarchyChanged()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098736)

<a id="sym-1099869"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 37 · prototype

```
UE::Sequencer::FOutlinerViewModelDragDropOp::DRAG_DROP_OPERATOR_TYPE(FOutlinerViewModelDragDropOp,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1099870"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::FOutlinerViewModelDragDropOp

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 47 · function

```
UE::Sequencer::FOutlinerViewModelDragDropOp::FOutlinerViewModelDragDropOp()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1099871"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::Construct

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 53 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModelDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098748)

Комментарий исходника

```
~ FDragDropOperation interface
```

<a id="sym-1099872"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::ResetToDefaultToolTip

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 60 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModelDragDropOp::ResetToDefaultToolTip()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098747)

Комментарий исходника

```
Reset the tooltip decorator back to its original state
```

<a id="sym-1099873"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetDraggedViewModels

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 65 · prototype

```
UE_API TArrayView<const TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FOutlinerViewModelDragDropOp::GetDraggedViewModels() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098749)

Комментарий исходника

```
Gets the nodes which are currently being dragged.
```

<a id="sym-1099874"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::ValidateParentChildDrop

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 71 · prototype

```
UE_API bool UE::Sequencer::FOutlinerViewModelDragDropOp::ValidateParentChildDrop(const FViewModel & ProspectiveItem)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098750)

Комментарий исходника

```
Check whether dropping onto the specified outliner item would result in a parent being dropped onto its child
@note: Sets this operation's CurrentHoverText to an error string on failure
```

<a id="sym-1099875"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetTargetAndDropModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 80 · prototype

```
UE_API void UE::Sequencer::FOutlinerViewModelDragDropOp::GetTargetAndDropModel(const FViewModelPtr & CurrentViewModel,EItemDropZone InItemDropZone,FViewModelPtr & DropModel,FViewModelPtr & TargetModel) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098751)

Комментарий исходника

```
Based on the current view model being hovered, return the 'target' model and the 'drop model'. 
DropModel is the model we will call to execute the drop. 
TargetModel is only set if we're inserting before or after a child model of DropModel. 
We default to using the CurrentViewModel for the DropModel unless we've dragged above or below the CurrentViewModel,
in which we default to the CurrentViewModel's parent for the DropModel and the TargetModel as the CurrentViewModel.
```

<a id="sym-1099876"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::AddSnapTime

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 84 · function

```
void UE::Sequencer::FOutlinerViewModelDragDropOp::AddSnapTime(FFrameNumber SnapTime)
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-1099877"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::AddModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 87 · function

```
void UE::Sequencer::FOutlinerViewModelDragDropOp::AddModel(TSharedPtr<FViewModel> Model)
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-1099878"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetDecoratorText

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 93 · function

```
FText UE::Sequencer::FOutlinerViewModelDragDropOp::GetDecoratorText() const
```

AST · строки 93–96

```
95 Возвращает CurrentHoverText
```

<a id="sym-1099879"></a>

## UE::Sequencer::FOutlinerViewModelDragDropOp::GetDecoratorIcon

Source/Editor/SequencerCore/Public/MVVM/ViewModels/OutlinerViewModelDragDropOp.h, строка 101 · function

```
const FSlateBrush * UE::Sequencer::FOutlinerViewModelDragDropOp::GetDecoratorIcon() const
```

AST · строки 101–104

```
103 Возвращает CurrentIconBrush
```

<a id="sym-1099880"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 31 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTrackAreaHotspotChanged,TSharedPtr<ITrackAreaHotspot>)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTrackAreaHotspotChanged,TSharedPtr<ITrackAreaHotspot>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1099881"></a>

## UE::Sequencer::FTrackAreaViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 38 · prototype

```
UE::Sequencer::FTrackAreaViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FTrackAreaViewModel,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099882"></a>

## UE::Sequencer::FTrackAreaViewModel::FTrackAreaViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 40 · prototype

```
UE_API UE::Sequencer::FTrackAreaViewModel::FTrackAreaViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098752)

<a id="sym-1099883"></a>

## UE::Sequencer::FTrackAreaViewModel::~FTrackAreaViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 41 · prototype

```
UE_API UE::Sequencer::FTrackAreaViewModel::~FTrackAreaViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098753)

<a id="sym-1099884"></a>

## UE::Sequencer::FTrackAreaViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 45 · prototype

```
UE::Sequencer::FTrackAreaViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FViewSpaceEvent,const FGuid &,TSharedPtr<FTrackAreaViewSpace>)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FViewSpaceEvent,const FGuid &,TSharedPtr<FTrackAreaViewSpace>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1099885"></a>

## UE::Sequencer::FTrackAreaViewModel::GetEditor

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 51 · prototype

```
UE_API TSharedPtr<FEditorViewModel> UE::Sequencer::FTrackAreaViewModel::GetEditor() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098755)

Комментарий исходника

```
Get the editor view-model provided by the creation context
```

<a id="sym-1099886"></a>

## UE::Sequencer::FTrackAreaViewModel::GetTimeToPixel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 54 · prototype

```
UE_API FTimeToPixel UE::Sequencer::FTrackAreaViewModel::GetTimeToPixel(float TrackAreaWidth) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098758)

Комментарий исходника

```
Create a time/pixel converter for the given geometry
```

<a id="sym-1099887"></a>

## UE::Sequencer::FTrackAreaViewModel::GetTickResolution

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 57 · prototype

```
UE_API FFrameRate UE::Sequencer::FTrackAreaViewModel::GetTickResolution() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098759)

Комментарий исходника

```
Gets the current tick resolution of the editor
```

<a id="sym-1099888"></a>

## UE::Sequencer::FTrackAreaViewModel::GetViewRange

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 59 · prototype

```
UE_API TRange<double> UE::Sequencer::FTrackAreaViewModel::GetViewRange() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098760)

Комментарий исходника

```
Gets the current view range of this track area
```

<a id="sym-1099889"></a>

## UE::Sequencer::FTrackAreaViewModel::OnConstruct

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 61 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098754)

<a id="sym-1099890"></a>

## UE::Sequencer::FTrackAreaViewModel::GetHotspot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 64 · prototype

```
UE_API TSharedPtr<ITrackAreaHotspot> UE::Sequencer::FTrackAreaViewModel::GetHotspot() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098761)

Комментарий исходника

```
Get the current active hotspot
```

<a id="sym-1099891"></a>

## UE::Sequencer::FTrackAreaViewModel::SetHotspot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 67 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::SetHotspot(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098762)

Комментарий исходника

```
Set the hotspot to something else
```

<a id="sym-1099892"></a>

## UE::Sequencer::FTrackAreaViewModel::AddHotspot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 68 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::AddHotspot(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098763)

<a id="sym-1099893"></a>

## UE::Sequencer::FTrackAreaViewModel::RemoveHotspot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 69 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::RemoveHotspot(FViewModelTypeID Type)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098765)

<a id="sym-1099894"></a>

## UE::Sequencer::FTrackAreaViewModel::ClearHotspots

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 70 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::ClearHotspots()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098767)

<a id="sym-1099895"></a>

## UE::Sequencer::FTrackAreaViewModel::LockHotspot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::LockHotspot(bool bIsLocked)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098768)

Комментарий исходника

```
Set whether the hotspot is locked and cannot be changed (ie when a menu is open)
```

<a id="sym-1099896"></a>

## UE::Sequencer::FTrackAreaViewModel::GetOnHotspotChangedDelegate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 76 · prototype

```
UE_API FOnTrackAreaHotspotChanged & UE::Sequencer::FTrackAreaViewModel::GetOnHotspotChangedDelegate()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098769)

Комментарий исходника

```
Get the callback that is fired when the current hotspot changes
```

<a id="sym-1099897"></a>

## UE::Sequencer::FTrackAreaViewModel::AddEditTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 78 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::AddEditTool(TSharedPtr<ISequencerEditTool> InNewTool)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098757)

<a id="sym-1099898"></a>

## UE::Sequencer::FTrackAreaViewModel::GetEditTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 81 · function

```
ISequencerEditTool * UE::Sequencer::FTrackAreaViewModel::GetEditTool() const
```

AST · строки 81–81

```
81 Возвращает EditTool.IsValid() ? EditTool.Get() : nullptr
```

<a id="sym-1099899"></a>

## UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 84 · prototype

```
UE_API bool UE::Sequencer::FTrackAreaViewModel::CanActivateEditTool(FName Identifier) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098770)

Комментарий исходника

```
Check whether it's possible to activate the specified tool
```

<a id="sym-1099900"></a>

## UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 86 · prototype

```
UE_API bool UE::Sequencer::FTrackAreaViewModel::AttemptToActivateTool(FName Identifier)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098772)

<a id="sym-1099901"></a>

## UE::Sequencer::FTrackAreaViewModel::LockEditTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 88 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::LockEditTool()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098774)

<a id="sym-1099902"></a>

## UE::Sequencer::FTrackAreaViewModel::UnlockEditTool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 89 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::UnlockEditTool()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098775)

<a id="sym-1099903"></a>

## UE::Sequencer::FTrackAreaViewModel::AddViewSpace

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 91 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::AddViewSpace(const FGuid & ID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098776)

<a id="sym-1099904"></a>

## UE::Sequencer::FTrackAreaViewModel::RemoveViewSpace

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 92 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::RemoveViewSpace(const FGuid & ID)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098777)

<a id="sym-1099905"></a>

## UE::Sequencer::FTrackAreaViewModel::FindViewSpace

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 94 · prototype

```
UE_API TSharedPtr<FTrackAreaViewSpace> UE::Sequencer::FTrackAreaViewModel::FindViewSpace(const FGuid & InID) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098778)

<a id="sym-1099906"></a>

## UE::Sequencer::FTrackAreaViewModel::UpdateViewSpaces

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewModel.h, строка 98 · prototype

```
UE_API void UE::Sequencer::FTrackAreaViewModel::UpdateViewSpaces()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098756)

<a id="sym-1099907"></a>

## UE::Sequencer::FTrackAreaViewSpace::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewSpace.h, строка 20 · prototype

```
UE::Sequencer::FTrackAreaViewSpace::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FTrackAreaViewSpace,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099908"></a>

## UE::Sequencer::FTrackAreaViewSpace::FTrackAreaViewSpace

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewSpace.h, строка 22 · prototype

```
UE_API UE::Sequencer::FTrackAreaViewSpace::FTrackAreaViewSpace()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098779)

<a id="sym-1099909"></a>

## UE::Sequencer::FTrackAreaViewSpace::~FTrackAreaViewSpace

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewSpace.h, строка 23 · prototype

```
UE_API UE::Sequencer::FTrackAreaViewSpace::~FTrackAreaViewSpace()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098780)

<a id="sym-1099910"></a>

## UE::Sequencer::FTrackAreaViewSpace::SourceToView

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewSpace.h, строка 25 · prototype

```
UE_API double UE::Sequencer::FTrackAreaViewSpace::SourceToView(double Seconds) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098781)

<a id="sym-1099911"></a>

## UE::Sequencer::FTrackAreaViewSpace::ViewToSource

Source/Editor/SequencerCore/Public/MVVM/ViewModels/TrackAreaViewSpace.h, строка 26 · prototype

```
UE_API double UE::Sequencer::FTrackAreaViewSpace::ViewToSource(double Source) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098782)

<a id="sym-1099912"></a>

## UE::Sequencer::FViewDensityInfo::FViewDensityInfo

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewDensity.h, строка 26 · prototype

```
UE::Sequencer::FViewDensityInfo::FViewDensityInfo()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098783)

<a id="sym-1099913"></a>

## UE::Sequencer::FViewDensityInfo::FViewDensityInfo

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewDensity.h, строка 27 · prototype

```
UE::Sequencer::FViewDensityInfo::FViewDensityInfo(EViewDensity InViewDensity)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098784)

<a id="sym-1099914"></a>

## UE::Sequencer::FViewDensityInfo::GetUniformHeight

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewDensity.h, строка 29 · prototype

```
TOptional<float> UE::Sequencer::FViewDensityInfo::GetUniformHeight(EViewDensity Density)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098785)

<a id="sym-1099915"></a>

## UE::Sequencer::FViewModel::FViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 45 · prototype

```
UE_API UE::Sequencer::FViewModel::FViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098786)

Комментарий исходника

```
Builds a new data model
```

<a id="sym-1099916"></a>

## UE::Sequencer::FViewModel::FViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 47 · prototype

```
UE::Sequencer::FViewModel::FViewModel(const FViewModel &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099917"></a>

## UE::Sequencer::FViewModel::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 48 · prototype

```
FViewModel & UE::Sequencer::FViewModel::operator =(const FViewModel &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099918"></a>

## UE::Sequencer::FViewModel::~FViewModel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 50 · prototype

```
UE_API UE::Sequencer::FViewModel::~FViewModel()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098787)

<a id="sym-1099919"></a>

## UE::Sequencer::FViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 54 · prototype

```
UE::Sequencer::FViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FViewModel,FDynamicExtensionContainer)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1099920"></a>

## UE::Sequencer::FViewModel::AddDynamicExtension

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 58 · function

```
T & UE::Sequencer::FViewModel::AddDynamicExtension(InArgTypes &&...Args)
```

Границы Ctags · строки 58–69

```
60 Объявляет — T* StaticImpl = this->CastThis<T>();
61 Если (StaticImpl)
63   Возвращает *StaticImpl
67 Записывает в this->DynamicTypes значение this
68 Возвращает FDynamicExtensionContainer::AddDynamicExtension<T>(AsShared(), Forward<InArgTypes>(Args)...)
68 Операция — ;
```

<a id="sym-1099921"></a>

## UE::Sequencer::FViewModel::AddDynamicExtension

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 73 · function

```
T & UE::Sequencer::FViewModel::AddDynamicExtension(const TViewModelTypeID<T> & TypeID,InArgTypes &&...Args)
```

Границы Ctags · строки 73–76

```
75 Возвращает AddDynamicExtension<T>(Forward<InArgTypes>(Args)...)
```

<a id="sym-1099922"></a>

## UE::Sequencer::FViewModel::CastThisShared

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 80 · function

```
TViewModelPtr<T> UE::Sequencer::FViewModel::CastThisShared()
```

AST · строки 80–84

```
82 Объявляет — T* Casted = CastThis<T>();
83 Возвращает TViewModelPtr<T>(AsShared(), Casted ? Casted : CastDynamic<T>())
```

<a id="sym-1099923"></a>

## UE::Sequencer::FViewModel::CastThisShared

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 88 · function

```
TViewModelPtr<const T> UE::Sequencer::FViewModel::CastThisShared() const
```

AST · строки 88–92

```
90 Объявляет — const T* Casted = CastThis<const T>();
91 Возвращает TViewModelPtr<const T>(AsShared(), Casted ? Casted : CastDynamic<const T>())
```

<a id="sym-1099924"></a>

## UE::Sequencer::FViewModel::CastThisSharedChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 96 · function

```
TSharedPtr<T> UE::Sequencer::FViewModel::CastThisSharedChecked()
```

AST · строки 96–100

```
98 Объявляет — T* Casted = CastThisChecked<T>();
99 Возвращает TSharedPtr<T>(AsShared(), Casted ? Casted : CastDynamicChecked<T>())
```

<a id="sym-1099925"></a>

## UE::Sequencer::FViewModel::CastThisSharedChecked

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 104 · function

```
TSharedPtr<const T> UE::Sequencer::FViewModel::CastThisSharedChecked() const
```

AST · строки 104–108

```
106 Объявляет — const T* Casted = CastThisChecked<const T>();
107 Возвращает TSharedPtr<const T>(AsShared(), Casted ? Casted : CastDynamic<const T>())
```

<a id="sym-1099926"></a>

## UE::Sequencer::FViewModel::GetHierarchicalDepth

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 114 · function

```
int32 UE::Sequencer::FViewModel::GetHierarchicalDepth() const
```

AST · строки 114–124

```
116 Объявляет — int32 Depth = 0;
117 Объявляет — TSharedPtr<FViewModel> Parent = WeakParent.Pin();
118 Цикл с условием — while (Parent)
120   Операция — ++Depth
121   Записывает в Parent значение Parent->WeakParent.Pin()
123 Возвращает Depth
```

<a id="sym-1099927"></a>

## UE::Sequencer::FViewModel::GetParent

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 127 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModel::GetParent() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098792)

Комментарий исходника

```
Gets the parent data model
```

<a id="sym-1099928"></a>

## UE::Sequencer::FViewModel::CastParent

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 131 · function

```
TViewModelPtr<T> UE::Sequencer::FViewModel::CastParent() const
```

AST · строки 131–135

```
133 Объявляет — TSharedPtr<FViewModel> Parent = WeakParent.Pin();
134 Возвращает Parent ? TViewModelPtr<T>(Parent, Parent->CastThis<T>()) : TViewModelPtr<T>()
```

<a id="sym-1099929"></a>

## UE::Sequencer::FViewModel::GetRoot

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 138 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModel::GetRoot() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098793)

Комментарий исходника

```
Returns the root model of the hierarchy, i.e. the parent model that has no parent
```

<a id="sym-1099930"></a>

## UE::Sequencer::FViewModel::GetModelID

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 142 · function

```
uint32 UE::Sequencer::FViewModel::GetModelID() const
```

AST · строки 142–145

```
144 Возвращает ModelID
```

<a id="sym-1099931"></a>

## UE::Sequencer::FViewModel::IsConstructed

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 149 · prototype

```
UE_API bool UE::Sequencer::FViewModel::IsConstructed() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098788)

<a id="sym-1099932"></a>

## UE::Sequencer::FViewModel::GetSharedData

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 151 · prototype

```
UE_API TSharedPtr<FSharedViewModelData> UE::Sequencer::FViewModel::GetSharedData() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098798)

<a id="sym-1099933"></a>

## UE::Sequencer::FViewModel::SetSharedData

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 152 · prototype

```
UE_API void UE::Sequencer::FViewModel::SetSharedData(TSharedPtr<FSharedViewModelData> InSharedData)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098800)

<a id="sym-1099934"></a>

## UE::Sequencer::FViewModel::FindChildList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 155 · prototype

```
UE_API TOptional<FViewModelChildren> UE::Sequencer::FViewModel::FindChildList(EViewModelListType InType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098790)

Комментарий исходника

```
Retrieve the first child list that matches the specified type (if any)
```

<a id="sym-1099935"></a>

## UE::Sequencer::FViewModel::GetChildList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 157 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FViewModel::GetChildList(EViewModelListType InType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098791)

Комментарий исходника

```
Retrieve the first child list that matches the specified type. Asserts on failure.
```

<a id="sym-1099936"></a>

## UE::Sequencer::FViewModel::HasChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 160 · prototype

```
UE_API bool UE::Sequencer::FViewModel::HasChildren() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098801)

Комментарий исходника

```
Returns whether this model has any children in any of its child lists
```

<a id="sym-1099937"></a>

## UE::Sequencer::FViewModel::GetPreviousSibling

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 163 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FViewModel::GetPreviousSibling() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098802)

Комментарий исходника

```
Gets the next sibling of this data model in the children list it belongs to
```

<a id="sym-1099938"></a>

## UE::Sequencer::FViewModel::GetNextSibling

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 166 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FViewModel::GetNextSibling() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098803)

Комментарий исходника

```
Gets the next sibling of this data model in the children list it belongs to
```

<a id="sym-1099939"></a>

## UE::Sequencer::FViewModel::RemoveFromParent

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 171 · prototype

```
UE_API void UE::Sequencer::FViewModel::RemoveFromParent()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098796)

Комментарий исходника

```
Remove this model from its parent
```

<a id="sym-1099940"></a>

## UE::Sequencer::FViewModel::DiscardAllChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 174 · prototype

```
UE_API void UE::Sequencer::FViewModel::DiscardAllChildren()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098797)

Комментарий исходника

```
Unlinks the head of the children list
```

<a id="sym-1099941"></a>

## UE::Sequencer::FViewModel::GetChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 179 · prototype

```
UE_API FViewModelListIterator UE::Sequencer::FViewModel::GetChildren(EViewModelListType InFilter=EViewModelListType::Everything) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098804)

Комментарий исходника

```
Gets an iterator for the data model's default children list
```

<a id="sym-1099942"></a>

## UE::Sequencer::FViewModel::GetChildrenOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 183 · function

```
TViewModelListIterator<T> UE::Sequencer::FViewModel::GetChildrenOfType(EViewModelListType InFilter=EViewModelListType::Everything) const
```

AST · строки 183–186

```
185 Возвращает TViewModelListIterator<T>(FirstChildListHead, InFilter)
```

<a id="sym-1099943"></a>

## UE::Sequencer::FViewModel::GetDescendants

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 191 · prototype

```
UE_API FParentFirstChildIterator UE::Sequencer::FViewModel::GetDescendants(bool bIncludeThis=false,EViewModelListType InFilter=EViewModelListType::Everything) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098806)

Комментарий исходника

```
Gets all children and their descendants in the hierarchy below this data model.
```

<a id="sym-1099944"></a>

## UE::Sequencer::FViewModel::GetDescendantsOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 196 · prototype

```
UE_API void UE::Sequencer::FViewModel::GetDescendantsOfType(FViewModelTypeID Type,TArray<TSharedPtr<FViewModel>> & OutChildren,EViewModelListType InFilter=EViewModelListType::Everything) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098805)

Комментарий исходника

```
Gets all children and descendants of a given type in the hierarchy below this data model.
```

<a id="sym-1099945"></a>

## UE::Sequencer::FViewModel::GetDescendantsOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 202 · function

```
TParentFirstChildIterator<T> UE::Sequencer::FViewModel::GetDescendantsOfType(bool bIncludeThis=false,EViewModelListType InFilter=EViewModelListType::Everything) const
```

AST · строки 202–205

```
204 Возвращает TParentFirstChildIterator<T>(const_cast<FViewModel*>(this)->AsShared(), bIncludeThis, InFilter)
```

<a id="sym-1099946"></a>

## UE::Sequencer::FViewModel::FindAncestorOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 211 · function

```
TViewModelPtr<T> UE::Sequencer::FViewModel::FindAncestorOfType(bool bIncludeThis=false) const
```

AST · строки 211–218

```
213 Если (auto AncestorsIt = GetAncestorsOfType<T>(bIncludeThis); AncestorsIt)
215   Возвращает *AncestorsIt
217 Возвращает nullptr
```

<a id="sym-1099947"></a>

## UE::Sequencer::FViewModel::FindAncestorOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 223 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModel::FindAncestorOfType(FViewModelTypeID Type,bool bIncludeThis=false) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098808)

Комментарий исходника

```
Finds a parent data model of a given type among the ancestry of this data model.
```

<a id="sym-1099948"></a>

## UE::Sequencer::FViewModel::FindAncestorOfTypes

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 229 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModel::FindAncestorOfTypes(TArrayView<const FViewModelTypeID> Types,bool bIncludeThis=false) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098809)

Комментарий исходника

```
Finds a parent data model that supports all the given interface types among the ancestry
of this data model.
```

<a id="sym-1099949"></a>

## UE::Sequencer::FViewModel::GetAncestors

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 234 · prototype

```
UE_API FParentModelIterator UE::Sequencer::FViewModel::GetAncestors(bool bIncludeThis=false) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098807)

Комментарий исходника

```
Iterates over the ancestry of this data model.
```

<a id="sym-1099950"></a>

## UE::Sequencer::FViewModel::GetAncestorsOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 240 · function

```
TParentModelIterator<T> UE::Sequencer::FViewModel::GetAncestorsOfType(bool bIncludeThis=false) const
```

AST · строки 240–243

```
242 Возвращает TParentModelIterator<T>(SharedThis(const_cast<FViewModel*>(this)), bIncludeThis)
```

<a id="sym-1099951"></a>

## UE::Sequencer::FViewModel::IsAncestorOf

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 250 · function

```
bool UE::Sequencer::FViewModel::IsAncestorOf(const TSharedPtr<FViewModel> & InDescendant,bool bIncludeThis=false) const
```

AST · строки 250–262

```
252 Объявляет — TSharedPtr<FViewModel> Current = bIncludeThis ? InDescendant : (InDescendant ? InDescendant->WeakParent.Pin() : nullptr);
253 Цикл с условием — while (Current)
255   Если (Current.Get() == this)
257     Возвращает true
259   Записывает в Current значение Current->WeakParent.Pin()
261 Возвращает false
```

<a id="sym-1099952"></a>

## UE::Sequencer::FViewModel::RegisterChildList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 267 · prototype

```
UE_API void UE::Sequencer::FViewModel::RegisterChildList(FViewModelListHead * InChildren)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098789)

Комментарий исходника

```
Chain a new children list to the existing children lists
```

<a id="sym-1099953"></a>

## UE::Sequencer::FViewModel::GetChildrenForList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 270 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FViewModel::GetChildrenForList(FViewModelListHead * ListHead)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098795)

Комментарий исходника

```
Retrieve the children for the specified child list head
```

<a id="sym-1099954"></a>

## UE::Sequencer::FViewModel::SetSharedDataFromConstructor

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 272 · prototype

```
UE_API void UE::Sequencer::FViewModel::SetSharedDataFromConstructor(TSharedPtr<FSharedViewModelData> InSharedData)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098799)

<a id="sym-1099955"></a>

## UE::Sequencer::FViewModel::SetParentOnly

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 282 · prototype

```
UE_API ESetParentResult UE::Sequencer::FViewModel::SetParentOnly(const TSharedPtr<FViewModel> & NewParent,bool bReportChanges=true)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098794)

<a id="sym-1099956"></a>

## UE::Sequencer::FViewModel::OnConstruct

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 285 · function

```
void UE::Sequencer::FViewModel::OnConstruct()
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1099957"></a>

## UE::Sequencer::FViewModel::OnDestruct

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModel.h, строка 286 · function

```
void UE::Sequencer::FViewModel::OnDestruct()
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-1099958"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 56 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EViewModelListType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1099959"></a>

## UE::Sequencer::FViewModelListLink::~FViewModelListLink

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 73 · prototype

```
UE_API UE::Sequencer::FViewModelListLink::~FViewModelListLink()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098811)

<a id="sym-1099960"></a>

## UE::Sequencer::FViewModelListLink::Unlink

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 76 · prototype

```
UE_API void UE::Sequencer::FViewModelListLink::Unlink()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098812)

Комментарий исходника

```
Detach only this link from its list
```

<a id="sym-1099961"></a>

## UE::Sequencer::FViewModelListLink::FindLastLink

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 79 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FViewModelListLink::FindLastLink() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098813)

Комментарий исходника

```
Find ths last valid link in the list
```

<a id="sym-1099962"></a>

## UE::Sequencer::FViewModelListLink::DetectLinkListCycle

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 88 · prototype

```
UE_API void UE::Sequencer::FViewModelListLink::DetectLinkListCycle()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098815)

Комментарий исходника

```
Throws an assert if a cycle is detected
```

<a id="sym-1099963"></a>

## UE::Sequencer::FViewModelListLink::DetectLinkListCycle

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 91 · prototype

```
UE_API void UE::Sequencer::FViewModelListLink::DetectLinkListCycle(TSharedPtr<FViewModel> StartAt)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098816)

Комментарий исходника

```
Throws an assert if a cycle is detected
```

<a id="sym-1099964"></a>

## UE::Sequencer::FViewModelListLink::LinkModelTo

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 94 · prototype

```
UE_API void UE::Sequencer::FViewModelListLink::LinkModelTo(TSharedPtr<FViewModel> Model,TSharedPtr<FViewModelListLink> ToLink)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098814)

Комментарий исходника

```
Unlinks the model from its siblings and insert it after the given chain link
```

<a id="sym-1099965"></a>

## UE::Sequencer::FViewModelListHead::FViewModelListHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 119 · function

```
UE::Sequencer::FViewModelListHead::FViewModelListHead(EViewModelListType InType)
```

AST · строки 119–121

```
120 Инициализирует — : Type(InType)
121 Пустое тело функции.
```

<a id="sym-1099966"></a>

## UE::Sequencer::FViewModelListHead::GetHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 124 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModelListHead::GetHead() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098817)

Комментарий исходника

```
Returns the head model of this list
```

<a id="sym-1099967"></a>

## UE::Sequencer::FViewModelListHead::GetTail

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 127 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModelListHead::GetTail() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098818)

Комментарий исходника

```
Finds the last model of this list
```

<a id="sym-1099968"></a>

## UE::Sequencer::FViewModelListHead::Iterate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 130 · prototype

```
UE_API FViewModelSubListIterator UE::Sequencer::FViewModelListHead::Iterate() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098819)

Комментарий исходника

```
Iterate the children held within this sub list
```

<a id="sym-1099969"></a>

## UE::Sequencer::FViewModelListHead::Iterate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 134 · function

```
TViewModelSubListIterator<T> UE::Sequencer::FViewModelListHead::Iterate() const
```

AST · строки 134–137

```
136 Возвращает TViewModelSubListIterator<T>(this)
```

<a id="sym-1099970"></a>

## UE::Sequencer::FViewModelListHead::ReliquishList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 143 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FViewModelListHead::ReliquishList()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098820)

Комментарий исходника

```
Move all the children in this list to a new list.
@note: does not change parent relationships - NewHead must be within the same parent
```

<a id="sym-1099971"></a>

## UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 160 · prototype

```
UE_API UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead(const TSharedPtr<FViewModel> & InModel,EViewModelListType InType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098821)

Комментарий исходника

```
Constructor that adds the list to the model
```

<a id="sym-1099972"></a>

## UE::Sequencer::FScopedViewModelListHead::~FScopedViewModelListHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 162 · prototype

```
UE_API UE::Sequencer::FScopedViewModelListHead::~FScopedViewModelListHead()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098822)

Комментарий исходника

```
Destructor that removes the list to the model
```

<a id="sym-1099973"></a>

## UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 165 · prototype

```
UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead(const FScopedViewModelListHead &)
```

Явное объявление · строки 165–165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099974"></a>

## UE::Sequencer::FScopedViewModelListHead::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 166 · prototype

```
FScopedViewModelListHead & UE::Sequencer::FScopedViewModelListHead::operator =(const FScopedViewModelListHead &)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099975"></a>

## UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 168 · prototype

```
UE::Sequencer::FScopedViewModelListHead::FScopedViewModelListHead(FScopedViewModelListHead &&)
```

Явное объявление · строки 168–168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1099976"></a>

## UE::Sequencer::FScopedViewModelListHead::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 169 · prototype

```
FScopedViewModelListHead & UE::Sequencer::FScopedViewModelListHead::operator =(FScopedViewModelListHead &&)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1099977"></a>

## UE::Sequencer::FScopedViewModelListHead::GetChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 174 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FScopedViewModelListHead::GetChildren()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098823)

Комментарий исходника

```
Retrieve this child list
```

<a id="sym-1099978"></a>

## UE::Sequencer::FViewModelChildren::GetType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 189 · prototype

```
UE_API EViewModelListType UE::Sequencer::FViewModelChildren::GetType() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098825)

Комментарий исходника

```
Get the collective type of these children
```

<a id="sym-1099979"></a>

## UE::Sequencer::FViewModelChildren::GetParent

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 194 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModelChildren::GetParent() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098826)

Комментарий исходника

```
Get this children's parent
```

<a id="sym-1099980"></a>

## UE::Sequencer::FViewModelChildren::AddChild

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 200 · prototype

```
UE_API void UE::Sequencer::FViewModelChildren::AddChild(const TSharedPtr<FViewModel> & Child)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098830)

Комментарий исходника

```
Add a child from a different parent to these children
@note: If the child is already under this parent, this function is a noop
```

<a id="sym-1099981"></a>

## UE::Sequencer::FViewModelChildren::InsertChild

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 206 · prototype

```
UE_API void UE::Sequencer::FViewModelChildren::InsertChild(const TSharedPtr<FViewModel> & Child,const TSharedPtr<FViewModel> & PreviousSibling)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098831)

Комментарий исходника

```
Add a child from a different parent to these children to the specified previous sibling, or the head if nullptr
@note: If the child is already the specified model's next sibling, this function is a noop
```

<a id="sym-1099982"></a>

## UE::Sequencer::FViewModelChildren::MoveChildrenTo

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 211 · prototype

```
UE_API void UE::Sequencer::FViewModelChildren::MoveChildrenTo(const FViewModelChildren & OutDestination)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098832)

Комментарий исходника

```
Move all these children into the specified destination list, changing parent pointers if necessary
```

<a id="sym-1099983"></a>

## UE::Sequencer::FViewModelChildren::MoveChildrenTo

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 217 · function

```
void UE::Sequencer::FViewModelChildren::MoveChildrenTo(const FViewModelChildren & OutDestination,Callback && InCallback)
```

AST · строки 217–224

```
219 Перебор — for (const TViewModelPtr<T>& Item : IterateSubList<T>())
221   Вызывает InCallback(Item)
223 Вызывает MoveChildrenTo(OutDestination)
```

<a id="sym-1099984"></a>

## UE::Sequencer::FViewModelChildren::Empty

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 229 · prototype

```
UE_API void UE::Sequencer::FViewModelChildren::Empty()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098833)

Комментарий исходника

```
Empty this specific sub-list, resetting all parent ptrs
```

<a id="sym-1099985"></a>

## UE::Sequencer::FViewModelChildren::IterateSubList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 234 · prototype

```
UE_API FViewModelSubListIterator UE::Sequencer::FViewModelChildren::IterateSubList() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098829)

Комментарий исходника

```
Returns an iterator over this list
```

<a id="sym-1099986"></a>

## UE::Sequencer::FViewModelChildren::IterateSubList

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 238 · function

```
TViewModelSubListIterator<T> UE::Sequencer::FViewModelChildren::IterateSubList() const
```

AST · строки 238–241

```
240 Возвращает TViewModelSubListIterator<T>(ListHead)
```

<a id="sym-1099987"></a>

## UE::Sequencer::FViewModelChildren::IsEmpty

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 244 · function

```
bool UE::Sequencer::FViewModelChildren::IsEmpty() const
```

AST · строки 244–247

```
246 Возвращает !ListHead->HeadLink.Next.IsValid()
```

<a id="sym-1099988"></a>

## UE::Sequencer::FViewModelChildren::GetHead

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 250 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModelChildren::GetHead() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098827)

Комментарий исходника

```
Returns the head model of this list
```

<a id="sym-1099989"></a>

## UE::Sequencer::FViewModelChildren::GetTail

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 253 · prototype

```
UE_API FViewModelPtr UE::Sequencer::FViewModelChildren::GetTail() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098828)

Комментарий исходника

```
Finds the last model of this list
```

<a id="sym-1099990"></a>

## UE::Sequencer::FViewModelChildren::FindFirstChildOfType

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 256 · function

```
TViewModelPtr<T> UE::Sequencer::FViewModelChildren::FindFirstChildOfType() const
```

AST · строки 256–263

```
258 Перебор — for (const TViewModelPtr<T>& Child : IterateSubList<T>())
260   Возвращает Child
262 Возвращает nullptr
```

<a id="sym-1099991"></a>

## UE::Sequencer::FViewModelChildren::FViewModelChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 270 · prototype

```
UE_API UE::Sequencer::FViewModelChildren::FViewModelChildren(const TSharedPtr<FViewModel> & InOwner,FViewModelListHead * InListHead)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098824)

<a id="sym-1099992"></a>

## UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 298 · function

```
UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation(const TSharedPtr<ViewModelType> & InAnyModel)
```

AST · строки 298–302

```
299 Инициализирует — : SharedData(InAnyModel->SharedData)
301 Вызывает Construct()
```

<a id="sym-1099993"></a>

## UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 304 · prototype

```
UE_API UE::Sequencer::FViewModelHierarchyOperation::FViewModelHierarchyOperation(const TSharedPtr<FSharedViewModelData> & InSharedData)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098834)

<a id="sym-1099994"></a>

## UE::Sequencer::FViewModelHierarchyOperation::~FViewModelHierarchyOperation

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 305 · prototype

```
UE_API UE::Sequencer::FViewModelHierarchyOperation::~FViewModelHierarchyOperation()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098836)

<a id="sym-1099995"></a>

## UE::Sequencer::FViewModelHierarchyOperation::PreHierarchicalChange

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 310 · prototype

```
UE_API void UE::Sequencer::FViewModelHierarchyOperation::PreHierarchicalChange(const TSharedPtr<FViewModel> & InChangedNode)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098837)

Комментарий исходника

```
Called before a change is made to the specified model's parent or previous sibling
```

<a id="sym-1099996"></a>

## UE::Sequencer::FViewModelHierarchyOperation::Construct

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelHierarchy.h, строка 314 · prototype

```
UE_API void UE::Sequencer::FViewModelHierarchyOperation::Construct()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098835)

<a id="sym-1099997"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 34 · prototype

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1099998"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 35 · prototype

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(FViewModelPtr && InViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098838)

<a id="sym-1099999"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 37 · prototype

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(const FViewModelIterationState &)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098839)

<a id="sym-1100000"></a>

## UE::Sequencer::FViewModelIterationState::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 38 · prototype

```
FViewModelIterationState & UE::Sequencer::FViewModelIterationState::operator =(const FViewModelIterationState &)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098840)

