# Записи 1558001–1559000

[По модулям](README.md) · [Предыдущий том](symbols-1558.md) · [Следующий том](symbols-1560.md)

<a id="sym-1558001"></a>

## SGridPanel::GetDesiredRegionSize

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 313 · function

```
FVector2D SGridPanel::GetDesiredRegionSize(const FIntPoint & StartCell,int32 Width,int32 Height) const
```

AST · строки 313–329

```
315 Если (Columns.Num() > 0 && Rows.Num() > 0)
317   Объявляет — const int32 FirstColumn = FMath::Clamp(StartCell.X, 0, Columns.Num()-1);
318   Объявляет — const int32 LastColumn = FMath::Clamp(StartCell.X + Width, 0, Columns.Num()-1);
320   Объявляет — const int32 FirstRow = FMath::Clamp(StartCell.Y, 0, Rows.Num()-1);
321   Объявляет — const int32 LastRow = FMath::Clamp(StartCell.Y + Height, 0, Rows.Num()-1);
323   Возвращает FVector2D( Columns[LastColumn] - Columns[FirstColumn], Rows[LastRow] - Rows[FirstRow] )
325 Иначе
327   Возвращает FVector2D::ZeroVector
```

<a id="sym-1558002"></a>

## SGridPanel::SetColumnFill

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 331 · function

```
void SGridPanel::SetColumnFill(int32 ColumnId,const TAttribute<float> & Coefficient)
```

AST · строки 331–340

```
333 Цикл с условием — while (ColFillCoefficients.Num() <= ColumnId)
335   Вызывает ColFillCoefficients.Emplace(0)
337 Записывает в ColFillCoefficients[ColumnId] значение Coefficient
339 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558003"></a>

## SGridPanel::SetRowFill

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 342 · function

```
void SGridPanel::SetRowFill(int32 RowId,const TAttribute<float> & Coefficient)
```

AST · строки 342–351

```
344 Цикл с условием — while (RowFillCoefficients.Num() <= RowId)
346   Вызывает RowFillCoefficients.Emplace(0)
348 Записывает в RowFillCoefficients[RowId] значение Coefficient
350 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558004"></a>

## SGridPanel::ClearFill

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 353 · function

```
void SGridPanel::ClearFill()
```

AST · строки 353–359

```
355 Вызывает ColFillCoefficients.Reset()
356 Вызывает RowFillCoefficients.Reset()
358 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558005"></a>

## SGridPanel::ComputePartialSums

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 361 · function

```
void SGridPanel::ComputePartialSums(TArray<float> & TurnMeIntoPartialSums)
```

AST · строки 361–376

```
368 Объявляет — float LastValue = 0;
369 Объявляет — float SumSoFar = 0;
370 Цикл — for(int32 Index=0; Index < TurnMeIntoPartialSums.Num(); ++Index)
372   Записывает в LastValue значение TurnMeIntoPartialSums[Index]
373   Записывает в TurnMeIntoPartialSums[Index] значение SumSoFar
374   Обновляет SumSoFar операцией += с LastValue
```

<a id="sym-1558006"></a>

## SGridPanel::DistributeSizeContributions

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 379 · function

```
void SGridPanel::DistributeSizeContributions(float SizeContribution,TArray<float> & DistributeOverMe,int32 StartIndex,int32 UpperBound)
```

AST · строки 379–386

```
381 Цикл — for ( int32 Index = StartIndex; Index < UpperBound; ++Index )
384   Записывает в DistributeOverMe[Index] значение FMath::Max( SizeContribution, DistributeOverMe[Index] )
```

<a id="sym-1558007"></a>

## SGridPanel::FindInsertSlotLocation

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 389 · function

```
int32 SGridPanel::FindInsertSlotLocation(const FSlot * InSlot)
```

AST · строки 389–400

```
392 Цикл — for( int32 SlotIndex=0; SlotIndex < Slots.Num(); ++SlotIndex )
394   Если ( InSlot->GetLayer() < this->Slots[SlotIndex].GetLayer() )
396     Возвращает SlotIndex
399 Возвращает INDEX_NONE
```

<a id="sym-1558008"></a>

## SGridPanel::NotifySlotChanged

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 403 · function

```
void SGridPanel::NotifySlotChanged(const FSlot * InSlot,bool bSlotLayerChanged)
```

AST · строки 403–431

```
410 Объявляет — const int32 NumColumnsRequiredForThisSlot = InSlot->GetColumn() + InSlot->GetColumnSpan() + 1;
411 Если (NumColumnsRequiredForThisSlot > Columns.Num())
413   Вызывает Columns.AddZeroed(NumColumnsRequiredForThisSlot - Columns.Num())
416 Объявляет — const int32 NumRowsRequiredForThisSlot = InSlot->GetRow() + InSlot->GetRowSpan() + 1;
417 Если (NumRowsRequiredForThisSlot > Rows.Num())
419   Вызывает Rows.AddZeroed(NumRowsRequiredForThisSlot - Rows.Num())
422 Если (bSlotLayerChanged)
424   Вызывает Slots.Sort([](const FSlot& LHS, const FSlot& RHS) { return LHS.GetLayer() < RHS.GetLayer(); })
430 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558009"></a>

## SGridPanel::NotifySlotChanged::__anon729ac6b70202

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 425 · function

```
SGridPanel::NotifySlotChanged::__anon729ac6b70202(const FSlot& LHS, const FSlot& RHS)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — []
426 Возвращает LHS.GetLayer() < RHS.GetLayer()
```

<a id="sym-1558010"></a>

## SGridPanel::ComputeDesiredCellSizes

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 433 · function

```
void SGridPanel::ComputeDesiredCellSizes(TArray<float> & OutColumns,TArray<float> & OutRows) const
```

AST · строки 433–455

```
435 Вызывает FMemory::Memzero(OutColumns.GetData(), OutColumns.Num() * sizeof(float))
436 Вызывает FMemory::Memzero(OutRows.GetData(), OutRows.Num() * sizeof(float))
438 Цикл — for (int32 SlotIndex = 0; SlotIndex < Slots.Num(); ++SlotIndex)
440   Объявляет — const FSlot& CurSlot = Slots[SlotIndex];
441   Если (CurSlot.GetWidget()->GetVisibility() != EVisibility::Collapsed)
444     Объявляет — const FVector2D SlotDesiredSize = CurSlot.GetWidget()->GetDesiredSize() + CurSlot.GetPadding().GetDesiredSize();
448     Объявляет — const FVector2D SizeContribution(SlotDesiredSize.X / CurSlot.GetColumnSpan(), SlotDesiredSize.Y / CurSlot.GetRowSpan());
451     Вызывает DistributeSizeContributions(SizeContribution.X, OutColumns, CurSlot.GetColumn(), CurSlot.GetColumn() + CurSlot.GetColumnSpan())
452     Вызывает DistributeSizeContributions(SizeContribution.Y, OutRows, CurSlot.GetRow(), CurSlot.GetRow() + CurSlot.GetRowSpan())
```

<a id="sym-1558011"></a>

## SGridPanel::LayoutDebugPaint

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 458 · function

```
int32 SGridPanel::LayoutDebugPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 458–479

```
460 Объявляет — float XOffset = 0;
461 Цикл — for (int32 Column=0; Column<Columns.Num(); ++Column)
463   Объявляет — float YOffset = 0;
464   Цикл — for (int32 Row=0; Row<Rows.Num(); ++Row)
466     Вызывает FSlateDrawElement::MakeDebugQuad ( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2f( Columns[Column], Rows[Row] ), FSlateLayoutTransform(FVector2f(XOffset, YOffset)) ) )
473     Обновляет YOffset операцией += с Rows[Row]
475   Обновляет XOffset операцией += с Columns[Column]
478 Возвращает LayerId
```

<a id="sym-1558012"></a>

## SHeader::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SHeader.cpp, строка 8 · function

```
void SHeader::Construct(const FArguments & InArgs)
```

AST · строки 8–61

```
10 Объявляет — SHorizontalBox::FSlot* FirstSlot = nullptr;
11 Объявляет — SHorizontalBox::FSlot* LastSlot = nullptr;
13 Вызывает SHorizontalBox::Construct( SHorizontalBox::FArguments() + SHorizontalBox::Slot() .Expose( FirstSlot ) .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SSeparator) .SeparatorImage(FCoreStyle::Get().GetBrush("Header.Pre")) .Orientation(Orient_Horizontal) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5, 0) [ InArgs._Content.Widget ] + SHorizontalBox::Slot() .Expose( LastSlot ) .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SSeparator) .SeparatorImage(FCoreStyle::Get().GetBrush("Header.Post")) .Orientation(Orient_Horizontal) ] )
46 Выбор ветви — switch( InArgs._HAlign )
48   Ветка default
49   Ветка HAlign_Center
50   Ветка HAlign_Fill
51     Выходит из ближайшего цикла или switch — break;
53   Ветка HAlign_Left
54     Вызывает FirstSlot->SetAutoWidth()
55     Выходит из ближайшего цикла или switch — break;
57   Ветка HAlign_Right
58     Вызывает LastSlot->SetAutoWidth()
59     Выходит из ближайшего цикла или switch — break;
60 Операция — ;
```

<a id="sym-1558013"></a>

## SMenuOwner::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SMenuOwner.cpp, строка 5 · function

```
void SMenuOwner::Construct(const FArguments & InArgs)
```

AST · строки 5–11

```
7 Операция — this->ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1558014"></a>

## SMenuOwner::SetSummonedMenu

Source/Runtime/Slate/Private/Widgets/Layout/SMenuOwner.cpp, строка 13 · function

```
void SMenuOwner::SetSummonedMenu(TSharedRef<SMenuAnchor> InMenuAnchor)
```

Выполняет присваивание SummonedMenuAnchor из InMenuAnchor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в SummonedMenuAnchor значение InMenuAnchor
```

<a id="sym-1558015"></a>

## SMenuOwner::GetOpenMenu

Source/Runtime/Slate/Private/Widgets/Layout/SMenuOwner.cpp, строка 18 · function

```
TSharedPtr<const SMenuAnchor> SMenuOwner::GetOpenMenu() const
```

AST · строки 18–27

```
20 Если ( SummonedMenuAnchor.IsValid() && SummonedMenuAnchor.Pin()->IsOpen() )
22   Возвращает SummonedMenuAnchor.Pin()
26 Возвращает TSharedPtr< SMenuAnchor >()
```

<a id="sym-1558016"></a>

## SMenuOwner::CloseSummonedMenus

Source/Runtime/Slate/Private/Widgets/Layout/SMenuOwner.cpp, строка 29 · function

```
void SMenuOwner::CloseSummonedMenus()
```

AST · строки 29–38

```
31 Если ( GetOpenMenu().IsValid() )
33   Вызывает SummonedMenuAnchor.Pin()->SetIsOpen( false )
36   Записывает в SummonedMenuAnchor значение nullptr
```

<a id="sym-1558017"></a>

## SMissingWidget::MakeMissingWidget

Source/Runtime/Slate/Private/Widgets/Layout/SMissingWidget.cpp, строка 13 · function

```
TSharedRef<class SWidget> SMissingWidget::MakeMissingWidget()
```

AST · строки 13–23

```
15 Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MissingWidget", "Missing Widget")) .TextStyle(FCoreStyle::Get(), "EmbossedText") ]
```

<a id="sym-1558018"></a>

## SPopup::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SPopup.cpp, строка 7 · function

```
void SPopup::Construct(const FArguments & InArgs)
```

AST · строки 7–13

```
9 Операция — this->ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1558019"></a>

## SPopup::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SPopup.cpp, строка 15 · function

```
int32 SPopup::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 15–38

```
17 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
18 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
21 Если (ArrangedChildren.Num() > 0)
23   Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
25   Вызывает check(ArrangedChildren.Num() == 1)
26   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
28   Объявляет — FWidgetStyle CompoundedWidgetStyle = FWidgetStyle(InWidgetStyle) .BlendColorAndOpacityTint(GetColorAndOpacity()) .SetForegroundColor(bShouldBeEnabled ? GetForegroundColor() : GetDisabledForegroundColor());
33   Вызывает OutDrawElements.QueueDeferredPainting( FSlateWindowElementList::FDeferredPaint(TheChild.Widget, Args.WithNewParent(this), TheChild.Geometry, CompoundedWidgetStyle, bShouldBeEnabled) )
37 Возвращает LayerId
```

<a id="sym-1558020"></a>

## SRadialBox::SRadialBox

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 6 · function

```
SRadialBox::SRadialBox()
```

AST · строки 6–10

```
7 Инициализирует — : Slots(this) , PreferredWidth(*this, 100.f)
9 Пустое тело функции.
```

<a id="sym-1558021"></a>

## SRadialBox::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 12 · function

```
SRadialBox::FSlot::FSlotArguments SRadialBox::Slot()
```

AST · строки 12–15

```
14 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1558022"></a>

## SRadialBox::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 17 · function

```
SRadialBox::FScopedWidgetSlotArguments SRadialBox::AddSlot()
```

AST · строки 17–20

```
19 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Slots, INDEX_NONE }
```

<a id="sym-1558023"></a>

## SRadialBox::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 22 · function

```
int32 SRadialBox::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

Возвращает результат Slots.Remove с аргументами SlotWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Slots.Remove(SlotWidget)
```

<a id="sym-1558024"></a>

## SRadialBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 27 · function

```
void SRadialBox::Construct(const FArguments & InArgs)
```

AST · строки 27–39

```
29 Вызывает PreferredWidth.Assign(*this, InArgs._PreferredWidth)
30 Записывает в bUseAllottedWidth значение InArgs._UseAllottedWidth
31 Записывает в StartingAngle значение InArgs._StartingAngle
32 Записывает в bDistributeItemsEvenly значение InArgs._bDistributeItemsEvenly
33 Записывает в bClockwiseOrder значение InArgs._bClockwiseOrder
34 Записывает в SectorCentralAngle значение InternalNormalizeAngle(InArgs._SectorCentralAngle)
35 Записывает в AngleBetweenItems значение InArgs._AngleBetweenItems
36 Записывает в MarginSize значение InArgs._MarginSize
38 Вызывает Slots.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1558025"></a>

## SRadialBox::Tick

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 41 · function

```
void SRadialBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 41–47

```
43 Если (bUseAllottedWidth)
45   Вызывает PreferredWidth.Set(*this, AllottedGeometry.GetLocalSize().X)
```

<a id="sym-1558026"></a>

## SRadialBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 63 · prototype

```
void SRadialBox::FChildArranger::Arrange(const SRadialBox & RadialBox,const FOnSlotArranged & OnSlotArranged)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558031)

<a id="sym-1558027"></a>

## SRadialBox::FChildArranger::FChildArranger

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 66 · prototype

```
SRadialBox::FChildArranger::FChildArranger(const SRadialBox & RadialBox,const FOnSlotArranged & OnSlotArranged)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558029)

<a id="sym-1558028"></a>

## SRadialBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 67 · prototype

```
void SRadialBox::FChildArranger::Arrange()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558030)

<a id="sym-1558029"></a>

## SRadialBox::FChildArranger::FChildArranger

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 74 · function

```
SRadialBox::FChildArranger::FChildArranger(const SRadialBox & InRadialBox,const FOnSlotArranged & InOnSlotArranged)
```

Границы Ctags · строки 74–79

```
78 Вызывает OngoingArrangementDataMap.Reserve(RadialBox.Slots.Num())
```

<a id="sym-1558030"></a>

## SRadialBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 81 · function

```
void SRadialBox::FChildArranger::Arrange()
```

Границы Ctags · строки 81–121

```
83 Объявляет — const int32 NumItems = RadialBox.Slots.Num();
84 Объявляет — const float Radius = (RadialBox.PreferredWidth.Get() / 2.f) - RadialBox.MarginSize;
86 Объявляет — int32 TargetNumItems = FMath::Max(1, NumItems);
87 Объявляет — const bool bIsFullCircumference = RadialBox.SectorCentralAngle >= 360.f;
88 Объявляет — const float DegreeIncrements = RadialBox.bDistributeItemsEvenly? RadialBox.SectorCentralAngle / TargetNumItems : RadialBox.AngleBetweenItems;
89 Объявляет — const float EqualDistributionOffset = RadialBox.bDistributeItemsEvenly && !bIsFullCircumference ? DegreeIncrements / 2.f : 0.f;
90 Объявляет — float DegreeOffset = (RadialBox.StartingAngle + EqualDistributionOffset) * (-1.f);
93 Объявляет — const float MiddlePointOffset = RadialBox.PreferredWidth.Get() / 2.f;
95 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumItems; ++ChildIndex)
97   Объявляет — const FSlot& Slot = RadialBox.Slots[ChildIndex];
98   Объявляет — const TSharedRef<SWidget>& Widget = Slot.GetWidget();
101   Если (Widget->GetVisibility() == EVisibility::Collapsed)
103     Переходит к следующей итерации — continue;
106   Объявляет — FArrangementData& ArrangementData = OngoingArrangementDataMap.Add(ChildIndex, FArrangementData());
108   Объявляет — const FVector2D DesiredSizeOfSlot = Widget->GetDesiredSize();
110   Объявляет — float SmallestSide = FMath::Min(DesiredSizeOfSlot.X / 2.f, DesiredSizeOfSlot.Y / 2.f);
111   Записывает в ArrangementData.SlotOffset.X значение (Radius - SmallestSide) * FMath::Cos(FMath::DegreesToRadians(DegreeOffset)) + MiddlePointOffset - DesiredSizeOfSlot.X / 2.f
112   Записывает в ArrangementData.SlotOffset.Y значение (Radius - SmallestSide)* FMath::Sin(FMath::DegreesToRadians(DegreeOffset)) + MiddlePointOffset - DesiredSizeOfSlot.Y / 2.f
113   Записывает в ArrangementData.SlotSize.X значение DesiredSizeOfSlot.X
114   Записывает в ArrangementData.SlotSize.Y значение DesiredSizeOfSlot.Y
116   Обновляет DegreeOffset операцией += с RadialBox.bClockwiseOrder ? DegreeIncrements : (-1 * DegreeIncrements)
119   Вызывает OnSlotArranged(Slot, ArrangementData)
```

<a id="sym-1558031"></a>

## SRadialBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 123 · function

```
void SRadialBox::FChildArranger::Arrange(const SRadialBox & RadialBox,const FOnSlotArranged & OnSlotArranged)
```

Границы Ctags · строки 123–126

```
125 Вызывает FChildArranger(RadialBox, OnSlotArranged).Arrange()
```

<a id="sym-1558032"></a>

## SRadialBox::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 128 · function

```
void SRadialBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 128–134

```
130 Вызывает FChildArranger::Arrange(*this, [&](const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData) { ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Slot.GetWidget(), ArrangementData.SlotOffset, ArrangementData.SlotSize)); })
```

<a id="sym-1558033"></a>

## SRadialBox::OnArrangeChildren::__anond52e39170102

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 131 · function

```
SRadialBox::OnArrangeChildren::__anond52e39170102(const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [&]
132 Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Slot.GetWidget(), ArrangementData.SlotOffset, ArrangementData.SlotSize))
```

<a id="sym-1558034"></a>

## SRadialBox::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 136 · function

```
void SRadialBox::ClearChildren()
```

Передаёт управление Slots.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Slots.Empty()
```

<a id="sym-1558035"></a>

## SRadialBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 141 · function

```
FVector2D SRadialBox::ComputeDesiredSize(float) const
```

AST · строки 141–153

```
143 Объявляет — FVector2D MyDesiredSize = FVector2D::ZeroVector;
145 Вызывает FChildArranger::Arrange(*this, [&](const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData) { // Increase desired size to the maximum X and Y positions of any child widget. MyDesiredSize.X = FMath::Max(MyDesiredSize.X, ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X); MyDesiredSize.Y = FMath::Max(MyDesiredSize.Y, ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y); })
152 Возвращает MyDesiredSize
```

<a id="sym-1558036"></a>

## SRadialBox::ComputeDesiredSize::__anond52e39170202

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 146 · function

```
SRadialBox::ComputeDesiredSize::__anond52e39170202(const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData)
```

Лямбда AST · строки 146–150

```
145 Захват лямбды — [&]
148 Записывает в MyDesiredSize.X значение FMath::Max(MyDesiredSize.X, ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X)
149 Записывает в MyDesiredSize.Y значение FMath::Max(MyDesiredSize.Y, ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y)
```

<a id="sym-1558037"></a>

## SRadialBox::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 155 · function

```
FChildren * SRadialBox::GetChildren()
```

Применяет унарный оператор & к Slots и возвращает результат.

AST · строки 155–158

```
157 Возвращает &Slots
```

<a id="sym-1558038"></a>

## SRadialBox::SetSectorCentralAngle

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 160 · function

```
void SRadialBox::SetSectorCentralAngle(float InSectorCentralAngle)
```

AST · строки 160–163

```
162 Записывает в SectorCentralAngle значение InternalNormalizeAngle(InSectorCentralAngle)
```

<a id="sym-1558039"></a>

## SRadialBox::SetUseAllottedWidth

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 165 · function

```
void SRadialBox::SetUseAllottedWidth(bool bInUseAllottedWidth)
```

Выполняет присваивание bUseAllottedWidth из bInUseAllottedWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в bUseAllottedWidth значение bInUseAllottedWidth
```

<a id="sym-1558040"></a>

## SRadialBox::InternalNormalizeAngle

Source/Runtime/Slate/Private/Widgets/Layout/SRadialBox.cpp, строка 170 · function

```
float SRadialBox::InternalNormalizeAngle(float Angle) const
```

AST · строки 170–178

```
172 Если (FMath::IsNearlyZero(Angle))
174   Возвращает 0.f
176 Объявляет — float NormalizedAngle = FMath::Fmod(Angle, 360.f);
177 Возвращает NormalizedAngle < UE_SMALL_NUMBER ? NormalizedAngle + 360.f : NormalizedAngle
```

<a id="sym-1558041"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 7 · function

```
SLATE_IMPLEMENT_WIDGET(SResponsiveGridPanel)
```

Границы Ctags · строки 7–12

```
10 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Slots);
11 Вызывает FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1558042"></a>

## SResponsiveGridPanel::SResponsiveGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 19 · function

```
SResponsiveGridPanel::SResponsiveGridPanel()
```

AST · строки 19–21

```
20 Инициализирует — : Slots(this, GET_MEMBER_NAME_CHECKED(SResponsiveGridPanel, Slots))
21 Пустое тело функции.
```

<a id="sym-1558043"></a>

## SResponsiveGridPanel::~SResponsiveGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 23 · prototype

```
SResponsiveGridPanel::~SResponsiveGridPanel()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558044"></a>

## SResponsiveGridPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 25 · function

```
SResponsiveGridPanel::FScopedWidgetSlotArguments SResponsiveGridPanel::AddSlot(int32 Row)
```

AST · строки 25–34

```
27 Объявляет — TWeakPtr<SResponsiveGridPanel> WeakPanel = SharedThis(this);
29 Объявляет — TUniquePtr<FSlot> NewSlot = MakeUnique<FSlot>(Row);
30 Записывает в NewSlot->Panel значение WeakPanel
32 Объявляет — int32 InsertLocation = FindInsertSlotLocation(NewSlot.Get());
33 Возвращает FScopedWidgetSlotArguments{ MoveTemp(NewSlot), this->Slots, InsertLocation}
```

<a id="sym-1558045"></a>

## SResponsiveGridPanel::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 36 · function

```
bool SResponsiveGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 36–39

```
38 Возвращает Slots.Remove(SlotWidget) != INDEX_NONE
```

<a id="sym-1558046"></a>

## SResponsiveGridPanel::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 41 · function

```
void SResponsiveGridPanel::ClearChildren()
```

Передаёт управление Slots.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Slots.Empty()
```

<a id="sym-1558047"></a>

## SResponsiveGridPanel::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 46 · function

```
void SResponsiveGridPanel::Construct(const FArguments & InArgs,int32 InTotalColumns)
```

AST · строки 46–75

```
48 Записывает в TotalColumns значение InTotalColumns
49 Записывает в ColumnGutter значение InArgs._ColumnGutter
50 Записывает в RowGutter значение InArgs._RowGutter
52 Записывает в PreviousWidth значение 0
54 Записывает в RowFillCoefficients значение InArgs.RowFillCoefficients
58 Объявляет — TWeakPtr<SResponsiveGridPanel> WeakPanel = SharedThis(this);
59 Вызывает Slots.Reserve(InArgs._Slots.Num())
60 Цикл — for (int32 SlotIndex = 0; SlotIndex < InArgs._Slots.Num(); ++SlotIndex)
62   Объявляет — int32 SlotLocation = FindInsertSlotLocation(InArgs._Slots[SlotIndex].GetSlot());
63   Если (SlotLocation == INDEX_NONE)
65     Записывает в SlotLocation значение Slots.AddSlot(MoveTemp(const_cast<FSlot::FSlotArguments&>(InArgs._Slots[SlotIndex])))
67   Иначе
69     Вызывает Slots.InsertSlot(MoveTemp(const_cast<FSlot::FSlotArguments&>(InArgs._Slots[SlotIndex])), SlotLocation)
72   Объявляет — FSlot& NewSlot = Slots[SlotLocation];
73   Записывает в NewSlot.Panel значение WeakPanel
```

<a id="sym-1558048"></a>

## SResponsiveGridPanel::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 77 · function

```
int32 SResponsiveGridPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 77–115

```
79 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
80 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
84 Объявляет — int32 MaxLayerId = LayerId;
86 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
91 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
93   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
94   Если (CurWidget.Widget->GetVisibility().IsVisible())
96     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint( NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) );
106     Записывает в MaxLayerId значение FMath::Max( MaxLayerId, CurWidgetsMaxLayerId )
110 Ветка препроцессора — #ifdef LAYOUT_DEBUG
111   Записывает в LayerId значение LayoutDebugPaint( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId )
114 Возвращает MaxLayerId
```

<a id="sym-1558049"></a>

## SResponsiveGridPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 117 · function

```
void SResponsiveGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 117–294

```
120 Если ( Slots.Num() == 0 )
122   Завершает вызов без значения
130 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
131 Объявляет — FVector2D FlexSpace = LocalSize;
133 Записывает в PreviousWidth значение LocalSize.X
134 Объявляет — const float FullColumnGutter = (ColumnGutter * 2);
135 Объявляет — const float FullRowGutter = (RowGutter * 2);
137 Объявляет — TArray<float> Rows;
138 Объявляет — TArray<float> RowToSlot;
139 Объявляет — TArray<float> Columns;
140 Вызывает ComputeDesiredCellSizes(LocalSize.X, Columns, Rows, RowToSlot)
141 Вызывает check(Rows.Num() == RowToSlot.Num())
143 Объявляет — TArray<float> FinalColumns;
144 Если (Columns.Num() > 0)
146   Вызывает FinalColumns.AddUninitialized(Columns.Num())
147   Записывает в FinalColumns[FinalColumns.Num() - 1] значение 0.0f
150   Вызывает FinalColumns.AddZeroed((TotalColumns + 1) - Columns.Num())
156 Объявляет — float ColumnCoeffTotal = TotalColumns;
157 Цикл — for (int32 ColIndex = 0; ColIndex < Columns.Num(); ++ColIndex)
160   Записывает в FinalColumns[ColIndex] значение (1.0f / ColumnCoeffTotal * FlexSpace.X)
165 Объявляет — float RowCoeffTotal = 0.0f;
166 Объявляет — TArray<float> FinalRows;
167 Если (Rows.Num() > 0)
169   Вызывает FinalRows.AddUninitialized(Rows.Num())
170   Записывает в FinalRows[FinalRows.Num() - 1] значение 0.0f
173   Вызывает FinalRows.AddZeroed(1)
176 Обновляет FlexSpace.Y операцией -= с (RowGutter * 2) * (Slots[Slots.Num() - 1].RowParam)
178 Объявляет — const int32 RowFillCoeffsLength = RowFillCoefficients.Num();
179 Цикл — for (int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex)
182   Если (RowToSlot[RowIndex] >= RowFillCoeffsLength || RowFillCoefficients[RowToSlot[RowIndex]] == 0)
184     Обновляет FlexSpace.Y операцией -= с Rows[RowIndex]
186   Иначе
189     Обновляет RowCoeffTotal операцией += с RowFillCoefficients[RowToSlot[RowIndex]]
193 Цикл — for (int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex)
196   Записывает в FinalRows[RowIndex] значение (RowToSlot[RowIndex] < RowFillCoeffsLength && RowFillCoefficients[RowToSlot[RowIndex]] != 0) ? (RowFillCoefficients[RowToSlot[RowIndex]] / RowCoeffTotal * FlexSpace.Y) : Rows[RowIndex]
202 Вызывает ComputePartialSums(FinalColumns)
203 Вызывает ComputePartialSums(FinalRows)
206 Объявляет — int32 ColumnsSoFar = 0;
207 Объявляет — int32 CurrentRow = INDEX_NONE;
208 Объявляет — int32 LastRowParam = INDEX_NONE;
209 Объявляет — float RowGuttersSoFar = 0;
210 Цикл — for (int32 SlotIndex = 0; SlotIndex < Slots.Num(); ++SlotIndex)
212   Объявляет — const FSlot& CurSlot = Slots[SlotIndex];
214   Объявляет — const EVisibility ChildVisibility = CurSlot.GetWidget()->GetVisibility();
215   Если (ChildVisibility != EVisibility::Collapsed)
218     Объявляет — FSlot::FColumnLayout ColumnLayout;
219     Записывает в ColumnLayout.Span значение TotalColumns
220     Записывает в ColumnLayout.Offset значение 0
221     Цикл — for (int32 Index = CurSlot.ColumnLayouts.Num() - 1; Index >= 0; Index--)
223       Если (CurSlot.ColumnLayouts[Index].LayoutSize < LocalSize.X)
225         Записывает в ColumnLayout значение CurSlot.ColumnLayouts[Index]
226         Выходит из ближайшего цикла или switch — break;
230     Если (ColumnLayout.Span == 0)
232       Переходит к следующей итерации — continue;
235     Если (CurSlot.RowParam != LastRowParam)
237       Записывает в ColumnsSoFar значение 0
238       Записывает в LastRowParam значение CurSlot.RowParam
239       Операция — ++CurrentRow
241       Если (LastRowParam > 0)
243         Обновляет RowGuttersSoFar операцией += с FullRowGutter
248     Объявляет — int32 StartColumn = ColumnsSoFar + ColumnLayout.Offset;
249     Объявляет — int32 EndColumn = StartColumn + ColumnLayout.Span;
250     Записывает в ColumnsSoFar значение FMath::Max(EndColumn, ColumnsSoFar)
252     Если (ColumnsSoFar > TotalColumns)
254       Записывает в StartColumn значение 0
255       Записывает в EndColumn значение StartColumn + ColumnLayout.Span
256       Записывает в ColumnsSoFar значение EndColumn - StartColumn
257       Операция — ++CurrentRow
260     Объявляет — FVector2D ThisCellOffset(FinalColumns[StartColumn], FinalRows[CurrentRow]);
263     Если (StartColumn > 0)
265       Обновляет ThisCellOffset.X операцией += с FullColumnGutter
270     Объявляет — FVector2D CellSize( FinalColumns[EndColumn] - ThisCellOffset.X, FinalRows[CurrentRow + 1] - ThisCellOffset.Y);
277     Объявляет — FMargin SlotPadding(CurSlot.GetPadding());
279     Объявляет — AlignmentArrangeResult XAxisResult = AlignChild<Orient_Horizontal>(CellSize.X, CurSlot, SlotPadding);
280     Объявляет — AlignmentArrangeResult YAxisResult = AlignChild<Orient_Vertical>(CellSize.Y, CurSlot, SlotPadding);
284     Обновляет ThisCellOffset.Y операцией += с RowGuttersSoFar
287     Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( CurSlot.GetWidget(), ThisCellOffset + FVector2D(XAxisResult.Offset, YAxisResult.Offset), FVector2D(XAxisResult.Size, YAxisResult.Size) ))
```

<a id="sym-1558050"></a>

## SResponsiveGridPanel::CacheDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 296 · function

```
void SResponsiveGridPanel::CacheDesiredSize(float LayoutScaleMultiplier)
```

AST · строки 296–322

```
299 Объявляет — TArray<float> Columns;
300 Объявляет — TArray<float> Rows;
301 Объявляет — TArray<float> RowToSlot;
302 Вызывает ComputeDesiredCellSizes(PreviousWidth, Columns, Rows, RowToSlot)
304 Записывает в TotalDesiredSizes значение FVector2D::ZeroVector
306 Если ( Slots.Num() > 0 )
308   Цикл — for ( int ColId = 0; ColId < Columns.Num(); ++ColId )
310     Обновляет TotalDesiredSizes.X операцией += с Columns[ColId]
312   Обновляет TotalDesiredSizes.X операцией += с ( ColumnGutter * 2 ) * ( TotalColumns - 1 )
314   Цикл — for ( int RowId = 0; RowId < Rows.Num(); ++RowId )
316     Обновляет TotalDesiredSizes.Y операцией += с Rows[RowId]
318   Обновляет TotalDesiredSizes.Y операцией += с ( RowGutter * 2 ) * ( Slots[Slots.Num() - 1].RowParam )
321 Вызывает SPanel::CacheDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1558051"></a>

## SResponsiveGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 324 · function

```
FVector2D SResponsiveGridPanel::ComputeDesiredSize(float) const
```

AST · строки 324–327

```
326 Возвращает TotalDesiredSizes
```

<a id="sym-1558052"></a>

## SResponsiveGridPanel::ComputeDesiredCellSizes

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 329 · function

```
void SResponsiveGridPanel::ComputeDesiredCellSizes(float AvailableWidth,TArray<float> & OutColumns,TArray<float> & OutRows,TArray<float> & OutRowToSlot) const
```

AST · строки 329–401

```
331 Вызывает FMemory::Memzero(OutColumns.GetData(), OutColumns.Num() * sizeof(float))
332 Вызывает FMemory::Memzero(OutRows.GetData(), OutRows.Num() * sizeof(float))
334 Объявляет — int32 ColumnsSoFar = 0;
335 Объявляет — int32 CurrentRow = INDEX_NONE;
336 Объявляет — int32 LastRowParam = INDEX_NONE;
337 Цикл — for (int32 SlotIndex = 0; SlotIndex < Slots.Num(); ++SlotIndex)
339   Объявляет — const FSlot& CurSlot = Slots[SlotIndex];
340   Если (CurSlot.GetWidget()->GetVisibility() != EVisibility::Collapsed)
343     Объявляет — FSlot::FColumnLayout ColumnLayout;
344     Записывает в ColumnLayout.Span значение TotalColumns
345     Записывает в ColumnLayout.Offset значение 0
347     Цикл — for (int32 Index = CurSlot.ColumnLayouts.Num() - 1; Index >= 0; Index--)
349       Если (CurSlot.ColumnLayouts[Index].LayoutSize < AvailableWidth)
351         Записывает в ColumnLayout значение CurSlot.ColumnLayouts[Index]
352         Выходит из ближайшего цикла или switch — break;
356     Если (ColumnLayout.Span == 0)
358       Переходит к следующей итерации — continue;
361     Если (CurSlot.RowParam != LastRowParam)
363       Записывает в ColumnsSoFar значение 0
364       Записывает в LastRowParam значение CurSlot.RowParam
365       Операция — ++CurrentRow
367       Вызывает OutRowToSlot.AddZeroed((CurrentRow + 1) - OutRowToSlot.Num())
368       Записывает в OutRowToSlot[CurrentRow] значение CurSlot.RowParam
372     Объявляет — const FVector2D SlotDesiredSize = CurSlot.GetWidget()->GetDesiredSize() + CurSlot.GetPadding().GetDesiredSize();
376     Объявляет — const FVector2D SizeContribution(SlotDesiredSize.X / ColumnLayout.Span, SlotDesiredSize.Y);
378     Объявляет — int32 StartColumnIndex = ColumnsSoFar + ColumnLayout.Offset;
379     Объявляет — int32 EndColumnIndex = StartColumnIndex + ColumnLayout.Span;
380     Записывает в ColumnsSoFar значение FMath::Max(EndColumnIndex, ColumnsSoFar)
382     Если (ColumnsSoFar > TotalColumns)
384       Записывает в StartColumnIndex значение 0
385       Записывает в EndColumnIndex значение StartColumnIndex + ColumnLayout.Span
386       Записывает в ColumnsSoFar значение EndColumnIndex - StartColumnIndex
387       Операция — ++CurrentRow
389       Вызывает OutRowToSlot.AddZeroed((CurrentRow + 1) - OutRowToSlot.Num())
390       Записывает в OutRowToSlot[CurrentRow] значение CurSlot.RowParam
393     Вызывает OutColumns.AddZeroed(FMath::Max(0, ColumnsSoFar - OutColumns.Num()))
394     Вызывает OutRows.AddZeroed((CurrentRow + 1) - OutRows.Num())
397     Вызывает DistributeSizeContributions(SizeContribution.X, OutColumns, StartColumnIndex, EndColumnIndex)
398     Вызывает DistributeSizeContributions(SizeContribution.Y, OutRows, CurrentRow, CurrentRow + 1)
```

<a id="sym-1558053"></a>

## SResponsiveGridPanel::DistributeSizeContributions

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 403 · function

```
void SResponsiveGridPanel::DistributeSizeContributions(float SizeContribution,TArray<float> & DistributeOverMe,int32 StartIndex,int32 UpperBound)
```

AST · строки 403–410

```
405 Цикл — for (int32 Index = StartIndex; Index < UpperBound; ++Index)
408   Записывает в DistributeOverMe[Index] значение FMath::Max(SizeContribution, DistributeOverMe[Index])
```

<a id="sym-1558054"></a>

## SResponsiveGridPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 412 · function

```
FChildren * SResponsiveGridPanel::GetChildren()
```

Применяет унарный оператор & к Slots и возвращает результат.

AST · строки 412–415

```
414 Возвращает &Slots
```

<a id="sym-1558055"></a>

## SResponsiveGridPanel::ComputePartialSums

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 417 · function

```
void SResponsiveGridPanel::ComputePartialSums(TArray<float> & TurnMeIntoPartialSums)
```

AST · строки 417–431

```
423 Объявляет — float LastValue = 0;
424 Объявляет — float SumSoFar = 0;
425 Цикл — for (int32 Index = 0; Index < TurnMeIntoPartialSums.Num(); ++Index)
427   Записывает в LastValue значение TurnMeIntoPartialSums[Index]
428   Записывает в TurnMeIntoPartialSums[Index] значение SumSoFar
429   Обновляет SumSoFar операцией += с LastValue
```

<a id="sym-1558056"></a>

## SResponsiveGridPanel::SetRowFill

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 433 · function

```
void SResponsiveGridPanel::SetRowFill(int32 RowId,float Coefficient)
```

AST · строки 433–441

```
435 Если (RowFillCoefficients.Num() <= RowId)
437   Вызывает RowFillCoefficients.AddZeroed(RowId - RowFillCoefficients.Num() + 1)
440 Записывает в RowFillCoefficients[RowId] значение Coefficient
```

<a id="sym-1558057"></a>

## SResponsiveGridPanel::FindInsertSlotLocation

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 443 · function

```
int32 SResponsiveGridPanel::FindInsertSlotLocation(SResponsiveGridPanel::FSlot * InSlot) const
```

AST · строки 443–455

```
446 Цикл — for (int32 SlotIndex = 0; SlotIndex < Slots.Num(); ++SlotIndex)
448   Если (InSlot->RowParam < this->Slots[SlotIndex].RowParam)
450     Возвращает SlotIndex
454 Возвращает INDEX_NONE
```

<a id="sym-1558058"></a>

## SResponsiveGridPanel::LayoutDebugPaint

Source/Runtime/Slate/Private/Widgets/Layout/SResponsiveGridPanel.cpp, строка 457 · function

```
int32 SResponsiveGridPanel::LayoutDebugPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 457–479

```
478 Возвращает LayerId
```

<a id="sym-1558059"></a>

## SSafeZone::SSafeZone

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 25 · function

```
SSafeZone::SSafeZone()
```

AST · строки 25–30

```
26 Инициализирует — : Padding(*this, 0.f)
28 Вызывает SetCanTick(false)
29 Записывает в bCanSupportFocus значение false
```

<a id="sym-1558060"></a>

## SSafeZone::SetGlobalSafeZoneScale

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 32 · function

```
void SSafeZone::SetGlobalSafeZoneScale(TOptional<float> InScale)
```

AST · строки 32–43

```
34 Объявляет — float NewScale = InScale.Get(1.f);
35 Если (NewScale < 0)
37   Записывает в NewScale значение 1.f
39 Записывает в bEnableSafeZoneScale значение InScale.IsSet()
40 Записывает в GSafeZoneScale значение NewScale
42 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
```

<a id="sym-1558061"></a>

## SSafeZone::GetGlobalSafeZoneScale

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 45 · function

```
TOptional<float> SSafeZone::GetGlobalSafeZoneScale()
```

AST · строки 45–52

```
47 Если (bEnableSafeZoneScale)
49   Возвращает GSafeZoneScale
51 Возвращает TOptional<float>()
```

<a id="sym-1558062"></a>

## SSafeZone::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 54 · function

```
void SSafeZone::Construct(const FArguments & InArgs)
```

AST · строки 54–82

```
56 Вызывает SBox::Construct(SBox::FArguments() .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) [ InArgs._Content.Widget ] )
64 Вызывает Padding.Assign(*this, InArgs._Padding)
65 Записывает в SafeAreaScale значение InArgs._SafeAreaScale
66 Записывает в bIsTitleSafe значение InArgs._IsTitleSafe
67 Записывает в bPadLeft значение InArgs._PadLeft
68 Записывает в bPadRight значение InArgs._PadRight
69 Записывает в bPadTop значение InArgs._PadTop
70 Записывает в bPadBottom значение InArgs._PadBottom
71 Записывает в bSafeMarginNeedsUpdate значение true
73 Ветка препроцессора — #if WITH_EDITOR
74   Записывает в OverrideScreenSize значение InArgs._OverrideScreenSize
75   Записывает в OverrideDpiScale значение InArgs._OverrideDpiScale
76   Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.AddSP(this, &SSafeZone::DebugSafeAreaUpdated)
79 Вызывает SetTitleSafe(bIsTitleSafe)
81 Записывает в OnSafeFrameChangedHandle значение FCoreDelegates::OnSafeFrameChangedEvent.AddSP(this, &SSafeZone::UpdateSafeMargin)
```

<a id="sym-1558063"></a>

## SSafeZone::~SSafeZone

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 84 · function

```
SSafeZone::~SSafeZone()
```

Передаёт управление FCoreDelegates::OnSafeFrameChangedEvent.Remove с аргументами OnSafeFrameChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Remove(OnSafeFrameChangedHandle)
```

<a id="sym-1558064"></a>

## SSafeZone::SetTitleSafe

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 89 · function

```
void SSafeZone::SetTitleSafe(bool InIsTitleSafe)
```

Передаёт управление UpdateSafeMargin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает UpdateSafeMargin()
```

<a id="sym-1558065"></a>

## SSafeZone::UpdateSafeMargin

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 94 · function

```
void SSafeZone::UpdateSafeMargin()
```

AST · строки 94–141

```
96 Записывает в bSafeMarginNeedsUpdate значение true
98 Ветка препроцессора — #if WITH_EDITOR
99   Если (OverrideScreenSize.IsSet() && !OverrideScreenSize.GetValue().IsZero())
101     Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, OverrideScreenSize.GetValue())
103   Иначе
107     Объявляет — TSharedPtr<SViewport> GameViewport = FSlateApplication::Get().GetGameViewport();
108     Если (GameViewport.IsValid())
110       Объявляет — TSharedPtr<ISlateViewport> ViewportInterface = GameViewport->GetViewportInterface().Pin();
111       Если (ViewportInterface.IsValid())
113         Объявляет — const FIntPoint ViewportSize = ViewportInterface->GetSize();
114         Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, ViewportSize)
116       Иначе
118         Завершает вызов без значения
121     Иначе
123       Завершает вызов без значения
126   Ветка препроцессора — #else
128     Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, FDeprecateSlateVector2D())
131 Объявляет — TOptional<float> SafeZoneScale = GetGlobalSafeZoneScale();
132 Если (SafeZoneScale.IsSet())
134   Записывает в SafeMargin значение SafeMargin * GSafeZoneScale
137 Записывает в SafeMargin значение FMargin(bPadLeft ? SafeMargin.Left : 0.0f, bPadTop ? SafeMargin.Top : 0.0f, bPadRight ? SafeMargin.Right : 0.0f, bPadBottom ? SafeMargin.Bottom : 0.0f)
139 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
140 Записывает в bSafeMarginNeedsUpdate значение false
```

<a id="sym-1558066"></a>

## SSafeZone::SetSidesToPad

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 143 · function

```
void SSafeZone::SetSidesToPad(bool InPadLeft,bool InPadRight,bool InPadTop,bool InPadBottom)
```

AST · строки 143–151

```
145 Записывает в bPadLeft значение InPadLeft
146 Записывает в bPadRight значение InPadRight
147 Записывает в bPadTop значение InPadTop
148 Записывает в bPadBottom значение InPadBottom
150 Вызывает SetTitleSafe(bIsTitleSafe)
```

<a id="sym-1558067"></a>

## SSafeZone::SetOverrideScreenInformation

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 155 · function

```
void SSafeZone::SetOverrideScreenInformation(TOptional<FVector2D> InScreenSize,TOptional<float> InOverrideDpiScale)
```

AST · строки 155–160

```
157 Записывает в OverrideScreenSize значение InScreenSize
158 Записывает в OverrideDpiScale значение InOverrideDpiScale
159 Вызывает SetTitleSafe(bIsTitleSafe)
```

<a id="sym-1558068"></a>

## SSafeZone::DebugSafeAreaUpdated

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 162 · function

```
void SSafeZone::DebugSafeAreaUpdated(const FMargin & NewSafeZone,bool bShouldRecacheMetrics)
```

Передаёт управление UpdateSafeMargin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает UpdateSafeMargin()
```

<a id="sym-1558069"></a>

## SSafeZone::GetSafeMargin

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 169 · function

```
FMargin SSafeZone::GetSafeMargin(float InLayoutScale) const
```

AST · строки 169–178

```
171 Если (bSafeMarginNeedsUpdate)
173   Вызывает const_cast<SSafeZone*>(this)->UpdateSafeMargin()
176 Объявляет — const FMargin SlotPadding = Padding.Get() + (ComputeScaledSafeMargin(InLayoutScale) * SafeAreaScale);
177 Возвращает SlotPadding
```

<a id="sym-1558070"></a>

## SSafeZone::SetSafeAreaScale

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 180 · function

```
void SSafeZone::SetSafeAreaScale(FMargin InSafeAreaScale)
```

Выполняет присваивание SafeAreaScale из InSafeAreaScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в SafeAreaScale значение InSafeAreaScale
```

<a id="sym-1558071"></a>

## SSafeZone::ComputeScaledSafeMargin

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 185 · function

```
FMargin SSafeZone::ComputeScaledSafeMargin(float Scale) const
```

AST · строки 185–199

```
187 Ветка препроцессора — #if WITH_EDITOR
188   Объявляет — const float InvScale = OverrideDpiScale.IsSet() ? 1.0f / OverrideDpiScale.GetValue() : 1.0f / Scale;
189   Ветка препроцессора — #else
190     Объявляет — const float InvScale = 1.0f / Scale;
193 Объявляет — const FMargin ScaledSafeMargin( FMath::RoundToFloat(SafeMargin.Left * InvScale), FMath::RoundToFloat(SafeMargin.Top * InvScale), FMath::RoundToFloat(SafeMargin.Right * InvScale), FMath::RoundToFloat(SafeMargin.Bottom * InvScale));
198 Возвращает ScaledSafeMargin
```

<a id="sym-1558072"></a>

## SSafeZone::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 201 · function

```
void SSafeZone::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 201–218

```
203 Объявляет — const EVisibility& MyCurrentVisibility = this->GetVisibility();
204 Если ( ArrangedChildren.Accepts( MyCurrentVisibility ) )
206   Объявляет — const FMargin SlotPadding = GetSafeMargin(AllottedGeometry.Scale);
207   Объявляет — AlignmentArrangeResult XAlignmentResult = AlignChild<Orient_Horizontal>( AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding );
208   Объявляет — AlignmentArrangeResult YAlignmentResult = AlignChild<Orient_Vertical>( AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding );
210   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D( XAlignmentResult.Offset, YAlignmentResult.Offset ), FVector2D( XAlignmentResult.Size, YAlignmentResult.Size ) ) )
```

<a id="sym-1558073"></a>

## SSafeZone::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SSafeZone.cpp, строка 220 · function

```
FVector2D SSafeZone::ComputeDesiredSize(float LayoutScale) const
```

AST · строки 220–233

```
222 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
224 Если ( ChildVisibility != EVisibility::Collapsed )
226   Объявляет — const FMargin SlotPadding = GetSafeMargin(LayoutScale);
227   Объявляет — FVector2D BaseDesiredSize = SBox::ComputeDesiredSize(LayoutScale);
229   Возвращает BaseDesiredSize + SlotPadding.GetDesiredSize()
232 Возвращает FVector2D(0, 0)
```

<a id="sym-1558074"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 15 · function

```
SLATE_IMPLEMENT_WIDGET(SScaleBox)
```

Границы Ctags · строки 15–26

```
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "StretchDirection", StretchDirectionAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Prepass)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "UserSpecifiedScale", UserSpecifiedScaleAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Prepass)
20 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IgnoreInheritedScale", IgnoreInheritedScaleAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Prepass)
21 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Stretch", StretchAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Prepass) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SScaleBox&>(Widget).RefreshSafeZoneScale(); }))
```

<a id="sym-1558075"></a>

## SLATE_IMPLEMENT_WIDGET::__anonced553120102

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 23 · function

```
SLATE_IMPLEMENT_WIDGET::__anonced553120102(SWidget& Widget)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Вызывает static_cast<SScaleBox&>(Widget).RefreshSafeZoneScale()
```

<a id="sym-1558076"></a>

## SScaleBox::SScaleBox

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 28 · function

```
SScaleBox::SScaleBox()
```

AST · строки 28–36

```
29 Инициализирует — : StretchDirectionAttribute(*this, EStretchDirection::Both) , StretchAttribute(*this, EStretch::None) , UserSpecifiedScaleAttribute(*this, 1.0f) , IgnoreInheritedScaleAttribute(*this, false)
34 Вызывает SetCanTick(false)
35 Записывает в bCanSupportFocus значение false
```

<a id="sym-1558077"></a>

## SScaleBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 38 · function

```
void SScaleBox::Construct(const SScaleBox::FArguments & InArgs)
```

AST · строки 38–64

```
40 Записывает в bHasCustomPrepass значение true
41 Записывает в bHasRelativeLayoutScale значение true
43 Вызывает StretchAttribute.Assign(*this, InArgs._Stretch)
44 Вызывает StretchDirectionAttribute.Assign(*this, InArgs._StretchDirection)
45 Вызывает UserSpecifiedScaleAttribute.Assign(*this, InArgs._UserSpecifiedScale, 1.0f)
46 Вызывает IgnoreInheritedScaleAttribute.Assign(*this, InArgs._IgnoreInheritedScale, false)
48 Записывает в LastFinalOffset значение FVector2D(0, 0)
50 Операция — ChildSlot .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) [ InArgs._Content.Widget ]
57 Ветка препроцессора — #if WITH_EDITOR
58   Записывает в OverrideScreenSize значение InArgs._OverrideScreenSize
59   Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.AddSP(this, &SScaleBox::DebugSafeAreaUpdated)
62 Вызывает RefreshSafeZoneScale()
63 Записывает в OnSafeFrameChangedHandle значение FCoreDelegates::OnSafeFrameChangedEvent.AddSP(this, &SScaleBox::HandleSafeFrameChangedEvent)
```

<a id="sym-1558078"></a>

## SScaleBox::~SScaleBox

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 66 · function

```
SScaleBox::~SScaleBox()
```

Передаёт управление FCoreDelegates::OnSafeFrameChangedEvent.Remove с аргументами OnSafeFrameChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Remove(OnSafeFrameChangedHandle)
```

<a id="sym-1558079"></a>

## SScaleBox::CustomPrepass

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 71 · function

```
bool SScaleBox::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 71–131

```
73 Объявляет — SWidget& ChildSlotWidget = ChildSlot.GetWidget().Get();
76 Объявляет — const EVisibility ChildVisibility = ChildSlotWidget.GetVisibility();
77 Если (ChildVisibility == EVisibility::Collapsed)
79   Возвращает false
82 Объявляет — const bool bNeedsNormalizingPrepassOrLocalGeometry = DoesScaleRequireNormalizingPrepassOrLocalGeometry();
86 Если (bNeedsNormalizingPrepassOrLocalGeometry || !LastAllocatedArea.IsSet())
88   Вызывает ChildSlotWidget.MarkPrepassAsDirty()
89   Вызывает ChildSlotWidget.SlatePrepass(LayoutScaleMultiplier)
91   Записывает в NormalizedContentDesiredSize значение ChildSlotWidget.GetDesiredSize()
93 Иначе
95   Вызывает NormalizedContentDesiredSize.Reset()
98 Объявляет — TOptional<float> NewComputedContentScale;
100 Если (bNeedsNormalizingPrepassOrLocalGeometry)
102   Если (LastAllocatedArea.IsSet())
104     Записывает в NewComputedContentScale значение ComputeContentScale(LastPaintGeometry.GetValue())
107 Иначе
110   Объявляет — static const FGeometry NullGeometry;
111   Записывает в NewComputedContentScale значение ComputeContentScale(NullGeometry)
114 Если (bNeedsNormalizingPrepassOrLocalGeometry)
116   Вызывает ChildSlotWidget.Invalidate(EInvalidateWidgetReason::Prepass)
120 Если (NewComputedContentScale.IsSet())
122   Если (IgnoreInheritedScaleAttribute.Get() && LayoutScaleMultiplier != 0)
124     Записывает в NewComputedContentScale значение NewComputedContentScale.GetValue() / LayoutScaleMultiplier
128 Записывает в ComputedContentScale значение NewComputedContentScale
130 Возвращает true
```

<a id="sym-1558080"></a>

## SScaleBox::DoesScaleRequireNormalizingPrepassOrLocalGeometry

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 133 · function

```
bool SScaleBox::DoesScaleRequireNormalizingPrepassOrLocalGeometry() const
```

AST · строки 133–147

```
135 Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
136 Выбор ветви — switch (CurrentStretch)
138   Ветка EStretch::None
139   Ветка EStretch::Fill
140   Ветка EStretch::ScaleBySafeZone
141   Ветка EStretch::UserSpecified
142   Ветка EStretch::UserSpecifiedWithClipping
143     Возвращает false
144   Ветка default
145     Возвращает true
```

<a id="sym-1558081"></a>

## SScaleBox::IsDesiredSizeDependentOnAreaAndScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 149 · function

```
bool SScaleBox::IsDesiredSizeDependentOnAreaAndScale() const
```

AST · строки 149–160

```
151 Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
152 Выбор ветви — switch (CurrentStretch)
154   Ветка EStretch::ScaleToFitX
155   Ветка EStretch::ScaleToFitY
156     Возвращает true
157   Ветка default
158     Возвращает false
```

<a id="sym-1558082"></a>

## SScaleBox::ComputeContentScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 162 · function

```
float SScaleBox::ComputeContentScale(const FGeometry & PaintGeometry) const
```

AST · строки 162–224

```
164 Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
165 Объявляет — const EStretchDirection::Type CurrentStretchDirection = StretchDirectionAttribute.Get();
167 Выбор ветви — switch (CurrentStretch)
169   Ветка EStretch::ScaleBySafeZone
170     Возвращает SafeZoneScale
171   Ветка EStretch::UserSpecified
172   Ветка EStretch::UserSpecifiedWithClipping
173     Возвращает UserSpecifiedScaleAttribute.Get()
176 Объявляет — float FinalScale = 1;
178 Объявляет — const FVector2D ChildDesiredSize = ChildSlot.GetWidget()->GetDesiredSize();
180 Если (ChildDesiredSize.X != 0 && ChildDesiredSize.Y != 0)
182   Выбор ветви — switch (CurrentStretch)
184     Ветка EStretch::ScaleToFit
186       Записывает в FinalScale значение FMath::Min(PaintGeometry.GetLocalSize().X / ChildDesiredSize.X, PaintGeometry.GetLocalSize().Y / ChildDesiredSize.Y)
187       Выходит из ближайшего цикла или switch — break;
189     Ветка EStretch::ScaleToFitX
191       Записывает в FinalScale значение PaintGeometry.GetLocalSize().X / ChildDesiredSize.X
192       Выходит из ближайшего цикла или switch — break;
194     Ветка EStretch::ScaleToFitY
196       Записывает в FinalScale значение PaintGeometry.GetLocalSize().Y / ChildDesiredSize.Y
197       Выходит из ближайшего цикла или switch — break;
199     Ветка EStretch::Fill
201       Выходит из ближайшего цикла или switch — break;
203     Ветка EStretch::ScaleToFill
205       Записывает в FinalScale значение FMath::Max(PaintGeometry.GetLocalSize().X / ChildDesiredSize.X, PaintGeometry.GetLocalSize().Y / ChildDesiredSize.Y)
206       Выходит из ближайшего цикла или switch — break;
210   Выбор ветви — switch (CurrentStretchDirection)
212     Ветка EStretchDirection::DownOnly
213       Записывает в FinalScale значение FMath::Min(FinalScale, 1.0f)
214       Выходит из ближайшего цикла или switch — break;
215     Ветка EStretchDirection::UpOnly
216       Записывает в FinalScale значение FMath::Max(FinalScale, 1.0f)
217       Выходит из ближайшего цикла или switch — break;
218     Ветка EStretchDirection::Both
219       Выходит из ближайшего цикла или switch — break;
223 Возвращает FinalScale
```

<a id="sym-1558083"></a>

## SScaleBox::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 226 · function

```
void SScaleBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 226–289

```
228 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
229 Если (ArrangedChildren.Accepts(ChildVisibility))
231   Объявляет — const FVector2D AreaSize = AllottedGeometry.GetLocalSize();
233   Объявляет — const FVector2D CurrentWidgetDesiredSize = ChildSlot.GetWidget()->GetDesiredSize();
234   Объявляет — FVector2D SlotWidgetDesiredSize = CurrentWidgetDesiredSize;
236   Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
237   Объявляет — const EStretchDirection::Type CurrentStretchDirection = StretchDirectionAttribute.Get();
239   Если (CurrentStretch == EStretch::Fill)
241     Записывает в SlotWidgetDesiredSize значение AreaSize
248   Объявляет — const float TempComputedContentScale = ComputedContentScale.IsSet() ? ComputedContentScale.GetValue() : ComputeContentScale(AllottedGeometry);
250   Записывает в LastFinalOffset значение FVector2D(0, 0)
251   Объявляет — float FinalScale = TempComputedContentScale;
253   Если (FMath::IsNearlyZero(FinalScale))
255     Завершает вызов без значения
259   Если (CurrentStretch != EStretch::Fill)
261     Объявляет — const FMargin SlotPadding(ChildSlot.GetPadding());
262     Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AreaSize.X, ChildSlot, SlotPadding, FinalScale, false);
263     Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AreaSize.Y, ChildSlot, SlotPadding, FinalScale, false);
265     Записывает в LastFinalOffset значение FVector2D(XResult.Offset, YResult.Offset) / FinalScale
269     Если (ChildSlot.GetHorizontalAlignment() == HAlign_Fill)
271       Записывает в SlotWidgetDesiredSize.X значение AreaSize.X / FinalScale
276     Если (ChildSlot.GetVerticalAlignment() == VAlign_Fill)
278       Записывает в SlotWidgetDesiredSize.Y значение AreaSize.Y / FinalScale
282   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), LastFinalOffset, SlotWidgetDesiredSize, FinalScale ))
```

<a id="sym-1558084"></a>

## SScaleBox::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 291 · function

```
int32 SScaleBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 291–338

```
294 Если (!LastAllocatedArea.IsSet() || !AllottedGeometry.GetLocalSize().Equals(LastAllocatedArea.GetValue()))
296   Записывает в LastAllocatedArea значение AllottedGeometry.GetLocalSize()
297   Записывает в LastPaintGeometry значение AllottedGeometry
299   Если (DoesScaleRequireNormalizingPrepassOrLocalGeometry())
301     Вызывает const_cast<SScaleBox*>(this)->Invalidate(EInvalidateWidgetReason::Prepass)
305 Объявляет — bool bClippingNeeded = false;
307 Если (GetClipping() == EWidgetClipping::Inherit)
309   Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
312   Выбор ветви — switch (CurrentStretch)
314     Ветка EStretch::ScaleToFitX
315     Ветка EStretch::ScaleToFitY
316     Ветка EStretch::ScaleToFill
317     Ветка EStretch::UserSpecifiedWithClipping
318       Записывает в bClippingNeeded значение true
319       Выходит из ближайшего цикла или switch — break;
323 Если (bClippingNeeded)
325   Вызывает OutDrawElements.PushClip(FSlateClippingZone(AllottedGeometry))
326   Объявляет — FGeometry HitTestGeometry = AllottedGeometry;
327   Вызывает HitTestGeometry.AppendTransform(FSlateLayoutTransform(Args.GetWindowToDesktopTransform()))
330 Объявляет — int32 MaxLayerId = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
332 Если (bClippingNeeded)
334   Вызывает OutDrawElements.PopClip()
337 Возвращает MaxLayerId
```

<a id="sym-1558085"></a>

## SScaleBox::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 340 · function

```
void SScaleBox::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 340–346

```
342 Операция — ChildSlot [ InContent ]
```

<a id="sym-1558086"></a>

## SScaleBox::SetHAlign

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 348 · function

```
void SScaleBox::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-1558087"></a>

## SScaleBox::SetVAlign

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 353 · function

```
void SScaleBox::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-1558088"></a>

## SScaleBox::SetStretchDirection

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 358 · function

```
void SScaleBox::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

Передаёт управление StretchDirectionAttribute.Set с аргументами *this, InStretchDirection. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает StretchDirectionAttribute.Set(*this, InStretchDirection)
```

<a id="sym-1558089"></a>

## SScaleBox::SetStretch

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 363 · function

```
void SScaleBox::SetStretch(EStretch::Type InStretch)
```

Передаёт управление StretchAttribute.Set с аргументами *this, InStretch. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает StretchAttribute.Set(*this, InStretch)
```

<a id="sym-1558090"></a>

## SScaleBox::SetUserSpecifiedScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 368 · function

```
void SScaleBox::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

Передаёт управление UserSpecifiedScaleAttribute.Set с аргументами *this, InUserSpecifiedScale. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает UserSpecifiedScaleAttribute.Set(*this, InUserSpecifiedScale)
```

<a id="sym-1558091"></a>

## SScaleBox::SetIgnoreInheritedScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 373 · function

```
void SScaleBox::SetIgnoreInheritedScale(bool InIgnoreInheritedScale)
```

Передаёт управление IgnoreInheritedScaleAttribute.Set с аргументами *this, InIgnoreInheritedScale. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает IgnoreInheritedScaleAttribute.Set(*this, InIgnoreInheritedScale)
```

<a id="sym-1558092"></a>

## SScaleBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 378 · function

```
FVector2D SScaleBox::ComputeDesiredSize(float InScale) const
```

AST · строки 378–421

```
380 Если (DoesScaleRequireNormalizingPrepassOrLocalGeometry())
382   Если (NormalizedContentDesiredSize.IsSet())
384     Объявляет — FVector2D ContentDesiredSizeValue = NormalizedContentDesiredSize.GetValue();
386     Если (IsDesiredSizeDependentOnAreaAndScale())
391       Если (ComputedContentScale.IsSet() && ComputedContentScale.GetValue() != 0)
393         Объявляет — const EStretch::Type CurrentStretch = StretchAttribute.Get();
395         Выбор ветви — switch (CurrentStretch)
397           Ветка EStretch::ScaleToFitX
398             Записывает в ContentDesiredSizeValue.Y значение ContentDesiredSizeValue.Y * ComputedContentScale.GetValue()
399             Выходит из ближайшего цикла или switch — break;
400           Ветка EStretch::ScaleToFitY
401             Записывает в ContentDesiredSizeValue.X значение ContentDesiredSizeValue.X * ComputedContentScale.GetValue()
402             Выходит из ближайшего цикла или switch — break;
409     Возвращает ContentDesiredSizeValue
415 Иначе
415   Если (ComputedContentScale.IsSet())
417     Возвращает SCompoundWidget::ComputeDesiredSize(InScale) * ComputedContentScale.GetValue()
420 Возвращает SCompoundWidget::ComputeDesiredSize(InScale)
```

<a id="sym-1558093"></a>

## SScaleBox::GetRelativeLayoutScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 423 · function

```
float SScaleBox::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

AST · строки 423–426

```
425 Возвращает ComputedContentScale.IsSet() ? ComputedContentScale.GetValue() : 1.0f
```

<a id="sym-1558094"></a>

## SScaleBox::RefreshSafeZoneScale

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 428 · function

```
void SScaleBox::RefreshSafeZoneScale()
```

AST с фрагментами · строки 428–467

```
430 Объявляет — float ScaleDownBy = 0.f;
431 Объявляет — FMargin SafeMargin(0, 0, 0, 0);
432 Объявляет — FVector2D ScaleBy(1, 1);
434 Ветка препроцессора — #if WITH_EDITOR
435   Если (OverrideScreenSize.IsSet() && !OverrideScreenSize.GetValue().IsZero())
437     Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, OverrideScreenSize.GetValue())
438     Записывает в ScaleBy значение OverrideScreenSize.GetValue()
440   Фрагмент с неоднозначным синтаксисом — else
443 Если (StretchAttribute.Get() == EStretch::ScaleBySafeZone)
445   Объявляет — TSharedPtr<SViewport> GameViewport = FSlateApplication::Get().GetGameViewport();
446   Если (GameViewport.IsValid())
448     Объявляет — TSharedPtr<ISlateViewport> ViewportInterface = GameViewport->GetViewportInterface().Pin();
449     Если (ViewportInterface.IsValid())
451       Объявляет — const FIntPoint ViewportSize = ViewportInterface->GetSize();
453       Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, ViewportSize)
454       Записывает в ScaleBy значение ViewportSize
460 Объявляет — const float SafeZoneScaleX = FMath::Max(SafeMargin.Left, SafeMargin.Right)/ (float)ScaleBy.X;
461 Объявляет — const float SafeZoneScaleY = FMath::Max(SafeMargin.Top, SafeMargin.Bottom) / (float)ScaleBy.Y;
464 Записывает в ScaleDownBy значение FMath::Max(SafeZoneScaleX, SafeZoneScaleY)
466 Записывает в SafeZoneScale значение 1.f - ScaleDownBy
```

<a id="sym-1558095"></a>

## SScaleBox::HandleSafeFrameChangedEvent

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 469 · function

```
void SScaleBox::HandleSafeFrameChangedEvent()
```

AST · строки 469–473

```
471 Вызывает RefreshSafeZoneScale()
472 Вызывает Invalidate(EInvalidateWidgetReason::Prepass)
```

<a id="sym-1558096"></a>

## SScaleBox::DebugSafeAreaUpdated

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 477 · function

```
void SScaleBox::DebugSafeAreaUpdated(const FMargin & NewSafeZone,bool bShouldRecacheMetrics)
```

Передаёт управление HandleSafeFrameChangedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает HandleSafeFrameChangedEvent()
```

<a id="sym-1558097"></a>

## SScaleBox::SetOverrideScreenInformation

Source/Runtime/Slate/Private/Widgets/Layout/SScaleBox.cpp, строка 482 · function

```
void SScaleBox::SetOverrideScreenInformation(TOptional<FVector2D> InScreenSize)
```

AST · строки 482–486

```
484 Записывает в OverrideScreenSize значение InScreenSize
485 Вызывает HandleSafeFrameChangedEvent()
```

<a id="sym-1558098"></a>

## SScissorRectBox::SScissorRectBox

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 14 · function

```
SScissorRectBox::SScissorRectBox()
```

AST · строки 14–18

```
15 Инициализирует — :ChildSlot(this)
16 Пустое тело функции.
```

<a id="sym-1558099"></a>

## SScissorRectBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 20 · function

```
void SScissorRectBox::Construct(const FArguments & InArgs)
```

AST · строки 20–28

```
22 Вызывает SetCanTick(false)
24 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1558100"></a>

## SScissorRectBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 30 · function

```
FVector2D SScissorRectBox::ComputeDesiredSize(float) const
```

AST · строки 30–40

```
32 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
34 Если (ChildVisibility != EVisibility::Collapsed)
36   Возвращает ChildSlot.GetWidget()->GetDesiredSize()
39 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558101"></a>

## SScissorRectBox::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 42 · function

```
void SScissorRectBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 42–46

```
45 Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ChildSlot.GetWidget(), AllottedGeometry.GetLocalSize(), FSlateLayoutTransform()))
```

<a id="sym-1558102"></a>

## SScissorRectBox::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 48 · function

```
FChildren * SScissorRectBox::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 48–51

```
50 Возвращает &ChildSlot
```

<a id="sym-1558103"></a>

## SScissorRectBox::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 53 · function

```
int32 SScissorRectBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 53–71

```
56 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
57 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
60 Если ( ArrangedChildren.Num() > 0 )
62   Вызывает check( ArrangedChildren.Num() == 1 )
63   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
65   Объявляет — int32 Result = TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) );
67   Возвращает Result
70 Возвращает LayerId
```

<a id="sym-1558104"></a>

## SScissorRectBox::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SScissorRectBox.cpp, строка 73 · function

```
void SScissorRectBox::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 73–79

```
75 Операция — ChildSlot [ InContent ]
```

<a id="sym-1558105"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 11 · function

```
SLATE_IMPLEMENT_WIDGET(SScrollBar)
```

Границы Ctags · строки 11–16

```
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, UserVisibilityAttribute, EInvalidateWidgetReason::Visibility) .AffectVisibility()
```

<a id="sym-1558106"></a>

## SScrollBar::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 18 · function

```
void SScrollBar::Construct(const FArguments & InArgs)
```

AST · строки 18–109

```
20 Вызывает SetCanTick(false)
22 Записывает в OnUserScrolled значение InArgs._OnUserScrolled
23 Записывает в OnScrollBarVisibilityChanged значение InArgs._OnScrollBarVisibilityChanged
24 Записывает в Orientation значение InArgs._Orientation
25 Записывает в DragFocusCause значение InArgs._DragFocusCause
26 Вызывает SetUserVisibility(InArgs._Visibility)
28 Вызывает check(InArgs._Style)
30 Записывает в bIsThicknessAttrSet значение InArgs._Thickness.IsSet()
31 Объявляет — const TAttribute<FVector2D> Thickness = InArgs._Thickness.IsSet() ? InArgs._Thickness : FVector2D(InArgs._Style->Thickness);
33 Объявляет — EHorizontalAlignment HorizontalAlignment = Orientation == Orient_Vertical ? HAlign_Center : HAlign_Fill;
34 Объявляет — EVerticalAlignment VerticalAlignment = Orientation == Orient_Vertical ? VAlign_Fill : VAlign_Center;
36 Записывает в bHideWhenNotInUse значение InArgs._HideWhenNotInUse
37 Записывает в bPreventThrottling значение InArgs._PreventThrottling
38 Записывает в ScrollbarDisabledVisibility значение InArgs._ScrollbarDisabledVisibility
39 Записывает в bIsScrolling значение false
40 Записывает в LastInteractionTime значение 0
42 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .Padding(InArgs._Padding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(BackgroundBorder, SBorder) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .Padding(0.f) [ SAssignNew(Track, SScrollBarTrack) .Orientation(InArgs._Orientation) .TopSlot() [ SNew(SBox) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ SAssignNew(TopImage, SImage) .ColorAndOpacity(TAttribute<FSlateColor>(SharedThis(this), &SScrollBar::GetTrackOpacity)) ] ] .ThumbSlot() [ SAssignNew(DragThumb, SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(TAttribute<const FSlateBrush*>(SharedThis(this), &SScrollBar::GetDragThumbImage)) .BorderBackgroundColor_Lambda([WeakThis = AsWeak()]() { if (const TSharedPtr<SWidget> This = WeakThis.Pin()) { return FSlateColor(StaticCastSharedPtr<SScrollBar>(This)->GetThumbOpacity()); } return FSlateColor(); }) .Padding(0.f) [ SAssignNew(ThicknessSpacer, SSpacer) .Size(Thickness) ] ] .BottomSlot() [ SNew(SBox) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ SAssignNew(BottomImage, SImage) .ColorAndOpacity(TAttribute<FSlateColor>(SharedThis(this), &SScrollBar::GetTrackOpacity)) ] ] ] ] ] )
103 Вызывает SetStyle(InArgs._Style)
105 Вызывает SetEnabled(TAttribute<bool>( Track.ToSharedRef(), &SScrollBarTrack::IsNeeded ))
106 Вызывает SetVisibility(TAttribute<EVisibility>(SharedThis(this), &SScrollBar::ShouldBeVisible))
107 Вызывает SetScrollBarAlwaysVisible(InArgs._AlwaysShowScrollbar)
108 Записывает в bAlwaysShowScrollbarTrack значение InArgs._AlwaysShowScrollbarTrack
```

<a id="sym-1558107"></a>

## SScrollBar::Construct::__anonca095ce50102

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 75 · function

```
SScrollBar::Construct::__anonca095ce50102()
```

Лямбда AST · строки 75–81

```
74 Захват лямбды — [WeakThis = AsWeak()]
76 Если (const TSharedPtr<SWidget> This = WeakThis.Pin())
78   Возвращает FSlateColor(StaticCastSharedPtr<SScrollBar>(This)->GetThumbOpacity())
80 Возвращает FSlateColor()
```

<a id="sym-1558108"></a>

## SScrollBar::SetOnUserScrolled

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 111 · function

```
void SScrollBar::SetOnUserScrolled(const FOnUserScrolled & InHandler)
```

Выполняет присваивание OnUserScrolled из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в OnUserScrolled значение InHandler
```

<a id="sym-1558109"></a>

## SScrollBar::SetOnScrollBarVisibilityChanged

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 116 · function

```
void SScrollBar::SetOnScrollBarVisibilityChanged(const FOnScrollBarVisibilityChanged & InHandler)
```

Выполняет присваивание OnScrollBarVisibilityChanged из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в OnScrollBarVisibilityChanged значение InHandler
```

<a id="sym-1558110"></a>

## SScrollBar::SetState

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 121 · function

```
void SScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction,bool bCallOnUserScrolled)
```

AST · строки 121–135

```
123 Если ( Track->DistanceFromTop() != InOffsetFraction || Track->GetThumbSizeFraction() != InThumbSizeFraction )
127   Вызывает Track->SetSizes(InOffsetFraction, InThumbSizeFraction)
129   Записывает в LastInteractionTime значение FSlateApplication::Get().GetCurrentTime()
130   Если (bCallOnUserScrolled)
132     Вызывает OnUserScrolled.ExecuteIfBound(InOffsetFraction)
```

<a id="sym-1558111"></a>

## SScrollBar::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 137 · function

```
FReply SScrollBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 137–182

```
139 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && IsNeeded())
141   Объявляет — FGeometry ThumbGeometry = FindChildGeometry(MyGeometry, DragThumb.ToSharedRef());
143   Если (DragThumb->IsDirectlyHovered())
146     Если ( Orientation == Orient_Horizontal )
148       Записывает в DragGrabOffset значение ThumbGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).X
150     Иначе
152       Записывает в DragGrabOffset значение ThumbGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).Y
155     Записывает в bDraggingThumb значение true
157   Иначе
157     Если (OnUserScrolled.IsBound())
160       Записывает в DragGrabOffset значение Orientation == Orient_Horizontal ? (ThumbGeometry.GetLocalSize().X * 0.5f) : (ThumbGeometry.GetLocalSize().Y * 0.5f)
161       Записывает в bDraggingThumb значение true
163       Вызывает ExecuteOnUserScrolled( MyGeometry, MouseEvent )
167 Если ( bDraggingThumb )
169   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), DragFocusCause);
171   Если (bPreventThrottling)
173     Вызывает ReturnReply.PreventThrottling()
176   Возвращает ReturnReply
178 Иначе
180   Возвращает FReply::Unhandled()
```

<a id="sym-1558112"></a>

## SScrollBar::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 184 · function

```
FReply SScrollBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 184–195

```
186 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
188   Записывает в bDraggingThumb значение false
189   Возвращает FReply::Handled().ReleaseMouseCapture()
191 Иначе
193   Возвращает FReply::Unhandled()
```

<a id="sym-1558113"></a>

## SScrollBar::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 197 · function

```
FReply SScrollBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 197–212

```
199 Если ( this->HasMouseCapture() )
201   Если (!MouseEvent.GetCursorDelta().IsZero())
203     Если (OnUserScrolled.IsBound())
205       Вызывает ExecuteOnUserScrolled(MyGeometry, MouseEvent)
207     Возвращает FReply::Handled()
211 Возвращает FReply::Unhandled()
```

<a id="sym-1558114"></a>

## SScrollBar::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 214 · function

```
void SScrollBar::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 214–218

```
216 Вызывает SBorder::OnMouseEnter(MyGeometry, MouseEvent)
217 Записывает в LastInteractionTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1558115"></a>

## SScrollBar::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 220 · function

```
void SScrollBar::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 220–224

```
222 Вызывает SBorder::OnMouseLeave(MouseEvent)
223 Записывает в LastInteractionTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1558116"></a>

## SScrollBar::ExecuteOnUserScrolled

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 226 · function

```
void SScrollBar::ExecuteOnUserScrolled(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 226–235

```
228 Объявляет — const int32 AxisId = (Orientation == Orient_Horizontal) ? 0 : 1;
229 Объявляет — const FGeometry TrackGeometry = FindChildGeometry( MyGeometry, Track.ToSharedRef() );
230 Объявляет — const float UnclampedOffsetInTrack = TrackGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() )[ AxisId ] - DragGrabOffset;
231 Объявляет — const float TrackSizeBiasedByMinThumbSize = TrackGeometry.GetLocalSize()[ AxisId ] - Track->GetMinThumbSize();
232 Объявляет — const float ThumbOffsetInTrack = FMath::Clamp( UnclampedOffsetInTrack, 0.0f, TrackSizeBiasedByMinThumbSize );
233 Объявляет — const float ThumbOffset = ThumbOffsetInTrack / TrackSizeBiasedByMinThumbSize;
234 Вызывает OnUserScrolled.ExecuteIfBound( ThumbOffset )
```

<a id="sym-1558117"></a>

## SScrollBar::IsNeeded

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 237 · function

```
bool SScrollBar::IsNeeded() const
```

Возвращает результат Track->IsNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Track->IsNeeded()
```

<a id="sym-1558118"></a>

## SScrollBar::DistanceFromTop

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 242 · function

```
float SScrollBar::DistanceFromTop() const
```

Возвращает результат Track->DistanceFromTop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает Track->DistanceFromTop()
```

<a id="sym-1558119"></a>

## SScrollBar::DistanceFromBottom

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 247 · function

```
float SScrollBar::DistanceFromBottom() const
```

Возвращает результат Track->DistanceFromBottom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Track->DistanceFromBottom()
```

<a id="sym-1558120"></a>

## SScrollBar::ThumbSizeFraction

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 252 · function

```
float SScrollBar::ThumbSizeFraction() const
```

Возвращает результат Track->GetThumbSizeFraction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает Track->GetThumbSizeFraction()
```

<a id="sym-1558121"></a>

## SScrollBar::SScrollBar

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 257 · function

```
SScrollBar::SScrollBar()
```

AST · строки 257–262

```
258 Инициализирует — : bDraggingThumb(false) , DragGrabOffset( 0.0f ) , UserVisibilityAttribute(*this)
261 Пустое тело функции.
```

<a id="sym-1558122"></a>

## SScrollBar::~SScrollBar

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 264 · prototype

```
SScrollBar::~SScrollBar()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558123"></a>

## SScrollBar::GetTrackOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 266 · function

```
FSlateColor SScrollBar::GetTrackOpacity() const
```

AST · строки 266–280

```
268 Если (bDraggingThumb || IsHovered())
270   Возвращает FLinearColor(1,1,1,1)
272 Иначе
272   Если ((bAlwaysShowScrollbarTrack && Track->GetThumbSizeFraction() > KINDA_SMALL_NUMBER) || AlwaysShowScrollbar())
274     Возвращает FLinearColor(1, 1, 1, 0.5f)
276   Иначе
278     Возвращает FLinearColor(1,1,1,0)
```

<a id="sym-1558124"></a>

## SScrollBar::GetThumbOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 282 · function

```
FLinearColor SScrollBar::GetThumbOpacity() const
```

AST · строки 282–306

```
284 Если (Track->GetThumbSizeFraction() <= 0.0f)
286   Возвращает FLinearColor(1, 1, 1, 0)
288 Иначе
288   Если ( bDraggingThumb || IsHovered() )
290     Возвращает FLinearColor(1,1,1,1)
292   Иначе
294     Если ( bHideWhenNotInUse && !bAlwaysShowScrollbar )
296       Объявляет — const double LastInteractionDelta = bIsScrolling ? 0 : ( FSlateApplication::Get().GetCurrentTime() - LastInteractionTime );
298       Объявляет — float ThumbOpacity = FMath::Lerp(1.0f, 0.0f, FMath::Clamp((float)( ( LastInteractionDelta - 0.2 ) / 0.2 ), 0.0f, 1.0f));
299       Возвращает FLinearColor(1, 1, 1, ThumbOpacity)
301     Иначе
303       Возвращает FLinearColor(1, 1, 1, 0.75f)
```

<a id="sym-1558125"></a>

## SScrollBar::BeginScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 308 · function

```
void SScrollBar::BeginScrolling()
```

Выполняет присваивание bIsScrolling из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в bIsScrolling значение true
```

<a id="sym-1558126"></a>

## SScrollBar::EndScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 313 · function

```
void SScrollBar::EndScrolling()
```

AST · строки 313–317

```
315 Записывает в bIsScrolling значение false
316 Записывает в LastInteractionTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1558127"></a>

## SScrollBar::GetDragThumbImage

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 319 · function

```
const FSlateBrush * SScrollBar::GetDragThumbImage() const
```

AST · строки 319–333

```
321 Если ( bDraggingThumb )
323   Возвращает DraggedThumbImage
325 Иначе
325   Если (IsHovered())
327     Возвращает HoveredThumbImage
329   Иначе
331     Возвращает NormalThumbImage
```

<a id="sym-1558128"></a>

## SScrollBar::ShouldBeVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 335 · function

```
EVisibility SScrollBar::ShouldBeVisible() const
```

AST · строки 335–355

```
337 Объявляет — const EVisibility CurrentVisibility = GetVisibility();
338 Объявляет — EVisibility NewVisibility = ScrollbarDisabledVisibility;
340 Если ( bAlwaysShowScrollbar || this->HasMouseCapture() )
342   Записывает в NewVisibility значение EVisibility::Visible
344 Иначе
344   Если ( Track->IsNeeded() )
346     Записывает в NewVisibility значение UserVisibilityAttribute.Get()
349 Если (NewVisibility != CurrentVisibility)
351   Вызывает OnScrollBarVisibilityChanged.ExecuteIfBound(NewVisibility)
354 Возвращает NewVisibility
```

<a id="sym-1558129"></a>

## SScrollBar::IsScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 357 · function

```
bool SScrollBar::IsScrolling() const
```

AST · строки 357–360

```
359 Возвращает bDraggingThumb
```

<a id="sym-1558130"></a>

## SScrollBar::GetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 362 · function

```
EOrientation SScrollBar::GetOrientation() const
```

AST · строки 362–365

```
364 Возвращает Orientation
```

<a id="sym-1558131"></a>

## SScrollBar::SetStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 367 · function

```
void SScrollBar::SetStyle(const FScrollBarStyle * InStyle)
```

AST · строки 367–405

```
369 Записывает в Style значение InStyle
371 Если (Style == nullptr)
373   Объявляет — FArguments Defaults;
374   Записывает в Style значение Defaults._Style
377 Вызывает check(Style)
379 Записывает в NormalThumbImage значение &Style->NormalThumbImage
380 Записывает в HoveredThumbImage значение &Style->HoveredThumbImage
381 Записывает в DraggedThumbImage значение &Style->DraggedThumbImage
383 Если (Orientation == Orient_Vertical)
385   Записывает в BackgroundBrush значение &Style->VerticalBackgroundImage
386   Записывает в TopBrush значение &Style->VerticalTopSlotImage
387   Записывает в BottomBrush значение &Style->VerticalBottomSlotImage
389 Иначе
391   Записывает в BackgroundBrush значение &Style->HorizontalBackgroundImage
392   Записывает в TopBrush значение &Style->HorizontalTopSlotImage
393   Записывает в BottomBrush значение &Style->HorizontalBottomSlotImage
395 Вызывает BackgroundBorder->SetBorderImage(BackgroundBrush)
396 Вызывает TopImage->SetImage(TopBrush)
397 Вызывает BottomImage->SetImage(BottomBrush)
399 Если (!bIsThicknessAttrSet)
401   Вызывает ThicknessSpacer->SetSize(FVector2D(Style->Thickness))
404 Вызывает InvalidateStyle()
```

<a id="sym-1558132"></a>

## SScrollBar::InvalidateStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 407 · function

```
void SScrollBar::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558133"></a>

## SScrollBar::SetUserVisibility

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 412 · function

```
void SScrollBar::SetUserVisibility(TAttribute<EVisibility> InUserVisibility)
```

AST · строки 412–415

```
414 Вызывает UserVisibilityAttribute.Assign(*this, MoveTemp(InUserVisibility))
```

<a id="sym-1558134"></a>

## SScrollBar::SetDragFocusCause

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 417 · function

```
void SScrollBar::SetDragFocusCause(EFocusCause InDragFocusCause)
```

Выполняет присваивание DragFocusCause из InDragFocusCause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 417–420

```
419 Записывает в DragFocusCause значение InDragFocusCause
```

<a id="sym-1558135"></a>

## SScrollBar::SetThickness

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 422 · function

```
void SScrollBar::SetThickness(TAttribute<FVector2D> InThickness)
```

AST · строки 422–434

```
424 Если (InThickness.IsSet())
426   Записывает в bIsThicknessAttrSet значение true
427   Вызывает ThicknessSpacer->SetSize( MoveTemp(InThickness) )
429 Иначе
431   Записывает в bIsThicknessAttrSet значение false
432   Вызывает ThicknessSpacer->SetSize(FVector2D(Style->Thickness))
```

<a id="sym-1558136"></a>

## SScrollBar::SetScrollBarAlwaysVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 436 · function

```
void SScrollBar::SetScrollBarAlwaysVisible(bool InAlwaysVisible)
```

AST · строки 436–441

```
438 Записывает в bAlwaysShowScrollbar значение InAlwaysVisible
440 Вызывает Track->SetIsAlwaysVisible(InAlwaysVisible)
```

<a id="sym-1558137"></a>

## SScrollBar::SetScrollBarTrackAlwaysVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 443 · function

```
void SScrollBar::SetScrollBarTrackAlwaysVisible(bool InAlwaysVisible)
```

Выполняет присваивание bAlwaysShowScrollbarTrack из InAlwaysVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–446

```
445 Записывает в bAlwaysShowScrollbarTrack значение InAlwaysVisible
```

<a id="sym-1558138"></a>

## SScrollBar::SetScrollbarDisabledVisibility

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 448 · function

```
void SScrollBar::SetScrollbarDisabledVisibility(EVisibility InVisibility)
```

Выполняет присваивание ScrollbarDisabledVisibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–451

```
450 Записывает в ScrollbarDisabledVisibility значение InVisibility
```

<a id="sym-1558139"></a>

## SScrollBar::AlwaysShowScrollbar

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBar.cpp, строка 453 · function

```
bool SScrollBar::AlwaysShowScrollbar() const
```

AST · строки 453–456

```
455 Возвращает bAlwaysShowScrollbar
```

<a id="sym-1558140"></a>

## SScrollBarTrack::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 9 · function

```
void SScrollBarTrack::Construct(const FArguments & InArgs)
```

AST · строки 9–44

```
11 Записывает в OffsetFraction значение 0
12 Записывает в ThumbSizeFraction значение 1.0
13 Записывает в MinThumbSize значение 35
14 Записывает в Orientation значение InArgs._Orientation
17 Операция — static_assert(NUM_SCROLLBAR_SLOTS == 3, "SScrollBarTrack::FSlot numbers changed");
19 Операция — static_assert(TOP_SLOT_INDEX == 0, "SScrollBarTrack::FSlot order has changed");
20 Вызывает Children.AddSlot(MoveTemp(FSlot::FSlotArguments(MakeUnique<FSlot>())[InArgs._TopSlot.Widget]))
22 Операция — static_assert(BOTTOM_SLOT_INDEX == 1, "SScrollBarTrack::FSlot order has changed");
23 Вызывает Children.AddSlot(MoveTemp(FSlot::FSlotArguments(MakeUnique<FSlot>()) [ SNew(SOverlay) // We need a parent widget to control the visibility + SOverlay::Slot() [ InArgs._BottomSlot.Widget ] ]))
32 Операция — static_assert(THUMB_SLOT_INDEX == 2, "SScrollBarTrack::FSlot order has changed");
33 Вызывает Children.AddSlot(MoveTemp(FSlot::FSlotArguments(MakeUnique<FSlot>()) [ SNew(SOverlay) // We need a parent widget to control the visibility + SOverlay::Slot() [ InArgs._ThumbSlot.Widget ] ]))
43 Вызывает InvalidateIsNeeded(!IsNeeded())
```

<a id="sym-1558141"></a>

## SScrollBarTrack::GetTrackSizeInfo

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 46 · function

```
SScrollBarTrack::FTrackSizeInfo SScrollBarTrack::GetTrackSizeInfo(const FGeometry & InTrackGeometry) const
```

AST · строки 46–50

```
48 Объявляет — const float CurrentMinThumbSize = ThumbSizeFraction <= 0.0f ? 0.0f : MinThumbSize;
49 Возвращает FTrackSizeInfo(InTrackGeometry, Orientation, CurrentMinThumbSize, this->ThumbSizeFraction, this->OffsetFraction)
```

<a id="sym-1558142"></a>

## SScrollBarTrack::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 52 · function

```
void SScrollBarTrack::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 52–105

```
54 Объявляет — const float Width = AllottedGeometry.Size.X;
55 Объявляет — const float Height = AllottedGeometry.Size.Y;
58 Если (IsNeeded())
60   Объявляет — FTrackSizeInfo TrackSizeInfo = this->GetTrackSizeInfo(AllottedGeometry);
63   Объявляет — FVector2D ChildSize = (Orientation == Orient_Horizontal) ? FVector2D(TrackSizeInfo.ThumbStart, Height) : FVector2D(Width, TrackSizeInfo.ThumbStart);
67   Объявляет — FVector2D ChildPos(0, 0);
68   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Children[TOP_SLOT_INDEX].GetWidget(), ChildPos, ChildSize) )
73   Записывает в ChildPos значение (Orientation == Orient_Horizontal) ? FVector2D(TrackSizeInfo.GetThumbEnd(), 0) : FVector2D(0, TrackSizeInfo.GetThumbEnd())
77   Записывает в ChildSize значение (Orientation == Orient_Horizontal) ? FVector2D(AllottedGeometry.GetLocalSize().X - TrackSizeInfo.GetThumbEnd(), Height) : FVector2D(Width, AllottedGeometry.GetLocalSize().Y - TrackSizeInfo.GetThumbEnd())
81   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Children[BOTTOM_SLOT_INDEX].GetWidget(), ChildPos, ChildSize) )
86   Записывает в ChildPos значение (Orientation == Orient_Horizontal) ? FVector2D(TrackSizeInfo.ThumbStart, 0) : FVector2D(0, TrackSizeInfo.ThumbStart)
90   Записывает в ChildSize значение (Orientation == Orient_Horizontal) ? FVector2D(TrackSizeInfo.ThumbSize, Height) : FVector2D(Width, TrackSizeInfo.ThumbSize)
94   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Children[THUMB_SLOT_INDEX].GetWidget(), ChildPos, ChildSize) )
98 Иначе
101   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Children[TOP_SLOT_INDEX].GetWidget(), FVector2D(0, 0), FVector2D(Width, Height)) )
```

<a id="sym-1558143"></a>

## SScrollBarTrack::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 107 · function

```
FVector2D SScrollBarTrack::ComputeDesiredSize(float) const
```

AST · строки 107–119

```
109 Если (Orientation == Orient_Horizontal)
111   Объявляет — const float DesiredHeight = FMath::Max3(Children[0].GetWidget()->GetDesiredSize().Y, Children[1].GetWidget()->GetDesiredSize().Y, Children[2].GetWidget()->GetDesiredSize().Y);
112   Возвращает FVector2D(MinThumbSize, DesiredHeight)
114 Иначе
116   Объявляет — const float DesiredWidth = FMath::Max3(Children[0].GetWidget()->GetDesiredSize().X, Children[1].GetWidget()->GetDesiredSize().X, Children[2].GetWidget()->GetDesiredSize().X);
117   Возвращает FVector2D(DesiredWidth, MinThumbSize)
```

<a id="sym-1558144"></a>

## SScrollBarTrack::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 121 · function

```
FChildren * SScrollBarTrack::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 121–124

```
123 Возвращает &Children
```

<a id="sym-1558145"></a>

## SScrollBarTrack::SetSizes

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 126 · function

```
void SScrollBarTrack::SetSizes(float InThumbOffsetFraction,float InThumbSizeFraction)
```

AST · строки 126–146

```
129 Если (InThumbSizeFraction == 0.0f && !bIsAlwaysVisible)
131   Записывает в InThumbSizeFraction значение 1.0f
133 Иначе
133   Если (InThumbSizeFraction > 1.0f && bIsAlwaysVisible)
135     Записывает в InThumbSizeFraction значение 0.0f
138 Если (OffsetFraction != InThumbOffsetFraction || ThumbSizeFraction != InThumbSizeFraction)
140   Объявляет — const bool bWasNeeded = IsNeeded();
141   Записывает в OffsetFraction значение InThumbOffsetFraction
142   Записывает в ThumbSizeFraction значение InThumbSizeFraction
144   Вызывает InvalidateIsNeeded(bWasNeeded)
```

<a id="sym-1558146"></a>

## SScrollBarTrack::IsNeeded

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 148 · function

```
bool SScrollBarTrack::IsNeeded() const
```

AST · строки 148–153

```
152 Возвращает ThumbSizeFraction < (1.0f - KINDA_SMALL_NUMBER) || bIsAlwaysVisible
```

<a id="sym-1558147"></a>

## SScrollBarTrack::DistanceFromTop

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 155 · function

```
float SScrollBarTrack::DistanceFromTop() const
```

AST · строки 155–158

```
157 Возвращает OffsetFraction
```

<a id="sym-1558148"></a>

## SScrollBarTrack::DistanceFromBottom

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 160 · function

```
float SScrollBarTrack::DistanceFromBottom() const
```

AST · строки 160–163

```
162 Возвращает 1.0f - (OffsetFraction + ThumbSizeFraction)
```

<a id="sym-1558149"></a>

## SScrollBarTrack::GetMinThumbSize

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 165 · function

```
float SScrollBarTrack::GetMinThumbSize() const
```

AST · строки 165–168

```
167 Возвращает MinThumbSize
```

<a id="sym-1558150"></a>

## SScrollBarTrack::GetThumbSizeFraction

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 170 · function

```
float SScrollBarTrack::GetThumbSizeFraction() const
```

AST · строки 170–173

```
172 Возвращает ThumbSizeFraction
```

<a id="sym-1558151"></a>

## SScrollBarTrack::SetIsAlwaysVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 175 · function

```
void SScrollBarTrack::SetIsAlwaysVisible(bool InIsAlwaysVisible)
```

AST · строки 175–187

```
177 Если (bIsAlwaysVisible != InIsAlwaysVisible)
179   Объявляет — const bool bWasNeeded = IsNeeded();
180   Записывает в bIsAlwaysVisible значение InIsAlwaysVisible
183   Вызывает SetSizes(OffsetFraction, ThumbSizeFraction)
185   Вызывает InvalidateIsNeeded(bWasNeeded)
```

<a id="sym-1558152"></a>

## SScrollBarTrack::InvalidateIsNeeded

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBarTrack.cpp, строка 189 · function

```
void SScrollBarTrack::InvalidateIsNeeded(bool bWasNeeded)
```

AST · строки 189–198

```
191 Вызывает Invalidate(EInvalidateWidget::Layout)
192 Если (IsNeeded() != bWasNeeded)
194   Объявляет — const EVisibility NewVisibility = IsNeeded() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden;
195   Вызывает Children[BOTTOM_SLOT_INDEX].GetWidget()->SetVisibility(NewVisibility)
196   Вызывает Children[THUMB_SLOT_INDEX].GetWidget()->SetVisibility(NewVisibility)
```

<a id="sym-1558153"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SScrollBorder)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, BorderFadeDistanceAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 9–13

```
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BorderFadeDistanceAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1558154"></a>

## SScrollBorder::SScrollBorder

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 16 · function

```
SScrollBorder::SScrollBorder()
```

AST · строки 16–19

```
17 Инициализирует — : BorderFadeDistanceAttribute(*this, FVector2D(0.01f, 0.01f))
18 Пустое тело функции.
```

<a id="sym-1558155"></a>

## SScrollBorder::~SScrollBorder

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 21 · function

```
SScrollBorder::~SScrollBorder()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1558156"></a>

## SScrollBorder::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 25 · function

```
void SScrollBorder::Construct(const FArguments & InArgs,TSharedRef<IScrollableWidget> InScrollableWidget)
```

AST · строки 25–65

```
27 Вызывает check( InArgs._Style )
29 Вызывает SetBorderFadeDistance(InArgs._BorderFadeDistance)
30 Записывает в ScrollableWidget значение InScrollableWidget
32 Объявляет — TSharedRef<SOverlay> Overlay = SNew(SOverlay) + SOverlay::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ InArgs._Content.Widget ];
39 Операция — Overlay->AddSlot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) [ // Shadow: Hint to scroll up SNew( SImage ) .Visibility( EVisibility::HitTestInvisible ) .ColorAndOpacity( this, &SScrollBorder::GetTopBorderOpacity ) .Image( &InArgs._Style->TopShadowBrush ) ]
50 Операция — Overlay->AddSlot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Bottom ) [ // Shadow: a hint to scroll down SNew( SImage ) .Visibility( EVisibility::HitTestInvisible ) .ColorAndOpacity( this, &SScrollBorder::GetBottomBorderOpacity ) .Image( &InArgs._Style->BottomShadowBrush ) ]
61 Операция — ChildSlot [ Overlay ]
```

<a id="sym-1558157"></a>

## SScrollBorder::SetBorderFadeDistance

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 67 · function

```
void SScrollBorder::SetBorderFadeDistance(TAttribute<FVector2D> InBorderFadeDistance)
```

AST · строки 67–70

```
69 Вызывает BorderFadeDistanceAttribute.Assign(*this, MoveTemp(InBorderFadeDistance))
```

<a id="sym-1558158"></a>

## SScrollBorder::GetTopBorderOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 72 · function

```
FSlateColor SScrollBorder::GetTopBorderOpacity() const
```

AST · строки 72–85

```
74 Объявляет — float ShadowOpacity = 0;
76 Объявляет — TSharedPtr< IScrollableWidget > Scrollable = ScrollableWidget.Get().Pin();
77 Если ( Scrollable.IsValid() )
80   Объявляет — const float FadeDistance = FMath::Max(0.01f, BorderFadeDistanceAttribute.Get().Y);
81   Записывает в ShadowOpacity значение FMath::Clamp( Scrollable->GetScrollDistance().Y / FadeDistance, 0.0f, 1.0f )
84 Возвращает FLinearColor( 1.0f, 1.0f, 1.0f, ShadowOpacity )
```

<a id="sym-1558159"></a>

## SScrollBorder::GetBottomBorderOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBorder.cpp, строка 87 · function

```
FSlateColor SScrollBorder::GetBottomBorderOpacity() const
```

AST · строки 87–100

```
89 Объявляет — float ShadowOpacity = 0;
91 Объявляет — TSharedPtr< IScrollableWidget > Scrollable = ScrollableWidget.Get().Pin();
92 Если (Scrollable.IsValid())
95   Объявляет — const float FadeDistance = FMath::Max(0.01f, BorderFadeDistanceAttribute.Get().Y);
96   Записывает в ShadowOpacity значение FMath::Clamp( Scrollable->GetScrollDistanceRemaining().Y / FadeDistance, 0.0f, 1.0f )
99 Возвращает FLinearColor( 1.0f, 1.0f, 1.0f, ShadowOpacity )
```

<a id="sym-1558160"></a>

## ScrollBoxFocus::EmplaceArrangedWidget

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 16 · function

```
void ScrollBoxFocus::EmplaceArrangedWidget(const FGeometry & MyGeometry,TSharedRef<SWidget> InParentWidget,TSharedRef<SWidget> InChildWidget,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutWidgetsToArranged)
```

AST · строки 16–24

```
18 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
19 Вызывает InParentWidget->ArrangeChildren(MyGeometry, ArrangedChildren)
20 Если (FArrangedWidget* FoundSelfArranged = ArrangedChildren.GetInternalArray().FindByPredicate([InChildWidget](const FArrangedWidget& WidgetIt) { return InChildWidget == WidgetIt.Widget; }))
22   Вызывает OutWidgetsToArranged.Emplace(FoundSelfArranged->Widget, *FoundSelfArranged)
```

<a id="sym-1558161"></a>

## ScrollBoxFocus::EmplaceArrangedWidget::__anoneb1e28b90102

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 20 · function

```
ScrollBoxFocus::EmplaceArrangedWidget::__anoneb1e28b90102(const FArrangedWidget& WidgetIt)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [InChildWidget]
20 Возвращает InChildWidget == WidgetIt.Widget
```

<a id="sym-1558162"></a>

## ScrollBoxFocus::AppendFocusableChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 26 · function

```
void ScrollBoxFocus::AppendFocusableChildren(const FGeometry & MyGeometry,TSharedRef<SWidget> InParentWidget,TSharedRef<SWidget> InRuleWidget,const uint32 InUserIndex,const bool bIsRootCall,TSharedPtr<SWidget> & OutUserFocusedWidget,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutWidgetsToArranged,FHittestGrid & OutHitTestGrid)
```

AST · строки 26–76

```
36 Объявляет — FChildren* InWidgetChildren = InParentWidget->GetChildren();
37 Если (InWidgetChildren)
39   Цикл — for (int32 SlotIndex = 0; SlotIndex < InWidgetChildren->Num(); ++SlotIndex)
41     Объявляет — TSharedRef<SWidget> Child = InWidgetChildren->GetChildAt(SlotIndex);
43     Если (Child->GetVisibility().IsVisible())
45       Объявляет — const bool bIsRuleWidget = Child == InRuleWidget;
46       Объявляет — const bool bSupportsKeyboardFocus = Child->SupportsKeyboardFocus();
48       Если (bIsRuleWidget)
50         Вызывает EmplaceArrangedWidget(MyGeometry, InParentWidget, Child, OutWidgetsToArranged)
52       Иначе
52         Если (bSupportsKeyboardFocus)
54           Вызывает OutHitTestGrid.AddWidget(&Child.Get(), 0, 0, FSlateInvalidationWidgetSortOrder())
55           Объявляет — const bool bHasUserFocus = Child->HasUserFocus(InUserIndex).IsSet() || Child->HasUserFocusedDescendants(InUserIndex);
56           Если (bHasUserFocus)
58             Вызывает ensureMsgf(!OutUserFocusedWidget.IsValid(), TEXT("This should only be set once"))
59             Записывает в OutUserFocusedWidget значение Child.ToSharedPtr()
61             Вызывает EmplaceArrangedWidget(MyGeometry, InParentWidget, Child, OutWidgetsToArranged)
68       Объявляет — const bool bIsChildThatDoesNotSupportKeyBoardFocus = !bIsRootCall && !bSupportsKeyboardFocus;
69       Если (bIsRuleWidget || bIsChildThatDoesNotSupportKeyBoardFocus)
71         Вызывает AppendFocusableChildren(MyGeometry, Child, InRuleWidget, InUserIndex, false, OutUserFocusedWidget, OutWidgetsToArranged, OutHitTestGrid)
```

<a id="sym-1558163"></a>

## ScrollBoxFocus::GetNextWidget

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 78 · function

```
TSharedPtr<SWidget> ScrollBoxFocus::GetNextWidget(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DResult & InHitTestGridSize,TSharedRef<SWidget> InRuleWidget,const uint32 InUserIndex,const EUINavigation InNavigation,FNavigationMethod & InNavigationMethod)
```

AST · строки 78–136

```
86 Объявляет — TSharedPtr<SWidget> ReturnWidget;
88 Объявляет — TSharedPtr<SWidget> ParentWidget = InRuleWidget->GetParentWidget();
89 Если (ParentWidget.IsValid())
91   Объявляет — TSharedPtr<SWidget> StartingWidget;
92   Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> WidgetsToArranged;
93   Объявляет — FHittestGrid HitTestGrid;
95   Объявляет — UE::Slate::FDeprecateVector2DResult RectTopLeft = InRuleWidget->GetTickSpaceGeometry().GetRenderBoundingRect().GetTopLeft();
96   Вызывает HitTestGrid.SetHittestArea(RectTopLeft, InHitTestGridSize)
99   Объявляет — constexpr bool bIsRootCall = true;
100   Вызывает AppendFocusableChildren( MyGeometry, ParentWidget.ToSharedRef(), InRuleWidget, InUserIndex, bIsRootCall, StartingWidget, WidgetsToArranged, HitTestGrid)
110   Если (StartingWidget.IsValid())
112     Объявляет — const TSharedPtr<FNavigationMetaData> FocusWidgetNavMetaData = StartingWidget->GetMetaData<FNavigationMetaData>();
113     Объявляет — const TSharedPtr<SWidget> ExplicitNextWidget = FocusWidgetNavMetaData.IsValid() ? FocusWidgetNavMetaData->GetFocusRecipient(InNavigation).Pin() : nullptr;
114     Если (ExplicitNextWidget.IsValid())
116       Возвращает ExplicitNextWidget
120   Объявляет — const bool bRuleWidgetArranged = WidgetsToArranged.Contains(InRuleWidget);
121   Объявляет — const bool bUserFocusedWidgetArranged = StartingWidget.IsValid() && WidgetsToArranged.Contains(StartingWidget.ToSharedRef());
122   Объявляет — const bool bFoundArrangedWidgets = bRuleWidgetArranged && bUserFocusedWidgetArranged;
123   Если (bFoundArrangedWidgets)
125     Вызывает InNavigationMethod.Initialize(&HitTestGrid, nullptr)
127     Объявляет — const FNavigationReply FocusedNavigationReply = StartingWidget->OnNavigation(MyGeometry, InNavigation);
128     Объявляет — const FArrangedWidget& ArrangedStartingWidget = WidgetsToArranged[StartingWidget.ToSharedRef()];
129     Объявляет — const FArrangedWidget& ArrangedRuleWidget = WidgetsToArranged[InRuleWidget];
131     Записывает в ReturnWidget значение InNavigationMethod.FindNextFocusableWidget(ArrangedStartingWidget, InNavigation, FocusedNavigationReply, ArrangedRuleWidget, InUserIndex)
135 Возвращает ReturnWidget
```

<a id="sym-1558164"></a>

## SScrollBox::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 139 · function

```
void SScrollBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 139–143

```
141 Вызывает TBasicLayoutWidgetSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
142 Вызывает TResizingWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1558165"></a>

## SScrollBox::FSlot::RegisterAttributes

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 145 · function

```
void SScrollBox::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 145–149

```
147 Вызывает TBasicLayoutWidgetSlot<FSlot>::RegisterAttributes(AttributeInitializer)
148 Вызывает TResizingWidgetSlotMixin<FSlot>::RegisterAttributesMixin(AttributeInitializer)
```

<a id="sym-1558166"></a>

## SScrollBox::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 151 · function

```
SScrollBox::FSlot::FSlotArguments SScrollBox::Slot()
```

AST · строки 151–154

```
153 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1558167"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 156 · function

```
SLATE_IMPLEMENT_WIDGET(SScrollPanel)
```

Границы Ctags · строки 156–161

```
159 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
160 Вызывает SScrollBox::FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1558168"></a>

## SScrollPanel::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 163 · function

```
void SScrollPanel::Construct(const FArguments & InArgs,TArray<SScrollBox::FSlot::FSlotArguments> InSlots,TSharedRef<SScrollBox> InScrollBox)
```

AST · строки 163–172

```
165 Записывает в OwningScrollBox значение InScrollBox
166 Записывает в PhysicalOffset значение 0
167 Вызывает Children.AddSlots(MoveTemp(InSlots))
168 Записывает в Orientation значение InArgs._Orientation
169 Записывает в BackPadScrolling значение InArgs._BackPadScrolling
170 Записывает в FrontPadScrolling значение InArgs._FrontPadScrolling
171 Записывает в bAllowContentToShrink значение InArgs._AllowContentToShrink
```

<a id="sym-1558169"></a>

## SScrollPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 174 · function

```
void SScrollPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 174–187

```
176 Объявляет — const float ScrollPadding = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
177 Объявляет — const float ChildrenOffset = -PhysicalOffset + (BackPadScrolling ? ScrollPadding : 0);
179 Если (Orientation == EOrientation::Orient_Horizontal)
181   Вызывает ArrangeChildrenInStack<EOrientation::Orient_Horizontal, TPanelChildren<SScrollBox::FSlot>, SScrollBox::FSlot>(GSlateFlowDirection, this->Children, AllottedGeometry, ArrangedChildren, ChildrenOffset, bAllowContentToShrink, ArrangedSize)
183 Иначе
185   Вызывает ArrangeChildrenInStack<EOrientation::Orient_Vertical, TPanelChildren<SScrollBox::FSlot>, SScrollBox::FSlot>(GSlateFlowDirection, this->Children, AllottedGeometry, ArrangedChildren, ChildrenOffset, bAllowContentToShrink, ArrangedSize)
```

<a id="sym-1558170"></a>

## SScrollPanel::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 189 · function

```
int32 SScrollPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 189–205

```
191 Объявляет — const bool bHasNavigationMethod = OwningScrollBox.IsValid() && OwningScrollBox.Pin()->HasNavigationMetaData();
192 Если (bHasNavigationMethod)
195   Объявляет — const FVector2D ScrollPanelSize = FVector2D::Max(AllottedGeometry.Size, GetArrangedSize());
196   Объявляет — const FGeometry ScrollBoxGeometry = AllottedGeometry.MakeChild(ScrollPanelSize, FSlateLayoutTransform());
197   Объявляет — const FSlateRect BoundingRect = OwningScrollBox.IsValid() ? OwningScrollBox.Pin()->GetHitTestBoundingRect() : GetHitTestBoundingRect();
199   Возвращает SPanel::OnPaint(Args, ScrollBoxGeometry, BoundingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
201 Иначе
203   Возвращает SPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1558171"></a>

## SScrollPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 207 · function

```
FVector2D SScrollPanel::ComputeDesiredSize(float) const
```

AST · строки 207–237

```
209 Объявляет — FVector2D ThisDesiredSize = FVector2D::ZeroVector;
210 Цикл — for (int32 SlotIndex = 0; SlotIndex < Children.Num(); ++SlotIndex)
212   Объявляет — const SScrollBox::FSlot& ThisSlot = Children[SlotIndex];
213   Если (ThisSlot.GetWidget()->GetVisibility() == EVisibility::Collapsed)
215     Переходит к следующей итерации — continue;
218   Объявляет — const FVector2D ChildDesiredSize = ThisSlot.GetWidget()->GetDesiredSize();
219   Если (Orientation == Orient_Vertical)
221     Записывает в ThisDesiredSize.X значение FMath::Max(ChildDesiredSize.X + ThisSlot.GetPadding().GetTotalSpaceAlong<Orient_Horizontal>(), ThisDesiredSize.X)
222     Обновляет ThisDesiredSize.Y операцией += с ChildDesiredSize.Y + ThisSlot.GetPadding().GetTotalSpaceAlong<Orient_Vertical>()
224   Иначе
226     Обновляет ThisDesiredSize.X операцией += с ChildDesiredSize.X + ThisSlot.GetPadding().GetTotalSpaceAlong<Orient_Horizontal>()
227     Записывает в ThisDesiredSize.Y значение FMath::Max(ChildDesiredSize.Y + ThisSlot.GetPadding().GetTotalSpaceAlong<Orient_Vertical>(), ThisDesiredSize.Y)
231 Объявляет — FVector2D::FReal ScrollPadding = Orientation == Orient_Vertical ? GetTickSpaceGeometry().GetLocalSize().Y : GetTickSpaceGeometry().GetLocalSize().X;
232 Объявляет — FVector2D::FReal& SizeSideToPad = Orientation == Orient_Vertical ? ThisDesiredSize.Y : ThisDesiredSize.X;
233 Обновляет SizeSideToPad операцией += с BackPadScrolling ? ScrollPadding : 0
234 Обновляет SizeSideToPad операцией += с FrontPadScrolling ? ScrollPadding : 0
236 Возвращает ThisDesiredSize
```

<a id="sym-1558172"></a>

## SScrollBox::SScrollBox

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 239 · function

```
SScrollBox::SScrollBox()
```

AST · строки 239–243

```
241 Записывает в VerticalScrollBarSlot значение nullptr
242 Записывает в bClippingProxy значение true
```

<a id="sym-1558173"></a>

## SScrollBox::~SScrollBox

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 245 · prototype

```
SScrollBox::~SScrollBox()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558174"></a>

## SScrollBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 247 · function

```
void SScrollBox::Construct(const FArguments & InArgs)
```

AST · строки 247–325

```
249 Вызывает check(InArgs._Style)
251 Записывает в Style значение InArgs._Style
252 Записывает в ScrollBarStyle значение InArgs._ScrollBarStyle
253 Записывает в DesiredScrollOffset значение 0
254 Записывает в bIsScrolling значение false
255 Записывает в bAnimateScroll значение false
256 Записывает в ScrollingAnimationInterpolationSpeed значение InArgs._ScrollAnimationInterpSpeed
257 Записывает в AmountScrolledWhileRightMouseDown значение 0
258 Записывает в PendingScrollTriggerAmount значение 0
259 Записывает в bShowSoftwareCursor значение false
260 Записывает в SoftwareCursorPosition значение FVector2f::ZeroVector
261 Записывает в OnUserScrolled значение InArgs._OnUserScrolled
262 Записывает в OnScrollBarVisibilityChanged значение InArgs._OnScrollBarVisibilityChanged
263 Записывает в Orientation значение InArgs._Orientation
264 Записывает в bScrollToEnd значение false
265 Записывает в bIsScrollingActiveTimerRegistered значение false
266 Записывает в bAllowsRightClickDragScrolling значение InArgs._ScrollBarRightClickDragAllowed
267 Записывает в ConsumeMouseWheel значение InArgs._ConsumeMouseWheel
268 Записывает в TickScrollDelta значение 0
269 Записывает в AllowOverscroll значение InArgs._AllowOverscroll
270 Записывает в BackPadScrolling значение InArgs._BackPadScrolling
271 Записывает в FrontPadScrolling значение InArgs._FrontPadScrolling
272 Записывает в bAnimateWheelScrolling значение InArgs._AnimateWheelScrolling
273 Записывает в WheelScrollMultiplier значение InArgs._WheelScrollMultiplier
274 Записывает в bEnableTouchScrolling значение InArgs._EnableTouchScrolling
275 Записывает в bConsumePointerInput значение InArgs._ConsumePointerInput
276 Записывает в NavigationScrollPadding значение InArgs._NavigationScrollPadding
277 Записывает в NavigationDestination значение InArgs._NavigationDestination
278 Записывает в ScrollWhenFocusChanges значение InArgs._ScrollWhenFocusChanges
279 Записывает в OnScrollBoxFocusReceived значение InArgs._OnFocusReceived
280 Записывает в OnScrollBoxFocusLost значение InArgs._OnFocusLost
281 Записывает в OnScrollBoxFocusChanging значение InArgs._OnFocusChanging
282 Записывает в bTouchPanningCapture значение false
283 Записывает в bIsFocusable значение false
284 Записывает в bVolatilityAlwaysInvalidatesPrepass значение true
285 Записывает в bAllowContentToShrink значение InArgs._AllowContentToShrink
287 Если (InArgs._ExternalScrollbar.IsValid())
290   Записывает в ScrollBar значение InArgs._ExternalScrollbar
291   Вызывает ScrollBar->SetOnUserScrolled(FOnUserScrolled::CreateSP(this, &SScrollBox::ScrollBar_OnUserScrolled))
292   Вызывает ScrollBar->SetOnScrollBarVisibilityChanged(FOnScrollBarVisibilityChanged::CreateSP(this, &SScrollBox::ScrollBar_OnScrollBarVisibilityChanged))
293   Записывает в bScrollBarIsExternal значение true
295 Иначе
298   Записывает в ScrollBar значение ConstructScrollBar()
299   Вызывает ScrollBar->SetDragFocusCause(InArgs._ScrollBarDragFocusCause)
300   Вызывает ScrollBar->SetThickness(InArgs._ScrollBarThickness)
301   Вызывает ScrollBar->SetUserVisibility(InArgs._ScrollBarVisibility)
302   Вызывает ScrollBar->SetScrollBarAlwaysVisible(InArgs._ScrollBarAlwaysVisible)
303   Вызывает ScrollBar->SetOnScrollBarVisibilityChanged(FOnScrollBarVisibilityChanged::CreateSP(this, &SScrollBox::ScrollBar_OnScrollBarVisibilityChanged))
304   Записывает в ScrollBarSlotPadding значение InArgs._ScrollBarPadding
306   Записывает в bScrollBarIsExternal значение false
309 Вызывает SAssignNew(ScrollPanel, SScrollPanel, MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)), StaticCastSharedRef<SScrollBox>(AsShared())) .Clipping(InArgs._Clipping) .Orientation(Orientation) .BackPadScrolling(BackPadScrolling) .FrontPadScrolling(FrontPadScrolling)
315 Если (Orientation == Orient_Vertical)
317   Вызывает ConstructVerticalLayout()
319 Иначе
321   Вызывает ConstructHorizontalLayout()
324 Вызывает ScrollBar->SetState( 0.0f, 1.0f )
```

<a id="sym-1558175"></a>

## SScrollBox::OnClippingChanged

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 327 · function

```
void SScrollBox::OnClippingChanged()
```

Передаёт управление ScrollPanel->SetClipping с аргументами Clipping. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает ScrollPanel->SetClipping(Clipping)
```

<a id="sym-1558176"></a>

## SScrollBox::ConstructScrollBar

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 332 · function

```
TSharedPtr<SScrollBar> SScrollBox::ConstructScrollBar()
```

AST · строки 332–339

```
334 Возвращает TSharedPtr<SScrollBar>(SNew(SScrollBar) .Style(ScrollBarStyle) .Orientation(Orientation) .Padding(0.0f) .OnUserScrolled(this, &SScrollBox::ScrollBar_OnUserScrolled))
```

<a id="sym-1558177"></a>

## SScrollBox::ConstructVerticalLayout

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 341 · function

```
void SScrollBox::ConstructVerticalLayout()
```

AST · строки 341–395

```
343 Объявляет — TSharedPtr<SHorizontalBox> PanelAndScrollbar;
344 Операция — this->ChildSlot [ SAssignNew(PanelAndScrollbar, SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SOverlay) + SOverlay::Slot() .Padding(Style->VerticalScrolledContentPadding) [ // Scroll panel that presents the scrolled content ScrollPanel.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // Shadow: Hint to scroll up SAssignNew(TopLeftShadowHint, SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(this, &SScrollBox::GetStartShadowOpacity) .Image(&Style->TopShadowBrush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ // Shadow: a hint to scroll down SAssignNew(BottomRightShadowHint, SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(this, &SScrollBox::GetEndShadowOpacity) .Image(&Style->BottomShadowBrush) ] ] ]
384 Записывает в VerticalScrollBarSlot значение nullptr
385 Если (!bScrollBarIsExternal)
387   Операция — PanelAndScrollbar->AddSlot() .Padding(ScrollBarSlotPadding) .AutoWidth() .Expose(VerticalScrollBarSlot) [ ScrollBar.ToSharedRef() ]
```

<a id="sym-1558178"></a>

## SScrollBox::ConstructHorizontalLayout

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 397 · function

```
void SScrollBox::ConstructHorizontalLayout()
```

AST · строки 397–451

```
399 Объявляет — TSharedPtr<SVerticalBox> PanelAndScrollbar;
400 Операция — this->ChildSlot [ SAssignNew(PanelAndScrollbar, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) + SOverlay::Slot() .Padding(Style->HorizontalScrolledContentPadding) [ // Scroll panel that presents the scrolled content ScrollPanel.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ // Shadow: Hint to left SAssignNew(TopLeftShadowHint, SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(this, &SScrollBox::GetStartShadowOpacity) .Image(&Style->LeftShadowBrush) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ // Shadow: a hint to scroll right SAssignNew(BottomRightShadowHint, SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(this, &SScrollBox::GetEndShadowOpacity) .Image(&Style->RightShadowBrush) ] ] ]
440 Записывает в HorizontalScrollBarSlot значение nullptr
441 Если (!bScrollBarIsExternal)
443   Операция — PanelAndScrollbar->AddSlot() .Padding(ScrollBarSlotPadding) .AutoHeight() .Expose(HorizontalScrollBarSlot) [ ScrollBar.ToSharedRef() ]
```

<a id="sym-1558179"></a>

## SScrollBox::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 454 · function

```
SScrollBox::FScopedWidgetSlotArguments SScrollBox::AddSlot()
```

Возвращает результат InsertSlot с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает InsertSlot(INDEX_NONE)
```

<a id="sym-1558180"></a>

## SScrollBox::InsertSlot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 459 · function

```
SScrollBox::FScopedWidgetSlotArguments SScrollBox::InsertSlot(int32 Index)
```

AST · строки 459–462

```
461 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), ScrollPanel->Children, Index }
```

<a id="sym-1558181"></a>

## SScrollBox::GetSlot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 464 · function

```
const SScrollBox::FSlot & SScrollBox::GetSlot(int32 SlotIndex) const
```

Границы Ctags · строки 464–469

```
466 Вызывает check(ScrollPanel->Children.IsValidIndex(SlotIndex))
467 Объявляет — const FSlotBase& BaseSlot = static_cast<const FSlotBase&>(ScrollPanel->Children[SlotIndex]);
468 Возвращает static_cast<const FSlot&>(BaseSlot)
```

<a id="sym-1558182"></a>

## SScrollBox::GetSlot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 471 · function

```
SScrollBox::FSlot & SScrollBox::GetSlot(int32 SlotIndex)
```

Границы Ctags · строки 471–474

```
473 Возвращает const_cast<FSlot&>(const_cast<const SScrollBox*>(this)->GetSlot(SlotIndex))
```

<a id="sym-1558183"></a>

## SScrollBox::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 476 · function

```
void SScrollBox::RemoveSlot(const TSharedRef<SWidget> & WidgetToRemove)
```

Передаёт управление ScrollPanel->Children.Remove с аргументами WidgetToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает ScrollPanel->Children.Remove(WidgetToRemove)
```

<a id="sym-1558184"></a>

## SScrollBox::NumSlots

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 481 · function

```
int32 SScrollBox::NumSlots() const
```

Возвращает результат ScrollPanel->Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает ScrollPanel->Children.Num()
```

<a id="sym-1558185"></a>

## SScrollBox::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 486 · function

```
void SScrollBox::ClearChildren()
```

Передаёт управление ScrollPanel->Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает ScrollPanel->Children.Empty()
```

<a id="sym-1558186"></a>

## SScrollBox::IsRightClickScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 491 · function

```
bool SScrollBox::IsRightClickScrolling() const
```

AST · строки 491–494

```
493 Возвращает FSlateApplication::IsInitialized() && AmountScrolledWhileRightMouseDown >= FSlateApplication::Get().GetDragTriggerDistance() && this->ScrollBar->IsNeeded()
```

<a id="sym-1558187"></a>

## SScrollBox::GetScrollOffset

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 496 · function

```
float SScrollBox::GetScrollOffset() const
```

AST · строки 496–499

```
498 Возвращает DesiredScrollOffset
```

<a id="sym-1558188"></a>

## SScrollBox::GetScrollPanelContentSize

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 501 · function

```
UE::Slate::FDeprecateVector2DResult SScrollBox::GetScrollPanelContentSize() const
```

AST · строки 501–511

```
503 Объявляет — UE::Slate::FDeprecateVector2DResult Size;
504 Записывает в Size значение ScrollPanel->GetArrangedSize()
505 Если (!bAllowContentToShrink || Size.IsNearlyZero())
507   Записывает в Size значение ScrollPanel->GetDesiredSize()
510 Возвращает Size
```

<a id="sym-1558189"></a>

## SScrollBox::GetOverscrollOffset

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 513 · function

```
float SScrollBox::GetOverscrollOffset() const
```

AST · строки 513–537

```
515 Если (AllowOverscroll != EAllowOverscroll::Yes)
517   Возвращает 0.0f
520 Объявляет — const float ScrollOffset = ScrollPanel->PhysicalOffset;
521 Если (ScrollOffset < 0.0f)
524   Возвращает ScrollOffset
527 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
528 Объявляет — const float ViewSize = GetScrollComponentFromVector(CachedGeometry.GetLocalSize());
529 Если (ScrollOffset > ContentSize - ViewSize)
532   Возвращает ScrollOffset - (ContentSize - ViewSize)
536 Возвращает 0.0f
```

<a id="sym-1558190"></a>

## SScrollBox::GetOverscrollPercentage

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 539 · function

```
float SScrollBox::GetOverscrollPercentage() const
```

AST · строки 539–570

```
541 Если (AllowOverscroll != EAllowOverscroll::Yes)
543   Возвращает 0.0f
546 Объявляет — const float ViewSize = GetScrollComponentFromVector(CachedGeometry.GetLocalSize());
547 Если (ViewSize <= 0.0f)
550   Возвращает 0.0f
553 Объявляет — const float ScrollOffset = ScrollPanel->PhysicalOffset;
554 Если (ScrollOffset < 0.0f)
557   Возвращает (ScrollOffset / ViewSize) * 100.0f
560 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
561 Если (ScrollOffset > ContentSize - ViewSize)
564   Объявляет — const float OverscrollAmount = ScrollOffset - (ContentSize - ViewSize);
565   Возвращает (OverscrollAmount / ViewSize) * 100.0f
569 Возвращает 0.0f
```

<a id="sym-1558191"></a>

## SScrollBox::GetScrollOffsetOfEnd

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 572 · function

```
float SScrollBox::GetScrollOffsetOfEnd() const
```

AST · строки 572–577

```
574 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry(CachedGeometry, ScrollPanel.ToSharedRef());
575 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
576 Возвращает FMath::Max(ContentSize - GetScrollComponentFromVector(ScrollPanelGeometry.Size), 0.0f)
```

<a id="sym-1558192"></a>

## SScrollBox::GetViewFraction

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 579 · function

```
float SScrollBox::GetViewFraction() const
```

AST · строки 579–585

```
581 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry(CachedGeometry, ScrollPanel.ToSharedRef());
582 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
584 Возвращает FMath::Clamp<float>(GetScrollComponentFromVector(CachedGeometry.GetLocalSize()) > 0 ? GetScrollComponentFromVector(ScrollPanelGeometry.Size) / ContentSize : 1, 0.0f, 1.0f)
```

<a id="sym-1558193"></a>

## SScrollBox::GetViewOffsetFraction

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 587 · function

```
float SScrollBox::GetViewOffsetFraction() const
```

AST · строки 587–594

```
589 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry(CachedGeometry, ScrollPanel.ToSharedRef());
590 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
592 Объявляет — const float ViewFraction = GetViewFraction();
593 Возвращает FMath::Clamp( DesiredScrollOffset/ContentSize, 0.f, 1.f - ViewFraction )
```

<a id="sym-1558194"></a>

## SScrollBox::SetScrollOffset

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 596 · function

```
void SScrollBox::SetScrollOffset(float NewScrollOffset)
```

AST · строки 596–602

```
598 Записывает в DesiredScrollOffset значение NewScrollOffset
599 Записывает в bScrollToEnd значение false
601 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558195"></a>

## SScrollBox::ScrollToStart

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 604 · function

```
void SScrollBox::ScrollToStart()
```

Передаёт управление SetScrollOffset с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает SetScrollOffset(0)
```

<a id="sym-1558196"></a>

## SScrollBox::ScrollToEnd

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 609 · function

```
void SScrollBox::ScrollToEnd()
```

AST · строки 609–614

```
611 Записывает в bScrollToEnd значение true
613 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558197"></a>

## SScrollBox::ScrollDescendantIntoView

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 616 · function

```
void SScrollBox::ScrollDescendantIntoView(const TSharedPtr<SWidget> & WidgetToScrollIntoView,bool InAnimateScroll,EDescendantScrollDestination InDestination,float InScrollPadding)
```

AST · строки 616–629

```
618 Объявляет — TWeakPtr<SWidget> WidgetWeak = WidgetToScrollIntoView;
620 Записывает в ScrollIntoViewRequest значение [this, WidgetWeak, InAnimateScroll, InDestination, InScrollPadding](FGeometry AllottedGeometry) { if (WidgetWeak.IsValid()) { InternalScrollDescendantIntoView(AllottedGeometry, WidgetWeak.Pin(), InAnimateScroll, InDestination, InScrollPadding); } }
628 Вызывает BeginInertialScrolling()
```

<a id="sym-1558198"></a>

## SScrollBox::ScrollDescendantIntoView::__anoneb1e28b90202

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 621 · function

```
SScrollBox::ScrollDescendantIntoView::__anoneb1e28b90202(FGeometry AllottedGeometry)
```

Лямбда AST · строки 621–626

```
620 Захват лямбды — [this, WidgetWeak, InAnimateScroll, InDestination, InScrollPadding]
622 Если (WidgetWeak.IsValid())
624   Вызывает InternalScrollDescendantIntoView(AllottedGeometry, WidgetWeak.Pin(), InAnimateScroll, InDestination, InScrollPadding)
```

<a id="sym-1558199"></a>

## SScrollBox::InternalScrollDescendantIntoView

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 631 · function

```
bool SScrollBox::InternalScrollDescendantIntoView(const FGeometry & MyGeometry,const TSharedPtr<SWidget> & WidgetToFind,bool InAnimateScroll,EDescendantScrollDestination InDestination,float InScrollPadding)
```

AST · строки 631–707

```
634 Объявляет — TSet< TSharedRef<SWidget> > WidgetsToFind;
636 Если (WidgetToFind.IsValid())
638   Вызывает WidgetsToFind.Add(WidgetToFind.ToSharedRef())
641 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
643 Вызывает FindChildGeometries( MyGeometry, WidgetsToFind, Result )
645 Если (WidgetToFind.IsValid())
647   Объявляет — FArrangedWidget* WidgetGeometry = Result.Find(WidgetToFind.ToSharedRef());
648   Если (!WidgetGeometry)
650     Вызывает UE_LOGF(LogSlate, Warning, "Unable to scroll to descendant as it's not a child of the scrollbox")
652   Иначе
654     Объявляет — float ScrollOffset = 0.0f;
655     Если (InDestination == EDescendantScrollDestination::TopOrLeft)
658       Объявляет — const float WidgetPosition = GetScrollComponentFromVector(MyGeometry.AbsoluteToLocal(WidgetGeometry->Geometry.GetAbsolutePosition()));
659       Объявляет — const float MyPosition = InScrollPadding;
660       Записывает в ScrollOffset значение WidgetPosition - MyPosition
662     Иначе
662       Если (InDestination == EDescendantScrollDestination::BottomOrRight)
665         Объявляет — const float WidgetPosition = GetScrollComponentFromVector(MyGeometry.AbsoluteToLocal(WidgetGeometry->Geometry.GetAbsolutePosition() + WidgetGeometry->Geometry.GetAbsoluteSize()) - MyGeometry.GetLocalSize());
666         Объявляет — const float MyPosition = InScrollPadding;
667         Записывает в ScrollOffset значение WidgetPosition - MyPosition
669       Иначе
669         Если (InDestination == EDescendantScrollDestination::Center)
672           Объявляет — const float WidgetPosition = GetScrollComponentFromVector(MyGeometry.AbsoluteToLocal(WidgetGeometry->Geometry.GetAbsolutePosition()) + (WidgetGeometry->Geometry.GetLocalSize() / 2));
673           Объявляет — const float MyPosition = GetScrollComponentFromVector(MyGeometry.GetLocalSize() * FVector2f(0.5f, 0.5f));
674           Записывает в ScrollOffset значение WidgetPosition - MyPosition
676         Иначе
678           Объявляет — const float WidgetStartPosition = GetScrollComponentFromVector(MyGeometry.AbsoluteToLocal(WidgetGeometry->Geometry.GetAbsolutePosition()));
679           Объявляет — const float WidgetEndPosition = WidgetStartPosition + GetScrollComponentFromVector(WidgetGeometry->Geometry.GetLocalSize());
680           Объявляет — const float ViewStartPosition = InScrollPadding;
681           Объявляет — const float ViewEndPosition = GetScrollComponentFromVector(MyGeometry.GetLocalSize() - InScrollPadding);
683           Объявляет — const float ViewDelta = (ViewEndPosition - ViewStartPosition);
684           Объявляет — const float WidgetDelta = (WidgetEndPosition - WidgetStartPosition);
686           Если (WidgetStartPosition < ViewStartPosition)
688             Записывает в ScrollOffset значение WidgetStartPosition - ViewStartPosition
690           Иначе
690             Если (WidgetEndPosition > ViewEndPosition)
692               Записывает в ScrollOffset значение (WidgetEndPosition - ViewDelta) - ViewStartPosition
696     Если (ScrollOffset != 0.0f)
698       Записывает в DesiredScrollOffset значение ScrollPanel->PhysicalOffset
699       Вызывает ScrollBy(MyGeometry, ScrollOffset, EAllowOverscroll::No, InAnimateScroll)
702     Возвращает true
706 Возвращает false
```

<a id="sym-1558200"></a>

## SScrollBox::SetStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 709 · function

```
void SScrollBox::SetStyle(const FScrollBoxStyle * InStyle)
```

AST · строки 709–719

```
711 Вызывает check(InStyle)
712 Если (Style != InStyle)
714   Записывает в Style значение InStyle
715   Вызывает TopLeftShadowHint->SetImage(Orientation == Orient_Vertical ? &Style->TopShadowBrush : &Style->LeftShadowBrush)
716   Вызывает BottomRightShadowHint->SetImage(Orientation == Orient_Vertical ? &Style->BottomShadowBrush : &Style->RightShadowBrush)
717   Вызывает InvalidateStyle()
```

<a id="sym-1558201"></a>

## SScrollBox::SetScrollBarStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 721 · function

```
void SScrollBox::SetScrollBarStyle(const FScrollBarStyle * InBarStyle)
```

AST · строки 721–731

```
723 Если (InBarStyle != ScrollBarStyle)
725   Записывает в ScrollBarStyle значение InBarStyle
726   Если (!bScrollBarIsExternal && ScrollBar.IsValid())
728     Вызывает ScrollBar->SetStyle(ScrollBarStyle)
```

<a id="sym-1558202"></a>

## SScrollBox::InvalidateStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 733 · function

```
void SScrollBox::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 733–736

```
735 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558203"></a>

## SScrollBox::InvalidateScrollBarStyle

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 738 · function

```
void SScrollBox::InvalidateScrollBarStyle()
```

AST · строки 738–744

```
740 Если (ScrollBar.IsValid())
742   Вызывает ScrollBar->InvalidateStyle()
```

<a id="sym-1558204"></a>

## SScrollBox::GetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 746 · function

```
EOrientation SScrollBox::GetOrientation()
```

AST · строки 746–749

```
748 Возвращает Orientation
```

<a id="sym-1558205"></a>

## SScrollBox::SetNavigationDestination

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 751 · function

```
void SScrollBox::SetNavigationDestination(const EDescendantScrollDestination NewNavigationDestination)
```

Выполняет присваивание NavigationDestination из NewNavigationDestination. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 751–754

```
753 Записывает в NavigationDestination значение NewNavigationDestination
```

<a id="sym-1558206"></a>

## SScrollBox::SetConsumeMouseWheel

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 756 · function

```
void SScrollBox::SetConsumeMouseWheel(EConsumeMouseWheel NewConsumeMouseWheel)
```

Выполняет присваивание ConsumeMouseWheel из NewConsumeMouseWheel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 756–759

```
758 Записывает в ConsumeMouseWheel значение NewConsumeMouseWheel
```

<a id="sym-1558207"></a>

## SScrollBox::SetAnalogMouseWheelKey

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 761 · function

```
void SScrollBox::SetAnalogMouseWheelKey(FKey InAnalogKey)
```

AST · строки 761–765

```
763 Вызывает ensure(!InAnalogKey.IsValid() || InAnalogKey.IsAnalog())
764 Записывает в AnalogMouseWheelKey значение InAnalogKey
```

<a id="sym-1558208"></a>

## SScrollBox::SetIsFocusable

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 767 · function

```
void SScrollBox::SetIsFocusable(bool bInIsFocusable)
```

Выполняет присваивание bIsFocusable из bInIsFocusable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–770

```
769 Записывает в bIsFocusable значение bInIsFocusable
```

<a id="sym-1558209"></a>

## SScrollBox::SetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 772 · function

```
void SScrollBox::SetOrientation(EOrientation InOrientation)
```

AST · строки 772–791

```
774 Если (Orientation != InOrientation)
776   Записывает в Orientation значение InOrientation
777   Если (!bScrollBarIsExternal)
779     Записывает в ScrollBar значение ConstructScrollBar()
781   Вызывает ScrollPanel->SetOrientation(Orientation)
782   Если (Orientation == Orient_Vertical)
784     Вызывает ConstructVerticalLayout()
786   Иначе
788     Вызывает ConstructHorizontalLayout()
```

<a id="sym-1558210"></a>

## SScrollBox::SetScrollBarVisibility

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 793 · function

```
void SScrollBox::SetScrollBarVisibility(EVisibility InVisibility)
```

Передаёт управление ScrollBar->SetUserVisibility с аргументами InVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает ScrollBar->SetUserVisibility(InVisibility)
```

<a id="sym-1558211"></a>

## SScrollBox::SetScrollBarAlwaysVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 798 · function

```
void SScrollBox::SetScrollBarAlwaysVisible(bool InAlwaysVisible)
```

Передаёт управление ScrollBar->SetScrollBarAlwaysVisible с аргументами InAlwaysVisible. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает ScrollBar->SetScrollBarAlwaysVisible(InAlwaysVisible)
```

<a id="sym-1558212"></a>

## SScrollBox::SetScrollBarTrackAlwaysVisible

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 803 · function

```
void SScrollBox::SetScrollBarTrackAlwaysVisible(bool InAlwaysVisible)
```

Передаёт управление ScrollBar->SetScrollBarTrackAlwaysVisible с аргументами InAlwaysVisible. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает ScrollBar->SetScrollBarTrackAlwaysVisible(InAlwaysVisible)
```

<a id="sym-1558213"></a>

## SScrollBox::SetScrollBarThickness

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 808 · function

```
void SScrollBox::SetScrollBarThickness(UE::Slate::FDeprecateVector2DParameter InThickness)
```

Передаёт управление ScrollBar->SetThickness с аргументами InThickness. Сам вызов записан как отдельная инструкция.

AST · строки 808–811

```
810 Вызывает ScrollBar->SetThickness(InThickness)
```

<a id="sym-1558214"></a>

## SScrollBox::SetScrollBarPadding

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 813 · function

```
void SScrollBox::SetScrollBarPadding(const FMargin & InPadding)
```

AST · строки 813–831

```
815 Записывает в ScrollBarSlotPadding значение InPadding
817 Если (Orientation == Orient_Vertical)
819   Если (VerticalScrollBarSlot)
821     Вызывает VerticalScrollBarSlot->SetPadding(ScrollBarSlotPadding)
824 Иначе
826   Если (HorizontalScrollBarSlot)
828     Вызывает HorizontalScrollBarSlot->SetPadding(ScrollBarSlotPadding)
```

<a id="sym-1558215"></a>

## SScrollBox::SetScrollBarRightClickDragAllowed

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 833 · function

```
void SScrollBox::SetScrollBarRightClickDragAllowed(bool bIsAllowed)
```

Выполняет присваивание bAllowsRightClickDragScrolling из bIsAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 833–836

```
835 Записывает в bAllowsRightClickDragScrolling значение bIsAllowed
```

<a id="sym-1558216"></a>

## SScrollBox::UpdateInertialScroll

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 838 · function

```
EActiveTimerReturnType SScrollBox::UpdateInertialScroll(double InCurrentTime,float InDeltaTime)
```

AST · строки 838–884

```
840 Объявляет — bool bKeepTicking = bIsScrolling;
842 Если ( bIsScrolling )
844   Вызывает InertialScrollManager.UpdateScrollVelocity(InDeltaTime)
845   Объявляет — const float ScrollVelocityLocal = InertialScrollManager.GetScrollVelocity() / CachedGeometry.Scale;
847   Если (ScrollVelocityLocal != 0.f )
849     Если ( CanUseInertialScroll(ScrollVelocityLocal) )
851       Записывает в bKeepTicking значение true
852       Вызывает ScrollBy(CachedGeometry, ScrollVelocityLocal * InDeltaTime, AllowOverscroll, false)
854     Иначе
856       Вызывает InertialScrollManager.ClearScrollVelocity()
861 Если ( AllowOverscroll == EAllowOverscroll::Yes )
865   Если ( Overscroll.GetOverscroll(CachedGeometry) != 0.0f )
867     Записывает в bKeepTicking значение true
870   Вызывает Overscroll.UpdateOverscroll(InDeltaTime)
873 Записывает в TickScrollDelta значение 0.f
875 Если ( !bKeepTicking )
877   Записывает в bIsScrolling значение false
878   Записывает в bIsScrollingActiveTimerRegistered значение false
879   Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
880   Вызывает UpdateInertialScrollHandle.Reset()
883 Возвращает bKeepTicking ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1558217"></a>

## SScrollBox::Tick

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 886 · function

```
void SScrollBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 886–952

```
888 Если (!bAllowContentToShrink)
890   Записывает в CachedGeometry значение AllottedGeometry
893 Если ( bTouchPanningCapture && (FSlateApplication::Get().GetCurrentTime() - LastScrollTime) > 0.10 )
895   Вызывает InertialScrollManager.ClearScrollVelocity()
899 Если ( ScrollIntoViewRequest )
901   Вызывает ScrollIntoViewRequest(CachedGeometry)
902   Записывает в ScrollIntoViewRequest значение nullptr
905 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry(CachedGeometry, ScrollPanel.ToSharedRef() );
906 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
908 Если ( bScrollToEnd )
910   Записывает в DesiredScrollOffset значение FMath::Max(ContentSize - GetScrollComponentFromVector(ScrollPanelGeometry.GetLocalSize()), 0.0f)
911   Записывает в bScrollToEnd значение false
915 Объявляет — const float ViewFraction = GetViewFraction();
916 Объявляет — const float TargetViewOffset = GetViewOffsetFraction();
918 Объявляет — const float CurrentViewOffset = bAnimateScroll ? FMath::FInterpTo(ScrollBar->DistanceFromTop(), TargetViewOffset, InDeltaTime, ScrollingAnimationInterpolationSpeed) : TargetViewOffset;
921 Объявляет — float NewPhysicalOffset = GetScrollComponentFromVector(CurrentViewOffset * GetScrollPanelContentSize());
922 Если ( AllowOverscroll == EAllowOverscroll::Yes )
924   Обновляет NewPhysicalOffset операцией += с Overscroll.GetOverscroll(CachedGeometry)
927 Объявляет — const bool bWasScrolling = bIsScrolling;
928 Записывает в bIsScrolling значение !FMath::IsNearlyEqual(NewPhysicalOffset, ScrollPanel->PhysicalOffset, 0.001f)
930 Записывает в ScrollPanel->PhysicalOffset значение NewPhysicalOffset
932 Если (bWasScrolling && !bIsScrolling)
934   Вызывает Invalidate(EInvalidateWidget::Layout)
936 Если (bWasScrolling != bIsScrolling)
938   Вызывает Invalidate(EInvalidateWidget::Volatility)
941 Вызывает ScrollBar->SetState(CurrentViewOffset, ViewFraction)
942 Если (!ScrollBar->IsNeeded())
945   Записывает в ScrollPanel->PhysicalOffset значение 0.0f
948 Если (bAllowContentToShrink)
950   Записывает в CachedGeometry значение AllottedGeometry
```

<a id="sym-1558218"></a>

## SScrollBox::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 954 · function

```
bool SScrollBox::ComputeVolatility() const
```

AST · строки 954–957

```
956 Возвращает bIsScrolling || IsRightClickScrolling()
```

<a id="sym-1558219"></a>

## SScrollBox::OnPreviewMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 959 · function

```
FReply SScrollBox::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 959–974

```
961 Если (bEnableTouchScrolling && MouseEvent.IsTouchEvent() && !bFingerOwningTouchInteraction.IsSet())
964   Вызывает InertialScrollManager.ClearScrollVelocity()
966   Записывает в AmountScrolledWhileRightMouseDown значение 0
967   Записывает в PendingScrollTriggerAmount значение 0
969   Записывает в bFingerOwningTouchInteraction значение MouseEvent.GetPointerIndex()
971   Вызывает Invalidate(EInvalidateWidget::Layout)
973 Возвращает FReply::Unhandled()
```

<a id="sym-1558220"></a>

## SScrollBox::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 976 · function

```
FReply SScrollBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 976–1000

```
978 Если ( !bFingerOwningTouchInteraction.IsSet() )
980   Вызывает EndInertialScrolling()
983 Если ( MouseEvent.IsTouchEvent() )
985   Возвращает bConsumePointerInput ? FReply::Handled() : SWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
987 Иначе
989   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && ScrollBar->IsNeeded() && bAllowsRightClickDragScrolling)
991     Записывает в AmountScrolledWhileRightMouseDown значение 0
993     Вызывает Invalidate(EInvalidateWidget::Layout)
995     Возвращает bConsumePointerInput ? FReply::Handled() : SWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
999 Возвращает FReply::Unhandled()
```

<a id="sym-1558221"></a>

## SScrollBox::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1002 · function

```
FReply SScrollBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1002–1038

```
1004 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && bAllowsRightClickDragScrolling)
1006   Если ( !bIsScrollingActiveTimerRegistered && IsRightClickScrolling() )
1009     Записывает в CachedGeometry значение MyGeometry
1010     Вызывает BeginInertialScrolling()
1013   Записывает в AmountScrolledWhileRightMouseDown значение 0
1015   Вызывает Invalidate(EInvalidateWidget::Layout)
1017   Объявляет — FReply Reply = bConsumePointerInput ? FReply::Handled().ReleaseMouseCapture() : SWidget::OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture();
1018   Записывает в bShowSoftwareCursor значение false
1021   Если ( HasMouseCapture() )
1023     Объявляет — FSlateRect PanelScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
1024     Объявляет — FVector2f CursorPosition = MyGeometry.LocalToAbsolute( SoftwareCursorPosition );
1026     Объявляет — FIntPoint BestPositionInPanel( FMath::RoundToInt( FMath::Clamp( CursorPosition.X, PanelScreenSpaceRect.Left, PanelScreenSpaceRect.Right ) ), FMath::RoundToInt( FMath::Clamp( CursorPosition.Y, PanelScreenSpaceRect.Top, PanelScreenSpaceRect.Bottom ) ) );
1031     Вызывает Reply.SetMousePos(BestPositionInPanel)
1034   Возвращает Reply
1037 Возвращает FReply::Unhandled()
```

<a id="sym-1558222"></a>

## SScrollBox::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1040 · function

```
FReply SScrollBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1040–1122

```
1042 Объявляет — const float ScrollByAmountScreen = GetScrollComponentFromVector(MouseEvent.GetCursorDelta());
1043 Объявляет — const float ScrollByAmountLocal = ScrollByAmountScreen / MyGeometry.Scale;
1045 Если ( MouseEvent.IsTouchEvent() )
1047   Объявляет — FReply Reply = FReply::Unhandled();
1049   Если ( !bTouchPanningCapture )
1051     Если ( bFingerOwningTouchInteraction.IsSet() && MouseEvent.IsTouchEvent() && !HasMouseCapture() )
1053       Обновляет PendingScrollTriggerAmount операцией += с ScrollByAmountScreen
1055       Если ( FMath::Abs(PendingScrollTriggerAmount) > FSlateApplication::Get().GetDragTriggerDistance() )
1057         Записывает в bTouchPanningCapture значение true
1058         Вызывает ScrollBar->BeginScrolling()
1063         Записывает в Reply значение bConsumePointerInput ? FReply::Handled().CaptureMouse(AsShared()) : SWidget::OnMouseMove(MyGeometry, MouseEvent).CaptureMouse(AsShared())
1065       Иначе
1067         Записывает в Reply значение bConsumePointerInput ? FReply::Handled() : SWidget::OnMouseMove(MyGeometry, MouseEvent)
1071   Иначе
1073     Если ( bFingerOwningTouchInteraction.IsSet() && HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()) )
1075       Записывает в LastScrollTime значение FSlateApplication::Get().GetCurrentTime()
1076       Вызывает InertialScrollManager.AddScrollSample(-ScrollByAmountScreen, FSlateApplication::Get().GetCurrentTime())
1077       Вызывает ScrollBy(MyGeometry, -ScrollByAmountLocal, EAllowOverscroll::Yes, false)
1079       Записывает в Reply значение bConsumePointerInput ? FReply::Handled() : SWidget::OnMouseMove(MyGeometry, MouseEvent)
1083   Возвращает Reply
1085 Иначе
1087   Если ( MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && bAllowsRightClickDragScrolling)
1091     Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs(ScrollByAmountScreen)
1095     Если ( IsRightClickScrolling() )
1097       Вызывает InertialScrollManager.AddScrollSample(-ScrollByAmountScreen, FPlatformTime::Seconds())
1098       Объявляет — const bool bDidScroll = ScrollBy(MyGeometry, -ScrollByAmountLocal, AllowOverscroll, false);
1100       Объявляет — FReply Reply = bConsumePointerInput ? FReply::Handled() : SWidget::OnMouseMove(MyGeometry, MouseEvent);
1103       Если ( HasMouseCapture() == false )
1105         Вызывает Reply.CaptureMouse(AsShared()).UseHighPrecisionMouseMovement(AsShared())
1106         Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1107         Записывает в bShowSoftwareCursor значение true
1111       Если ( bDidScroll )
1113         Вызывает SetScrollComponentOnVector(SoftwareCursorPosition, GetScrollComponentFromVector(SoftwareCursorPosition) + ScrollByAmountLocal)
1116       Возвращает Reply
1121 Возвращает FReply::Unhandled()
```

<a id="sym-1558223"></a>

## SScrollBox::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1124 · function

```
void SScrollBox::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1124–1138

```
1126 Если (bEnableTouchScrolling && MouseEvent.IsTouchEvent())
1128   Если ( !bFingerOwningTouchInteraction.IsSet() )
1132     Если ( MyGeometry.IsUnderLocation(MouseEvent.GetLastScreenSpacePosition()) )
1134       Записывает в bFingerOwningTouchInteraction значение MouseEvent.GetPointerIndex()
```

<a id="sym-1558224"></a>

## SScrollBox::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1140 · function

```
void SScrollBox::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1140–1156

```
1142 Если ( HasMouseCapture() == false )
1145   Если ( AmountScrolledWhileRightMouseDown != 0 )
1147     Записывает в AmountScrolledWhileRightMouseDown значение 0
1148     Вызывает Invalidate(EInvalidateWidget::Layout)
1151   Если ( MouseEvent.IsTouchEvent() )
1153     Вызывает bFingerOwningTouchInteraction.Reset()
```

<a id="sym-1558225"></a>

## SScrollBox::OnMouseWheel

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1158 · function

```
FReply SScrollBox::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1158–1180

```
1160 Если ((ScrollBar->IsNeeded() && ConsumeMouseWheel != EConsumeMouseWheel::Never) || ConsumeMouseWheel == EConsumeMouseWheel::Always)
1163   Вызывает InertialScrollManager.ClearScrollVelocity()
1165   Объявляет — const bool bScrollWasHandled = ScrollBy(MyGeometry, -MouseEvent.GetWheelDelta() * GetGlobalScrollAmount() * WheelScrollMultiplier, EAllowOverscroll::No, bAnimateWheelScrolling);
1167   Если ( bScrollWasHandled && !bIsScrollingActiveTimerRegistered )
1170     Записывает в CachedGeometry значение MyGeometry
1171     Вызывает BeginInertialScrolling()
1174   Возвращает bScrollWasHandled ? FReply::Handled() : FReply::Unhandled()
1176 Иначе
1178   Возвращает FReply::Unhandled()
```

<a id="sym-1558226"></a>

## SScrollBox::OnAnalogValueChanged

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1182 · function

```
FReply SScrollBox::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 1182–1212

```
1184 Объявляет — const float AnalogInputThreshold = 0.2f;
1185 Если ((ScrollBar->IsNeeded() && ConsumeMouseWheel != EConsumeMouseWheel::Never) || ConsumeMouseWheel == EConsumeMouseWheel::Always)
1187   Объявляет — const FKey& AnalogKey = InAnalogInputEvent.GetKey();
1188   Объявляет — const float AnalogValue = InAnalogInputEvent.GetAnalogValue();
1191   Если (AnalogKey != AnalogMouseWheelKey || (AnalogValue < AnalogInputThreshold && AnalogValue > -AnalogInputThreshold))
1193     Возвращает FReply::Unhandled()
1197   Вызывает InertialScrollManager.ClearScrollVelocity()
1199   Объявляет — const float ScrollAmount = GetGlobalScrollAmount() * GetGlobalGamepadScrollMultiplier() * WheelScrollMultiplier;
1200   Объявляет — const bool bScrollWasHandled = ScrollBy(MyGeometry, -AnalogValue * ScrollAmount, EAllowOverscroll::No, bAnimateWheelScrolling);
1202   Если ( bScrollWasHandled && !bIsScrollingActiveTimerRegistered )
1205     Записывает в CachedGeometry значение MyGeometry
1206     Вызывает BeginInertialScrolling()
1209   Возвращает bScrollWasHandled ? FReply::Handled() : FReply::Unhandled()
1211 Возвращает FReply::Unhandled()
```

<a id="sym-1558227"></a>

## SScrollBox::ScrollBy

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1214 · function

```
bool SScrollBox::ScrollBy(const FGeometry & AllottedGeometry,float LocalScrollAmount,EAllowOverscroll Overscrolling,bool InAnimateScroll)
```

AST · строки 1214–1243

```
1216 Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
1218 Записывает в bAnimateScroll значение InAnimateScroll
1220 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
1221 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry( AllottedGeometry, ScrollPanel.ToSharedRef() );
1223 Объявляет — const float PreviousScrollOffset = DesiredScrollOffset;
1225 Если (LocalScrollAmount != 0 )
1227   Объявляет — const float ScrollMin = 0.0f;
1228   Объявляет — const float ScrollMax = FMath::Max(ContentSize - GetScrollComponentFromVector(ScrollPanelGeometry.GetLocalSize()), 0.0f);
1230   Если ( AllowOverscroll == EAllowOverscroll::Yes && Overscrolling == EAllowOverscroll::Yes && Overscroll.ShouldApplyOverscroll(DesiredScrollOffset == 0, DesiredScrollOffset == ScrollMax, LocalScrollAmount) )
1232     Вызывает Overscroll.ScrollBy(AllottedGeometry, LocalScrollAmount)
1234   Иначе
1236     Записывает в DesiredScrollOffset значение FMath::Clamp(DesiredScrollOffset + LocalScrollAmount, ScrollMin, ScrollMax)
1240 Вызывает OnUserScrolled.ExecuteIfBound(DesiredScrollOffset)
1242 Возвращает ConsumeMouseWheel == EConsumeMouseWheel::Always || DesiredScrollOffset != PreviousScrollOffset
```

<a id="sym-1558228"></a>

## SScrollBox::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1245 · function

```
FCursorReply SScrollBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1245–1256

```
1247 Если ( IsRightClickScrolling() )
1250   Возвращает FCursorReply::Cursor( EMouseCursor::None )
1252 Иначе
1254   Возвращает FCursorReply::Unhandled()
```

<a id="sym-1558229"></a>

## SScrollBox::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1258 · function

```
FReply SScrollBox::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 1258–1273

```
1260 Записывает в CachedGeometry значение MyGeometry
1262 Если ( HasMouseCaptureByUser(InTouchEvent.GetUserIndex(), InTouchEvent.GetPointerIndex()) )
1264   Вызывает ScrollBar->EndScrolling()
1265   Вызывает Invalidate(EInvalidateWidget::Layout)
1267   Вызывает BeginInertialScrolling()
1269   Возвращает bConsumePointerInput ? FReply::Handled().ReleaseMouseCapture() : SWidget::OnTouchEnded(MyGeometry, InTouchEvent).ReleaseMouseCapture()
1272 Возвращает FReply::Unhandled()
```

<a id="sym-1558230"></a>

## SScrollBox::OnMouseCaptureLost

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1275 · function

```
void SScrollBox::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 1275–1283

```
1277 Вызывает SCompoundWidget::OnMouseCaptureLost(CaptureLostEvent)
1278 Записывает в AmountScrolledWhileRightMouseDown значение 0
1279 Записывает в PendingScrollTriggerAmount значение 0
1280 Вызывает bFingerOwningTouchInteraction.Reset()
1281 Записывает в bTouchPanningCapture значение false
```

<a id="sym-1558231"></a>

## SScrollBox::OnNavigation

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1285 · function

```
FNavigationReply SScrollBox::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 1285–1304

```
1287 Объявляет — TSharedPtr<FNavigationMetaData> NavMetaData = GetMetaData<FNavigationMetaData>();
1288 Если (NavMetaData.IsValid())
1290   Объявляет — TInstancedStruct<FNavigationMethod>& NavigationMethodInstance = NavMetaData->GetMutableNavigationMethodStruct();
1291   Объявляет — FNavigationMethod* NavigationMethod = NavigationMethodInstance.IsValid() ? NavigationMethodInstance.GetMutablePtr() : nullptr;
1292   Если (NavigationMethod)
1294     Объявляет — TSharedPtr<SWidget> NextFocusableChild = ScrollBoxFocus::GetNextWidget(MyGeometry, GetScrollPanelContentSize(), AsShared(), InNavigationEvent.GetUserIndex(), InNavigationEvent.GetNavigationType(), *NavigationMethod);
1295     Если (NextFocusableChild.IsValid())
1297       Вызывает InternalScrollDescendantIntoView(MyGeometry, NextFocusableChild, false, NavigationDestination, NavigationScrollPadding)
1298       Возвращает FNavigationReply::Explicit(NextFocusableChild)
1303 Возвращает OnNavigation_Default(MyGeometry, InNavigationEvent)
```

<a id="sym-1558232"></a>

## SScrollBox::OnNavigation_Default

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1306 · function

```
FNavigationReply SScrollBox::OnNavigation_Default(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 1306–1387

```
1308 Объявляет — TSharedPtr<SWidget> FocusedChild;
1309 Объявляет — int32 FocusedChildIndex = -1;
1310 Объявляет — int32 FocusedChildDirection = 0;
1313 Объявляет — TPanelChildren<SScrollBox::FSlot>& Children = ScrollPanel->Children;
1314 Цикл — for ( int32 SlotIndex=0; SlotIndex < Children.Num(); ++SlotIndex )
1316   Если ( Children[SlotIndex].GetWidget()->HasUserFocus(InNavigationEvent.GetUserIndex()).IsSet() || Children[SlotIndex].GetWidget()->HasUserFocusedDescendants(InNavigationEvent.GetUserIndex()) )
1319     Записывает в FocusedChild значение Children[SlotIndex].GetWidget()
1320     Записывает в FocusedChildIndex значение SlotIndex
1321     Выходит из ближайшего цикла или switch — break;
1325 Если ( FocusedChild.IsValid() )
1327   Если ( Orientation == Orient_Vertical )
1329     Выбор ветви — switch ( InNavigationEvent.GetNavigationType() )
1331       Ветка EUINavigation::Up
1332         Записывает в FocusedChildDirection значение -1
1333         Выходит из ближайшего цикла или switch — break;
1334       Ветка EUINavigation::Down
1335         Записывает в FocusedChildDirection значение 1
1336         Выходит из ближайшего цикла или switch — break;
1337       Ветка default
1340         Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
1343   Иначе
1345     Выбор ветви — switch ( InNavigationEvent.GetNavigationType() )
1347       Ветка EUINavigation::Left
1348         Записывает в FocusedChildDirection значение -1
1349         Выходит из ближайшего цикла или switch — break;
1350       Ветка EUINavigation::Right
1351         Записывает в FocusedChildDirection значение 1
1352         Выходит из ближайшего цикла или switch — break;
1353       Ветка default
1356         Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
1362   Если ( FocusedChildDirection != 0 )
1364     Объявляет — TSharedPtr<SWidget> NextFocusableChild;
1367     Цикл — for ( int32 ChildIndex = FocusedChildIndex + FocusedChildDirection; ChildIndex >= 0 && ChildIndex < Children.Num(); ChildIndex += FocusedChildDirection )
1369       Объявляет — TSharedPtr<SWidget> PossiblyFocusableChild = GetKeyboardFocusableWidget(Children[ChildIndex].GetWidget());
1370       Если ( PossiblyFocusableChild.IsValid() )
1372         Записывает в NextFocusableChild значение PossiblyFocusableChild
1373         Выходит из ближайшего цикла или switch — break;
1378     Если ( NextFocusableChild.IsValid() )
1380       Вызывает InternalScrollDescendantIntoView(MyGeometry, NextFocusableChild, false, NavigationDestination, NavigationScrollPadding)
1381       Возвращает FNavigationReply::Explicit(NextFocusableChild)
1386 Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1558233"></a>

## SScrollBox::GetHitTestBoundingRect

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1389 · function

```
FSlateRect SScrollBox::GetHitTestBoundingRect() const
```

AST · строки 1389–1410

```
1391 Объявляет — const FGeometry WidgetGeo = GetPaintSpaceGeometry();
1392 Объявляет — FSlateRect RenderRect = WidgetGeo.GetRenderBoundingRect();
1394 Объявляет — const FVector2f ContentSize = GetScrollPanelContentSize();
1395 Объявляет — const FVector2f TransformedContentSize = WidgetGeo.GetAccumulatedLayoutTransform().TransformVector(ContentSize);
1397 Записывает в RenderRect.Bottom значение RenderRect.Top + TransformedContentSize.Y
1398 Записывает в RenderRect.Right значение RenderRect.Left + TransformedContentSize.X
1400 Если (Orientation == EOrientation::Orient_Vertical)
1402   Обновляет RenderRect.Top операцией -= с DesiredScrollOffset
1404 Иначе
1406   Обновляет RenderRect.Left операцией -= с DesiredScrollOffset
1409 Возвращает RenderRect
```

<a id="sym-1558234"></a>

## SScrollBox::OnAddedMetadata

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1412 · function

```
void SScrollBox::OnAddedMetadata(const TSharedRef<ISlateMetaData> & AddedMetaData)
```

AST · строки 1412–1418

```
1414 Если (AddedMetaData->IsOfType<FNavigationMetaData>())
1416   Записывает в bNavigationDataExists значение true
```

<a id="sym-1558235"></a>

## SScrollBox::OnRemovedMetadata

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1420 · function

```
void SScrollBox::OnRemovedMetadata(const TSharedRef<ISlateMetaData> & RemovedMetaData)
```

AST · строки 1420–1426

```
1422 Если (RemovedMetaData->IsOfType<FNavigationMetaData>())
1424   Записывает в bNavigationDataExists значение false
```

<a id="sym-1558236"></a>

## SScrollBox::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1428 · function

```
FReply SScrollBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1428–1436

```
1430 Если (OnScrollBoxFocusReceived.IsBound())
1432   Вызывает OnScrollBoxFocusReceived.ExecuteIfBound()
1433   Возвращает FReply::Handled()
1435 Возвращает FReply::Unhandled()
```

<a id="sym-1558237"></a>

## SScrollBox::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1438 · function

```
void SScrollBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление OnScrollBoxFocusLost.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1438–1441

```
1440 Вызывает OnScrollBoxFocusLost.ExecuteIfBound()
```

<a id="sym-1558238"></a>

## SScrollBox::OnFocusChanging

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1443 · function

```
void SScrollBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 1443–1453

```
1445 Если (ScrollWhenFocusChanges != EScrollWhenFocusChanges::NoScroll)
1447   Если (NewWidgetPath.IsValid() && NewWidgetPath.ContainsWidget(this))
1449     Вызывает ScrollDescendantIntoView(NewWidgetPath.GetLastWidget(), ScrollWhenFocusChanges == EScrollWhenFocusChanges::AnimatedScroll ? true : false, NavigationDestination, NavigationScrollPadding)
1452 Вызывает OnScrollBoxFocusChanging.ExecuteIfBound(PreviousFocusPath, NewWidgetPath)
```

<a id="sym-1558239"></a>

## SScrollBox::GetKeyboardFocusableWidget

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1455 · function

```
TSharedPtr<SWidget> SScrollBox::GetKeyboardFocusableWidget(TSharedPtr<SWidget> InWidget)
```

AST · строки 1455–1478

```
1457 Если (EVisibility::DoesVisibilityPassFilter(InWidget->GetVisibility(), EVisibility::Visible))
1459   Если (InWidget->SupportsKeyboardFocus())
1461     Возвращает InWidget
1463   Иначе
1465     Объявляет — FChildren* Children = InWidget->GetChildren();
1466     Цикл — for (int32 i = 0; i < Children->Num(); ++i)
1468       Объявляет — TSharedPtr<SWidget> ChildWidget = Children->GetChildAt(i);
1469       Объявляет — TSharedPtr<SWidget> FoucusableWidget = GetKeyboardFocusableWidget(ChildWidget);
1470       Если (FoucusableWidget.IsValid() && EVisibility::DoesVisibilityPassFilter(FoucusableWidget->GetVisibility(), EVisibility::Visible))
1472         Возвращает FoucusableWidget
1477 Возвращает nullptr
```

<a id="sym-1558240"></a>

## SScrollBox::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1480 · function

```
int32 SScrollBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1480–1500

```
1482 Объявляет — int32 NewLayerId = SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
1484 Если ( !bShowSoftwareCursor )
1486   Возвращает NewLayerId
1489 Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab"));
1490 Объявляет — const FVector2f CursorSize = Brush->ImageSize / AllottedGeometry.Scale;
1492 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++NewLayerId, AllottedGeometry.ToPaintGeometry( CursorSize, FSlateLayoutTransform(SoftwareCursorPosition - (CursorSize *.5f )) ), Brush )
1499 Возвращает NewLayerId
```

<a id="sym-1558241"></a>

## SScrollBox::ScrollBar_OnUserScrolled

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1502 · function

```
void SScrollBox::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

AST · строки 1502–1514

```
1504 Записывает в bAnimateScroll значение false
1506 Объявляет — const float ContentSize = GetScrollComponentFromVector(GetScrollPanelContentSize());
1507 Объявляет — const FGeometry ScrollPanelGeometry = FindChildGeometry(CachedGeometry, ScrollPanel.ToSharedRef());
1510 Записывает в DesiredScrollOffset значение FMath::Min(InScrollOffsetFraction * ContentSize, ContentSize - GetScrollComponentFromVector(ScrollPanelGeometry.GetLocalSize()))
1511 Вызывает OnUserScrolled.ExecuteIfBound(DesiredScrollOffset)
1513 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558242"></a>

## SScrollBox::ScrollBar_OnScrollBarVisibilityChanged

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1516 · function

```
void SScrollBox::ScrollBar_OnScrollBarVisibilityChanged(EVisibility NewVisibility)
```

Передаёт управление OnScrollBarVisibilityChanged.ExecuteIfBound с аргументами NewVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 1516–1519

```
1518 Вызывает OnScrollBarVisibilityChanged.ExecuteIfBound(NewVisibility)
```

<a id="sym-1558243"></a>

## SScrollBox::GetStartShadowOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1523 · function

```
FSlateColor SScrollBox::GetStartShadowOpacity() const
```

AST · строки 1523–1529

```
1526 Объявляет — const float ShadowOpacity = FMath::Clamp( ScrollPanel->PhysicalOffset/ShadowFadeDistance, 0.0f, 1.0f);
1528 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, ShadowOpacity)
```

<a id="sym-1558244"></a>

## SScrollBox::GetEndShadowOpacity

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1531 · function

```
FSlateColor SScrollBox::GetEndShadowOpacity() const
```

AST · строки 1531–1537

```
1534 Объявляет — const float ShadowOpacity = (ScrollBar->DistanceFromBottom() * GetScrollComponentFromVector(GetScrollPanelContentSize()) / ShadowFadeDistance);
1536 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, ShadowOpacity)
```

<a id="sym-1558245"></a>

## SScrollBox::CanUseInertialScroll

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1539 · function

```
bool SScrollBox::CanUseInertialScroll(float ScrollAmount) const
```

AST · строки 1539–1546

```
1541 Объявляет — const auto CurrentOverscroll = Overscroll.GetOverscroll(CachedGeometry);
1545 Возвращает CurrentOverscroll == 0.f || FMath::Sign(CurrentOverscroll) != FMath::Sign(ScrollAmount)
```

<a id="sym-1558246"></a>

## SScrollBox::GetAllowOverscroll

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1548 · function

```
EAllowOverscroll SScrollBox::GetAllowOverscroll() const
```

AST · строки 1548–1551

```
1550 Возвращает AllowOverscroll
```

<a id="sym-1558247"></a>

## SScrollBox::SetAllowOverscroll

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1553 · function

```
void SScrollBox::SetAllowOverscroll(EAllowOverscroll NewAllowOverscroll)
```

AST · строки 1553–1561

```
1555 Записывает в AllowOverscroll значение NewAllowOverscroll
1557 Если (AllowOverscroll == EAllowOverscroll::No)
1559   Вызывает Overscroll.ResetOverscroll()
```

<a id="sym-1558248"></a>

## SScrollBox::SetAnimateWheelScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1563 · function

```
void SScrollBox::SetAnimateWheelScrolling(bool bInAnimateWheelScrolling)
```

Выполняет присваивание bAnimateWheelScrolling из bInAnimateWheelScrolling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1563–1566

```
1565 Записывает в bAnimateWheelScrolling значение bInAnimateWheelScrolling
```

<a id="sym-1558249"></a>

## SScrollBox::SetScrollingAnimationInterpolationSpeed

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1568 · function

```
void SScrollBox::SetScrollingAnimationInterpolationSpeed(float NewScrollingAnimationInterpolationSpeed)
```

Выполняет присваивание ScrollingAnimationInterpolationSpeed из NewScrollingAnimationInterpolationSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1568–1571

```
1570 Записывает в ScrollingAnimationInterpolationSpeed значение NewScrollingAnimationInterpolationSpeed
```

<a id="sym-1558250"></a>

## SScrollBox::SetWheelScrollMultiplier

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1573 · function

```
void SScrollBox::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

Выполняет присваивание WheelScrollMultiplier из NewWheelScrollMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1573–1576

```
1575 Записывает в WheelScrollMultiplier значение NewWheelScrollMultiplier
```

<a id="sym-1558251"></a>

## SScrollBox::SetIsTouchScrollingEnabled

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1578 · function

```
void SScrollBox::SetIsTouchScrollingEnabled(const bool bInEnableTouchScrolling)
```

AST · строки 1578–1582

```
1580 Записывает в bEnableTouchScrolling значение bInEnableTouchScrolling
1581 Вызывает ensureMsgf(!bFingerOwningTouchInteraction.IsSet(), TEXT("TouchScrollingEnabled flag should not be changed while scrolling."))
```

<a id="sym-1558252"></a>

## SScrollBox::SetScrollWhenFocusChanges

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1584 · function

```
void SScrollBox::SetScrollWhenFocusChanges(EScrollWhenFocusChanges NewScrollWhenFocusChanges)
```

Выполняет присваивание ScrollWhenFocusChanges из NewScrollWhenFocusChanges. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1584–1587

```
1586 Записывает в ScrollWhenFocusChanges значение NewScrollWhenFocusChanges
```

<a id="sym-1558253"></a>

## SScrollBox::BeginInertialScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1589 · function

```
void SScrollBox::BeginInertialScrolling()
```

AST · строки 1589–1598

```
1591 Если ( !UpdateInertialScrollHandle.IsValid() )
1593   Записывает в bIsScrolling значение true
1594   Записывает в bIsScrollingActiveTimerRegistered значение true
1595   Записывает в UpdateInertialScrollHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SScrollBox::UpdateInertialScroll))
1596   Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
```

<a id="sym-1558254"></a>

## SScrollBox::EndInertialScrolling

Source/Runtime/Slate/Private/Widgets/Layout/SScrollBox.cpp, строка 1600 · function

```
void SScrollBox::EndInertialScrolling()
```

AST · строки 1600–1616

```
1602 Записывает в bIsScrolling значение false
1603 Записывает в bIsScrollingActiveTimerRegistered значение false
1604 Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
1605 Если ( UpdateInertialScrollHandle.IsValid() )
1607   Вызывает UnRegisterActiveTimer(UpdateInertialScrollHandle.ToSharedRef())
1608   Вызывает UpdateInertialScrollHandle.Reset()
1612 Вызывает InertialScrollManager.ClearScrollVelocity()
1615 Записывает в DesiredScrollOffset значение ScrollPanel->PhysicalOffset
```

<a id="sym-1558255"></a>

## SSeparator::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSeparator.cpp, строка 9 · function

```
void SSeparator::Construct(const FArguments & InArgs)
```

AST · строки 9–20

```
11 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(InArgs._SeparatorImage) .Padding(0.0f) .BorderBackgroundColor(InArgs._ColorAndOpacity) )
18 Записывает в Orientation значение InArgs._Orientation
19 Записывает в Thickness значение InArgs._Thickness
```

<a id="sym-1558256"></a>

## SSeparator::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SSeparator.cpp, строка 22 · function

```
FVector2D SSeparator::ComputeDesiredSize(float) const
```

AST · строки 22–26

```
24 Объявляет — const float Length = 16.0f;
25 Возвращает (Orientation == Orient_Horizontal) ? FVector2D(Length, Thickness) : FVector2D(Thickness, Length)
```

<a id="sym-1558257"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SSpacer.cpp, строка 5 · function

```
SLATE_IMPLEMENT_WIDGET(SSpacer)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, SpacerSize, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 5–9

```
8 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, SpacerSize, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558258"></a>

## SSpacer::SSpacer

Source/Runtime/Slate/Private/Widgets/Layout/SSpacer.cpp, строка 11 · function

```
SSpacer::SSpacer()
```

AST · строки 11–17

```
12 Инициализирует — : SpacerSize(*this, FVector2D::ZeroVector) , bIsSpacerSizeBound(false)
15 Вызывает SetCanTick(false)
16 Записывает в bCanSupportFocus значение false
```

<a id="sym-1558259"></a>

## SSpacer::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSpacer.cpp, строка 19 · function

```
void SSpacer::Construct(const FArguments & InArgs)
```

Передаёт управление SetSize с аргументами InArgs._Size. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SetSize(InArgs._Size)
```

<a id="sym-1558260"></a>

## SSpacer::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SSpacer.cpp, строка 25 · function

```
int32 SSpacer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–29

```
28 Возвращает LayerId
```

<a id="sym-1558261"></a>

## SSpacer::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SSpacer.cpp, строка 31 · function

```
FVector2D SSpacer::ComputeDesiredSize(float) const
```

Возвращает результат SpacerSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает SpacerSize.Get()
```

<a id="sym-1558262"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SSplitter)
```

Границы Ctags · строки 9–14

```
12 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
13 Вызывает FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1558263"></a>

## SSplitter::FSlot::FSlot

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 16 · function

```
SSplitter::FSlot::FSlot()
```

Границы Ctags · строки 16–22

```
21 Пустое тело функции.
```

<a id="sym-1558264"></a>

## SSplitter::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 24 · function

```
void SSplitter::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 24–41

```
26 Вызывает TWidgetSlotWithAttributeSupport<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
28 Вызывает SetSizingRule( MoveTemp(InArgs._SizeRule) )
29 Вызывает SetSizeValue( MoveTemp(InArgs._Value) )
30 Вызывает SetMinSize( MoveTemp(InArgs._MinSize) )
32 Если (InArgs._Resizable.IsSet())
34   Записывает в bIsResizable значение InArgs._Resizable.GetValue()
37 Если (InArgs._OnSlotResized.IsBound())
39   Записывает в OnSlotResized_Handler значение MoveTemp(InArgs._OnSlotResized)
```

<a id="sym-1558265"></a>

## SSplitter::FSlot::RegisterAttributes

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 43 · function

```
void SSplitter::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 43–50

```
45 Вызывает TWidgetSlotWithAttributeSupport<FSlot>::RegisterAttributes(AttributeInitializer)
47 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION(FSlot, AttributeInitializer, SizingRule, EInvalidateWidgetReason::Layout)
48 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION(FSlot, AttributeInitializer, SizeValue, EInvalidateWidgetReason::Layout)
49 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION(FSlot, AttributeInitializer, MinSizeValue, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558266"></a>

## SSplitter::FSlot::SetSizeValue

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 52 · function

```
void SSplitter::FSlot::SetSizeValue(TAttribute<float> InValue)
```

Границы Ctags · строки 52–55

```
54 Вызывает SizeValue.Assign(*this, MoveTemp(InValue))
```

<a id="sym-1558267"></a>

## SSplitter::FSlot::SetSizingRule

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 57 · function

```
void SSplitter::FSlot::SetSizingRule(TAttribute<ESizeRule> InSizeRule)
```

Границы Ctags · строки 57–60

```
59 Вызывает SizingRule.Assign(*this, MoveTemp(InSizeRule))
```

<a id="sym-1558268"></a>

## SSplitter::FSlot::SetMinSize

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 62 · function

```
void SSplitter::FSlot::SetMinSize(TAttribute<float> InMinSize)
```

Границы Ctags · строки 62–65

```
64 Вызывает MinSizeValue.Assign(*this, MoveTemp(InMinSize))
```

<a id="sym-1558269"></a>

## SSplitter::FSlot::CanBeResized

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 67 · function

```
bool SSplitter::FSlot::CanBeResized() const
```

Границы Ctags · строки 67–78

```
69 Объявляет — const ESizeRule CurrentSizingRule = SizingRule.Get();
70 Если (CurrentSizingRule == SSplitter::ESizeRule::FractionOfParent)
72   Возвращает !bIsResizable.IsSet() || bIsResizable.GetValue()
74 Иначе
76   Возвращает bIsResizable.IsSet() && bIsResizable.GetValue() && OnSlotResized_Handler.IsBound()
```

<a id="sym-1558270"></a>

## SSplitter::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 80 · function

```
SSplitter::FSlot::FSlotArguments SSplitter::Slot()
```

AST · строки 80–83

```
82 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1558271"></a>

## SSplitter::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 85 · function

```
SSplitter::FScopedWidgetSlotArguments SSplitter::AddSlot(int32 AtIndex)
```

AST · строки 85–88

```
87 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Children, AtIndex }
```

<a id="sym-1558272"></a>

## SSplitter::SlotAt

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 90 · function

```
SSplitter::FSlot & SSplitter::SlotAt(int32 SlotIndex)
```

Возвращает результат индексирования Children значением SlotIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 90–93

```
92 Возвращает Children[SlotIndex]
```

<a id="sym-1558273"></a>

## SSplitter::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 95 · function

```
int32 SSplitter::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

Возвращает результат Children.Remove с аргументами SlotWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Children.Remove(SlotWidget)
```

<a id="sym-1558274"></a>

## SSplitter::RemoveAt

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 100 · function

```
void SSplitter::RemoveAt(int32 IndexToRemove)
```

Передаёт управление Children.RemoveAt с аргументами  IndexToRemove . Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Children.RemoveAt( IndexToRemove )
```

<a id="sym-1558275"></a>

## SSplitter::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 105 · function

```
void SSplitter::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Children.Empty()
```

<a id="sym-1558276"></a>

## SSplitter::NumSlots

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 110 · function

```
int32 SSplitter::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Children.Num()
```

<a id="sym-1558277"></a>

## SSplitter::IsValidSlotIndex

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 115 · function

```
bool SSplitter::IsValidSlotIndex(int32 Index) const
```

Возвращает результат Children.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Children.IsValidIndex(Index)
```

<a id="sym-1558278"></a>

## SSplitter::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 125 · function

```
void SSplitter::Construct(const SSplitter::FArguments & InArgs)
```

AST · строки 125–142

```
127 Вызывает check(InArgs._Style)
129 Записывает в OnHandleHovered значение InArgs._OnHandleHovered
130 Записывает в OnSplitterFinishedResizing значение InArgs._OnSplitterFinishedResizing
131 Записывает в ResizeMode значение InArgs._ResizeMode
132 Записывает в PhysicalSplitterHandleSize значение InArgs._PhysicalSplitterHandleSize
133 Записывает в HitDetectionSplitterHandleSize значение InArgs._HitDetectionSplitterHandleSize
134 Записывает в Orientation значение InArgs._Orientation
135 Записывает в HoveredHandleIndex значение INDEX_NONE
136 Вызывает HighlightedHandleIndex.Assign(*this, InArgs._HighlightedHandleIndex)
137 Записывает в bIsResizing значение false
138 Записывает в Style значение InArgs._Style
139 Записывает в OnGetMaxSlotSize значение InArgs._OnGetMaxSlotSize
140 Записывает в MinSplitterChildLength значение InArgs._MinimumSlotHeight
141 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1558279"></a>

## SSplitter::ArrangeChildrenForLayout

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 144 · function

```
TArray<FLayoutGeometry> SSplitter::ArrangeChildrenForLayout(const FGeometry & AllottedGeometry) const
```

AST · строки 144–282

```
146 Объявляет — TArray<FLayoutGeometry> ResultGeometries;
147 Вызывает ResultGeometries.Empty(Children.Num())
149 Объявляет — const int32 AxisIndex = (Orientation == Orient_Horizontal) ? 0 : 1;
166 Объявляет — int32 NumNonCollapsedChildren = 0;
167 Объявляет — int32 NumResizeableChildren = 0;
168 Объявляет — float CoefficientTotal = 0;
170 Объявляет — float NonResizableSpace = 0;
171 Объявляет — float MinResizableSpace = 0;
173 Объявляет — auto IsSlotCollapsed = [](const FSlot& Slot) { return Slot.GetWidget()->GetVisibility() == EVisibility::Collapsed; };
178 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
180   Объявляет — const FSlot& CurSlot = Children[ChildIndex];
181   Если (IsSlotCollapsed(CurSlot))
183     Переходит к следующей итерации — continue;
186   Операция — ++NumNonCollapsedChildren
188   Если (CurSlot.GetSizingRule() == SSplitter::SizeToContent)
190     Обновляет NonResizableSpace операцией += с CurSlot.GetWidget()->GetDesiredSize()[AxisIndex]
192   Иначе
194     Обновляет MinResizableSpace операцией += с FMath::Max(MinSplitterChildLength, CurSlot.GetMinSize())
195     Обновляет CoefficientTotal операцией += с CurSlot.GetSizeValue()
200 Объявляет — const float SpaceNeededForHandles = FMath::Max(0, NumNonCollapsedChildren - 1) * PhysicalSplitterHandleSize;
201 Объявляет — const float ResizableSpace = AllottedGeometry.Size.Component(AxisIndex) - SpaceNeededForHandles - NonResizableSpace;
203 Объявляет — TArray<float, FConcurrentLinearArrayAllocator> SlotSizes;
204 Вызывает SlotSizes.Empty(Children.Num())
206 Объявляет — float ExtraRequiredSpace = 0;
209 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
211   Объявляет — const FSlot& CurSlot = Children[ChildIndex];
214   Если (IsSlotCollapsed(CurSlot))
216     Вызывает SlotSizes.Add(0)
217     Переходит к следующей итерации — continue;
220   Объявляет — float ChildSpace;
222   Если (CurSlot.GetSizingRule() == SSplitter::SizeToContent)
224     Записывает в ChildSpace значение CurSlot.GetWidget()->GetDesiredSize()[AxisIndex]
226   Иначе
228     Записывает в ChildSpace значение ResizableSpace * CurSlot.GetSizeValue() / CoefficientTotal - ExtraRequiredSpace
229     Записывает в ExtraRequiredSpace значение 0
234   Если (ResizableSpace >= MinResizableSpace)
236     Объявляет — const float ClampedSpace = ClampChild(CurSlot, ChildSpace);
237     Объявляет — float CurrentRequiredSpace = ClampedSpace - ChildSpace;
239     Цикл — for (int32 PrevIndex = ChildIndex - 1; PrevIndex >= 0 && CurrentRequiredSpace > 0; --PrevIndex)
241       Если (Children[PrevIndex].GetSizingRule() == SSplitter::FractionOfParent && !IsSlotCollapsed(CurSlot))
243         Объявляет — const float MinChildSize = FMath::Max(MinSplitterChildLength, Children[PrevIndex].GetMinSize());
244         Объявляет — const float AvailableSpace = SlotSizes[PrevIndex] - MinChildSize;
245         Если (AvailableSpace > 0)
247           Объявляет — const float SpaceToSteal = FMath::Min(AvailableSpace, CurrentRequiredSpace);
248           Обновляет SlotSizes[PrevIndex] операцией -= с SpaceToSteal
249           Обновляет CurrentRequiredSpace операцией -= с SpaceToSteal
254     Если (CurrentRequiredSpace > 0)
257       Записывает в ExtraRequiredSpace значение CurrentRequiredSpace
260     Записывает в ChildSpace значение ClampedSpace
263   Вызывает SlotSizes.Add(ChildSpace)
267 Объявляет — float Offset = 0;
268 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
270   Объявляет — const FVector2D ChildOffset = Orientation == Orient_Horizontal ? FVector2D(Offset, 0) : FVector2D(0, Offset);
271   Объявляет — const FVector2D ChildSize = Orientation == Orient_Horizontal ? FVector2D(SlotSizes[ChildIndex], AllottedGeometry.Size.Y) : FVector2D(AllottedGeometry.Size.X, SlotSizes[ChildIndex]);
272   Вызывает ResultGeometries.Emplace(FSlateLayoutTransform(ChildOffset), ChildSize)
275   Если (!IsSlotCollapsed(Children[ChildIndex]))
277     Обновляет Offset операцией += с FMath::RoundToInt(SlotSizes[ChildIndex] + PhysicalSplitterHandleSize)
281 Возвращает ResultGeometries
```

<a id="sym-1558280"></a>

## SSplitter::ArrangeChildrenForLayout::__anon2c849e580102

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 174 · function

```
SSplitter::ArrangeChildrenForLayout::__anon2c849e580102(const FSlot& Slot)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает Slot.GetWidget()->GetVisibility() == EVisibility::Collapsed
```

<a id="sym-1558281"></a>

## SSplitter::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 288 · function

```
void SSplitter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 288–297

```
290 Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(AllottedGeometry);
293 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
295   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( Children[ChildIndex].GetWidget(), LayoutChildren[ChildIndex] ) )
```

<a id="sym-1558282"></a>

## SSplitter::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 300 · function

```
int32 SSplitter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 300–376

```
302 Объявляет — FArrangedChildren ArrangedChildren( EVisibility::Visible );
303 Вызывает ArrangeChildren( AllottedGeometry, ArrangedChildren )
305 Объявляет — int32 MaxLayerId = PaintArrangedChildren( Args, ArrangedChildren, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
307 Объявляет — const FSlateBrush* NormalHandleBrush = &Style->HandleNormalBrush;
310 Обновляет MaxLayerId операцией += с 1
313 Объявляет — auto FindArrangedHandleIndex = [this, &ArrangedChildren](int32 HandleIndex) { if (HandleIndex == INDEX_NONE || ArrangedChildren.Num() == Children.Num()) { return HandleIndex; } const TSharedRef<SWidget>& HoveredChildToFind = Children[HandleIndex].GetWidget(); return ArrangedChildren.IndexOfByPredicate([&HoveredChildToFind](const FArrangedWidget& InArrangedWidget) { return InArrangedWidget.Widget == HoveredChildToFind; }); };
327 Объявляет — int32 ArrangedHoveredHandleIndex = FindArrangedHandleIndex(HoveredHandleIndex);
328 Объявляет — int32 ArrangedHighlightedHandleIndex = FindArrangedHandleIndex(HighlightedHandleIndex.Get());
330 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num() - 1; ++ChildIndex)
332   Объявляет — const FGeometry& GeometryAfterSplitter = ArrangedChildren[ FMath::Clamp(ChildIndex + 1, 0, ArrangedChildren.Num()-1) ].Geometry;
334   Объявляет — const float HalfHitDetectionSplitterHandleSize = FMath::RoundToFloat(HitDetectionSplitterHandleSize / 2.0f);
335   Объявляет — const float HalfPhysicalSplitterHandleSize = PhysicalSplitterHandleSize;
337   Объявляет — FVector2f HandleSize;
338   Объявляет — FVector2f HandlePosition;
339   Если (Orientation == Orient_Horizontal)
341     Вызывает HandleSize.Set( PhysicalSplitterHandleSize, GeometryAfterSplitter.Size.Y )
342     Вызывает HandlePosition.Set( -PhysicalSplitterHandleSize/*-(HalfHitDetectionSplitterHandleSize + HalfPhysicalSplitterHandleSize)*/, 0 )
344   Иначе
346     Вызывает HandleSize.Set( GeometryAfterSplitter.Size.X, PhysicalSplitterHandleSize )
347     Вызывает HandlePosition.Set( 0, -PhysicalSplitterHandleSize/*-(HalfHitDetectionSplitterHandleSize + HalfPhysicalSplitterHandleSize) */)
350   Если (ArrangedHoveredHandleIndex == ChildIndex || ArrangedHighlightedHandleIndex == ChildIndex)
353     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, GeometryAfterSplitter.ToPaintGeometry(HandleSize, FSlateLayoutTransform(1.0f, TransformPoint(1.0f, HandlePosition))), NormalHandleBrush, ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * Style->HandleHighlightBrush.TintColor.GetSpecifiedColor() )
362   Иначе
364     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, GeometryAfterSplitter.ToPaintGeometry(HandleSize, FSlateLayoutTransform(1.0f, TransformPoint(1.0f, HandlePosition))), &Style->HandleHighlightBrush, ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * NormalHandleBrush->TintColor.GetSpecifiedColor() )
375 Возвращает MaxLayerId
```

<a id="sym-1558283"></a>

## SSplitter::OnPaint::__anon2c849e580202

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 314 · function

```
SSplitter::OnPaint::__anon2c849e580202(int32 HandleIndex)
```

Лямбда AST · строки 314–325

```
313 Захват лямбды — [this, &ArrangedChildren]
315 Если (HandleIndex == INDEX_NONE || ArrangedChildren.Num() == Children.Num())
317   Возвращает HandleIndex
320 Объявляет — const TSharedRef<SWidget>& HoveredChildToFind = Children[HandleIndex].GetWidget();
321 Возвращает ArrangedChildren.IndexOfByPredicate([&HoveredChildToFind](const FArrangedWidget& InArrangedWidget) { return InArrangedWidget.Widget == HoveredChildToFind; })
```

<a id="sym-1558284"></a>

## SSplitter::OnPaint::__anon2c849e580202::__anon2c849e580302

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 322 · function

```
SSplitter::OnPaint::__anon2c849e580202::__anon2c849e580302(const FArrangedWidget& InArrangedWidget)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [&HoveredChildToFind]
323 Возвращает InArrangedWidget.Widget == HoveredChildToFind
```

<a id="sym-1558285"></a>

## ComputeDesiredSizeForSplitter

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 379 · function

```
FVector2D ComputeDesiredSizeForSplitter(const float PhysicalSplitterHandleSize,const TPanelChildren<SSplitter::FSlot> & Children)
```

AST · строки 379–417

```
381 Объявляет — FVector2D MyDesiredSize(0, 0);
383 Объявляет — int32 NumNonCollapsed = 0;
384 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
386   Объявляет — const SSplitter::FSlot& CurSlot = Children[ChildIndex];
387   Объявляет — const EVisibility ChildVisibility = CurSlot.GetWidget()->GetVisibility();
388   Если ( ChildVisibility != EVisibility::Collapsed )
390     Операция — ++NumNonCollapsed
392     Объявляет — FVector2D ChildDesiredSize( CurSlot.GetWidget()->GetDesiredSize() );
393     Если ( Orientation == Orient_Horizontal )
395       Обновляет MyDesiredSize.X операцией += с ChildDesiredSize.X
396       Записывает в MyDesiredSize.Y значение FMath::Max(ChildDesiredSize.Y, MyDesiredSize.Y)
398     Иначе
400       Записывает в MyDesiredSize.X значение FMath::Max(ChildDesiredSize.X, MyDesiredSize.X)
401       Обновляет MyDesiredSize.Y операцией += с ChildDesiredSize.Y
406 Объявляет — float SpaceNeededForHandles = FMath::Max(0, NumNonCollapsed-1) * PhysicalSplitterHandleSize;
407 Если (Orientation == Orient_Horizontal)
409   Обновляет MyDesiredSize.X операцией += с SpaceNeededForHandles
411 Иначе
413   Обновляет MyDesiredSize.Y операцией += с SpaceNeededForHandles
416 Возвращает MyDesiredSize
```

<a id="sym-1558286"></a>

## SSplitter::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 423 · function

```
FVector2D SSplitter::ComputeDesiredSize(float) const
```

AST · строки 423–430

```
425 Объявляет — FVector2D MyDesiredSize = (Orientation == Orient_Horizontal) ? ComputeDesiredSizeForSplitter<Orient_Horizontal>( PhysicalSplitterHandleSize, Children ) : ComputeDesiredSizeForSplitter<Orient_Vertical>( PhysicalSplitterHandleSize, Children );
429 Возвращает MyDesiredSize
```

<a id="sym-1558287"></a>

## SSplitter::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 439 · function

```
FChildren * SSplitter::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 439–442

```
441 Возвращает &Children
```

<a id="sym-1558288"></a>

## SSplitter::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 452 · function

```
FReply SSplitter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 452–463

```
454 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HoveredHandleIndex != INDEX_NONE )
456   Записывает в bIsResizing значение true
457   Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
459 Иначе
461   Возвращает FReply::Unhandled()
```

<a id="sym-1558289"></a>

## SSplitter::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 473 · function

```
FReply SSplitter::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 473–483

```
475 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsResizing == true )
477   Вызывает OnSplitterFinishedResizing.ExecuteIfBound()
479   Записывает в bIsResizing значение false
480   Возвращает FReply::Handled().ReleaseMouseCapture()
482 Возвращает FReply::Unhandled()
```

<a id="sym-1558290"></a>

## SSplitter::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 493 · function

```
FReply SSplitter::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 493–533

```
495 Объявляет — const FVector2D LocalMousePosition = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
497 Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(MyGeometry);
499 Если (bIsResizing)
501   Если (!MouseEvent.GetCursorDelta().IsZero())
503     Вызывает HandleResizingByMousePosition(Orientation, PhysicalSplitterHandleSize, ResizeMode, HoveredHandleIndex, LocalMousePosition, Children, LayoutChildren )
506   Возвращает FReply::Handled()
508 Иначе
511   Объявляет — int32 PreviousHoveredHandleIndex = HoveredHandleIndex;
513   Записывает в HoveredHandleIndex значение (Orientation == Orient_Horizontal) ? GetHandleBeingResizedFromMousePosition<Orient_Horizontal>( PhysicalSplitterHandleSize, HitDetectionSplitterHandleSize, LocalMousePosition, LayoutChildren ) : GetHandleBeingResizedFromMousePosition<Orient_Vertical>( PhysicalSplitterHandleSize, HitDetectionSplitterHandleSize, LocalMousePosition, LayoutChildren )
517   Если (HoveredHandleIndex != INDEX_NONE)
519     Если (FindResizeableSlotBeforeHandle(HoveredHandleIndex, Children) <= INDEX_NONE || FindResizeableSlotAfterHandle(HoveredHandleIndex, Children) >= Children.Num())
521       Записывает в HoveredHandleIndex значение INDEX_NONE
525   Если (HoveredHandleIndex != PreviousHoveredHandleIndex)
527     Вызывает OnHandleHovered.ExecuteIfBound(HoveredHandleIndex)
530   Возвращает FReply::Unhandled()
```

<a id="sym-1558291"></a>

## SSplitter::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 535 · function

```
FReply SSplitter::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 535–552

```
537 Если (OnGetMaxSlotSize.IsBound())
539   Объявляет — FVector2D MaxSlotSize = OnGetMaxSlotSize.Execute(HoveredHandleIndex);
541   Если (!MaxSlotSize.IsZero())
543     Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(InMyGeometry);
545     Вызывает HandleResizingBySize(Orientation, PhysicalSplitterHandleSize, ResizeMode, HoveredHandleIndex, MaxSlotSize, Children, LayoutChildren)
547     Возвращает FReply::Handled()
551 Возвращает SWidget::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-1558292"></a>

## SSplitter::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 554 · function

```
void SSplitter::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 554–567

```
556 Объявляет — int32 PreviousHoveredHandleIndex = HoveredHandleIndex;
558 Если (!bIsResizing)
560   Записывает в HoveredHandleIndex значение INDEX_NONE
563 Если (HoveredHandleIndex != PreviousHoveredHandleIndex)
565   Вызывает OnHandleHovered.ExecuteIfBound(HoveredHandleIndex)
```

<a id="sym-1558293"></a>

## SSplitter::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 574 · function

```
FCursorReply SSplitter::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 574–603

```
576 Если (bIsResizing)
578   Возвращает Orientation == Orient_Horizontal ? FCursorReply::Cursor( EMouseCursor::ResizeLeftRight ) : FCursorReply::Cursor( EMouseCursor::ResizeUpDown )
583 Объявляет — const FVector2D LocalMousePosition = MyGeometry.AbsoluteToLocal( CursorEvent.GetScreenSpacePosition() );
585 Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(MyGeometry);
588 Объявляет — const int32 CurrentHoveredHandleIndex = (Orientation == Orient_Horizontal) ? GetHandleBeingResizedFromMousePosition<Orient_Horizontal>( PhysicalSplitterHandleSize, HitDetectionSplitterHandleSize, LocalMousePosition, LayoutChildren ) : GetHandleBeingResizedFromMousePosition<Orient_Vertical>( PhysicalSplitterHandleSize, HitDetectionSplitterHandleSize, LocalMousePosition, LayoutChildren );
592 Если (CurrentHoveredHandleIndex != INDEX_NONE && Children[CurrentHoveredHandleIndex].CanBeResized())
595   Возвращает Orientation == Orient_Horizontal ? FCursorReply::Cursor( EMouseCursor::ResizeLeftRight ) : FCursorReply::Cursor( EMouseCursor::ResizeUpDown )
599 Иначе
601   Возвращает FCursorReply::Unhandled()
```

<a id="sym-1558294"></a>

## SSplitter::SetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 610 · function

```
void SSplitter::SetOrientation(EOrientation NewOrientation)
```

AST · строки 610–617

```
612 Если (Orientation != NewOrientation)
614   Записывает в Orientation значение NewOrientation
615   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558295"></a>

## SSplitter::GetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 622 · function

```
EOrientation SSplitter::GetOrientation() const
```

AST · строки 622–625

```
624 Возвращает Orientation
```

<a id="sym-1558296"></a>

## SSplitter::SSplitter

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 628 · function

```
SSplitter::SSplitter()
```

AST · строки 628–636

```
629 Инициализирует — : Children(this) , HoveredHandleIndex(INDEX_NONE) , HighlightedHandleIndex(*this, INDEX_NONE) , bIsResizing( false ) , Orientation( Orient_Horizontal ) , Style( nullptr )
635 Пустое тело функции.
```

<a id="sym-1558297"></a>

## SSplitter::FindResizeableSlotBeforeHandle

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 639 · function

```
int32 SSplitter::FindResizeableSlotBeforeHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children)
```

AST · строки 639–651

```
643 Объявляет — int32 SlotBeforeDragHandle = DraggedHandle;
644 Цикл с условием — while (SlotBeforeDragHandle >= 0 && (Children[SlotBeforeDragHandle].GetWidget()->GetVisibility() == EVisibility::Collapsed || !Children[SlotBeforeDragHandle].CanBeResized()))
647   Операция — --SlotBeforeDragHandle
650 Возвращает SlotBeforeDragHandle
```

<a id="sym-1558298"></a>

## SSplitter::FindResizeableSlotAfterHandle

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 654 · function

```
int32 SSplitter::FindResizeableSlotAfterHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children)
```

AST · строки 654–668

```
656 Объявляет — const int32 NumChildren = Children.Num();
660 Объявляет — int32 SlotAfterDragHandle = DraggedHandle+1;
661 Цикл с условием — while (SlotAfterDragHandle < NumChildren && (Children[SlotAfterDragHandle].GetWidget()->GetVisibility() == EVisibility::Collapsed || !Children[SlotAfterDragHandle].CanBeResized()))
664   Операция — ++SlotAfterDragHandle
667 Возвращает SlotAfterDragHandle
```

<a id="sym-1558299"></a>

## SSplitter::FindAllResizeableSlotsAfterHandle

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 671 · function

```
void SSplitter::FindAllResizeableSlotsAfterHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children,TArray<int32,FConcurrentLinearArrayAllocator> & OutSlotIndicies)
```

AST · строки 671–684

```
673 Объявляет — const int32 NumChildren = Children.Num();
675 Цикл — for (int SlotIndex = DraggedHandle+1; SlotIndex < NumChildren; SlotIndex++)
677   Если (Children[ SlotIndex ].GetWidget()->GetVisibility() == EVisibility::Collapsed || !Children[ SlotIndex ].CanBeResized())
679     Переходит к следующей итерации — continue;
682   Вызывает OutSlotIndicies.Add( SlotIndex )
```

<a id="sym-1558300"></a>

## SSplitter::HandleResizingDelta

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 686 · function

```
void SSplitter::HandleResizingDelta(EOrientation SplitterOrientation,const float InPhysicalSplitterHandleSize,const ESplitterResizeMode::Type InResizeMode,int32 DraggedHandle,float Delta,TPanelChildren<FSlot> & InChildren,const TArray<FLayoutGeometry> & ChildGeometries)
```

AST · строки 686–831

```
688 Объявляет — const int32 NumChildren = InChildren.Num();
689 Объявляет — const int32 AxisIndex = (SplitterOrientation == Orient_Horizontal) ? 0 : 1;
695 Объявляет — TArray<int32, FConcurrentLinearArrayAllocator> SlotsAfterDragHandleIndices;
696 Вызывает SlotsAfterDragHandleIndices.Reserve(NumChildren)
697 Если (InResizeMode == ESplitterResizeMode::FixedPosition)
699   Объявляет — int32 SlotAfterDragHandle = FindResizeableSlotAfterHandle(DraggedHandle, Children);
701   Если (InChildren.IsValidIndex(SlotAfterDragHandle))
703     Вызывает SlotsAfterDragHandleIndices.Add(SlotAfterDragHandle)
706 Иначе
706   Если (InResizeMode == ESplitterResizeMode::Fill || InResizeMode == ESplitterResizeMode::FixedSize)
708     Вызывает FindAllResizeableSlotsAfterHandle( DraggedHandle, InChildren, /*OUT*/ SlotsAfterDragHandleIndices )
711 Объявляет — const int32 NumSlotsAfterDragHandle = SlotsAfterDragHandleIndices.Num();
712 Если (NumSlotsAfterDragHandle > 0)
714   Операция — struct FSlotInfo { FSlot* Slot; const FLayoutGeometry* Geometry; float NewSize; }
721   Объявляет — TArray<FSlotInfo, FConcurrentLinearArrayAllocator> SlotsAfterDragHandle;
722   Вызывает SlotsAfterDragHandle.Reserve(NumSlotsAfterDragHandle)
723   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlotsAfterDragHandle; SlotIndex++)
725     Объявляет — FSlotInfo SlotInfo;
727     Записывает в SlotInfo.Slot значение &InChildren[ SlotsAfterDragHandleIndices[ SlotIndex ] ]
728     Записывает в SlotInfo.Geometry значение &ChildGeometries[ SlotsAfterDragHandleIndices[ SlotIndex ] ]
729     Записывает в SlotInfo.NewSize значение ClampChild(*SlotInfo.Slot, SlotInfo.Geometry->GetSizeInParentSpace().Component( AxisIndex ))
731     Вызывает SlotsAfterDragHandle.Add( SlotInfo )
735   Объявляет — const int32 SlotBeforeDragHandle = FindResizeableSlotBeforeHandle(DraggedHandle, InChildren);
736   Вызывает check(InChildren.IsValidIndex(SlotBeforeDragHandle))
737   Объявляет — FSlot& PrevChild = InChildren[SlotBeforeDragHandle];
738   Объявляет — const FLayoutGeometry& PrevChildGeom = ChildGeometries[SlotBeforeDragHandle];
741   Объявляет — const float PrevChildLength = PrevChildGeom.GetSizeInParentSpace().Component(AxisIndex);
742   Объявляет — float NewPrevChildLength = ClampChild(PrevChild, PrevChildLength + Delta);
743   Записывает в Delta значение NewPrevChildLength - PrevChildLength
746   Объявляет — float UnusedDelta = Delta;
748   Цикл — for (int32 DistributionCount = 0; DistributionCount < NumSlotsAfterDragHandle && UnusedDelta != 0; DistributionCount++)
750     Объявляет — float DividedDelta = InResizeMode != ESplitterResizeMode::FixedSize ? UnusedDelta / NumSlotsAfterDragHandle : UnusedDelta;
753     Записывает в UnusedDelta значение 0
755     Объявляет — int32 SlotIndex = 0;
757     Если (InResizeMode == ESplitterResizeMode::FixedSize)
759       Записывает в SlotIndex значение NumSlotsAfterDragHandle - 1
762     Цикл — for (/*SlotIndex*/; SlotIndex < NumSlotsAfterDragHandle; SlotIndex++)
764       Объявляет — FSlotInfo& SlotInfo = SlotsAfterDragHandle[SlotIndex];
765       Объявляет — float CurrentSize = SlotInfo.NewSize;
766       Записывает в SlotInfo.NewSize значение ClampChild(*SlotInfo.Slot, CurrentSize - DividedDelta)
770       Обновляет UnusedDelta операцией += с SlotInfo.NewSize - (CurrentSize - DividedDelta)
774   Записывает в Delta значение Delta - UnusedDelta
777   Записывает в NewPrevChildLength значение ClampChild(PrevChild, PrevChildLength + Delta)
782   Объявляет — float TotalStretchLength = 0.f;
783   Объявляет — float TotalStretchCoefficients = 0.f;
785   Если (PrevChild.GetSizingRule() == ESizeRule::FractionOfParent)
787     Записывает в TotalStretchLength значение NewPrevChildLength
788     Записывает в TotalStretchCoefficients значение PrevChild.GetSizeValue()
791   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlotsAfterDragHandle; SlotIndex++)
793     Объявляет — const FSlotInfo& SlotInfo = SlotsAfterDragHandle[SlotIndex];
795     Если (SlotInfo.Slot->GetSizingRule() == ESizeRule::FractionOfParent)
797       Обновляет TotalStretchLength операцией += с SlotInfo.NewSize
798       Обновляет TotalStretchCoefficients операцией += с SlotInfo.Slot->GetSizeValue()
802   Объявляет — auto SetSize = [](FSlot& Slot, float TotalStretchCoefficients, float NewLength, float TotalLength) { if (Slot.GetSizingRule() == ESizeRule::FractionOfParent) { float NewFillSize = TotalLength > 0.f ? (TotalStretchCoefficients * (NewLength / TotalLength)) : TotalStretchCoefficients; if (Slot.OnSlotResized().IsBound()) { Slot.OnSlotResized().Execute(NewFillSize); } else { Slot.SetSizeValue(NewFillSize); } } else { ensure(Slot.OnSlotResized().IsBound()); Slot.OnSlotResized().ExecuteIfBound(NewLength); } };
823   Вызывает SetSize(PrevChild, TotalStretchCoefficients, NewPrevChildLength, TotalStretchLength)
824   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlotsAfterDragHandle; SlotIndex++)
826     Объявляет — const FSlotInfo& SlotInfo = SlotsAfterDragHandle[ SlotIndex ];
827     Вызывает SetSize(*(SlotInfo.Slot), TotalStretchCoefficients, SlotInfo.NewSize, TotalStretchLength)
```

<a id="sym-1558301"></a>

## SSplitter::HandleResizingDelta::__anon2c849e580402

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 803 · function

```
SSplitter::HandleResizingDelta::__anon2c849e580402(FSlot& Slot, float TotalStretchCoefficients, float NewLength, float TotalLength)
```

Лямбда AST · строки 803–821

```
802 Захват лямбды — []
804 Если (Slot.GetSizingRule() == ESizeRule::FractionOfParent)
806   Объявляет — float NewFillSize = TotalLength > 0.f ? (TotalStretchCoefficients * (NewLength / TotalLength)) : TotalStretchCoefficients;
807   Если (Slot.OnSlotResized().IsBound())
809     Вызывает Slot.OnSlotResized().Execute(NewFillSize)
811   Иначе
813     Вызывает Slot.SetSizeValue(NewFillSize)
816 Иначе
818   Вызывает ensure(Slot.OnSlotResized().IsBound())
819   Вызывает Slot.OnSlotResized().ExecuteIfBound(NewLength)
```

<a id="sym-1558302"></a>

## SSplitter::HandleResizingBySize

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 833 · function

```
void SSplitter::HandleResizingBySize(EOrientation SplitterOrientation,const float InPhysicalSplitterHandleSize,const ESplitterResizeMode::Type InResizeMode,int32 DraggedHandle,const FVector2D & InDesiredSize,TPanelChildren<FSlot> & InChildren,const TArray<FLayoutGeometry> & ChildGeometries)
```

AST · строки 833–841

```
835 Объявляет — const int32 AxisIndex = (SplitterOrientation == Orient_Horizontal) ? 0 : 1;
837 Объявляет — float CurrentSlotSize = ChildGeometries[DraggedHandle].GetSizeInParentSpace().Component(AxisIndex);
838 Объявляет — float Delta = InDesiredSize.Component(AxisIndex) - CurrentSlotSize;
840 Вызывает HandleResizingDelta(SplitterOrientation, InPhysicalSplitterHandleSize, InResizeMode, DraggedHandle, Delta, InChildren, ChildGeometries)
```

<a id="sym-1558303"></a>

## SSplitter::HandleResizingByMousePosition

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 843 · function

```
void SSplitter::HandleResizingByMousePosition(EOrientation SplitterOrientation,const float InPhysicalSplitterHandleSize,const ESplitterResizeMode::Type InResizeMode,int32 DraggedHandle,const FVector2D & LocalMousePos,TPanelChildren<FSlot> & InChildren,const TArray<FLayoutGeometry> & ChildGeometries)
```

AST · строки 843–851

```
845 Объявляет — const int32 AxisIndex = (SplitterOrientation == Orient_Horizontal) ? 0 : 1;
847 Объявляет — const float HandlePos = ChildGeometries[DraggedHandle+1].GetLocalToParentTransform().GetTranslation().Component(AxisIndex) - InPhysicalSplitterHandleSize / 2;
848 Объявляет — float Delta = LocalMousePos.Component(AxisIndex) - HandlePos;
850 Вызывает HandleResizingDelta(SplitterOrientation, InPhysicalSplitterHandleSize, InResizeMode, DraggedHandle, Delta, InChildren, ChildGeometries)
```

<a id="sym-1558304"></a>

## SSplitter::ClampChild

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 858 · function

```
float SSplitter::ClampChild(const FSlot & ChildSlot,float ProposedSize) const
```

AST · строки 858–863

```
860 Объявляет — float ClampedSize = FMath::Max(MinSplitterChildLength, ProposedSize);
861 Записывает в ClampedSize значение FMath::Max(ChildSlot.GetMinSize(), ProposedSize)
862 Возвращает ClampedSize
```

<a id="sym-1558305"></a>

## SSplitter::GetHandleBeingResizedFromMousePosition

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 867 · function

```
int32 SSplitter::GetHandleBeingResizedFromMousePosition(float InPhysicalSplitterHandleSize,float HitDetectionSplitterHandleSize,FVector2D LocalMousePos,const TArray<FLayoutGeometry> & ChildGeometries)
```

AST · строки 867–888

```
869 Объявляет — const int32 AxisIndex = (SplitterOrientation == Orient_Horizontal) ? 0 : 1;
870 Объявляет — const float HalfHitDetectionSplitterHandleSize = ( HitDetectionSplitterHandleSize / 2 );
871 Объявляет — const float HalfPhysicalSplitterHandleSize = ( InPhysicalSplitterHandleSize / 2 );
874 Цикл — for ( int32 ChildIndex = 1; ChildIndex < ChildGeometries.Num(); ++ChildIndex )
876   Объявляет — FSlateRect PrevChildRect = ChildGeometries[ChildIndex - 1].GetRectInParentSpace();
877   Объявляет — FVector2D NextChildOffset = ChildGeometries[ChildIndex].GetOffsetInParentSpace();
878   Объявляет — float PrevBound = PrevChildRect.GetTopLeft().Component(AxisIndex) + PrevChildRect.GetSize().Component(AxisIndex) - HalfHitDetectionSplitterHandleSize + HalfPhysicalSplitterHandleSize;
879   Объявляет — float NextBound = NextChildOffset.Component(AxisIndex) + HalfHitDetectionSplitterHandleSize - HalfPhysicalSplitterHandleSize;
881   Если ( LocalMousePos.Component(AxisIndex) > PrevBound && LocalMousePos.Component(AxisIndex) < NextBound )
883     Возвращает ChildIndex - 1
887 Возвращает INDEX_NONE
```

<a id="sym-1558306"></a>

## SSplitter2x2::FSlot::FSlot

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 897 · function

```
SSplitter2x2::FSlot::FSlot(const TSharedRef<SWidget> & InWidget)
```

Границы Ctags · строки 897–902

```
900 Пустое тело функции.
```

<a id="sym-1558307"></a>

## SSplitter2x2::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 904 · function

```
void SSplitter2x2::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArg)
```

Границы Ctags · строки 904–911

```
906 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArg))
907 Если (InArg._Percentage.IsSet())
909   Записывает в PercentageAttribute значение MoveTemp(InArg._Percentage)
```

<a id="sym-1558308"></a>

## SSplitter2x2::SSplitter2x2

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 913 · function

```
SSplitter2x2::SSplitter2x2()
```

AST · строки 913–916

```
914 Инициализирует — : Children(this)
915 Пустое тело функции.
```

<a id="sym-1558309"></a>

## SSplitter2x2::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 918 · function

```
void SSplitter2x2::Construct(const FArguments & InArgs)
```

AST · строки 918–931

```
920 Вызывает Children.AddSlot(FSlot::FSlotArguments(MakeUnique<FSlot>(InArgs._TopLeft.Widget)))
921 Вызывает Children.AddSlot(FSlot::FSlotArguments(MakeUnique<FSlot>(InArgs._BottomLeft.Widget)))
922 Вызывает Children.AddSlot(FSlot::FSlotArguments(MakeUnique<FSlot>(InArgs._TopRight.Widget)))
923 Вызывает Children.AddSlot(FSlot::FSlotArguments(MakeUnique<FSlot>(InArgs._BottomRight.Widget)))
925 Записывает в Style значение InArgs._Style
927 Записывает в SplitterHandleSize значение 5.0f
928 Записывает в MinSplitterChildLength значение 20.0f
929 Записывает в bIsResizing значение false
930 Записывает в ResizingAxisMask значение EResizingAxis::None
```

<a id="sym-1558310"></a>

## SSplitter2x2::ArrangeChildrenForLayout

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 933 · function

```
TArray<FLayoutGeometry> SSplitter2x2::ArrangeChildrenForLayout(const FGeometry & AllottedGeometry) const
```

AST · строки 933–973

```
935 Вызывает check( Children.Num() == 4 )
937 Объявляет — TArray<FLayoutGeometry> Result;
938 Вызывает Result.Empty(Children.Num())
940 Объявляет — int32 NumNonCollapsedChildren = 0;
941 Объявляет — FVector2D CoefficientTotal(0,0);
944 Объявляет — const FVector2D SpaceAllottedForChildren = AllottedGeometry.GetLocalSize() - FVector2D(SplitterHandleSize, SplitterHandleSize);
947 Объявляет — FVector2D Offset(0,0);
949 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
951   Объявляет — const FSlot& CurSlot = Children[ChildIndex];
955   Объявляет — const FVector2D ChildSpace = SpaceAllottedForChildren * CurSlot.GetPercentage();
958   Вызывает Result.Emplace(FSlateLayoutTransform(Offset), ChildSpace)
961   Если ( ChildIndex == 1 )
964     Записывает в Offset.Y значение 0.0f
965     Обновляет Offset операцией += с FVector2D( ChildSpace.X + SplitterHandleSize, 0)
967   Иначе
969     Обновляет Offset операцией += с FVector2D( 0, ChildSpace.Y + SplitterHandleSize )
972 Возвращает Result
```

<a id="sym-1558311"></a>

## SSplitter2x2::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 975 · function

```
void SSplitter2x2::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 975–986

```
977 Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(AllottedGeometry);
979 Цикл — for (int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex)
981   Объявляет — const FSlot& CurSlot = Children[ChildIndex];
984   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( Children[ChildIndex].GetWidget(), LayoutChildren[ChildIndex] ) )
```

<a id="sym-1558312"></a>

## SSplitter2x2::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 988 · function

```
int32 SSplitter2x2::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 988–1028

```
990 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
991 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
993 Объявляет — int32 MaxLayerId = PaintArrangedChildren(Args, ArrangedChildren, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
995 Объявляет — const FVector2D LocalMousePos = GetTickSpaceGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
997 Объявляет — EResizingAxis HoveredAxis = CalculateResizingAxis(GetTickSpaceGeometry(), LocalMousePos);
1001 Объявляет — const FVector2D HorizontalSplitterPos(0, ArrangedChildren[0].Geometry.GetLocalSize().Y);
1002 Объявляет — const FVector2D HorizontalSplitterSize(AllottedGeometry.GetLocalSize().X, ArrangedChildren[1].Geometry.Position.Y - ArrangedChildren[0].Geometry.GetLocalSize().Y);
1004 Объявляет — const FSlateBrush* HorizontalBrush = EnumHasAnyFlags(HoveredAxis, EResizingAxis::UpDownMask) || EnumHasAnyFlags(ResizingAxisMask, EResizingAxis::UpDownMask) ? &Style->HandleHighlightBrush : &Style->HandleNormalBrush;
1006 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, AllottedGeometry.ToPaintGeometry(HorizontalSplitterSize, FSlateLayoutTransform(HorizontalSplitterPos)), HorizontalBrush, ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * HorizontalBrush->TintColor.GetSpecifiedColor())
1014 Объявляет — const FVector2D VerticalSplitterPos(ArrangedChildren[0].Geometry.GetLocalSize().X,0);
1015 Объявляет — const FVector2D VerticalSplitterSize(ArrangedChildren[2].Geometry.Position.X - ArrangedChildren[0].Geometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y);
1017 Объявляет — const FSlateBrush* VerticalBrush = EnumHasAnyFlags(HoveredAxis, EResizingAxis::LeftRightMask) || EnumHasAnyFlags(ResizingAxisMask, EResizingAxis::LeftRightMask) ? &Style->HandleHighlightBrush : &Style->HandleNormalBrush;
1019 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, AllottedGeometry.ToPaintGeometry(VerticalSplitterSize, FSlateLayoutTransform(VerticalSplitterPos)), VerticalBrush, ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * VerticalBrush->TintColor.GetSpecifiedColor())
1027 Возвращает MaxLayerId
```

<a id="sym-1558313"></a>

## SSplitter2x2::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1030 · function

```
FVector2D SSplitter2x2::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100,100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1033

```
1032 Возвращает FVector2D(100,100)
```

<a id="sym-1558314"></a>

## SSplitter2x2::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1036 · function

```
FChildren * SSplitter2x2::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 1036–1039

```
1038 Возвращает &Children
```

<a id="sym-1558315"></a>

## SSplitter2x2::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1042 · function

```
FReply SSplitter2x2::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1042–1057

```
1044 Объявляет — FReply Reply = FReply::Unhandled();
1045 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
1047   Объявляет — const FVector2D LocalMousePos = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
1048   Записывает в ResizingAxisMask значение CalculateResizingAxis( MyGeometry, LocalMousePos )
1049   Если (ResizingAxisMask != EResizingAxis::None )
1051     Записывает в bIsResizing значение true
1052     Записывает в Reply значение FReply::Handled().CaptureMouse( SharedThis(this) )
1056 Возвращает Reply
```

<a id="sym-1558316"></a>

## SSplitter2x2::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1060 · function

```
FReply SSplitter2x2::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1060–1069

```
1062 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsResizing == true )
1064   Записывает в bIsResizing значение false
1065   Записывает в ResizingAxisMask значение EResizingAxis::None
1066   Возвращает FReply::Handled().ReleaseMouseCapture()
1068 Возвращает FReply::Unhandled()
```

<a id="sym-1558317"></a>

## SSplitter2x2::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1072 · function

```
FReply SSplitter2x2::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1072–1084

```
1074 Объявляет — const FVector2D LocalMousePos = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
1076 Если ( bIsResizing && this->HasMouseCapture() )
1078   Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(MyGeometry);
1079   Вызывает ResizeChildren( MyGeometry, LayoutChildren, LocalMousePos )
1080   Возвращает FReply::Handled()
1083 Возвращает FReply::Unhandled()
```

<a id="sym-1558318"></a>

## SSplitter2x2::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1086 · function

```
FCursorReply SSplitter2x2::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1086–1106

```
1088 Объявляет — const FVector2D LocalMousePos = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition());
1089 Объявляет — EResizingAxis HoveredAxis = CalculateResizingAxis(GetTickSpaceGeometry(), LocalMousePos);
1091 Если (EnumHasAnyFlags(HoveredAxis, EResizingAxis::CrossMask) || EnumHasAnyFlags(ResizingAxisMask, EResizingAxis::CrossMask))
1093   Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
1095 Иначе
1095   Если (EnumHasAnyFlags(HoveredAxis,EResizingAxis::LeftRightMask) || EnumHasAnyFlags(ResizingAxisMask, EResizingAxis::LeftRightMask) )
1097     Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
1099   Иначе
1099     Если (EnumHasAnyFlags(HoveredAxis, EResizingAxis::UpDownMask) || EnumHasAnyFlags(ResizingAxisMask, EResizingAxis::UpDownMask))
1101       Возвращает FCursorReply::Cursor( EMouseCursor::ResizeUpDown )
1105 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1558319"></a>

## SSplitter2x2::ResizeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1108 · function

```
void SSplitter2x2::ResizeChildren(const FGeometry & MyGeometry,const TArray<FLayoutGeometry> & ArrangedChildren,const FVector2D & LocalMousePos)
```

AST · строки 1108–1197

```
1111 Объявляет — const FVector2D HandlePos = ArrangedChildren[3].GetOffsetInParentSpace() - (FVector2D( SplitterHandleSize , SplitterHandleSize ) * .5f);
1112 Объявляет — FVector2D Delta = LocalMousePos - HandlePos;
1114 Объявляет — FVector2D TopLeftSize = ArrangedChildren[0].GetSizeInParentSpace();
1115 Объявляет — FVector2D BotLeftSize = ArrangedChildren[1].GetSizeInParentSpace();
1116 Объявляет — FVector2D TopRightSize = ArrangedChildren[2].GetSizeInParentSpace();
1117 Объявляет — FVector2D BotRightSize = ArrangedChildren[3].GetSizeInParentSpace();
1119 Объявляет — FSlot& TopLeft = Children[0];
1120 Объявляет — FSlot& BotLeft = Children[1];
1121 Объявляет — FSlot& TopRight = Children[2];
1122 Объявляет — FSlot& BotRight = Children[3];
1124 Если (ResizingAxisMask == EResizingAxis::LeftRightMask )
1127   Записывает в Delta.Y значение 0
1129 Иначе
1129   Если (ResizingAxisMask == EResizingAxis::UpDownMask )
1132     Записывает в Delta.X значение 0
1136 Объявляет — FVector2D NewSizeTL;
1137 Объявляет — FVector2D NewSizeBL;
1138 Объявляет — FVector2D NewSizeTR;
1139 Объявляет — FVector2D NewSizeBR;
1141 Если ( ResizingAxisMask == EResizingAxis::LeftRightMask)
1143   Записывает в NewSizeTL значение TopLeftSize + Delta
1144   Записывает в NewSizeBL значение BotLeftSize + Delta
1145   Записывает в NewSizeTR значение TopRightSize - Delta
1146   Записывает в NewSizeBR значение BotRightSize - Delta
1148 Иначе
1148   Если ( ResizingAxisMask == EResizingAxis::UpDownMask)
1150     Записывает в NewSizeTL значение TopLeftSize + Delta
1151     Записывает в NewSizeBL значение BotLeftSize - Delta
1152     Записывает в NewSizeTR значение TopRightSize + Delta
1153     Записывает в NewSizeBR значение BotRightSize - Delta
1155   Иначе
1158     Записывает в NewSizeTL.X значение TopLeftSize.X + Delta.X
1159     Записывает в NewSizeBL.X значение BotLeftSize.X + Delta.X
1162     Ветка препроцессора — #if PLATFORM_ANDROID_X64
1163       Объявляет — volatile float workaround = 0.0f;
1164       Записывает в NewSizeTR.X значение TopRightSize.X - Delta.X + workaround
1165       Ветка препроцессора — #else
1166         Записывает в NewSizeTR.X значение TopRightSize.X - Delta.X
1169     Записывает в NewSizeBR.X значение BotRightSize.X - Delta.X
1172     Записывает в NewSizeTL.Y значение TopLeftSize.Y + Delta.Y
1173     Записывает в NewSizeBL.Y значение BotLeftSize.Y - Delta.Y
1174     Записывает в NewSizeTR.Y значение TopRightSize.Y + Delta.Y
1175     Записывает в NewSizeBR.Y значение BotRightSize.Y - Delta.Y
1180 Записывает в NewSizeTL.X значение FMath::Max(MinSplitterChildLength, NewSizeTL.X)
1181 Записывает в NewSizeBL.X значение FMath::Max(MinSplitterChildLength, NewSizeBL.X)
1182 Записывает в NewSizeTR.X значение FMath::Max(MinSplitterChildLength, NewSizeTR.X)
1183 Записывает в NewSizeBR.X значение FMath::Max(MinSplitterChildLength, NewSizeBR.X)
1185 Записывает в NewSizeTL.Y значение FMath::Max(MinSplitterChildLength, NewSizeTL.Y)
1186 Записывает в NewSizeBL.Y значение FMath::Max(MinSplitterChildLength, NewSizeBL.Y)
1187 Записывает в NewSizeTR.Y значение FMath::Max(MinSplitterChildLength, NewSizeTR.Y)
1188 Записывает в NewSizeBR.Y значение FMath::Max(MinSplitterChildLength, NewSizeBR.Y)
1191 Объявляет — FVector2D TotalLength = NewSizeTL+NewSizeBR;
1192 Вызывает TopLeft.SetPercentage( NewSizeTL / TotalLength )
1193 Вызывает TopRight.SetPercentage( NewSizeTR / TotalLength )
1194 Вызывает BotLeft.SetPercentage( NewSizeBL / TotalLength )
1195 Вызывает BotRight.SetPercentage( NewSizeBR / TotalLength )
```

<a id="sym-1558320"></a>

## SSplitter2x2::CalculateResizingAxis

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1199 · function

```
EResizingAxis SSplitter2x2::CalculateResizingAxis(const FGeometry & MyGeometry,const FVector2D & LocalMousePos) const
```

AST · строки 1199–1240

```
1201 Объявляет — EResizingAxis Axis = EResizingAxis::None;
1203 Объявляет — TArray<FLayoutGeometry> LayoutChildren = ArrangeChildrenForLayout(MyGeometry);
1206 Объявляет — bool bInCenter = true;
1208 Цикл — for ( int32 ChildIndex = 1; ChildIndex < LayoutChildren.Num(); ++ChildIndex )
1210   Объявляет — FLayoutGeometry& PrevChild = LayoutChildren[ChildIndex - 1];
1211   Объявляет — FLayoutGeometry& NextChild = LayoutChildren[ChildIndex];
1212   Объявляет — FVector2D PrevBound = PrevChild.GetOffsetInParentSpace() + PrevChild.GetSizeInParentSpace();
1213   Объявляет — FVector2D NextBound = NextChild.GetOffsetInParentSpace();
1215   Если ( LocalMousePos.X > PrevBound.X && LocalMousePos.X < NextBound.X )
1219     Записывает в Axis значение EResizingAxis::LeftRightMask
1221   Иначе
1221     Если ( LocalMousePos.Y > PrevBound.Y && LocalMousePos.Y < NextBound.Y )
1225       Записывает в Axis значение EResizingAxis::UpDownMask
1227     Иначе
1230       Записывает в bInCenter значение false
1234 Если ( bInCenter )
1236   Записывает в Axis значение EResizingAxis::CrossMask
1239 Возвращает Axis
```

<a id="sym-1558321"></a>

## SSplitter2x2::GetTopLeftContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1242 · function

```
TSharedRef<SWidget> SSplitter2x2::GetTopLeftContent()
```

AST · строки 1242–1245

```
1244 Возвращает Children[ 0 ].GetWidget()
```

<a id="sym-1558322"></a>

## SSplitter2x2::GetBottomLeftContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1248 · function

```
TSharedRef<SWidget> SSplitter2x2::GetBottomLeftContent()
```

AST · строки 1248–1251

```
1250 Возвращает Children[ 1 ].GetWidget()
```

<a id="sym-1558323"></a>

## SSplitter2x2::GetTopRightContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1254 · function

```
TSharedRef<SWidget> SSplitter2x2::GetTopRightContent()
```

AST · строки 1254–1257

```
1256 Возвращает Children[ 2 ].GetWidget()
```

<a id="sym-1558324"></a>

## SSplitter2x2::GetBottomRightContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1260 · function

```
TSharedRef<SWidget> SSplitter2x2::GetBottomRightContent()
```

AST · строки 1260–1263

```
1262 Возвращает Children[ 3 ].GetWidget()
```

<a id="sym-1558325"></a>

## SSplitter2x2::SetTopLeftContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1266 · function

```
void SSplitter2x2::SetTopLeftContent(TSharedRef<SWidget> TopLeftContent)
```

AST · строки 1266–1269

```
1268 Операция — Children[ 0 ][ TopLeftContent ]
```

<a id="sym-1558326"></a>

## SSplitter2x2::SetBottomLeftContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1272 · function

```
void SSplitter2x2::SetBottomLeftContent(TSharedRef<SWidget> BottomLeftContent)
```

AST · строки 1272–1275

```
1274 Операция — Children[ 1 ][ BottomLeftContent ]
```

<a id="sym-1558327"></a>

## SSplitter2x2::SetTopRightContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1278 · function

```
void SSplitter2x2::SetTopRightContent(TSharedRef<SWidget> TopRightContent)
```

AST · строки 1278–1281

```
1280 Операция — Children[ 2 ][ TopRightContent ]
```

<a id="sym-1558328"></a>

## SSplitter2x2::SetBottomRightContent

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1284 · function

```
void SSplitter2x2::SetBottomRightContent(TSharedRef<SWidget> BottomRightContent)
```

AST · строки 1284–1287

```
1286 Операция — Children[ 3 ][ BottomRightContent ]
```

<a id="sym-1558329"></a>

## SSplitter2x2::GetSplitterPercentages

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1289 · function

```
void SSplitter2x2::GetSplitterPercentages(TArray<FVector2D> & OutPercentages) const
```

AST · строки 1289–1296

```
1291 Вызывает OutPercentages.Reset(4)
1292 Цикл — for (int32 i = 0; i < 4; ++i)
1294   Вызывает OutPercentages.Add(Children[i].GetPercentage())
```

<a id="sym-1558330"></a>

## SSplitter2x2::SetSplitterPercentages

Source/Runtime/Slate/Private/Widgets/Layout/SSplitter.cpp, строка 1298 · function

```
void SSplitter2x2::SetSplitterPercentages(TArrayView<FVector2D> InPercentages)
```

AST · строки 1298–1305

```
1300 Объявляет — int32 MaxSize = FMath::Min(InPercentages.Num(), 4);
1301 Цикл — for (int32 i = 0; i < MaxSize; ++i)
1303   Вызывает Children[i].SetPercentage(InPercentages[i])
```

<a id="sym-1558331"></a>

## UE::Slate::Private::GetAdjustedIndex

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 10 · function

```
int32 UE::Slate::Private::GetAdjustedIndex(const int32 OriginalIndex,const TSet<int32> & CollapsedSet)
```

AST · строки 10–22

```
12 Объявляет — int32 ResultIndex = OriginalIndex;
13 Цикл — for (int32 CheckIndex = 0; CheckIndex < OriginalIndex; CheckIndex++)
15   Если (CollapsedSet.Contains(CheckIndex))
17     Операция — --ResultIndex
21 Возвращает ResultIndex
```

<a id="sym-1558332"></a>

## SUniformGridPanel::SUniformGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 26 · function

```
SUniformGridPanel::SUniformGridPanel()
```

AST · строки 26–32

```
27 Инициализирует — : Children(this) , SlotPadding(*this, FMargin(0.0f)) , MinDesiredSlotWidth(*this, 0.f) , MinDesiredSlotHeight(*this, 0.f)
31 Пустое тело функции.
```

<a id="sym-1558333"></a>

## SUniformGridPanel::~SUniformGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 34 · prototype

```
SUniformGridPanel::~SUniformGridPanel()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558334"></a>

## SUniformGridPanel::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 36 · function

```
SUniformGridPanel::FSlot::FSlotArguments SUniformGridPanel::Slot(int32 Column,int32 Row)
```

AST · строки 36–39

```
38 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>(Column, Row))
```

<a id="sym-1558335"></a>

## SUniformGridPanel::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 41 · function

```
void SUniformGridPanel::Construct(const FArguments & InArgs)
```

AST · строки 41–50

```
43 Вызывает SlotPadding.Assign(*this, InArgs._SlotPadding)
44 Записывает в NumColumns значение 0
45 Записывает в NumRows значение 0
46 Вызывает MinDesiredSlotWidth.Assign(*this, InArgs._MinDesiredSlotWidth)
47 Вызывает MinDesiredSlotHeight.Assign(*this, InArgs._MinDesiredSlotHeight)
49 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1558336"></a>

## SUniformGridPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 52 · function

```
void SUniformGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST с фрагментами · строки 52–79

```
54 Если ( Children.Num() > 0 )
56   Объявляет — const FVector2D CellSize(AllottedGeometry.GetLocalSize().X / NumColumns, AllottedGeometry.GetLocalSize().Y / NumRows);
57   Объявляет — const FMargin& CurrentSlotPadding(SlotPadding.Get());
58   Цикл — for ( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
60     Объявляет — const FSlot& Child = Children[ChildIndex];
61     Объявляет — const EVisibility ChildVisibility = Child.GetWidget()->GetVisibility();
62     Если ( ArrangedChildren.Accepts(ChildVisibility) )
66       Объявляет — AlignmentArrangeResult XAxisResult = AlignChild<Orient_Horizontal>(CellSize.X, Child, CurrentSlotPadding);
67       Объявляет — AlignmentArrangeResult YAxisResult = AlignChild<Orient_Vertical>(CellSize.Y, Child, CurrentSlotPadding);
69       Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild(Child.GetWidget(), FVector2D(CellSize.X * UE::Slate::Private::GetAdjustedIndex(Child.GetColumn(), CollapsedColumns) + XAxisResult.Offset, CellSize.Y * UE::Slate::Private::GetAdjustedIndex(Child.GetRow(), CollapsedRows) + YAxisResult.Offset), FVector2D(XAxisResult.Size, YAxisResult.Size) ))
```

<a id="sym-1558337"></a>

## SUniformGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 81 · function

```
FVector2D SUniformGridPanel::ComputeDesiredSize(float) const
```

AST · строки 81–143

```
83 Объявляет — FVector2D MaxChildDesiredSize = FVector2D::ZeroVector;
84 Объявляет — const FVector2D SlotPaddingDesiredSize = SlotPadding.Get().GetDesiredSize();
86 Объявляет — const float CachedMinDesiredSlotWidth = MinDesiredSlotWidth.Get();
87 Объявляет — const float CachedMinDesiredSlotHeight = MinDesiredSlotHeight.Get();
89 Записывает в NumColumns значение 0
90 Записывает в NumRows значение 0
92 Вызывает CollapsedColumns.Reset()
93 Вызывает CollapsedRows.Reset()
96 Объявляет — TSet<int32> VisibleColumns;
97 Объявляет — TSet<int32> VisibleRows;
99 Цикл — for (int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex)
101   Объявляет — const FSlot& Child = Children[ChildIndex];
104   Записывает в NumColumns значение FMath::Max(Child.GetColumn() + 1, NumColumns)
105   Записывает в NumRows значение FMath::Max(Child.GetRow() + 1, NumRows)
108   Если (Child.GetWidget()->GetVisibility() == EVisibility::Collapsed)
110     Если (!VisibleColumns.Contains(Child.GetColumn()))
112       Вызывает CollapsedColumns.Add(Child.GetColumn())
115     Если (!VisibleRows.Contains(Child.GetRow()))
117       Вызывает CollapsedRows.Add(Child.GetRow())
120     Переходит к следующей итерации — continue;
124   Вызывает CollapsedColumns.Remove(Child.GetColumn())
125   Вызывает CollapsedRows.Remove(Child.GetRow())
126   Вызывает VisibleColumns.Add(Child.GetColumn())
127   Вызывает VisibleRows.Add(Child.GetRow())
129   Объявляет — FVector2D ChildDesiredSize = Child.GetWidget()->GetDesiredSize() + SlotPaddingDesiredSize;
131   Записывает в ChildDesiredSize.X значение FMath::Max(ChildDesiredSize.X, CachedMinDesiredSlotWidth)
132   Записывает в ChildDesiredSize.Y значение FMath::Max(ChildDesiredSize.Y, CachedMinDesiredSlotHeight)
134   Записывает в MaxChildDesiredSize.X значение FMath::Max(MaxChildDesiredSize.X, ChildDesiredSize.X)
135   Записывает в MaxChildDesiredSize.Y значение FMath::Max(MaxChildDesiredSize.Y, ChildDesiredSize.Y)
139 Обновляет NumColumns операцией -= с CollapsedColumns.Num()
140 Обновляет NumRows операцией -= с CollapsedRows.Num()
142 Возвращает FVector2D( NumColumns*MaxChildDesiredSize.X, NumRows*MaxChildDesiredSize.Y )
```

<a id="sym-1558338"></a>

## SUniformGridPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 145 · function

```
FChildren * SUniformGridPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 145–148

```
147 Возвращает &Children
```

<a id="sym-1558339"></a>

## SUniformGridPanel::SetSlotPadding

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 150 · function

```
void SUniformGridPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

AST · строки 150–153

```
152 Вызывает SlotPadding.Assign(*this, MoveTemp(InSlotPadding))
```

<a id="sym-1558340"></a>

## SUniformGridPanel::SetMinDesiredSlotWidth

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 155 · function

```
void SUniformGridPanel::SetMinDesiredSlotWidth(TAttribute<float> InMinDesiredSlotWidth)
```

AST · строки 155–158

```
157 Вызывает MinDesiredSlotWidth.Assign(*this, MoveTemp(InMinDesiredSlotWidth))
```

<a id="sym-1558341"></a>

## SUniformGridPanel::SetMinDesiredSlotHeight

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 160 · function

```
void SUniformGridPanel::SetMinDesiredSlotHeight(TAttribute<float> InMinDesiredSlotHeight)
```

AST · строки 160–163

```
162 Вызывает MinDesiredSlotHeight.Assign(*this, MoveTemp(InMinDesiredSlotHeight))
```

<a id="sym-1558342"></a>

## SUniformGridPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 165 · function

```
SUniformGridPanel::FScopedWidgetSlotArguments SUniformGridPanel::AddSlot(int32 Column,int32 Row)
```

AST · строки 165–168

```
167 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(Column, Row), Children, INDEX_NONE }
```

<a id="sym-1558343"></a>

## SUniformGridPanel::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 170 · function

```
bool SUniformGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 170–173

```
172 Возвращает Children.Remove(SlotWidget) != INDEX_NONE
```

<a id="sym-1558344"></a>

## SUniformGridPanel::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformGridPanel.cpp, строка 175 · function

```
void SUniformGridPanel::ClearChildren()
```

AST · строки 175–180

```
177 Записывает в NumColumns значение 0
178 Записывает в NumRows значение 0
179 Вызывает Children.Empty()
```

<a id="sym-1558345"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 6 · function

```
SLATE_IMPLEMENT_WIDGET(SUniformWrapPanel)
```

Границы Ctags · строки 6–20

```
9 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
10 Вызывает FSlot::RegisterAttributes(Initializer)
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, SlotPadding, EInvalidateWidgetReason::Layout)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredSlotWidth, EInvalidateWidgetReason::Layout)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredSlotHeight, EInvalidateWidgetReason::Layout)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredSlotWidth, EInvalidateWidgetReason::Layout)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, NumColumnsOverride, EInvalidateWidgetReason::Layout)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredSlotHeight, EInvalidateWidgetReason::Layout)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HAlign, EInvalidateWidgetReason::Paint)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, EvenRowDistribution, EInvalidateWidgetReason::Paint)
```

<a id="sym-1558346"></a>

## SUniformWrapPanel::SUniformWrapPanel

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 22 · function

```
SUniformWrapPanel::SUniformWrapPanel()
```

AST · строки 22–33

```
23 Инициализирует — : Children(this) , SlotPadding(*this, FMargin(0.0f)) , NumColumnsOverride(*this, 0) , MinDesiredSlotWidth(*this, 0.f) , MinDesiredSlotHeight(*this, 0.f) , MaxDesiredSlotWidth(*this, FLT_MAX) , MaxDesiredSlotHeight(*this, FLT_MAX) , HAlign(*this, EHorizontalAlignment::HAlign_Left) , EvenRowDistribution(*this, false)
32 Пустое тело функции.
```

<a id="sym-1558347"></a>

## SUniformWrapPanel::~SUniformWrapPanel

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 35 · prototype

```
SUniformWrapPanel::~SUniformWrapPanel()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558348"></a>

## SUniformWrapPanel::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 37 · function

```
void SUniformWrapPanel::Construct(const FArguments & InArgs)
```

AST · строки 37–52

```
39 Вызывает SlotPadding.Assign(*this, InArgs._SlotPadding)
40 Записывает в NumColumns значение 0
41 Записывает в NumRows значение 0
42 Записывает в NumVisibleChildren значение 0
43 Вызывает MinDesiredSlotWidth.Assign(*this, InArgs._MinDesiredSlotWidth)
44 Вызывает MinDesiredSlotHeight.Assign(*this, InArgs._MinDesiredSlotHeight)
45 Вызывает MaxDesiredSlotWidth.Assign(*this, InArgs._MaxDesiredSlotWidth)
46 Вызывает NumColumnsOverride.Assign(*this, InArgs._NumColumnsOverride)
47 Вызывает MaxDesiredSlotHeight.Assign(*this, InArgs._MaxDesiredSlotHeight)
48 Вызывает HAlign.Assign(*this, InArgs._HAlign)
49 Вызывает EvenRowDistribution.Assign(*this, InArgs._EvenRowDistribution)
51 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1558349"></a>

## SUniformWrapPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 54 · function

```
void SUniformWrapPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST с фрагментами · строки 54–131

```
56 Если ( Children.Num() > 0)
58   Объявляет — FVector2D CellSize = ComputeUniformCellSize();
59   Записывает в NumColumns значение NumColumnsOverride.Get() != 0 ? NumColumnsOverride.Get() : FMath::Max(1, FMath::Min(NumVisibleChildren, FMath::FloorToInt( AllottedGeometry.GetLocalSize().X / CellSize.X )))
62   Записывает в NumRows значение FMath::CeilToInt ( (float) NumVisibleChildren / (float) NumColumns )
65   Объявляет — int32 AdjNumColumns = EvenRowDistribution.Get() ? FMath::CeilToInt( (float) NumVisibleChildren / (float) NumRows ) : NumColumns;
67   Объявляет — float LeftSlop = 0.0f;
69   Выбор ветви — switch (HAlign.Get())
71     Ветка HAlign_Fill
74       Записывает в CellSize значение FVector2D (AllottedGeometry.GetLocalSize().X / AdjNumColumns, CellSize.Y)
75       Выходит из ближайшего цикла или switch — break;
77     Ветка HAlign_Center
80       Записывает в LeftSlop значение FMath::FloorToFloat((AllottedGeometry.GetLocalSize().X - (CellSize.X * AdjNumColumns)) / 2.0f)
81       Выходит из ближайшего цикла или switch — break;
83     Ветка HAlign_Right
85       Записывает в LeftSlop значение FMath::FloorToFloat(AllottedGeometry.GetLocalSize().X - (CellSize.X * AdjNumColumns))
86       Выходит из ближайшего цикла или switch — break;
88   Операция — ;
91   Объявляет — const FMargin& CurrentSlotPadding(SlotPadding.Get());
92   Объявляет — int32 VisibleChildIndex = 0;
93   Цикл — for ( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
95     Объявляет — const FSlot& Child = Children[ChildIndex];
96     Объявляет — const EVisibility ChildVisibility = Child.GetWidget()->GetVisibility();
97     Если ( ArrangedChildren.Accepts(ChildVisibility) && !Child.GetWidget()->GetDesiredSize().IsZero() )
102       Объявляет — AlignmentArrangeResult XAxisResult = AlignChild<Orient_Horizontal>(CellSize.X, Child, CurrentSlotPadding);
103       Объявляет — AlignmentArrangeResult YAxisResult = AlignChild<Orient_Vertical>(CellSize.Y, Child, CurrentSlotPadding);
105       Объявляет — int32 col = VisibleChildIndex % AdjNumColumns;
106       Объявляет — int32 row = VisibleChildIndex / AdjNumColumns;
108       Если (row == (NumRows - 1))
110         Объявляет — int32 NumLastRowColumns = (NumVisibleChildren % AdjNumColumns != 0) ? NumVisibleChildren % AdjNumColumns : AdjNumColumns;
111         Если (HAlign.Get() == HAlign_Right)
113           Записывает в LeftSlop значение FMath::FloorToFloat(AllottedGeometry.GetLocalSize().X - (CellSize.X * NumLastRowColumns))
115         Иначе
115           Если (HAlign.Get() == HAlign_Center)
117             Записывает в LeftSlop значение FMath::FloorToFloat((AllottedGeometry.GetLocalSize().X - (CellSize.X * NumLastRowColumns)) / 2.0f)
121       Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild(Child.GetWidget(), FVector2D(CellSize.X*col + XAxisResult.Offset + LeftSlop, CellSize.Y*row + YAxisResult.Offset), FVector2D(XAxisResult.Size, YAxisResult.Size) ))
127       Операция — VisibleChildIndex++
```

<a id="sym-1558350"></a>

## SUniformWrapPanel::ComputeUniformCellSize

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 133 · function

```
FVector2D SUniformWrapPanel::ComputeUniformCellSize() const
```

AST · строки 133–172

```
135 Объявляет — FVector2D MaxChildDesiredSize = FVector2D::ZeroVector;
136 Объявляет — const FVector2D SlotPaddingDesiredSize = SlotPadding.Get().GetDesiredSize();
138 Объявляет — const float CachedMinDesiredSlotWidth = MinDesiredSlotWidth.Get();
139 Объявляет — const float CachedMinDesiredSlotHeight = MinDesiredSlotHeight.Get();
141 Объявляет — const float CachedMaxDesiredSlotWidth = MaxDesiredSlotWidth.Get();
142 Объявляет — const float CachedMaxDesiredSlotHeight = MaxDesiredSlotHeight.Get();
144 Записывает в NumColumns значение 0
145 Записывает в NumRows значение 0
147 Записывает в NumVisibleChildren значение 0
148 Цикл — for ( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
150   Объявляет — const FSlot& Child = Children[ ChildIndex ];
151   Если (Child.GetWidget()->GetVisibility() != EVisibility::Collapsed)
153     Объявляет — FVector2D ChildDesiredSize = Child.GetWidget()->GetDesiredSize();
154     Если (!ChildDesiredSize.IsZero())
156       Операция — NumVisibleChildren++
157       Обновляет ChildDesiredSize операцией += с SlotPaddingDesiredSize
159       Записывает в ChildDesiredSize.X значение FMath::Max( ChildDesiredSize.X, CachedMinDesiredSlotWidth)
160       Записывает в ChildDesiredSize.Y значение FMath::Max( ChildDesiredSize.Y, CachedMinDesiredSlotHeight)
162       Записывает в MaxChildDesiredSize.X значение FMath::Max( MaxChildDesiredSize.X, ChildDesiredSize.X )
163       Записывает в MaxChildDesiredSize.Y значение FMath::Max( MaxChildDesiredSize.Y, ChildDesiredSize.Y )
165       Записывает в MaxChildDesiredSize.X значение FMath::Min( MaxChildDesiredSize.X, CachedMaxDesiredSlotWidth)
166       Записывает в MaxChildDesiredSize.Y значение FMath::Min( MaxChildDesiredSize.Y, CachedMaxDesiredSlotHeight)
171 Возвращает MaxChildDesiredSize
```

<a id="sym-1558351"></a>

## SUniformWrapPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 174 · function

```
FVector2D SUniformWrapPanel::ComputeDesiredSize(float) const
```

AST · строки 174–208

```
176 Объявляет — FVector2D MaxChildDesiredSize = ComputeUniformCellSize();
178 Если (NumVisibleChildren > 0)
182   Объявляет — const FVector2D& LocalSize = GetTickSpaceGeometry().GetLocalSize();
183   Если (!LocalSize.IsZero())
185     Записывает в NumColumns значение NumColumnsOverride.Get() != 0 ? NumColumnsOverride.Get() : FMath::FloorToInt(LocalSize.X / MaxChildDesiredSize.X)
188   Иначе
190     Записывает в NumColumns значение NumColumnsOverride.Get() != 0 ? NumColumnsOverride.Get() : FMath::CeilToInt(FMath::Sqrt((float)NumVisibleChildren))
194   Если (NumColumns > 0)
196     Записывает в NumRows значение FMath::CeilToInt((float)NumVisibleChildren / (float)NumColumns)
197     Возвращает FVector2D(NumColumns * MaxChildDesiredSize.X, NumRows * MaxChildDesiredSize.Y)
202   Записывает в NumRows значение NumVisibleChildren
203   Записывает в NumColumns значение 1
204   Возвращает FVector2D(MaxChildDesiredSize.X, NumRows * MaxChildDesiredSize.Y)
207 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558352"></a>

## SUniformWrapPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 210 · function

```
FChildren * SUniformWrapPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 210–213

```
212 Возвращает &Children
```

<a id="sym-1558353"></a>

## SUniformWrapPanel::SetSlotPadding

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 215 · function

```
void SUniformWrapPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

AST · строки 215–218

```
217 Вызывает SlotPadding.Assign(*this, MoveTemp(InSlotPadding))
```

<a id="sym-1558354"></a>

## SUniformWrapPanel::SetMinDesiredSlotWidth

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 220 · function

```
void SUniformWrapPanel::SetMinDesiredSlotWidth(TAttribute<float> InMinDesiredSlotWidth)
```

AST · строки 220–223

```
222 Вызывает MinDesiredSlotWidth.Assign(*this, MoveTemp(InMinDesiredSlotWidth))
```

<a id="sym-1558355"></a>

## SUniformWrapPanel::SetMinDesiredSlotHeight

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 225 · function

```
void SUniformWrapPanel::SetMinDesiredSlotHeight(TAttribute<float> InMinDesiredSlotHeight)
```

AST · строки 225–228

```
227 Вызывает MinDesiredSlotHeight.Assign(*this, MoveTemp(InMinDesiredSlotHeight))
```

<a id="sym-1558356"></a>

## SUniformWrapPanel::SetMaxDesiredSlotWidth

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 230 · function

```
void SUniformWrapPanel::SetMaxDesiredSlotWidth(TAttribute<float> InMaxDesiredSlotWidth)
```

AST · строки 230–233

```
232 Вызывает MaxDesiredSlotWidth.Assign(*this, MoveTemp(InMaxDesiredSlotWidth))
```

<a id="sym-1558357"></a>

## SUniformWrapPanel::SetNumColumnsOverride

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 235 · function

```
void SUniformWrapPanel::SetNumColumnsOverride(TAttribute<int32> InNumColumnsOverride)
```

AST · строки 235–238

```
237 Вызывает NumColumnsOverride.Assign(*this, MoveTemp(InNumColumnsOverride))
```

<a id="sym-1558358"></a>

## SUniformWrapPanel::SetMaxDesiredSlotHeight

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 240 · function

```
void SUniformWrapPanel::SetMaxDesiredSlotHeight(TAttribute<float> InMaxDesiredSlotHeight)
```

AST · строки 240–243

```
242 Вызывает MaxDesiredSlotHeight.Assign(*this, MoveTemp(InMaxDesiredSlotHeight))
```

<a id="sym-1558359"></a>

## SUniformWrapPanel::SetHorizontalAlignment

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 245 · function

```
void SUniformWrapPanel::SetHorizontalAlignment(TAttribute<EHorizontalAlignment> InHAlignment)
```

AST · строки 245–248

```
247 Вызывает HAlign.Assign(*this, MoveTemp(InHAlignment))
```

<a id="sym-1558360"></a>

## SUniformWrapPanel::SetEvenRowDistribution

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 250 · function

```
void SUniformWrapPanel::SetEvenRowDistribution(TAttribute<bool> InEvenRowDistribution)
```

AST · строки 250–253

```
252 Вызывает EvenRowDistribution.Assign(*this, MoveTemp(InEvenRowDistribution))
```

<a id="sym-1558361"></a>

## SUniformWrapPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 255 · function

```
SUniformWrapPanel::FScopedWidgetSlotArguments SUniformWrapPanel::AddSlot()
```

AST · строки 255–258

```
257 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), this->Children, INDEX_NONE }
```

<a id="sym-1558362"></a>

## SUniformWrapPanel::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 260 · function

```
bool SUniformWrapPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 260–263

```
262 Возвращает Children.Remove(SlotWidget) != INDEX_NONE
```

<a id="sym-1558363"></a>

## SUniformWrapPanel::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SUniformWrapPanel.cpp, строка 265 · function

```
void SUniformWrapPanel::ClearChildren()
```

AST · строки 265–270

```
267 Записывает в NumColumns значение 0
268 Записывает в NumRows значение 0
269 Вызывает Children.Empty()
```

<a id="sym-1558364"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 13 · function

```
SLATE_IMPLEMENT_WIDGET(SWidgetSwitcher)
```

Границы Ctags · строки 13–31

```
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, WidgetIndex, EInvalidateWidgetReason::Prepass) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { const bool bIsProcessingAttributeUpdate = Widget.GetProxyHandle().IsValid(Widget) && Widget.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot() && Widget.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot()->IsProcessingAttributeUpdate(); // If we are not currently updating attributes, we can safely process the widget index change if (!bIsProcessingAttributeUpdate) { static_cast<SWidgetSwitcher&>(Widget).SetActiveWidgetIndexInternal(); } }))
```

<a id="sym-1558365"></a>

## SLATE_IMPLEMENT_WIDGET::__anon5b6f05ee0102

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 20 · function

```
SLATE_IMPLEMENT_WIDGET::__anon5b6f05ee0102(SWidget& Widget)
```

Лямбда AST · строки 20–30

```
19 Захват лямбды — []
21 Объявляет — const bool bIsProcessingAttributeUpdate = Widget.GetProxyHandle().IsValid(Widget) && Widget.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot() && Widget.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot()->IsProcessingAttributeUpdate();
26 Если (!bIsProcessingAttributeUpdate)
28   Вызывает static_cast<SWidgetSwitcher&>(Widget).SetActiveWidgetIndexInternal()
```

<a id="sym-1558366"></a>

## SWidgetSwitcher::SWidgetSwitcher

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 33 · function

```
SWidgetSwitcher::SWidgetSwitcher()
```

AST · строки 33–39

```
34 Инициализирует — : WidgetIndex(*this, 0) , AllChildren(this) , OneDynamicChild(this, &AllChildren, &WidgetIndex)
38 Вызывает SetCanTick(false)
```

<a id="sym-1558367"></a>

## SWidgetSwitcher::~SWidgetSwitcher

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 41 · prototype

```
SWidgetSwitcher::~SWidgetSwitcher()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558368"></a>

## SWidgetSwitcher::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 43 · function

```
SWidgetSwitcher::FSlot::FSlotArguments SWidgetSwitcher::Slot()
```

AST · строки 43–46

```
45 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1558369"></a>

## SWidgetSwitcher::CustomPrepass

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 48 · function

```
bool SWidgetSwitcher::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 48–52

```
50 Вызывает SetActiveWidgetIndexInternal()
51 Возвращает true
```

<a id="sym-1558370"></a>

## SWidgetSwitcher::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 54 · function

```
SWidgetSwitcher::FScopedWidgetSlotArguments SWidgetSwitcher::AddSlot(int32 SlotIndex)
```

AST · строки 54–83

```
56 Объявляет — TWeakPtr<SWidgetSwitcher> WeakSwitcher = SharedThis(this);
57 Если (!AllChildren.IsValidIndex(SlotIndex))
60   Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), AllChildren, INDEX_NONE, [WeakSwitcher](const FSlot*, int32 SlotIndex) { if (TSharedPtr<SWidgetSwitcher> Switcher = WeakSwitcher.Pin()) { Switcher->OnSlotAdded(SlotIndex); } } }
68 Иначе
70   Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), AllChildren, SlotIndex, [WeakSwitcher](const FSlot*, int32 SlotIndex) { if (TSharedPtr<SWidgetSwitcher> Switcher = WeakSwitcher.Pin()) { // adjust the active WidgetIndex based on this slot change if (!Switcher->WidgetIndex.IsBound(*Switcher.Get()) && Switcher->WidgetIndex.Get() >= SlotIndex) { Switcher->SetActiveWidgetIndex(Switcher->WidgetIndex.Get() + 1); } Switcher->OnSlotAdded(SlotIndex); } }}
```

<a id="sym-1558371"></a>

## SWidgetSwitcher::AddSlot::__anon5b6f05ee0202

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 61 · function

```
SWidgetSwitcher::AddSlot::__anon5b6f05ee0202()
```

Лямбда AST · строки 61–66

```
60 Захват лямбды — [WeakSwitcher]
62 Если (TSharedPtr<SWidgetSwitcher> Switcher = WeakSwitcher.Pin())
64   Вызывает Switcher->OnSlotAdded(SlotIndex)
```

<a id="sym-1558372"></a>

## SWidgetSwitcher::AddSlot::__anon5b6f05ee0302

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 71 · function

```
SWidgetSwitcher::AddSlot::__anon5b6f05ee0302()
```

Лямбда AST · строки 71–81

```
70 Захват лямбды — [WeakSwitcher]
72 Если (TSharedPtr<SWidgetSwitcher> Switcher = WeakSwitcher.Pin())
75   Если (!Switcher->WidgetIndex.IsBound(*Switcher.Get()) && Switcher->WidgetIndex.Get() >= SlotIndex)
77     Вызывает Switcher->SetActiveWidgetIndex(Switcher->WidgetIndex.Get() + 1)
79   Вызывает Switcher->OnSlotAdded(SlotIndex)
```

<a id="sym-1558373"></a>

## SWidgetSwitcher::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 85 · function

```
void SWidgetSwitcher::Construct(const FArguments & InArgs)
```

AST · строки 85–93

```
87 Вызывает AllChildren.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
89 Записывает в PreviousWidgetIndex значение INDEX_NONE
90 Вызывает WidgetIndex.Assign(*this, InArgs._WidgetIndex)
91 Вызывает SetCanTick(false)
92 Записывает в bHasCustomPrepass значение true
```

<a id="sym-1558374"></a>

## SWidgetSwitcher::GetActiveWidget

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 95 · function

```
TSharedPtr<SWidget> SWidgetSwitcher::GetActiveWidget() const
```

AST · строки 95–105

```
97 Объявляет — const FSlot* ActiveSlot = GetActiveSlot();
99 Если (ActiveSlot != nullptr)
101   Возвращает ActiveSlot->GetWidget()
104 Возвращает nullptr
```

<a id="sym-1558375"></a>

## SWidgetSwitcher::GetWidget

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 107 · function

```
TSharedPtr<SWidget> SWidgetSwitcher::GetWidget(int32 SlotIndex) const
```

AST · строки 107–115

```
109 Если (AllChildren.IsValidIndex(SlotIndex))
111   Возвращает AllChildren[SlotIndex].GetWidget()
114 Возвращает nullptr
```

<a id="sym-1558376"></a>

## SWidgetSwitcher::GetWidgetIndex

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 117 · function

```
int32 SWidgetSwitcher::GetWidgetIndex(TSharedRef<SWidget> Widget) const
```

AST · строки 117–130

```
119 Цикл — for (int32 Index = 0; Index < AllChildren.Num(); ++Index)
121   Объявляет — const FSlot& Slot = AllChildren[Index];
123   Если (Slot.GetWidget() == Widget)
125     Возвращает Index
129 Возвращает INDEX_NONE
```

<a id="sym-1558377"></a>

## SWidgetSwitcher::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 132 · function

```
int32 SWidgetSwitcher::RemoveSlot(TSharedRef<SWidget> WidgetToRemove)
```

AST · строки 132–162

```
134 Цикл — for (int32 SlotIndex = 0; SlotIndex < AllChildren.Num(); ++SlotIndex)
136   Если (AllChildren[SlotIndex].GetWidget() == WidgetToRemove)
139     Объявляет — const int32 ActiveWidgetIndex = WidgetIndex.Get();
140     Объявляет — const bool bWasActiveSlot = (SlotIndex == ActiveWidgetIndex);
142     Если (!WidgetIndex.IsBound(*this))
144       Если (ActiveWidgetIndex > 0 && ActiveWidgetIndex >= SlotIndex)
146         Вызывает WidgetIndex.Assign(*this, ActiveWidgetIndex - 1)
149     Иначе
152       Вызывает WidgetIndex.UpdateNow(*this)
155     Вызывает AllChildren.RemoveAt(SlotIndex)
156     Вызывает OnSlotRemoved(SlotIndex, WidgetToRemove, bWasActiveSlot)
157     Возвращает SlotIndex
161 Возвращает -1
```

<a id="sym-1558378"></a>

## SWidgetSwitcher::SetActiveWidgetIndex

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 164 · function

```
void SWidgetSwitcher::SetActiveWidgetIndex(int32 Index)
```

Передаёт управление WidgetIndex.Assign с аргументами *this, Index. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает WidgetIndex.Assign(*this, Index)
```

<a id="sym-1558379"></a>

## SWidgetSwitcher::ValidatePathToChild

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 169 · function

```
bool SWidgetSwitcher::ValidatePathToChild(SWidget * InChild)
```

AST · строки 169–172

```
171 Возвращает InChild == GetActiveWidget().Get()
```

<a id="sym-1558380"></a>

## SWidgetSwitcher::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 174 · function

```
void SWidgetSwitcher::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 174–193

```
176 Объявляет — const TAttribute<FVector2D> ContentScale = FVector2D::UnitVector;
178 Если (const FSlot* ActiveSlotPtr = GetActiveSlot())
180   Вызывает ArrangeSingleChild(GSlateFlowDirection, AllottedGeometry, ArrangedChildren, *ActiveSlotPtr, ContentScale)
182   Ветка препроцессора — #if WITH_ACCESSIBILITY
186     Если (LastActiveWidget != ActiveSlotPtr->GetWidget())
188       Записывает в const_cast<SWidgetSwitcher*>(this)->LastActiveWidget значение ActiveSlotPtr->GetWidget()
189       Вызывает FSlateApplication::Get().GetAccessibleMessageHandler()->MarkDirty()
```

<a id="sym-1558381"></a>

## SWidgetSwitcher::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 195 · function

```
FVector2D SWidgetSwitcher::ComputeDesiredSize(float) const
```

AST · строки 195–208

```
197 Если (const FSlot* ActiveSlotPtr = GetActiveSlot())
199   Объявляет — const TSharedRef<SWidget>& Widget = ActiveSlotPtr->GetWidget();
200   Объявляет — const EVisibility ChildVisibility = Widget->GetVisibility();
201   Если (ChildVisibility != EVisibility::Collapsed)
203     Возвращает Widget->GetDesiredSize() + ActiveSlotPtr->GetPadding().GetDesiredSize()
207 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558382"></a>

## SWidgetSwitcher::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 210 · function

```
FChildren * SWidgetSwitcher::GetChildren()
```

Применяет унарный оператор & к OneDynamicChild и возвращает результат.

AST · строки 210–213

```
212 Возвращает &OneDynamicChild
```

<a id="sym-1558383"></a>

## SWidgetSwitcher::GetActiveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 215 · function

```
const SWidgetSwitcher::FSlot * SWidgetSwitcher::GetActiveSlot() const
```

AST · строки 215–224

```
217 Объявляет — const int32 ActiveWidgetIndex = WidgetIndex.Get();
218 Если (ActiveWidgetIndex >= 0 && ActiveWidgetIndex < AllChildren.Num())
220   Возвращает &AllChildren[ActiveWidgetIndex]
223 Возвращает nullptr
```

<a id="sym-1558384"></a>

## SWidgetSwitcher::SetActiveWidgetIndexInternal

Source/Runtime/Slate/Private/Widgets/Layout/SWidgetSwitcher.cpp, строка 226 · function

```
void SWidgetSwitcher::SetActiveWidgetIndexInternal()
```

AST · строки 226–259

```
228 Объявляет — const int NewIndex = WidgetIndex.Get();
230 Если (NewIndex == PreviousWidgetIndex)
232   Завершает вызов без значения
235 Вызывает Invalidate(EInvalidateWidgetReason::ChildOrder)
237 Объявляет — const FSlot* ActiveSlot = (PreviousWidgetIndex >= 0 && PreviousWidgetIndex < AllChildren.Num()) ? &AllChildren[PreviousWidgetIndex] : nullptr;
240 Если (ActiveSlot)
242   Объявляет — SWidget& OldActiveWidget = ActiveSlot->GetWidget().Get();
243   Вызывает InvalidateChildRemovedFromTree(OldActiveWidget)
245   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
246     Вызывает UE_LOGF(LogSlate, Verbose, "WidgetSwitcher ('%ls') Active Slot Changed: %d(%ls) -FROM- %d(%ls)", *FReflectionMetaData::GetWidgetDebugInfo(this), NewIndex, *FReflectionMetaData::GetWidgetDebugInfo(GetWidget(NewIndex).Get()), PreviousWidgetIndex, *FReflectionMetaData::GetWidgetDebugInfo(OldActiveWidget))
251 Иначе
253   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
254     Вызывает UE_LOGF(LogSlate, Verbose, "WidgetSwitcher ('%ls') Active Slot Changed: %d(%ls)", *FReflectionMetaData::GetWidgetDebugInfo(this), NewIndex, *FReflectionMetaData::GetWidgetDebugInfo(GetWidget(NewIndex).Get()))
258 Записывает в PreviousWidgetIndex значение NewIndex
```

<a id="sym-1558385"></a>

## SWindowTitleBarArea::SWindowTitleBarArea

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 24 · function

```
SWindowTitleBarArea::SWindowTitleBarArea()
```

AST · строки 24–68

```
25 Инициализирует — : ChildSlot(this) , bIsMinimizeButtonEnabled(true) , bIsMaximizeRestoreButtonEnabled(true) , bIsCloseButtonEnabled(true)
30 Вызывает SetCanTick(false)
31 Записывает в bCanSupportFocus значение false
33 Объявляет — static bool bButtonsStyleInitialized = false;
34 Если (!bButtonsStyleInitialized)
36   Объявляет — const FButtonStyle ButtonStyle = FButtonStyle() .SetNormal(WINDOW_BOX_BRUSH("Common/Button", FVector2D(32, 32), 8.0f / 32.0f)) .SetHovered(WINDOW_BOX_BRUSH("Common/Button_Hovered", FVector2D(32, 32), 8.0f / 32.0f)) .SetPressed(WINDOW_BOX_BRUSH("Common/Button_Pressed", FVector2D(32, 32), 8.0f / 32.0f)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
43   Записывает в MinimizeButtonStyle значение FButtonStyle(ButtonStyle) .SetNormal(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Minimize_Normal", FVector2D(27.0f, 18.0f))) .SetHovered(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Minimize_Hovered", FVector2D(27.0f, 18.0f))) .SetPressed(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Minimize_Pressed", FVector2D(27.0f, 18.0f))) .SetDisabled(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Minimize_Disabled", FVector2D(27.0f, 18.0f)))
49   Записывает в MaximizeButtonStyle значение FButtonStyle(ButtonStyle) .SetNormal(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Maximize_Normal", FVector2D(23.0f, 18.0f))) .SetHovered(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Maximize_Hovered", FVector2D(23.0f, 18.0f))) .SetPressed(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Maximize_Pressed", FVector2D(23.0f, 18.0f))) .SetDisabled(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Maximize_Disabled", FVector2D(27.0f, 18.0f)))
55   Записывает в RestoreButtonStyle значение FButtonStyle(ButtonStyle) .SetNormal(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Restore_Normal", FVector2D(23.0f, 18))) .SetHovered(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Restore_Hovered", FVector2D(23.0f, 18))) .SetPressed(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Restore_Pressed", FVector2D(23.0f, 18))) .SetDisabled(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Maximize_Disabled", FVector2D(27.0f, 18.0f)))
61   Записывает в CloseButtonStyle значение FButtonStyle(ButtonStyle) .SetNormal(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Close_Normal", FVector2D(44.0f, 18.0f))) .SetHovered(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Close_Hovered", FVector2D(44.0f, 18.0f))) .SetPressed(WINDOW_IMAGE_BRUSH("Common/Window/WindowButton_Close_Pressed", FVector2D(44.0f, 18.0f)))
66   Записывает в bButtonsStyleInitialized значение true
```

<a id="sym-1558386"></a>

## SWindowTitleBarArea::~SWindowTitleBarArea

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 70 · prototype

```
SWindowTitleBarArea::~SWindowTitleBarArea()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558387"></a>

## SWindowTitleBarArea::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 72 · function

```
void SWindowTitleBarArea::Construct(const FArguments & InArgs)
```

AST · строки 72–174

```
74 Записывает в MinimizeButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(bIsMinimizeButtonEnabled) .ContentPadding(0.f) .OnClicked(this, &SWindowTitleBarArea::MinimizeButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FCoreStyle::Get(), "NoBorder") [ SNew(SImage) .Image(this, &SWindowTitleBarArea::GetMinimizeImage) .AccessibleText(NSLOCTEXT("WindowTitleBar", "Minimize", "Minimize")) ]
87 Записывает в MaximizeRestoreButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(bIsMaximizeRestoreButtonEnabled) .ContentPadding(0.f) .OnClicked(this, &SWindowTitleBarArea::MaximizeRestoreButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FCoreStyle::Get(), "NoBorder") [ SNew(SImage) .Image(this, &SWindowTitleBarArea::GetMaximizeRestoreImage) .AccessibleText(NSLOCTEXT("WindowTitleBar", "Maximize", "Maximize")) ]
100 Записывает в CloseButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(bIsCloseButtonEnabled) .ContentPadding(0.0f) .OnClicked(this, &SWindowTitleBarArea::CloseButton_OnClicked) .Cursor(EMouseCursor::Default) .ButtonStyle(FCoreStyle::Get(), "NoBorder") [ SNew(SImage) .Image(this, &SWindowTitleBarArea::GetCloseImage) .AccessibleText(NSLOCTEXT("WindowTitleBar", "Close", "Close")) ]
113 Операция — ChildSlot .HAlign( InArgs._HAlign ) .VAlign( InArgs._VAlign ) .Padding( InArgs._Padding ) [ SNew(SOverlay) + SOverlay::Slot() [ InArgs._Content.Widget ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SAssignNew(WindowButtonsBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(0)) [ // Minimize SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SHorizontalBox::Slot() .AutoWidth() [ MinimizeButton.ToSharedRef() ] // Maximize/Restore + SHorizontalBox::Slot() .AutoWidth() [ MaximizeRestoreButton.ToSharedRef() ] // Close button + SHorizontalBox::Slot() .AutoWidth() [ CloseButton.ToSharedRef() ] ] ] ] ] ]
171 Вызывает SetWindowButtonsVisibility(false)
173 Записывает в RequestToggleFullscreen значение InArgs._RequestToggleFullscreen
```

<a id="sym-1558388"></a>

## SWindowTitleBarArea::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 176 · function

```
void SWindowTitleBarArea::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 176–182

```
178 Операция — ChildSlot [ InContent ]
```

<a id="sym-1558389"></a>

## SWindowTitleBarArea::SetHAlign

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 184 · function

```
void SWindowTitleBarArea::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-1558390"></a>

## SWindowTitleBarArea::SetVAlign

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 189 · function

```
void SWindowTitleBarArea::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-1558391"></a>

## SWindowTitleBarArea::SetPadding

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 194 · function

```
void SWindowTitleBarArea::SetPadding(TAttribute<FMargin> InPadding)
```

AST · строки 194–197

```
196 Вызывает ChildSlot.SetPadding(MoveTemp(InPadding))
```

<a id="sym-1558392"></a>

## SWindowTitleBarArea::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 199 · function

```
FVector2D SWindowTitleBarArea::ComputeDesiredSize(float) const
```

AST · строки 199–209

```
201 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
203 Если ( ChildVisibility != EVisibility::Collapsed )
205   Возвращает ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize()
208 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558393"></a>

## SWindowTitleBarArea::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 211 · function

```
void SWindowTitleBarArea::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 211–228

```
213 Объявляет — const EVisibility& MyCurrentVisibility = this->GetVisibility();
214 Если ( ArrangedChildren.Accepts( MyCurrentVisibility ) )
216   Объявляет — const FMargin SlotPadding(ChildSlot.GetPadding());
217   Объявляет — AlignmentArrangeResult XAlignmentResult = AlignChild<Orient_Horizontal>( AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding );
218   Объявляет — AlignmentArrangeResult YAlignmentResult = AlignChild<Orient_Vertical>( AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding );
220   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XAlignmentResult.Offset, YAlignmentResult.Offset), FVector2D(XAlignmentResult.Size, YAlignmentResult.Size) ) )
```

<a id="sym-1558394"></a>

## SWindowTitleBarArea::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 230 · function

```
FChildren * SWindowTitleBarArea::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 230–233

```
232 Возвращает &ChildSlot
```

<a id="sym-1558395"></a>

## SWindowTitleBarArea::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 235 · function

```
int32 SWindowTitleBarArea::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 235–251

```
238 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
239 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
242 Если ( ArrangedChildren.Num() > 0 )
244   Вызывает check( ArrangedChildren.Num() == 1 )
245   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
247   Возвращает TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) )
250 Возвращает LayerId
```

<a id="sym-1558396"></a>

## SWindowTitleBarArea::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 253 · function

```
FReply SWindowTitleBarArea::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 253–266

```
256 Если (GameWindow.IsValid() && GameWindow->GetWindowMode() != EWindowMode::Windowed)
258   Если (RequestToggleFullscreen.IsBound())
260     Вызывает RequestToggleFullscreen.Execute()
261     Возвращает FReply::Handled()
265 Возвращает FReply::Unhandled()
```

<a id="sym-1558397"></a>

## SWindowTitleBarArea::GetWindowZoneOverride

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 268 · function

```
EWindowZone::Type SWindowTitleBarArea::GetWindowZoneOverride() const
```

AST · строки 268–277

```
270 Объявляет — EWindowZone::Type Zone = EWindowZone::TitleBar;
271 Если (GameWindow.IsValid() && GameWindow->GetWindowMode() != EWindowMode::Windowed)
274   Записывает в Zone значение EWindowZone::ClientArea
276 Возвращает Zone
```

<a id="sym-1558398"></a>

## SWindowTitleBarArea::MinimizeButton_OnClicked

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 279 · function

```
FReply SWindowTitleBarArea::MinimizeButton_OnClicked()
```

AST · строки 279–292

```
281 Если (GameWindow.IsValid())
283   Объявляет — TSharedPtr<FGenericWindow> NativeWindow = GameWindow->GetNativeWindow();
285   Если (NativeWindow.IsValid())
287     Вызывает NativeWindow->Minimize()
291 Возвращает FReply::Handled()
```

<a id="sym-1558399"></a>

## SWindowTitleBarArea::MaximizeRestoreButton_OnClicked

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 294 · function

```
FReply SWindowTitleBarArea::MaximizeRestoreButton_OnClicked()
```

AST · строки 294–318

```
296 Если (GameWindow.IsValid())
298   Объявляет — TSharedPtr<FGenericWindow> NativeWindow = GameWindow->GetNativeWindow();
300   Если (NativeWindow.IsValid())
302     Если (NativeWindow->GetWindowMode() != EWindowMode::Windowed && RequestToggleFullscreen.IsBound())
304       Вызывает RequestToggleFullscreen.Execute()
306     Иначе
306       Если (NativeWindow->IsMaximized())
308         Вызывает NativeWindow->Restore()
310       Иначе
312         Вызывает NativeWindow->Maximize()
317 Возвращает FReply::Handled()
```

<a id="sym-1558400"></a>

## SWindowTitleBarArea::CloseButton_OnClicked

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 320 · function

```
FReply SWindowTitleBarArea::CloseButton_OnClicked()
```

AST · строки 320–335

```
322 Если (bIsCloseButtonActive)
324   Если (OnCloseButtonClicked.IsBound())
326     Вызывает OnCloseButtonClicked.Execute()
328   Иначе
328     Если (GameWindow.IsValid())
330       Вызывает GameWindow->RequestDestroyWindow()
334 Возвращает FReply::Handled()
```

<a id="sym-1558401"></a>

## SWindowTitleBarArea::GetMinimizeImage

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 337 · function

```
const FSlateBrush * SWindowTitleBarArea::GetMinimizeImage() const
```

AST · строки 337–362

```
339 Если (!GameWindow.IsValid())
341   Возвращает &MinimizeButtonStyle.Normal
344 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = GameWindow->GetNativeWindow();
346 Если (!bIsMinimizeButtonEnabled || !GameWindow->HasMinimizeBox())
348   Возвращает &MinimizeButtonStyle.Disabled
350 Иначе
350   Если (MinimizeButton->IsPressed())
352     Возвращает &MinimizeButtonStyle.Pressed
354   Иначе
354     Если (MinimizeButton->IsHovered())
356       Возвращает &MinimizeButtonStyle.Hovered
358     Иначе
360       Возвращает &MinimizeButtonStyle.Normal
```

<a id="sym-1558402"></a>

## SWindowTitleBarArea::GetMaximizeRestoreImage

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 364 · function

```
const FSlateBrush * SWindowTitleBarArea::GetMaximizeRestoreImage() const
```

AST · строки 364–411

```
366 Если (!GameWindow.IsValid())
368   Возвращает &MaximizeButtonStyle.Normal
371 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = GameWindow->GetNativeWindow();
373 Если (NativeWindow.IsValid() && (NativeWindow->IsMaximized() || NativeWindow->GetWindowMode() != EWindowMode::Windowed))
375   Если (!bIsMaximizeRestoreButtonEnabled || !GameWindow->HasMaximizeBox())
377     Возвращает &MaximizeButtonStyle.Disabled
379   Иначе
379     Если (MaximizeRestoreButton->IsPressed())
381       Возвращает &RestoreButtonStyle.Pressed
383     Иначе
383       Если (MaximizeRestoreButton->IsHovered())
385         Возвращает &RestoreButtonStyle.Hovered
387       Иначе
389         Возвращает &RestoreButtonStyle.Normal
392 Иначе
394   Если (!bIsMaximizeRestoreButtonEnabled || !GameWindow->HasMaximizeBox())
396     Возвращает &MaximizeButtonStyle.Disabled
398   Иначе
398     Если (MaximizeRestoreButton->IsPressed())
400       Возвращает &MaximizeButtonStyle.Pressed
402     Иначе
402       Если (MaximizeRestoreButton->IsHovered())
404         Возвращает &MaximizeButtonStyle.Hovered
406       Иначе
408         Возвращает &MaximizeButtonStyle.Normal
```

<a id="sym-1558403"></a>

## SWindowTitleBarArea::GetCloseImage

Source/Runtime/Slate/Private/Widgets/Layout/SWindowTitleBarArea.cpp, строка 413 · function

```
const FSlateBrush * SWindowTitleBarArea::GetCloseImage() const
```

AST · строки 413–438

```
415 Если (!GameWindow.IsValid())
417   Возвращает &CloseButtonStyle.Normal
420 Объявляет — TSharedPtr<FGenericWindow> NativeWindow = GameWindow->GetNativeWindow();
422 Если (!bIsCloseButtonEnabled)
424   Возвращает &CloseButtonStyle.Disabled
426 Иначе
426   Если (CloseButton->IsPressed())
428     Возвращает &CloseButtonStyle.Pressed
430   Иначе
430     Если (CloseButton->IsHovered())
432       Возвращает &CloseButtonStyle.Hovered
434     Иначе
436       Возвращает &CloseButtonStyle.Normal
```

<a id="sym-1558404"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 6 · function

```
SLATE_IMPLEMENT_WIDGET(SWrapBox)
```

Границы Ctags · строки 6–14

```
9 Объявляет — FSlateWidgetSlotAttributeInitializer SlotInitializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Slots);
10 Вызывает FSlot::RegisterAttributes(SlotInitializer)
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, PreferredSize, EInvalidateWidgetReason::Layout)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HAlign, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558405"></a>

## SWrapBox::SWrapBox

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 16 · function

```
SWrapBox::SWrapBox()
```

AST · строки 16–21

```
17 Инициализирует — : PreferredSize(*this, 100.f) , HAlign(*this, EHorizontalAlignment::HAlign_Left) , Slots(this, GET_MEMBER_NAME_CHECKED(SWrapBox, Slots))
20 Пустое тело функции.
```

<a id="sym-1558406"></a>

## SWrapBox::~SWrapBox

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 23 · prototype

```
SWrapBox::~SWrapBox()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558407"></a>

## SWrapBox::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 25 · function

```
SWrapBox::FScopedWidgetSlotArguments SWrapBox::AddSlot()
```

AST · строки 25–28

```
27 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Slots, INDEX_NONE }
```

<a id="sym-1558408"></a>

## SWrapBox::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 30 · function

```
int32 SWrapBox::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

Возвращает результат Slots.Remove с аргументами SlotWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Slots.Remove(SlotWidget)
```

<a id="sym-1558409"></a>

## SWrapBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 35 · function

```
void SWrapBox::Construct(const FArguments & InArgs)
```

AST · строки 35–48

```
37 Вызывает PreferredSize.Assign(*this, InArgs._PreferredSize)
39 Записывает в InnerSlotPadding значение InArgs._InnerSlotPadding
40 Записывает в bUseAllottedSize значение InArgs._UseAllottedSize
41 Записывает в Orientation значение InArgs._Orientation
42 Вызывает HAlign.Assign(*this, InArgs._HAlign)
45 Вызывает Slots.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
47 Вызывает SetCanTick(bUseAllottedSize)
```

<a id="sym-1558410"></a>

## SWrapBox::Tick

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 50 · function

```
void SWrapBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 50–56

```
52 Если (bUseAllottedSize)
54   Вызывает PreferredSize.Set(*this, Orientation == EOrientation::Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X)
```

<a id="sym-1558411"></a>

## SWrapBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 77 · prototype

```
void SWrapBox::FChildArranger::Arrange(const SWrapBox & WrapBox,const FOnSlotArranged & OnSlotArranged)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558420)

<a id="sym-1558412"></a>

## SWrapBox::FChildArranger::FChildArranger

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 80 · prototype

```
SWrapBox::FChildArranger::FChildArranger(const SWrapBox & WrapBox,const FOnSlotArranged & OnSlotArranged)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558415)

<a id="sym-1558413"></a>

## SWrapBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 81 · prototype

```
void SWrapBox::FChildArranger::Arrange()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558416)

<a id="sym-1558414"></a>

## SWrapBox::FChildArranger::FinalizeLine

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 82 · prototype

```
void SWrapBox::FChildArranger::FinalizeLine(int32 IndexOfLastChildInCurrentLine)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558419)

<a id="sym-1558415"></a>

## SWrapBox::FChildArranger::FChildArranger

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 99 · function

```
SWrapBox::FChildArranger::FChildArranger(const SWrapBox & InWrapBox,const FOnSlotArranged & InOnSlotArranged)
```

Границы Ctags · строки 99–109

```
108 Вызывает OngoingArrangementDataMap.Reserve(WrapBox.Slots.Num())
```

<a id="sym-1558416"></a>

## SWrapBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 111 · function

```
void SWrapBox::FChildArranger::Arrange()
```

Границы Ctags · строки 111–272

```
113 Объявляет — int32 ChildIndex;
114 Цикл — for (ChildIndex = 0; ChildIndex < WrapBox.Slots.Num(); ++ChildIndex)
116   Объявляет — const FSlot& Slot = WrapBox.Slots[ChildIndex];
117   Объявляет — const TSharedRef<SWidget>& Widget = Slot.GetWidget();
122   Объявляет — const auto& IsFirstChildInCurrentLine = [&]() -> bool { return ChildIndex == IndexOfFirstChildInCurrentLine; };
128   Если (Widget->GetVisibility() == EVisibility::Collapsed)
130     Переходит к следующей итерации — continue;
133   Объявляет — FArrangementData& ArrangementData = OngoingArrangementDataMap.Add(ChildIndex, FArrangementData());
136   Если (IndexOfFirstChildInCurrentLine == INDEX_NONE)
138     Записывает в IndexOfFirstChildInCurrentLine значение ChildIndex
144   Объявляет — const auto& BeginNewLine = [&]() { FinalizeLine(ChildIndex - 1); // Starting a new line. IndexOfFirstChildInCurrentLine = ChildIndex; // Update child's offset to new X and Y values for new line. ArrangementData.SlotOffset.X = Offset.X; ArrangementData.SlotOffset.Y = Offset.Y; };
157   Если (!IsFirstChildInCurrentLine())
159     Если (WrapBox.Orientation == EOrientation::Orient_Horizontal)
161       Обновляет Offset.X операцией += с WrapBox.InnerSlotPadding.X
163     Иначе
165       Обновляет Offset.Y операцией += с WrapBox.InnerSlotPadding.Y
169   Объявляет — const FVector2D DesiredSizeOfSlot = Slot.GetPadding().GetDesiredSize() + Widget->GetDesiredSize();
172   Записывает в ArrangementData.SlotOffset.X значение Offset.X
173   Записывает в ArrangementData.SlotOffset.Y значение Offset.Y
174   Записывает в ArrangementData.SlotSize.X значение DesiredSizeOfSlot.X
175   Записывает в ArrangementData.SlotSize.Y значение DesiredSizeOfSlot.Y
177   Если (WrapBox.Orientation == EOrientation::Orient_Vertical)
179     Объявляет — const float BottomBoundOfChild = ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y;
181     Если (Slot.GetForceNewLine())
184       Если (!IsFirstChildInCurrentLine())
186         Вызывает BeginNewLine()
190     Иначе
190       Если (Slot.GetFillLineWhenSizeLessThan().IsSet() && WrapBox.PreferredSize.Get() < Slot.GetFillLineWhenSizeLessThan().GetValue())
193         Если (!IsFirstChildInCurrentLine())
195           Вызывает BeginNewLine()
199         Записывает в ArrangementData.SlotSize.Y значение WrapBox.PreferredSize.Get() - Offset.Y
202       Иначе
202         Если (BottomBoundOfChild > WrapBox.PreferredSize.Get())
205           Если (!IsFirstChildInCurrentLine())
207             Вызывает BeginNewLine()
212     Записывает в MaximumSizeInCurrentLine значение FMath::Max(MaximumSizeInCurrentLine, ArrangementData.SlotSize.X)
215     Записывает в Offset.Y значение ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y
217   Иначе
219     Объявляет — const float RightBoundOfChild = ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X;
221     Если (Slot.GetForceNewLine())
224       Если (!IsFirstChildInCurrentLine())
226         Вызывает BeginNewLine()
230     Иначе
230       Если (Slot.GetFillLineWhenSizeLessThan().IsSet() && WrapBox.PreferredSize.Get() < Slot.GetFillLineWhenSizeLessThan().GetValue())
233         Если (!IsFirstChildInCurrentLine())
235           Вызывает BeginNewLine()
239         Записывает в ArrangementData.SlotSize.X значение WrapBox.PreferredSize.Get() - Offset.X
242       Иначе
242         Если (RightBoundOfChild > WrapBox.PreferredSize.Get())
245           Если (!IsFirstChildInCurrentLine())
247             Вызывает BeginNewLine()
252     Записывает в MaximumSizeInCurrentLine значение FMath::Max(MaximumSizeInCurrentLine, ArrangementData.SlotSize.Y)
253     Обновляет WidthOfCurrentLine операцией += с ArrangementData.SlotSize.X
256     Если (!IsFirstChildInCurrentLine())
258       Обновляет WidthOfCurrentLine операцией += с WrapBox.InnerSlotPadding.X
259       Обновляет TotalLinePadding операцией += с WrapBox.InnerSlotPadding.X
263     Записывает в Offset.X значение ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X
268 Если (IndexOfFirstChildInCurrentLine != INDEX_NONE)
270   Вызывает FinalizeLine(ChildIndex - 1)
```

<a id="sym-1558417"></a>

## SWrapBox::FChildArranger::Arrange::__anonec9a31640102

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 123 · function

```
bool SWrapBox::FChildArranger::Arrange::__anonec9a31640102()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&]
124 Возвращает ChildIndex == IndexOfFirstChildInCurrentLine
```

<a id="sym-1558418"></a>

## SWrapBox::FChildArranger::Arrange::__anonec9a31640202

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 145 · function

```
SWrapBox::FChildArranger::Arrange::__anonec9a31640202()
```

Лямбда AST · строки 145–154

```
144 Захват лямбды — [&]
146 Вызывает FinalizeLine(ChildIndex - 1)
149 Записывает в IndexOfFirstChildInCurrentLine значение ChildIndex
152 Записывает в ArrangementData.SlotOffset.X значение Offset.X
153 Записывает в ArrangementData.SlotOffset.Y значение Offset.Y
```

<a id="sym-1558419"></a>

## SWrapBox::FChildArranger::FinalizeLine

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 274 · function

```
void SWrapBox::FChildArranger::FinalizeLine(int32 IndexOfLastChildInCurrentLine)
```

Границы Ctags · строки 274–367

```
277 Цикл — for (; IndexOfLastChildInCurrentLine >= IndexOfFirstChildInCurrentLine; --IndexOfLastChildInCurrentLine)
279   Если (WrapBox.Slots[IndexOfLastChildInCurrentLine].GetWidget()->GetVisibility() != EVisibility::Collapsed)
281     Выходит из ближайшего цикла или switch — break;
287 Если (WrapBox.Slots.IsValidIndex(IndexOfLastChildInCurrentLine) && WrapBox.Slots[IndexOfLastChildInCurrentLine].GetFillEmptySpace())
289   Записывает в WidthOfCurrentLine значение WrapBox.PreferredSize.Get()
292 Объявляет — int32 RelativeChildIndex = 0;
294 Цикл — for (int32 ChildIndex = IndexOfFirstChildInCurrentLine; ChildIndex <= IndexOfLastChildInCurrentLine; ++ChildIndex)
296   Объявляет — const FSlot& Slot = WrapBox.Slots[ChildIndex];
297   Объявляет — const TSharedRef<SWidget>& Widget = Slot.GetWidget();
300   Если (Widget->GetVisibility() == EVisibility::Collapsed)
302     Переходит к следующей итерации — continue;
305   Объявляет — FArrangementData& ArrangementData = OngoingArrangementDataMap[ChildIndex];
306   Записывает в ArrangementData.ChildIndexRelativeToLine значение RelativeChildIndex
307   Записывает в ArrangementData.WidthOfCurrentLine значение WidthOfCurrentLine
308   Записывает в ArrangementData.TotalLinePadding значение TotalLinePadding
310   Операция — RelativeChildIndex++
313   Если (ChildIndex == IndexOfLastChildInCurrentLine && Slot.GetFillEmptySpace())
315     Если (WrapBox.Orientation == EOrientation::Orient_Vertical)
317       Записывает в ArrangementData.SlotSize.Y значение WrapBox.PreferredSize.Get() - ArrangementData.SlotOffset.Y
319     Иначе
321       Записывает в ArrangementData.SlotSize.X значение WrapBox.PreferredSize.Get() - ArrangementData.SlotOffset.X
328   Если (WrapBox.Orientation == EOrientation::Orient_Vertical)
330     Записывает в ArrangementData.SlotSize.X значение MaximumSizeInCurrentLine
332   Иначе
334     Записывает в ArrangementData.SlotSize.Y значение MaximumSizeInCurrentLine
338   Если (GSlateFlowDirection == EFlowDirection::RightToLeft)
340     Записывает в ArrangementData.SlotOffset.X значение WrapBox.PreferredSize.Get() - ArrangementData.SlotOffset.X - ArrangementData.SlotSize.X
343   Вызывает OnSlotArranged(Slot, ArrangementData)
346 Если (WrapBox.Orientation == EOrientation::Orient_Vertical)
349   Записывает в Offset.Y значение 0.0f
352   Обновляет Offset.X операцией += с MaximumSizeInCurrentLine + WrapBox.InnerSlotPadding.X
354 Иначе
357   Записывает в Offset.X значение 0.0f
360   Обновляет Offset.Y операцией += с MaximumSizeInCurrentLine + WrapBox.InnerSlotPadding.Y
363 Записывает в WidthOfCurrentLine значение 0.0f
364 Записывает в TotalLinePadding значение 0.0f
365 Записывает в MaximumSizeInCurrentLine значение 0.0f
366 Записывает в IndexOfFirstChildInCurrentLine значение INDEX_NONE
```

<a id="sym-1558420"></a>

## SWrapBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 369 · function

```
void SWrapBox::FChildArranger::Arrange(const SWrapBox & WrapBox,const FOnSlotArranged & OnSlotArranged)
```

Границы Ctags · строки 369–372

```
371 Вызывает FChildArranger(WrapBox, OnSlotArranged).Arrange()
```

<a id="sym-1558421"></a>

## SWrapBox::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 374 · function

```
void SWrapBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 374–425

```
376 Объявляет — const EHorizontalAlignment HAlignment = HAlign.Get();
378 Объявляет — float LeftStop = 0;
379 Вызывает FChildArranger::Arrange(*this, [&](const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData) { FVector2D AllottedSlotSize = ArrangementData.SlotSize; float SlotSizeAdjustment = 0; if (Orientation == EOrientation::Orient_Horizontal) { // Reset leftstop when the line changes. if (ArrangementData.ChildIndexRelativeToLine == 0) { LeftStop = 0; } switch (HAlignment) { case HAlign_Right: LeftStop = FMath::FloorToFloat(AllottedGeometry.GetLocalSize().X - ArrangementData.WidthOfCurrentLine); break; case HAlign_Center: LeftStop = FMath::FloorToFloat((AllottedGeometry.GetLocalSize().X - ArrangementData.WidthOfCurrentLine) / 2.0f); break; case HAlign_Fill: // We must make sure to not include the size of the line's padding when calculating how much to stretch the slot by. // We should be careful to not have any division by zero issues here. float NewSlotSize = 0.0f; if (!FMath::IsNearlyZero(ArrangementData.WidthOfCurrentLine - ArrangementData.TotalLinePadding)) { NewSlotSize = AllottedSlotSize.X / (ArrangementData.WidthOfCurrentLine - ArrangementData.TotalLinePadding) * (AllottedGeometry.GetLocalSize().X - ArrangementData.TotalLinePadding); } SlotSizeAdjustment = NewSlotSize - AllottedSlotSize.X; AllottedSlotSize.X = NewSlotSize; break; } } // Calculate offset and size in slot using alignment. const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedSlotSize.X, Slot, Slot.GetPadding()); const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedSlotSize.Y, Slot, Slot.GetPadding()); // Note: Alignment offset is relative to slot offset. const FVector2D PostAlignmentOffset = ArrangementData.SlotOffset + FVector2D(XResult.Offset, YResult.Offset) + FVector2D(LeftStop, 0); const FVector2D PostAlignmentSize = FVector2D(XResult.Size, YResult.Size); ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Slot.GetWidget(), PostAlignmentOffset, PostAlignmentSize)); LeftStop += SlotSizeAdjustment; })
```

<a id="sym-1558422"></a>

## SWrapBox::OnArrangeChildren::__anonec9a31640302

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 380 · function

```
SWrapBox::OnArrangeChildren::__anonec9a31640302(const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData)
```

Лямбда AST · строки 380–424

```
379 Захват лямбды — [&]
381 Объявляет — FVector2D AllottedSlotSize = ArrangementData.SlotSize;
382 Объявляет — float SlotSizeAdjustment = 0;
383 Если (Orientation == EOrientation::Orient_Horizontal)
386   Если (ArrangementData.ChildIndexRelativeToLine == 0)
388     Записывает в LeftStop значение 0
391   Выбор ветви — switch (HAlignment)
393     Ветка HAlign_Right
394       Записывает в LeftStop значение FMath::FloorToFloat(AllottedGeometry.GetLocalSize().X - ArrangementData.WidthOfCurrentLine)
395       Выходит из ближайшего цикла или switch — break;
396     Ветка HAlign_Center
397       Записывает в LeftStop значение FMath::FloorToFloat((AllottedGeometry.GetLocalSize().X - ArrangementData.WidthOfCurrentLine) / 2.0f)
398       Выходит из ближайшего цикла или switch — break;
399     Ветка HAlign_Fill
402       Объявляет — float NewSlotSize = 0.0f;
403       Если (!FMath::IsNearlyZero(ArrangementData.WidthOfCurrentLine - ArrangementData.TotalLinePadding))
405         Записывает в NewSlotSize значение AllottedSlotSize.X / (ArrangementData.WidthOfCurrentLine - ArrangementData.TotalLinePadding) * (AllottedGeometry.GetLocalSize().X - ArrangementData.TotalLinePadding)
407       Записывает в SlotSizeAdjustment значение NewSlotSize - AllottedSlotSize.X
408       Записывает в AllottedSlotSize.X значение NewSlotSize
409       Выходит из ближайшего цикла или switch — break;
414 Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedSlotSize.X, Slot, Slot.GetPadding());
415 Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedSlotSize.Y, Slot, Slot.GetPadding());
418 Объявляет — const FVector2D PostAlignmentOffset = ArrangementData.SlotOffset + FVector2D(XResult.Offset, YResult.Offset) + FVector2D(LeftStop, 0);
419 Объявляет — const FVector2D PostAlignmentSize = FVector2D(XResult.Size, YResult.Size);
421 Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Slot.GetWidget(), PostAlignmentOffset, PostAlignmentSize))
423 Обновляет LeftStop операцией += с SlotSizeAdjustment
```

<a id="sym-1558423"></a>

## SWrapBox::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 427 · function

```
void SWrapBox::ClearChildren()
```

Передаёт управление Slots.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает Slots.Empty()
```

<a id="sym-1558424"></a>

## SWrapBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 432 · function

```
FVector2D SWrapBox::ComputeDesiredSize(float) const
```

AST · строки 432–444

```
434 Объявляет — FVector2D MyDesiredSize = FVector2D::ZeroVector;
436 Вызывает FChildArranger::Arrange(*this, [&](const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData) { // Increase desired size to the maximum X and Y positions of any child widget. MyDesiredSize.X = FMath::Max(MyDesiredSize.X, ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X); MyDesiredSize.Y = FMath::Max(MyDesiredSize.Y, ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y); })
443 Возвращает MyDesiredSize
```

<a id="sym-1558425"></a>

## SWrapBox::ComputeDesiredSize::__anonec9a31640402

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 437 · function

```
SWrapBox::ComputeDesiredSize::__anonec9a31640402(const FSlot& Slot, const FChildArranger::FArrangementData& ArrangementData)
```

Лямбда AST · строки 437–441

```
436 Захват лямбды — [&]
439 Записывает в MyDesiredSize.X значение FMath::Max(MyDesiredSize.X, ArrangementData.SlotOffset.X + ArrangementData.SlotSize.X)
440 Записывает в MyDesiredSize.Y значение FMath::Max(MyDesiredSize.Y, ArrangementData.SlotOffset.Y + ArrangementData.SlotSize.Y)
```

<a id="sym-1558426"></a>

## SWrapBox::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 446 · function

```
FChildren * SWrapBox::GetChildren()
```

Применяет унарный оператор & к Slots и возвращает результат.

AST · строки 446–449

```
448 Возвращает &Slots
```

<a id="sym-1558427"></a>

## SWrapBox::SetInnerSlotPadding

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 451 · function

```
void SWrapBox::SetInnerSlotPadding(FVector2D InInnerSlotPadding)
```

AST · строки 451–458

```
453 Если (InnerSlotPadding != InInnerSlotPadding)
455   Записывает в InnerSlotPadding значение InInnerSlotPadding
456   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558428"></a>

## SWrapBox::SetWrapSize

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 460 · function

```
void SWrapBox::SetWrapSize(TAttribute<float> InWrapSize)
```

AST · строки 460–463

```
462 Вызывает PreferredSize.Assign(*this, MoveTemp(InWrapSize))
```

<a id="sym-1558429"></a>

## SWrapBox::SetUseAllottedSize

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 465 · function

```
void SWrapBox::SetUseAllottedSize(bool bInUseAllottedSize)
```

AST · строки 465–473

```
467 Если (bUseAllottedSize != bInUseAllottedSize)
469   Записывает в bUseAllottedSize значение bInUseAllottedSize
470   Вызывает SetCanTick(bUseAllottedSize)
471   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558430"></a>

## SWrapBox::SetOrientation

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 475 · function

```
void SWrapBox::SetOrientation(EOrientation InOrientation)
```

AST · строки 475–482

```
477 Если (Orientation != InOrientation)
479   Записывает в Orientation значение InOrientation
480   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558431"></a>

## SWrapBox::SetHorizontalAlignment

Source/Runtime/Slate/Private/Widgets/Layout/SWrapBox.cpp, строка 484 · function

```
void SWrapBox::SetHorizontalAlignment(TAttribute<EHorizontalAlignment> InHAlignment)
```

AST · строки 484–487

```
486 Вызывает HAlign.Assign(*this, MoveTemp(InHAlignment))
```

<a id="sym-1558432"></a>

## SBreadcrumbTrailBase::ScrollToStart

Source/Runtime/Slate/Private/Widgets/Navigation/SBreadcrumbTrail.cpp, строка 5 · function

```
void SBreadcrumbTrailBase::ScrollToStart()
```

Передаёт управление CrumbBox->ScrollToStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает CrumbBox->ScrollToStart()
```

<a id="sym-1558433"></a>

## SBreadcrumbTrailBase::ScrollToEnd

Source/Runtime/Slate/Private/Widgets/Navigation/SBreadcrumbTrail.cpp, строка 10 · function

```
void SBreadcrumbTrailBase::ScrollToEnd()
```

Передаёт управление CrumbBox->ScrollToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает CrumbBox->ScrollToEnd()
```

<a id="sym-1558434"></a>

## FGlobalNotification::BeginNotification

Source/Runtime/Slate/Private/Widgets/Notifications/GlobalNotification.cpp, строка 8 · function

```
TSharedPtr<SNotificationItem> FGlobalNotification::BeginNotification()
```

AST · строки 8–35

```
10 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = NotificationPtr.Pin();
12 Если (NotificationItem.IsValid())
14   Вызывает NotificationItem->ExpireAndFadeout()
15   Вызывает NotificationPtr.Reset()
18 Объявляет — FNotificationInfo Info(FText::GetEmpty());
19 Записывает в Info.bFireAndForget значение false
22 Записывает в Info.FadeOutDuration значение 0.0f
23 Записывает в Info.ExpireDuration значение 0.0f
25 Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
26 Записывает в NotificationPtr значение NotificationItem
28 Если (NotificationItem.IsValid())
30   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
31   Вызывает NotificationItem->SetVisibility(EVisibility::HitTestInvisible)
34 Возвращает NotificationItem
```

<a id="sym-1558435"></a>

## FGlobalNotification::EndNotification

Source/Runtime/Slate/Private/Widgets/Notifications/GlobalNotification.cpp, строка 37 · function

```
void FGlobalNotification::EndNotification()
```

AST · строки 37–49

```
39 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = NotificationPtr.Pin();
41 Если (NotificationItem.IsValid())
43   Вызывает NotificationItem->SetText(FText::GetEmpty())
44   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
45   Вызывает NotificationItem->ExpireAndFadeout()
47   Вызывает NotificationPtr.Reset()
```

<a id="sym-1558436"></a>

## FGlobalNotification::TickNotification

Source/Runtime/Slate/Private/Widgets/Notifications/GlobalNotification.cpp, строка 51 · function

```
void FGlobalNotification::TickNotification(float DeltaTime)
```

AST · строки 51–86

```
53 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = NotificationPtr.Pin();
54 Объявляет — const bool bIsNotificationActive = NotificationItem.IsValid() && NotificationItem->GetCompletionState() == SNotificationItem::CS_Pending;
55 Объявляет — const bool bShouldShowNotification = ShouldShowNotification(bIsNotificationActive);
58 Объявляет — const double TimeNowInSeconds = FPlatformTime::Seconds();
59 Если (bShouldShowNotification && !bIsNotificationActive)
61   Если (NextEnableTimeInSeconds == 0.0)
63     Записывает в NextEnableTimeInSeconds значение TimeNowInSeconds + EnableDelayInSeconds
66   Если (TimeNowInSeconds >= NextEnableTimeInSeconds)
68     Записывает в NotificationItem значение BeginNotification()
72 Иначе
72   Если (!bShouldShowNotification)
74     Если (bIsNotificationActive)
76       Вызывает EndNotification()
79     Записывает в NextEnableTimeInSeconds значение 0.0
82 Если (bShouldShowNotification && NotificationItem.IsValid())
84   Вызывает SetNotificationText(NotificationItem)
```

<a id="sym-1558437"></a>

## SErrorHint::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 7 · function

```
void SErrorHint::Construct(const FArguments & InArgs)
```

AST · строки 7–27

```
9 Вызывает SetContentScale(MakeAttributeSP(this, &SErrorHint::GetDesiredSizeScale))
11 Записывает в ExpandAnimation значение FCurveSequence(0.0f, 0.15f)
13 Записывает в CustomVisibility значение GetVisibilityAttribute().ToAttribute()
14 Вызывает SetVisibility(MakeAttributeSP(this, &SErrorHint::MyVisibility))
16 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( FMargin(3,0) ) [ SAssignNew( ImageWidget, SImage ) .Image( FCoreStyle::Get().GetBrush("Icons.Error") ) .ToolTipText( this, &SErrorHint::GetErrorText ) ]
26 Вызывает SetError( InArgs._ErrorText )
```

<a id="sym-1558438"></a>

## SErrorHint::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 29 · function

```
void SErrorHint::SetError(const FText & InErrorText)
```

AST · строки 29–38

```
31 Если ( ErrorText.IsEmpty() && !InErrorText.IsEmpty() )
33   Вызывает ExpandAnimation.Play( this->AsShared() )
36 Записывает в ErrorText значение InErrorText
37 Вызывает SetToolTipText( ErrorText )
```

<a id="sym-1558439"></a>

## SErrorHint::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 40 · function

```
void SErrorHint::SetError(const FString & InErrorText)
```

AST · строки 40–43

```
42 Вызывает SetError( FText::FromString(InErrorText) )
```

<a id="sym-1558440"></a>

## SErrorHint::HasError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 45 · function

```
bool SErrorHint::HasError() const
```

AST · строки 45–48

```
47 Возвращает !ErrorText.IsEmpty()
```

<a id="sym-1558441"></a>

## SErrorHint::AsWidget

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 50 · function

```
TSharedRef<SWidget> SErrorHint::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает SharedThis(this)
```

<a id="sym-1558442"></a>

## SErrorHint::MyVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 55 · function

```
EVisibility SErrorHint::MyVisibility() const
```

AST · строки 55–60

```
57 Возвращает HasError() ? CustomVisibility.Get(EVisibility::Visible) : EVisibility::Hidden
```

<a id="sym-1558443"></a>

## SErrorHint::GetDesiredSizeScale

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 62 · function

```
FVector2D SErrorHint::GetDesiredSizeScale() const
```

AST · строки 62–66

```
64 Объявляет — const float AnimAmount = ExpandAnimation.GetLerp();
65 Возвращает FVector2D( 1.0f, AnimAmount )
```

<a id="sym-1558444"></a>

## SErrorHint::GetErrorText

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorHint.cpp, строка 68 · function

```
FText SErrorHint::GetErrorText() const
```

AST · строки 68–71

```
70 Возвращает ErrorText
```

<a id="sym-1558445"></a>

## SErrorText::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 6 · function

```
void SErrorText::Construct(const FArguments & InArgs)
```

AST · строки 6–29

```
8 Записывает в ExpandAnimation значение FCurveSequence(0.0f, 0.15f)
10 Записывает в CustomVisibility значение GetVisibilityAttribute().ToAttribute()
11 Вызывает SetVisibility(MakeAttributeSP(this, &SErrorText::MyVisibility))
13 Вызывает SBorder::Construct( SBorder::FArguments() .BorderBackgroundColor( InArgs._BackgroundColor ) .BorderImage( FCoreStyle::Get().GetBrush("ErrorReporting.Box") ) .ContentScale( this, &SErrorText::GetDesiredSizeScale ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( FMargin(3,0) ) [ SAssignNew( TextBlock, STextBlock ) .ColorAndOpacity( FCoreStyle::Get().GetColor("ErrorReporting.ForegroundColor") ) .Font(InArgs._Font) .AutoWrapText(InArgs._AutoWrapText) ] )
28 Вызывает SetError( InArgs._ErrorText )
```

<a id="sym-1558446"></a>

## SErrorText::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 31 · function

```
void SErrorText::SetError(const FText & InErrorText)
```

AST · строки 31–39

```
33 Если ( TextBlock->GetText().IsEmpty() && !InErrorText.IsEmpty() )
35   Вызывает ExpandAnimation.Play( this->AsShared() )
38 Вызывает TextBlock->SetText( InErrorText )
```

<a id="sym-1558447"></a>

## SErrorText::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 41 · function

```
void SErrorText::SetError(const FString & InErrorText)
```

AST · строки 41–44

```
43 Вызывает SetError( FText::FromString(InErrorText) )
```

<a id="sym-1558448"></a>

## SErrorText::HasError

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 46 · function

```
bool SErrorText::HasError() const
```

AST · строки 46–49

```
48 Возвращает ! TextBlock->GetText().IsEmpty()
```

<a id="sym-1558449"></a>

## SErrorText::AsWidget

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 51 · function

```
TSharedRef<SWidget> SErrorText::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает SharedThis(this)
```

<a id="sym-1558450"></a>

## SErrorText::MyVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 56 · function

```
EVisibility SErrorText::MyVisibility() const
```

AST · строки 56–61

```
58 Возвращает (!TextBlock->GetText().IsEmpty()) ? CustomVisibility.Get() : EVisibility::Collapsed
```

<a id="sym-1558451"></a>

## SErrorText::GetDesiredSizeScale

Source/Runtime/Slate/Private/Widgets/Notifications/SErrorText.cpp, строка 63 · function

```
FVector2D SErrorText::GetDesiredSizeScale() const
```

AST · строки 63–67

```
65 Объявляет — const float AnimAmount = ExpandAnimation.GetLerp();
66 Возвращает FVector2D( 1.0f, AnimAmount )
```

<a id="sym-1558452"></a>

## SNotificationBackground::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationBackground.cpp, строка 6 · function

```
void SNotificationBackground::Construct(const FArguments & InArgs)
```

AST · строки 6–26

```
8 Записывает в WatermarkBrush значение FAppStyle::Get().GetBrush("NotificationList.Watermark")
9 Записывает в BorderBrush значение FAppStyle::Get().GetBrush("NotificationList.ItemBackground_Border")
11 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
13 Записывает в WatermarkTint значение FStyleColors::Notifications.GetSpecifiedColor() * FLinearColor(1.15f, 1.15f, 1.15f, 1.0f)
15 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(InArgs._Padding) .BorderBackgroundColor(InArgs._BorderBackgroundColor) .ColorAndOpacity(InArgs._ColorAndOpacity) .DesiredSizeScale(InArgs._DesiredSizeScale) [ InArgs._Content.Widget ] )
```

<a id="sym-1558453"></a>

## SNotificationBackground::OnPaint

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationBackground.cpp, строка 28 · function

```
int32 SNotificationBackground::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 28–62

```
30 Если (WatermarkBrush && WatermarkBrush->DrawAs != ESlateBrushDrawType::NoDrawType)
33   Объявляет — const float SizeY = AllottedGeometry.GetLocalSize().Y;
34   Объявляет — const float WatermarkSize = FMath::Clamp(SizeY * 2.50f, 130.0f, 220.0f);
37   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BorderBrush, ESlateDrawEffect::None, BorderBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint())
45   Вызывает OutDrawElements.PushClip(FSlateClippingZone(MyCullingRect.InsetBy(FMargin(2))))
47   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(WatermarkSize, WatermarkSize), FSlateLayoutTransform(FVector2f(4.0f, 4.0f))), WatermarkBrush, ESlateDrawEffect::None, WatermarkTint * InWidgetStyle.GetColorAndOpacityTint() * GetBorderBackgroundColor().GetColor(InWidgetStyle))
55   Вызывает OutDrawElements.PopClip()
59 Объявляет — int32 OutLayerId = SBorder::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId+2, InWidgetStyle, bParentEnabled);
61 Возвращает OutLayerId
```

<a id="sym-1558454"></a>

## SNotificationExtendable::SNotificationExtendable

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 34 · function

```
SNotificationExtendable::SNotificationExtendable()
```

AST · строки 34–39

```
36 Вызывает SetCanTick(false)
38 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &SNotificationExtendable::Update))
```

<a id="sym-1558455"></a>

## SNotificationExtendable::~SNotificationExtendable

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 41 · function

```
SNotificationExtendable::~SNotificationExtendable()
```

AST · строки 41–50

```
44 Если ( ThrottleHandle.IsValid() )
46   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode( ThrottleHandle )
49 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
```

<a id="sym-1558456"></a>

## SNotificationExtendable::SetText

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 54 · function

```
void SNotificationExtendable::SetText(const TAttribute<FText> & InText)
```

AST · строки 54–58

```
56 Записывает в Text значение InText
57 Вызывает MyTextBlock->SetText( Text )
```

<a id="sym-1558457"></a>

## SNotificationExtendable::SetSubText

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 61 · function

```
void SNotificationExtendable::SetSubText(const TAttribute<FText> & InSubText)
```

AST · строки 61–65

```
63 Записывает в SubText значение InSubText
64 Вызывает MySubTextBlock->SetText(SubText)
```

<a id="sym-1558458"></a>

## SNotificationExtendable::GetCompletionState

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 67 · function

```
ECompletionState SNotificationExtendable::GetCompletionState() const
```

AST · строки 67–70

```
69 Возвращает CompletionState
```

<a id="sym-1558459"></a>

## SNotificationExtendable::SetCompletionState

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 72 · function

```
void SNotificationExtendable::SetCompletionState(ECompletionState State)
```

AST · строки 72–82

```
74 Записывает в CompletionState значение State
76 Если (State == CS_Success || State == CS_Fail)
78   Записывает в CompletionStateAnimation значение FCurveSequence()
79   Записывает в GlowCurve значение CompletionStateAnimation.AddCurve(0.f, 0.75f)
80   Вызывает CompletionStateAnimation.Play( this->AsShared() )
```

<a id="sym-1558460"></a>

## SNotificationExtendable::ExpireAndFadeout

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 84 · function

```
void SNotificationExtendable::ExpireAndFadeout()
```

Выполняет присваивание bAutoExpire из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в bAutoExpire значение true
```

<a id="sym-1558461"></a>

## SNotificationExtendable::Fadein

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 90 · function

```
void SNotificationExtendable::Fadein(const bool bAllowThrottleWhenFrameRateIsLow)
```

AST · строки 90–120

```
93 Вызывает SetVisibility(EVisibility::Visible)
95 Объявляет — TSharedRef<SWidget> Self = AsShared();
98 Записывает в FadeAnimation значение FCurveSequence()
99 Записывает в FadeCurve значение FadeAnimation.AddCurve(0.f, FadeInDuration.Get())
100 Вызывает FadeAnimation.Play(Self)
102 Записывает в ThrobberAnimation значение FCurveSequence(0.0f, 1.0f)
103 Вызывает ThrobberAnimation.Play(Self, true)
106 Записывает в IntroAnimation значение FCurveSequence()
107 Записывает в ScaleCurveX значение IntroAnimation.AddCurve(0.2f, 0.3f, ECurveEaseFunction::QuadOut)
108 Записывает в ScaleCurveY значение IntroAnimation.AddCurve(0.f, 0.2f)
109 Записывает в GlowCurve значение IntroAnimation.AddCurve(0.5f, 0.55f, ECurveEaseFunction::QuadOut)
110 Вызывает IntroAnimation.Play(Self)
113 Если ( FadeInDuration.Get() > KINDA_SMALL_NUMBER && bAllowThrottleWhenFrameRateIsLow && !ThrottleHandle.IsValid() )
115   Если ( !FSlateApplication::Get().IsRunningAtTargetFrameRate() )
117     Записывает в ThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
```

<a id="sym-1558462"></a>

## SNotificationExtendable::Fadeout

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 123 · function

```
void SNotificationExtendable::Fadeout()
```

AST · строки 123–129

```
126 Записывает в FadeAnimation значение FCurveSequence()
127 Записывает в FadeCurve значение FadeAnimation.AddCurve(0.f, FadeOutDuration.Get())
128 Вызывает FadeAnimation.PlayReverse(this->AsShared())
```

<a id="sym-1558463"></a>

## SNotificationExtendable::Pulse

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 131 · function

```
void SNotificationExtendable::Pulse(const FLinearColor & GlowColor)
```

AST · строки 131–137

```
133 Записывает в DefaultGlowColor значение GlowColor
134 Записывает в CompletionStateAnimation значение FCurveSequence()
135 Записывает в GlowCurve значение CompletionStateAnimation.AddCurve(0.f, 0.75f)
136 Вызывает CompletionStateAnimation.Play(this->AsShared())
```

<a id="sym-1558464"></a>

## SNotificationExtendable::SetExpireDuration

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 140 · function

```
void SNotificationExtendable::SetExpireDuration(float Duration)
```

Выполняет присваивание ExpireDuration из Duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в ExpireDuration значение Duration
```

<a id="sym-1558465"></a>

## SNotificationExtendable::SetFadeInDuration

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 146 · function

```
void SNotificationExtendable::SetFadeInDuration(float Duration)
```

Выполняет присваивание FadeInDuration из Duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в FadeInDuration значение Duration
```

<a id="sym-1558466"></a>

## SNotificationExtendable::SetFadeOutDuration

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 152 · function

```
void SNotificationExtendable::SetFadeOutDuration(float Duration)
```

Выполняет присваивание FadeOutDuration из Duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в FadeOutDuration значение Duration
```

<a id="sym-1558467"></a>

## SNotificationExtendable::Update

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 157 · function

```
bool SNotificationExtendable::Update(float InDeltaTime)
```

AST · строки 157–188

```
159 Объявляет — bool bIsFadingOut = FadeAnimation.IsInReverse();
160 Если (bAutoExpire)
162   Обновляет InternalTime операцией += с InDeltaTime
164   Если (!bIsFadingOut && InternalTime > (FadeInDuration.Get() + ExpireDuration.Get()))
168     Вызывает Fadeout()
169     Записывает в bIsFadingOut значение true
173 Объявляет — const bool bIsCurrentlyPlaying = FadeAnimation.IsPlaying();
174 Если (bIsFadingOut && !bIsCurrentlyPlaying)
177   Вызывает FadeoutComplete()
180 Объявляет — const bool bIsIntroPlaying = IntroAnimation.IsPlaying();
181 Если (!bIsIntroPlaying && ThrottleHandle.IsValid())
184   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode( ThrottleHandle )
187 Возвращает true
```

<a id="sym-1558468"></a>

## SNotificationExtendable::FadeoutComplete

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 192 · function

```
void SNotificationExtendable::FadeoutComplete()
```

AST · строки 192–212

```
195 Записывает в FadeAnimation значение FCurveSequence()
196 Записывает в FadeCurve значение FCurveHandle()
199 Вызывает SetCompletionState(CS_None)
202 Если ( ThrottleHandle.IsValid() )
204   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode( ThrottleHandle )
208 Если (TSharedPtr< SNotificationList> MyListPinned = MyList.Pin())
210   Вызывает MyListPinned->NotificationItemFadedOut(SharedThis(this))
```

<a id="sym-1558469"></a>

## SNotificationExtendable::GetContentColor

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 215 · function

```
FSlateColor SNotificationExtendable::GetContentColor() const
```

Возвращает результат GetContentColorRaw без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает GetContentColorRaw()
```

<a id="sym-1558470"></a>

## SNotificationExtendable::GetContentColorRaw

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 221 · function

```
FLinearColor SNotificationExtendable::GetContentColorRaw() const
```

AST · строки 221–237

```
225 Если (TSharedPtr<SNotificationList> MyListPinned = MyList.Pin())
227   Если (TSharedPtr<SWindow> MyWindow = MyListPinned->ParentWindowPtr.Pin())
229     Вызывает MyWindow->SetOpacity(FadeCurve.GetLerp())
231   Возвращает FLinearColor(1,1,1,1)
233 Иначе
235   Возвращает FMath::Lerp( FLinearColor(1,1,1,0), FLinearColor(1,1,1,1), FadeCurve.GetLerp() )
```

<a id="sym-1558471"></a>

## SNotificationExtendable::GetGlowColor

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 240 · function

```
FSlateColor SNotificationExtendable::GetGlowColor() const
```

AST · строки 240–255

```
242 Объявляет — float GlowAlpha = 1.0f - GlowCurve.GetLerp();
244 Если (GlowAlpha == 1.0f)
246   Записывает в GlowAlpha значение 0.0f
249 Выбор ветви — switch (CompletionState)
251   Ветка CS_Success
251     Возвращает FLinearColor(0,1,0,GlowAlpha)
252   Ветка CS_Fail
252     Возвращает FLinearColor(1,0,0,GlowAlpha)
253   Ветка default
253     Возвращает DefaultGlowColor.CopyWithNewOpacity(GlowAlpha)
```

<a id="sym-1558472"></a>

## SNotificationExtendable::GetItemScale

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 258 · function

```
FVector2D SNotificationExtendable::GetItemScale() const
```

AST · строки 258–261

```
260 Возвращает FVector2D( ScaleCurveX.GetLerp(), ScaleCurveY.GetLerp() )
```

<a id="sym-1558473"></a>

## SNotificationExtendable::GetIconPadding

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 263 · function

```
FMargin SNotificationExtendable::GetIconPadding() const
```

AST · строки 263–272

```
265 Если (GetThrobberVisibility().IsVisible())
268   Возвращает FMargin(-6.0f, 0.0f, 0.0f, 0.0f)
271 Возвращает FMargin(0)
```

<a id="sym-1558474"></a>

## SNotificationExtendable::GetThrobberVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 275 · function

```
EVisibility SNotificationExtendable::GetThrobberVisibility() const
```

AST · строки 275–278

```
277 Возвращает CompletionState == CS_Pending ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1558475"></a>

## SNotificationExtendable::GetThrobberTransform

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 280 · function

```
TOptional<FSlateRenderTransform> SNotificationExtendable::GetThrobberTransform() const
```

AST · строки 280–284

```
282 Объявляет — const float DeltaAngle = ThrobberAnimation.GetLerp()*2*PI;
283 Возвращает FSlateRenderTransform(FQuat2D(DeltaAngle))
```

<a id="sym-1558476"></a>

## SNotificationExtendable::GetSuccessFailImageVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 286 · function

```
EVisibility SNotificationExtendable::GetSuccessFailImageVisibility() const
```

AST · строки 286–289

```
288 Возвращает (CompletionState == CS_Success || CompletionState == CS_Fail) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1558477"></a>

## SNotificationExtendable::GetNotificationIcon

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 291 · function

```
const FSlateBrush * SNotificationExtendable::GetNotificationIcon() const
```

AST · строки 291–302

```
293 Выбор ветви — switch (CompletionState)
295   Ветка ECompletionState::CS_Success
296     Возвращает FAppStyle::Get().GetBrush("Icons.SuccessWithColor.Large")
297   Ветка ECompletionState::CS_Fail
298     Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor.Large")
299   Ветка default
300     Возвращает BaseIcon.Get()
```

<a id="sym-1558478"></a>

## SNotificationItemImpl::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 368 · function

```
SNotificationItemImpl::SLATE_BEGIN_ARGS(SNotificationItemImpl)
```

AST · строки 368–375

```
369 Инициализирует — : _Text() , _Image() , _FadeInDuration(0.5f) , _FadeOutDuration(2.f) , _ExpireDuration(1.f) , _WidthOverride(FOptionalSize())
375 Пустое тело функции.
```

<a id="sym-1558479"></a>

## SNotificationItemImpl::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 378 · prototype

```
SNotificationItemImpl::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this text block
```

<a id="sym-1558480"></a>

## SNotificationItemImpl::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 406 · prototype

```
SNotificationItemImpl::SLATE_ATTRIBUTE(FText,CheckBoxText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Text to display for the check box message
```

<a id="sym-1558481"></a>

## SNotificationItemImpl::SLATE_EVENT

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 408 · prototype

```
SNotificationItemImpl::SLATE_EVENT(FSimpleDelegate,Hyperlink)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
When set this will display as a hyperlink on the right side of the notification.
```

<a id="sym-1558482"></a>

## SNotificationItemImpl::SLATE_END_ARGS

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 412 · function

```
SNotificationItemImpl::SLATE_END_ARGS()
```

Границы Ctags · строки 412–440

```
420 Записывает в CompletionState значение CS_None
422 Записывает в Text значение InArgs._Text
423 Записывает в SubText значение InArgs._SubText
425 Записывает в FadeInDuration значение InArgs._FadeInDuration
426 Записывает в FadeOutDuration значение InArgs._FadeOutDuration
427 Записывает в ExpireDuration значение InArgs._ExpireDuration
429 Операция — ChildSlot [ SNew(SNotificationBackground) .Padding(FMargin(16, 8)) .BorderBackgroundColor(this, &SNotificationItemImpl::GetContentColor) .ColorAndOpacity(this, &SNotificationItemImpl::GetContentColorRaw) .DesiredSizeScale(this, &SNotificationItemImpl::GetItemScale) [ ConstructInternals(InArgs) ] ]
```

<a id="sym-1558483"></a>

## SNotificationItemImpl::ConstructInternals

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 445 · function

```
TSharedRef<SWidget> SNotificationItemImpl::ConstructInternals(const FArguments & InArgs)
```

AST · строки 445–622

```
447 Записывает в CheckBoxStateChanged значение InArgs._CheckBoxStateChanged
448 Записывает в Hyperlink значение InArgs._Hyperlink
449 Записывает в HyperlinkText значение InArgs._HyperlinkText
450 Записывает в BaseIcon значение InArgs._Image
453 Объявляет — TSharedRef<SVerticalBox> InteractiveWidgetsBox = SNew(SVerticalBox);
454 Объявляет — TSharedRef<SWidget> CopyToClipboardButton = SNullWidget::NullWidget;
456 Если (InArgs._bUseCopyToClipboard)
458   Операция — SAssignNew(CopyToClipboardButton, SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(0.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CopyToClipboard", "Copy to Clipboard")) .OnClicked(this, &SNotificationItemImpl::OnCopyTextToClipboard) .ContentPadding(0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
477 Операция — InteractiveWidgetsBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(MyTextBlock, STextBlock) .Text(Text) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) .WrapTextAt(InArgs._WidthOverride.IsSet() ? InArgs._WidthOverride.Get()-50.0f : 0.0f ) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.f) [ CopyToClipboardButton ] ]
497 Операция — InteractiveWidgetsBox->AddSlot() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .AutoHeight() [ SAssignNew(MySubTextBlock, SRichTextBlock) .Text(SubText) .TextStyle(FAppStyle::Get(), "NotificationList.WidgetText") .Visibility_Lambda([this]() { return SubText.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible; }) .WrapTextAt(InArgs._WidthOverride.IsSet() ? InArgs._WidthOverride.Get() - 50.0f : 0.0f) + SRichTextBlock::HyperlinkDecorator(TEXT("a"), FSlateHyperlinkRun::FOnClick::CreateLambda([](const FSlateHyperlinkRun::FMetadata& Metadata) { const FString* Url = Metadata.Find(TEXT("href")); if (Url && !Url->IsEmpty()) { FPlatformProcess::LaunchURL(**Url, nullptr, nullptr); } })) ]
518 Операция — InteractiveWidgetsBox->AddSlot() .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Visibility(this, &SNotificationItemImpl::GetHyperlinkVisibility) .Text(this, &SNotificationItemImpl::GetHyperlinkText) .OnNavigate(this, &SNotificationItemImpl::OnHyperlinkClicked) .ToolTipText(this, &SNotificationItemImpl::GetHyperlinkText) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
534 Операция — InteractiveWidgetsBox->AddSlot() .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SCheckBox) .Visibility(this, &SNotificationItemImpl::GetCheckBoxVisibility) .IsChecked(InArgs._CheckBoxState) .OnCheckStateChanged(CheckBoxStateChanged) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(InArgs._CheckBoxText) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) .ToolTipText(InArgs._CheckBoxText) ] ]
556 Объявляет — TSharedRef<SHorizontalBox> ButtonsBox = SNew(SHorizontalBox);
558 Перебор — for (const FNotificationButtonInfo& Button : InArgs._ButtonDetails)
560   Операция — ButtonsBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SButton) .Text(Button.Text) .ToolTipText(Button.ToolTip.IsSet() ? Button.ToolTip : Button.Text) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) .OnClicked(this, &SNotificationItemImpl::OnButtonClicked, Button.Callback) .Visibility( this, &SNotificationItemImpl::GetButtonVisibility, Button.VisibilityCallback, Button.VisibilityOnNone, Button.VisibilityOnPending, Button.VisibilityOnSuccess, Button.VisibilityOnFail ) .IsEnabled( this, &SNotificationItemImpl::IsButtonEnabled, Button.IsEnabledCallback ) ]
575 Операция — InteractiveWidgetsBox->AddSlot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ ButtonsBox ]
585 Возвращает SNew(SBox) .WidthOverride(InArgs._WidthOverride) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(MakeAttributeSP(this, &SNotificationItemImpl::GetIconPadding)) .VAlign(VAlign_Top) .HAlign(HAlign_Left) [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("NotificationList.Throbber")) .Visibility(InArgs._bUseThrobber ? MakeAttributeSP(this, &SNotificationItemImpl::GetThrobberVisibility) : EVisibility::Collapsed) .RenderTransform(this, &SNotificationItemImpl::GetThrobberTransform) .RenderTransformPivot(FVector2D(.5f,.5f)) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(InArgs._bUseSuccessFailIcons ? MakeAttributeSP<const FSlateBrush*>(this, &SNotificationItemImpl::GetNotificationIcon) : BaseIcon) .DesiredSizeOverride(FVector2D(32,32)) ] ] + SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) [ InteractiveWidgetsBox ] ]
```

<a id="sym-1558484"></a>

## SNotificationItemImpl::ConstructInternals::__anonec13e4600102

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 504 · function

```
SNotificationItemImpl::ConstructInternals::__anonec13e4600102()
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [this]
504 Возвращает SubText.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible
```

<a id="sym-1558485"></a>

## SNotificationItemImpl::ConstructInternals::__anonec13e4600202

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 508 · function

```
SNotificationItemImpl::ConstructInternals::__anonec13e4600202(const FSlateHyperlinkRun::FMetadata& Metadata)
```

Лямбда AST · строки 508–514

```
507 Захват лямбды — []
509 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
510 Если (Url && !Url->IsEmpty())
512   Вызывает FPlatformProcess::LaunchURL(**Url, nullptr, nullptr)
```

<a id="sym-1558486"></a>

## SNotificationItemImpl::SetHyperlink

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 625 · function

```
void SNotificationItemImpl::SetHyperlink(const FSimpleDelegate & InHyperlink,const TAttribute<FText> & InHyperlinkText=TAttribute<FText> ())
```

AST · строки 625–634

```
627 Записывает в Hyperlink значение InHyperlink
630 Если ( InHyperlinkText.IsBound() || InHyperlinkText.IsSet() )
632   Записывает в HyperlinkText значение InHyperlinkText
```

<a id="sym-1558487"></a>

## SNotificationItemImpl::IsButtonEnabled

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 639 · function

```
bool SNotificationItemImpl::IsButtonEnabled(const FNotificationButtonInfo::FIsEnabledDelegate IsEnabledCallback) const
```

AST · строки 639–642

```
641 Возвращает !IsEnabledCallback.IsBound() || IsEnabledCallback.Execute(CompletionState)
```

<a id="sym-1558488"></a>

## SNotificationItemImpl::GetButtonVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 645 · function

```
EVisibility SNotificationItemImpl::GetButtonVisibility(const FNotificationButtonInfo::FVisibilityDelegate VisibilityCallback,const EVisibility VisibilityOnNone,const EVisibility VisibilityOnPending,const EVisibility VisibilityOnSuccess,const EVisibility VisibilityOnFail) const
```

AST · строки 645–661

```
647 Если (VisibilityCallback.IsBound())
649   Возвращает VisibilityCallback.Execute(CompletionState)
651 Выбор ветви — switch ( CompletionState )
653   Ветка SNotificationItem::CS_None
653     Возвращает VisibilityOnNone
654   Ветка SNotificationItem::CS_Pending
654     Возвращает VisibilityOnPending
655   Ветка SNotificationItem::CS_Success
655     Возвращает VisibilityOnSuccess
656   Ветка SNotificationItem::CS_Fail
656     Возвращает VisibilityOnFail
657   Ветка default
658     Вызывает check( false )
659     Возвращает EVisibility::Visible
```

<a id="sym-1558489"></a>

## SNotificationItemImpl::GetCheckBoxVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 664 · function

```
EVisibility SNotificationItemImpl::GetCheckBoxVisibility() const
```

AST · строки 664–667

```
666 Возвращает CheckBoxStateChanged.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1558490"></a>

## SNotificationItemImpl::GetHyperlinkVisibility

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 670 · function

```
EVisibility SNotificationItemImpl::GetHyperlinkVisibility() const
```

AST · строки 670–673

```
672 Возвращает Hyperlink.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1558491"></a>

## SNotificationItemImpl::GetHyperlinkText

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 676 · function

```
FText SNotificationItemImpl::GetHyperlinkText() const
```

Возвращает результат HyperlinkText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает HyperlinkText.Get()
```

<a id="sym-1558492"></a>

## SNotificationItemImpl::GetClipboardText

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 682 · function

```
FText SNotificationItemImpl::GetClipboardText() const
```

AST · строки 682–696

```
684 Объявляет — FTextBuilder ClipboardTextBuilder;
685 Если (Text.IsSet())
687   Вызывает ClipboardTextBuilder.AppendLine(Text.Get())
690 Если (SubText.IsSet())
692   Вызывает ClipboardTextBuilder.AppendLine(SubText.Get())
695 Возвращает ClipboardTextBuilder.ToText()
```

<a id="sym-1558493"></a>

## SNotificationItemImpl::OnButtonClicked

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 701 · function

```
FReply SNotificationItemImpl::OnButtonClicked(FSimpleDelegate InCallback)
```

AST · строки 701–705

```
703 Вызывает InCallback.ExecuteIfBound()
704 Возвращает FReply::Handled()
```

<a id="sym-1558494"></a>

## SNotificationItemImpl::OnHyperlinkClicked

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 708 · function

```
void SNotificationItemImpl::OnHyperlinkClicked() const
```

Передаёт управление Hyperlink.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 708–711

```
710 Вызывает Hyperlink.ExecuteIfBound()
```

<a id="sym-1558495"></a>

## SNotificationItemImpl::OnCopyTextToClipboard

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 713 · function

```
FReply SNotificationItemImpl::OnCopyTextToClipboard() const
```

AST · строки 713–717

```
715 Вызывает FPlatformApplicationMisc::ClipboardCopy(*GetClipboardText().ToString())
716 Возвращает FReply::Handled()
```

<a id="sym-1558496"></a>

## SNotificationItemExternalImpl::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 738 · function

```
SNotificationItemExternalImpl::SLATE_BEGIN_ARGS(SNotificationItemExternalImpl)
```

AST · строки 738–742

```
739 Инициализирует — : _FadeInDuration(0.5f) , _FadeOutDuration(2.f) , _ExpireDuration(1.f)
742 Пустое тело функции.
```

<a id="sym-1558497"></a>

## SNotificationItemExternalImpl::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 745 · function

```
SNotificationItemExternalImpl::SLATE_ATTRIBUTE(float,FadeInDuration)
```

Границы Ctags · строки 745–823

```
764 Вызывает check(InArgs._ContentWidget.IsValid())
766 Записывает в FadeInDuration значение InArgs._FadeInDuration
767 Записывает в FadeOutDuration значение InArgs._FadeOutDuration
768 Записывает в ExpireDuration значение InArgs._ExpireDuration
769 Записывает в NotificationWidget значение InArgs._ContentWidget
771 Объявляет — TSharedRef<SWidget> Internals = SNullWidget::NullWidget;
773 Если (NotificationWidget->UseNotificationBackground())
775   Записывает в Internals значение SNew(SNotificationBackground) .Padding(FMargin(16, 8)) .BorderBackgroundColor(this, &SNotificationItemExternalImpl::GetContentColor) .ColorAndOpacity(this, &SNotificationItemExternalImpl::GetContentColorRaw) .DesiredSizeScale(this, &SNotificationItemExternalImpl::GetItemScale) [ SNew(SBox) .WidthOverride(InArgs._WidthOverride) [ NotificationWidget->AsWidget() ] ]
789 Иначе
791   Записывает в Internals значение SNew(SBorder) .Padding(0.f) .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .BorderBackgroundColor(this, &SNotificationItemExternalImpl::GetContentColor) .ColorAndOpacity(this, &SNotificationItemExternalImpl::GetContentColorRaw) .DesiredSizeScale(this, &SNotificationItemExternalImpl::GetItemScale) [ SNew(SBox) .WidthOverride(InArgs._WidthOverride) [ SNew(SOverlay) + SOverlay::Slot() [ NotificationWidget->AsWidget() ] + SOverlay::Slot() [ SNew(SBorder) .Padding(0) .BorderImage(FCoreStyle::Get().GetBrush("NotificationList.ItemBackground_Border_Transparent")) .BorderBackgroundColor(this, &SNotificationItemExternalImpl::GetGlowColor) .Visibility(EVisibility::SelfHitTestInvisible) ] ] ]
819 Операция — ChildSlot [ Internals ]
```

<a id="sym-1558498"></a>

## SNotificationItemExternalImpl::SetCompletionState

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 826 · function

```
void SNotificationItemExternalImpl::SetCompletionState(ECompletionState State)
```

AST · строки 826–831

```
828 Вызывает SNotificationItemImpl::SetCompletionState(State)
830 Вызывает NotificationWidget->OnSetCompletionState(State)
```

<a id="sym-1558499"></a>

## FNotificationInfo::ShowCopyToClipboadHyperlink

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 840 · function

```
void FNotificationInfo::ShowCopyToClipboadHyperlink()
```

AST · строки 840–862

```
842 Записывает в HyperlinkText значение LOCTEXT("CopyToClipboard", "Copy to Clipboard")
843 Записывает в Hyperlink значение FSimpleDelegate::CreateLambda( [Text = Text, SubText = SubText]() { TStringBuilder<1024> StrBuilder; if (Text.IsSet()) { StrBuilder << Text.Get().ToString(); } if (SubText.IsSet()) { if (StrBuilder.Len() > 0) { StrBuilder << TEXT("\n"); } StrBuilder << SubText.Get().ToString(); } FPlatformApplicationMisc::ClipboardCopy(StrBuilder.ToString()); })
```

<a id="sym-1558500"></a>

## FNotificationInfo::ShowCopyToClipboadHyperlink::__anonec13e4600302

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 845 · function

```
FNotificationInfo::ShowCopyToClipboadHyperlink::__anonec13e4600302()
```

Лямбда AST · строки 845–861

```
844 Захват лямбды — [Text = Text, SubText = SubText]
846 Объявляет — TStringBuilder<1024> StrBuilder;
847 Если (Text.IsSet())
849   Операция — StrBuilder << Text.Get().ToString()
851 Если (SubText.IsSet())
853   Если (StrBuilder.Len() > 0)
855     Операция — StrBuilder << TEXT("\n")
857   Операция — StrBuilder << SubText.Get().ToString()
860 Вызывает FPlatformApplicationMisc::ClipboardCopy(StrBuilder.ToString())
```

<a id="sym-1558501"></a>

## SNotificationList::AddNotification

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 867 · function

```
TSharedRef<SNotificationItem> SNotificationList::AddNotification(const FNotificationInfo & Info)
```

AST · строки 867–937

```
869 Объявляет — TSharedPtr<SNotificationExtendable> NewItem;
871 Если (FSlateNotificationManager::Get().AreNotificationsAllowed())
873   Если (Info.ContentWidget.IsValid())
875     Записывает в NewItem значение SNew(SNotificationItemExternalImpl) .ContentWidget(Info.ContentWidget) .FadeInDuration(Info.FadeInDuration) .ExpireDuration(Info.ExpireDuration) .FadeOutDuration(Info.FadeOutDuration) .WidthOverride(Info.WidthOverride)
882   Иначе
884     Объявляет — static const FSlateBrush* CachedImage = FAppStyle::Get().GetBrush("UnrealCircle.Thick");
887     Записывает в NewItem значение SNew(SNotificationItemImpl) .Text(Info.Text) .SubText(Info.SubText) .ButtonDetails(Info.ButtonDetails) .Image((Info.Image != nullptr) ? Info.Image : CachedImage) .FadeInDuration(Info.FadeInDuration) .ExpireDuration(Info.ExpireDuration) .FadeOutDuration(Info.FadeOutDuration) .bUseThrobber(Info.bUseThrobber) .bUseSuccessFailIcons(Info.bUseSuccessFailIcons) .bUseLargeFont(Info.bUseLargeFont) .bUseCopyToClipboard(Info.bUseCopyToClipboard) .WidthOverride(Info.WidthOverride) .CheckBoxState(Info.CheckBoxState) .CheckBoxStateChanged(Info.CheckBoxStateChanged) .CheckBoxText(Info.CheckBoxText) .Hyperlink(Info.Hyperlink) .HyperlinkText(Info.HyperlinkText)
907   Записывает в NewItem->MyList значение SharedThis(this)
909   Операция — MessageItemBoxPtr->AddSlot() .AutoHeight() .HAlign(HAlign_Right) [ NewItem.ToSharedRef() ]
916   Вызывает NewItem->Fadein( Info.bAllowThrottleWhenFrameRateIsLow )
918   Если (Info.bFireAndForget)
920     Вызывает NewItem->ExpireAndFadeout()
923   Если (Info.DefaultState != SNotificationItem::ECompletionState::CS_None)
925     Вызывает NewItem->SetCompletionState(Info.DefaultState)
928 Иначе
931   Записывает в NewItem значение SNew(SNotificationItemImpl)
934 Записывает в LastNotification значение NewItem
936 Возвращает NewItem.ToSharedRef()
```

<a id="sym-1558502"></a>

## SNotificationList::NotificationItemFadedOut

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 939 · function

```
void SNotificationList::NotificationItemFadedOut(const TSharedRef<SNotificationItem> & NotificationItem)
```

AST · строки 939–955

```
941 Если ( ParentWindowPtr.IsValid() )
946   Записывает в bDone значение true
948 Иначе
953   Вызывает MessageItemBoxPtr->RemoveSlot(NotificationItem)
```

<a id="sym-1558503"></a>

## SNotificationList::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SNotificationList.cpp, строка 957 · function

```
void SNotificationList::Construct(const FArguments & InArgs)
```

AST · строки 957–965

```
959 Записывает в bDone значение false
961 Операция — ChildSlot [ SAssignNew(MessageItemBoxPtr, SVerticalBox) ]
```

<a id="sym-1558504"></a>

## SPopupErrorText::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SPopUpErrorText.cpp, строка 6 · function

```
void SPopupErrorText::Construct(const FArguments & InArgs)
```

AST · строки 6–26

```
8 Вызывает SComboButton::Construct( SComboButton::FArguments() .ComboButtonStyle( FCoreStyle::Get(), "MessageLogListingComboButton" ) .HasDownArrow(false) .ContentPadding(0.f) .IsFocusable(false) .ButtonContent() [ SAssignNew( HasErrorSymbol, SErrorText ) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .Font( InArgs._Font ) ] .MenuPlacement(MenuPlacement_BelowAnchor) .MenuContent() [ SAssignNew( ErrorText, SErrorText ) .Font( InArgs._Font ) ] )
```

<a id="sym-1558505"></a>

## SPopupErrorText::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SPopUpErrorText.cpp, строка 28 · function

```
void SPopupErrorText::SetError(const FText & InErrorText)
```

AST · строки 28–31

```
30 Вызывает SetError( InErrorText.ToString() )
```

<a id="sym-1558506"></a>

## SPopupErrorText::SetError

Source/Runtime/Slate/Private/Widgets/Notifications/SPopUpErrorText.cpp, строка 33 · function

```
void SPopupErrorText::SetError(const FString & InErrorText)
```

AST · строки 33–41

```
35 Объявляет — const bool bHasError = !InErrorText.IsEmpty();
37 Вызывает ErrorText->SetError(InErrorText)
38 Вызывает HasErrorSymbol->SetError( bHasError ? NSLOCTEXT("UnrealEd", "Error", "!") : FText::GetEmpty() )
40 Вызывает this->SetIsOpen( bHasError, false )
```

<a id="sym-1558507"></a>

## SPopupErrorText::HasError

Source/Runtime/Slate/Private/Widgets/Notifications/SPopUpErrorText.cpp, строка 43 · function

```
bool SPopupErrorText::HasError() const
```

Возвращает результат ErrorText->HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ErrorText->HasError()
```

<a id="sym-1558508"></a>

## SPopupErrorText::AsWidget

Source/Runtime/Slate/Private/Widgets/Notifications/SPopUpErrorText.cpp, строка 48 · function

```
TSharedRef<SWidget> SPopupErrorText::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает SharedThis(this)
```

<a id="sym-1558509"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SProgressBar)
```

Границы Ctags · строки 9–25

```
12 Операция — struct FInvalidation { static void UpdateMarquee(SWidget& OwningWidget) { static_cast<SProgressBar&>(OwningWidget).bNeedsMarqueeTimerUpdate = true; } }
20 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Percent, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateMarquee))
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, FillColorAndOpacity, EInvalidateWidgetReason::Paint)
24 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BorderPadding, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558510"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateMarquee

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 14 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateMarquee(SWidget & OwningWidget)
```

AST · строки 14–17

```
16 Записывает в static_cast<SProgressBar&>(OwningWidget).bNeedsMarqueeTimerUpdate значение true
```

<a id="sym-1558511"></a>

## SProgressBar::SProgressBar

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 27 · function

```
SProgressBar::SProgressBar()
```

AST · строки 27–32

```
28 Инициализирует — : Percent(*this, TOptional<float>()) , FillColorAndOpacity(*this, FLinearColor::White) , BorderPadding(*this, FVector2D(0,0))
31 Пустое тело функции.
```

<a id="sym-1558512"></a>

## SProgressBar::~SProgressBar

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 34 · function

```
SProgressBar::~SProgressBar()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1558513"></a>

## SProgressBar::Construct

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 38 · function

```
void SProgressBar::Construct(const FArguments & InArgs)
```

AST · строки 38–61

```
40 Вызывает check(InArgs._Style)
42 Записывает в bNeedsMarqueeTimerUpdate значение true
43 Записывает в MarqueeOffset значение 0.0f
45 Записывает в Style значение InArgs._Style
47 Вызывает SetPercent(InArgs._Percent)
48 Записывает в BarFillType значение InArgs._BarFillType
49 Записывает в BarFillStyle значение InArgs._BarFillStyle
51 Записывает в BackgroundImage значение InArgs._BackgroundImage
52 Записывает в FillImage значение InArgs._FillImage
53 Записывает в MarqueeImage значение InArgs._MarqueeImage
55 Вызывает FillColorAndOpacity.Assign(*this, InArgs._FillColorAndOpacity)
56 Вызывает BorderPadding.Assign(*this, InArgs._BorderPadding)
58 Вызывает SetCanTick(false)
60 Вызывает UpdateMarqueeActiveTimer()
```

<a id="sym-1558514"></a>

## SProgressBar::SetPercent

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 63 · function

```
void SProgressBar::SetPercent(TAttribute<TOptional<float>> InPercent)
```

AST · строки 63–66

```
65 Вызывает Percent.Assign(*this, MoveTemp(InPercent))
```

<a id="sym-1558515"></a>

## SProgressBar::SetStyle

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 68 · function

```
void SProgressBar::SetStyle(const FProgressBarStyle * InStyle)
```

AST · строки 68–82

```
70 Записывает в Style значение InStyle
72 Если (Style == nullptr)
74   Объявляет — FArguments Defaults;
75   Записывает в Style значение Defaults._Style
78 Вызывает check(Style)
80 Вызывает UpdateMarqueeActiveTimer()
81 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558516"></a>

## SProgressBar::SetBarFillType

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 84 · function

```
void SProgressBar::SetBarFillType(EProgressBarFillType::Type InBarFillType)
```

AST · строки 84–91

```
86 Если (BarFillType != InBarFillType)
88   Записывает в BarFillType значение InBarFillType
89   Вызывает Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1558517"></a>

## SProgressBar::SetBarFillStyle

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 93 · function

```
void SProgressBar::SetBarFillStyle(EProgressBarFillStyle::Type InBarFillStyle)
```

AST · строки 93–100

```
95 Если (BarFillStyle != InBarFillStyle)
97   Записывает в BarFillStyle значение InBarFillStyle
98   Вызывает Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1558518"></a>

## SProgressBar::SetFillColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 102 · function

```
void SProgressBar::SetFillColorAndOpacity(TAttribute<FSlateColor> InFillColorAndOpacity)
```

AST · строки 102–105

```
104 Вызывает FillColorAndOpacity.Assign(*this, MoveTemp(InFillColorAndOpacity))
```

<a id="sym-1558519"></a>

## SProgressBar::SetBorderPadding

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 107 · function

```
void SProgressBar::SetBorderPadding(TAttribute<FVector2D> InBorderPadding)
```

AST · строки 107–110

```
109 Вызывает BorderPadding.Assign(*this, MoveTemp(InBorderPadding))
```

<a id="sym-1558520"></a>

## SProgressBar::SetBackgroundImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 112 · function

```
void SProgressBar::SetBackgroundImage(const FSlateBrush * InBackgroundImage)
```

AST · строки 112–119

```
114 Если (BackgroundImage != InBackgroundImage)
116   Записывает в BackgroundImage значение InBackgroundImage
117   Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558521"></a>

## SProgressBar::SetFillImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 121 · function

```
void SProgressBar::SetFillImage(const FSlateBrush * InFillImage)
```

AST · строки 121–128

```
123 Если (FillImage != InFillImage)
125   Записывает в FillImage значение InFillImage
126   Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558522"></a>

## SProgressBar::SetMarqueeImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 130 · function

```
void SProgressBar::SetMarqueeImage(const FSlateBrush * InMarqueeImage)
```

AST · строки 130–137

```
132 Если (MarqueeImage != InMarqueeImage)
134   Записывает в MarqueeImage значение InMarqueeImage
135   Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558523"></a>

## SProgressBar::GetBackgroundImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 139 · function

```
const FSlateBrush * SProgressBar::GetBackgroundImage() const
```

AST · строки 139–142

```
141 Возвращает BackgroundImage ? BackgroundImage : &Style->BackgroundImage
```

<a id="sym-1558524"></a>

## SProgressBar::GetFillImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 144 · function

```
const FSlateBrush * SProgressBar::GetFillImage() const
```

AST · строки 144–147

```
146 Возвращает FillImage ? FillImage : &Style->FillImage
```

<a id="sym-1558525"></a>

## SProgressBar::GetMarqueeImage

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 149 · function

```
const FSlateBrush * SProgressBar::GetMarqueeImage() const
```

AST · строки 149–152

```
151 Возвращает MarqueeImage ? MarqueeImage : &Style->MarqueeImage
```

<a id="sym-1558526"></a>

## PushTransformedClip

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 155 · function

```
bool PushTransformedClip(FSlateWindowElementList & OutDrawElements,const FGeometry & AllottedGeometry,FVector2D InsetPadding,FVector2D ProgressOrigin,FSlateRect Progress)
```

AST · строки 155–173

```
157 Объявляет — const FSlateRenderTransform& Transform = AllottedGeometry.GetAccumulatedRenderTransform();
159 Объявляет — const FVector2D MaxSize = AllottedGeometry.GetLocalSize() - ( InsetPadding * 2.0f );
161 Объявляет — const FSlateClippingZone ClippingZone(Transform.TransformPoint(InsetPadding + (ProgressOrigin - FVector2D(Progress.Left, Progress.Top)) * MaxSize), Transform.TransformPoint(InsetPadding + FVector2D(ProgressOrigin.X + Progress.Right, ProgressOrigin.Y - Progress.Top) * MaxSize), Transform.TransformPoint(InsetPadding + FVector2D(ProgressOrigin.X - Progress.Left, ProgressOrigin.Y + Progress.Bottom) * MaxSize), Transform.TransformPoint(InsetPadding + (ProgressOrigin + FVector2D(Progress.Right, Progress.Bottom)) * MaxSize));
166 Если (ClippingZone.HasZeroArea())
168   Возвращает false
171 Вызывает OutDrawElements.PushClip(ClippingZone)
172 Возвращает true
```

<a id="sym-1558527"></a>

## SProgressBar::OnPaint

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 175 · function

```
int32 SProgressBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 175–516

```
177 Если (bNeedsMarqueeTimerUpdate)
179   Вызывает const_cast<SProgressBar*>(this)->UpdateMarqueeActiveTimer()
183 Объявляет — int32 RetLayerId = LayerId;
185 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
186 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
188 Объявляет — const FSlateBrush* CurrentFillImage = GetFillImage();
190 Объявляет — TOptional<float> ProgressFraction = Percent.Get();
191 Объявляет — FVector2D BorderPaddingRef = BorderPadding.Get();
193 Объявляет — const FSlateBrush* CurrentBackgroundImage = GetBackgroundImage();
195 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), CurrentBackgroundImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * CurrentBackgroundImage->GetTint( InWidgetStyle ) )
204 Если ( ProgressFraction.IsSet() )
206   Объявляет — const FLinearColor FillColorAndOpacitySRGB(InWidgetStyle.GetColorAndOpacityTint() * FillColorAndOpacity.Get().GetColor(InWidgetStyle) * CurrentFillImage->GetTint(InWidgetStyle));
208   Объявляет — EProgressBarFillType::Type ComputedBarFillType = BarFillType;
209   Если (GSlateFlowDirection == EFlowDirection::RightToLeft)
211     Выбор ветви — switch (ComputedBarFillType)
213       Ветка EProgressBarFillType::LeftToRight
214         Записывает в ComputedBarFillType значение EProgressBarFillType::RightToLeft
215         Выходит из ближайшего цикла или switch — break;
216       Ветка EProgressBarFillType::RightToLeft
217         Записывает в ComputedBarFillType значение EProgressBarFillType::LeftToRight
218         Выходит из ближайшего цикла или switch — break;
222   Объявляет — float MarqueeAnimOffsetX = 0.0f;
223   Объявляет — float MarqueeImageSizeX = 0.0f;
224   Объявляет — float MarqueeAnimOffsetY = 0.0f;
225   Объявляет — float MarqueeImageSizeY = 0.0f;
227   Если (Style->EnableFillAnimation)
229     Записывает в MarqueeAnimOffsetX значение CurrentFillImage->ImageSize.X * MarqueeOffset
230     Записывает в MarqueeImageSizeX значение CurrentFillImage->ImageSize.X
232     Записывает в MarqueeAnimOffsetY значение CurrentFillImage->ImageSize.Y * MarqueeOffset
233     Записывает в MarqueeImageSizeY значение CurrentFillImage->ImageSize.Y
236   Объявляет — bool bScaleWithFillPerc = BarFillStyle == EProgressBarFillStyle::Scale;
238   Объявляет — const float ClampedFraction = FMath::Clamp(ProgressFraction.GetValue(), 0.0f, 1.0f);
239   Выбор ветви — switch (ComputedBarFillType)
241     Ветка EProgressBarFillType::FillFromCenter
243       Объявляет — float HalfFrac = ClampedFraction / 2.0f;
244       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0.5, 0.5), FSlateRect(HalfFrac, HalfFrac, HalfFrac, HalfFrac)))
246         Объявляет — FPaintGeometry PaintRect;
247         Если (bScaleWithFillPerc)
249           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X * ClampedFraction, AllottedGeometry.GetLocalSize().Y * ClampedFraction), FSlateLayoutTransform(FVector2f((AllottedGeometry.GetLocalSize().X * 0.5f) - ((AllottedGeometry.GetLocalSize().X * (ClampedFraction)) * 0.5f), (AllottedGeometry.GetLocalSize().Y * 0.5f) - ((AllottedGeometry.GetLocalSize().Y * (ClampedFraction)) * 0.5f))) )
254         Иначе
256           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform() )
263         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
272         Вызывает OutDrawElements.PopClip()
274       Выходит из ближайшего цикла или switch — break;
276     Ветка EProgressBarFillType::FillFromCenterHorizontal
278       Объявляет — float HalfFrac = ClampedFraction / 2.0f;
279       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0.5, 0), FSlateRect(HalfFrac, 0, HalfFrac, 1)))
281         Объявляет — FPaintGeometry PaintRect;
282         Если (bScaleWithFillPerc)
284           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X * ClampedFraction, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f((AllottedGeometry.GetLocalSize().X * 0.5f) - ((AllottedGeometry.GetLocalSize().X * (ClampedFraction)) * 0.5f), 0.0f)) )
289         Иначе
291           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(0.0f, 0.0f)) )
298         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
307         Вызывает OutDrawElements.PopClip()
309       Выходит из ближайшего цикла или switch — break;
311     Ветка EProgressBarFillType::FillFromCenterVertical
313       Объявляет — float HalfFrac = ClampedFraction / 2.0f;
314       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0, 0.5), FSlateRect(0, HalfFrac, 1, HalfFrac)))
316         Объявляет — FPaintGeometry PaintRect;
317         Если (bScaleWithFillPerc)
319           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y * ClampedFraction), FSlateLayoutTransform(FVector2f(0.0f, (AllottedGeometry.GetLocalSize().Y * 0.5f) - ((AllottedGeometry.GetLocalSize().Y * (ClampedFraction)) * 0.5f))) )
324         Иначе
326           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(0.0f, 0.0f)) )
333         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
342         Вызывает OutDrawElements.PopClip()
344       Выходит из ближайшего цикла или switch — break;
346     Ветка EProgressBarFillType::TopToBottom
348       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0, 0), FSlateRect(0, 0, 1, ClampedFraction)))
350         Объявляет — FPaintGeometry PaintRect;
351         Если (bScaleWithFillPerc)
353           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y * ClampedFraction), FSlateLayoutTransform(FVector2f(0.0f, 0.0f)) )
358         Иначе
360           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y + MarqueeImageSizeY), FSlateLayoutTransform(FVector2f(0.0f, MarqueeAnimOffsetY - MarqueeImageSizeY)) )
367         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
376         Вызывает OutDrawElements.PopClip()
378       Выходит из ближайшего цикла или switch — break;
380     Ветка EProgressBarFillType::BottomToTop
382       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0, 1), FSlateRect(0, ClampedFraction, 1, 0)))
384         Объявляет — FPaintGeometry PaintRect;
385         Если (bScaleWithFillPerc)
387           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y * ClampedFraction), FSlateLayoutTransform(FVector2f(0.0f, AllottedGeometry.GetLocalSize().Y * (1.0f - ClampedFraction))) )
392         Иначе
394           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y + MarqueeImageSizeY), FSlateLayoutTransform(FVector2f(0.0f, MarqueeAnimOffsetY - MarqueeImageSizeY)) )
401         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
410         Вызывает OutDrawElements.PopClip()
412       Выходит из ближайшего цикла или switch — break;
414     Ветка EProgressBarFillType::RightToLeft
416       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(1, 0), FSlateRect(ClampedFraction, 0, 0, 1)))
418         Объявляет — FPaintGeometry PaintRect;
419         Если (bScaleWithFillPerc)
421           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X * ClampedFraction, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(AllottedGeometry.GetLocalSize().X * (1.0f - ClampedFraction), 0.0f)) )
426         Иначе
428           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X + MarqueeImageSizeX, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(MarqueeAnimOffsetX - MarqueeImageSizeX, 0.0f)) )
435         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
444         Вызывает OutDrawElements.PopClip()
446       Выходит из ближайшего цикла или switch — break;
448     Ветка EProgressBarFillType::LeftToRight
449     Ветка default
451       Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0, 0), FSlateRect(0, 0, ClampedFraction, 1)))
453         Объявляет — FPaintGeometry PaintRect;
454         Если (bScaleWithFillPerc)
456           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X * ClampedFraction, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(0.0f, 0.0f)) )
461         Иначе
463           Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X + MarqueeImageSizeX, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(MarqueeAnimOffsetX - MarqueeImageSizeX, 0.0f)) )
470         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, CurrentFillImage, DrawEffects, FillColorAndOpacitySRGB )
478         Вызывает OutDrawElements.PopClip()
482       Выходит из ближайшего цикла или switch — break;
486 Иначе
488   Объявляет — const FSlateBrush* CurrentMarqueeImage = GetMarqueeImage();
490   Объявляет — const FLinearColor FillColorAndOpacitySRGB(InWidgetStyle.GetColorAndOpacityTint()* FillColorAndOpacity.Get().GetColor(InWidgetStyle)* CurrentMarqueeImage->GetTint(InWidgetStyle));
494   Объявляет — const float MarqueeAnimOffset = CurrentMarqueeImage->ImageSize.X * MarqueeOffset;
495   Объявляет — const float MarqueeImageSize = CurrentMarqueeImage->ImageSize.X;
497   Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPaddingRef, FVector2D(0, 0), FSlateRect(0, 0, 1, 1)))
499     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry( FVector2f( AllottedGeometry.GetLocalSize().X + MarqueeImageSize, AllottedGeometry.GetLocalSize().Y ), FSlateLayoutTransform(FVector2f( MarqueeAnimOffset - MarqueeImageSize, 0.0f )) ), CurrentMarqueeImage, DrawEffects, FillColorAndOpacitySRGB )
511     Вызывает OutDrawElements.PopClip()
515 Возвращает RetLayerId - 1
```

<a id="sym-1558528"></a>

## SProgressBar::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 518 · function

```
FVector2D SProgressBar::ComputeDesiredSize(float) const
```

AST · строки 518–521

```
520 Возвращает FVector2D(GetMarqueeImage()->ImageSize)
```

<a id="sym-1558529"></a>

## SProgressBar::UpdateMarqueeActiveTimer

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 523 · function

```
void SProgressBar::UpdateMarqueeActiveTimer()
```

AST · строки 523–539

```
525 Если (!Percent.Get().IsSet() || Style->EnableFillAnimation)
528   Если (!ActiveTimerHandle.IsValid())
531     Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SProgressBar::ActiveTick))
534 Иначе
534   Если (ActiveTimerHandle.IsValid())
536     Вызывает UnRegisterActiveTimer(ActiveTimerHandle.Pin().ToSharedRef())
538 Записывает в bNeedsMarqueeTimerUpdate значение false
```

<a id="sym-1558530"></a>

## SProgressBar::ActiveTick

Source/Runtime/Slate/Private/Widgets/Notifications/SProgressBar.cpp, строка 541 · function

```
EActiveTimerReturnType SProgressBar::ActiveTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 541–548

```
543 Записывает в MarqueeOffset значение (float)(InCurrentTime - FMath::FloorToDouble(InCurrentTime))
545 Вызывает Invalidate(EInvalidateWidget::Paint)
547 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1558531"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SCanvas)
```

Границы Ctags · строки 8–13

```
11 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
12 Вызывает FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1558532"></a>

## SCanvas::FSlot::RegisterAttributes

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 15 · function

```
void SCanvas::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 15–21

```
17 Вызывает TWidgetSlotWithAttributeSupport::RegisterAttributes(AttributeInitializer)
18 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FSlot, AttributeInitializer, "Slot.Size", Size, EInvalidateWidgetReason::Paint)
19 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FSlot, AttributeInitializer, "Slot.Position", Position, EInvalidateWidgetReason::Paint) .UpdatePrerequisite("Slot.Size")
```

<a id="sym-1558533"></a>

## SCanvas::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 23 · function

```
void SCanvas::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArg)
```

Границы Ctags · строки 23–36

```
25 Вызывает TWidgetSlotWithAttributeSupport<FSlot>::Construct(SlotOwner, MoveTemp(InArg))
26 Если (InArg._Size.IsSet())
28   Вызывает Size.Assign(*this, MoveTemp(InArg._Size))
30 Если (InArg._Position.IsSet())
32   Вызывает Position.Assign(*this, MoveTemp(InArg._Position))
35 Вызывает TAlignmentWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArg))
```

<a id="sym-1558534"></a>

## SCanvas::SCanvas

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 39 · function

```
SCanvas::SCanvas()
```

AST · строки 39–44

```
40 Инициализирует — : Children(this, GET_MEMBER_NAME_CHECKED(SCanvas, Children))
42 Вызывает SetCanTick(false)
43 Записывает в bCanSupportFocus значение false
```

<a id="sym-1558535"></a>

## SCanvas::~SCanvas

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 46 · prototype

```
SCanvas::~SCanvas()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558536"></a>

## SCanvas::Construct

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 48 · function

```
void SCanvas::Construct(const SCanvas::FArguments & InArgs)
```

AST · строки 48–51

```
50 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1558537"></a>

## SCanvas::Slot

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 53 · function

```
SCanvas::FSlot::FSlotArguments SCanvas::Slot()
```

AST · строки 53–56

```
55 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1558538"></a>

## SCanvas::AddSlot

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 58 · function

```
SCanvas::FScopedWidgetSlotArguments SCanvas::AddSlot()
```

AST · строки 58–61

```
60 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Children, INDEX_NONE }
```

<a id="sym-1558539"></a>

## SCanvas::ClearChildren

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 63 · function

```
void SCanvas::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Children.Empty()
```

<a id="sym-1558540"></a>

## SCanvas::RemoveSlot

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 68 · function

```
int32 SCanvas::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

Возвращает результат Children.Remove с аргументами SlotWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Children.Remove(SlotWidget)
```

<a id="sym-1558541"></a>

## SCanvas::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 73 · function

```
void SCanvas::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 73–123

```
75 Если (Children.Num() > 0)
77   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
79     Объявляет — const SCanvas::FSlot& CurChild = Children[ChildIndex];
80     Объявляет — const FVector2D Size = CurChild.GetSize();
83     Объявляет — FVector2D Offset(0.0f, 0.0f);
85     Выбор ветви — switch (CurChild.GetHorizontalAlignment())
87       Ветка HAlign_Center
88         Записывает в Offset.X значение -Size.X / 2.0f
89         Выходит из ближайшего цикла или switch — break;
90       Ветка HAlign_Right
91         Записывает в Offset.X значение -Size.X
92         Выходит из ближайшего цикла или switch — break;
93       Ветка HAlign_Fill
94       Ветка HAlign_Left
95         Выходит из ближайшего цикла или switch — break;
99     Выбор ветви — switch (CurChild.GetVerticalAlignment())
101       Ветка VAlign_Bottom
102         Записывает в Offset.Y значение -Size.Y
103         Выходит из ближайшего цикла или switch — break;
104       Ветка VAlign_Center
105         Записывает в Offset.Y значение -Size.Y / 2.0f
106         Выходит из ближайшего цикла или switch — break;
107       Ветка VAlign_Top
108       Ветка VAlign_Fill
109         Выходит из ближайшего цикла или switch — break;
113     Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( // The child widget being arranged CurChild.GetWidget(), // Child's local position (i.e. position within parent)
				CurChild.GetPosition() + Offset,
				// Child's size Size ))
```

<a id="sym-1558542"></a>

## SCanvas::OnPaint

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 125 · function

```
int32 SCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 125–155

```
127 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
128 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
132 Объявляет — int32 MaxLayerId = LayerId;
134 Объявляет — const bool bForwardedEnabled = ShouldBeEnabled(bParentEnabled);
136 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
138 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
140   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
142   Если ( !IsChildWidgetCulled(MyCullingRect, CurWidget) )
144     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, MaxLayerId + 1, InWidgetStyle, bForwardedEnabled);
146     Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
148   Иначе
154 Возвращает MaxLayerId
```

<a id="sym-1558543"></a>

## SCanvas::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 157 · function

```
FVector2D SCanvas::ComputeDesiredSize(float) const
```

AST · строки 157–161

```
160 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558544"></a>

## SCanvas::GetChildren

Source/Runtime/Slate/Private/Widgets/SCanvas.cpp, строка 163 · function

```
FChildren * SCanvas::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 163–166

```
165 Возвращает &Children
```

<a id="sym-1558545"></a>

## SDeferredToolTip::SDeferredToolTip

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 10 · function

```
SDeferredToolTip::SDeferredToolTip(FOnGetDeferredToolTip InOnGetDeferredToolTip)
```

AST · строки 10–13

```
11 Инициализирует — : OnGetDeferredToolTip(InOnGetDeferredToolTip)
12 Пустое тело функции.
```

<a id="sym-1558546"></a>

## SDeferredToolTip::AsWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 15 · function

```
TSharedRef<SWidget> SDeferredToolTip::AsWidget()
```

AST · строки 15–24

```
17 Вызывает TryCacheToolTip()
18 Если (CachedToolTip)
20   Возвращает CachedToolTip->AsWidget()
23 Возвращает SNullWidget::NullWidget
```

<a id="sym-1558547"></a>

## SDeferredToolTip::GetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 26 · function

```
TSharedRef<SWidget> SDeferredToolTip::GetContentWidget()
```

AST · строки 26–35

```
28 Вызывает TryCacheToolTip()
29 Если (CachedToolTip)
31   Возвращает CachedToolTip->GetContentWidget()
34 Возвращает SNullWidget::NullWidget
```

<a id="sym-1558548"></a>

## SDeferredToolTip::SetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 37 · function

```
void SDeferredToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 37–44

```
39 Вызывает TryCacheToolTip()
40 Если (CachedToolTip)
42   Вызывает CachedToolTip->SetContentWidget(InContentWidget)
```

<a id="sym-1558549"></a>

## SDeferredToolTip::ResetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 46 · function

```
void SDeferredToolTip::ResetContentWidget()
```

AST · строки 46–53

```
48 Вызывает TryCacheToolTip()
49 Если (CachedToolTip)
51   Вызывает CachedToolTip->ResetContentWidget()
```

<a id="sym-1558550"></a>

## SDeferredToolTip::IsEmpty

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 55 · function

```
bool SDeferredToolTip::IsEmpty() const
```

AST · строки 55–64

```
57 Вызывает TryCacheToolTip()
58 Если (CachedToolTip)
60   Возвращает CachedToolTip->IsEmpty()
63 Возвращает true
```

<a id="sym-1558551"></a>

## SDeferredToolTip::IsInteractive

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 66 · function

```
bool SDeferredToolTip::IsInteractive() const
```

AST · строки 66–75

```
68 Вызывает TryCacheToolTip()
69 Если (CachedToolTip)
71   Возвращает CachedToolTip->IsInteractive()
74 Возвращает false
```

<a id="sym-1558552"></a>

## SDeferredToolTip::OnClosed

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 77 · function

```
void SDeferredToolTip::OnClosed()
```

AST · строки 77–84

```
79 Вызывает TryCacheToolTip()
80 Если (CachedToolTip)
82   Возвращает CachedToolTip->OnClosed()
```

<a id="sym-1558553"></a>

## SDeferredToolTip::OnOpening

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 86 · function

```
void SDeferredToolTip::OnOpening()
```

AST · строки 86–93

```
88 Вызывает TryCacheToolTip()
89 Если (CachedToolTip)
91   Возвращает CachedToolTip->OnOpening()
```

<a id="sym-1558554"></a>

## SDeferredToolTip::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 95 · function

```
void SDeferredToolTip::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

AST · строки 95–102

```
97 Вызывает TryCacheToolTip()
98 Если (CachedToolTip)
100   Вызывает CachedToolTip->OnSetInteractiveWindowLocation(InOutDesiredLocation)
```

<a id="sym-1558555"></a>

## SDeferredToolTip::TryCacheToolTip

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 104 · function

```
void SDeferredToolTip::TryCacheToolTip() const
```

AST · строки 104–110

```
106 Если (!CachedToolTip && OnGetDeferredToolTip.IsBound())
108   Записывает в CachedToolTip значение OnGetDeferredToolTip.Execute()
```

<a id="sym-1558556"></a>

## SDeferredToolTipText::SDeferredToolTipText

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 116 · function

```
SDeferredToolTipText::SDeferredToolTipText(const TAttribute<FText> & InToolTipText)
```

AST · строки 116–119

```
117 Инициализирует — : ToolTipText(InToolTipText)
118 Пустое тело функции.
```

<a id="sym-1558557"></a>

## SDeferredToolTipText::SDeferredToolTipText

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 121 · function

```
SDeferredToolTipText::SDeferredToolTipText(const FText & InToolTipText)
```

AST · строки 121–124

```
122 Инициализирует — : ToolTipText(InToolTipText)
123 Пустое тело функции.
```

<a id="sym-1558558"></a>

## SDeferredToolTipText::AsWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 126 · function

```
TSharedRef<SWidget> SDeferredToolTipText::AsWidget()
```

AST · строки 126–135

```
128 Вызывает TryCacheToolTip()
129 Если (CachedToolTip)
131   Возвращает CachedToolTip->AsWidget()
134 Возвращает SNullWidget::NullWidget
```

<a id="sym-1558559"></a>

## SDeferredToolTipText::GetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 137 · function

```
TSharedRef<SWidget> SDeferredToolTipText::GetContentWidget()
```

AST · строки 137–146

```
139 Вызывает TryCacheToolTip()
140 Если (CachedToolTip)
142   Возвращает CachedToolTip->GetContentWidget()
145 Возвращает SNullWidget::NullWidget
```

<a id="sym-1558560"></a>

## SDeferredToolTipText::SetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 148 · function

```
void SDeferredToolTipText::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 148–155

```
150 Вызывает TryCacheToolTip()
151 Если (CachedToolTip)
153   Вызывает CachedToolTip->SetContentWidget(InContentWidget)
```

<a id="sym-1558561"></a>

## SDeferredToolTipText::ResetContentWidget

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 157 · function

```
void SDeferredToolTipText::ResetContentWidget()
```

AST · строки 157–164

```
159 Вызывает TryCacheToolTip()
160 Если (CachedToolTip)
162   Вызывает CachedToolTip->ResetContentWidget()
```

<a id="sym-1558562"></a>

## SDeferredToolTipText::IsEmpty

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 166 · function

```
bool SDeferredToolTipText::IsEmpty() const
```

AST · строки 166–175

```
168 Вызывает TryCacheToolTip()
169 Если (CachedToolTip)
171   Возвращает CachedToolTip->IsEmpty()
174 Возвращает true
```

<a id="sym-1558563"></a>

## SDeferredToolTipText::IsInteractive

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 177 · function

```
bool SDeferredToolTipText::IsInteractive() const
```

AST · строки 177–186

```
179 Вызывает TryCacheToolTip()
180 Если (CachedToolTip)
182   Возвращает CachedToolTip->IsInteractive()
185 Возвращает false
```

<a id="sym-1558564"></a>

## SDeferredToolTipText::OnClosed

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 188 · function

```
void SDeferredToolTipText::OnClosed()
```

AST · строки 188–191

```
189 Пустое тело функции.
```

<a id="sym-1558565"></a>

## SDeferredToolTipText::OnOpening

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 193 · function

```
void SDeferredToolTipText::OnOpening()
```

AST · строки 193–196

```
194 Пустое тело функции.
```

<a id="sym-1558566"></a>

## SDeferredToolTipText::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 198 · function

```
void SDeferredToolTipText::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

AST · строки 198–205

```
200 Вызывает TryCacheToolTip()
201 Если (CachedToolTip)
203   Вызывает CachedToolTip->OnSetInteractiveWindowLocation(InOutDesiredLocation)
```

<a id="sym-1558567"></a>

## SDeferredToolTipText::TryCacheToolTip

Source/Runtime/Slate/Private/Widgets/SDeferredToolTip.cpp, строка 207 · function

```
void SDeferredToolTipText::TryCacheToolTip() const
```

AST · строки 207–214

```
209 Если (!CachedToolTip)
211   Вызывает SAssignNew(CachedToolTip, SToolTip) .Text(ToolTipText)
```

<a id="sym-1558568"></a>

## ConsoleVariableEnableInvalidationPanelsChanged

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 18 · prototype

```
void ConsoleVariableEnableInvalidationPanelsChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558580)

<a id="sym-1558569"></a>

## DynamicInvalidationCVars::ConsoleVariableEnableDynamicInvalidationChanged

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 41 · prototype

```
void DynamicInvalidationCVars::ConsoleVariableEnableDynamicInvalidationChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558574)

<a id="sym-1558570"></a>

## DynamicInvalidationCVars::IsDynamicInvalidationDisabled

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 57 · function

```
bool DynamicInvalidationCVars::IsDynamicInvalidationDisabled()
```

Результат определяет оператор == для левого операнда DynamicInvalidationOptions и правого операнда 0.

AST · строки 57–57

```
57 Возвращает DynamicInvalidationOptions == 0
```

<a id="sym-1558571"></a>

## DynamicInvalidationCVars::IsDynamicInvalidationForcedStatic

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 59 · function

```
bool DynamicInvalidationCVars::IsDynamicInvalidationForcedStatic()
```

Результат определяет оператор == для левого операнда DynamicInvalidationOptions и правого операнда 1.

AST · строки 59–59

```
59 Возвращает DynamicInvalidationOptions == 1
```

<a id="sym-1558572"></a>

## DynamicInvalidationCVars::IsDynamicInvalidationEnabled

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 61 · function

```
bool DynamicInvalidationCVars::IsDynamicInvalidationEnabled()
```

Результат определяет оператор == для левого операнда DynamicInvalidationOptions и правого операнда 2.

AST · строки 61–61

```
61 Возвращает DynamicInvalidationOptions == 2
```

<a id="sym-1558573"></a>

## DynamicInvalidationCVars::IsDynamicInvalidationForced

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 63 · function

```
bool DynamicInvalidationCVars::IsDynamicInvalidationForced()
```

Результат определяет оператор == для левого операнда DynamicInvalidationOptions и правого операнда 3.

AST · строки 63–63

```
63 Возвращает DynamicInvalidationOptions == 3
```

<a id="sym-1558574"></a>

## DynamicInvalidationCVars::ConsoleVariableEnableDynamicInvalidationChanged

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 65 · function

```
void DynamicInvalidationCVars::ConsoleVariableEnableDynamicInvalidationChanged(IConsoleVariable *)
```

AST с фрагментами · строки 65–77

```
67 Записывает в DynamicInvalidationOptions значение FMath::Clamp(DynamicInvalidationOptions, 0, 3)
68 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
69   Объявляет — const FString Description = IsDynamicInvalidationDisabled() ? TEXT("Disabled") : IsDynamicInvalidationForcedStatic() ? TEXT("Disabled: forced Static") : IsDynamicInvalidationEnabled() ? TEXT("Enabled") : IsDynamicInvalidationForced() ? TEXT("Forced") : TEXT("Unknown");
75   Вызывает UE_TRACE_SLATE_BOOKMARK(TEXT("Dynamic Invalidation changed [%d]: %s"), DynamicInvalidationOptions, *Description)
```

<a id="sym-1558575"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 82 · function

```
SLATE_IMPLEMENT_WIDGET(SInvalidationPanel)
```

Границы Ctags · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1558576"></a>

## SInvalidationPanel::SInvalidationPanel

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 85 · function

```
SInvalidationPanel::SInvalidationPanel()
```

AST · строки 85–103

```
86 Инициализирует — : HittestGrid(MakeShared<FHittestGrid>()) , bCanCache(true) #if UE_SLATE_WITH_DYNAMIC_INVALIDATION , bUseDynamicInvalidation(false) #endif , bPaintedSinceLastPrepass(true) , bWasCachable(false)
94 Записывает в bHasCustomPrepass значение true
95 Вызывает SetInvalidationRootWidget(*this)
96 Вызывает SetInvalidationRootHittestGrid(HittestGrid.Get())
97 Вызывает SetCanTick(false)
98 Вызывает SetVolatilePrepass(GetCanCache())
100 Записывает в LastIncomingColorAndOpacity значение FLinearColor::White
102 Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().AddRaw(this, &SInvalidationPanel::OnGlobalInvalidationToggled)
```

<a id="sym-1558577"></a>

## SInvalidationPanel::Construct

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 105 · function

```
void SInvalidationPanel::Construct(const FArguments & InArgs)
```

AST · строки 105–121

```
107 Операция — ChildSlot [ InArgs._Content.Widget ]
112 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
113   Записывает в bUseDynamicInvalidation значение InArgs._UseDynamicInvalidation
116 Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
117   Записывает в DebugName значение InArgs._DebugName
118   Записывает в DebugTickName значение InArgs._DebugName + TEXT("_Tick")
119   Записывает в DebugPaintName значение InArgs._DebugName + TEXT("_Paint")
```

<a id="sym-1558578"></a>

## SInvalidationPanel::GetAllChildren

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 123 · function

```
FChildren * SInvalidationPanel::GetAllChildren()
```

Возвращает результат SCompoundWidget::GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–127

```
126 Возвращает SCompoundWidget::GetChildren()
```

<a id="sym-1558579"></a>

## SInvalidationPanel::~SInvalidationPanel

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 129 · function

```
SInvalidationPanel::~SInvalidationPanel()
```

AST · строки 129–137

```
131 Вызывает InvalidateRootChildOrder()
133 Если (FSlateApplicationBase::IsInitialized())
135   Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().RemoveAll(this)
```

<a id="sym-1558580"></a>

## ConsoleVariableEnableInvalidationPanelsChanged

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 139 · function

```
void ConsoleVariableEnableInvalidationPanelsChanged(IConsoleVariable *)
```

AST · строки 139–147

```
143 Если (!GSlateEnableGlobalInvalidation)
145   Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().Broadcast(GSlateEnableGlobalInvalidation)
```

<a id="sym-1558581"></a>

## SInvalidationPanel::AreInvalidationPanelsEnabled

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 150 · function

```
bool SInvalidationPanel::AreInvalidationPanelsEnabled()
```

AST · строки 150–153

```
152 Возвращает bInvalidationPanelsEnabled
```

<a id="sym-1558582"></a>

## SInvalidationPanel::EnableInvalidationPanels

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 155 · function

```
void SInvalidationPanel::EnableInvalidationPanels(bool bEnable)
```

AST · строки 155–168

```
157 Если (bInvalidationPanelsEnabled != bEnable)
159   Записывает в bInvalidationPanelsEnabled значение bEnable
163   Если (!GSlateEnableGlobalInvalidation)
165     Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().Broadcast(GSlateEnableGlobalInvalidation)
```

<a id="sym-1558583"></a>

## SInvalidationPanel::GetCanCache

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 171 · function

```
bool SInvalidationPanel::GetCanCache() const
```

AST · строки 171–180

```
173 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
174   Если (DynamicInvalidationCVars::IsDynamicInvalidationDisabled() & bUseDynamicInvalidation)
176     Возвращает false
179 Возвращает bCanCache && !GSlateEnableGlobalInvalidation && bInvalidationPanelsEnabled
```

<a id="sym-1558584"></a>

## SInvalidationPanel::OnGlobalInvalidationToggled

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 182 · function

```
void SInvalidationPanel::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

AST · строки 182–188

```
184 Вызывает InvalidateRootChildOrder()
185 Вызывает ClearAllFastPathData(true)
186 Вызывает SetVolatilePrepass(GetCanCache())
187 Вызывает Invalidate(EInvalidateWidgetReason::LayoutAndVolatility)
```

<a id="sym-1558585"></a>

## SInvalidationPanel::UpdateCachePrequisites

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 190 · function

```
bool SInvalidationPanel::UpdateCachePrequisites(FSlateWindowElementList & OutDrawElements,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 190–235

```
192 Объявляет — bool bNeedsRecache = false;
194 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
195   Записывает в bNeedsRecache значение bAlwaysInvalidate
201 Если (LayerId > LastIncomingLayerId)
203   Записывает в LastIncomingLayerId значение LayerId
204   Записывает в bNeedsRecache значение true
207 Если ( AllottedGeometry.GetLocalSize() != LastAllottedGeometry.GetLocalSize() || AllottedGeometry.GetAccumulatedRenderTransform() != LastAllottedGeometry.GetAccumulatedRenderTransform() )
209   Записывает в LastAllottedGeometry значение AllottedGeometry
210   Записывает в bNeedsRecache значение true
214 Объявляет — const FVector2D ClipRectSize = MyCullingRect.GetSize().RoundToVector();
215 Если ( ClipRectSize != LastClipRectSize )
217   Записывает в LastClipRectSize значение ClipRectSize
218   Записывает в bNeedsRecache значение true
221 Объявляет — TOptional<FSlateClippingState> ClippingState = OutDrawElements.GetClippingState();
222 Если (LastClippingState != ClippingState)
224   Записывает в LastClippingState значение ClippingState
225   Записывает в bNeedsRecache значение true
228 Если (LastIncomingColorAndOpacity != InWidgetStyle.GetColorAndOpacityTint())
230   Записывает в LastIncomingColorAndOpacity значение InWidgetStyle.GetColorAndOpacityTint()
231   Записывает в bNeedsRecache значение true
234 Возвращает bNeedsRecache
```

<a id="sym-1558586"></a>

## SInvalidationPanel::SetCanCache

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 237 · function

```
void SInvalidationPanel::SetCanCache(bool InCanCache)
```

AST · строки 237–245

```
239 Если (bCanCache != InCanCache)
241   Записывает в bCanCache значение InCanCache
242   Вызывает SetVolatilePrepass(GetCanCache())
243   Вызывает InvalidateRootChildOrder()
```

<a id="sym-1558587"></a>

## SInvalidationPanel::GetUseDynamicInvalidation

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 248 · function

```
bool SInvalidationPanel::GetUseDynamicInvalidation() const
```

AST · строки 248–251

```
250 Возвращает bUseDynamicInvalidation
```

<a id="sym-1558588"></a>

## SInvalidationPanel::SetUseDynamicInvalidation

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 253 · function

```
void SInvalidationPanel::SetUseDynamicInvalidation(bool InUseDynamicInvalidation)
```

Выполняет присваивание bUseDynamicInvalidation из InUseDynamicInvalidation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в bUseDynamicInvalidation значение InUseDynamicInvalidation
```

<a id="sym-1558589"></a>

## SInvalidationPanel::CanUseDynamicInvalidation

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 258 · function

```
bool SInvalidationPanel::CanUseDynamicInvalidation() const
```

AST · строки 258–262

```
260 Объявляет — const bool bDynamicInvalidationEnabled = bUseDynamicInvalidation && DynamicInvalidationCVars::IsDynamicInvalidationEnabled();
261 Возвращает DynamicInvalidationCVars::IsDynamicInvalidationForced() | bDynamicInvalidationEnabled
```

<a id="sym-1558590"></a>

## SInvalidationPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 265 · function

```
FChildren * SInvalidationPanel::GetChildren()
```

AST · строки 265–275

```
267 Если (GetCanCache())
269   Возвращает &FNoChildren::NoChildrenInstance
271 Иначе
273   Возвращает SCompoundWidget::GetChildren()
```

<a id="sym-1558591"></a>

## SInvalidationPanel::Debug_GetChildrenForReflector

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 278 · function

```
FChildren * SInvalidationPanel::Debug_GetChildrenForReflector()
```

Возвращает результат SCompoundWidget::GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает SCompoundWidget::GetChildren()
```

<a id="sym-1558592"></a>

## SInvalidationPanel::SupportsInvalidationRecursive

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 285 · function

```
bool SInvalidationPanel::SupportsInvalidationRecursive(EInvalidationStrategy InInvalidationStrategy) const
```

AST · строки 285–294

```
287 Объявляет — const bool bUseStaticInvalidation = !CanUseDynamicInvalidation();
288 Если (bUseStaticInvalidation)
291   Возвращает true
293 Возвращает SWidget::SupportsInvalidationRecursive(InInvalidationStrategy)
```

<a id="sym-1558593"></a>

## SInvalidationPanel::CanCacheThisFrame

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 297 · function

```
bool SInvalidationPanel::CanCacheThisFrame() const
```

AST · строки 297–310

```
299 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
301   Объявляет — const bool bSupportsInvalidationRecursive = SupportsInvalidationRecursive(EInvalidationStrategy::UseCachedValue);
302   Объявляет — const bool bCanCacheValue = GetCanCache();
303   Объявляет — const bool bCanCacheThisFrame = bCanCacheValue & bSupportsInvalidationRecursive;
305   Ветка препроцессора — #else
306     Объявляет — const bool bCanCacheThisFrame = GetCanCache();
309 Возвращает bCanCacheThisFrame
```

<a id="sym-1558594"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 313 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SInvalidationPanel_SupportsInvalidationRecursive,NoSync)
```

Границы Ctags · строки 313–396

```
320 Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
321   Вызывает SCOPED_NAMED_EVENT_FSTRING(DebugPaintName, FColor::Purple)
323 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateInvalidationPaint)
325 Записывает в bPaintedSinceLastPrepass значение true
326 Объявляет — SInvalidationPanel* MutableThis = const_cast<SInvalidationPanel*>(this);
328 Объявляет — bool bCanCacheThisFrame;
330 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED && UE_SLATE_WITH_DYNAMIC_INVALIDATION
331   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SInvalidationPanel_SupportsInvalidationRecursive, SlateChannel) << SInvalidationPanel_SupportsInvalidationRecursive.DuringOnPaint(true) << SInvalidationPanel_SupportsInvalidationRecursive.CreatedInLocation(*GetCreatedInLocation().ToString())
335 Записывает в bCanCacheThisFrame значение CanCacheThisFrame()
338 Ветка препроцессора — #if WITH_SLATE_DEBUGGING && UE_SLATE_WITH_DYNAMIC_INVALIDATION
339   Вызывает FSlateDebugging::IncrementInvalidationPanelCount(GetCanCache(), CanUseDynamicInvalidation(), SupportsInvalidationRecursive(EInvalidationStrategy::UseCachedValue))
342 Если (bCanCacheThisFrame != bWasCachable)
344   Вызывает MutableThis->InvalidateRootChildOrder()
346   Записывает в bWasCachable значение bCanCacheThisFrame
349 Если (bCanCacheThisFrame)
352   Объявляет — const bool bHittestCleared = HittestGrid->SetHittestArea(Args.RootGrid.GetGridOrigin(), Args.RootGrid.GetGridSize(), Args.RootGrid.GetGridWindowOrigin());
353   Вызывает HittestGrid->SetOwner(this)
354   Вызывает HittestGrid->SetCullingRect(MyCullingRect)
355   Объявляет — FPaintArgs NewArgs = Args.WithNewHitTestGrid(HittestGrid.Get());
358   Вызывает NewArgs.GetHittestGrid().SetUserIndex(Args.RootGrid.GetUserIndex())
359   Вызывает check(!GSlateEnableGlobalInvalidation)
361   Объявляет — const bool bRequiresRecache = UpdateCachePrequisites(OutDrawElements, AllottedGeometry, MyCullingRect, LayerId, InWidgetStyle);
362   Если (bHittestCleared || bRequiresRecache)
365     Вызывает MutableThis->InvalidateRootLayout(this)
369   Объявляет — FSlateInvalidationContext Context(OutDrawElements, InWidgetStyle);
370   Записывает в Context.bParentEnabled значение bParentEnabled
371   Записывает в Context.bAllowFastPathUpdate значение true
372   Записывает в Context.LayoutScaleMultiplier значение GetPrepassLayoutScaleMultiplier()
373   Записывает в Context.PaintArgs значение &NewArgs
374   Записывает в Context.IncomingLayerId значение LayerId
375   Записывает в Context.CullingRect значение MyCullingRect
377   Объявляет — const FSlateInvalidationResult Result = MutableThis->PaintInvalidationRoot(Context);
379   Объявляет — const bool bInheritedHittestability = Args.GetInheritedHittestability();
380   Объявляет — const bool bOutgoingHittestability = bInheritedHittestability && GetVisibility().AreChildrenHitTestVisible();
383   Если (bOutgoingHittestability)
385     Вызывает Args.GetHittestGrid().AddGrid(HittestGrid)
387   Возвращает Result.MaxLayerIdPainted
389 Иначе
391   Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
392     Вызывает SCOPED_NAMED_EVENT_TEXT("SInvalidationPanel Uncached", FColor::Emerald)
394   Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1558595"></a>

## SInvalidationPanel::SetContent

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 398 · function

```
void SInvalidationPanel::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 398–406

```
400 Операция — ChildSlot [ InContent ]
405 Вызывает InvalidateRootChildOrder()
```

<a id="sym-1558596"></a>

## SInvalidationPanel::CustomPrepass

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 408 · function

```
bool SInvalidationPanel::CustomPrepass(float LayoutScaleMultiplier)
```

AST с фрагментами · строки 408–446

```
410 Записывает в bPaintedSinceLastPrepass значение false
412 Если (GetCanCache())
414   Если (NeedsPrepass())
416     Вызывает SetNeedsSlowPath(true)
418   Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
419     Объявляет — else if (!NeedsSlowPath())
421     Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
422       Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SInvalidationPanel_SupportsInvalidationRecursive, SlateChannel) << SInvalidationPanel_SupportsInvalidationRecursive.DuringOnPaint(false) << SInvalidationPanel_SupportsInvalidationRecursive.CreatedInLocation(*GetCreatedInLocation().ToString())
427     Если (!SupportsInvalidationRecursive(EInvalidationStrategy::UseCachedValue))
429       Вызывает SetNeedsSlowPath(true)
434   Вызывает ProcessInvalidation()
435   Если (NeedsSlowPath())
437     Объявляет — FChildren* Children = SCompoundWidget::GetChildren();
438     Вызывает Prepass_ChildLoop(LayoutScaleMultiplier, Children)
440   Возвращает false
442 Иначе
444   Возвращает true
```

<a id="sym-1558597"></a>

## SInvalidationPanel::Advanced_IsInvalidationRoot

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 448 · function

```
bool SInvalidationPanel::Advanced_IsInvalidationRoot() const
```

Возвращает результат GetCanCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает GetCanCache()
```

<a id="sym-1558598"></a>

## SInvalidationPanel::Advanced_AsInvalidationRoot

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 453 · function

```
const FSlateInvalidationRoot * SInvalidationPanel::Advanced_AsInvalidationRoot() const
```

AST · строки 453–456

```
455 Возвращает GetCanCache() ? this : nullptr
```

<a id="sym-1558599"></a>

## SInvalidationPanel::GetRootWidget

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 458 · function

```
TSharedRef<SWidget> SInvalidationPanel::GetRootWidget()
```

AST · строки 458–461

```
460 Возвращает GetCanCache() ? SCompoundWidget::GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
```

<a id="sym-1558600"></a>

## SInvalidationPanel::PaintSlowPath

Source/Runtime/Slate/Private/Widgets/SInvalidationPanel.cpp, строка 463 · function

```
int32 SInvalidationPanel::PaintSlowPath(const FSlateInvalidationContext & Context)
```

AST · строки 463–466

```
465 Возвращает SCompoundWidget::OnPaint(*Context.PaintArgs, GetPaintSpaceGeometry(), Context.CullingRect, *Context.WindowElementList, Context.IncomingLayerId, Context.WidgetStyle, Context.bParentEnabled)
```

<a id="sym-1558601"></a>

## SToolTip::GetToolTipWrapWidth

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 15 · function

```
float SToolTip::GetToolTipWrapWidth()
```

Возвращает результат StaticToolTipWrapWidth.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StaticToolTipWrapWidth.GetValueOnAnyThread()
```

<a id="sym-1558602"></a>

## SToolTip::Construct

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 21 · function

```
void SToolTip::Construct(const FArguments & InArgs)
```

AST · строки 21–31

```
23 Записывает в TextContent значение InArgs._Text
24 Записывает в bIsInteractive значение InArgs._IsInteractive
25 Записывает в Font значение InArgs._Font
26 Записывает в TextMargin значение InArgs._TextMargin
27 Записывает в BorderImage значение InArgs._BorderImage
28 Записывает в OnSetInteractiveWindowLocationDelegate значение InArgs._OnSetInteractiveWindowLocation
30 Вызывает SetContentWidget(InArgs._Content.Widget)
```

<a id="sym-1558603"></a>

## SToolTip::SetContentWidget

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 34 · function

```
void SToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 34–82

```
36 Если (InContentWidget != SNullWidget::NullWidget)
39   Записывает в WidgetContent значение InContentWidget
42 Объявляет — TSharedPtr< SWidget > PinnedWidgetContent = WidgetContent.Pin();
43 Если ( PinnedWidgetContent.IsValid() )
45   Записывает в ToolTipContent значение PinnedWidgetContent
50   Операция — ChildSlot [ SNew(SBorder) .BorderImage(BorderImage) .Padding(TextMargin) [ ToolTipContent.ToSharedRef() ] ]
61 Иначе
63   Записывает в ToolTipContent значение SNew( STextBlock ) .Text( TextContent ) .Font( Font ) .ColorAndOpacity( FLinearColor::Black ) .WrapTextAt_Static( &SToolTip::GetToolTipWrapWidth )
72   Операция — ChildSlot [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) .Padding(FMargin(11.0f)) [ ToolTipContent.ToSharedRef() ] ]
```

<a id="sym-1558604"></a>

## SToolTip::ResetContentWidget

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 84 · function

```
void SToolTip::ResetContentWidget()
```

AST · строки 84–88

```
86 Вызывает WidgetContent.Reset()
87 Вызывает SetContentWidget(SNullWidget::NullWidget)
```

<a id="sym-1558605"></a>

## SToolTip::IsEmpty

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 90 · function

```
bool SToolTip::IsEmpty() const
```

AST · строки 90–93

```
92 Возвращает !WidgetContent.IsValid() && TextContent.Get().IsEmpty()
```

<a id="sym-1558606"></a>

## SToolTip::IsInteractive

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 96 · function

```
bool SToolTip::IsInteractive() const
```

Возвращает результат bIsInteractive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает bIsInteractive.Get()
```

<a id="sym-1558607"></a>

## SToolTip::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Private/Widgets/SToolTip.cpp, строка 101 · function

```
void SToolTip::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

AST · строки 101–107

```
103 Если (OnSetInteractiveWindowLocationDelegate.IsBound())
105   Вызывает OnSetInteractiveWindowLocationDelegate.Execute(InOutDesiredLocation)
```

<a id="sym-1558608"></a>

## SViewport::FArguments::GetDefaultViewportSize

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 18 · function

```
UE::Slate::FDeprecateVector2DResult SViewport::FArguments::GetDefaultViewportSize()
```

Возвращает результат FVector2f с аргументами 320.0f, 240.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–21

```
20 Возвращает FVector2f(320.0f, 240.0f)
```

<a id="sym-1558609"></a>

## SViewport::SViewport

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 26 · function

```
SViewport::SViewport()
```

AST · строки 26–33

```
27 Инициализирует — : ShowDisabledEffect(*this, true) , ViewportSize(*this, SViewport::FArguments::GetDefaultViewportSize()) , bRenderDirectlyToWindow(false) , bEnableGammaCorrection(true) , bReverseGammaCorrection(false) , bEnableStereoRendering(false)
33 Пустое тело функции.
```

<a id="sym-1558610"></a>

## SViewport::~SViewport

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 35 · prototype

```
SViewport::~SViewport()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558611"></a>

## SViewport::Construct

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 40 · function

```
void SViewport::Construct(const FArguments & InArgs)
```

AST · строки 40–61

```
42 Вызывает ShowDisabledEffect.Assign(*this, InArgs._ShowEffectWhenDisabled)
43 Записывает в bRenderDirectlyToWindow значение InArgs._RenderDirectlyToWindow
44 Записывает в bEnableGammaCorrection значение InArgs._EnableGammaCorrection
45 Записывает в bReverseGammaCorrection значение InArgs._ReverseGammaCorrection
46 Записывает в bEnableBlending значение InArgs._EnableBlending
47 Записывает в bEnableStereoRendering значение InArgs._EnableStereoRendering
48 Записывает в bIgnoreTextureAlpha значение InArgs._IgnoreTextureAlpha
49 Записывает в bPreMultipliedAlpha значение InArgs._PreMultipliedAlpha
50 Записывает в ViewportInterface значение InArgs._ViewportInterface
51 Вызывает ViewportSize.Assign(*this, InArgs._ViewportSize)
53 Ветка препроцессора — #if UE_WITH_SLATE_SIMULATEDNAVIGATIONMETADATA
54   Вызывает AddMetadata(MakeShared<FSimulatedNavigationMetaData>(EUINavigationRule::Stop))
57 Операция — this->ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1558612"></a>

## SViewport::SetViewportInterface

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 63 · function

```
void SViewport::SetViewportInterface(TSharedRef<ISlateViewport> InViewportInterface)
```

AST · строки 63–70

```
65 Если (ViewportInterface != InViewportInterface)
67   Записывает в ViewportInterface значение InViewportInterface
68   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1558613"></a>

## SViewport::SetRenderDirectlyToWindow

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 72 · function

```
void SViewport::SetRenderDirectlyToWindow(const bool bInRenderDirectlyToWindow)
```

AST · строки 72–79

```
74 Если (bRenderDirectlyToWindow != bInRenderDirectlyToWindow)
76   Записывает в bRenderDirectlyToWindow значение bInRenderDirectlyToWindow
77   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1558614"></a>

## SViewport::SetIgnoreTextureAlpha

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 81 · function

```
void SViewport::SetIgnoreTextureAlpha(const bool bInIgnoreTextureAlpha)
```

AST · строки 81–88

```
83 Если (bIgnoreTextureAlpha != bInIgnoreTextureAlpha)
85   Записывает в bIgnoreTextureAlpha значение bInIgnoreTextureAlpha
86   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1558615"></a>

## SViewport::SetActive

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 90 · function

```
void SViewport::SetActive(bool bActive)
```

AST · строки 90–104

```
93 Если (GIsEditor || IS_PROGRAM)
95   Если (bActive && !ActiveTimerHandle.IsValid())
97     Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SViewport::EnsureTick))
99   Иначе
99     Если (!bActive && ActiveTimerHandle.IsValid())
101       Вызывает UnRegisterActiveTimer(ActiveTimerHandle.Pin().ToSharedRef())
```

<a id="sym-1558616"></a>

## SViewport::EnsureTick

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 106 · function

```
EActiveTimerReturnType SViewport::EnsureTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 106–109

```
108 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1558617"></a>

## SViewport::OnPaint

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 111 · function

```
int32 SViewport::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 111–252

```
113 Объявляет — using namespace UE::Slate;
115 Вызывает SCOPED_NAMED_EVENT(SViewport_OnPaint, FColor::Purple)
116 Вызывает SCOPE_CYCLE_COUNTER(STAT_ViewportPaintTime)
118 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
119 Объявляет — bool bShowDisabledEffect = ShowDisabledEffect.Get();
120 Объявляет — ESlateDrawEffect DrawEffects = bShowDisabledEffect && !bEnabled ? ESlateDrawEffect::DisabledEffect : ESlateDrawEffect::None;
124 Если ( bIgnoreTextureAlpha )
126   Обновляет DrawEffects операцией |= с ESlateDrawEffect::IgnoreTextureAlpha
130 Если ( !bEnableGammaCorrection )
132   Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoGamma
136 Если (bReverseGammaCorrection)
138   Обновляет DrawEffects операцией |= с ESlateDrawEffect::ReverseGamma
142 Если ( !bEnableBlending )
144   Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoBlending
147 Иначе
147   Если ( bPreMultipliedAlpha )
149     Обновляет DrawEffects операцией |= с ESlateDrawEffect::PreMultipliedAlpha
152 Объявляет — TSharedPtr<ISlateViewport> ViewportInterfacePin = ViewportInterface.Pin();
154 Объявляет — TUniquePtr<FPaintScope> PaintScope;
155 Если (ViewportInterfacePin.IsValid())
157   Записывает в PaintScope значение ViewportInterfacePin->Paint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
159   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportInterfacePin->OnDrawViewport( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
161   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
165 Если ( !ShouldRenderDirectly() )
167   Если ( ViewportInterfacePin.IsValid() && ViewportInterfacePin->GetViewportRenderTargetTexture() != nullptr && !ViewportInterfacePin->GetViewportRenderTargetTexture()->Debug_IsDestroyed())
169     Вызывает FSlateDrawElement::MakeViewport( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ViewportInterfacePin, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() )
171   Иначе
174     Объявляет — static FSlateColorBrush BlackBrush( FColor::Black );
175     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), &BlackBrush, DrawEffects, BlackBrush.GetTint( InWidgetStyle ) )
179 Объявляет — int32 Layer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled );
181 Если ( ViewportInterfacePin.IsValid() && ViewportInterfacePin->IsSoftwareCursorVisible() )
183   Объявляет — const FVector2D ToViewportPixelScale = UE::Slate::Viewport::GetViewportLocalToPixelScale(AllottedGeometry, ViewportInterfacePin->GetSize());
184   Объявляет — FVector2f CursorPositionLocalSpace = UE::Slate::CastToVector2f(ViewportInterfacePin->GetSoftwareCursorPosition() / ToViewportPixelScale);
186   Объявляет — const FVector2f CursorPosScreenSpace = FSlateApplication::Get().GetCursorPos();
188   Объявляет — FCursorReply Reply = ViewportInterfacePin->OnCursorQuery( AllottedGeometry, FPointerEvent( FSlateApplicationBase::CursorPointerIndex, CursorPosScreenSpace, CursorPosScreenSpace, FVector2f::ZeroVector, TSet<FKey>(), FModifierKeysState() ) );
199   Объявляет — TOptional<TSharedRef<SWidget>> MappedCursorWidget = ViewportInterfacePin->OnMapCursor(Reply);
200   Если (MappedCursorWidget.IsSet())
202     Объявляет — TSharedRef<SWidget> CursorWidget = MappedCursorWidget.GetValue();
203     Вызывает CursorWidget->SetVisibility(EVisibility::HitTestInvisible)
204     Вызывает CursorWidget->SlatePrepass(AllottedGeometry.Scale)
206     Объявляет — const FVector2f CursorSize = UE::Slate::CastToVector2f(CursorWidget->GetDesiredSize());
208     Операция — LayerId++
209     Вызывает CursorWidget->Paint( Args, AllottedGeometry.MakeChild(CursorSize, FSlateLayoutTransform(CursorPositionLocalSpace - (CursorSize * 0.5f))), MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled)
215   Иначе
217     Объявляет — EMouseCursor::Type CursorType = Reply.GetCursorType();
219     Объявляет — const FSlateBrush* Brush = [CursorType] { switch (CursorType) { case EMouseCursor::CardinalCross: return FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_CardinalCross")); case EMouseCursor::GrabHand: return FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Hand")); case EMouseCursor::GrabHandClosed: default: // Default is included here for legacy compatability; grab was the default. return FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab")); } }();
233     Объявляет — const FVector2f CursorSize = Brush->ImageSize / AllottedGeometry.Scale;
235     Операция — LayerId++
236     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( CursorSize, FSlateLayoutTransform(CursorPositionLocalSpace - (CursorSize * .5f)) ), Brush )
246 Если ( CustomHitTestPath.IsValid() && Args.GetHittestGrid().ContainsWidget(this))
248   Вызывает Args.GetHittestGrid().InsertCustomHitTestPath(this, CustomHitTestPath.ToSharedRef())
251 Возвращает Layer
```

<a id="sym-1558618"></a>

## SViewport::OnPaint::__anonf8bbc8740102

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 220 · function

```
SViewport::OnPaint::__anonf8bbc8740102
```

Лямбда AST · строки 220–231

```
219 Захват лямбды — [CursorType]
221 Выбор ветви — switch (CursorType)
223   Ветка EMouseCursor::CardinalCross
224     Возвращает FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_CardinalCross"))
225   Ветка EMouseCursor::GrabHand
226     Возвращает FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Hand"))
227   Ветка EMouseCursor::GrabHandClosed
228   Ветка default
229     Возвращает FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab"))
```

<a id="sym-1558619"></a>

## SViewport::Tick

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 254 · function

```
void SViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 254–262

```
256 Вызывает SCOPE_CYCLE_COUNTER(STAT_ViewportTickTime)
258 Если ( ViewportInterface.IsValid() )
260   Вызывает ViewportInterface.Pin()->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1558620"></a>

## SViewport::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 268 · function

```
FCursorReply SViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 268–271

```
270 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnCursorQuery(MyGeometry, CursorEvent) : FCursorReply::Unhandled()
```

<a id="sym-1558621"></a>

## SViewport::OnMapCursor

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 273 · function

```
TOptional<TSharedRef<SWidget>> SViewport::OnMapCursor(const FCursorReply & CursorReply) const
```

AST · строки 273–290

```
275 Если (ViewportInterface.IsValid())
277   Объявляет — TSharedPtr<ISlateViewport> ViewportPin = ViewportInterface.Pin();
282   Если (ViewportPin->IsSoftwareCursorVisible())
284     Возвращает TOptional<TSharedRef<SWidget>>()
287   Возвращает ViewportPin->OnMapCursor(CursorReply)
289 Возвращает TOptional<TSharedRef<SWidget>>()
```

<a id="sym-1558622"></a>

## SViewport::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 292 · function

```
FReply SViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 292–295

```
294 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMouseButtonDown(MyGeometry, MouseEvent) : FReply::Unhandled()
```

<a id="sym-1558623"></a>

## SViewport::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 297 · function

```
FReply SViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 297–300

```
299 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent) : FReply::Unhandled()
```

<a id="sym-1558624"></a>

## SViewport::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 302 · function

```
void SViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 302–310

```
304 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
306 Если (ViewportInterface.IsValid())
308   Вызывает ViewportInterface.Pin()->OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1558625"></a>

## SViewport::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 312 · function

```
void SViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 312–320

```
314 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
316 Если (ViewportInterface.IsValid())
318   Вызывает ViewportInterface.Pin()->OnMouseLeave(MouseEvent)
```

<a id="sym-1558626"></a>

## SViewport::OnMouseMove

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 322 · function

```
FReply SViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 322–325

```
324 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMouseMove(MyGeometry, MouseEvent) : FReply::Unhandled()
```

<a id="sym-1558627"></a>

## SViewport::OnMouseWheel

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 327 · function

```
FReply SViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 327–330

```
329 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMouseWheel(MyGeometry, MouseEvent) : FReply::Unhandled()
```

<a id="sym-1558628"></a>

## SViewport::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 332 · function

```
FReply SViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 332–335

```
334 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMouseButtonDoubleClick(MyGeometry, MouseEvent) : FReply::Unhandled()
```

<a id="sym-1558629"></a>

## SViewport::OnKeyDown

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 337 · function

```
FReply SViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 337–340

```
339 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnKeyDown(MyGeometry, KeyEvent) : FReply::Unhandled()
```

<a id="sym-1558630"></a>

## SViewport::OnKeyUp

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 342 · function

```
FReply SViewport::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 342–345

```
344 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnKeyUp(MyGeometry, KeyEvent) : FReply::Unhandled()
```

<a id="sym-1558631"></a>

## SViewport::OnAnalogValueChanged

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 347 · function

```
FReply SViewport::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 347–350

```
349 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnAnalogValueChanged(MyGeometry, InAnalogInputEvent) : FReply::Unhandled()
```

<a id="sym-1558632"></a>

## SViewport::OnKeyChar

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 352 · function

```
FReply SViewport::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & CharacterEvent)
```

AST · строки 352–355

```
354 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnKeyChar(MyGeometry, CharacterEvent) : FReply::Unhandled()
```

<a id="sym-1558633"></a>

## SViewport::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 357 · function

```
FReply SViewport::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 357–360

```
359 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnFocusReceived(InFocusEvent) : FReply::Unhandled()
```

<a id="sym-1558634"></a>

## SViewport::OnFocusLost

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 362 · function

```
void SViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 362–368

```
364 Если (ViewportInterface.IsValid())
366   Вызывает ViewportInterface.Pin()->OnFocusLost(InFocusEvent)
```

<a id="sym-1558635"></a>

## SViewport::SetContent

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 370 · function

```
void SViewport::SetContent(TSharedPtr<SWidget> InContent)
```

AST · строки 370–376

```
372 Операция — ChildSlot [ InContent.IsValid() ? InContent.ToSharedRef() : (TSharedRef<SWidget>)SNullWidget::NullWidget ]
```

<a id="sym-1558636"></a>

## SViewport::SetCustomHitTestPath

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 378 · function

```
void SViewport::SetCustomHitTestPath(TSharedPtr<ICustomHitTestPath> InCustomHitTestPath)
```

AST · строки 378–385

```
380 Если (CustomHitTestPath != InCustomHitTestPath)
382   Записывает в CustomHitTestPath значение InCustomHitTestPath
383   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1558637"></a>

## SViewport::GetCustomHitTestPath

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 387 · function

```
TSharedPtr<ICustomHitTestPath> SViewport::GetCustomHitTestPath()
```

AST · строки 387–390

```
389 Возвращает CustomHitTestPath
```

<a id="sym-1558638"></a>

## SViewport::OnWindowClosed

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 392 · function

```
void SViewport::OnWindowClosed(const TSharedRef<SWindow> & WindowBeingClosed)
```

AST · строки 392–398

```
394 Если (ViewportInterface.IsValid())
396   Вызывает ViewportInterface.Pin()->OnViewportClosed()
```

<a id="sym-1558639"></a>

## SViewport::OnViewportActivated

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 400 · function

```
FReply SViewport::OnViewportActivated(const FWindowActivateEvent & InActivateEvent)
```

AST · строки 400–404

```
402 Записывает в CachedParentWindow значение FSlateApplication::Get().FindWidgetWindow(SharedThis(this))
403 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnViewportActivated(InActivateEvent) : FReply::Unhandled()
```

<a id="sym-1558640"></a>

## SViewport::OnViewportDeactivated

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 406 · function

```
void SViewport::OnViewportDeactivated(const FWindowActivateEvent & InActivateEvent)
```

AST · строки 406–412

```
408 Если (ViewportInterface.IsValid())
410   Вызывает ViewportInterface.Pin()->OnViewportDeactivated(InActivateEvent)
```

<a id="sym-1558641"></a>

## SViewport::OnTouchStarted

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 414 · function

```
FReply SViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 414–417

```
416 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchStarted(MyGeometry, InTouchEvent) : FReply::Unhandled()
```

<a id="sym-1558642"></a>

## SViewport::OnTouchMoved

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 419 · function

```
FReply SViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 419–422

```
421 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchMoved(MyGeometry, InTouchEvent) : FReply::Unhandled()
```

<a id="sym-1558643"></a>

## SViewport::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 424 · function

```
FReply SViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 424–427

```
426 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchEnded(MyGeometry, InTouchEvent) : FReply::Unhandled()
```

<a id="sym-1558644"></a>

## SViewport::OnTouchForceChanged

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 429 · function

```
FReply SViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 429–432

```
431 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchForceChanged(MyGeometry, InTouchEvent) : FReply::Unhandled()
```

<a id="sym-1558645"></a>

## SViewport::OnTouchFirstMove

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 434 · function

```
FReply SViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 434–437

```
436 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchFirstMove(MyGeometry, InTouchEvent) : FReply::Unhandled()
```

<a id="sym-1558646"></a>

## SViewport::OnTouchGesture

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 439 · function

```
FReply SViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST · строки 439–442

```
441 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnTouchGesture(MyGeometry, GestureEvent) : FReply::Unhandled()
```

<a id="sym-1558647"></a>

## SViewport::OnMotionDetected

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 444 · function

```
FReply SViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

AST · строки 444–447

```
446 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnMotionDetected(MyGeometry, InMotionEvent) : FReply::Unhandled()
```

<a id="sym-1558648"></a>

## SViewport::OnQueryShowFocus

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 449 · function

```
TOptional<bool> SViewport::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 449–452

```
451 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnQueryShowFocus(InFocusCause) : TOptional<bool>()
```

<a id="sym-1558649"></a>

## SViewport::OnQueryPopupMethod

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 454 · function

```
FPopupMethodReply SViewport::OnQueryPopupMethod() const
```

AST · строки 454–465

```
456 Объявляет — TSharedPtr<ISlateViewport> PinnedInterface = ViewportInterface.Pin();
457 Если (PinnedInterface.IsValid())
459   Возвращает PinnedInterface->OnQueryPopupMethod()
461 Иначе
463   Возвращает FPopupMethodReply::UseMethod(EPopupMethod::CreateNewWindow)
```

<a id="sym-1558650"></a>

## SViewport::OnFinishedPointerInput

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 467 · function

```
void SViewport::OnFinishedPointerInput()
```

AST · строки 467–474

```
469 Объявляет — TSharedPtr<ISlateViewport> PinnedInterface = ViewportInterface.Pin();
470 Если (PinnedInterface.IsValid())
472   Вызывает PinnedInterface->OnFinishedPointerInput()
```

<a id="sym-1558651"></a>

## SViewport::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 476 · function

```
void SViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 476–483

```
478 Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
479 Если (ArrangedChildren.Allows3DWidgets() && CustomHitTestPath.IsValid())
481   Вызывает CustomHitTestPath->ArrangeCustomHitTestChildren(ArrangedChildren)
```

<a id="sym-1558652"></a>

## SViewport::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 485 · function

```
TOptional<FVirtualPointerPosition> SViewport::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

AST · строки 485–493

```
487 Если ( CustomHitTestPath.IsValid() )
489   Возвращает CustomHitTestPath->TranslateMouseCoordinateForCustomHitTestChild( ChildWidget, MyGeometry, ScreenSpaceMouseCoordinate, LastScreenSpaceMouseCoordinate )
492 Возвращает TOptional<FVirtualPointerPosition>()
```

<a id="sym-1558653"></a>

## SViewport::OnNavigation

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 495 · function

```
FNavigationReply SViewport::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 495–498

```
497 Возвращает ViewportInterface.IsValid() ? ViewportInterface.Pin()->OnNavigation(MyGeometry, InNavigationEvent) : FNavigationReply::Stop()
```

<a id="sym-1558654"></a>

## UE::Slate::Viewport::GetViewportLocalToPixelScale

Source/Runtime/Slate/Private/Widgets/SViewport.cpp, строка 500 · function

```
FVector2D UE::Slate::Viewport::GetViewportLocalToPixelScale(const FGeometry & InGeometry,const FVector2D & InViewportSize)
```

Границы Ctags · строки 500–511

```
502 Объявляет — const FDeprecateVector2DResult SlateSize = InGeometry.GetAbsoluteSize();
505 Если (SlateSize.IsNearlyZero() || InViewportSize.IsNearlyZero())
507   Возвращает FVector2D(1.0f, 1.0f)
510 Возвращает InGeometry.Scale * (InViewportSize / SlateSize)
```

<a id="sym-1558655"></a>

## SVirtualWindow::Construct

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 13 · function

```
void SVirtualWindow::Construct(const FArguments & InArgs)
```

AST · строки 13–33

```
15 Записывает в bIsPopupWindow значение true
16 Записывает в bVirtualWindow значение true
17 Записывает в bIsFocusable значение false
18 Записывает в bShouldResolveDeferred значение true
19 Вызывает SetCachedSize(InArgs._Size)
20 Вызывает SetNativeWindow(MakeShareable(new FGenericWindow()))
22 Вызывает ConstructWindowInternals()
24 Операция — WindowOverlay->AddSlot() [ SNew(SPopup) [ SAssignNew(TooltipPresenter, STooltipPresenter) ] ]
32 Вызывает SetContent(SNullWidget::NullWidget)
```

<a id="sym-1558656"></a>

## SVirtualWindow::OnQueryPopupMethod

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 35 · function

```
FPopupMethodReply SVirtualWindow::OnQueryPopupMethod() const
```

AST · строки 35–39

```
37 Возвращает FPopupMethodReply::UseMethod(EPopupMethod::UseCurrentWindow) .SetShouldThrottle(EShouldThrottle::No)
```

<a id="sym-1558657"></a>

## SVirtualWindow::OnVisualizeTooltip

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 41 · function

```
bool SVirtualWindow::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

AST · строки 41–46

```
43 Вызывает TooltipPresenter->SetContent(TooltipContent)
45 Возвращает true
```

<a id="sym-1558658"></a>

## SVirtualWindow::SetShouldResolveDeferred

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 48 · function

```
void SVirtualWindow::SetShouldResolveDeferred(bool bResolve)
```

Выполняет присваивание bShouldResolveDeferred из bResolve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в bShouldResolveDeferred значение bResolve
```

<a id="sym-1558659"></a>

## SVirtualWindow::SetIsFocusable

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 53 · function

```
void SVirtualWindow::SetIsFocusable(bool bFocusable)
```

Выполняет присваивание bIsFocusable из bFocusable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bIsFocusable значение bFocusable
```

<a id="sym-1558660"></a>

## SVirtualWindow::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 58 · function

```
bool SVirtualWindow::SupportsKeyboardFocus() const
```

AST · строки 58–61

```
60 Возвращает bIsFocusable
```

<a id="sym-1558661"></a>

## SVirtualWindow::Advanced_IsInvalidationRoot

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 63 · function

```
bool SVirtualWindow::Advanced_IsInvalidationRoot() const
```

AST · строки 63–66

```
65 Возвращает bAllowFastUpdate
```

<a id="sym-1558662"></a>

## SVirtualWindow::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 68 · function

```
FVector2D SVirtualWindow::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат SCompoundWidget::ComputeDesiredSize с аргументами LayoutScaleMultiplier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1558663"></a>

## SVirtualWindow::OnPaint

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 73 · function

```
int32 SVirtualWindow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 73–89

```
75 Если (bShouldResolveDeferred)
77   Вызывает OutDrawElements.BeginDeferredGroup()
81 Объявляет — int32 MaxLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
83 Если (bShouldResolveDeferred)
85   Вызывает OutDrawElements.EndDeferredGroup()
88 Возвращает MaxLayer
```

<a id="sym-1558664"></a>

## SVirtualWindow::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/SVirtualWindow.cpp, строка 91 · function

```
void SVirtualWindow::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 91–106

```
93 Вызывает SWindow::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
96 Если (ArrangedChildren.Allows3DWidgets())
98   Объявляет — const TArray< TSharedRef<SWindow> >& WindowChildren = GetChildWindows();
99   Цикл — for (int32 ChildIndex = 0; ChildIndex < WindowChildren.Num(); ++ChildIndex)
101     Объявляет — const TSharedRef<SWindow>& ChildWindow = WindowChildren[ChildIndex];
102     Объявляет — FGeometry ChildWindowGeometry = ChildWindow->GetWindowGeometryInWindow();
103     Вызывает ChildWindow->ArrangeChildren(ChildWindowGeometry, ArrangedChildren)
```

<a id="sym-1558665"></a>

## SWeakWidget::SWeakWidget

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 8 · function

```
SWeakWidget::SWeakWidget()
```

AST · строки 8–11

```
9 Инициализирует — : WeakChild(this)
10 Пустое тело функции.
```

<a id="sym-1558666"></a>

## SWeakWidget::~SWeakWidget

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 13 · prototype

```
SWeakWidget::~SWeakWidget()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1558667"></a>

## SWeakWidget::Construct

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 15 · function

```
void SWeakWidget::Construct(const FArguments & InArgs)
```

AST · строки 15–19

```
17 Вызывает SetCanTick(false)
18 Вызывает WeakChild.AttachWidget( InArgs._PossiblyNullContent )
```

<a id="sym-1558668"></a>

## SWeakWidget::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 21 · function

```
FVector2D SWeakWidget::ComputeDesiredSize(float) const
```

AST · строки 21–34

```
23 Если (WeakChild.Num() > 0)
25   Объявляет — TSharedRef<SWidget> ReferencedWidget = WeakChild.GetWidget();
27   Если (ReferencedWidget != SNullWidget::NullWidget && ReferencedWidget->GetVisibility() != EVisibility::Collapsed)
29     Возвращает ReferencedWidget->GetDesiredSize()
33 Возвращает FVector2D::ZeroVector
```

<a id="sym-1558669"></a>

## SWeakWidget::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 36 · function

```
void SWeakWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 36–52

```
38 Если (WeakChild.Num() > 0)
41   Объявляет — TSharedRef<SWidget> MyContent = WeakChild.GetWidget();
43   Если (MyContent != SNullWidget::NullWidget && ArrangedChildren.Accepts(MyContent->GetVisibility()))
45     Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild( MyContent, FVector2D(0, 0), AllottedGeometry.GetLocalSize() ))
```

<a id="sym-1558670"></a>

## SWeakWidget::GetChildren

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 54 · function

```
FChildren * SWeakWidget::GetChildren()
```

Применяет унарный оператор & к WeakChild и возвращает результат.

AST · строки 54–57

```
56 Возвращает &WeakChild
```

<a id="sym-1558671"></a>

## SWeakWidget::OnPaint

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 59 · function

```
int32 SWeakWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 59–81

```
62 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
63 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
66 Если ( ArrangedChildren.Num() > 0 )
68   Вызывает check( ArrangedChildren.Num() == 1 )
69   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
71   Возвращает TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) )
80 Возвращает LayerId
```

<a id="sym-1558672"></a>

## SWeakWidget::SetContent

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 83 · function

```
void SWeakWidget::SetContent(const TSharedRef<SWidget> & InWidget)
```

Передаёт управление WeakChild.AttachWidget с аргументами  InWidget . Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает WeakChild.AttachWidget( InWidget )
```

<a id="sym-1558673"></a>

## SWeakWidget::ChildWidgetIsValid

Source/Runtime/Slate/Private/Widgets/SWeakWidget.cpp, строка 88 · function

```
bool SWeakWidget::ChildWidgetIsValid() const
```

AST · строки 88–91

```
90 Возвращает WeakChild.Num() > 0
```

<a id="sym-1558674"></a>

## FMoveCursor::Cardinal

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 7 · function

```
FMoveCursor FMoveCursor::Cardinal(ECursorMoveGranularity Granularity,FIntPoint Direction,ECursorAction Action)
```

Возвращает результат FMoveCursor с аргументами Granularity, ECursorMoveMethod::Cardinal, Direction, 1.0f, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FMoveCursor(Granularity, ECursorMoveMethod::Cardinal, Direction, 1.0f, Action)
```

<a id="sym-1558675"></a>

## FMoveCursor::ViaScreenPointer

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 12 · function

```
FMoveCursor FMoveCursor::ViaScreenPointer(FVector2D LocalPosition,float GeometryScale,ECursorAction Action)
```

Возвращает результат FMoveCursor с аргументами ECursorMoveGranularity::Character, ECursorMoveMethod::ScreenPosition, LocalPosition, GeometryScale, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FMoveCursor(ECursorMoveGranularity::Character, ECursorMoveMethod::ScreenPosition, LocalPosition, GeometryScale, Action)
```

<a id="sym-1558676"></a>

## FMoveCursor::GetMoveMethod

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 17 · function

```
ECursorMoveMethod FMoveCursor::GetMoveMethod() const
```

AST · строки 17–20

```
19 Возвращает Method
```

<a id="sym-1558677"></a>

## FMoveCursor::IsVerticalMovement

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 22 · function

```
bool FMoveCursor::IsVerticalMovement() const
```

Результат определяет оператор != для левого операнда DirectionOrPosition.Y и правого операнда 0.0f.

AST · строки 22–25

```
24 Возвращает DirectionOrPosition.Y != 0.0f
```

<a id="sym-1558678"></a>

## FMoveCursor::IsHorizontalMovement

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 27 · function

```
bool FMoveCursor::IsHorizontalMovement() const
```

Результат определяет оператор != для левого операнда DirectionOrPosition.X и правого операнда 0.0f.

AST · строки 27–30

```
29 Возвращает DirectionOrPosition.X != 0.0f
```

<a id="sym-1558679"></a>

## FMoveCursor::GetMoveDirection

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 32 · function

```
FIntPoint FMoveCursor::GetMoveDirection() const
```

Возвращает результат FIntPoint с аргументами DirectionOrPosition.X, DirectionOrPosition.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FIntPoint(DirectionOrPosition.X, DirectionOrPosition.Y)
```

<a id="sym-1558680"></a>

## FMoveCursor::GetAction

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 37 · function

```
ECursorAction FMoveCursor::GetAction() const
```

AST · строки 37–40

```
39 Возвращает Action
```

<a id="sym-1558681"></a>

## FMoveCursor::GetLocalPosition

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 42 · function

```
FVector2D FMoveCursor::GetLocalPosition() const
```

Возвращает результат FVector2D с аргументами DirectionOrPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FVector2D(DirectionOrPosition)
```

<a id="sym-1558682"></a>

## FMoveCursor::GetGranularity

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 47 · function

```
ECursorMoveGranularity FMoveCursor::GetGranularity() const
```

AST · строки 47–50

```
49 Возвращает Granularity
```

<a id="sym-1558683"></a>

## FMoveCursor::GetGeometryScale

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 52 · function

```
float FMoveCursor::GetGeometryScale() const
```

AST · строки 52–55

```
54 Возвращает GeometryScale
```

<a id="sym-1558684"></a>

## FMoveCursor::FMoveCursor

Source/Runtime/Slate/Private/Widgets/Text/ISlateEditableTextWidget.cpp, строка 57 · function

```
FMoveCursor::FMoveCursor(ECursorMoveGranularity InGranularity,ECursorMoveMethod InMethod,FVector2D InDirectionOrPosition,float InGeometryScale,ECursorAction InAction)
```

AST · строки 57–68

```
58 Инициализирует — : Granularity(InGranularity) , Method(InMethod) , DirectionOrPosition(InDirectionOrPosition) , Action(InAction) , GeometryScale(InGeometryScale)
67 Вызывает ensure(Method == ECursorMoveMethod::ScreenPosition || (Method == ECursorMoveMethod::Cardinal && IsVerticalMovement() != IsHorizontalMovement()))
```

<a id="sym-1558685"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 11 · function

```
SLATE_IMPLEMENT_WIDGET(SInlineEditableTextBlock)
```

Границы Ctags · строки 11–44

```
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaximumLengthAttribute, [](const SWidget& OwningWidget) { const SInlineEditableTextBlock& InlineTextBlock = static_cast<const SInlineEditableTextBlock&>(OwningWidget); if (InlineTextBlock.IsInEditMode()) { const bool bIsProcessingAttributeUpdate = InlineTextBlock.GetProxyHandle().IsValid(InlineTextBlock) && InlineTextBlock.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot() && InlineTextBlock.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot()->IsProcessingAttributeUpdate(); if (bIsProcessingAttributeUpdate) { // We want to retrigger an OnTextChanged event with the text of the edited textbox to revalidate the text. // It cannot be retriggered right away while attributes are updated if OnTextChanged ends up creating or destroying the error // message as this would lead to a crash. We also cannot register a timer at this point, so we delay until next tick. bool bHadError = InlineTextBlock.HasTextBoxError(); FText ErrorMessage; bool bHasError = !InlineTextBlock.IsTextAllowed(InlineTextBlock.GetEditableText(), ErrorMessage); if (bHadError != bHasError) { // a popup widget would end up being created or destroyed, so we need to delay its creation/destruction InlineTextBlock.bNeedsMaximumLengthChecked = true; return EInvalidateWidgetReason::Paint; } } const_cast<SInlineEditableTextBlock&>(InlineTextBlock).OnTextChanged(InlineTextBlock.GetEditableText()); } return EInvalidateWidgetReason::None; })
```

<a id="sym-1558686"></a>

## SLATE_IMPLEMENT_WIDGET::__anon0285c7f10102

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 15 · function

```
SLATE_IMPLEMENT_WIDGET::__anon0285c7f10102(const SWidget& OwningWidget)
```

Лямбда AST · строки 15–43

```
14 Захват лямбды — []
16 Объявляет — const SInlineEditableTextBlock& InlineTextBlock = static_cast<const SInlineEditableTextBlock&>(OwningWidget);
17 Если (InlineTextBlock.IsInEditMode())
19   Объявляет — const bool bIsProcessingAttributeUpdate = InlineTextBlock.GetProxyHandle().IsValid(InlineTextBlock) && InlineTextBlock.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot() && InlineTextBlock.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot()->IsProcessingAttributeUpdate();
23   Если (bIsProcessingAttributeUpdate)
28     Объявляет — bool bHadError = InlineTextBlock.HasTextBoxError();
29     Объявляет — FText ErrorMessage;
30     Объявляет — bool bHasError = !InlineTextBlock.IsTextAllowed(InlineTextBlock.GetEditableText(), ErrorMessage);
32     Если (bHadError != bHasError)
35       Записывает в InlineTextBlock.bNeedsMaximumLengthChecked значение true
36       Возвращает EInvalidateWidgetReason::Paint
40   Вызывает const_cast<SInlineEditableTextBlock&>(InlineTextBlock).OnTextChanged(InlineTextBlock.GetEditableText())
42 Возвращает EInvalidateWidgetReason::None
```

<a id="sym-1558687"></a>

## SInlineEditableTextBlock::SInlineEditableTextBlock

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 46 · function

```
SInlineEditableTextBlock::SInlineEditableTextBlock()
```

AST · строки 46–49

```
47 Инициализирует — : MaximumLengthAttribute(*this)
48 Пустое тело функции.
```

<a id="sym-1558688"></a>

## SInlineEditableTextBlock::Construct

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 52 · function

```
void SInlineEditableTextBlock::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 52–135

```
54 Вызывает check(InArgs._Style)
55 Вызывает SetCanTick(false)
57 Записывает в OnTextCommittedDelegate значение InArgs._OnTextCommitted
58 Записывает в IsSelected значение InArgs._IsSelected
59 Записывает в OnVerifyTextChanged значение InArgs._OnVerifyTextChanged
60 Записывает в Text значение InArgs._Text
61 Записывает в HintText значение InArgs._HintText
62 Записывает в bIsReadOnly значение InArgs._IsReadOnly
63 Записывает в bNeedsMaximumLengthChecked значение false
65 Записывает в bIsMultiLine значение InArgs._MultiLine
66 Записывает в bDelayedLeftClickEntersEditMode значение InArgs._DelayedLeftClickEntersEditMode
67 Записывает в DoubleSelectDelay значение InArgs._DoubleSelectDelay
69 Записывает в OnEnterEditingMode значение InArgs._OnEnterEditingMode
70 Записывает в OnExitEditingMode значение InArgs._OnExitEditingMode
72 Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(TextBlock, STextBlock) .Text(Text) .TextStyle( &InArgs._Style->TextStyle ) .Font(InArgs._Font) .ColorAndOpacity( InArgs._ColorAndOpacity ) .ShadowColorAndOpacity( InArgs._ShadowColorAndOpacity ) .ShadowOffset( InArgs._ShadowOffset ) .HighlightText( InArgs._HighlightText ) .ToolTipText( InArgs._ToolTipText ) .WrapTextAt( InArgs._WrapTextAt ) .AutoWrapText( InArgs._AutoWrapNonEditText ) .Justification( InArgs._Justification ) .LineBreakPolicy( InArgs._LineBreakPolicy ) .OverflowPolicy(InArgs._OverflowPolicy) ] ]
96 Ветка препроцессора — #if WITH_FANCY_TEXT
97   Если ( bIsMultiLine )
99     Вызывает SAssignNew(MultiLineTextBox, SMultiLineEditableTextBox) .Text(InArgs._Text) .HintText(InArgs._HintText) .Style(&InArgs._Style->EditableTextBoxStyle) .Font(InArgs._Font) .ToolTipText(InArgs._ToolTipText) .OnBeginTextEdit(InArgs._OnBeginTextEdit) .OnTextChanged(this, &SInlineEditableTextBlock::OnTextChanged) .OnTextCommitted(this, &SInlineEditableTextBlock::OnTextBoxCommitted) .WrapTextAt(InArgs._WrapTextAt) .AutoWrapText(InArgs._AutoWrapMultilineEditText) .Justification(InArgs._Justification) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(true) .RevertTextOnEscape(true) .ModiferKeyForNewLine(InArgs._ModiferKeyForNewLine) .OverflowPolicy(InArgs._OverflowPolicy)
117   Фрагмент с неоднозначным синтаксисом — else
120 Вызывает SAssignNew(TextBox, SEditableTextBox) .Text(InArgs._Text) .HintText(InArgs._HintText) .Style(&InArgs._Style->EditableTextBoxStyle) .Font(InArgs._Font) .ToolTipText(InArgs._ToolTipText) .OnBeginTextEdit(InArgs._OnBeginTextEdit) .OnTextChanged(this, &SInlineEditableTextBlock::OnTextChanged) .OnTextCommitted(this, &SInlineEditableTextBlock::OnTextBoxCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OverflowPolicy(InArgs._OverflowPolicy)
134 Вызывает SetMaximumLength(InArgs._MaximumLength)
```

<a id="sym-1558689"></a>

## SInlineEditableTextBlock::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 137 · function

```
int32 SInlineEditableTextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 137–144

```
139 Если (bNeedsMaximumLengthChecked)
141   Вызывает const_cast<SInlineEditableTextBlock*>(this)->OnTextChanged(GetEditableText())
143 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1558690"></a>

## SInlineEditableTextBlock::~SInlineEditableTextBlock

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 146 · function

```
SInlineEditableTextBlock::~SInlineEditableTextBlock()
```

AST · строки 146–153

```
148 Если (IsInEditMode())
151   Вызывает SetTextBoxError( FText::GetEmpty() )
```

<a id="sym-1558691"></a>

## SInlineEditableTextBlock::CancelEditMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 155 · function

```
void SInlineEditableTextBlock::CancelEditMode()
```

AST · строки 155–161

```
157 Вызывает ExitEditingMode()
160 Вызывает SetEditableText(Text)
```

<a id="sym-1558692"></a>

## SInlineEditableTextBlock::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 163 · function

```
bool SInlineEditableTextBlock::SupportsKeyboardFocus() const
```

AST · строки 163–167

```
166 Возвращает !IsSelected.IsBound()
```

<a id="sym-1558693"></a>

## SInlineEditableTextBlock::EnterEditingMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 169 · function

```
void SInlineEditableTextBlock::EnterEditingMode()
```

AST · строки 169–195

```
171 Если (!bIsReadOnly.Get() && FSlateApplication::Get().HasAnyMouseCaptor() == false)
173   Если (TextBlock->GetVisibility() == EVisibility::Visible)
175     Вызывает OnEnterEditingMode.ExecuteIfBound()
177     Объявляет — const FText CurrentText = TextBlock->GetText();
178     Вызывает SetEditableText( CurrentText )
180     Объявляет — TSharedPtr<SWidget> ActiveTextBox = GetEditableTextWidget();
181     Операция — HorizontalBox->AddSlot() [ ActiveTextBox.ToSharedRef() ]
186     Записывает в WidgetToFocus значение FSlateApplication::Get().GetKeyboardFocusedWidget()
187     Вызывает FSlateApplication::Get().SetKeyboardFocus(ActiveTextBox, EFocusCause::SetDirectly)
189     Вызывает TextBlock->SetVisibility(EVisibility::Collapsed)
192     Вызывает OnTextChanged(CurrentText)
```

<a id="sym-1558694"></a>

## SInlineEditableTextBlock::ExitEditingMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 197 · function

```
void SInlineEditableTextBlock::ExitEditingMode()
```

AST · строки 197–226

```
199 Вызывает OnExitEditingMode.ExecuteIfBound()
201 Вызывает HorizontalBox->RemoveSlot( GetEditableTextWidget().ToSharedRef() )
202 Вызывает TextBlock->SetVisibility(EVisibility::Visible)
204 Вызывает SetTextBoxError( FText::GetEmpty() )
205 Записывает в bNeedsMaximumLengthChecked значение false
207 Объявляет — TSharedPtr<SWidget> CurrentFocus = FSlateApplication::Get().GetKeyboardFocusedWidget();
208 Если (CurrentFocus.IsValid())
210   Если (CurrentFocus == GetEditableTextWidget())
213     Объявляет — TSharedPtr<SWidget> WidgetToFocusPin = WidgetToFocus.Pin();
214     Если (WidgetToFocusPin.IsValid())
216       Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPin, EFocusCause::SetDirectly)
218     Иначе
220       Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
225 Вызывает WidgetToFocus.Reset()
```

<a id="sym-1558695"></a>

## SInlineEditableTextBlock::IsInEditMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 228 · function

```
bool SInlineEditableTextBlock::IsInEditMode() const
```

AST · строки 228–231

```
230 Возвращает TextBlock->GetVisibility() == EVisibility::Collapsed
```

<a id="sym-1558696"></a>

## SInlineEditableTextBlock::SetReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 233 · function

```
void SInlineEditableTextBlock::SetReadOnly(const TAttribute<bool> & bInIsReadOnly)
```

Выполняет присваивание bIsReadOnly из bInIsReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в bIsReadOnly значение bInIsReadOnly
```

<a id="sym-1558697"></a>

## SInlineEditableTextBlock::SetMaximumLength

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 238 · function

```
void SInlineEditableTextBlock::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

AST · строки 238–241

```
240 Вызывает MaximumLengthAttribute.Assign(*this, MoveTemp(InMaximumLength))
```

<a id="sym-1558698"></a>

## SInlineEditableTextBlock::SetText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 243 · function

```
void SInlineEditableTextBlock::SetText(const TAttribute<FText> & InText)
```

AST · строки 243–248

```
245 Записывает в Text значение InText
246 Вызывает TextBlock->SetText( Text )
247 Вызывает SetEditableText( Text )
```

<a id="sym-1558699"></a>

## SInlineEditableTextBlock::SetText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 250 · function

```
void SInlineEditableTextBlock::SetText(const FString & InText)
```

AST · строки 250–255

```
252 Записывает в Text значение FText::FromString( InText )
253 Вызывает TextBlock->SetText( Text )
254 Вызывает SetEditableText( Text )
```

<a id="sym-1558700"></a>

## SInlineEditableTextBlock::GetText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 257 · function

```
FText SInlineEditableTextBlock::GetText() const
```

AST с фрагментами · строки 257–264

```
259 Фрагмент с неоднозначным синтаксисом — return
260 Ветка препроцессора — #if WITH_FANCY_TEXT
261   Операция — bIsMultiLine ? MultiLineTextBox->GetText() : #endif //WITH_FANCY_TEXT TextBox->GetText()
```

<a id="sym-1558701"></a>

## SInlineEditableTextBlock::SetHighlightText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 266 · function

```
void SInlineEditableTextBlock::SetHighlightText(const TAttribute<FText> & InText)
```

Передаёт управление TextBlock->SetHighlightText с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает TextBlock->SetHighlightText(InText)
```

<a id="sym-1558702"></a>

## SInlineEditableTextBlock::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 271 · function

```
void SInlineEditableTextBlock::SetWrapTextAt(const TAttribute<float> & InWrapTextAt)
```

Передаёт управление TextBlock->SetWrapTextAt с аргументами  InWrapTextAt . Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает TextBlock->SetWrapTextAt( InWrapTextAt )
```

<a id="sym-1558703"></a>

## SInlineEditableTextBlock::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 276 · function

```
void SInlineEditableTextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

Передаёт управление TextBlock->SetOverflowPolicy с аргументами InOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает TextBlock->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1558704"></a>

## SInlineEditableTextBlock::SetOnTextCommitted

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 281 · function

```
void SInlineEditableTextBlock::SetOnTextCommitted(FOnTextCommitted InOnTextCommitted)
```

AST · строки 281–284

```
283 Записывает в OnTextCommittedDelegate значение MoveTemp(InOnTextCommitted)
```

<a id="sym-1558705"></a>

## SInlineEditableTextBlock::SetOnEnterEditingMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 286 · function

```
void SInlineEditableTextBlock::SetOnEnterEditingMode(FSimpleDelegate InOnEnterEditingMode)
```

AST · строки 286–289

```
288 Записывает в OnEnterEditingMode значение MoveTemp(InOnEnterEditingMode)
```

<a id="sym-1558706"></a>

## SInlineEditableTextBlock::SetOnExitEditingMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 291 · function

```
void SInlineEditableTextBlock::SetOnExitEditingMode(FSimpleDelegate InOnExitEditingMode)
```

AST · строки 291–294

```
293 Записывает в OnExitEditingMode значение MoveTemp(InOnExitEditingMode)
```

<a id="sym-1558707"></a>

## SInlineEditableTextBlock::SetOnExitEditingMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 296 · function

```
void SInlineEditableTextBlock::SetOnExitEditingMode(FIsSelected InIsSelected)
```

AST · строки 296–299

```
298 Записывает в IsSelected значение MoveTemp(InIsSelected)
```

<a id="sym-1558708"></a>

## SInlineEditableTextBlock::SetOnVerifyTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 301 · function

```
void SInlineEditableTextBlock::SetOnVerifyTextChanged(FOnVerifyTextChanged InOnVerifyTextChanged)
```

AST · строки 301–304

```
303 Записывает в OnVerifyTextChanged значение MoveTemp(InOnVerifyTextChanged)
```

<a id="sym-1558709"></a>

## SInlineEditableTextBlock::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 306 · function

```
FReply SInlineEditableTextBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 306–332

```
308 Если (!bDelayedLeftClickEntersEditMode || DoubleSelectDelay == 0.0f || !MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || MouseEvent.IsControlDown() || MouseEvent.IsShiftDown())
310   Возвращает FReply::Unhandled()
313 Если (IsSelected.IsBound())
315   Если (IsSelected.Execute() && !bIsReadOnly.Get() && !ActiveTimerHandle.IsValid())
317     Записывает в ActiveTimerHandle значение RegisterActiveTimer(DoubleSelectDelay, FWidgetActiveTimerDelegate::CreateSP(this, &SInlineEditableTextBlock::TriggerEditMode))
320 Иначе
323   Если (HasKeyboardFocus() && !bIsReadOnly.Get())
325     Вызывает EnterEditingMode()
326     Возвращает FReply::Handled()
331 Возвращает FReply::Unhandled()
```

<a id="sym-1558710"></a>

## SInlineEditableTextBlock::OnDragOver

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 334 · function

```
FReply SInlineEditableTextBlock::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 334–343

```
337 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
338 Если (PinnedActiveTimerHandle.IsValid())
340   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
342 Возвращает FReply::Unhandled()
```

<a id="sym-1558711"></a>

## SInlineEditableTextBlock::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 345 · function

```
FReply SInlineEditableTextBlock::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 345–370

```
347 Если (DoubleSelectDelay == 0.0f)
349   Если (IsSelected.IsBound())
351     Если (IsSelected.Execute() && !bIsReadOnly.Get() && !FSlateApplication::Get().IsDragDropping())
353       Вызывает EnterEditingMode()
356   Иначе
356     Если (HasKeyboardFocus() && !bIsReadOnly.Get())
358       Вызывает EnterEditingMode()
361   Возвращает FReply::Handled()
364 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
365 Если (PinnedActiveTimerHandle.IsValid())
367   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
369 Возвращает FReply::Unhandled()
```

<a id="sym-1558712"></a>

## SInlineEditableTextBlock::TriggerEditMode

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 372 · function

```
EActiveTimerReturnType SInlineEditableTextBlock::TriggerEditMode(double InCurrentTime,float InDeltaTime)
```

AST · строки 372–386

```
380 Если (!FSlateApplication::Get().IsDragDropping())
382   Вызывает EnterEditingMode()
385 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1558713"></a>

## SInlineEditableTextBlock::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 388 · function

```
FReply SInlineEditableTextBlock::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 388–396

```
390 Если (InKeyEvent.GetKey() == EKeys::F2)
392   Вызывает EnterEditingMode()
393   Возвращает FReply::Handled()
395 Возвращает FReply::Unhandled()
```

<a id="sym-1558714"></a>

## SInlineEditableTextBlock::OnTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 398 · function

```
void SInlineEditableTextBlock::OnTextChanged(const FText & InText)
```

AST · строки 398–413

```
400 Если (IsInEditMode())
402   Объявляет — FText OutErrorMessage;
403   Если (!IsTextAllowed(InText, OutErrorMessage))
405     Вызывает SetTextBoxError( OutErrorMessage )
407   Иначе
409     Вызывает SetTextBoxError( FText::GetEmpty() )
412 Записывает в bNeedsMaximumLengthChecked значение false
```

<a id="sym-1558715"></a>

## SInlineEditableTextBlock::IsTextAllowed

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 415 · function

```
bool SInlineEditableTextBlock::IsTextAllowed(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 415–419

```
417 Возвращает FTextEditHelper::VerifyTextLength(InText, OutErrorMessage, MaximumLengthAttribute.Get()) && (!OnVerifyTextChanged.IsBound() || OnVerifyTextChanged.Execute(InText, OutErrorMessage))
```

<a id="sym-1558716"></a>

## SInlineEditableTextBlock::OnTextBoxCommitted

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 421 · function

```
void SInlineEditableTextBlock::OnTextBoxCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 421–473

```
423 Если (InCommitType == ETextCommit::OnCleared)
425   Объявляет — FText SourceTextInEditMode = Text.Get();
426   Вызывает CancelEditMode()
428   Вызывает OnTextCommittedDelegate.ExecuteIfBound(SourceTextInEditMode, InCommitType)
430 Иначе
430   Если (IsInEditMode())
432     Если (InCommitType == ETextCommit::OnEnter)
434       Объявляет — FText OutErrorMessage;
435       Если (!IsTextAllowed(InText, OutErrorMessage))
438         Вызывает SetTextBoxError( OutErrorMessage )
439         Завершает вызов без значения
442     Иначе
442       Если (InCommitType == ETextCommit::OnUserMovedFocus || InCommitType == ETextCommit::Default)
444         Объявляет — FText OutErrorMessage;
445         Если (!IsTextAllowed(InText, OutErrorMessage))
447           Вызывает CancelEditMode()
450           Вызывает OnTextCommittedDelegate.ExecuteIfBound(Text.Get(), InCommitType)
452           Завершает вызов без значения
455       Иначе
457         Вызывает CancelEditMode()
460         Вызывает OnTextCommittedDelegate.ExecuteIfBound(Text.Get(), InCommitType)
461         Завершает вызов без значения
464     Вызывает ExitEditingMode()
466     Вызывает OnTextCommittedDelegate.ExecuteIfBound(InText, InCommitType)
468     Если ( !Text.IsBound() )
470       Вызывает TextBlock->SetText( Text )
```

<a id="sym-1558717"></a>

## SInlineEditableTextBlock::GetEditableTextWidget

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 475 · function

```
TSharedPtr<SWidget> SInlineEditableTextBlock::GetEditableTextWidget() const
```

AST с фрагментами · строки 475–487

```
477 Ветка препроцессора — #if WITH_FANCY_TEXT
478   Если ( bIsMultiLine )
480     Возвращает MultiLineTextBox
482   Фрагмент с неоднозначным синтаксисом — else
485 Возвращает TextBox
```

<a id="sym-1558718"></a>

## SInlineEditableTextBlock::SetHintText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 489 · function

```
void SInlineEditableTextBlock::SetHintText(const TAttribute<FText> & InHintText)
```

AST с фрагментами · строки 489–496

```
491 Записывает в HintText значение InHintText
492 Ветка препроцессора — #if WITH_FANCY_TEXT
493   Операция — bIsMultiLine ? MultiLineTextBox->SetHintText(InHintText) : #endif //WITH_FANCY_TEXT TextBox->SetHintText(InHintText)
```

<a id="sym-1558719"></a>

## SInlineEditableTextBlock::SetEditableText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 499 · function

```
void SInlineEditableTextBlock::SetEditableText(const TAttribute<FText> & InNewText)
```

AST с фрагментами · строки 499–505

```
501 Ветка препроцессора — #if WITH_FANCY_TEXT
502   Операция — bIsMultiLine ? MultiLineTextBox->SetText( Text ) : #endif //WITH_FANCY_TEXT TextBox->SetText( Text )
```

<a id="sym-1558720"></a>

## SInlineEditableTextBlock::GetEditableText

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 507 · function

```
FText SInlineEditableTextBlock::GetEditableText() const
```

AST с фрагментами · строки 507–514

```
509 Фрагмент с неоднозначным синтаксисом — return
510 Ветка препроцессора — #if WITH_FANCY_TEXT
511   Операция — bIsMultiLine ? MultiLineTextBox->GetText() : #endif //WITH_FANCY_TEXT TextBox->GetText()
```

<a id="sym-1558721"></a>

## SInlineEditableTextBlock::SetTextBoxError

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 516 · function

```
void SInlineEditableTextBlock::SetTextBoxError(const FText & ErrorText)
```

AST с фрагментами · строки 516–522

```
518 Ветка препроцессора — #if WITH_FANCY_TEXT
519   Операция — bIsMultiLine ? MultiLineTextBox->SetError( ErrorText ) : #endif //WITH_FANCY_TEXT TextBox->SetError( ErrorText )
```

<a id="sym-1558722"></a>

## SInlineEditableTextBlock::HasTextBoxError

Source/Runtime/Slate/Private/Widgets/Text/SInlineEditableTextBlock.cpp, строка 524 · function

```
bool SInlineEditableTextBlock::HasTextBoxError() const
```

AST с фрагментами · строки 524–531

```
526 Фрагмент с неоднозначным синтаксисом — return
527 Ветка препроцессора — #if WITH_FANCY_TEXT
528   Операция — bIsMultiLine ? MultiLineTextBox->HasError() : #endif //WITH_FANCY_TEXT TextBox->HasError()
```

<a id="sym-1558723"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 17 · function

```
SLATE_IMPLEMENT_WIDGET(SMultiLineEditableText)
```

Границы Ctags · строки 17–33

```
20 Операция — struct FInvalidation { static void SynchronizeTextStyle(SWidget& OwningWidget) { SMultiLineEditableText& MultiLineEditableText = static_cast<SMultiLineEditableText&>(OwningWidget); MultiLineEditableText.SynchronizeTextStyle(); } }
29 Вызывает FSlateEditableTextLayout::RegisterNestedAttributes<&SMultiLineEditableText::SlateEditableTextLayout>(AttributeInitializer)
31 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, FontAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::SynchronizeTextStyle))
```

<a id="sym-1558724"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::SynchronizeTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 22 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::SynchronizeTextStyle(SWidget & OwningWidget)
```

AST · строки 22–26

```
24 Объявляет — SMultiLineEditableText& MultiLineEditableText = static_cast<SMultiLineEditableText&>(OwningWidget);
25 Вызывает MultiLineEditableText.SynchronizeTextStyle()
```

<a id="sym-1558725"></a>

## SMultiLineEditableText::SMultiLineEditableText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 35 · function

```
SMultiLineEditableText::SMultiLineEditableText()
```

AST · строки 35–42

```
36 Инициализирует — : SlateEditableTextLayout(*this) , bSelectAllTextWhenFocused(false) , AmountScrolledWhileRightMouseDown(0.0f) , bIsSoftwareCursor(false) , FontAttribute(*this)
41 Пустое тело функции.
```

<a id="sym-1558726"></a>

## SMultiLineEditableText::Construct

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 44 · function

```
void SMultiLineEditableText::Construct(const FArguments & InArgs)
```

AST · строки 44–111

```
46 Записывает в OnIsTypedCharValid значение InArgs._OnIsTypedCharValid
47 Записывает в OnTextChangedCallback значение InArgs._OnTextChanged
48 Записывает в OnTextCommittedCallback значение InArgs._OnTextCommitted
49 Записывает в OnCursorMovedCallback значение InArgs._OnCursorMoved
50 Записывает в bAllowMultiLine значение InArgs._AllowMultiLine
51 Записывает в bSelectAllTextWhenFocused значение InArgs._SelectAllTextWhenFocused
52 Записывает в bClearTextSelectionOnFocusLoss значение InArgs._ClearTextSelectionOnFocusLoss
53 Записывает в bClearKeyboardFocusOnCommit значение InArgs._ClearKeyboardFocusOnCommit
54 Записывает в bAllowContextMenu значение InArgs._AllowContextMenu
55 Записывает в bSelectWordOnMouseDoubleClick значение InArgs._SelectWordOnMouseDoubleClick
56 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
57 Записывает в bRevertTextOnEscape значение InArgs._RevertTextOnEscape
58 Записывает в VirtualKeyboardOptions значение InArgs._VirtualKeyboardOptions
59 Записывает в VirtualKeyboardTrigger значение InArgs._VirtualKeyboardTrigger
60 Записывает в VirtualKeyboardDismissAction значение InArgs._VirtualKeyboardDismissAction
61 Записывает в OnHScrollBarUserScrolled значение InArgs._OnHScrollBarUserScrolled
62 Записывает в OnVScrollBarUserScrolled значение InArgs._OnVScrollBarUserScrolled
63 Записывает в OnKeyCharHandler значение InArgs._OnKeyCharHandler
64 Записывает в OnKeyDownHandler значение InArgs._OnKeyDownHandler
65 Записывает в ModiferKeyForNewLine значение InArgs._ModiferKeyForNewLine
67 Записывает в HScrollBar значение InArgs._HScrollBar
69 Если (HScrollBar.IsValid())
71   Вызывает HScrollBar->SetUserVisibility(EVisibility::Collapsed)
72   Вызывает HScrollBar->SetOnUserScrolled(FOnUserScrolled::CreateSP(this, &SMultiLineEditableText::OnHScrollBarMoved))
75 Записывает в VScrollBar значение InArgs._VScrollBar
76 Если (VScrollBar.IsValid())
78   Вызывает VScrollBar->SetUserVisibility(EVisibility::Collapsed)
79   Вызывает VScrollBar->SetOnUserScrolled(FOnUserScrolled::CreateSP(this, &SMultiLineEditableText::OnVScrollBarMoved))
82 Объявляет — TSharedPtr<ITextLayoutMarshaller> Marshaller = InArgs._Marshaller;
83 Если (!Marshaller.IsValid())
85   Записывает в Marshaller значение FPlainTextLayoutMarshaller::Create()
88 Вызывает SlateEditableTextLayout.Construct(InArgs._Text, *InArgs._TextStyle, InArgs._TextShapingMethod, InArgs._TextFlowDirection, InArgs._CreateSlateTextLayout, Marshaller.ToSharedRef(), Marshaller.ToSharedRef())
89 Вызывает SlateEditableTextLayout.SetHintText(InArgs._HintText)
90 Вызывает SlateEditableTextLayout.SetSearchText(InArgs._SearchText)
91 Вызывает SlateEditableTextLayout.SetTextWrapping(InArgs._WrapTextAt, InArgs._AutoWrapText, InArgs._WrappingPolicy)
92 Вызывает SlateEditableTextLayout.SetMargin(InArgs._Margin)
93 Вызывает SlateEditableTextLayout.SetJustification(InArgs._Justification)
94 Вызывает SlateEditableTextLayout.SetLineHeightPercentage(InArgs._LineHeightPercentage)
95 Вызывает SlateEditableTextLayout.SetDebugSourceInfo(TAttribute<FString>::Create(TAttribute<FString>::FGetter::CreateLambda([this]{ return FReflectionMetaData::GetWidgetDebugInfo(this); })))
96 Вызывает SlateEditableTextLayout.SetOverflowPolicy(InArgs._OverflowPolicy)
97 Вызывает SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy)
98 Если (InArgs._OnAllFontFacesFinishLoading.IsBound())
100   Вызывает SlateEditableTextLayout.SetOnAllFontFacesFinishLoadingDelegate(InArgs._OnAllFontFacesFinishLoading)
103 Вызывает SetIsReadOnly(InArgs._IsReadOnly)
104 Вызывает SetFont(InArgs._Font)
107 Записывает в MenuExtender значение MakeShareable(new FExtender)
108 Вызывает MenuExtender->AddMenuExtension("EditText", EExtensionHook::Before, TSharedPtr<FUICommandList>(), InArgs._ContextMenuExtender)
110 Вызывает AddMetadata(MakeShared<FTrackedMetaData>(this, FName("EditableText")))
```

<a id="sym-1558727"></a>

## SMultiLineEditableText::Construct::__anon7c8bec5a0102

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 95 · function

```
SMultiLineEditableText::Construct::__anon7c8bec5a0102
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает FReflectionMetaData::GetWidgetDebugInfo(this)
```

<a id="sym-1558728"></a>

## SMultiLineEditableText::GetCurrentTextLine

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 113 · function

```
void SMultiLineEditableText::GetCurrentTextLine(FString & OutTextLine) const
```

Передаёт управление SlateEditableTextLayout.GetCurrentTextLine с аргументами OutTextLine. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает SlateEditableTextLayout.GetCurrentTextLine(OutTextLine)
```

<a id="sym-1558729"></a>

## SMultiLineEditableText::GetTextLine

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 118 · function

```
void SMultiLineEditableText::GetTextLine(const int32 InLineIndex,FString & OutTextLine) const
```

Передаёт управление SlateEditableTextLayout.GetTextLine с аргументами InLineIndex, OutTextLine. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает SlateEditableTextLayout.GetTextLine(InLineIndex, OutTextLine)
```

<a id="sym-1558730"></a>

## SMultiLineEditableText::SetText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 123 · function

```
void SMultiLineEditableText::SetText(TAttribute<FText> InText)
```

AST · строки 123–126

```
125 Вызывает SlateEditableTextLayout.SetText(MoveTemp(InText))
```

<a id="sym-1558731"></a>

## SMultiLineEditableText::GetTextLineCount

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 128 · function

```
int32 SMultiLineEditableText::GetTextLineCount() const
```

Возвращает результат SlateEditableTextLayout.GetTextLineCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает SlateEditableTextLayout.GetTextLineCount()
```

<a id="sym-1558732"></a>

## SMultiLineEditableText::GetText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 133 · function

```
FText SMultiLineEditableText::GetText() const
```

Возвращает результат SlateEditableTextLayout.GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает SlateEditableTextLayout.GetText()
```

<a id="sym-1558733"></a>

## SMultiLineEditableText::GetPlainText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 138 · function

```
FText SMultiLineEditableText::GetPlainText() const
```

Возвращает результат SlateEditableTextLayout.GetPlainText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает SlateEditableTextLayout.GetPlainText()
```

<a id="sym-1558734"></a>

## SMultiLineEditableText::SetHintText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 143 · function

```
void SMultiLineEditableText::SetHintText(TAttribute<FText> InHintText)
```

AST · строки 143–146

```
145 Вызывает SlateEditableTextLayout.SetHintText(MoveTemp(InHintText))
```

<a id="sym-1558735"></a>

## SMultiLineEditableText::GetHintText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 148 · function

```
FText SMultiLineEditableText::GetHintText() const
```

Возвращает результат SlateEditableTextLayout.GetHintText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает SlateEditableTextLayout.GetHintText()
```

<a id="sym-1558736"></a>

## SMultiLineEditableText::SetSearchText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 153 · function

```
void SMultiLineEditableText::SetSearchText(TAttribute<FText> InSearchText)
```

AST · строки 153–156

```
155 Вызывает SlateEditableTextLayout.SetSearchText(MoveTemp(InSearchText))
```

<a id="sym-1558737"></a>

## SMultiLineEditableText::GetSearchText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 158 · function

```
FText SMultiLineEditableText::GetSearchText() const
```

Возвращает результат SlateEditableTextLayout.GetSearchText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает SlateEditableTextLayout.GetSearchText()
```

<a id="sym-1558738"></a>

## SMultiLineEditableText::GetSearchResultIndex

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 163 · function

```
int32 SMultiLineEditableText::GetSearchResultIndex() const
```

Возвращает результат SlateEditableTextLayout.GetSearchResultIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает SlateEditableTextLayout.GetSearchResultIndex()
```

<a id="sym-1558739"></a>

## SMultiLineEditableText::GetNumSearchResults

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 168 · function

```
int32 SMultiLineEditableText::GetNumSearchResults() const
```

Возвращает результат SlateEditableTextLayout.GetNumSearchResults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает SlateEditableTextLayout.GetNumSearchResults()
```

<a id="sym-1558740"></a>

## SMultiLineEditableText::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 173 · function

```
void SMultiLineEditableText::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

AST · строки 173–185

```
175 Если (InTextStyle)
177   Вызывает SlateEditableTextLayout.SetTextStyle(*InTextStyle)
179 Иначе
181   Объявляет — const FArguments Defaults;
182   Вызывает check(Defaults._TextStyle)
183   Вызывает SlateEditableTextLayout.SetTextStyle(*Defaults._TextStyle)
```

<a id="sym-1558741"></a>

## SMultiLineEditableText::SetFont

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 187 · function

```
void SMultiLineEditableText::SetFont(TAttribute<FSlateFontInfo> InNewFont)
```

AST · строки 187–191

```
189 Записывает в bIsFontAttrSet значение InNewFont.IsSet()
190 Вызывает FontAttribute.Assign(*this, MoveTemp(InNewFont))
```

<a id="sym-1558742"></a>

## SMultiLineEditableText::GetFont

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 193 · function

```
FSlateFontInfo SMultiLineEditableText::GetFont() const
```

AST · строки 193–196

```
195 Возвращает bIsFontAttrSet ? FontAttribute.Get() : SlateEditableTextLayout.GetTextStyle().Font
```

<a id="sym-1558743"></a>

## SMultiLineEditableText::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 198 · function

```
void SMultiLineEditableText::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

Передаёт управление SlateEditableTextLayout.SetTextShapingMethod с аргументами InTextShapingMethod. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает SlateEditableTextLayout.SetTextShapingMethod(InTextShapingMethod)
```

<a id="sym-1558744"></a>

## SMultiLineEditableText::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 203 · function

```
void SMultiLineEditableText::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

Передаёт управление SlateEditableTextLayout.SetTextFlowDirection с аргументами InTextFlowDirection. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает SlateEditableTextLayout.SetTextFlowDirection(InTextFlowDirection)
```

<a id="sym-1558745"></a>

## SMultiLineEditableText::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 208 · function

```
void SMultiLineEditableText::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

AST · строки 208–211

```
210 Вызывает SlateEditableTextLayout.SetWrapTextAt(MoveTemp(InWrapTextAt))
```

<a id="sym-1558746"></a>

## SMultiLineEditableText::SetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 213 · function

```
void SMultiLineEditableText::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

AST · строки 213–216

```
215 Вызывает SlateEditableTextLayout.SetAutoWrapText(MoveTemp(InAutoWrapText))
```

<a id="sym-1558747"></a>

## SMultiLineEditableText::SetWrappingPolicy

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 218 · function

```
void SMultiLineEditableText::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

AST · строки 218–221

```
220 Вызывает SlateEditableTextLayout.SetWrappingPolicy(MoveTemp(InWrappingPolicy))
```

<a id="sym-1558748"></a>

## SMultiLineEditableText::SetLineHeightPercentage

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 223 · function

```
void SMultiLineEditableText::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

AST · строки 223–226

```
225 Вызывает SlateEditableTextLayout.SetLineHeightPercentage(MoveTemp(InLineHeightPercentage))
```

<a id="sym-1558749"></a>

## SMultiLineEditableText::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 228 · function

```
void SMultiLineEditableText::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

AST · строки 228–231

```
230 Вызывает SlateEditableTextLayout.SetApplyLineHeightToBottomLine(MoveTemp(InApplyLineHeightToBottomLine))
```

<a id="sym-1558750"></a>

## SMultiLineEditableText::SetMargin

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 233 · function

```
void SMultiLineEditableText::SetMargin(TAttribute<FMargin> InMargin)
```

AST · строки 233–236

```
235 Вызывает SlateEditableTextLayout.SetMargin(MoveTemp(InMargin))
```

<a id="sym-1558751"></a>

## SMultiLineEditableText::SetJustification

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 238 · function

```
void SMultiLineEditableText::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 238–241

```
240 Вызывает SlateEditableTextLayout.SetJustification(MoveTemp(InJustification))
```

<a id="sym-1558752"></a>

## SMultiLineEditableText::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 243 · function

```
void SMultiLineEditableText::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

Передаёт управление SlateEditableTextLayout.SetOverflowPolicy с аргументами InOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает SlateEditableTextLayout.SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1558753"></a>

## SMultiLineEditableText::SetAllowContextMenu

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 248 · function

```
void SMultiLineEditableText::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

AST · строки 248–251

```
250 Записывает в bAllowContextMenu значение MoveTemp(InAllowContextMenu)
```

<a id="sym-1558754"></a>

## SMultiLineEditableText::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 253 · function

```
void SMultiLineEditableText::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

AST · строки 253–256

```
255 Записывает в VirtualKeyboardDismissAction значение MoveTemp(InVirtualKeyboardDismissAction)
```

<a id="sym-1558755"></a>

## SMultiLineEditableText::SetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 258 · function

```
void SMultiLineEditableText::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

AST · строки 258–261

```
260 Вызывает SlateEditableTextLayout.SetIsReadOnly(MoveTemp(InIsReadOnly))
```

<a id="sym-1558756"></a>

## SMultiLineEditableText::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 263 · function

```
void SMultiLineEditableText::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

AST · строки 263–266

```
265 Записывает в bSelectAllTextWhenFocused значение MoveTemp(InSelectAllTextWhenFocused)
```

<a id="sym-1558757"></a>

## SMultiLineEditableText::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 268 · function

```
void SMultiLineEditableText::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

AST · строки 268–271

```
270 Записывает в bSelectWordOnMouseDoubleClick значение MoveTemp(InSelectWordOnMouseDoubleClick)
```

<a id="sym-1558758"></a>

## SMultiLineEditableText::SetClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 273 · function

```
void SMultiLineEditableText::SetClearTextSelectionOnFocusLoss(TAttribute<bool> InClearTextSelectionOnFocusLoss)
```

AST · строки 273–276

```
275 Записывает в bClearTextSelectionOnFocusLoss значение MoveTemp(InClearTextSelectionOnFocusLoss)
```

<a id="sym-1558759"></a>

## SMultiLineEditableText::SetRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 278 · function

```
void SMultiLineEditableText::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

AST · строки 278–281

```
280 Записывает в bRevertTextOnEscape значение MoveTemp(InRevertTextOnEscape)
```

<a id="sym-1558760"></a>

## SMultiLineEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 283 · function

```
void SMultiLineEditableText::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

AST · строки 283–286

```
285 Записывает в bClearKeyboardFocusOnCommit значение MoveTemp(InClearKeyboardFocusOnCommit)
```

<a id="sym-1558761"></a>

## SMultiLineEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 288 · function

```
void SMultiLineEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Передаёт управление SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy с аргументами InFontFacesLoadingPaintPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1558762"></a>

## SMultiLineEditableText::OnHScrollBarMoved

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 293 · function

```
void SMultiLineEditableText::OnHScrollBarMoved(const float InScrollOffsetFraction)
```

AST · строки 293–297

```
295 Вызывает SlateEditableTextLayout.SetHorizontalScrollFraction(InScrollOffsetFraction)
296 Вызывает OnHScrollBarUserScrolled.ExecuteIfBound(InScrollOffsetFraction)
```

<a id="sym-1558763"></a>

## SMultiLineEditableText::OnVScrollBarMoved

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 299 · function

```
void SMultiLineEditableText::OnVScrollBarMoved(const float InScrollOffsetFraction)
```

AST · строки 299–303

```
301 Вызывает SlateEditableTextLayout.SetVerticalScrollFraction(InScrollOffsetFraction)
302 Вызывает OnVScrollBarUserScrolled.ExecuteIfBound(InScrollOffsetFraction)
```

<a id="sym-1558764"></a>

## SMultiLineEditableText::IsWidgetConstructed

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 305 · function

```
bool SMultiLineEditableText::IsWidgetConstructed() const
```

Возвращает результат IsConstructed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает IsConstructed()
```

<a id="sym-1558765"></a>

## SMultiLineEditableText::IsTextReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 310 · function

```
bool SMultiLineEditableText::IsTextReadOnly() const
```

Возвращает результат SlateEditableTextLayout.GetIsReadOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает SlateEditableTextLayout.GetIsReadOnly()
```

<a id="sym-1558766"></a>

## SMultiLineEditableText::IsTextPassword

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 315 · function

```
bool SMultiLineEditableText::IsTextPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–318

```
317 Возвращает false
```

<a id="sym-1558767"></a>

## SMultiLineEditableText::IsMultiLineTextEdit

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 320 · function

```
bool SMultiLineEditableText::IsMultiLineTextEdit() const
```

Возвращает результат bAllowMultiLine.Get с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает bAllowMultiLine.Get(true)
```

<a id="sym-1558768"></a>

## SMultiLineEditableText::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 325 · function

```
bool SMultiLineEditableText::IsIntegratedKeyboardEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–328

```
327 Возвращает false
```

<a id="sym-1558769"></a>

## SMultiLineEditableText::ShouldJumpCursorToEndWhenFocused

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 330 · function

```
bool SMultiLineEditableText::ShouldJumpCursorToEndWhenFocused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–333

```
332 Возвращает false
```

<a id="sym-1558770"></a>

## SMultiLineEditableText::ShouldSelectAllTextWhenFocused

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 335 · function

```
bool SMultiLineEditableText::ShouldSelectAllTextWhenFocused() const
```

Возвращает результат bSelectAllTextWhenFocused.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает bSelectAllTextWhenFocused.Get(false)
```

<a id="sym-1558771"></a>

## SMultiLineEditableText::ShouldClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 340 · function

```
bool SMultiLineEditableText::ShouldClearTextSelectionOnFocusLoss() const
```

Возвращает результат bClearTextSelectionOnFocusLoss.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает bClearTextSelectionOnFocusLoss.Get(false)
```

<a id="sym-1558772"></a>

## SMultiLineEditableText::ShouldRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 345 · function

```
bool SMultiLineEditableText::ShouldRevertTextOnEscape() const
```

Возвращает результат bRevertTextOnEscape.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает bRevertTextOnEscape.Get(false)
```

<a id="sym-1558773"></a>

## SMultiLineEditableText::ShouldClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 350 · function

```
bool SMultiLineEditableText::ShouldClearKeyboardFocusOnCommit() const
```

Возвращает результат bClearKeyboardFocusOnCommit.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает bClearKeyboardFocusOnCommit.Get(false)
```

<a id="sym-1558774"></a>

## SMultiLineEditableText::ShouldSelectAllTextOnCommit

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 355 · function

```
bool SMultiLineEditableText::ShouldSelectAllTextOnCommit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–358

```
357 Возвращает false
```

<a id="sym-1558775"></a>

## SMultiLineEditableText::ShouldSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 360 · function

```
bool SMultiLineEditableText::ShouldSelectWordOnMouseDoubleClick() const
```

Возвращает результат bSelectWordOnMouseDoubleClick.Get с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает bSelectWordOnMouseDoubleClick.Get(true)
```

<a id="sym-1558776"></a>

## SMultiLineEditableText::CanInsertCarriageReturn

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 365 · function

```
bool SMultiLineEditableText::CanInsertCarriageReturn() const
```

AST · строки 365–368

```
367 Возвращает FSlateApplication::Get().GetModifierKeys().AreModifersDown(ModiferKeyForNewLine)
```

<a id="sym-1558777"></a>

## SMultiLineEditableText::CanTypeCharacter

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 370 · function

```
bool SMultiLineEditableText::CanTypeCharacter(const TCHAR InChar) const
```

AST · строки 370–378

```
372 Если (OnIsTypedCharValid.IsBound())
374   Возвращает OnIsTypedCharValid.Execute(InChar)
377 Возвращает InChar != TEXT('\t')
```

<a id="sym-1558778"></a>

## SMultiLineEditableText::EnsureActiveTick

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 380 · function

```
void SMultiLineEditableText::EnsureActiveTick()
```

AST · строки 380–397

```
382 Объявляет — TSharedPtr<FActiveTimerHandle> ActiveTickTimerPin = ActiveTickTimer.Pin();
383 Если (ActiveTickTimerPin.IsValid())
385   Завершает вызов без значения
388 Объявляет — auto DoActiveTick = [this](double InCurrentTime, float InDeltaTime) -> EActiveTimerReturnType { // Continue if we still have focus, otherwise treat as a fire-and-forget Tick() request const bool bShouldAppearFocused = HasKeyboardFocus() || SlateEditableTextLayout.HasActiveContextMenu(); return (bShouldAppearFocused) ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop; };
395 Объявляет — const float TickPeriod = EditableTextDefs::BlinksPerSecond * 0.5f;
396 Записывает в ActiveTickTimer значение RegisterActiveTimer(TickPeriod, FWidgetActiveTimerDelegate::CreateLambda(DoActiveTick))
```

<a id="sym-1558779"></a>

## SMultiLineEditableText::EnsureActiveTick::__anon7c8bec5a0202

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 389 · function

```
EActiveTimerReturnType SMultiLineEditableText::EnsureActiveTick::__anon7c8bec5a0202(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 389–393

```
388 Захват лямбды — [this]
391 Объявляет — const bool bShouldAppearFocused = HasKeyboardFocus() || SlateEditableTextLayout.HasActiveContextMenu();
392 Возвращает (bShouldAppearFocused) ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1558780"></a>

## SMultiLineEditableText::GetVirtualKeyboardType

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 399 · function

```
EKeyboardType SMultiLineEditableText::GetVirtualKeyboardType() const
```

AST · строки 399–402

```
401 Возвращает Keyboard_Default
```

<a id="sym-1558781"></a>

## SMultiLineEditableText::GetVirtualKeyboardOptions

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 404 · function

```
FVirtualKeyboardOptions SMultiLineEditableText::GetVirtualKeyboardOptions() const
```

AST · строки 404–407

```
406 Возвращает VirtualKeyboardOptions
```

<a id="sym-1558782"></a>

## SMultiLineEditableText::GetVirtualKeyboardTrigger

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 409 · function

```
EVirtualKeyboardTrigger SMultiLineEditableText::GetVirtualKeyboardTrigger() const
```

Возвращает результат VirtualKeyboardTrigger.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает VirtualKeyboardTrigger.Get()
```

<a id="sym-1558783"></a>

## SMultiLineEditableText::GetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 414 · function

```
EVirtualKeyboardDismissAction SMultiLineEditableText::GetVirtualKeyboardDismissAction() const
```

Возвращает результат VirtualKeyboardDismissAction.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает VirtualKeyboardDismissAction.Get()
```

<a id="sym-1558784"></a>

## SMultiLineEditableText::GetSlateWidget

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 419 · function

```
TSharedRef<SWidget> SMultiLineEditableText::GetSlateWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает AsShared()
```

<a id="sym-1558785"></a>

## SMultiLineEditableText::GetSlateWidgetPtr

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 424 · function

```
TSharedPtr<SWidget> SMultiLineEditableText::GetSlateWidgetPtr()
```

AST · строки 424–431

```
426 Если (DoesSharedInstanceExist())
428   Возвращает AsShared()
430 Возвращает nullptr
```

<a id="sym-1558786"></a>

## SMultiLineEditableText::BuildContextMenuContent

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 433 · function

```
TSharedPtr<SWidget> SMultiLineEditableText::BuildContextMenuContent() const
```

AST · строки 433–446

```
435 Если (!bAllowContextMenu.Get())
437   Возвращает nullptr
440 Если (OnContextMenuOpening.IsBound())
442   Возвращает OnContextMenuOpening.Execute()
445 Возвращает SlateEditableTextLayout.BuildDefaultContextMenu(MenuExtender)
```

<a id="sym-1558787"></a>

## SMultiLineEditableText::OnBeginTextEdit

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 448 · function

```
void SMultiLineEditableText::OnBeginTextEdit(const FText & InText)
```

Передаёт управление OnBeginTextEditCallback.ExecuteIfBound с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает OnBeginTextEditCallback.ExecuteIfBound(InText)
```

<a id="sym-1558788"></a>

## SMultiLineEditableText::OnTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 453 · function

```
void SMultiLineEditableText::OnTextChanged(const FText & InText)
```

Передаёт управление OnTextChangedCallback.ExecuteIfBound с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает OnTextChangedCallback.ExecuteIfBound(InText)
```

<a id="sym-1558789"></a>

## SMultiLineEditableText::OnTextCommitted

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 458 · function

```
void SMultiLineEditableText::OnTextCommitted(const FText & InText,const ETextCommit::Type InTextAction)
```

Передаёт управление OnTextCommittedCallback.ExecuteIfBound с аргументами InText, InTextAction. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает OnTextCommittedCallback.ExecuteIfBound(InText, InTextAction)
```

<a id="sym-1558790"></a>

## SMultiLineEditableText::OnCursorMoved

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 463 · function

```
void SMultiLineEditableText::OnCursorMoved(const FTextLocation & InLocation)
```

AST · строки 463–467

```
465 Вызывает OnCursorMovedCallback.ExecuteIfBound(InLocation)
466 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558791"></a>

## SMultiLineEditableText::UpdateAndClampHorizontalScrollBar

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 469 · function

```
float SMultiLineEditableText::UpdateAndClampHorizontalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

AST · строки 469–494

```
471 Если (HScrollBar.IsValid())
475   Объявляет — const bool bAutoWrapEnabled = SlateEditableTextLayout.GetAutoWrapText();
477   Если (bAutoWrapEnabled)
479     Вызывает HScrollBar->SetUserVisibility(EVisibility::Collapsed)
481   Иначе
483     Вызывает HScrollBar->SetState(InViewOffset, InViewFraction)
484     Вызывает HScrollBar->SetUserVisibility(InVisibilityOverride)
485     Если (!HScrollBar->IsNeeded())
488       Возвращает 0.0f
493 Возвращает SlateEditableTextLayout.GetScrollOffset().X
```

<a id="sym-1558792"></a>

## SMultiLineEditableText::UpdateAndClampVerticalScrollBar

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 496 · function

```
float SMultiLineEditableText::UpdateAndClampVerticalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

AST · строки 496–510

```
498 Если (VScrollBar.IsValid())
500   Вызывает VScrollBar->SetState(InViewOffset, InViewFraction)
501   Вызывает VScrollBar->SetUserVisibility(InVisibilityOverride)
502   Если (!VScrollBar->IsNeeded())
505     Возвращает 0.0f
509 Возвращает SlateEditableTextLayout.GetScrollOffset().Y
```

<a id="sym-1558793"></a>

## SMultiLineEditableText::BeginEditTransaction

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 512 · function

```
void SMultiLineEditableText::BeginEditTransaction()
```

Передаёт управление SlateEditableTextLayout.BeginEditTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает SlateEditableTextLayout.BeginEditTransaction()
```

<a id="sym-1558794"></a>

## SMultiLineEditableText::EndEditTransaction

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 517 · function

```
void SMultiLineEditableText::EndEditTransaction()
```

Передаёт управление SlateEditableTextLayout.EndEditTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает SlateEditableTextLayout.EndEditTransaction()
```

<a id="sym-1558795"></a>

## SMultiLineEditableText::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 522 · function

```
FReply SMultiLineEditableText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 522–526

```
524 Вызывает SlateEditableTextLayout.HandleFocusReceived(InFocusEvent)
525 Возвращает FReply::Handled()
```

<a id="sym-1558796"></a>

## SMultiLineEditableText::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 528 · function

```
void SMultiLineEditableText::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 528–532

```
530 Записывает в bIsSoftwareCursor значение false
531 Вызывает SlateEditableTextLayout.HandleFocusLost(InFocusEvent)
```

<a id="sym-1558797"></a>

## SMultiLineEditableText::AnyTextSelected

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 534 · function

```
bool SMultiLineEditableText::AnyTextSelected() const
```

Возвращает результат SlateEditableTextLayout.AnyTextSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает SlateEditableTextLayout.AnyTextSelected()
```

<a id="sym-1558798"></a>

## SMultiLineEditableText::SelectAllText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 539 · function

```
void SMultiLineEditableText::SelectAllText()
```

Передаёт управление SlateEditableTextLayout.SelectAllText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает SlateEditableTextLayout.SelectAllText()
```

<a id="sym-1558799"></a>

## SMultiLineEditableText::SelectText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 544 · function

```
void SMultiLineEditableText::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

Передаёт управление SlateEditableTextLayout.SelectText с аргументами InSelectionStart, InCursorLocation. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает SlateEditableTextLayout.SelectText(InSelectionStart, InCursorLocation)
```

<a id="sym-1558800"></a>

## SMultiLineEditableText::ClearSelection

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 549 · function

```
void SMultiLineEditableText::ClearSelection()
```

Передаёт управление SlateEditableTextLayout.ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает SlateEditableTextLayout.ClearSelection()
```

<a id="sym-1558801"></a>

## SMultiLineEditableText::GetSelectedText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 554 · function

```
FText SMultiLineEditableText::GetSelectedText() const
```

Возвращает результат SlateEditableTextLayout.GetSelectedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает SlateEditableTextLayout.GetSelectedText()
```

<a id="sym-1558802"></a>

## SMultiLineEditableText::GetSelection

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 559 · function

```
FTextSelection SMultiLineEditableText::GetSelection() const
```

Возвращает результат SlateEditableTextLayout.GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает SlateEditableTextLayout.GetSelection()
```

<a id="sym-1558803"></a>

## SMultiLineEditableText::DeleteSelectedText

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 564 · function

```
void SMultiLineEditableText::DeleteSelectedText()
```

Передаёт управление SlateEditableTextLayout.DeleteSelectedText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает SlateEditableTextLayout.DeleteSelectedText()
```

<a id="sym-1558804"></a>

## SMultiLineEditableText::InsertTextAtCursor

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 569 · function

```
void SMultiLineEditableText::InsertTextAtCursor(const FText & InText)
```

AST · строки 569–572

```
571 Вызывает SlateEditableTextLayout.InsertTextAtCursor(InText.ToString())
```

<a id="sym-1558805"></a>

## SMultiLineEditableText::InsertTextAtCursor

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 574 · function

```
void SMultiLineEditableText::InsertTextAtCursor(const FString & InString)
```

Передаёт управление SlateEditableTextLayout.InsertTextAtCursor с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает SlateEditableTextLayout.InsertTextAtCursor(InString)
```

<a id="sym-1558806"></a>

## SMultiLineEditableText::InsertRunAtCursor

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 579 · function

```
void SMultiLineEditableText::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

AST · строки 579–582

```
581 Вызывает SlateEditableTextLayout.InsertRunAtCursor(MoveTemp(InRun))
```

<a id="sym-1558807"></a>

## SMultiLineEditableText::GoTo

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 584 · function

```
void SMultiLineEditableText::GoTo(const FTextLocation & NewLocation)
```

Передаёт управление SlateEditableTextLayout.GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает SlateEditableTextLayout.GoTo(NewLocation)
```

<a id="sym-1558808"></a>

## SMultiLineEditableText::GoTo

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 589 · function

```
void SMultiLineEditableText::GoTo(const ETextLocation NewLocation)
```

Передаёт управление SlateEditableTextLayout.GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает SlateEditableTextLayout.GoTo(NewLocation)
```

<a id="sym-1558809"></a>

## SMultiLineEditableText::ScrollTo

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 594 · function

```
void SMultiLineEditableText::ScrollTo(const FTextLocation & NewLocation)
```

Передаёт управление SlateEditableTextLayout.ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает SlateEditableTextLayout.ScrollTo(NewLocation)
```

<a id="sym-1558810"></a>

## SMultiLineEditableText::ScrollTo

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 599 · function

```
void SMultiLineEditableText::ScrollTo(const ETextLocation NewLocation)
```

Передаёт управление SlateEditableTextLayout.ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 599–602

```
601 Вызывает SlateEditableTextLayout.ScrollTo(NewLocation)
```

<a id="sym-1558811"></a>

## SMultiLineEditableText::ApplyToSelection

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 604 · function

```
void SMultiLineEditableText::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

Передаёт управление SlateEditableTextLayout.ApplyToSelection с аргументами InRunInfo, InStyle. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает SlateEditableTextLayout.ApplyToSelection(InRunInfo, InStyle)
```

<a id="sym-1558812"></a>

## SMultiLineEditableText::BeginSearch

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 609 · function

```
void SMultiLineEditableText::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase,const bool InReverse)
```

Передаёт управление SlateEditableTextLayout.BeginSearch с аргументами InSearchText, InSearchCase, InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает SlateEditableTextLayout.BeginSearch(InSearchText, InSearchCase, InReverse)
```

<a id="sym-1558813"></a>

## SMultiLineEditableText::AdvanceSearch

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 614 · function

```
void SMultiLineEditableText::AdvanceSearch(const bool InReverse)
```

Передаёт управление SlateEditableTextLayout.AdvanceSearch с аргументами InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает SlateEditableTextLayout.AdvanceSearch(InReverse)
```

<a id="sym-1558814"></a>

## SMultiLineEditableText::GetRunUnderCursor

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 619 · function

```
TSharedPtr<const IRun> SMultiLineEditableText::GetRunUnderCursor() const
```

Возвращает результат SlateEditableTextLayout.GetRunUnderCursor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает SlateEditableTextLayout.GetRunUnderCursor()
```

<a id="sym-1558815"></a>

## SMultiLineEditableText::GetSelectedRuns

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 624 · function

```
TArray<TSharedRef<const IRun>> SMultiLineEditableText::GetSelectedRuns() const
```

Возвращает результат SlateEditableTextLayout.GetSelectedRuns без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает SlateEditableTextLayout.GetSelectedRuns()
```

<a id="sym-1558816"></a>

## SMultiLineEditableText::GetCursorLocation

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 629 · function

```
FTextLocation SMultiLineEditableText::GetCursorLocation() const
```

Возвращает результат SlateEditableTextLayout.GetCursorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает SlateEditableTextLayout.GetCursorLocation()
```

<a id="sym-1558817"></a>

## SMultiLineEditableText::GetCharacterAt

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 634 · function

```
TCHAR SMultiLineEditableText::GetCharacterAt(const FTextLocation & Location) const
```

Возвращает результат SlateEditableTextLayout.GetCharacterAt с аргументами Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает SlateEditableTextLayout.GetCharacterAt(Location)
```

<a id="sym-1558818"></a>

## SMultiLineEditableText::GetHScrollBar

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 639 · function

```
TSharedPtr<const SScrollBar> SMultiLineEditableText::GetHScrollBar() const
```

AST · строки 639–642

```
641 Возвращает HScrollBar
```

<a id="sym-1558819"></a>

## SMultiLineEditableText::GetVScrollBar

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 644 · function

```
TSharedPtr<const SScrollBar> SMultiLineEditableText::GetVScrollBar() const
```

AST · строки 644–647

```
646 Возвращает VScrollBar
```

<a id="sym-1558820"></a>

## SMultiLineEditableText::Refresh

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 649 · function

```
void SMultiLineEditableText::Refresh()
```

Передаёт управление SlateEditableTextLayout.Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает SlateEditableTextLayout.Refresh()
```

<a id="sym-1558821"></a>

## SMultiLineEditableText::ForceScroll

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 654 · function

```
void SMultiLineEditableText::ForceScroll(int32 UserIndex,float ScrollAxisMagnitude)
```

AST · строки 654–661

```
656 Объявляет — const FGeometry& CachedGeom = GetCachedGeometry();
657 Объявляет — FVector2f ScrollPos = (CachedGeom.LocalToAbsolute(FVector2f::ZeroVector) + CachedGeom.LocalToAbsolute(CachedGeom.GetLocalSize())) * 0.5f;
658 Объявляет — TSet<FKey> PressedKeys;
660 Вызывает OnMouseWheel(CachedGeom, FPointerEvent(UserIndex, 0, ScrollPos, ScrollPos, PressedKeys, EKeys::Invalid, ScrollAxisMagnitude, FModifierKeysState()))
```

<a id="sym-1558822"></a>

## SMultiLineEditableText::SynchronizeTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 663 · function

```
void SMultiLineEditableText::SynchronizeTextStyle()
```

AST · строки 663–685

```
666 Объявляет — bool bTextStyleChanged = false;
667 Объявляет — FTextBlockStyle NewTextStyle = SlateEditableTextLayout.GetTextStyle();
670 Если (bIsFontAttrSet)
672   Объявляет — const FSlateFontInfo& NewFontInfo = FontAttribute.Get();
673   Если (!NewTextStyle.Font.IsIdenticalTo(NewFontInfo))
675     Записывает в NewTextStyle.Font значение NewFontInfo
676     Записывает в bTextStyleChanged значение true
680 Если (bTextStyleChanged)
682   Вызывает SlateEditableTextLayout.SetTextStyle(NewTextStyle)
683   Вызывает SlateEditableTextLayout.ForceRefreshTextLayout(SlateEditableTextLayout.GetEditableText())
```

<a id="sym-1558823"></a>

## SMultiLineEditableText::Tick

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 687 · function

```
void SMultiLineEditableText::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SlateEditableTextLayout.Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает SlateEditableTextLayout.Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1558824"></a>

## SMultiLineEditableText::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 692 · function

```
int32 SMultiLineEditableText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 692–724

```
694 Объявляет — const FTextBlockStyle& EditableTextStyle = SlateEditableTextLayout.GetTextStyle();
695 Объявляет — const FLinearColor ForegroundColor = EditableTextStyle.ColorAndOpacity.GetColor(InWidgetStyle);
697 Объявляет — FWidgetStyle TextWidgetStyle = FWidgetStyle(InWidgetStyle) .SetForegroundColor(ForegroundColor);
700 Объявляет — const bool bAutoWrap = SlateEditableTextLayout.GetAutoWrapText();
701 Если (bAutoWrap && SlateEditableTextLayout.GetComputedWrappingWidth() == 0)
703   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Slate_AutoWrapRecompute)
704   Вызывает const_cast<FSlateEditableTextLayout&>(SlateEditableTextLayout).SetCachedSize(AllottedGeometry)
705   Вызывает const_cast<SMultiLineEditableText*>(this)->CacheDesiredSize(GetPrepassLayoutScaleMultiplier())
708 Записывает в LayerId значение SlateEditableTextLayout.OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, TextWidgetStyle, ShouldBeEnabled(bParentEnabled))
710 Если (bIsSoftwareCursor)
712   Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab"));
713   Объявляет — const FVector2f CursorSize = Brush->ImageSize / AllottedGeometry.Scale;
715   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(CursorSize, FSlateLayoutTransform(SoftwareCursorPosition - (CursorSize *.5f))), Brush )
723 Возвращает LayerId
```

<a id="sym-1558825"></a>

## SMultiLineEditableText::CacheDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 726 · function

```
void SMultiLineEditableText::CacheDesiredSize(float LayoutScaleMultiplier)
```

AST · строки 726–731

```
728 Вызывает SynchronizeTextStyle()
729 Вызывает SlateEditableTextLayout.CacheDesiredSize(LayoutScaleMultiplier)
730 Вызывает SWidget::CacheDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1558826"></a>

## SMultiLineEditableText::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 733 · function

```
FVector2D SMultiLineEditableText::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат SlateEditableTextLayout.ComputeDesiredSize с аргументами LayoutScaleMultiplier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает SlateEditableTextLayout.ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1558827"></a>

## SMultiLineEditableText::GetChildren

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 738 · function

```
FChildren * SMultiLineEditableText::GetChildren()
```

Возвращает результат SlateEditableTextLayout.GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает SlateEditableTextLayout.GetChildren()
```

<a id="sym-1558828"></a>

## SMultiLineEditableText::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 743 · function

```
void SMultiLineEditableText::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление SlateEditableTextLayout.OnArrangeChildren с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает SlateEditableTextLayout.OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1558829"></a>

## SMultiLineEditableText::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 748 · function

```
bool SMultiLineEditableText::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 748–751

```
750 Возвращает true
```

<a id="sym-1558830"></a>

## SMultiLineEditableText::OnKeyChar

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 753 · function

```
FReply SMultiLineEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 753–769

```
755 Объявляет — FReply Reply = FReply::Unhandled();
758 Если (OnKeyCharHandler.IsBound())
760   Записывает в Reply значение OnKeyCharHandler.Execute(MyGeometry, InCharacterEvent)
763 Если (!Reply.IsEventHandled())
765   Записывает в Reply значение SlateEditableTextLayout.HandleKeyChar(InCharacterEvent)
768 Возвращает Reply
```

<a id="sym-1558831"></a>

## SMultiLineEditableText::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 771 · function

```
FReply SMultiLineEditableText::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 771–787

```
773 Объявляет — FReply Reply = FReply::Unhandled();
776 Если (OnKeyDownHandler.IsBound())
778   Записывает в Reply значение OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
781 Если (!Reply.IsEventHandled())
783   Записывает в Reply значение SlateEditableTextLayout.HandleKeyDown(InKeyEvent)
786 Возвращает Reply
```

<a id="sym-1558832"></a>

## SMultiLineEditableText::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 789 · function

```
FReply SMultiLineEditableText::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат SlateEditableTextLayout.HandleKeyUp с аргументами InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает SlateEditableTextLayout.HandleKeyUp(InKeyEvent)
```

<a id="sym-1558833"></a>

## SMultiLineEditableText::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 794 · function

```
FReply SMultiLineEditableText::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 794–802

```
796 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
798   Записывает в AmountScrolledWhileRightMouseDown значение 0.0f
801 Возвращает SlateEditableTextLayout.HandleMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1558834"></a>

## SMultiLineEditableText::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 804 · function

```
FReply SMultiLineEditableText::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 804–821

```
806 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
808   Объявляет — bool bWasRightClickScrolling = IsRightClickScrolling();
809   Записывает в AmountScrolledWhileRightMouseDown значение 0.0f
811   Если (bWasRightClickScrolling)
813     Записывает в bIsSoftwareCursor значение false
814     Объявляет — const FVector2f CursorPosition = MyGeometry.LocalToAbsolute(SoftwareCursorPosition);
815     Объявляет — const FIntPoint OriginalMousePos(CursorPosition.X, CursorPosition.Y);
816     Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(OriginalMousePos)
820 Возвращает SlateEditableTextLayout.HandleMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1558835"></a>

## SMultiLineEditableText::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 823 · function

```
FReply SMultiLineEditableText::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 823–860

```
825 Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
827   Объявляет — const float ScrollByAmount = MouseEvent.GetCursorDelta().Y / MyGeometry.Scale;
831   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs(ScrollByAmount)
833   Если (IsRightClickScrolling())
835     Объявляет — const FVector2f PreviousScrollOffset = SlateEditableTextLayout.GetScrollOffset();
837     Объявляет — FVector2f NewScrollOffset = PreviousScrollOffset;
838     Обновляет NewScrollOffset.Y операцией -= с ScrollByAmount
839     Вызывает SlateEditableTextLayout.SetScrollOffset(NewScrollOffset, MyGeometry)
841     Если (!bIsSoftwareCursor)
843       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
844       Записывает в bIsSoftwareCursor значение true
847     Если (PreviousScrollOffset.Y != NewScrollOffset.Y)
849       Объявляет — const float ScrollMax = SlateEditableTextLayout.GetSize().Y - MyGeometry.GetLocalSize().Y;
850       Объявляет — const float ScrollbarOffset = (ScrollMax != 0.0f) ? NewScrollOffset.Y / ScrollMax : 0.0f;
851       Вызывает OnVScrollBarUserScrolled.ExecuteIfBound(ScrollbarOffset)
852       Обновляет SoftwareCursorPosition.Y операцией += с (PreviousScrollOffset.Y - NewScrollOffset.Y)
855     Возвращает FReply::Handled().UseHighPrecisionMouseMovement(AsShared())
859 Возвращает SlateEditableTextLayout.HandleMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1558836"></a>

## SMultiLineEditableText::OnMouseWheel

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 862 · function

```
FReply SMultiLineEditableText::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 862–884

```
864 Если (VScrollBar.IsValid() && VScrollBar->IsNeeded())
866   Объявляет — const float ScrollAmount = -MouseEvent.GetWheelDelta() * GetGlobalScrollAmount();
868   Объявляет — const FVector2f PreviousScrollOffset = SlateEditableTextLayout.GetScrollOffset();
870   Объявляет — FVector2f NewScrollOffset = PreviousScrollOffset;
871   Обновляет NewScrollOffset.Y операцией += с ScrollAmount
872   Вызывает SlateEditableTextLayout.SetScrollOffset(NewScrollOffset, MyGeometry)
874   Если (PreviousScrollOffset.Y != NewScrollOffset.Y)
876     Объявляет — const float ScrollMax = SlateEditableTextLayout.GetSize().Y - MyGeometry.GetLocalSize().Y;
877     Объявляет — const float ScrollbarOffset = (ScrollMax != 0.0f) ? NewScrollOffset.Y / ScrollMax : 0.0f;
878     Вызывает OnVScrollBarUserScrolled.ExecuteIfBound(ScrollbarOffset)
879     Возвращает FReply::Handled()
883 Возвращает FReply::Unhandled()
```

<a id="sym-1558837"></a>

## SMultiLineEditableText::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 886 · function

```
FReply SMultiLineEditableText::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SlateEditableTextLayout.HandleMouseButtonDoubleClick с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает SlateEditableTextLayout.HandleMouseButtonDoubleClick(MyGeometry, MouseEvent)
```

<a id="sym-1558838"></a>

## SMultiLineEditableText::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 891 · function

```
FCursorReply SMultiLineEditableText::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 891–901

```
893 Если (IsRightClickScrolling() && CursorEvent.IsMouseButtonDown(EKeys::RightMouseButton))
895   Возвращает FCursorReply::Cursor(EMouseCursor::None)
897 Иначе
899   Возвращает FCursorReply::Cursor(EMouseCursor::TextEditBeam)
```

<a id="sym-1558839"></a>

## SMultiLineEditableText::IsInteractable

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 903 · function

```
bool SMultiLineEditableText::IsInteractable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает IsEnabled()
```

<a id="sym-1558840"></a>

## SMultiLineEditableText::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 908 · function

```
bool SMultiLineEditableText::ComputeVolatility() const
```

AST · строки 908–912

```
910 Возвращает SWidget::ComputeVolatility() || SlateEditableTextLayout.ComputeVolatility()
```

<a id="sym-1558841"></a>

## SMultiLineEditableText::IsRightClickScrolling

Source/Runtime/Slate/Private/Widgets/Text/SMultiLineEditableText.cpp, строка 914 · function

```
bool SMultiLineEditableText::IsRightClickScrolling() const
```

AST · строки 914–917

```
916 Возвращает AmountScrolledWhileRightMouseDown >= FSlateApplication::Get().GetDragTriggerDistance() && VScrollBar.IsValid() && VScrollBar->IsNeeded()
```

<a id="sym-1558842"></a>

## SRichTextBlock::SRichTextBlock

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 12 · function

```
SRichTextBlock::SRichTextBlock()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1558843"></a>

## SRichTextBlock::~SRichTextBlock

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 16 · function

```
SRichTextBlock::~SRichTextBlock()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1558844"></a>

## SRichTextBlock::Construct

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 21 · function

```
void SRichTextBlock::Construct(const FArguments & InArgs)
```

AST · строки 21–66

```
23 Записывает в BoundText значение InArgs._Text
24 Записывает в HighlightText значение InArgs._HighlightText
26 Записывает в TextStyle значение *InArgs._TextStyle
27 Записывает в WrapTextAt значение InArgs._WrapTextAt
28 Записывает в AutoWrapText значение InArgs._AutoWrapText
29 Записывает в WrappingPolicy значение InArgs._WrappingPolicy
30 Записывает в TransformPolicy значение InArgs._TransformPolicy
31 Записывает в Margin значение InArgs._Margin
32 Записывает в LineHeightPercentage значение InArgs._LineHeightPercentage
33 Записывает в ApplyLineHeightToBottomLine значение InArgs._ApplyLineHeightToBottomLine
34 Записывает в Justification значение InArgs._Justification
35 Записывает в MinDesiredWidth значение InArgs._MinDesiredWidth
38 Объявляет — TSharedPtr<IRichTextMarkupParser> Parser = InArgs._Parser;
39 Если ( !Parser.IsValid() )
41   Записывает в Parser значение FDefaultRichTextMarkupParser::GetStaticInstance()
44 Записывает в Marshaller значение InArgs._Marshaller
45 Если (!Marshaller.IsValid())
47   Записывает в Marshaller значение FRichTextLayoutMarshaller::Create(Parser, nullptr, InArgs._Decorators, InArgs._DecoratorStyleSet)
50 Перебор — for (const TSharedRef< ITextDecorator >& Decorator : InArgs.InlineDecorators)
52   Вызывает Marshaller->AppendInlineDecorator(Decorator)
55 Записывает в TextLayoutCache значение MakeUnique<FSlateTextBlockLayout>(this, TextStyle, InArgs._TextShapingMethod, InArgs._TextFlowDirection, InArgs._CreateSlateTextLayout, Marshaller.ToSharedRef(), nullptr)
56 Вызывает TextLayoutCache->SetDebugSourceInfo(TAttribute<FString>::Create(TAttribute<FString>::FGetter::CreateLambda([this]{ return FReflectionMetaData::GetWidgetDebugInfo(this); })))
57 Вызывает TextLayoutCache->SetTextOverflowPolicy(InArgs._OverflowPolicy.IsSet() ? InArgs._OverflowPolicy : TextStyle.OverflowPolicy)
58 Вызывает TextLayoutCache->SetFontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy)
59 Если (InArgs._OnAllFontFacesFinishLoading.IsBound())
61   Вызывает TextLayoutCache->SetOnAllFontFacesFinishLoading(InArgs._OnAllFontFacesFinishLoading)
65 Вызывает SetCanTick(false)
```

<a id="sym-1558845"></a>

## SRichTextBlock::Construct::__anon8065883e0102

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 56 · function

```
SRichTextBlock::Construct::__anon8065883e0102
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Возвращает FReflectionMetaData::GetWidgetDebugInfo(this)
```

<a id="sym-1558846"></a>

## SRichTextBlock::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 68 · function

```
int32 SRichTextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 68–90

```
70 Объявляет — const FVector2D LastDesiredSize = TextLayoutCache->GetDesiredSize();
72 Объявляет — const FGeometry TextBlockScaledGeometry = AllottedGeometry.MakeChild(AllottedGeometry.GetLocalSize() / TextBlockScale, FSlateLayoutTransform(TextBlockScale));
75 Записывает в LayerId значение TextLayoutCache->OnPaint(Args, TextBlockScaledGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
77 Объявляет — const FVector2D NewDesiredSize = TextLayoutCache->GetDesiredSize();
82 Объявляет — bool bCanWrap = WrapTextAt.Get() > 0 || AutoWrapText.Get();
84 Если (bCanWrap && !NewDesiredSize.Equals(LastDesiredSize))
86   Вызывает const_cast<SRichTextBlock*>(this)->Invalidate(EInvalidateWidget::Layout)
89 Возвращает LayerId
```

<a id="sym-1558847"></a>

## SRichTextBlock::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 92 · function

```
FVector2D SRichTextBlock::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 92–100

```
95 Объявляет — const FVector2D TextSize = TextLayoutCache->ComputeDesiredSize( FSlateTextBlockLayout::FWidgetDesiredSizeArgs(BoundText.Get(), HighlightText.Get(), WrapTextAt.Get(), AutoWrapText.Get(), WrappingPolicy.Get(), TransformPolicy.Get(), Margin.Get(), LineHeightPercentage.Get(), ApplyLineHeightToBottomLine.Get(), Justification.Get()), LayoutScaleMultiplier * TextBlockScale, TextStyle) * TextBlockScale;
99 Возвращает FVector2D(FMath::Max(TextSize.X, MinDesiredWidth.Get()), TextSize.Y)
```

<a id="sym-1558848"></a>

## SRichTextBlock::GetChildren

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 102 · function

```
FChildren * SRichTextBlock::GetChildren()
```

Возвращает результат TextLayoutCache->GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TextLayoutCache->GetChildren()
```

<a id="sym-1558849"></a>

## SRichTextBlock::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 107 · function

```
void SRichTextBlock::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 107–112

```
109 Объявляет — const FGeometry TextBlockScaledGeometry = AllottedGeometry.MakeChild(AllottedGeometry.GetLocalSize() / TextBlockScale, FSlateLayoutTransform(TextBlockScale));
111 Вызывает TextLayoutCache->ArrangeChildren(TextBlockScaledGeometry, ArrangedChildren)
```

<a id="sym-1558850"></a>

## SRichTextBlock::SetText

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 114 · function

```
void SRichTextBlock::SetText(const TAttribute<FText> & InTextAttr)
```

AST · строки 114–123

```
116 Если (!BoundText.IsBound() && !InTextAttr.IsBound() && InTextAttr.Get().IdenticalTo(BoundText.Get(), ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
118   Завершает вызов без значения
121 Записывает в BoundText значение InTextAttr
122 Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility | EInvalidateWidgetReason::Prepass)
```

<a id="sym-1558851"></a>

## SRichTextBlock::SetHighlightText

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 125 · function

```
void SRichTextBlock::SetHighlightText(const TAttribute<FText> & InHighlightText)
```

AST · строки 125–134

```
127 Если (!HighlightText.IsBound() && !InHighlightText.IsBound() && InHighlightText.Get().IdenticalTo(HighlightText.Get(), ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
129   Завершает вызов без значения
132 Записывает в HighlightText значение InHighlightText
133 Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
```

<a id="sym-1558852"></a>

## SRichTextBlock::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 136 · function

```
void SRichTextBlock::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

AST · строки 136–140

```
138 Вызывает TextLayoutCache->SetTextShapingMethod(InTextShapingMethod)
139 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558853"></a>

## SRichTextBlock::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 142 · function

```
void SRichTextBlock::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

AST · строки 142–146

```
144 Вызывает TextLayoutCache->SetTextFlowDirection(InTextFlowDirection)
145 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558854"></a>

## SRichTextBlock::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 148 · function

```
void SRichTextBlock::SetWrapTextAt(const TAttribute<float> & InWrapTextAt)
```

Передаёт управление SetAttribute с аргументами WrapTextAt, InWrapTextAt, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает SetAttribute(WrapTextAt, InWrapTextAt, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558855"></a>

## SRichTextBlock::SetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 153 · function

```
void SRichTextBlock::SetAutoWrapText(const TAttribute<bool> & InAutoWrapText)
```

Передаёт управление SetAttribute с аргументами AutoWrapText, InAutoWrapText, EInvalidateWidgetReason::Prepass. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает SetAttribute(AutoWrapText, InAutoWrapText, EInvalidateWidgetReason::Prepass)
```

<a id="sym-1558856"></a>

## SRichTextBlock::SetWrappingPolicy

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 158 · function

```
void SRichTextBlock::SetWrappingPolicy(const TAttribute<ETextWrappingPolicy> & InWrappingPolicy)
```

Передаёт управление SetAttribute с аргументами WrappingPolicy, InWrappingPolicy, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает SetAttribute(WrappingPolicy, InWrappingPolicy, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558857"></a>

## SRichTextBlock::SetTransformPolicy

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 163 · function

```
void SRichTextBlock::SetTransformPolicy(const TAttribute<ETextTransformPolicy> & InTransformPolicy)
```

Передаёт управление SetAttribute с аргументами TransformPolicy, InTransformPolicy, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает SetAttribute(TransformPolicy, InTransformPolicy, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558858"></a>

## SRichTextBlock::SetLineHeightPercentage

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 168 · function

```
void SRichTextBlock::SetLineHeightPercentage(const TAttribute<float> & InLineHeightPercentage)
```

Передаёт управление SetAttribute с аргументами LineHeightPercentage, InLineHeightPercentage, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает SetAttribute(LineHeightPercentage, InLineHeightPercentage, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558859"></a>

## SRichTextBlock::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 173 · function

```
void SRichTextBlock::SetApplyLineHeightToBottomLine(const TAttribute<bool> & InApplyLineHeightToBottomLine)
```

Передаёт управление SetAttribute с аргументами ApplyLineHeightToBottomLine, InApplyLineHeightToBottomLine, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает SetAttribute(ApplyLineHeightToBottomLine, InApplyLineHeightToBottomLine, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558860"></a>

## SRichTextBlock::SetMargin

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 178 · function

```
void SRichTextBlock::SetMargin(const TAttribute<FMargin> & InMargin)
```

Передаёт управление SetAttribute с аргументами Margin, InMargin, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает SetAttribute(Margin, InMargin, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558861"></a>

## SRichTextBlock::SetJustification

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 183 · function

```
void SRichTextBlock::SetJustification(const TAttribute<ETextJustify::Type> & InJustification)
```

Передаёт управление SetAttribute с аргументами Justification, InJustification, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает SetAttribute(Justification, InJustification, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558862"></a>

## SRichTextBlock::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 188 · function

```
void SRichTextBlock::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 188–192

```
190 Записывает в TextStyle значение InTextStyle
191 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558863"></a>

## SRichTextBlock::SetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 194 · function

```
void SRichTextBlock::SetMinDesiredWidth(const TAttribute<float> & InMinDesiredWidth)
```

Передаёт управление SetAttribute с аргументами MinDesiredWidth, InMinDesiredWidth, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает SetAttribute(MinDesiredWidth, InMinDesiredWidth, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558864"></a>

## SRichTextBlock::SetDecoratorStyleSet

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 199 · function

```
void SRichTextBlock::SetDecoratorStyleSet(const ISlateStyle * NewDecoratorStyleSet)
```

AST · строки 199–206

```
201 Если (Marshaller.IsValid())
203   Вызывает Marshaller->SetDecoratorStyleSet(NewDecoratorStyleSet)
204   Вызывает Refresh()
```

<a id="sym-1558865"></a>

## SRichTextBlock::SetDecorators

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 208 · function

```
void SRichTextBlock::SetDecorators(TArrayView<TSharedRef<ITextDecorator>> InDecorators)
```

AST · строки 208–215

```
210 Если (Marshaller.IsValid())
212   Вызывает Marshaller->SetDecorators(InDecorators)
213   Вызывает Refresh()
```

<a id="sym-1558866"></a>

## SRichTextBlock::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 217 · function

```
void SRichTextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

AST · строки 217–221

```
219 Вызывает TextLayoutCache->SetTextOverflowPolicy(InOverflowPolicy)
220 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558867"></a>

## SRichTextBlock::SetTextBlockScale

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 223 · function

```
void SRichTextBlock::SetTextBlockScale(const float NewTextBlockScale)
```

AST · строки 223–230

```
225 Если (TextBlockScale != NewTextBlockScale)
227   Записывает в TextBlockScale значение NewTextBlockScale
228   Вызывает Invalidate(EInvalidateWidget::Prepass)
```

<a id="sym-1558868"></a>

## SRichTextBlock::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 232 · function

```
void SRichTextBlock::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 232–238

```
234 Если (TextLayoutCache)
236   Вызывает TextLayoutCache->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1558869"></a>

## SRichTextBlock::Refresh

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 240 · function

```
void SRichTextBlock::Refresh()
```

AST · строки 240–244

```
242 Вызывает TextLayoutCache->DirtyContent()
243 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558870"></a>

## SRichTextBlock::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Text/SRichTextBlock.cpp, строка 246 · function

```
bool SRichTextBlock::ComputeVolatility() const
```

AST · строки 246–259

```
248 Возвращает SWidget::ComputeVolatility() || BoundText.IsBound() || HighlightText.IsBound() || WrapTextAt.IsBound() || AutoWrapText.IsBound() || WrappingPolicy.IsBound() || TransformPolicy.IsBound() || Margin.IsBound() || Justification.IsBound() || LineHeightPercentage.IsBound() || MinDesiredWidth.IsBound()
```

<a id="sym-1558871"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 19 · function

```
SLATE_IMPLEMENT_WIDGET(STextBlock)
```

Границы Ctags · строки 19–82

```
23 Операция — struct FInvalidation { static EInvalidateWidgetReason GetInvalidationNoneIfSimpleTextMode(const SWidget& OwningWidget) { return static_cast<const STextBlock&>(OwningWidget).bSimpleTextMode ? EInvalidateWidgetReason::None : EInvalidateWidgetReason::Layout; } static EInvalidateWidgetReason GetInvalidationPaintIfSimpleTextMode(const SWidget& OwningWidget) { return static_cast<const STextBlock&>(OwningWidget).bSimpleTextMode ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::Layout; } static void UpdateTextStyle(SWidget& OwningWidget) { // see ComputeDesiredSize. We call UpdateTextStyle when the style changes. static_cast<STextBlock&>(OwningWidget).bTextLayoutUpdateTextStyle = true; } static void UpdateDesiredSize(SWidget& OwningWidget) { // We call ComputeDesiredSize when the text changes. static_cast<STextBlock&>(OwningWidget).bTextLayoutUpdateDesiredSize = true; } }
47 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BoundText, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
49 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Font, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
51 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, StrikeBrush, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
53 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ColorAndOpacity, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
55 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShadowOffset, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
57 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShadowColorAndOpacity, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
59 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HighlightColor, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
61 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HighlightShape, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateTextStyle))
63 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HighlightText, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
65 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, WrapTextAt, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
67 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, AutoWrapText, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
69 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, WrappingPolicy, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
71 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, TransformPolicy, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
73 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Margin, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
75 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Justification, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
77 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, LineHeightPercentage, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
79 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ApplyLineHeightToBottomLine, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateDesiredSize))
81 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredWidth, EInvalidateWidgetReason::Layout)
```

<a id="sym-1558872"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::GetInvalidationNoneIfSimpleTextMode

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 25 · function

```
EInvalidateWidgetReason SLATE_IMPLEMENT_WIDGET::FInvalidation::GetInvalidationNoneIfSimpleTextMode(const SWidget & OwningWidget)
```

AST · строки 25–28

```
27 Возвращает static_cast<const STextBlock&>(OwningWidget).bSimpleTextMode ? EInvalidateWidgetReason::None : EInvalidateWidgetReason::Layout
```

<a id="sym-1558873"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::GetInvalidationPaintIfSimpleTextMode

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 29 · function

```
EInvalidateWidgetReason SLATE_IMPLEMENT_WIDGET::FInvalidation::GetInvalidationPaintIfSimpleTextMode(const SWidget & OwningWidget)
```

AST · строки 29–32

```
31 Возвращает static_cast<const STextBlock&>(OwningWidget).bSimpleTextMode ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::Layout
```

<a id="sym-1558874"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateTextStyle

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 34 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateTextStyle(SWidget & OwningWidget)
```

AST · строки 34–38

```
37 Записывает в static_cast<STextBlock&>(OwningWidget).bTextLayoutUpdateTextStyle значение true
```

<a id="sym-1558875"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 40 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateDesiredSize(SWidget & OwningWidget)
```

AST · строки 40–44

```
43 Записывает в static_cast<STextBlock&>(OwningWidget).bTextLayoutUpdateDesiredSize значение true
```

<a id="sym-1558876"></a>

## STextBlock::STextBlock

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 84 · function

```
STextBlock::STextBlock()
```

AST · строки 84–115

```
85 Инициализирует — : BoundText(*this) , Font(*this) , StrikeBrush(*this) , ColorAndOpacity(*this) , ShadowOffset(*this, FVector2D::ZeroVector) , ShadowColorAndOpacity(*this, FLinearColor(ForceInit)) , HighlightColor(*this, FLinearColor(ForceInit)) , HighlightShape(*this) , HighlightText(*this) , WrapTextAt(*this, 0.0f) , AutoWrapText(*this, false) , WrappingPolicy(*this, ETextWrappingPolicy::DefaultWrapping) , TransformPolicy(*this) , Margin(*this) , Justification(*this) , LineHeightPercentage(*this, 1.0f) , ApplyLineHeightToBottomLine(*this, true) , MinDesiredWidth(*this, 0.0f) , Union_Flags(0) , bSimpleTextMode(false)
106 Вызывает SetCanTick(false)
107 Записывает в bCanSupportFocus значение false
108 Записывает в bTextLayoutUpdateTextStyle значение true
109 Записывает в bTextLayoutUpdateDesiredSize значение true
111 Ветка препроцессора — #if WITH_ACCESSIBILITY
112   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
113   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1558877"></a>

## STextBlock::~STextBlock

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 117 · function

```
STextBlock::~STextBlock()
```

AST · строки 117–120

```
118 Пустое тело функции.
```

<a id="sym-1558878"></a>

## STextBlock::Construct

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 122 · function

```
void STextBlock::Construct(const FArguments & InArgs)
```

AST · строки 122–168

```
124 Записывает в TextStyle значение *InArgs._TextStyle
126 Вызывает SetHighlightText(InArgs._HighlightText)
127 Вызывает SetWrapTextAt(InArgs._WrapTextAt)
128 Вызывает SetAutoWrapText(InArgs._AutoWrapText)
129 Вызывает SetWrappingPolicy(InArgs._WrappingPolicy)
131 Вызывает SetTransformPolicy(InArgs._TransformPolicy)
133 Вызывает SetMargin(InArgs._Margin)
134 Вызывает SetLineHeightPercentage(InArgs._LineHeightPercentage)
135 Вызывает SetApplyLineHeightToBottomLine(InArgs._ApplyLineHeightToBottomLine)
136 Вызывает SetJustification(InArgs._Justification)
137 Вызывает SetMinDesiredWidth(InArgs._MinDesiredWidth)
139 Вызывает SetFont(InArgs._Font)
140 Вызывает SetStrikeBrush(InArgs._StrikeBrush)
141 Вызывает SetColorAndOpacity(InArgs._ColorAndOpacity)
142 Вызывает SetShadowOffset(InArgs._ShadowOffset)
143 Вызывает SetShadowColorAndOpacity(InArgs._ShadowColorAndOpacity)
144 Вызывает SetHighlightColor(InArgs._HighlightColor)
145 Вызывает SetHighlightShape(InArgs._HighlightShape)
147 Записывает в bSimpleTextMode значение InArgs._SimpleTextMode
149 Если (InArgs._OnDoubleClicked.IsBound())
151   Вызывает SetOnMouseDoubleClick(InArgs._OnDoubleClicked)
154 Вызывает SetText(InArgs._Text)
158 Записывает в TextLayoutCache значение MakeUnique<FSlateTextBlockLayout>(this, FTextBlockStyle::GetDefault(), InArgs._TextShapingMethod, InArgs._TextFlowDirection, FCreateSlateTextLayout(), FPlainTextLayoutMarshaller::Create(), InArgs._LineBreakPolicy)
159 Вызывает TextLayoutCache->SetDebugSourceInfo(TAttribute<FString>::Create(TAttribute<FString>::FGetter::CreateLambda([this] { return FReflectionMetaData::GetWidgetDebugInfo(this); })))
160 Вызывает TextLayoutCache->SetTextOverflowPolicy(InArgs._OverflowPolicy.IsSet() ? InArgs._OverflowPolicy : TextStyle.OverflowPolicy)
161 Вызывает TextLayoutCache->SetFontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy)
164 Если (InArgs._OnAllFontFacesFinishLoading.IsBound() && TextLayoutCache)
166   Вызывает TextLayoutCache->SetOnAllFontFacesFinishLoading(InArgs._OnAllFontFacesFinishLoading)
```

<a id="sym-1558879"></a>

## STextBlock::Construct::__anon4f024c180102

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 159 · function

```
STextBlock::Construct::__anon4f024c180102
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Возвращает FReflectionMetaData::GetWidgetDebugInfo(this)
```

<a id="sym-1558880"></a>

## STextBlock::GetFont

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 170 · function

```
FSlateFontInfo STextBlock::GetFont() const
```

Возвращает результат GetFontRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает GetFontRef()
```

<a id="sym-1558881"></a>

## STextBlock::GetFontRef

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 175 · function

```
const FSlateFontInfo & STextBlock::GetFontRef() const
```

Границы Ctags · строки 175–178

```
177 Возвращает bIsAttributeFontSet ? Font.Get() : TextStyle.Font
```

<a id="sym-1558882"></a>

## STextBlock::GetStrikeBrush

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 180 · function

```
const FSlateBrush * STextBlock::GetStrikeBrush() const
```

AST · строки 180–183

```
182 Возвращает bIsAttributeStrikeBrushSet ? StrikeBrush.Get() : &TextStyle.StrikeBrush
```

<a id="sym-1558883"></a>

## STextBlock::GetColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 185 · function

```
FSlateColor STextBlock::GetColorAndOpacity() const
```

Возвращает результат GetColorAndOpacityRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает GetColorAndOpacityRef()
```

<a id="sym-1558884"></a>

## STextBlock::GetColorAndOpacityRef

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 190 · function

```
const FSlateColor & STextBlock::GetColorAndOpacityRef() const
```

Границы Ctags · строки 190–193

```
192 Возвращает bIsAttributeColorAndOpacitySet ? ColorAndOpacity.Get() : TextStyle.ColorAndOpacity
```

<a id="sym-1558885"></a>

## STextBlock::GetShadowOffset

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 195 · function

```
FVector2f STextBlock::GetShadowOffset() const
```

AST · строки 195–198

```
197 Возвращает bIsAttributeShadowOffsetSet ? UE::Slate::CastToVector2f(ShadowOffset.Get()) : FVector2f(TextStyle.ShadowOffset)
```

<a id="sym-1558886"></a>

## STextBlock::GetShadowColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 200 · function

```
FLinearColor STextBlock::GetShadowColorAndOpacity() const
```

Возвращает результат GetShadowColorAndOpacityRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает GetShadowColorAndOpacityRef()
```

<a id="sym-1558887"></a>

## STextBlock::GetShadowColorAndOpacityRef

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 205 · function

```
const FLinearColor & STextBlock::GetShadowColorAndOpacityRef() const
```

Границы Ctags · строки 205–208

```
207 Возвращает bIsAttributeShadowColorAndOpacitySet ? ShadowColorAndOpacity.Get() : TextStyle.ShadowColorAndOpacity
```

<a id="sym-1558888"></a>

## STextBlock::GetHighlightColor

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 210 · function

```
FSlateColor STextBlock::GetHighlightColor() const
```

AST · строки 210–213

```
212 Возвращает bIsAttributeHighlightColorSet ? HighlightColor.Get() : TextStyle.HighlightColor
```

<a id="sym-1558889"></a>

## STextBlock::GetHighlightShape

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 215 · function

```
const FSlateBrush * STextBlock::GetHighlightShape() const
```

AST · строки 215–218

```
217 Возвращает bIsAttributeHighlightShapeSet ? HighlightShape.Get() : &TextStyle.HighlightShape
```

<a id="sym-1558890"></a>

## STextBlock::GetTransformPolicyImpl

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 220 · function

```
ETextTransformPolicy STextBlock::GetTransformPolicyImpl() const
```

AST · строки 220–223

```
222 Возвращает bIsAttributeTransformPolicySet ? TransformPolicy.Get() : TextStyle.TransformPolicy
```

<a id="sym-1558891"></a>

## STextBlock::GetMargin

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 225 · function

```
FMargin STextBlock::GetMargin() const
```

Возвращает результат Margin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает Margin.Get()
```

<a id="sym-1558892"></a>

## STextBlock::GetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 230 · function

```
float STextBlock::GetMinDesiredWidth() const
```

Возвращает результат MinDesiredWidth.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает MinDesiredWidth.Get()
```

<a id="sym-1558893"></a>

## STextBlock::InvalidateText

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 235 · function

```
void STextBlock::InvalidateText(EInvalidateWidgetReason InvalidateReason)
```

AST · строки 235–243

```
237 Если (bSimpleTextMode && EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Layout))
239   Вызывает CachedSimpleDesiredSize.Reset()
242 Вызывает Invalidate(InvalidateReason)
```

<a id="sym-1558894"></a>

## STextBlock::SetText

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 245 · function

```
void STextBlock::SetText(TAttribute<FText> InText)
```

AST · строки 245–251

```
249 Записывает в bIsAttributeBoundTextBound значение InText.IsBound()
250 Вызывает BoundText.Assign(*this, MoveTemp(InText))
```

<a id="sym-1558895"></a>

## STextBlock::SetHighlightText

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 253 · function

```
void STextBlock::SetHighlightText(TAttribute<FText> InText)
```

AST · строки 253–256

```
255 Вызывает HighlightText.Assign(*this, MoveTemp(InText))
```

<a id="sym-1558896"></a>

## STextBlock::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 258 · function

```
int32 STextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 258–330

```
260 Вызывает SCOPE_CYCLE_COUNTER(Stat_SlateTextBlockOnPaint)
262 Если (bSimpleTextMode)
265   Объявляет — const FLinearColor LocalShadowColorAndOpacity = GetShadowColorAndOpacity();
266   Объявляет — const FVector2f LocalShadowOffset = GetShadowOffset();
267   Объявляет — const bool ShouldDropShadow = LocalShadowColorAndOpacity.A > 0.f && LocalShadowOffset.SizeSquared() > 0.f;
269   Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
271   Объявляет — const FText& LocalText = BoundText.Get();
272   Объявляет — FSlateFontInfo LocalFont = GetFont();
274   Если (ShouldDropShadow)
276     Объявляет — const int32 OutlineSize = LocalFont.OutlineSettings.OutlineSize;
277     Если (!LocalFont.OutlineSettings.bApplyOutlineToDropShadows)
279       Записывает в LocalFont.OutlineSettings.OutlineSize значение 0
282     Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(LocalShadowOffset), LocalText, LocalFont, bShouldBeEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * LocalShadowColorAndOpacity )
293     Записывает в LocalFont.OutlineSettings.OutlineSize значение OutlineSize
296     Операция — ++LayerId
300   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LocalText, LocalFont, bShouldBeEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * GetColorAndOpacity().GetColor(InWidgetStyle) )
310 Иначе
312   Объявляет — const FVector2D LastDesiredSize = TextLayoutCache->GetDesiredSize();
315   Вызывает UpdateTextBlockLayout(TextLayoutCache->GetLayoutScale())
316   Записывает в LayerId значение TextLayoutCache->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
321   Объявляет — const bool bCanWrap = WrapTextAt.Get() > 0 || AutoWrapText.Get();
322   Объявляет — const FVector2D NewDesiredSize = TextLayoutCache->GetDesiredSize();
323   Если (bCanWrap && !NewDesiredSize.Equals(LastDesiredSize))
325     Вызывает const_cast<STextBlock*>(this)->Invalidate(EInvalidateWidgetReason::Layout)
329 Возвращает LayerId
```

<a id="sym-1558897"></a>

## STextBlock::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 332 · function

```
FVector2D STextBlock::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 332–357

```
334 Вызывает SCOPE_CYCLE_COUNTER(Stat_SlateTextBlockCDS)
336 Если (bSimpleTextMode)
338   Объявляет — const FVector2D LocalShadowOffset = FVector2D(GetShadowOffset());
340   Объявляет — const float LocalOutlineSize = (float)(GetFont().OutlineSettings.OutlineSize);
344   Объявляет — const FVector2D ComputedOutlineSize(LocalOutlineSize * 2.f, LocalOutlineSize);
345   Объявляет — const FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(BoundText.Get(), GetFont()) + ComputedOutlineSize + LocalShadowOffset;
347   Записывает в CachedSimpleDesiredSize значение FVector2f(FMath::Max(MinDesiredWidth.Get(), TextSize.X), TextSize.Y)
348   Возвращает FVector2D(CachedSimpleDesiredSize.GetValue())
350 Иначе
352   Записывает в bTextLayoutUpdateDesiredSize значение true
353   Вызывает UpdateTextBlockLayout(LayoutScaleMultiplier)
354   Объявляет — const FVector2D TextSize = TextLayoutCache->GetDesiredSize();
355   Возвращает FVector2D(FMath::Max(MinDesiredWidth.Get(), TextSize.X), TextSize.Y)
```

<a id="sym-1558898"></a>

## STextBlock::SetFont

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 359 · function

```
void STextBlock::SetFont(TAttribute<FSlateFontInfo> InFont)
```

AST · строки 359–363

```
361 Записывает в bIsAttributeFontSet значение InFont.IsSet()
362 Вызывает Font.Assign(*this, MoveTemp(InFont))
```

<a id="sym-1558899"></a>

## STextBlock::SetStrikeBrush

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 365 · function

```
void STextBlock::SetStrikeBrush(TAttribute<const FSlateBrush * > InStrikeBrush)
```

AST · строки 365–369

```
367 Записывает в bIsAttributeStrikeBrushSet значение InStrikeBrush.IsSet()
368 Вызывает StrikeBrush.Assign(*this, MoveTemp(InStrikeBrush))
```

<a id="sym-1558900"></a>

## STextBlock::SetColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 371 · function

```
void STextBlock::SetColorAndOpacity(TAttribute<FSlateColor> InColorAndOpacity)
```

AST · строки 371–375

```
373 Записывает в bIsAttributeColorAndOpacitySet значение InColorAndOpacity.IsSet()
374 Вызывает ColorAndOpacity.Assign(*this, MoveTemp(InColorAndOpacity))
```

<a id="sym-1558901"></a>

## STextBlock::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 377 · function

```
void STextBlock::SetTextStyle(const FTextBlockStyle * InTextStyle,bool bUpdateTextLayout)
```

AST · строки 377–395

```
379 Если (InTextStyle)
381   Записывает в TextStyle значение *InTextStyle
383 Иначе
385   Объявляет — FArguments Defaults;
386   Записывает в TextStyle значение *Defaults._TextStyle
389 Если (bUpdateTextLayout)
391   Записывает в bTextLayoutUpdateTextStyle значение true
394 Вызывает InvalidateText(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558902"></a>

## STextBlock::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 397 · function

```
void STextBlock::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

AST · строки 397–404

```
399 Если (!bSimpleTextMode)
401   Вызывает TextLayoutCache->SetTextShapingMethod(InTextShapingMethod)
402   Вызывает InvalidateText(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558903"></a>

## STextBlock::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 406 · function

```
void STextBlock::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

AST · строки 406–413

```
408 Если (!bSimpleTextMode)
410   Вызывает TextLayoutCache->SetTextFlowDirection(InTextFlowDirection)
411   Вызывает InvalidateText(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558904"></a>

## STextBlock::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 415 · function

```
void STextBlock::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

AST · строки 415–418

```
417 Вызывает WrapTextAt.Assign(*this, MoveTemp(InWrapTextAt), 0.f)
```

<a id="sym-1558905"></a>

## STextBlock::SetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 420 · function

```
void STextBlock::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

AST · строки 420–423

```
422 Вызывает AutoWrapText.Assign(*this, MoveTemp(InAutoWrapText), 0.f)
```

<a id="sym-1558906"></a>

## STextBlock::SetWrappingPolicy

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 425 · function

```
void STextBlock::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

AST · строки 425–428

```
427 Вызывает WrappingPolicy.Assign(*this, MoveTemp(InWrappingPolicy))
```

<a id="sym-1558907"></a>

## STextBlock::SetTransformPolicy

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 430 · function

```
void STextBlock::SetTransformPolicy(TAttribute<ETextTransformPolicy> InTransformPolicy)
```

AST · строки 430–434

```
432 Записывает в bIsAttributeTransformPolicySet значение InTransformPolicy.IsSet()
433 Вызывает TransformPolicy.Assign(*this, MoveTemp(InTransformPolicy))
```

<a id="sym-1558908"></a>

## STextBlock::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 436 · function

```
void STextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

AST · строки 436–440

```
438 Вызывает TextLayoutCache->SetTextOverflowPolicy(InOverflowPolicy)
439 Вызывает InvalidateText(EInvalidateWidgetReason::Layout)
```

<a id="sym-1558909"></a>

## STextBlock::SetShadowOffset

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 442 · function

```
void STextBlock::SetShadowOffset(TAttribute<FVector2D> InShadowOffset)
```

AST · строки 442–446

```
444 Записывает в bIsAttributeShadowOffsetSet значение InShadowOffset.IsSet()
445 Вызывает ShadowOffset.Assign(*this, MoveTemp(InShadowOffset))
```

<a id="sym-1558910"></a>

## STextBlock::SetShadowColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 448 · function

```
void STextBlock::SetShadowColorAndOpacity(TAttribute<FLinearColor> InShadowColorAndOpacity)
```

AST · строки 448–452

```
450 Записывает в bIsAttributeShadowColorAndOpacitySet значение InShadowColorAndOpacity.IsSet()
451 Вызывает ShadowColorAndOpacity.Assign(*this, MoveTemp(InShadowColorAndOpacity))
```

<a id="sym-1558911"></a>

## STextBlock::SetHighlightColor

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 454 · function

```
void STextBlock::SetHighlightColor(TAttribute<FLinearColor> InHighlightColor)
```

AST · строки 454–458

```
456 Записывает в bIsAttributeHighlightColorSet значение InHighlightColor.IsSet()
457 Вызывает HighlightColor.Assign(*this, MoveTemp(InHighlightColor))
```

<a id="sym-1558912"></a>

## STextBlock::SetHighlightShape

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 460 · function

```
void STextBlock::SetHighlightShape(TAttribute<const FSlateBrush * > InHighlightShape)
```

AST · строки 460–464

```
462 Записывает в bIsAttributeHighlightShapeSet значение InHighlightShape.IsSet()
463 Вызывает HighlightShape.Assign(*this, MoveTemp(InHighlightShape))
```

<a id="sym-1558913"></a>

## STextBlock::SetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 466 · function

```
void STextBlock::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

AST · строки 466–469

```
468 Вызывает MinDesiredWidth.Assign(*this, MoveTemp(InMinDesiredWidth), 0.f)
```

<a id="sym-1558914"></a>

## STextBlock::SetLineHeightPercentage

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 471 · function

```
void STextBlock::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

AST · строки 471–474

```
473 Вызывает LineHeightPercentage.Assign(*this, MoveTemp(InLineHeightPercentage))
```

<a id="sym-1558915"></a>

## STextBlock::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 476 · function

```
void STextBlock::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

AST · строки 476–479

```
478 Вызывает ApplyLineHeightToBottomLine.Assign(*this, MoveTemp(InApplyLineHeightToBottomLine))
```

<a id="sym-1558916"></a>

## STextBlock::SetMargin

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 481 · function

```
void STextBlock::SetMargin(TAttribute<FMargin> InMargin)
```

AST · строки 481–484

```
483 Вызывает Margin.Assign(*this, MoveTemp(InMargin))
```

<a id="sym-1558917"></a>

## STextBlock::SetJustification

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 486 · function

```
void STextBlock::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 486–489

```
488 Вызывает Justification.Assign(*this, MoveTemp(InJustification))
```

<a id="sym-1558918"></a>

## STextBlock::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 491 · function

```
void STextBlock::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 491–497

```
493 Если (TextLayoutCache)
495   Вызывает TextLayoutCache->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1558919"></a>

## STextBlock::GetComputedTextStyle

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 499 · function

```
FTextBlockStyle STextBlock::GetComputedTextStyle() const
```

AST · строки 499–516

```
501 Объявляет — FTextBlockStyle ComputedStyle = TextStyle;
502 Вызывает ComputedStyle.SetFont( GetFontRef() )
503 Если (const FSlateBrush* const ComputedStrikeBrush = GetStrikeBrush())
505   Вызывает ComputedStyle.SetStrikeBrush(*ComputedStrikeBrush)
507 Вызывает ComputedStyle.SetColorAndOpacity( GetColorAndOpacity() )
508 Вызывает ComputedStyle.SetShadowOffset( GetShadowOffset() )
509 Вызывает ComputedStyle.SetShadowColorAndOpacity( GetShadowColorAndOpacity() )
510 Вызывает ComputedStyle.SetHighlightColor( GetHighlightColor() )
511 Если (const FSlateBrush* const ComputedHighlightShape = GetHighlightShape())
513   Вызывает ComputedStyle.SetHighlightShape(*ComputedHighlightShape)
515 Возвращает ComputedStyle
```

<a id="sym-1558920"></a>

## STextBlock::UpdateTextBlockLayout

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 518 · function

```
void STextBlock::UpdateTextBlockLayout(float LayoutScaleMultiplier) const
```

AST · строки 518–545

```
520 Если (bTextLayoutUpdateTextStyle)
522   Вызывает TextLayoutCache->UpdateTextStyle(GetComputedTextStyle())
525 Если (bTextLayoutUpdateDesiredSize || bTextLayoutUpdateTextStyle)
528   Объявляет — FSlateTextBlockLayout::FWidgetDesiredSizeArgs DesiredSizeArgs( BoundText.Get(), HighlightText.Get(), WrapTextAt.Get(), AutoWrapText.Get(), WrappingPolicy.Get(), GetTransformPolicyImpl(), Margin.Get(), LineHeightPercentage.Get(), ApplyLineHeightToBottomLine.Get(), Justification.Get() );
540   Вызывает TextLayoutCache->ComputeDesiredSize(DesiredSizeArgs, LayoutScaleMultiplier)
542   Записывает в bTextLayoutUpdateDesiredSize значение false
543   Записывает в bTextLayoutUpdateTextStyle значение false
```

<a id="sym-1558921"></a>

## STextBlock::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 548 · function

```
TSharedRef<FSlateAccessibleWidget> STextBlock::CreateAccessibleWidget()
```

AST · строки 548–551

```
550 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleTextBlock(SharedThis(this)))
```

<a id="sym-1558922"></a>

## STextBlock::GetDefaultAccessibleText

Source/Runtime/Slate/Private/Widgets/Text/STextBlock.cpp, строка 553 · function

```
TOptional<FText> STextBlock::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

Возвращает результат BoundText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает BoundText.Get()
```

<a id="sym-1558923"></a>

## STextScroller::Construct

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 9 · function

```
void STextScroller::Construct(const FArguments & InArgs)
```

AST · строки 9–21

```
11 Записывает в ScrollOptions значение InArgs._ScrollOptions
12 Записывает в ScrollOrientation значение InArgs._ScrollOrientation
15 Вызывает SetCanTick(false)
17 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1558924"></a>

## STextScroller::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 23 · function

```
void STextScroller::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 23–40

```
25 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
26 Если (ArrangedChildren.Accepts(ChildVisibility))
28   Объявляет — const FVector2D ThisContentScale = GetContentScale();
29   Объявляет — const FMargin SlotPadding(LayoutPaddingWithFlow(GSlateFlowDirection, ChildSlot.GetPadding()));
30   Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(GSlateFlowDirection, AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding, ThisContentScale.X, ScrollOrientation != Orient_Horizontal);
31   Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding, ThisContentScale.Y, ScrollOrientation != Orient_Vertical);
32   Объявляет — const FVector2D MinimumSize = ChildSlot.GetWidget()->GetDesiredSize();
34   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XResult.Offset, YResult.Offset), FVector2D(XResult.Size, YResult.Size) ))
```

<a id="sym-1558925"></a>

## STextScroller::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 42 · function

```
int32 STextScroller::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 42–77

```
44 Объявляет — const int AxisIndex = ScrollOrientation == Orient_Vertical ? 1 : 0;
46 Объявляет — STextScroller* MutableThis = const_cast<STextScroller*>(this);
48 Объявляет — const float VisibleGeometry = AllottedGeometry.GetLocalSize()[AxisIndex];
49 Объявляет — const float DesiredGeometry = VisibleGeometry == 0.0f ? VisibleGeometry : ChildSlot.GetWidget()->GetDesiredSize()[AxisIndex];
51 Если (DesiredGeometry > (VisibleGeometry + 2.0f) && IsScrollingEnabled())
53   Если (!ActiveTimerHandle.IsValid())
55     Записывает в MutableThis->TickerState значение ETickerState::StartTicking
56     Записывает в MutableThis->ActiveTimerHandle значение MutableThis->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(MutableThis, &STextScroller::OnScrollTextTick))
59 Иначе
59   Если (ActiveTimerHandle.IsValid())
61     Записывает в MutableThis->TickerState значение ETickerState::StopTicking
65 Если (ScrollOffset != 0)
67   Объявляет — const float ScrollDirection = GSlateFlowDirection == EFlowDirection::LeftToRight || ScrollOrientation == Orient_Vertical ? -1 : 1;
68   Объявляет — FVector2D GeometryOffset = FVector2D::ZeroVector;
69   Записывает в GeometryOffset[AxisIndex] значение ScrollOffset * ScrollDirection
70   Объявляет — const FGeometry ScrolledGeometry = AllottedGeometry.MakeChild(FSlateRenderTransform(GeometryOffset));
71   Возвращает SCompoundWidget::OnPaint(Args, ScrolledGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
73 Иначе
75   Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1558926"></a>

## STextScroller::ResetScrollState

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 79 · function

```
void STextScroller::ResetScrollState()
```

AST · строки 79–90

```
81 Записывает в FontAlpha значение 1.f
82 Записывает в TimeElapsed значение 0.f
83 Записывает в ScrollOffset значение 0.f
85 Если (IsScrollingEnabled())
87   Записывает в ActiveState значение EActiveState::Start
89 Вызывает SetRenderOpacity(1.0f)
```

<a id="sym-1558927"></a>

## STextScroller::StartScrolling

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 92 · function

```
void STextScroller::StartScrolling()
```

AST · строки 92–96

```
94 Записывает в ActiveState значение EActiveState::Start
95 Вызывает ResetScrollState()
```

<a id="sym-1558928"></a>

## STextScroller::SuspendScrolling

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 98 · function

```
void STextScroller::SuspendScrolling()
```

AST · строки 98–102

```
100 Записывает в ActiveState значение EActiveState::Suspend
101 Вызывает ResetScrollState()
```

<a id="sym-1558929"></a>

## STextScroller::OnScrollTextTick

Source/Runtime/Slate/Private/Widgets/Text/STextScroller.cpp, строка 104 · function

```
EActiveTimerReturnType STextScroller::OnScrollTextTick(double CurrentTime,float DeltaTime)
```

AST · строки 104–226

```
106 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_STextScroller_OnTick)
108 Вызывает check(TickerState != ETickerState::None)
109 Выбор ветви — switch (TickerState)
111   Ветка ETickerState::StartTicking
112     Если (ScrollOrientation == Orient_Vertical)
114       Вызывает ChildSlot.VAlign(VAlign_Top)
116     Иначе
120       Вызывает SetFlowDirectionPreference(EFlowDirectionPreference::Culture)
121       Вызывает ChildSlot.HAlign(HAlign_Left)
124     Записывает в TickerState значение ETickerState::Ticking
125     Возвращает EActiveTimerReturnType::Continue
127   Ветка ETickerState::StopTicking
128     Если (ScrollOrientation == Orient_Vertical)
130       Вызывает ChildSlot.VAlign(VAlign_Fill)
132     Иначе
135       Вызывает SetFlowDirectionPreference(EFlowDirectionPreference::Inherit)
136       Вызывает ChildSlot.HAlign(HAlign_Fill)
139     Записывает в TickerState значение ETickerState::None
140     Вызывает ResetScrollState()
141     Вызывает ActiveTimerHandle.Reset()
142     Возвращает EActiveTimerReturnType::Stop
144   Ветка default
145     Выходит из ближайшего цикла или switch — break;
148 Объявляет — const int AxisIndex = ScrollOrientation == Orient_Vertical ? 1 : 0;
149 Объявляет — const float ContentSize = ChildSlot.GetWidget()->GetDesiredSize()[AxisIndex];
150 Обновляет TimeElapsed операцией += с DeltaTime
152 Выбор ветви — switch (ActiveState)
154   Ветка EActiveState::FadeIn
156     Записывает в FontAlpha значение FMath::Clamp<float>(TimeElapsed / ScrollOptions.FadeInDelay, 0.f, 1.f)
157     Если (TimeElapsed >= ScrollOptions.FadeInDelay)
159       Записывает в FontAlpha значение 1.f
160       Записывает в TimeElapsed значение 0.f
161       Записывает в ScrollOffset значение 0.f
162       Записывает в ActiveState значение EActiveState::Start
164     Выходит из ближайшего цикла или switch — break;
166   Ветка EActiveState::Start
168     Записывает в TimeElapsed значение 0.f
169     Записывает в ScrollOffset значение 0.f
170     Записывает в ActiveState значение EActiveState::StartWait
171     Выходит из ближайшего цикла или switch — break;
173   Ветка EActiveState::StartWait
175     Если (TimeElapsed >= ScrollOptions.StartDelay)
177       Записывает в TimeElapsed значение 0.f
178       Записывает в ScrollOffset значение 0.f
179       Записывает в ActiveState значение EActiveState::Scrolling
181     Выходит из ближайшего цикла или switch — break;
183   Ветка EActiveState::Scrolling
185     Обновляет ScrollOffset операцией += с ScrollOptions.Speed * DeltaTime
186     Если ((ScrollOffset + GetCachedGeometry().GetLocalSize()[AxisIndex]) >= ContentSize)
188       Записывает в TimeElapsed значение 0.0f
189       Записывает в ActiveState значение EActiveState::Stop
191     Выходит из ближайшего цикла или switch — break;
193   Ветка EActiveState::Stop
195     Записывает в TimeElapsed значение 0.f
196     Записывает в ActiveState значение EActiveState::StopWait
197     Выходит из ближайшего цикла или switch — break;
199   Ветка EActiveState::StopWait
201     Если (TimeElapsed >= ScrollOptions.EndDelay)
203       Записывает в TimeElapsed значение 0.f
204       Записывает в ActiveState значение EActiveState::FadeOut
206     Выходит из ближайшего цикла или switch — break;
208   Ветка EActiveState::FadeOut
210     Записывает в FontAlpha значение 1.0f - FMath::Clamp<float>(TimeElapsed / ScrollOptions.FadeOutDelay, 0.f, 1.f)
211     Если (TimeElapsed >= ScrollOptions.FadeOutDelay)
213       Записывает в FontAlpha значение 0.0f
214       Записывает в TimeElapsed значение 0.0f
215       Записывает в ScrollOffset значение 0.0f
216       Записывает в ActiveState значение EActiveState::FadeIn
218     Выходит из ближайшего цикла или switch — break;
222 Вызывает SetRenderOpacity(FontAlpha)
223 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
225 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1558930"></a>

## SlateEditableTextLayoutIME::ComputeMinimalChangedRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 46 · function

```
bool SlateEditableTextLayoutIME::ComputeMinimalChangedRange(const FString & OldString,const FString & NewString,int32 & OutBeginIndex,int32 & OutOldLength,int32 & OutNewLength)
```

AST · строки 46–73

```
48 Объявляет — const int32 OldLen = OldString.Len();
49 Объявляет — const int32 NewLen = NewString.Len();
50 Объявляет — const int32 MinLen = FMath::Min(OldLen, NewLen);
52 Объявляет — int32 CommonPrefixLen = 0;
53 Цикл с условием — while (CommonPrefixLen < MinLen && OldString[CommonPrefixLen] == NewString[CommonPrefixLen])
55   Операция — ++CommonPrefixLen
58 Объявляет — int32 OldSuffixStart = OldLen;
59 Объявляет — int32 NewSuffixStart = NewLen;
60 Цикл с условием — while (OldSuffixStart > CommonPrefixLen && NewSuffixStart > CommonPrefixLen && OldString[OldSuffixStart - 1] == NewString[NewSuffixStart - 1])
63   Операция — --OldSuffixStart
64   Операция — --NewSuffixStart
67 Записывает в OutBeginIndex значение CommonPrefixLen
68 Записывает в OutOldLength значение OldSuffixStart - CommonPrefixLen
69 Записывает в OutNewLength значение NewSuffixStart - CommonPrefixLen
72 Возвращает OutOldLength != 0 || OutNewLength != 0
```

<a id="sym-1558931"></a>

## FScopedEditableTextTransaction::FScopedEditableTextTransaction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 83 · function

```
FScopedEditableTextTransaction::FScopedEditableTextTransaction(FSlateEditableTextLayout & InEditableTextLayout)
```

AST · строки 83–87

```
84 Инициализирует — : EditableTextLayout(&InEditableTextLayout)
86 Вызывает EditableTextLayout->BeginEditTransaction()
```

<a id="sym-1558932"></a>

## FScopedEditableTextTransaction::~FScopedEditableTextTransaction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 89 · function

```
FScopedEditableTextTransaction::~FScopedEditableTextTransaction()
```

Передаёт управление EditableTextLayout->EndEditTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает EditableTextLayout->EndEditTransaction()
```

<a id="sym-1558933"></a>

## __anonec8c49ab0111::BoolToReply

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 101 · function

```
FReply __anonec8c49ab0111::BoolToReply(const bool bHandled)
```

AST · строки 101–104

```
103 Возвращает (bHandled) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1558934"></a>

## __anonec8c49ab0111::IsCharAllowed

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 106 · function

```
bool __anonec8c49ab0111::IsCharAllowed(const TCHAR InChar)
```

AST · строки 106–118

```
109 Если (InChar == TEXT('\t'))
111   Возвращает true
113 Иначе
113   Если (InChar <= 0x1F)
115     Возвращает false
117 Возвращает true
```

<a id="sym-1558935"></a>

## FSlateEditableTextLayout::Construct

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 122 · function

```
void FSlateEditableTextLayout::Construct(TAttribute<FText> InInitialText,FTextBlockStyle InTextStyle,const TOptional<ETextShapingMethod> & InTextShapingMethod,const TOptional<ETextFlowDirection> & InTextFlowDirection,const FCreateSlateTextLayout & InCreateSlateTextLayout,TSharedRef<ITextLayoutMarshaller> InTextMarshaller,TSharedRef<ITextLayoutMarshaller> InHintTextMarshaller)
```

AST · строки 122–240

```
124 Записывает в CreateSlateTextLayout значение InCreateSlateTextLayout
125 Если (!CreateSlateTextLayout.IsBound())
127   Вызывает CreateSlateTextLayout.BindLambda([](SWidget* InOwningWidget, const FTextBlockStyle& InDefaultTextStyle) { return FSlateTextLayout::Create(InOwningWidget, InDefaultTextStyle); })
133 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidget();
135 Записывает в Marshaller значение MoveTemp(InTextMarshaller)
136 Записывает в HintMarshaller значение MoveTemp(InHintTextMarshaller)
137 Записывает в TextStyle значение MoveTemp(InTextStyle)
138 Записывает в HintTextStyle значение TextStyle
139 Записывает в TextLayout значение CreateSlateTextLayout.Execute(&OwnerSlateWidget.Get(), TextStyle)
141 Записывает в DebugSourceInfo значение FString()
143 Записывает в SearchCase значение ESearchCase::IgnoreCase
145 Записывает в GraphemeBreakIterator значение GSlateUseSharedBreakIterator ? FBreakIterator::GetCharacterBoundaryIterator() : FBreakIterator::CreateCharacterBoundaryIterator()
147 Вызывает BoundText.Assign(OwnerSlateWidget.Get(), MoveTemp(InInitialText), ESlateAttributeBindAction::Initialize)
148 Записывает в PreviousText значение BoundText.Get()
152 Объявляет — const bool bIsPassword = OwnerWidget->IsTextPassword();
153 Вызывает TextLayout->SetIsPassword(bIsPassword)
155 Объявляет — const FText& InitialTextToSet = BoundText.Get();
156 Вызывает SetEditableText(InitialTextToSet, true)
159 Записывает в BoundTextLastTick значение FTextSnapshot(InitialTextToSet)
160 Записывает в bWasPasswordLastTick значение bIsPassword
163 Если (InTextShapingMethod.IsSet())
165   Вызывает TextLayout->SetTextShapingMethod(InTextShapingMethod.GetValue())
168 Если (InTextFlowDirection.IsSet())
170   Вызывает TextLayout->SetTextFlowDirection(InTextFlowDirection.GetValue())
173 Записывает в VirtualKeyboardEntry значение FVirtualKeyboardEntry::Create(*this)
175 Записывает в bHasRegisteredTextInputMethodContext значение false
176 Записывает в TextInputMethodContext значение FTextInputMethodContext::Create(*this)
178 Записывает в CursorLineHighlighter значение SlateEditableTextTypes::FCursorLineHighlighter::Create(&CursorInfo)
179 Записывает в TextCompositionHighlighter значение SlateEditableTextTypes::FTextCompositionHighlighter::Create()
180 Записывает в TextSelectionHighlighter значение SlateEditableTextTypes::FTextSelectionHighlighter::Create()
181 Записывает в SearchSelectionHighlighter значение SlateEditableTextTypes::FTextSearchHighlighter::Create()
183 Записывает в ScrollOffset значение FVector2f::ZeroVector
184 Записывает в PreferredCursorScreenOffsetInLine значение 0.0f
185 Записывает в SelectionStart значение TOptional<FTextLocation>()
186 Записывает в CurrentUndoLevel значение INDEX_NONE
187 Записывает в NumTransactionsOpened значение 0
189 Записывает в bIsDragSelecting значение false
190 Записывает в bWasFocusedByLastMouseDown значение false
191 Записывает в bHasDragSelectedSinceFocused значение false
192 Записывает в bTextChangedByVirtualKeyboard значение false
193 Записывает в bTextCommittedByVirtualKeyboard значение false
194 Записывает в bSelectionChangedExternally значение false
195 Записывает в bForceBoundTextReview значение false
196 Записывает в VirtualKeyboardTextCommitType значение ETextCommit::Default
198 Записывает в CachedSize значение FVector2f::ZeroVector
200 Объявляет — auto ExecuteDeleteAction = [this]() { BeginEditTransaction(); DeleteSelectedText(); EndEditTransaction(); };
207 Записывает в UICommandList значение MakeShareable(new FUICommandList())
209 Вызывает UICommandList->MapAction(FGenericCommands::Get().Undo, FExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::Undo), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecuteUndo), EUIActionRepeatMode::RepeatEnabled )
215 Вызывает UICommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CutSelectedTextToClipboard), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecuteCut) )
220 Вызывает UICommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::PasteTextFromClipboard), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecutePaste), EUIActionRepeatMode::RepeatEnabled )
226 Вызывает UICommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CopySelectedTextToClipboard), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecuteCopy) )
231 Вызывает UICommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateLambda(ExecuteDeleteAction), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecuteDelete) )
236 Вызывает UICommandList->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::SelectAllText), FCanExecuteAction::CreateRaw(this, &FSlateEditableTextLayout::CanExecuteSelectAll) )
```

<a id="sym-1558936"></a>

## FSlateEditableTextLayout::Construct::__anonec8c49ab0202

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 128 · function

```
FSlateEditableTextLayout::Construct::__anonec8c49ab0202(SWidget* InOwningWidget, const FTextBlockStyle& InDefaultTextStyle)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает FSlateTextLayout::Create(InOwningWidget, InDefaultTextStyle)
```

<a id="sym-1558937"></a>

## FSlateEditableTextLayout::Construct::__anonec8c49ab0302

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 201 · function

```
FSlateEditableTextLayout::Construct::__anonec8c49ab0302()
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [this]
202 Вызывает BeginEditTransaction()
203 Вызывает DeleteSelectedText()
204 Вызывает EndEditTransaction()
```

<a id="sym-1558938"></a>

## FSlateEditableTextLayout::~FSlateEditableTextLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 242 · function

```
FSlateEditableTextLayout::~FSlateEditableTextLayout()
```

AST · строки 242–271

```
244 Если (ActiveContextMenu.IsValid())
246   Вызывает ActiveContextMenu.Dismiss()
249 Объявляет — ITextInputMethodSystem* const TextInputMethodSystem = FSlateApplication::IsInitialized() ? FSlateApplication::Get().GetTextInputMethodSystem() : nullptr;
250 Если (TextInputMethodSystem && bHasRegisteredTextInputMethodContext)
252   Объявляет — TSharedRef<FTextInputMethodContext> TextInputMethodContextRef = TextInputMethodContext.ToSharedRef();
255   Вызывает TextInputMethodContextRef->KillContext()
257   Если (TextInputMethodSystem->IsActiveContext(TextInputMethodContextRef))
260     Вызывает TextInputMethodSystem->DeactivateContext(TextInputMethodContextRef)
263   Вызывает TextInputMethodSystem->UnregisterContext(TextInputMethodContextRef)
266 Если (FSlateApplication::IsInitialized() && FPlatformApplicationMisc::RequiresVirtualKeyboard() && OwnerWidget->GetSlateWidgetPtr().IsValid() && OwnerWidget->GetSlateWidgetPtr()->HasAnyUserFocus().IsSet())
269   Вызывает FSlateApplication::Get().ShowVirtualKeyboard(false, 0)
```

<a id="sym-1558939"></a>

## FSlateEditableTextLayout::SetText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 273 · function

```
void FSlateEditableTextLayout::SetText(TAttribute<FText> InText)
```

AST · строки 273–284

```
275 Записывает в bForceBoundTextReview значение true
276 Вызывает BoundText.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InText), FText::GetEmpty(), ESlateAttributeBindAction::Initialize)
278 Если (bForceBoundTextReview)
282   Вызывает OnBoundTextChanged()
```

<a id="sym-1558940"></a>

## FSlateEditableTextLayout::GetTextLineCount

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 286 · function

```
int32 FSlateEditableTextLayout::GetTextLineCount() const
```

Возвращает результат TextLayout->GetLineCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает TextLayout->GetLineCount()
```

<a id="sym-1558941"></a>

## FSlateEditableTextLayout::GetText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 291 · function

```
FText FSlateEditableTextLayout::GetText() const
```

AST · строки 291–296

```
293 Вызывает SLATE_CROSS_THREAD_CHECK()
295 Возвращает BoundText.Get()
```

<a id="sym-1558942"></a>

## FSlateEditableTextLayout::SetHintText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 298 · function

```
void FSlateEditableTextLayout::SetHintText(TAttribute<FText> InHintText)
```

AST · строки 298–314

```
300 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidget();
302 Вызывает HintText.Assign(OwnerSlateWidget.Get(), MoveTemp(InHintText), FText::GetEmpty(), ESlateAttributeBindAction::Initialize)
305 Если (HintText.IsBound(OwnerSlateWidget.Get()) || !HintText.Get().IsEmpty())
307   Записывает в HintTextLayout значение MakeUnique<FSlateTextBlockLayout>(&OwnerSlateWidget.Get(), HintTextStyle, TextLayout->GetTextShapingMethod(), TextLayout->GetTextFlowDirection(), CreateSlateTextLayout, HintMarshaller.ToSharedRef(), nullptr)
308   Вызывает HintTextLayout->SetDebugSourceInfo(DebugSourceInfo)
310 Иначе
312   Вызывает HintTextLayout.Reset()
```

<a id="sym-1558943"></a>

## FSlateEditableTextLayout::GetHintText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 316 · function

```
FText FSlateEditableTextLayout::GetHintText() const
```

Возвращает результат HintText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает HintText.Get()
```

<a id="sym-1558944"></a>

## FSlateEditableTextLayout::SetSearchText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 321 · function

```
void FSlateEditableTextLayout::SetSearchText(TAttribute<FText> InSearchText)
```

AST · строки 321–324

```
323 Вызывает BoundSearchText.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InSearchText))
```

<a id="sym-1558945"></a>

## FSlateEditableTextLayout::GetSearchText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 326 · function

```
FText FSlateEditableTextLayout::GetSearchText() const
```

AST · строки 326–329

```
328 Возвращает SearchText
```

<a id="sym-1558946"></a>

## FSlateEditableTextLayout::GetSearchResultIndex

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 331 · function

```
int32 FSlateEditableTextLayout::GetSearchResultIndex() const
```

AST · строки 331–334

```
333 Возвращает CurrentSearchResultIndex
```

<a id="sym-1558947"></a>

## FSlateEditableTextLayout::GetNumSearchResults

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 336 · function

```
int32 FSlateEditableTextLayout::GetNumSearchResults() const
```

Возвращает результат SearchResultToIndexMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает SearchResultToIndexMap.Num()
```

<a id="sym-1558948"></a>

## FSlateEditableTextLayout::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 341 · function

```
void FSlateEditableTextLayout::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 341–351

```
343 Записывает в TextStyle значение InTextStyle
344 Записывает в HintTextStyle значение TextStyle
346 Вызывает TextLayout->SetDefaultTextStyle(TextStyle)
347 Вызывает Marshaller->MakeDirty()
350 Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558949"></a>

## FSlateEditableTextLayout::GetTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 353 · function

```
const FTextBlockStyle & FSlateEditableTextLayout::GetTextStyle() const
```

Границы Ctags · строки 353–356

```
355 Возвращает TextStyle
```

<a id="sym-1558950"></a>

## FSlateEditableTextLayout::SetHintTextOpacity

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 358 · function

```
void FSlateEditableTextLayout::SetHintTextOpacity(TAttribute<float> InOpacity)
```

AST · строки 358–361

```
360 Вызывает HintTextOpacity.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InOpacity))
```

<a id="sym-1558951"></a>

## FSlateEditableTextLayout::GetHintTextOpacity

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 363 · function

```
float FSlateEditableTextLayout::GetHintTextOpacity() const
```

Возвращает результат HintTextOpacity.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает HintTextOpacity.Get()
```

<a id="sym-1558952"></a>

## FSlateEditableTextLayout::SetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 368 · function

```
void FSlateEditableTextLayout::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

AST · строки 368–371

```
370 Вызывает bIsReadOnlyAttribute.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InIsReadOnly))
```

<a id="sym-1558953"></a>

## FSlateEditableTextLayout::GetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 373 · function

```
bool FSlateEditableTextLayout::GetIsReadOnly() const
```

Возвращает результат bIsReadOnlyAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает bIsReadOnlyAttribute.Get()
```

<a id="sym-1558954"></a>

## FSlateEditableTextLayout::SetCursorBrush

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 378 · function

```
void FSlateEditableTextLayout::SetCursorBrush(const TAttribute<const FSlateBrush * > & InCursorBrush)
```

Передаёт управление CursorLineHighlighter->SetCursorBrush с аргументами InCursorBrush. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает CursorLineHighlighter->SetCursorBrush(InCursorBrush)
```

<a id="sym-1558955"></a>

## FSlateEditableTextLayout::SetCompositionBrush

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 383 · function

```
void FSlateEditableTextLayout::SetCompositionBrush(const TAttribute<const FSlateBrush * > & InCompositionBrush)
```

Передаёт управление TextCompositionHighlighter->SetCompositionBrush с аргументами InCompositionBrush. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает TextCompositionHighlighter->SetCompositionBrush(InCompositionBrush)
```

<a id="sym-1558956"></a>

## FSlateEditableTextLayout::GetPlainText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 388 · function

```
FText FSlateEditableTextLayout::GetPlainText() const
```

AST · строки 388–405

```
390 Вызывает SLATE_CROSS_THREAD_CHECK()
392 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
394 Объявляет — const int32 NumberOfLines = Lines.Num();
395 Если (NumberOfLines > 0)
397   Объявляет — FString SelectedText;
398   Объявляет — const FTextSelection Selection(FTextLocation(0, 0), FTextLocation(NumberOfLines - 1, Lines[NumberOfLines - 1].Text->Len()));
399   Вызывает TextLayout->GetSelectionAsText(SelectedText, Selection)
401   Возвращает FText::FromString(MoveTemp(SelectedText))
404 Возвращает FText::GetEmpty()
```

<a id="sym-1558957"></a>

## FSlateEditableTextLayout::SetEditableText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 407 · function

```
bool FSlateEditableTextLayout::SetEditableText(const FText & TextToSet,const bool bForce)
```

AST · строки 407–466

```
409 Вызывает SLATE_CROSS_THREAD_CHECK()
411 Объявляет — bool bHasTextChanged = bForce;
412 Если (!bHasTextChanged)
414   Объявляет — const FText EditedText = GetEditableText();
415   Записывает в bHasTextChanged значение !EditedText.ToString().Equals(TextToSet.ToString(), ESearchCase::CaseSensitive)
418 Если (bHasTextChanged)
420   Объявляет — const FString& TextToSetString = TextToSet.ToString();
422   Вызывает ClearSelection()
423   Вызывает TextLayout->ClearLines()
425   Вызывает TextLayout->ClearLineHighlights()
426   Вызывает TextLayout->ClearRunRenderers()
428   Вызывает Marshaller->SetText(TextToSetString, *TextLayout)
430   Вызывает Marshaller->ClearDirty()
432   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
433   Если (Lines.Num() == 0)
435     Объявляет — TSharedRef< FString > LineText = MakeShareable(new FString());
438     Объявляет — TArray< TSharedRef< IRun > > Runs;
439     Вызывает Runs.Add(CreateTextOrPasswordRun(FRunInfo(), LineText, TextStyle))
441     Вызывает TextLayout->AddLine(FTextLayout::FNewLineData(MoveTemp(LineText), MoveTemp(Runs)))
445   Объявляет — const FTextLocation OldCursorPos = CursorInfo.GetCursorInteractionLocation();
448   Если (OldCursorPos.GetLineIndex() >= Lines.Num() || OldCursorPos.GetOffset() > Lines[OldCursorPos.GetLineIndex()].Text->Len())
450     Объявляет — const int32 LastLineIndex = Lines.Num() - 1;
451     Объявляет — const FTextLocation NewCursorPosition = FTextLocation(LastLineIndex, Lines[LastLineIndex].Text->Len());
453     Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
454     Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
455     Вызывает UpdatePreferredCursorScreenOffsetInLine()
456     Вызывает UpdateCursorHighlight()
460   Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
462   Возвращает true
465 Возвращает false
```

<a id="sym-1558958"></a>

## FSlateEditableTextLayout::GetEditableText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 468 · function

```
FText FSlateEditableTextLayout::GetEditableText() const
```

AST · строки 468–473

```
470 Объявляет — FString EditedText;
471 Вызывает Marshaller->GetText(EditedText, *TextLayout)
472 Возвращает FText::FromString(MoveTemp(EditedText))
```

<a id="sym-1558959"></a>

## FSlateEditableTextLayout::GetSelectedText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 475 · function

```
FText FSlateEditableTextLayout::GetSelectedText() const
```

AST · строки 475–490

```
477 Если (AnyTextSelected())
479   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
480   Объявляет — FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
481   Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
483   Объявляет — FString SelectedText;
484   Вызывает TextLayout->GetSelectionAsText(SelectedText, Selection)
486   Возвращает FText::FromString(MoveTemp(SelectedText))
489 Возвращает FText::GetEmpty()
```

<a id="sym-1558960"></a>

## FSlateEditableTextLayout::GetSelection

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 492 · function

```
FTextSelection FSlateEditableTextLayout::GetSelection() const
```

AST · строки 492–499

```
494 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
495 Объявляет — const FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
496 Объявляет — const FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
498 Возвращает Selection
```

<a id="sym-1558961"></a>

## FSlateEditableTextLayout::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 501 · function

```
void FSlateEditableTextLayout::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

AST · строки 501–510

```
503 Объявляет — const ETextShapingMethod NewShapingMethod = InTextShapingMethod.Get(GetDefaultTextShapingMethod());
504 Если (NewShapingMethod != TextLayout->GetTextShapingMethod())
506   Вызывает TextLayout->SetTextShapingMethod(NewShapingMethod)
508   Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558962"></a>

## FSlateEditableTextLayout::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 512 · function

```
void FSlateEditableTextLayout::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

AST · строки 512–521

```
514 Объявляет — const ETextFlowDirection NewFlowDirection = InTextFlowDirection.Get(GetDefaultTextFlowDirection());
515 Если (NewFlowDirection != TextLayout->GetTextFlowDirection())
517   Вызывает TextLayout->SetTextFlowDirection(NewFlowDirection)
519   Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558963"></a>

## FSlateEditableTextLayout::SetTextWrapping

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 523 · function

```
void FSlateEditableTextLayout::SetTextWrapping(TAttribute<float> InWrapTextAt,TAttribute<bool> InAutoWrapText,TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

AST · строки 523–530

```
525 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidget();
527 Вызывает WrapTextAt.Assign(OwnerSlateWidget.Get(), MoveTemp(InWrapTextAt))
528 Вызывает AutoWrapText.Assign(OwnerSlateWidget.Get(), MoveTemp(InAutoWrapText))
529 Вызывает WrappingPolicy.Assign(OwnerSlateWidget.Get(), MoveTemp(InWrappingPolicy))
```

<a id="sym-1558964"></a>

## FSlateEditableTextLayout::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 532 · function

```
void FSlateEditableTextLayout::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

AST · строки 532–535

```
534 Вызывает WrapTextAt.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InWrapTextAt))
```

<a id="sym-1558965"></a>

## FSlateEditableTextLayout::SetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 537 · function

```
void FSlateEditableTextLayout::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

AST · строки 537–540

```
539 Вызывает AutoWrapText.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InAutoWrapText))
```

<a id="sym-1558966"></a>

## FSlateEditableTextLayout::SetWrappingPolicy

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 542 · function

```
void FSlateEditableTextLayout::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

AST · строки 542–545

```
544 Вызывает WrappingPolicy.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InWrappingPolicy))
```

<a id="sym-1558967"></a>

## FSlateEditableTextLayout::SetMargin

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 547 · function

```
void FSlateEditableTextLayout::SetMargin(TAttribute<FMargin> InMargin)
```

AST · строки 547–550

```
549 Вызывает Margin.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InMargin))
```

<a id="sym-1558968"></a>

## FSlateEditableTextLayout::SetJustification

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 552 · function

```
void FSlateEditableTextLayout::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 552–555

```
554 Вызывает Justification.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InJustification))
```

<a id="sym-1558969"></a>

## FSlateEditableTextLayout::GetJustification

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 557 · function

```
ETextJustify::Type FSlateEditableTextLayout::GetJustification() const
```

Возвращает результат Justification.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает Justification.Get()
```

<a id="sym-1558970"></a>

## FSlateEditableTextLayout::SetLineHeightPercentage

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 562 · function

```
void FSlateEditableTextLayout::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

AST · строки 562–565

```
564 Вызывает LineHeightPercentage.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InLineHeightPercentage))
```

<a id="sym-1558971"></a>

## FSlateEditableTextLayout::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 567 · function

```
void FSlateEditableTextLayout::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

AST · строки 567–570

```
569 Вызывает ApplyLineHeightToBottomLine.Assign(OwnerWidget->GetSlateWidget().Get(), MoveTemp(InApplyLineHeightToBottomLine))
```

<a id="sym-1558972"></a>

## FSlateEditableTextLayout::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 572 · function

```
void FSlateEditableTextLayout::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

AST · строки 572–585

```
574 Если (OverflowPolicyOverride != InOverflowPolicy)
576   Записывает в OverflowPolicyOverride значение InOverflowPolicy
577   Вызывает TextLayout->SetTextOverflowPolicy(OverflowPolicyOverride)
578   Если (HintTextLayout.IsValid())
580     Вызывает HintTextLayout->SetTextOverflowPolicy(OverflowPolicyOverride)
583   Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1558973"></a>

## FSlateEditableTextLayout::SetDebugSourceInfo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 587 · function

```
void FSlateEditableTextLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

AST · строки 587–597

```
589 Записывает в DebugSourceInfo значение InDebugSourceInfo
591 Вызывает TextLayout->SetDebugSourceInfo(DebugSourceInfo)
593 Если (HintTextLayout.IsValid())
595   Вызывает HintTextLayout->SetDebugSourceInfo(DebugSourceInfo)
```

<a id="sym-1558974"></a>

## FSlateEditableTextLayout::GetVirtualKeyboardEntry

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 599 · function

```
TSharedRef<IVirtualKeyboardEntry> FSlateEditableTextLayout::GetVirtualKeyboardEntry() const
```

Возвращает результат VirtualKeyboardEntry.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает VirtualKeyboardEntry.ToSharedRef()
```

<a id="sym-1558975"></a>

## FSlateEditableTextLayout::GetTextInputMethodContext

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 604 · function

```
TSharedRef<ITextInputMethodContext> FSlateEditableTextLayout::GetTextInputMethodContext() const
```

Возвращает результат TextInputMethodContext.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает TextInputMethodContext.ToSharedRef()
```

<a id="sym-1558976"></a>

## FSlateEditableTextLayout::EnableTextInputMethodContext

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 609 · function

```
void FSlateEditableTextLayout::EnableTextInputMethodContext()
```

AST · строки 609–635

```
611 Объявляет — ITextInputMethodSystem* const TextInputMethodSystem = FSlateApplication::Get().GetTextInputMethodSystem();
612 Если (TextInputMethodSystem)
614   Если (!bHasRegisteredTextInputMethodContext)
616     Записывает в bHasRegisteredTextInputMethodContext значение true
618     Записывает в TextInputMethodChangeNotifier значение TextInputMethodSystem->RegisterContext(TextInputMethodContext.ToSharedRef())
619     Если (TextInputMethodChangeNotifier.IsValid())
621       Вызывает TextInputMethodChangeNotifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Created)
625   Вызывает TextInputMethodContext->CacheWindow()
628   Если (TSharedPtr<FGenericWindow> NativeWindow = TextInputMethodContext->GetWindow())
630     Вызывает NativeWindow->SetWindowFocus()
633   Вызывает TextInputMethodSystem->ActivateContext(TextInputMethodContext.ToSharedRef())
```

<a id="sym-1558977"></a>

## FSlateEditableTextLayout::Refresh

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 637 · function

```
bool FSlateEditableTextLayout::Refresh()
```

AST · строки 637–641

```
639 Объявляет — const FText& TextToSet = BoundText.Get();
640 Возвращает RefreshImpl(&TextToSet)
```

<a id="sym-1558978"></a>

## FSlateEditableTextLayout::RefreshImpl

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 643 · function

```
bool FSlateEditableTextLayout::RefreshImpl(const FText * InTextToSet,const bool bForce)
```

AST · строки 643–679

```
645 Вызывает SLATE_CROSS_THREAD_CHECK()
647 Объявляет — bool bHasSetText = false;
649 Объявляет — const bool bIsPassword = OwnerWidget->IsTextPassword();
650 Вызывает TextLayout->SetIsPassword(bIsPassword)
652 Если (InTextToSet && (bForce || !BoundTextLastTick.IdenticalTo(*InTextToSet)))
655   Если (bForce || !BoundTextLastTick.IsDisplayStringEqualTo(*InTextToSet))
658     Записывает в bHasSetText значение SetEditableText(*InTextToSet, bForce)
662   Записывает в BoundTextLastTick значение FTextSnapshot(*InTextToSet)
665 Если (!bHasSetText && (Marshaller->IsDirty() || bIsPassword != bWasPasswordLastTick))
667   Вызывает ForceRefreshTextLayout((InTextToSet) ? *InTextToSet : GetEditableText())
668   Записывает в bHasSetText значение true
671 Записывает в bWasPasswordLastTick значение bIsPassword
673 Если (bHasSetText)
675   Вызывает TextLayout->UpdateIfNeeded()
678 Возвращает bHasSetText
```

<a id="sym-1558979"></a>

## FSlateEditableTextLayout::ForceRefreshTextLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 681 · function

```
void FSlateEditableTextLayout::ForceRefreshTextLayout(const FText & CurrentText)
```

AST · строки 681–695

```
685 Объявляет — const TOptional<FTextLocation> OldSelectionStart = SelectionStart;
686 Объявляет — const SlateEditableTextTypes::FCursorInfo OldCursorInfo = CursorInfo;
688 Вызывает SetEditableText(CurrentText, true)
690 Записывает в SelectionStart значение OldSelectionStart
691 Записывает в CursorInfo значение OldCursorInfo
692 Вызывает UpdateCursorHighlight()
694 Вызывает TextLayout->UpdateIfNeeded()
```

<a id="sym-1558980"></a>

## FSlateEditableTextLayout::BeginSearch

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 697 · function

```
void FSlateEditableTextLayout::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase,const bool InReverse)
```

AST · строки 697–702

```
699 Записывает в SearchText значение InSearchText
700 Записывает в SearchCase значение InSearchCase
701 Вызывает AdvanceSearch(InReverse)
```

<a id="sym-1558981"></a>

## FSlateEditableTextLayout::AdvanceSearch

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 704 · function

```
void FSlateEditableTextLayout::AdvanceSearch(const bool InReverse)
```

AST · строки 704–831

```
707 Объявляет — FTextLocation FirstMatchedLocation(INDEX_NONE, INDEX_NONE);
708 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
710 Если (!SearchText.IsEmpty())
712   Объявляет — const FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
713   Объявляет — const FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
715   Объявляет — const FTextLocation SearchStartLocation = InReverse ? Selection.GetBeginning() : Selection.GetEnd();
717   Объявляет — const FString& SearchTextString = SearchText.ToString();
718   Объявляет — const int32 SearchTextLength = SearchTextString.Len();
719   Объявляет — const TArray<FTextLayout::FLineModel>& Lines = TextLayout->GetLineModels();
721   Объявляет — int32 CurrentLineIndex = SearchStartLocation.GetLineIndex();
722   Объявляет — int32 CurrentLineOffset = SearchStartLocation.GetOffset();
724   Объявляет — int32 NumLinesSearched = 0;
726   Тело цикла — do
728     Объявляет — const FTextLayout::FLineModel& Line = Lines[CurrentLineIndex];
730     Объявляет — bool bShouldSearchLine = true;
732     Если (!InReverse && CurrentLineOffset >= Line.Text->Len() )
745       Записывает в bShouldSearchLine значение false
748     Если (bShouldSearchLine)
751       Объявляет — const int32 CurrentSearchBegin = Line.Text->Find(SearchTextString, SearchCase, InReverse ? ESearchDir::FromEnd : ESearchDir::FromStart, CurrentLineOffset);
752       Если (CurrentSearchBegin != INDEX_NONE)
754         Записывает в SelectionStart значение FTextLocation(CurrentLineIndex, CurrentSearchBegin)
755         Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FTextLocation(CurrentLineIndex, CurrentSearchBegin + SearchTextLength))
757         Записывает в FirstMatchedLocation значение SelectionStart.GetValue()
758         Выходит из ближайшего цикла или switch — break;
762     Если (InReverse)
765       Операция — --CurrentLineIndex
766       Если (CurrentLineIndex < 0)
768         Записывает в CurrentLineIndex значение Lines.Num() - 1
770       Записывает в CurrentLineOffset значение Lines[CurrentLineIndex].Text->Len()
772     Иначе
775       Операция — ++CurrentLineIndex
776       Если (CurrentLineIndex == Lines.Num())
778         Записывает в CurrentLineIndex значение 0
780       Записывает в CurrentLineOffset значение 0
783     Операция — NumLinesSearched++
726   Условие продолжения — (NumLinesSearched <= Lines.Num())
791 Вызывает UpdateCursorHighlight()
794 Записывает в CurrentSearchResultIndex значение 0
795 Если (FirstMatchedLocation.IsValid())
797   Объявляет — int32* Index = SearchResultToIndexMap.Find(FirstMatchedLocation);
798   Если (ensure(Index))
800     Записывает в CurrentSearchResultIndex значение *Index
807   Объявляет — const FTextLocation LineStart(GetSelection().GetBeginning().GetLineIndex(), 0);
808   Объявляет — const FVector2D LocalLineStartLocation = TextLayout->GetLocationAt(LineStart, false) / TextLayout->GetScale();
810   Объявляет — const FVector2D LocalSelectionBeginLocation = TextLayout->GetLocationAt(GetSelection().GetBeginning(), false) / TextLayout->GetScale();
812   Объявляет — const FVector2D LocalSelectionEndLocation = TextLayout->GetLocationAt(GetSelection().GetEnd(), false) / TextLayout->GetScale();
815   Если (LocalSelectionBeginLocation.X < 0.0f)
817     Объявляет — const float DistanceFromSelectionEndToLineStart = LocalSelectionEndLocation.X - LocalLineStartLocation.X;
819     Если (DistanceFromSelectionEndToLineStart < TextLayout->GetViewSize().X)
822       Записывает в PositionToScrollIntoView значение SlateEditableTextTypes::FScrollInfo(LineStart, SlateEditableTextTypes::ECursorAlignment::Left)
824     Иначе
827       Записывает в PositionToScrollIntoView значение SlateEditableTextTypes::FScrollInfo(GetSelection().GetBeginning(), SlateEditableTextTypes::ECursorAlignment::Left)
```

<a id="sym-1558982"></a>

## FSlateEditableTextLayout::SetHorizontalScrollFraction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 833 · function

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetHorizontalScrollFraction(const float InScrollOffsetFraction)
```

AST · строки 833–837

```
835 Записывает в ScrollOffset.X значение FMath::Clamp<float>(InScrollOffsetFraction, 0.0, 1.0) * TextLayout->GetSize().X
836 Возвращает ScrollOffset
```

<a id="sym-1558983"></a>

## FSlateEditableTextLayout::SetVerticalScrollFraction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 839 · function

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetVerticalScrollFraction(const float InScrollOffsetFraction)
```

AST · строки 839–843

```
841 Записывает в ScrollOffset.Y значение FMath::Clamp<float>(InScrollOffsetFraction, 0.0, 1.0) * TextLayout->GetSize().Y
842 Возвращает ScrollOffset
```

<a id="sym-1558984"></a>

## FSlateEditableTextLayout::SetScrollOffset

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 845 · function

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetScrollOffset(const UE::Slate::FDeprecateVector2DParameter & InScrollOffset,const FGeometry & InGeometry)
```

AST · строки 845–851

```
847 Объявляет — const FVector2f ContentSize = UE::Slate::CastToVector2f(TextLayout->GetSize());
848 Записывает в ScrollOffset.X значение FMath::Clamp(InScrollOffset.X, 0.0f, ContentSize.X - InGeometry.GetLocalSize().X)
849 Записывает в ScrollOffset.Y значение FMath::Clamp(InScrollOffset.Y, 0.0f, ContentSize.Y - InGeometry.GetLocalSize().Y)
850 Возвращает ScrollOffset
```

<a id="sym-1558985"></a>

## FSlateEditableTextLayout::GetScrollOffset

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 853 · function

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::GetScrollOffset() const
```

AST · строки 853–856

```
855 Возвращает ScrollOffset
```

<a id="sym-1558986"></a>

## FSlateEditableTextLayout::GetComputedWrappingWidth

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 859 · function

```
float FSlateEditableTextLayout::GetComputedWrappingWidth() const
```

Возвращает результат TextLayout->GetWrappingWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает TextLayout->GetWrappingWidth()
```

<a id="sym-1558987"></a>

## FSlateEditableTextLayout::GetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 864 · function

```
bool FSlateEditableTextLayout::GetAutoWrapText() const
```

Возвращает результат AutoWrapText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает AutoWrapText.Get()
```

<a id="sym-1558988"></a>

## FSlateEditableTextLayout::HandleFocusReceived

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 869 · function

```
bool FSlateEditableTextLayout::HandleFocusReceived(const FFocusEvent & InFocusEvent)
```

AST · строки 869–930

```
871 Если (ActiveContextMenu.IsValid())
873   Возвращает false
877 Вызывает OwnerWidget->EnsureActiveTick()
879 Если (FPlatformApplicationMisc::RequiresVirtualKeyboard())
881   Если (!OwnerWidget->IsTextReadOnly())
883     Если ( (InFocusEvent.GetCause() == EFocusCause::Mouse && OwnerWidget->GetVirtualKeyboardTrigger() == EVirtualKeyboardTrigger::OnFocusByPointer) || (OwnerWidget->GetVirtualKeyboardTrigger() == EVirtualKeyboardTrigger::OnAllFocusEvents))
887       Вызывает FSlateApplication::Get().ShowVirtualKeyboard(true, InFocusEvent.GetUser(), VirtualKeyboardEntry)
891 Иначе
893   Вызывает EnableTextInputMethodContext()
897 Вызывает LoadText()
900 Вызывает MakeUndoState(OriginalText)
903 Если (InFocusEvent.GetCause() != EFocusCause::Mouse && InFocusEvent.GetCause() != EFocusCause::OtherWidgetLostFocus && OwnerWidget->ShouldJumpCursorToEndWhenFocused())
905   Вызывает GoTo(ETextLocation::EndOfDocument)
909 Если (InFocusEvent.GetCause() != EFocusCause::Mouse && OwnerWidget->ShouldSelectAllTextWhenFocused())
911   Вызывает SelectAllText()
914 Вызывает UpdateCursorHighlight()
920 Вызывает PositionToScrollIntoView.Reset()
923 Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::LayoutAndVolatility)
926 Вызывает CursorInfo.UpdateLastCursorInteractionTime()
928 Вызывает OwnerWidget->OnBeginTextEdit(BoundText.Get())
929 Возвращает true
```

<a id="sym-1558989"></a>

## FSlateEditableTextLayout::HandleFocusLost

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 932 · function

```
bool FSlateEditableTextLayout::HandleFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 932–1005

```
934 Если (ActiveContextMenu.IsValid())
936   Возвращает false
939 Если (FPlatformApplicationMisc::RequiresVirtualKeyboard())
941   Вызывает FSlateApplication::Get().ShowVirtualKeyboard(false, InFocusEvent.GetUser())
943 Иначе
945   Объявляет — ITextInputMethodSystem* const TextInputMethodSystem = FSlateApplication::Get().GetTextInputMethodSystem();
946   Если (TextInputMethodSystem && bHasRegisteredTextInputMethodContext)
948     Если (TextInputMethodContext->IsComposing() && TextInputMethodChangeNotifier.IsValid())
950       Вызывает TextInputMethodChangeNotifier->CancelComposition()
952     Вызывает TextInputMethodSystem->DeactivateContext(TextInputMethodContext.ToSharedRef())
957 Если (OwnerWidget->ShouldClearTextSelectionOnFocusLoss() && InFocusEvent.GetCause() != EFocusCause::WindowActivate)
959   Вызывает ClearSelection()
962 Если (!OwnerWidget->IsTextReadOnly())
966   Объявляет — ETextCommit::Type TextAction;
967   Выбор ветви — switch (InFocusEvent.GetCause())
969     Ветка EFocusCause::Navigation
970     Ветка EFocusCause::Mouse
971       Записывает в TextAction значение ETextCommit::OnUserMovedFocus
972       Выходит из ближайшего цикла или switch — break;
974     Ветка EFocusCause::Cleared
975       Записывает в TextAction значение ETextCommit::OnCleared
976       Выходит из ближайшего цикла или switch — break;
978     Ветка default
979       Записывает в TextAction значение ETextCommit::Default
980       Выходит из ближайшего цикла или switch — break;
984   Вызывает ClearUndoStates()
986   Объявляет — const FText EditedText = GetEditableText();
988   Вызывает OwnerWidget->OnTextCommitted(EditedText, TextAction)
993 Вызывает LoadText()
995 Вызывает UpdateCursorHighlight()
999 Вызывает PositionToScrollIntoView.Reset()
1002 Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::LayoutAndVolatility)
1004 Возвращает true
```

<a id="sym-1558990"></a>

## FSlateEditableTextLayout::HandleKeyChar

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1007 · function

```
FReply FSlateEditableTextLayout::HandleKeyChar(const FCharacterEvent & InCharacterEvent)
```

AST · строки 1007–1047

```
1010 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
1012 Выбор ветви — switch (Character)
1014   Ветка TCHAR(8)
1015     Если (!OwnerWidget->IsTextReadOnly())
1017       Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1018       Возвращает BoolToReply(HandleBackspace())
1020     Выходит из ближайшего цикла или switch — break;
1022   Ветка TCHAR('\n')
1023     Возвращает FReply::Handled()
1025   Ветка 1
1026   Ветка 3
1027   Ветка 13
1028   Ветка 22
1029   Ветка 24
1030   Ветка 25
1031   Ветка 26
1032   Ветка 27
1033   Ветка 127
1034     Возвращает FReply::Handled()
1036   Ветка default
1038     Если (!OwnerWidget->IsTextReadOnly() && OwnerWidget->CanTypeCharacter(Character))
1040       Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1041       Возвращает BoolToReply(HandleTypeChar(Character))
1043     Выходит из ближайшего цикла или switch — break;
1046 Возвращает FReply::Unhandled()
```

<a id="sym-1558991"></a>

## FSlateEditableTextLayout::HandleKeyDown

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1049 · function

```
FReply FSlateEditableTextLayout::HandleKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 1049–1297

```
1051 Объявляет — FReply Reply = FReply::Unhandled();
1053 Объявляет — const FKey Key = InKeyEvent.GetKey();
1055 Если (Key == EKeys::Left)
1057   Если (OwnerWidget->IsTextPassword() && InKeyEvent.IsControlDown())
1060     Вызывает JumpTo(ETextLocation::BeginningOfLine, InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1061     Записывает в Reply значение FReply::Handled()
1063   Иначе
1065     Записывает в Reply значение BoolToReply(MoveCursor(FMoveCursor::Cardinal( // Ctrl moves a whole word instead of one character. InKeyEvent.IsControlDown() ? ECursorMoveGranularity::Word : ECursorMoveGranularity::Character, // Move left FIntPoint(-1, 0), // Shift selects text. InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor )))
1075 Иначе
1075   Если (Key == EKeys::Right)
1077     Если (OwnerWidget->IsTextPassword() && InKeyEvent.IsControlDown())
1080       Вызывает JumpTo(ETextLocation::EndOfLine, InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1081       Записывает в Reply значение FReply::Handled()
1083     Иначе
1085       Записывает в Reply значение BoolToReply(MoveCursor(FMoveCursor::Cardinal( // Ctrl moves a whole word instead of one character. InKeyEvent.IsControlDown() ? ECursorMoveGranularity::Word : ECursorMoveGranularity::Character, // Move right FIntPoint(+1, 0), // Shift selects text. InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor )))
1095   Иначе
1095     Если (Key == EKeys::Up)
1097       Записывает в Reply значение BoolToReply(MoveCursor(FMoveCursor::Cardinal( ECursorMoveGranularity::Character, // Move up FIntPoint(0, -1), // Shift selects text. InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor )))
1105     Иначе
1105       Если (Key == EKeys::Down)
1107         Записывает в Reply значение BoolToReply(MoveCursor(FMoveCursor::Cardinal( ECursorMoveGranularity::Character, // Move down FIntPoint(0, +1), // Shift selects text. InKeyEvent.IsShiftDown() ? ECursorAction::SelectText : ECursorAction::MoveCursor )))
1115       Иначе
1115         Если (Key == EKeys::Home)
1118           Вызывает JumpTo( (InKeyEvent.IsControlDown()) ? ETextLocation::BeginningOfDocument : ETextLocation::BeginningOfLine, (InKeyEvent.IsShiftDown()) ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1121           Записывает в Reply значение FReply::Handled()
1123         Иначе
1123           Если (Key == EKeys::End)
1126             Вызывает JumpTo( (InKeyEvent.IsControlDown()) ? ETextLocation::EndOfDocument : ETextLocation::EndOfLine, (InKeyEvent.IsShiftDown()) ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1129             Записывает в Reply значение FReply::Handled()
1131           Иначе
1131             Если (Key == EKeys::PageUp)
1134               Вызывает JumpTo( ETextLocation::PreviousPage, (InKeyEvent.IsShiftDown()) ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1137               Записывает в Reply значение FReply::Handled()
1139             Иначе
1139               Если (Key == EKeys::PageDown)
1142                 Вызывает JumpTo( ETextLocation::NextPage, (InKeyEvent.IsShiftDown()) ? ECursorAction::SelectText : ECursorAction::MoveCursor)
1145                 Записывает в Reply значение FReply::Handled()
1147               Иначе
1147                 Если (Key == EKeys::Enter && !OwnerWidget->IsTextReadOnly())
1149                   Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1150                   Вызывает HandleCarriageReturn(InKeyEvent.IsRepeat(), InKeyEvent.GetUserIndex())
1151                   Записывает в Reply значение FReply::Handled()
1153                 Иначе
1153                   Если (Key == EKeys::Tab && OwnerWidget->CanTypeCharacter(TEXT('\t')))
1155                     Записывает в Reply значение FReply::Handled()
1157                   Иначе
1157                     Если (Key == EKeys::Escape)
1159                       Записывает в Reply значение BoolToReply(HandleEscape())
1164                     Иначе
1164                       Если (Key == EKeys::Delete && InKeyEvent.IsShiftDown() && CanExecuteCut())
1167                         Вызывает CutSelectedTextToClipboard()
1168                         Записывает в Reply значение FReply::Handled()
1171                       Иначе
1171                         Если (Key == EKeys::Delete && !OwnerWidget->IsTextReadOnly())
1175                           Если (!AnyTextSelected() && InKeyEvent.IsControlDown() && !InKeyEvent.IsAltDown() && !InKeyEvent.IsShiftDown())
1177                             Если (OwnerWidget->IsTextPassword())
1180                               Вызывает JumpTo(ETextLocation::EndOfLine, ECursorAction::SelectText)
1182                             Иначе
1184                               Вызывает MoveCursor(FMoveCursor::Cardinal( ECursorMoveGranularity::Word, // Move right FIntPoint(+1, 0), // selects text. ECursorAction::SelectText ))
1194                           Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1195                           Записывает в Reply значение BoolToReply(HandleDelete())
1199                         Иначе
1199                           Если (Key == EKeys::Insert && InKeyEvent.IsControlDown() && CanExecuteCopy())
1202                             Вызывает CopySelectedTextToClipboard()
1203                             Записывает в Reply значение FReply::Handled()
1208                           Иначе
1208                             Если (Key == EKeys::Insert && InKeyEvent.IsShiftDown() && CanExecutePaste())
1211                               Вызывает PasteTextFromClipboard()
1212                               Записывает в Reply значение FReply::Handled()
1217                             Иначе
1217                               Если (CanExecuteUndo() && Key == EKeys::BackSpace && InKeyEvent.IsAltDown() && !InKeyEvent.IsShiftDown())
1220                                 Вызывает Undo()
1221                                 Записывает в Reply значение FReply::Handled()
1225                               Иначе
1225                                 Если (CanExecuteRedo() && ((Key == EKeys::Y && InKeyEvent.IsControlDown()) || (Key == EKeys::Z && InKeyEvent.IsControlDown() && InKeyEvent.IsShiftDown()) || (Key == EKeys::BackSpace && InKeyEvent.IsAltDown() && InKeyEvent.IsShiftDown())))
1230                                   Вызывает Redo()
1231                                   Записывает в Reply значение FReply::Handled()
1236                                 Иначе
1236                                   Если (Key == EKeys::BackSpace && InKeyEvent.IsControlDown() && !InKeyEvent.IsAltDown() && !InKeyEvent.IsShiftDown() && !OwnerWidget->IsTextReadOnly())
1238                                     Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1240                                     Если (OwnerWidget->IsTextPassword())
1243                                       Вызывает JumpTo(ETextLocation::BeginningOfLine, ECursorAction::SelectText)
1245                                     Иначе
1247                                       Вызывает MoveCursor(FMoveCursor::Cardinal( ECursorMoveGranularity::Word, // Move left FIntPoint(-1, 0), ECursorAction::SelectText ))
1254                                     Записывает в Reply значение BoolToReply(HandleBackspace())
1259                                   Иначе
1259                                     Если (Key == EKeys::F3 && InKeyEvent.IsControlDown() && !InKeyEvent.IsAltDown())
1261                                       Вызывает BeginSearch(GetSelectedText(), ESearchCase::IgnoreCase, InKeyEvent.IsShiftDown())
1262                                       Записывает в Reply значение FReply::Handled()
1267                                     Иначе
1267                                       Если (Key == EKeys::F3 && !InKeyEvent.IsControlDown() && !InKeyEvent.IsAltDown())
1269                                         Вызывает AdvanceSearch(InKeyEvent.IsShiftDown())
1270                                         Записывает в Reply значение FReply::Handled()
1273                                       Иначе
1273                                         Если (!InKeyEvent.IsAltDown() && !InKeyEvent.IsControlDown() && InKeyEvent.GetKey() != EKeys::Tab && InKeyEvent.GetCharacter() != 0)
1277                                           Записывает в Reply значение FReply::Handled()
1280                                         Иначе
1280                                           Если (InKeyEvent.IsRightAltDown() && InKeyEvent.GetCharacter() != 0)
1284                                             Записывает в Reply значение FReply::Handled()
1287 Если (!Reply.IsEventHandled())
1290   Если (UICommandList->ProcessCommandBindings(InKeyEvent))
1292     Записывает в Reply значение FReply::Handled()
1296 Возвращает Reply
```

<a id="sym-1558992"></a>

## FSlateEditableTextLayout::HandleKeyUp

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1299 · function

```
FReply FSlateEditableTextLayout::HandleKeyUp(const FKeyEvent & InKeyEvent)
```

AST · строки 1299–1312

```
1301 Если (FPlatformApplicationMisc::RequiresVirtualKeyboard() && FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
1303   Если (!OwnerWidget->IsTextReadOnly())
1306     Вызывает FSlateApplication::Get().ShowVirtualKeyboard(true, InKeyEvent.GetUserIndex(), VirtualKeyboardEntry)
1307     Возвращает FReply::Handled()
1311 Возвращает FReply::Unhandled()
```

<a id="sym-1558993"></a>

## FSlateEditableTextLayout::HandleMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1314 · function

```
FReply FSlateEditableTextLayout::HandleMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1314–1374

```
1316 Объявляет — FReply Reply = FReply::Unhandled();
1318 Если (!OwnerWidget->GetSlateWidget()->HasMouseCapture())
1320   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1324     Объявляет — const bool bIsGettingFocus = !OwnerWidget->GetSlateWidget()->HasAnyUserFocus().IsSet();
1325     Если (bIsGettingFocus)
1331       Вызывает LoadText()
1335       Записывает в bWasFocusedByLastMouseDown значение true
1338     Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1340       Если (InMouseEvent.IsShiftDown())
1342         Вызывает MoveCursor(FMoveCursor::ViaScreenPointer(MyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), MyGeometry.Scale, ECursorAction::SelectText))
1344       Иначе
1347         Вызывает ClearSelection()
1348         Вызывает MoveCursor(FMoveCursor::ViaScreenPointer(MyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), MyGeometry.Scale, ECursorAction::MoveCursor))
1352       Записывает в bIsDragSelecting значение true
1354     Иначе
1354       Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1358         Если (AnyTextSelected() && !IsTextSelectedAt(MyGeometry, InMouseEvent.GetScreenSpacePosition()))
1361           Вызывает ClearSelection()
1362           Вызывает MoveCursor(FMoveCursor::ViaScreenPointer(MyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), MyGeometry.Scale, ECursorAction::MoveCursor))
1367     Записывает в Reply значение FReply::Handled()
1368     Вызывает Reply.CaptureMouse(OwnerWidget->GetSlateWidget())
1369     Вызывает Reply.SetUserFocus(OwnerWidget->GetSlateWidget(), EFocusCause::Mouse)
1373 Возвращает Reply
```

<a id="sym-1558994"></a>

## FSlateEditableTextLayout::HandleMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1376 · function

```
FReply FSlateEditableTextLayout::HandleMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1376–1478

```
1378 Объявляет — FReply Reply = FReply::Unhandled();
1381 Если (OwnerWidget->GetSlateWidget()->HasMouseCapture())
1383   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1386     Если (!bWasFocusedByLastMouseDown)
1389       Если (FPlatformApplicationMisc::RequiresVirtualKeyboard())
1391         Если (!OwnerWidget->IsTextReadOnly())
1393           Если (OwnerWidget->GetVirtualKeyboardTrigger() == EVirtualKeyboardTrigger::OnAllFocusEvents || OwnerWidget->GetVirtualKeyboardTrigger() == EVirtualKeyboardTrigger::OnFocusByPointer)
1396             Вызывает FSlateApplication::Get().ShowVirtualKeyboard(true, InMouseEvent.GetUserIndex(), VirtualKeyboardEntry.ToSharedRef())
1403   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsDragSelecting)
1406     Записывает в bIsDragSelecting значение false
1412     Если (bWasFocusedByLastMouseDown)
1414       Если (!bHasDragSelectedSinceFocused || !SelectionStart.IsSet())
1416         Если (OwnerWidget->ShouldSelectAllTextWhenFocused())
1419           Вызывает JumpTo(ETextLocation::EndOfDocument, ECursorAction::MoveCursor)
1423           Вызывает SelectAllText()
1429       Записывает в bWasFocusedByLastMouseDown значение false
1433     Записывает в Reply значение FReply::Handled()
1434     Вызывает Reply.ReleaseMouseCapture()
1436   Иначе
1436     Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1438       Если (MyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()))
1441         Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
1443         Объявляет — TSharedPtr<SWidget> MenuContentWidget = OwnerWidget->BuildContextMenuContent();
1444         Если (MenuContentWidget.IsValid())
1446           Вызывает ActiveContextMenu.PrepareToSummon()
1448           Объявляет — static const bool bFocusImmediately = true;
1449           Объявляет — TSharedPtr<IMenu> ContextMenu = FSlateApplication::Get().PushMenu( InMouseEvent.GetWindow(), WidgetPath, MenuContentWidget.ToSharedRef(), InMouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu), bFocusImmediately );
1459           Если (ContextMenu.IsValid())
1461             Вызывает ContextMenu->GetOnMenuDismissed().AddRaw(this, &FSlateEditableTextLayout::OnContextMenuClosed)
1462             Вызывает ActiveContextMenu.SummonSucceeded(ContextMenu.ToSharedRef())
1464           Иначе
1466             Вызывает ActiveContextMenu.SummonFailed()
1472       Записывает в Reply значение FReply::Handled()
1473       Вызывает Reply.ReleaseMouseCapture()
1477 Возвращает Reply
```

<a id="sym-1558995"></a>

## FSlateEditableTextLayout::HandleMouseMove

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1480 · function

```
FReply FSlateEditableTextLayout::HandleMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1480–1490

```
1482 Если (bIsDragSelecting && OwnerWidget->GetSlateWidget()->HasMouseCapture() && InMouseEvent.GetCursorDelta() != FVector2f::ZeroVector)
1484   Вызывает MoveCursor(FMoveCursor::ViaScreenPointer(InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), InMyGeometry.Scale, ECursorAction::SelectText))
1485   Записывает в bHasDragSelectedSinceFocused значение true
1486   Возвращает FReply::Handled()
1489 Возвращает FReply::Unhandled()
```

<a id="sym-1558996"></a>

## FSlateEditableTextLayout::HandleMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1492 · function

```
FReply FSlateEditableTextLayout::HandleMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1492–1501

```
1494 Если (OwnerWidget->ShouldSelectWordOnMouseDoubleClick() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1496   Вызывает SelectWordAt(InMyGeometry, InMouseEvent.GetScreenSpacePosition())
1497   Возвращает FReply::Handled()
1500 Возвращает FReply::Unhandled()
```

<a id="sym-1558997"></a>

## FSlateEditableTextLayout::HandleEscape

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1503 · function

```
bool FSlateEditableTextLayout::HandleEscape()
```

AST · строки 1503–1532

```
1505 Если (!SearchText.IsEmpty())
1508   Записывает в SearchText значение FText::GetEmpty()
1509   Вызывает UpdateCursorHighlight()
1510   Возвращает true
1513 Если (AnyTextSelected())
1516   Вызывает ClearSelection()
1517   Вызывает UpdateCursorHighlight()
1518   Возвращает true
1521 Если (!OwnerWidget->IsTextReadOnly())
1524   Если (OwnerWidget->ShouldRevertTextOnEscape() && HasTextChangedFromOriginal())
1526     Вызывает RestoreOriginalText()
1527     Возвращает true
1531 Возвращает false
```

<a id="sym-1558998"></a>

## FSlateEditableTextLayout::HandleBackspace

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1534 · function

```
bool FSlateEditableTextLayout::HandleBackspace()
```

AST · строки 1534–1589

```
1536 Если (OwnerWidget->IsTextReadOnly())
1538   Возвращает false
1541 Если (AnyTextSelected())
1544   Вызывает DeleteSelectedText()
1546 Иначе
1548   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1549   Объявляет — FTextLocation FinalCursorLocation = CursorInteractionPosition;
1551   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
1554   Если (CursorInteractionPosition.GetOffset() == 0)
1557     Если (CursorInteractionPosition.GetLineIndex() > 0)
1559       Объявляет — const int32 PreviousLineIndex = CursorInteractionPosition.GetLineIndex() - 1;
1560       Объявляет — const int32 CachePreviousLinesCurrentLength = Lines[PreviousLineIndex].Text->Len();
1561       Если (TextLayout->JoinLineWithNextLine(PreviousLineIndex))
1565         Записывает в FinalCursorLocation значение FTextLocation(PreviousLineIndex, CachePreviousLinesCurrentLength)
1570   Иначе
1573     Объявляет — const FTextSelection DeleteSelection = TextLayout->GetGraphemeAt(FTextLocation(CursorInteractionPosition, -1));
1574     Объявляет — const int32 GraphemeSize = DeleteSelection.GetEnd().GetOffset() - DeleteSelection.GetBeginning().GetOffset();
1575     Если (TextLayout->RemoveAt(DeleteSelection.GetBeginning(), GraphemeSize))
1578       Записывает в FinalCursorLocation значение FTextLocation(CursorInteractionPosition, -GraphemeSize)
1582   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FinalCursorLocation)
1584   Вызывает ClearSelection()
1585   Вызывает UpdateCursorHighlight()
1588 Возвращает true
```

<a id="sym-1558999"></a>

## FSlateEditableTextLayout::HandleDelete

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1591 · function

```
bool FSlateEditableTextLayout::HandleDelete()
```

AST · строки 1591–1649

```
1593 Если (OwnerWidget->IsTextReadOnly())
1595   Возвращает false
1598 Если (AnyTextSelected())
1601   Вызывает DeleteSelectedText()
1603 Иначе
1605   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1606   Объявляет — FTextLocation FinalCursorLocation = CursorInteractionPosition;
1608   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
1609   Объявляет — const FTextLayout::FLineModel& Line = Lines[CursorInteractionPosition.GetLineIndex()];
1612   Если (Line.Text->Len() == 0)
1615     Если (Lines.IsValidIndex(CursorInteractionPosition.GetLineIndex() + 1))
1617       Вызывает TextLayout->RemoveLine(CursorInteractionPosition.GetLineIndex())
1621   Иначе
1621     Если (CursorInteractionPosition.GetOffset() >= Line.Text->Len())
1624       Если (Lines.IsValidIndex(CursorInteractionPosition.GetLineIndex() + 1))
1626         Если (TextLayout->JoinLineWithNextLine(CursorInteractionPosition.GetLineIndex()))
1633     Иначе
1636       Объявляет — const FTextSelection DeleteSelection = TextLayout->GetGraphemeAt(CursorInteractionPosition);
1637       Объявляет — const int32 GraphemeSize = DeleteSelection.GetEnd().GetOffset() - DeleteSelection.GetBeginning().GetOffset();
1638       Вызывает TextLayout->RemoveAt(DeleteSelection.GetBeginning(), GraphemeSize)
1642   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FinalCursorLocation)
1644   Вызывает ClearSelection()
1645   Вызывает UpdateCursorHighlight()
1648 Возвращает true
```

<a id="sym-1559000"></a>

## FSlateEditableTextLayout::HandleTypeChar

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1651 · function

```
bool FSlateEditableTextLayout::HandleTypeChar(const TCHAR InChar)
```

AST · строки 1651–1686

```
1653 Если (OwnerWidget->IsTextReadOnly())
1655   Возвращает false
1659 Объявляет — const bool bIsCharAllowed = IsCharAllowed(InChar);
1660 Если (bIsCharAllowed)
1662   Если (AnyTextSelected())
1665     Вызывает DeleteSelectedText()
1668   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1669   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
1670   Объявляет — const FTextLayout::FLineModel& Line = Lines[CursorInteractionPosition.GetLineIndex()];
1673   Вызывает TextLayout->InsertAt(CursorInteractionPosition, InChar)
1676   Вызывает ClearSelection()
1677   Объявляет — const FTextLocation FinalCursorLocation = FTextLocation(CursorInteractionPosition.GetLineIndex(), FMath::Min(CursorInteractionPosition.GetOffset() + 1, Line.Text->Len()));
1679   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FinalCursorLocation)
1680   Вызывает UpdateCursorHighlight()
1682   Возвращает true
1685 Возвращает false
```

