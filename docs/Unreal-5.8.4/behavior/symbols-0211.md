# Записи 210001–211000

[По модулям](README.md) · [Предыдущий том](symbols-0210.md) · [Следующий том](symbols-0212.md)

<a id="sym-210001"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 822 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_BEGIN_ARGS(SOutlinerMultiColumnRow)
```

AST · строки 822–822

```
822 Пустое тело функции.
```

<a id="sym-210002"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 823 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT(TSharedPtr<FTimelineTrack>,Item)
```

Границы Ctags · строки 823–870

```
829 Записывает в Item значение InArgs._Item
830 Записывает в TimelineModel значение InArgs._TimelineModel
831 Вызывает SMultiColumnTableRow<TSharedPtr<FTimelineTrack>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
833 Если (Item->FramesObject.IsValid())
835   Записывает в TrackItem значение SNew(STrack, Item.ToSharedRef()) [ SNew(SFramesTrack, Item->FramesObject) .Color(Item->Color) .ViewRange_Lambda([this]() { return TimelineModel.Pin()->GetTimelineViewRange(); }) .ViewOffset(Item->ViewOffset) ]
844 Иначе
844   Если (Item->FrameRangesObject.IsValid())
846     Записывает в TrackItem значение SNew(STrack, Item.ToSharedRef()) [ SNew(SFrameRangesTrack, Item->FrameRangesObject) .Color(Item->Color) .ViewRange_Lambda([this]() { return TimelineModel.Pin()->GetTimelineViewRange(); }) .ViewOffset(Item->ViewOffset) ]
855   Иначе
855     Если (Item->FrameAttributeObject.IsValid())
857       Записывает в TrackItem значение SNew(STrack, Item.ToSharedRef()) [ SNew(SFrameAttributeTrack, Item->FrameAttributeObject) .Color(Item->Color) .ViewRange_Lambda([this]() { return TimelineModel.Pin()->GetTimelineViewRange(); }) .ViewOffset(Item->ViewOffset) ]
866     Иначе
868       Записывает в TrackItem значение SNew(STrack, Item.ToSharedRef())
```

<a id="sym-210003"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10102

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 840 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10102()
```

Лямбда AST · строки 840–840

```
840 Захват лямбды — [this]
840 Возвращает TimelineModel.Pin()->GetTimelineViewRange()
```

<a id="sym-210004"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10202

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 851 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10202()
```

Лямбда AST · строки 851–851

```
851 Захват лямбды — [this]
851 Возвращает TimelineModel.Pin()->GetTimelineViewRange()
```

<a id="sym-210005"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10302

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 862 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::SLATE_ARGUMENT::__anon5cf853c10302()
```

Лямбда AST · строки 862–862

```
862 Захват лямбды — [this]
862 Возвращает TimelineModel.Pin()->GetTimelineViewRange()
```

<a id="sym-210006"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 872 · function

```
TSharedRef<SWidget> UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 872–949

```
874 Если (Item->bIsRange)
876   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Sequencer.Section.BackgroundTint")) .BorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.ItemColor")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(MakeAttributeLambda([this]() { return (FSlateColor)Item->Color; })) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.0f, 1.0f) .AutoWidth() [ Item->SequencePath.IsValid() ? SNew(SHyperlink).Text(FText::FromString(Item->SequenceName)).OnNavigate_Lambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->SequencePath); }) : SNew(SHyperlink).Text(LOCTEXT("NullSequenceName", "null")) ] ]
922 Иначе
924   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Sequencer.Section.BackgroundTint")) .BorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.ItemColor")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text_Lambda([this]() { return Item->DisplayName; }) ] ]
```

<a id="sym-210007"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10402

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 903 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10402()
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [this]
903 Возвращает (FSlateColor)Item->Color
```

<a id="sym-210008"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10502

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 915 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10502()
```

Лямбда AST · строки 915–917

```
914 Захват лямбды — [this]
916 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->SequencePath)
```

<a id="sym-210009"></a>

## UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10602

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 945 · function

```
UE::AnimDatabase::Editor::SOutlinerMultiColumnRow::GenerateWidgetForColumn::__anon5cf853c10602()
```

Лямбда AST · строки 945–945

```
945 Захват лямбды — [this]
945 Возвращает Item->DisplayName
```

<a id="sym-210010"></a>

## UE::AnimDatabase::Editor::STrack::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 960 · function

```
void UE::AnimDatabase::Editor::STrack::Construct(const FArguments & InArgs,const TSharedPtr<FTimelineTrack> & InTrack)
```

AST · строки 960–974

```
962 Записывает в WeakTrack значение InTrack
964 Операция — ChildSlot .HAlign(HAlign_Fill) .Padding(0) [ SNew(SOverlay) + SOverlay::Slot() [ InArgs._Content.Widget ] ]
```

<a id="sym-210011"></a>

## UE::AnimDatabase::Editor::STrack::ComputeDesiredSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 976 · function

```
FVector2D UE::AnimDatabase::Editor::STrack::ComputeDesiredSize(float LayoutScale) const
```

Возвращает результат FVector2D с аргументами 100.f, FTimelineTrack::Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 976–979

```
978 Возвращает FVector2D(100.f, FTimelineTrack::Height)
```

<a id="sym-210012"></a>

## UE::AnimDatabase::Editor::STrack::OnPaint

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 981 · function

```
int32 UE::AnimDatabase::Editor::STrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 981–1001

```
983 Объявляет — static const FName BorderName("AnimTimeline.Outliner.DefaultBorder");
984 Объявляет — static const FName SelectionColorName("SelectionColor");
986 Объявляет — TSharedPtr<FTimelineTrack> Track = WeakTrack.Pin();
987 Если (Track.IsValid())
990   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), TArray<FVector2D>({ FVector2D(0.0f, FTimelineTrack::Height), FVector2D(AllottedGeometry.GetLocalSize().X, FTimelineTrack::Height) }), ESlateDrawEffect::None, FLinearColor(0.1f, 0.1f, 0.1f, 0.3f) )
1000 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, bParentEnabled)
```

<a id="sym-210013"></a>

## UE::AnimDatabase::Editor::STrackArea::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1004 · function

```
void UE::AnimDatabase::Editor::STrackArea::Construct(const FArguments & InArgs,const TSharedRef<FTimeSliderController> & InTimeSliderController)
```

Выполняет присваивание WeakTimeSliderController из InTimeSliderController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1004–1008

```
1007 Записывает в WeakTimeSliderController значение InTimeSliderController
```

<a id="sym-210014"></a>

## UE::AnimDatabase::Editor::STrackArea::SetOutliner

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1010 · function

```
void UE::AnimDatabase::Editor::STrackArea::SetOutliner(const TSharedPtr<SOutliner> & InOutliner)
```

Выполняет присваивание WeakOutliner из InOutliner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1010–1013

```
1012 Записывает в WeakOutliner значение InOutliner
```

<a id="sym-210015"></a>

## UE::AnimDatabase::Editor::STrackArea::Empty

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1016 · function

```
void UE::AnimDatabase::Editor::STrackArea::Empty()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1019

```
1018 Вызывает Children.Empty()
```

<a id="sym-210016"></a>

## UE::AnimDatabase::Editor::STrackArea::AddTrack

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1021 · function

```
void UE::AnimDatabase::Editor::STrackArea::AddTrack(const TSharedRef<STrack> & Track)
```

AST · строки 1021–1024

```
1023 Вызывает Children.AddSlot(FTrackAreaSlot::FSlotArguments(MakeUnique<FTrackAreaSlot>(Track)))
```

<a id="sym-210017"></a>

## UE::AnimDatabase::Editor::STrackArea::OnPaint

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1027 · function

```
int32 UE::AnimDatabase::Editor::STrackArea::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1027–1045

```
1030 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
1031 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
1033 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
1035 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
1037   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
1038   Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith(CurWidget.Geometry.GetLayoutBoundingRect());
1039   Объявляет — const int32 ThisWidgetLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, ChildClipRect, OutDrawElements, LayerId + 2, InWidgetStyle, bParentEnabled);
1041   Записывает в LayerId значение FMath::Max(LayerId, ThisWidgetLayerId)
1044 Возвращает LayerId
```

<a id="sym-210018"></a>

## UE::AnimDatabase::Editor::STrackArea::Tick

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1047 · function

```
void UE::AnimDatabase::Editor::STrackArea::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1047–1060

```
1049 Цикл — for (int32 Index = 0; Index < Children.Num();)
1051   Если (!StaticCastSharedRef<SWeakWidget>(Children[Index].GetWidget())->ChildWidgetIsValid())
1053     Вызывает Children.RemoveAt(Index)
1055   Иначе
1057     Операция — ++Index
```

<a id="sym-210019"></a>

## UE::AnimDatabase::Editor::STrackArea::OnArrangeChildren

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1062 · function

```
void UE::AnimDatabase::Editor::STrackArea::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 1062–1089

```
1064 Объявляет — const float Offset = WeakOutliner.IsValid() ? -FTimelineTrack::Height * WeakOutliner.Pin()->GetScrollOffset() : 0.0f;
1066 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
1068   Объявляет — const FTrackAreaSlot& CurChild = Children[ChildIndex];
1070   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
1071   Если (!ArrangedChildren.Accepts(ChildVisibility))
1073     Переходит к следующей итерации — continue;
1076   Объявляет — const FMargin Padding(0, CurChild.GetVerticalOffset() + Offset, 0, 0);
1078   Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(static_cast<float>(AllottedGeometry.GetLocalSize().X), CurChild, Padding, 1.0f, false);
1079   Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(static_cast<float>(AllottedGeometry.GetLocalSize().Y), CurChild, Padding, 1.0f, false);
1081   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( CurChild.GetWidget(), FVector2D(XResult.Offset, YResult.Offset), FVector2D(XResult.Size, YResult.Size) ) )
```

<a id="sym-210020"></a>

## UE::AnimDatabase::Editor::STrackArea::ComputeDesiredSize

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1091 · function

```
FVector2D UE::AnimDatabase::Editor::STrackArea::ComputeDesiredSize(float) const
```

AST · строки 1091–1108

```
1093 Объявляет — FVector2D MaxSize(0.0f, 0.0f);
1094 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
1096   Объявляет — const FTrackAreaSlot& CurChild = Children[ChildIndex];
1098   Объявляет — const EVisibility ChildVisibilty = CurChild.GetWidget()->GetVisibility();
1099   Если (ChildVisibilty != EVisibility::Collapsed)
1101     Объявляет — FVector2D ChildDesiredSize = CurChild.GetWidget()->GetDesiredSize();
1102     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, ChildDesiredSize.X)
1103     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, ChildDesiredSize.Y)
1107 Возвращает MaxSize
```

<a id="sym-210021"></a>

## UE::AnimDatabase::Editor::STrackArea::GetChildren

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1110 · function

```
FChildren * UE::AnimDatabase::Editor::STrackArea::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 1110–1113

```
1112 Возвращает &Children
```

<a id="sym-210022"></a>

## UE::AnimDatabase::Editor::STrackArea::UpdateHoverStates

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1115 · function

```
void UE::AnimDatabase::Editor::STrackArea::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1115–1118

```
1116 Пустое тело функции.
```

<a id="sym-210023"></a>

## UE::AnimDatabase::Editor::STrackArea::OnMouseButtonDown

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1120 · function

```
FReply UE::AnimDatabase::Editor::STrackArea::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1120–1130

```
1122 Объявляет — TSharedPtr<FTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1123 Если (TimeSliderController.IsValid())
1125   Если (TSharedPtr<SOutliner> Outliner = WeakOutliner.Pin())
1125     Вызывает Outliner->ClearSelection()
1126   Вызывает TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
1129 Возвращает FReply::Unhandled()
```

<a id="sym-210024"></a>

## UE::AnimDatabase::Editor::STrackArea::OnMouseButtonUp

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1132 · function

```
FReply UE::AnimDatabase::Editor::STrackArea::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1132–1142

```
1134 Объявляет — TSharedPtr<FTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1135 Если (TimeSliderController.IsValid())
1138   Возвращает WeakTimeSliderController.Pin()->OnMouseButtonUp(*this, MyGeometry, MouseEvent)
1141 Возвращает FReply::Unhandled()
```

<a id="sym-210025"></a>

## UE::AnimDatabase::Editor::STrackArea::OnMouseMove

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1144 · function

```
FReply UE::AnimDatabase::Editor::STrackArea::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1144–1166

```
1146 Вызывает UpdateHoverStates(MyGeometry, MouseEvent)
1148 Объявляет — const TSharedPtr<FTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1149 Если (TimeSliderController.IsValid())
1151   Объявляет — FReply Reply = WeakTimeSliderController.Pin()->OnMouseMove(*this, MyGeometry, MouseEvent);
1154   Если (Reply.IsEventHandled())
1156     Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
1158       Если (TSharedPtr<SOutliner> Outliner = WeakOutliner.Pin())
1158         Вызывает Outliner->ScrollByDelta(static_cast<float>(-MouseEvent.GetCursorDelta().Y))
1162   Возвращает Reply
1165 Возвращает FReply::Unhandled()
```

<a id="sym-210026"></a>

## UE::AnimDatabase::Editor::STrackArea::OnMouseWheel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1168 · function

```
FReply UE::AnimDatabase::Editor::STrackArea::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1168–1186

```
1170 Объявляет — TSharedPtr<FTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1171 Если (TimeSliderController.IsValid())
1173   Объявляет — FReply Reply = WeakTimeSliderController.Pin()->OnMouseWheel(*this, MyGeometry, MouseEvent);
1174   Если (Reply.IsEventHandled())
1176     Возвращает Reply
1179   Объявляет — const float ScrollAmount = -MouseEvent.GetWheelDelta() * GetGlobalScrollAmount();
1180   Если (TSharedPtr<SOutliner> Outliner = WeakOutliner.Pin())
1180     Вызывает Outliner->ScrollByDelta(ScrollAmount)
1182   Возвращает FReply::Handled()
1185 Возвращает FReply::Unhandled()
```

<a id="sym-210027"></a>

## UE::AnimDatabase::Editor::STrackArea::OnMouseLeave

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1188 · function

```
void UE::AnimDatabase::Editor::STrackArea::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1188–1190

```
1189 Пустое тело функции.
```

<a id="sym-210028"></a>

## UE::AnimDatabase::Editor::STrackArea::OnCursorQuery

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1192 · function

```
FCursorReply UE::AnimDatabase::Editor::STrackArea::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1192–1208

```
1194 Если (CursorEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
1196   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
1198 Иначе
1200   Объявляет — TSharedPtr<FTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1201   Если (TimeSliderController.IsValid())
1203     Возвращает TimeSliderController->OnCursorQuery(*this, MyGeometry, CursorEvent)
1207 Возвращает FCursorReply::Unhandled()
```

<a id="sym-210029"></a>

## UE::AnimDatabase::Editor::SOutliner::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1210 · function

```
void UE::AnimDatabase::Editor::SOutliner::Construct(const FArguments & InArgs,const TWeakPtr<FTimelineModel> & InTimelineModel,const TWeakPtr<FTimelineTracksModel> & InTracksModel,const TWeakPtr<STrackArea> & InTrackArea)
```

AST · строки 1210–1253

```
1216 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Collapsed)
1219 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("Outliner")) .FillWidth(1.0f) )
1224 Записывает в TimelineModel значение InTimelineModel
1225 Записывает в TracksModel значение InTracksModel
1226 Вызывает check(TracksModel.IsValid())
1228 Записывает в TrackArea значение InTrackArea
1229 Вызывает TrackArea.Pin()->Empty()
1231 Вызывает STreeView::Construct ( STreeView::FArguments() .TreeItemsSource(&TracksModel.Pin()->GetRootTracks()) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SOutliner::HandleGenerateRow) .OnGetChildren(this, &SOutliner::HandleGetChildren) .OnExpansionChanged(this, &SOutliner::HandleExpansionChanged) .HeaderRow(HeaderRow) .ExternalScrollbar(InArgs._ExternalScrollbar) .AllowOverscroll(EAllowOverscroll::No) )
1245 Перебор — for (const TSharedRef<FTimelineTrack>& Track : TracksModel.Pin()->GetRootTracks())
1247   Вызывает SetItemExpansion(Track, true)
1251 Объявляет — float Offset = 0.0f;
1252 Вызывает UpdateTrackOffsets(TracksModel.Pin()->GetRootTracks(), Offset)
```

<a id="sym-210030"></a>

## UE::AnimDatabase::Editor::SOutliner::HandleGenerateRow

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1255 · function

```
TSharedRef<ITableRow> UE::AnimDatabase::Editor::SOutliner::HandleGenerateRow(TSharedRef<FTimelineTrack> InTrack,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1255–1260

```
1257 Объявляет — TSharedRef<SOutlinerMultiColumnRow> Row = SNew(SOutlinerMultiColumnRow, OwnerTable).Item(InTrack).TimelineModel(TimelineModel);
1258 Вызывает TrackArea.Pin()->AddTrack(Row->TrackItem.ToSharedRef())
1259 Возвращает Row
```

<a id="sym-210031"></a>

## UE::AnimDatabase::Editor::SOutliner::HandleGetChildren

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1262 · function

```
void UE::AnimDatabase::Editor::SOutliner::HandleGetChildren(TSharedRef<FTimelineTrack> Item,TArray<TSharedRef<FTimelineTrack>> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами Item->Children. Сам вызов записан как отдельная инструкция.

AST · строки 1262–1265

```
1264 Вызывает OutChildren.Append(Item->Children)
```

<a id="sym-210032"></a>

## UE::AnimDatabase::Editor::SOutliner::UpdateTrackOffsets

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1267 · function

```
void UE::AnimDatabase::Editor::SOutliner::UpdateTrackOffsets(const TArray<TSharedRef<FTimelineTrack>> & Tracks,float & InOutOffset)
```

AST · строки 1267–1281

```
1269 Объявляет — const int32 TrackNum = Tracks.Num();
1270 Цикл — for (int32 TrackIdx = 0; TrackIdx < TrackNum; TrackIdx++)
1272   Записывает в Tracks[TrackIdx]->Offset значение InOutOffset
1273   Обновляет InOutOffset операцией += с FTimelineTrack::Height
1274   Объявляет — float Offset = InOutOffset;
1275   Вызывает UpdateTrackOffsets(Tracks[TrackIdx]->Children, Offset)
1276   Если (Tracks[TrackIdx]->bIsExpanded)
1278     Записывает в InOutOffset значение Offset
```

<a id="sym-210033"></a>

## UE::AnimDatabase::Editor::SOutliner::HandleExpansionChanged

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1283 · function

```
void UE::AnimDatabase::Editor::SOutliner::HandleExpansionChanged(TSharedRef<FTimelineTrack> InTrack,bool bIsExpanded)
```

AST · строки 1283–1299

```
1285 Записывает в InTrack->bIsExpanded значение bIsExpanded
1288 Перебор — for (const TSharedRef<FTimelineTrack>& Child : InTrack->Children)
1290   Если (Child->bIsExpanded)
1292     Вызывает SetItemExpansion(Child, true)
1297 Объявляет — float Offset = 0.0f;
1298 Вызывает UpdateTrackOffsets(TracksModel.Pin()->GetRootTracks(), Offset)
```

<a id="sym-210034"></a>

## UE::AnimDatabase::Editor::SOutliner::ScrollByDelta

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1301 · function

```
void UE::AnimDatabase::Editor::SOutliner::ScrollByDelta(float DeltaInSlateUnits)
```

AST · строки 1301–1304

```
1303 Вызывает ScrollBy(GetCachedGeometry(), DeltaInSlateUnits, EAllowOverscroll::No)
```

<a id="sym-210035"></a>

## UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::DECLARE_DELEGATE_OneParam

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1310 · prototype

```
UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::DECLARE_DELEGATE_OneParam(FOnCustomPlaybackRateChanged,float)
```

Явное объявление · строки 1310–1310

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomPlaybackRateChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-210036"></a>

## UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1312 · function

```
UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::SLATE_BEGIN_ARGS(SCustomPlaybackRateSetting)
```

AST · строки 1312–1312

```
1312 Пустое тело функции.
```

<a id="sym-210037"></a>

## UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::SLATE_ATTRIBUTE

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1313 · function

```
UE::AnimDatabase::Editor::SCustomPlaybackRateSetting::SLATE_ATTRIBUTE(float,CustomPlaybackRate)
```

Границы Ctags · строки 1313–1351

```
1319 Записывает в PlaybackRate значение InArgs._CustomPlaybackRate
1320 Записывает в OnCustomPlaybackRateChanged значение InArgs._OnCustomPlaybackRateChanged
1322 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .FillWidth(1.0) [ SNew(STextBlock).Text(LOCTEXT("AnimationCustomPlaybackRateLabel", "Custom")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("AnimationCustomPlaybackRate", "Set Custom Playback Rate.")) .MinValue(0.f) .MaxSliderValue(10.f) .SupportDynamicSliderMaxValue(true) .Value(PlaybackRate) .OnValueChanged(OnCustomPlaybackRateChanged) ] ] ]
```

<a id="sym-210038"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1370 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_BEGIN_ARGS(STimelineTransportControls)
```

AST · строки 1370–1370

```
1370 Пустое тело функции.
```

<a id="sym-210039"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1371 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS()
```

Границы Ctags · строки 1371–1520

```
1375 Записывает в Model значение InModel
1379 Объявляет — static TStaticArray<FText, 8> PlaybackRateStrings { LOCTEXT("PlaybackRateOneTenth", "x0.1"), LOCTEXT("PlaybackRateOneQuarter", "x0.25"), LOCTEXT("PlaybackRateHalf", "x0.5"), LOCTEXT("PlaybackRateThreeQuarters", "x0.75"), LOCTEXT("PlaybackRateNormal", "x1.0"), LOCTEXT("PlaybackRateDouble", "x2.0"), LOCTEXT("PlaybackRateFiveTimes", "x5.0"), LOCTEXT("PlaybackRateTenTimes", "x10.0"), };
1393 Объявляет — static TStaticArray<float, 8> PlaybackRateValues = { 0.1f, 0.25f, 0.5f, 0.75f, 1.0f, 2.0f, 5.0f, 10.0f };
1397 Объявляет — FMenuBuilder PlaybackMenuBuilder(true, nullptr, TSharedPtr<FExtender>(), false, &FCoreStyle::Get());
1399 Вызывает PlaybackMenuBuilder.BeginSection(TEXT("PlaybackRateControlSection"), LOCTEXT("PlaybackSectionTitle", "Playback Rate"))
1401 Объявляет — const int32 PlaybackRateNum = PlaybackRateStrings.Num();
1403 Цикл — for (int32 PlaybackRateIdx = 0; PlaybackRateIdx < PlaybackRateNum; PlaybackRateIdx++)
1405   Вызывает PlaybackMenuBuilder.AddMenuEntry( PlaybackRateStrings[PlaybackRateIdx], FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([PlaybackRateIdx, InModel]() { if (InModel.IsValid()) { InModel.Pin()->SetTimelinePlaybackRate(PlaybackRateValues[PlaybackRateIdx]); InModel.Pin()->SetTimelineUseCustomPlaybackRate(false); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([PlaybackRateIdx, InModel]() { return InModel.IsValid() ? (!InModel.Pin()->GetTimelineUseCustomPlaybackRate() && InModel.Pin()->GetTimelinePlaybackRate() == PlaybackRateValues[PlaybackRateIdx]) : false; })), NAME_None, EUserInterfaceActionType::RadioButton)
1423 Объявляет — TSharedPtr<SWidget> AnimPlaybackRateWidget = SNew(SCustomPlaybackRateSetting) .CustomPlaybackRate_Lambda( [InModel]() { return InModel.IsValid() ? InModel.Pin()->GetTimelineCustomPlaybackRate() : 1.0f; } ) .OnCustomPlaybackRateChanged_Lambda( [InModel](float InCustomPlaybackRate) { if (InModel.IsValid()) { InModel.Pin()->SetTimelineCustomPlaybackRate(InCustomPlaybackRate); } } );
1438 Вызывает PlaybackMenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([InModel]() { if (InModel.IsValid()) { InModel.Pin()->SetTimelineUseCustomPlaybackRate(true); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InModel]() { return InModel.IsValid() ? InModel.Pin()->GetTimelineUseCustomPlaybackRate() : false; })), AnimPlaybackRateWidget.ToSharedRef(), NAME_None, FText(), EUserInterfaceActionType::RadioButton)
1454 Вызывает PlaybackMenuBuilder.EndSection()
1459 Объявляет — const TAttribute<FText> ComboLabel = TAttribute<FText>::CreateLambda([InModel]() { const float PlaybackRate = InModel.IsValid() ? InModel.Pin()->GetTimelinePlaybackRate() : 1.0f; const int32 PlaybackRateNum = PlaybackRateStrings.Num(); for (int32 PlaybackRateIdx = 0; PlaybackRateIdx < PlaybackRateNum - 1; PlaybackRateIdx++) { if (PlaybackRate == PlaybackRateValues[PlaybackRateIdx]) { return PlaybackRateStrings[PlaybackRateIdx]; } } const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions().SetMinimumFractionalDigits(2).SetMaximumFractionalDigits(2); return FText::Format(LOCTEXT("AnimDatabaseDatabasePlaybackMenuLabelCustom", "x{0}"), FText::AsNumber(PlaybackRate, &FormatOptions)); } );
1480 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
1482 Объявляет — FTransportControlArgs TransportControlArgs;
1483 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_Forward)
1484 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_Forward_Step)
1485 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_Backward_Step)
1486 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_Forward_End)
1487 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_Backward_End)
1488 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &STimelineTransportControls::GetPlaybackMode)
1489 Записывает в TransportControlArgs.OnGetLooping значение FOnGetLooping::CreateSP(this, &STimelineTransportControls::GetLooping)
1490 Записывает в TransportControlArgs.OnToggleLooping значение FOnClicked::CreateSP(this, &STimelineTransportControls::OnClick_ToggleLooping)
1492 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .FillWidth(1.0) [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) .MinWidth(100.0f) [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock).Text(ComboLabel) ] .MenuContent() [ PlaybackMenuBuilder.MakeWidget() ] ] ]
```

<a id="sym-210040"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10702

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1409 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10702()
```

Лямбда AST · строки 1409–1416

```
1409 Захват лямбды — [PlaybackRateIdx, InModel]
1411 Если (InModel.IsValid())
1413   Вызывает InModel.Pin()->SetTimelinePlaybackRate(PlaybackRateValues[PlaybackRateIdx])
1414   Вызывает InModel.Pin()->SetTimelineUseCustomPlaybackRate(false)
```

<a id="sym-210041"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10802

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1418 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10802()
```

Лямбда AST · строки 1418–1418

```
1418 Захват лямбды — [PlaybackRateIdx, InModel]
1418 Возвращает InModel.IsValid() ? (!InModel.Pin()->GetTimelineUseCustomPlaybackRate() && InModel.Pin()->GetTimelinePlaybackRate() == PlaybackRateValues[PlaybackRateIdx]) : false
```

<a id="sym-210042"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10902

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1427 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10902()
```

Лямбда AST · строки 1427–1429

```
1426 Захват лямбды — [InModel]
1428 Возвращает InModel.IsValid() ? InModel.Pin()->GetTimelineCustomPlaybackRate() : 1.0f
```

<a id="sym-210043"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10a02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1433 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10a02(float InCustomPlaybackRate)
```

Лямбда AST · строки 1433–1435

```
1432 Захват лямбды — [InModel]
1434 Если (InModel.IsValid())
1434   Вызывает InModel.Pin()->SetTimelineCustomPlaybackRate(InCustomPlaybackRate)
```

<a id="sym-210044"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10b02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1439 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10b02()
```

Лямбда AST · строки 1439–1446

```
1439 Захват лямбды — [InModel]
1441 Если (InModel.IsValid())
1443   Вызывает InModel.Pin()->SetTimelineUseCustomPlaybackRate(true)
```

<a id="sym-210045"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10c02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1448 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10c02()
```

Лямбда AST · строки 1448–1448

```
1448 Захват лямбды — [InModel]
1448 Возвращает InModel.IsValid() ? InModel.Pin()->GetTimelineUseCustomPlaybackRate() : false
```

<a id="sym-210046"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10d02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1460 · function

```
UE::AnimDatabase::Editor::STimelineTransportControls::SLATE_END_ARGS::__anon5cf853c10d02()
```

Лямбда AST · строки 1460–1475

```
1459 Захват лямбды — [InModel]
1461 Объявляет — const float PlaybackRate = InModel.IsValid() ? InModel.Pin()->GetTimelinePlaybackRate() : 1.0f;
1463 Объявляет — const int32 PlaybackRateNum = PlaybackRateStrings.Num();
1465 Цикл — for (int32 PlaybackRateIdx = 0; PlaybackRateIdx < PlaybackRateNum - 1; PlaybackRateIdx++)
1467   Если (PlaybackRate == PlaybackRateValues[PlaybackRateIdx])
1469     Возвращает PlaybackRateStrings[PlaybackRateIdx]
1473 Объявляет — const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions().SetMinimumFractionalDigits(2).SetMaximumFractionalDigits(2);
1474 Возвращает FText::Format(LOCTEXT("AnimDatabaseDatabasePlaybackMenuLabelCustom", "x{0}"), FText::AsNumber(PlaybackRate, &FormatOptions))
```

<a id="sym-210047"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::SetModel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1522 · function

```
void UE::AnimDatabase::Editor::STimelineTransportControls::SetModel(TWeakPtr<FTimelineModel> InModel)
```

Выполняет присваивание Model из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1522–1522

```
1522 Записывает в Model значение InModel
```

<a id="sym-210048"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward_Step

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1526 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward_Step() const
```

AST · строки 1526–1534

```
1528 Если (Model.IsValid())
1530   Вызывает Model.Pin()->OnTransportStepForward()
1531   Возвращает FReply::Handled()
1533 Возвращает FReply::Unhandled()
```

<a id="sym-210049"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward_End

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1536 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward_End() const
```

AST · строки 1536–1544

```
1538 Если (Model.IsValid())
1540   Вызывает Model.Pin()->OnTransportToEndFrame()
1541   Возвращает FReply::Handled()
1543 Возвращает FReply::Unhandled()
```

<a id="sym-210050"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Backward_Step

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1546 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Backward_Step() const
```

AST · строки 1546–1554

```
1548 Если (Model.IsValid())
1550   Вызывает Model.Pin()->OnTransportStepBackward()
1551   Возвращает FReply::Handled()
1553 Возвращает FReply::Unhandled()
```

<a id="sym-210051"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Backward_End

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1556 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Backward_End() const
```

AST · строки 1556–1564

```
1558 Если (Model.IsValid())
1560   Вызывает Model.Pin()->OnTransportToStartFrame()
1561   Возвращает FReply::Handled()
1563 Возвращает FReply::Unhandled()
```

<a id="sym-210052"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1566 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_Forward() const
```

AST · строки 1566–1574

```
1568 Если (Model.IsValid())
1570   Вызывает Model.Pin()->OnTransportPlayPressed()
1571   Возвращает FReply::Handled()
1573 Возвращает FReply::Unhandled()
```

<a id="sym-210053"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_ToggleLooping

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1576 · function

```
FReply UE::AnimDatabase::Editor::STimelineTransportControls::OnClick_ToggleLooping() const
```

AST · строки 1576–1584

```
1578 Если (Model.IsValid())
1580   Вызывает Model.Pin()->SetLooping(!Model.Pin()->GetLooping())
1581   Возвращает FReply::Handled()
1583 Возвращает FReply::Unhandled()
```

<a id="sym-210054"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::GetPlaybackMode

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1586 · function

```
EPlaybackMode::Type UE::AnimDatabase::Editor::STimelineTransportControls::GetPlaybackMode() const
```

AST · строки 1586–1593

```
1588 Если (Model.IsValid())
1590   Возвращает Model.Pin()->GetTransportPlaybackMode()
1592 Возвращает EPlaybackMode::Stopped
```

<a id="sym-210055"></a>

## UE::AnimDatabase::Editor::STimelineTransportControls::GetLooping

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1595 · function

```
bool UE::AnimDatabase::Editor::STimelineTransportControls::GetLooping() const
```

AST · строки 1595–1602

```
1597 Если (Model.IsValid())
1599   Возвращает Model.Pin()->GetLooping()
1601 Возвращает false
```

<a id="sym-210056"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1615 · function

```
UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 1615–1620

```
1617 Объявляет — const float ViewInputRange = InViewInput.Size<double>();
1618 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
1619 Записывает в PixelsPerInput значение ViewInputRange > 0 ? (InWidgetSize.X / ViewInputRange) : 0
```

<a id="sym-210057"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::LocalXToInput

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1623 · function

```
double UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 1623–1626

```
1625 Возвращает PixelsPerInput > 0 ? (ScreenX / PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-210058"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::InputToLocalX

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1629 · function

```
float UE::AnimDatabase::Editor::FTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 1629–1632

```
1631 Возвращает (Input - ViewStart) * PixelsPerInput
```

<a id="sym-210059"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::FTimeSliderController

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1635 · function

```
UE::AnimDatabase::Editor::FTimeSliderController::FTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FTimelineModel> InWeakModel,TWeakPtr<STimeline> InWeakTimeline)
```

AST · строки 1635–1648

```
1636 Инициализирует — : WeakModel(InWeakModel) , WeakTimeline(InWeakTimeline) , TimeSliderArgs(InArgs) , DistanceDragged(0.0f) , MouseDragType(DRAG_NONE) , bPanning(false) , DraggedTimeIndex(INDEX_NONE)
1644 Записывает в ScrubFillBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"))
1645 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleUp"))
1646 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleDown"))
1647 Записывает в EditableTimeBrush значение FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-210060"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetModel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1650 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetModel(TWeakPtr<FTimelineModel> InModel)
```

AST · строки 1650–1659

```
1652 Записывает в WeakModel значение InModel
1653 Если (WeakTimeline.IsValid())
1655   Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([this]() { return WeakModel.IsValid() ? WeakModel.Pin()->GetTimelineFrameTime() : FFrameTime(0); })
1656   Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([this]() { return WeakModel.IsValid() ? WeakModel.Pin()->GetTimelinePlaybackRangeFrames() : TRange<FFrameNumber>(0, 0); })
1657   Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([this]() { return WeakModel.IsValid() ? WeakModel.Pin()->GetTimelineWorkingRangeTimes() : FAnimatedRange(0.0, 0.0); })
```

<a id="sym-210061"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c10e02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1655 · function

```
UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c10e02()
```

Лямбда AST · строки 1655–1655

```
1655 Захват лямбды — [this]
1655 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetTimelineFrameTime() : FFrameTime(0)
```

<a id="sym-210062"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c10f02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1656 · function

```
UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c10f02()
```

Лямбда AST · строки 1656–1656

```
1656 Захват лямбды — [this]
1656 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetTimelinePlaybackRangeFrames() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-210063"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c11002

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1657 · function

```
UE::AnimDatabase::Editor::FTimeSliderController::SetModel::__anon5cf853c11002()
```

Лямбда AST · строки 1657–1657

```
1657 Захват лямбды — [this]
1657 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetTimelineWorkingRangeTimes() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-210064"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::ComputeFrameTimeFromMouse

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1661 · function

```
FFrameTime UE::AnimDatabase::Editor::FTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 1661–1666

```
1663 Объявляет — const FVector2D CursorPos = Geometry.AbsoluteToLocal(ScreenSpacePosition);
1664 Объявляет — const double MouseValue = RangeToScreen.LocalXToInput(CursorPos.X);
1665 Возвращает MouseValue * GetTickResolution()
```

<a id="sym-210065"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::GetHitTestScrubberPixelRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1668 · function

```
FTimeSliderController::FScrubPixelRange UE::AnimDatabase::Editor::FTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 1668–1672

```
1670 Объявляет — static const float DragToleranceSlateUnits = 2.0f, MouseTolerance = 2.0f;
1671 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-210066"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::GetScrubberPixelRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1674 · function

```
FTimeSliderController::FScrubPixelRange UE::AnimDatabase::Editor::FTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 1674–1677

```
1676 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen)
```

<a id="sym-210067"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::GetScrubberPixelRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1679 · function

```
FTimeSliderController::FScrubPixelRange UE::AnimDatabase::Editor::FTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 1679–1707

```
1681 Объявляет — const FFrameNumber Frame = ScrubTime.FloorToFrame();
1682 Объявляет — float StartPixel = RangeToScreen.InputToLocalX(Frame / Resolution);
1683 Объявляет — float EndPixel = RangeToScreen.InputToLocalX((Frame + 1) / Resolution);
1685 Объявляет — const float RoundedStartPixel = FMath::RoundToInt(StartPixel);
1686 Обновляет EndPixel операцией -= с (StartPixel - RoundedStartPixel)
1688 Записывает в StartPixel значение RoundedStartPixel
1689 Записывает в EndPixel значение FMath::Max(EndPixel, StartPixel + 1)
1691 Объявляет — const float MinScrubSize = 14.0f;
1692 Объявляет — FScrubPixelRange Range;
1693 Записывает в Range.bClamped значение EndPixel - StartPixel < MinScrubSize
1694 Записывает в Range.Range значение TRange<float>(StartPixel, EndPixel)
1695 Если (Range.bClamped)
1697   Записывает в Range.HandleRange значение TRange<float>( (StartPixel + EndPixel - MinScrubSize) * 0.5f, (StartPixel + EndPixel + MinScrubSize) * 0.5f)
1701 Иначе
1703   Записывает в Range.HandleRange значение Range.Range
1706 Возвращает Range
```

<a id="sym-210068"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::DrawTicks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1731 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 1731–1823

```
1733 Объявляет — TSharedPtr<STimeline> Timeline = WeakTimeline.Pin();
1734 Если (!Timeline.IsValid())
1736   Завершает вызов без значения
1739 Если (!FMath::IsFinite(ViewRange.GetLowerBoundValue()) || !FMath::IsFinite(ViewRange.GetUpperBoundValue()))
1741   Завершает вызов без значения
1744 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
1745 Объявляет — const FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
1746 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
1748 Объявляет — double MajorGridStep = 0.0;
1749 Объявляет — int32 MinorDivisions = 0;
1750 Если (!Timeline->GetGridMetrics(InArgs.AllottedGeometry.Size.X, MajorGridStep, MinorDivisions))
1752   Завершает вызов без значения
1755 Если (InArgs.bOnlyDrawMajorTicks)
1757   Записывает в MinorDivisions значение 0
1760 Объявляет — TArray<FVector2D> LinePoints;
1761 Вызывает LinePoints.SetNumUninitialized(2)
1763 Объявляет — const bool bAntiAliasLines = false;
1764 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
1765 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
1767 Объявляет — FString FrameString;
1768 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
1770   Объявляет — const float MajorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine);
1772   Записывает в LinePoints[0] значение FVector2D(MajorLinePx, InArgs.TickOffset)
1773   Записывает в LinePoints[1] значение FVector2D(MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight)
1776   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
1786   Если (!InArgs.bOnlyDrawMajorTicks)
1788     Записывает в FrameString значение TimeSliderArgs.NumericTypeInterface->ToString((CurrentMajorLine * FrameResolution).RoundToFrame().Value)
1791     Объявляет — const FVector2D TextOffset(MajorLinePx + 5.0f, InArgs.bMirrorLabels ? 3.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight + 3.0f)));
1792     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer + 1, InArgs.AllottedGeometry.ToPaintGeometry(InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor * 0.65f )
1803   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
1806     Объявляет — const float MinorTickHeight = ((MinorDivisions % 2 == 0) && (Step % (MinorDivisions / 2)) == 0) ? 6.0f : 2.0f;
1807     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine + Step * MajorGridStep / MinorDivisions);
1809     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - MinorTickHeight))
1810     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
1813     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines)
```

<a id="sym-210069"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnPaintTimeSlider

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1825 · function

```
int32 UE::AnimDatabase::Editor::FTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1825–1928

```
1827 Объявляет — const bool bEnabled = bParentEnabled;
1828 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1829 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
1830 Объявляет — const TRange<FFrameNumber> LocalPlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1831 Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
1832 Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
1833 Объявляет — const float LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
1835 Если (LocalSequenceLength > 0)
1837   Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
1840   Объявляет — const float MajorTickHeight = 9.0f;
1841   Объявляет — FDrawTickArgs Args;
1843   Записывает в Args.AllottedGeometry значение AllottedGeometry
1844   Записывает в Args.bMirrorLabels значение bMirrorLabels
1845   Записывает в Args.bOnlyDrawMajorTicks значение false
1846   Записывает в Args.TickColor значение FLinearColor::White
1847   Записывает в Args.CullingRect значение MyCullingRect
1848   Записывает в Args.DrawEffects значение DrawEffects
1849   Записывает в Args.StartLayer значение LayerId
1850   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs(AllottedGeometry.Size.Y - MajorTickHeight)
1851   Записывает в Args.MajorTickHeight значение MajorTickHeight
1853   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, Args)
1856   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.0f);
1861   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
1863   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
1864   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
1867   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
1868   Объявляет — const float HandleEnd = HandleStart + 13.0f;
1870   Объявляет — const int32 ArrowLayer = LayerId + 2;
1871   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleEnd - HandleStart, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(HandleStart, 0)));
1872   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
1874   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
1875   Обновляет ScrubColor.B операцией *= с 0.1f
1876   Обновляет ScrubColor.G операцией *= с 0.2f
1879   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
1881   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor)
1891   Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().AsDecimal());
1893   Если (GetDefault<UPersonaOptions>()->bTimelineDisplayPercentage)
1895     Объявляет — const double FrameTime = TimeSliderArgs.ScrubPosition.Get().AsDecimal();
1896     Объявляет — const int32 FrameRangeMin = LocalPlaybackRange.GetLowerBoundValue().Value;
1897     Объявляет — const int32 FrameRangeMax = LocalPlaybackRange.GetUpperBoundValue().Value;
1898     Объявляет — const double Percentage = FMath::Clamp((FrameTime - FrameRangeMin) / (FrameRangeMax - FrameRangeMin), 0.0, 1.0);
1899     Объявляет — FNumberFormattingOptions Options;
1900     Записывает в Options.MaximumFractionalDigits значение 2
1901     Обновляет FrameString операцией += с TEXT(" (") + FText::AsPercent(Percentage, &Options).ToString() + TEXT(")")
1904   Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
1905   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1906   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
1909   Объявляет — static const float TextOffsetPx = 2.0f;
1910   Объявляет — const bool bDrawLeft = (AllottedGeometry.Size.X - HandleEnd) < (TextSize.X + 14.0f) - TextOffsetPx;
1911   Объявляет — const float TextPosition = bDrawLeft ? HandleStart - TextSize.X - TextOffsetPx : HandleEnd + TextOffsetPx;
1912   Объявляет — const FVector2D TextOffset(TextPosition, Args.bMirrorLabels ? TextSize.Y - 6.f : Args.AllottedGeometry.Size.Y - (Args.MajorTickHeight + TextSize.Y));
1914   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer + 1, Args.AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor)
1924   Возвращает ArrowLayer
1927 Возвращает LayerId
```

<a id="sym-210070"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::DrawSelectionRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1930 · function

```
int32 UE::AnimDatabase::Editor::FTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 1930–1969

```
1932 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
1934 Если (!SelectionRange.IsEmpty() && SelectionRange.HasLowerBound() && SelectionRange.HasUpperBound())
1936   Объявляет — const float SelectionRangeL = RangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue()) - 1;
1937   Объявляет — const float SelectionRangeR = RangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) + 1;
1938   Объявляет — const auto DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
1940   Если (Args.SolidFillOpacity > 0.f)
1942     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(SelectionRangeR - SelectionRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(Args.SolidFillOpacity))
1951   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, DrawColor)
1959   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, DrawColor)
1968 Возвращает LayerId + 1
```

<a id="sym-210071"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::DrawPlaybackRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 1971 · function

```
int32 UE::AnimDatabase::Editor::FTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 1971–2022

```
1973 Если (!TimeSliderArgs.PlaybackRange.IsSet())
1975   Возвращает LayerId
1978 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1979 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1980 Объявляет — const float PlaybackRangeL = RangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
1981 Объявляет — const float PlaybackRangeR = RangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1;
1983 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
1984 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeL, 0.0f))), Args.StartBrush, ESlateDrawEffect::None, FColor(32, 128, 32, OpacityBlend) // 120, 75, 50 (HSV) )
1993 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeR - Args.BrushWidth, 0.0f))), Args.EndBrush, ESlateDrawEffect::None, FColor(128, 32, 32, OpacityBlend) // 0, 75, 50 (HSV) )
2003 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(PlaybackRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(0.f, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.0f) )
2012 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - PlaybackRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeR, 0.0f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.0f) )
2021 Возвращает LayerId + 1
```

<a id="sym-210072"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnMouseButtonDown

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2024 · function

```
FReply UE::AnimDatabase::Editor::FTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2024–2029

```
2026 Записывает в DistanceDragged значение 0
2027 Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
2028 Возвращает FReply::Unhandled()
```

<a id="sym-210073"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnMouseButtonUp

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2031 · function

```
FReply UE::AnimDatabase::Editor::FTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2031–2082

```
2033 Объявляет — const bool bHandleLeftMouseButton = (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && WidgetOwner.HasMouseCapture();
2034 Объявляет — const bool bHandleRightMouseButton = (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton) && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom;
2036 Объявляет — const FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
2037 Объявляет — const FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
2039 Если (bHandleRightMouseButton)
2041   Если (!bPanning && DistanceDragged == 0.0f)
2043     Возвращает WeakTimeline.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
2046   Записывает в bPanning значение false
2047   Записывает в DistanceDragged значение 0.0f
2049   Возвращает FReply::Handled().ReleaseMouseCapture()
2051 Иначе
2051   Если (bHandleLeftMouseButton)
2053     Если (MouseDragType == DRAG_PLAYBACK_START)
2055       Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
2057     Иначе
2057       Если (MouseDragType == DRAG_PLAYBACK_END)
2059         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
2061       Иначе
2061         Если (MouseDragType == DRAG_SELECTION_START)
2063           Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
2065         Иначе
2065           Если (MouseDragType == DRAG_SELECTION_END)
2067             Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
2069           Иначе
2071             Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
2073             Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
2076     Записывает в MouseDragType значение DRAG_NONE
2077     Записывает в DistanceDragged значение 0.0f
2078     Возвращает FReply::Handled().ReleaseMouseCapture()
2081 Возвращает FReply::Unhandled()
```

<a id="sym-210074"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnMouseMove

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2084 · function

```
FReply UE::AnimDatabase::Editor::FTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2084–2204

```
2086 Объявляет — const bool bHandleLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
2087 Объявляет — const bool bHandleRightMouseButton = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
2089 Если (bHandleRightMouseButton)
2091   Если (!bPanning)
2093     Обновляет DistanceDragged операцией += с FMath::Abs(MouseEvent.GetCursorDelta().X)
2094     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
2096       Записывает в bPanning значение true
2099   Иначе
2101     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
2102     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
2103     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
2105     Объявляет — const FScrubRangeToScreen ScaleInfo(LocalViewRange, MyGeometry.Size);
2106     Объявляет — const FVector2D ScreenDelta = MouseEvent.GetCursorDelta();
2107     Объявляет — const double InputDeltaX = ScreenDelta.X / ScaleInfo.PixelsPerInput;
2108     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDeltaX;
2109     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDeltaX;
2111     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
2112     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
2115 Иначе
2115   Если (bHandleLeftMouseButton)
2117     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
2118     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, MyGeometry.Size);
2119     Обновляет DistanceDragged операцией += с FMath::Abs(MouseEvent.GetCursorDelta().X)
2121     Если (MouseDragType == DRAG_NONE)
2123       Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
2125         Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition, RangeToScreen, false);
2127         Объявляет — const FFrameRate FrameResolution = GetTickResolution();
2128         Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
2129         Объявляет — const float MouseDownPixel = RangeToScreen.InputToLocalX(MouseDownFree / FrameResolution);
2130         Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(MouseDownPixel);
2132         Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
2133         Объявляет — TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
2136         Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, MouseDownPixel))
2139           Записывает в MouseDragType значение DRAG_SELECTION_END
2140           Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
2142         Иначе
2142           Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, MouseDownPixel))
2145             Записывает в MouseDragType значение DRAG_SELECTION_START
2146             Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
2148           Иначе
2148             Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, MouseDownPixel))
2151               Записывает в MouseDragType значение DRAG_PLAYBACK_END
2152               Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
2154             Иначе
2154               Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, MouseDownPixel))
2157                 Записывает в MouseDragType значение DRAG_PLAYBACK_START
2158                 Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
2160               Иначе
2162                 Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
2163                 Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
2167     Иначе
2169       Объявляет — const FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
2172       Если (MouseDragType == DRAG_PLAYBACK_START)
2174         Вызывает SetPlaybackRangeStart(MouseTime.FrameNumber)
2177       Иначе
2177         Если (MouseDragType == DRAG_PLAYBACK_END)
2179           Вызывает SetPlaybackRangeEnd(MouseTime.FrameNumber - 1)
2181         Иначе
2181           Если (MouseDragType == DRAG_SELECTION_START)
2183             Вызывает SetSelectionRangeStart(MouseTime.FrameNumber)
2186           Иначе
2186             Если (MouseDragType == DRAG_SELECTION_END)
2188               Вызывает SetSelectionRangeEnd(MouseTime.FrameNumber)
2190             Иначе
2190               Если (MouseDragType == DRAG_SCRUBBING_TIME)
2193                 Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/true)
2198 Если (DistanceDragged != 0.f && (bHandleLeftMouseButton || bHandleRightMouseButton))
2200   Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
2203 Возвращает FReply::Handled()
```

<a id="sym-210075"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::CommitScrubPosition

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2206 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

AST · строки 2206–2216

```
2209 Если (!TimeSliderArgs.ScrubPosition.IsBound())
2211   Вызывает TimeSliderArgs.ScrubPosition.Set(NewValue)
2215 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(NewValue, bIsScrubbing, /*bEvaluate*/ true)
```

<a id="sym-210076"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnMouseWheel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2218 · function

```
FReply UE::AnimDatabase::Editor::FTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2218–2236

```
2220 Если (TimeSliderArgs.AllowZoom && MouseEvent.IsControlDown())
2222   Объявляет — const float MouseFractionX = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X;
2223   Объявляет — const float ZoomDelta = -0.2f * MouseEvent.GetWheelDelta();
2224   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
2226     Возвращает FReply::Handled()
2229 Иначе
2229   Если (MouseEvent.IsShiftDown())
2231     Вызывает PanByDelta(-MouseEvent.GetWheelDelta())
2232     Возвращает FReply::Handled()
2235 Возвращает FReply::Unhandled()
```

<a id="sym-210077"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnCursorQuery

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2238 · function

```
FCursorReply UE::AnimDatabase::Editor::FTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 2238–2268

```
2240 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
2241 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
2242 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
2243 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
2244 Объявляет — const float HitTestPixel = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X;
2245 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
2246 Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(HitTestPixel);
2248 Если (MouseDragType == DRAG_SCRUBBING_TIME)
2250   Возвращает FCursorReply::Unhandled()
2254 Если ((MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (MouseDragType == DRAG_TIME) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, HitTestPixel)))
2264   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
2267 Возвращает FCursorReply::Unhandled()
```

<a id="sym-210078"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::OnPaintViewArea

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2270 · function

```
int32 UE::AnimDatabase::Editor::FTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 2270–2332

```
2272 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
2274 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
2275 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
2277 Если (Args.PlaybackRangeArgs.IsSet())
2279   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
2280   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
2281   Записывает в PaintArgs.SolidFillOpacity значение 0.2f
2282   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
2285 Если (Args.bDisplayTickLines)
2287   Объявляет — static FLinearColor TickColor(0.1f, 0.1f, 0.1f, 0.3f);
2290   Объявляет — FDrawTickArgs DrawTickArgs;
2292   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
2293   Записывает в DrawTickArgs.bMirrorLabels значение false
2294   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
2295   Записывает в DrawTickArgs.TickColor значение TickColor
2296   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
2297   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
2299   Записывает в DrawTickArgs.StartLayer значение LayerId - 1
2301   Записывает в DrawTickArgs.TickOffset значение 0.0f
2302   Записывает в DrawTickArgs.MajorTickHeight значение AllottedGeometry.Size.Y
2305   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs)
2308 Если (Args.bDisplayScrubPosition)
2311   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
2313   Объявляет — TArray<FVector2D> LinePoints;
2315   Вызывает LinePoints.AddUninitialized(2)
2316   Записывает в LinePoints[0] значение FVector2D(0.0f, 0.0f)
2317   Записывает в LinePoints[1] значение FVector2D(0.0f, FMath::FloorToFloat(AllottedGeometry.Size.Y))
2320   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f))), LinePoints, DrawEffects, FLinearColor(1.0f, 1.0f, 1.0f, 0.5f), false )
2331 Возвращает LayerId
```

<a id="sym-210079"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::GetFrameTimeFromMouse

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2334 · function

```
FFrameTime UE::AnimDatabase::Editor::FTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

AST · строки 2334–2338

```
2336 Объявляет — const FScrubRangeToScreen ScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), Geometry.Size);
2337 Возвращает ComputeFrameTimeFromMouse(Geometry, ScreenSpacePosition, ScrubRangeToScreen)
```

<a id="sym-210080"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::ClampViewRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2340 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::ClampViewRange(const double NewRangeMin,const double NewRangeMax)
```

AST · строки 2340–2361

```
2342 Объявляет — bool bNeedsClampSet = false;
2343 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
2344 Если (NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue())
2346   Записывает в NewClampRangeMin значение NewRangeMin
2347   Записывает в bNeedsClampSet значение true
2350 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
2351 Если (NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue())
2353   Записывает в NewClampRangeMax значение NewRangeMax
2354   Записывает в bNeedsClampSet значение true
2357 Если (bNeedsClampSet)
2359   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-210081"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetViewRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2363 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 2363–2390

```
2366 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
2367 Объявляет — TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
2369 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
2371   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
2373     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
2376 Иначе
2376   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
2378     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
2382 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
2383 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(NewRange, Interpolation)
2385 Если (!TimeSliderArgs.ViewRange.IsBound())
2388   Вызывает TimeSliderArgs.ViewRange.Set(NewRange)
```

<a id="sym-210082"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetClampRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2392 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 2392–2403

```
2394 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
2396 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
2398 Если (!TimeSliderArgs.ClampRange.IsBound())
2401   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-210083"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetPlayRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2405 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 2405–2415

```
2407 Вызывает check(RangeDuration >= 0)
2408 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
2409 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
2410 Если (!TimeSliderArgs.PlaybackRange.IsBound())
2413   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

<a id="sym-210084"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::ZoomByDelta

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2417 · function

```
bool UE::AnimDatabase::Editor::FTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 2417–2435

```
2419 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
2420 Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
2421 Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
2422 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
2423 Объявляет — const double OutputChange = OutputViewSize * InDelta;
2425 Объявляет — double NewViewOutputMin = LocalViewRangeMin - FMath::CeilToFloat(OutputChange * MousePositionFraction);
2426 Объявляет — double NewViewOutputMax = LocalViewRangeMax + FMath::CeilToFloat(OutputChange * (1.0f - MousePositionFraction));
2427 Если (NewViewOutputMin < NewViewOutputMax)
2429   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
2430   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
2431   Возвращает true
2434 Возвращает false
```

<a id="sym-210085"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::PanByDelta

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2437 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::PanByDelta(float InDelta)
```

AST · строки 2437–2453

```
2440 Объявляет — const float ScrollPanFraction = 0.1f;
2441 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
2442 Объявляет — const double CurrentMin = LocalViewRange.GetLowerBoundValue();
2443 Объявляет — const double CurrentMax = LocalViewRange.GetUpperBoundValue();
2446 Обновляет InDelta операцией *= с ScrollPanFraction * (CurrentMax - CurrentMin)
2448 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
2449 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
2451 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
2452 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-210086"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::HitTestRangeStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2455 · function

```
bool UE::AnimDatabase::Editor::FTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 2455–2470

```
2457 Если (Range.HasLowerBound())
2459   Объявляет — static const float BrushSizeInStateUnits = 6.0f;
2460   Объявляет — static const float DragToleranceSlateUnits = 2.0f;
2461   Объявляет — static const float MouseTolerance = 2.0f;
2462   Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
2465   Возвращает (HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits) && (HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits)
2469 Возвращает false
```

<a id="sym-210087"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::HitTestRangeEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2472 · function

```
bool UE::AnimDatabase::Editor::FTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 2472–2487

```
2474 Если (Range.HasUpperBound())
2476   Объявляет — static const float BrushSizeInStateUnits = 6.0f;
2477   Объявляет — static const float DragToleranceSlateUnits = 2.0f;
2478   Объявляет — static const float MouseTolerance = 2.0f;
2479   Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
2482   Возвращает (HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits) && (HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits)
2486 Возвращает false
```

<a id="sym-210088"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetPlaybackRangeStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2489 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart) const
```

AST · строки 2489–2496

```
2491 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
2492 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
2494   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-210089"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetPlaybackRangeEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2498 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd) const
```

AST · строки 2498–2505

```
2500 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
2501 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
2503   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), NewEnd))
```

<a id="sym-210090"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetSelectionRangeStart

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2507 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart) const
```

AST · строки 2507–2518

```
2509 Объявляет — const TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
2510 Если (SelectionRange.IsEmpty())
2512   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
2514 Иначе
2514   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
2516     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-210091"></a>

## UE::AnimDatabase::Editor::FTimeSliderController::SetSelectionRangeEnd

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2520 · function

```
void UE::AnimDatabase::Editor::FTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd) const
```

AST · строки 2520–2531

```
2522 Объявляет — const TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
2523 Если (SelectionRange.IsEmpty())
2525   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
2527 Иначе
2527   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
2529     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), NewEnd))
```

<a id="sym-210092"></a>

## UE::AnimDatabase::Editor::SAnimTimelineOverlay::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2540 · function

```
UE::AnimDatabase::Editor::SAnimTimelineOverlay::SLATE_BEGIN_ARGS(SAnimTimelineOverlay)
```

AST · строки 2540–2543

```
2541 Инициализирует — : _DisplayTickLines(true) , _DisplayScrubPosition(false)
2543 Пустое тело функции.
```

<a id="sym-210093"></a>

## UE::AnimDatabase::Editor::SAnimTimelineOverlay::SLATE_ATTRIBUTE

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2544 · function

```
UE::AnimDatabase::Editor::SAnimTimelineOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 2544–2555

```
2551 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
2552 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
2553 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
2554 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-210094"></a>

## UE::AnimDatabase::Editor::SAnimTimelineOverlay::OnPaint

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2559 · prototype

```
int32 UE::AnimDatabase::Editor::SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210095)

Комментарий исходника

```
SWidget Interface.
```

<a id="sym-210095"></a>

## UE::AnimDatabase::Editor::SAnimTimelineOverlay::OnPaint

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2572 · function

```
int32 UE::AnimDatabase::Editor::SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 2572–2585

```
2574 Объявляет — FPaintViewAreaArgs PaintArgs;
2575 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
2576 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
2578 Если (PaintPlaybackRangeArgs.IsSet())
2580   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
2583 Вызывает TimeSliderController->OnPaintViewArea(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled(bParentEnabled), PaintArgs)
2584 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-210096"></a>

## UE::AnimDatabase::Editor::STimeline::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2587 · function

```
void UE::AnimDatabase::Editor::STimeline::Construct(const FArguments & InArgs,TWeakPtr<FTimelineModel> InModel,TWeakPtr<FTimelineTracksModel> InTracksModel)
```

AST · строки 2587–2852

```
2589 Записывает в Model значение InModel
2590 Записывает в TracksModel значение InTracksModel
2593 Объявляет — const EFrameNumberDisplayFormats DisplayFormat = EFrameNumberDisplayFormats::Frames;
2594 Объявляет — const FFrameRate TickResolution = FFrameRate(1, 1);
2595 Объявляет — const FFrameRate DisplayRate = FFrameRate(1, 1);
2598 Записывает в NumericTypeInterface значение MakeShared<FFrameNumberInterface>(DisplayFormat, 0, TickResolution, DisplayRate)
2600 Объявляет — FTimeSliderArgs TimeSliderArgs;
2602 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([this](){ return Model.IsValid() ? Model.Pin()->GetTimelineFrameTime() : FFrameTime(0); })
2603 Записывает в TimeSliderArgs.ViewRange значение MakeAttributeLambda([this]() { return Model.IsValid() ? Model.Pin()->GetTimelineViewRangeTimes() : FAnimatedRange(0.0, 0.0); })
2604 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([this]() { return Model.IsValid() ? Model.Pin()->GetTimelinePlaybackRangeFrames() : TRange<FFrameNumber>(0, 0); })
2605 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([this]() { return Model.IsValid() ? Model.Pin()->GetTimelineWorkingRangeTimes() : FAnimatedRange(0.0, 0.0); })
2606 Записывает в TimeSliderArgs.DisplayRate значение DisplayRate
2607 Записывает в TimeSliderArgs.TickResolution значение TickResolution
2608 Записывает в TimeSliderArgs.OnViewRangeChanged значение FOnViewRangeChanged::CreateLambda([this](TRange<double> InRange, EViewRangeInterpolation InInterpolation) { if (Model.IsValid()) { Model.Pin()->SetTimelineViewRangeTimes(InRange); } })
2609 Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateLambda([this](TRange<double> InRange) { if (Model.IsValid()) { Model.Pin()->SetTimelineWorkingRangeTimes(InRange); } })
2610 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение true
2611 Записывает в TimeSliderArgs.PlaybackStatus значение EMovieScenePlayerStatus::Stopped
2612 Записывает в TimeSliderArgs.NumericTypeInterface значение NumericTypeInterface
2613 Записывает в TimeSliderArgs.OnScrubPositionChanged значение FOnScrubPositionChanged::CreateLambda([this](FFrameTime NewScrubPosition, bool bIsScrubbing, bool bEvaluate) { if (Model.IsValid()) { Model.Pin()->SetTimelineFrameTime(NewScrubPosition); Model.Pin()->SetTransportPlaybackMode(EPlaybackMode::Stopped); } })
2624 Записывает в TimeSliderController значение MakeShared<FTimeSliderController>(TimeSliderArgs, Model, SharedThis(this))
2627 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
2629 Объявляет — const bool bMirrorLabels = false;
2630 Записывает в TopTimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderController.ToSharedRef(), bMirrorLabels)
2633 Объявляет — TSharedRef<ITimeSlider> BottomTimeRange = SequencerWidgets.CreateTimeRange( FTimeRangeArgs( EShowRange::ViewRange | EShowRange::WorkingRange | EShowRange::PlaybackRange, EShowRange::ViewRange | EShowRange::WorkingRange, TimeSliderController.ToSharedRef(), EVisibility::Visible, NumericTypeInterface.ToSharedRef()), SequencerWidgets.CreateTimeRangeSlider(TimeSliderController.ToSharedRef()));
2642 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar).Thickness(FVector2D(5.0f, 5.0f));
2644 Объявляет — TSharedRef<STrackArea> TrackArea = SNew(STrackArea, TimeSliderController.ToSharedRef());
2646 Объявляет — TSharedRef<SOutliner> Outliner = SNew(SOutliner, Model, TracksModel, TrackArea) .ExternalScrollbar(ScrollBar) .Clipping(EWidgetClipping::ClipToBounds);
2650 Вызывает TrackArea->SetOutliner(Outliner)
2652 Записывает в TransportControls значение SNew(STimelineTransportControls, Model)
2654 Объявляет — const FMargin ResizeBarPadding(4.0f, 0, 0, 0);
2656 Объявляет — TAttribute<float> OutlinerFillCoefficientGetter;
2657 Вызывает OutlinerFillCoefficientGetter.Bind(TAttribute<float>::FGetter::CreateLambda([this]() { return OutlinerFillCoefficient; }))
2659 Объявляет — TAttribute<float> TimelineFillCoefficientGetter;
2660 Вызывает TimelineFillCoefficientGetter.Bind(TAttribute<float>::FGetter::CreateLambda([this]() { return TimelineFillCoefficient; }))
2662 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillColumn(0, OutlinerFillCoefficientGetter) .FillColumn(1, TimelineFillCoefficientGetter) +SGridPanel::Slot(0, 0, SGridPanel::Layer(10)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(30.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ // Current play time. SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.PlayTimeSpinBox")) .Value_Lambda([this]() { return Model.IsValid() ? Model.Pin()->GetTimelineFrameTime().AsDecimal() : 0.0; }) .OnValueChanged_Lambda([this](double InFrameTime) { if (Model.IsValid()) { Model.Pin()->SetTimelineFrameTime(FFrameTime::FromDecimal(InFrameTime)); } }) .OnValueCommitted_Lambda([this](double InFrame, ETextCommit::Type) { if (Model.IsValid()) { Model.Pin()->SetTimelineFrameTime(FFrameTime::FromDecimal(InFrame)); } }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .TypeInterface(NumericTypeInterface) .Delta_Lambda([this]() { return 1.0; }) .LinearDeltaSensitivity(25) ] ] ] // Main Timeline Area + SGridPanel::Slot(0, 1, SGridPanel::Layer(10)) .ColumnSpan(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBorder, Outliner) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(OutlinerFillCoefficientGetter) [ SNew(SBox) [ Outliner ] ] + SHorizontalBox::Slot() .FillWidth(TimelineFillCoefficientGetter) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) [ TrackArea ] ] ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar ] ] ] // Transport controls. +SGridPanel::Slot(0, 3, SGridPanel::Layer(10)) [ TransportControls.ToSharedRef() ] // Second column. +SGridPanel::Slot(1, 0) .Padding(ResizeBarPadding) .RowSpan(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSpacer) ] ] +SGridPanel::Slot(1, 0, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ TopTimeSlider.ToSharedRef() ] ] // Overlay that draws the tick lines. +SGridPanel::Slot(1, 1, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderController.ToSharedRef()) .Visibility( EVisibility::HitTestInvisible ) .DisplayScrubPosition(false) .DisplayTickLines(true) .Clipping(EWidgetClipping::ClipToBounds) .PaintPlaybackRangeArgs(FPaintPlaybackRangeArgs(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.0f)) ] // Overlay that draws the scrub position. +SGridPanel::Slot(1, 1, SGridPanel::Layer(20)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderController.ToSharedRef()) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(true) .DisplayTickLines(false) .Clipping(EWidgetClipping::ClipToBounds) ] // Play range slider. +SGridPanel::Slot(1, 3, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ BottomTimeRange ] ] ] + SOverlay::Slot() [ // track area virtual splitter overlay SNew(STimelineSplitterOverlay) .Style(FAppStyle::Get(), "AnimTimeline.Outliner.Splitter") .Visibility(EVisibility::SelfHitTestInvisible) + SSplitter::Slot() .Value(OutlinerFillCoefficientGetter) .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([this](float Value) { OutlinerFillCoefficient = Value; })) [ SNew(SSpacer) ] + SSplitter::Slot() .Value(TimelineFillCoefficientGetter) .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([this](float Value) { TimelineFillCoefficient = Value; })) [ SNew(SSpacer) ] ] ] ] ]
```

<a id="sym-210097"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11102

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2602 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11102()
```

Лямбда AST · строки 2602–2602

```
2602 Захват лямбды — [this]
2602 Возвращает Model.IsValid() ? Model.Pin()->GetTimelineFrameTime() : FFrameTime(0)
```

<a id="sym-210098"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11202

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2603 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11202()
```

Лямбда AST · строки 2603–2603

```
2603 Захват лямбды — [this]
2603 Возвращает Model.IsValid() ? Model.Pin()->GetTimelineViewRangeTimes() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-210099"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11302

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2604 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11302()
```

Лямбда AST · строки 2604–2604

```
2604 Захват лямбды — [this]
2604 Возвращает Model.IsValid() ? Model.Pin()->GetTimelinePlaybackRangeFrames() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-210100"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11402

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2605 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11402()
```

Лямбда AST · строки 2605–2605

```
2605 Захват лямбды — [this]
2605 Возвращает Model.IsValid() ? Model.Pin()->GetTimelineWorkingRangeTimes() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-210101"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11502

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2608 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11502(TRange<double> InRange, EViewRangeInterpolation InInterpolation)
```

Лямбда AST · строки 2608–2608

```
2608 Захват лямбды — [this]
2608 Если (Model.IsValid())
2608   Вызывает Model.Pin()->SetTimelineViewRangeTimes(InRange)
```

<a id="sym-210102"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11602

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2609 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11602(TRange<double> InRange)
```

Лямбда AST · строки 2609–2609

```
2609 Захват лямбды — [this]
2609 Если (Model.IsValid())
2609   Вызывает Model.Pin()->SetTimelineWorkingRangeTimes(InRange)
```

<a id="sym-210103"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11702

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2613 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11702(FFrameTime NewScrubPosition, bool bIsScrubbing, bool bEvaluate)
```

Лямбда AST · строки 2613–2621

```
2613 Захват лямбды — [this]
2615 Если (Model.IsValid())
2617   Вызывает Model.Pin()->SetTimelineFrameTime(NewScrubPosition)
2618   Вызывает Model.Pin()->SetTransportPlaybackMode(EPlaybackMode::Stopped)
```

<a id="sym-210104"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11802

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2657 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11802()
```

Лямбда AST · строки 2657–2657

```
2657 Захват лямбды — [this]
2657 Возвращает OutlinerFillCoefficient
```

<a id="sym-210105"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11902

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2660 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11902()
```

Лямбда AST · строки 2660–2660

```
2660 Захват лямбды — [this]
2660 Возвращает TimelineFillCoefficient
```

<a id="sym-210106"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11a02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2699 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11a02()
```

Лямбда AST · строки 2699–2699

```
2699 Захват лямбды — [this]
2699 Возвращает Model.IsValid() ? Model.Pin()->GetTimelineFrameTime().AsDecimal() : 0.0
```

<a id="sym-210107"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11b02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2700 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11b02(double InFrameTime)
```

Лямбда AST · строки 2700–2700

```
2700 Захват лямбды — [this]
2700 Если (Model.IsValid())
2700   Вызывает Model.Pin()->SetTimelineFrameTime(FFrameTime::FromDecimal(InFrameTime))
```

<a id="sym-210108"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11c02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2701 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11c02(double InFrame, ETextCommit::Type)
```

Лямбда AST · строки 2701–2701

```
2701 Захват лямбды — [this]
2701 Если (Model.IsValid())
2701   Вызывает Model.Pin()->SetTimelineFrameTime(FFrameTime::FromDecimal(InFrame))
```

<a id="sym-210109"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11d02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2705 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11d02()
```

Лямбда AST · строки 2705–2705

```
2705 Захват лямбды — [this]
2705 Возвращает 1.0
```

<a id="sym-210110"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11e02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2837 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11e02(float Value)
```

Лямбда AST · строки 2837–2837

```
2837 Захват лямбды — [this]
2837 Записывает в OutlinerFillCoefficient значение Value
```

<a id="sym-210111"></a>

## UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11f02

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2844 · function

```
UE::AnimDatabase::Editor::STimeline::Construct::__anon5cf853c11f02(float Value)
```

Лямбда AST · строки 2844–2844

```
2844 Захват лямбды — [this]
2844 Записывает в TimelineFillCoefficient значение Value
```

<a id="sym-210112"></a>

## UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2854 · function

```
FReply UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2854–2882

```
2856 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
2858   Объявляет — const FWidgetPath WidgetPath = (MouseEvent.GetEventPath() != nullptr) ? *MouseEvent.GetEventPath() : FWidgetPath();
2860   Объявляет — const bool bCloseAfterSelection = true;
2861   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
2863   Вызывает MenuBuilder.BeginSection("SnappingOptions", LOCTEXT("SnappingOptions", "Snapping"))
2865   Вызывает MenuBuilder.AddMenuEntry(FUIAction(), SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (Model.IsValid()) { Model.Pin()->SetTimelineSnapOnFrames(State == ECheckBoxState::Checked); } }) .IsChecked_Lambda([this]() { return Model.IsValid() ? (Model.Pin()->GetTimelineSnapOnFrames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined; }) [ SNew(STextBlock).Text(LOCTEXT("SnapOnFramesCheckbox", "Frames")) ] )
2875   Вызывает MenuBuilder.EndSection()
2877   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
2878   Возвращает FReply::Handled()
2881 Возвращает FReply::Unhandled()
```

<a id="sym-210113"></a>

## UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp::__anon5cf853c12002

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2867 · function

```
UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp::__anon5cf853c12002(ECheckBoxState State)
```

Лямбда AST · строки 2867–2867

```
2867 Захват лямбды — [this]
2867 Если (Model.IsValid())
2867   Вызывает Model.Pin()->SetTimelineSnapOnFrames(State == ECheckBoxState::Checked)
```

<a id="sym-210114"></a>

## UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp::__anon5cf853c12102

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2868 · function

```
UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp::__anon5cf853c12102()
```

Лямбда AST · строки 2868–2868

```
2868 Захват лямбды — [this]
2868 Возвращает Model.IsValid() ? (Model.Pin()->GetTimelineSnapOnFrames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
```

<a id="sym-210115"></a>

## UE::AnimDatabase::Editor::ComputeGridSpacing

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2885 · function

```
bool UE::AnimDatabase::Editor::ComputeGridSpacing(const FFrameRate & InFrameRate,float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx)
```

AST · строки 2885–2966

```
2888 Объявляет — const bool bResult = InFrameRate.ComputeGridSpacing(PixelsPerSecond, OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx);
2889 Если (!bResult || OutMajorInterval <= 1.0)
2891   Если (PixelsPerSecond <= 0.0f)
2893     Возвращает false
2896   Объявляет — const int32 RoundedFPS = FMath::RoundToInt(InFrameRate.AsDecimal());
2898   Если (RoundedFPS > 0)
2901     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
2905     Объявляет — const int32 Denominators[] = { 2, 3, 5 };
2907     Объявляет — int32 LowestBase = RoundedFPS;
2908     Цикл — for (;;)
2910       Вызывает CommonBases.Add(LowestBase)
2912       Если (LowestBase % 2 == 0)
2912         Записывает в LowestBase значение LowestBase / 2
2913       Иначе
2913         Если (LowestBase % 3 == 0)
2913           Записывает в LowestBase значение LowestBase / 3
2914         Иначе
2914           Если (LowestBase % 5 == 0)
2914             Записывает в LowestBase значение LowestBase / 5
2915           Иначе
2917             Объявляет — int32 LowestResult = LowestBase;
2918             Перебор — for (int32 Denominator : Denominators)
2920               Объявляет — const int32 Result = LowestBase / Denominator;
2921               Если (Result > 0 && Result < LowestResult)
2923                 Записывает в LowestResult значение Result
2927             Если (LowestResult < LowestBase)
2929               Записывает в LowestBase значение LowestResult
2931             Иначе
2933               Выходит из ближайшего цикла или switch — break;
2939     Вызывает Algo::Reverse(CommonBases)
2941     Объявляет — const int32 Scale = FMath::CeilToInt(DesiredMajorTickPx / PixelsPerSecond * InFrameRate.AsDecimal());
2942     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num() - 1);
2943     Объявляет — const int32 Base = CommonBases[BaseIndex];
2945     Объявляет — const int32 MajorIntervalFrames = FMath::CeilToInt(Scale / (float)Base) * Base;
2946     Записывает в OutMajorInterval значение FMath::Max(MajorIntervalFrames * InFrameRate.AsInterval(), 1.0f)
2949     Записывает в OutMinorDivisions значение 0
2950     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
2952       Если (Base % CommonBases[DivIndex] == 0)
2954         Объявляет — const int32 MinorDivisions = MajorIntervalFrames/CommonBases[DivIndex];
2955         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
2957           Записывает в OutMinorDivisions значение MinorDivisions
2958           Выходит из ближайшего цикла или switch — break;
2965 Возвращает OutMajorInterval != 0
```

<a id="sym-210116"></a>

## UE::AnimDatabase::Editor::STimeline::GetGridMetrics

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2968 · function

```
bool UE::AnimDatabase::Editor::STimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

AST · строки 2968–2992

```
2970 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
2971 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
2972 Объявляет — const FFrameRate FrameRate = Model.IsValid() ? Model.Pin()->GetTimelineFrameRate() : FFrameRate(60, 1);
2973 Объявляет — const double BiggestTime = Model.IsValid() ? Model.Pin()->GetTimelineViewRangeTimes().GetUpperBoundValue() : 0.0;
2974 Объявляет — const FString TickString = NumericTypeInterface->ToString((BiggestTime * FrameRate).FrameNumber.Value);
2975 Объявляет — const FVector2D MaxTextSize = FontMeasureService->Measure(TickString, SmallLayoutFont);
2976 Объявляет — static const float MajorTickMultiplier = 2.0f;
2977 Объявляет — const float MinTickPx = MaxTextSize.X + 5.0f;
2978 Объявляет — const float DesiredMajorTickPx = MaxTextSize.X * MajorTickMultiplier;
2980 Если (PhysicalWidth > 0 && FrameRate.AsDecimal() > 0)
2982   Возвращает ComputeGridSpacing( FrameRate, PhysicalWidth / Model.Pin()->GetTimelineViewRangeTimes().Size<double>(), OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx)
2991 Возвращает false
```

<a id="sym-210117"></a>

## UE::AnimDatabase::Editor::STimeline::GetTimeSliderController

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2994 · function

```
TSharedPtr<ITimeSliderController> UE::AnimDatabase::Editor::STimeline::GetTimeSliderController() const
```

AST · строки 2994–2997

```
2996 Возвращает TimeSliderController
```

<a id="sym-210118"></a>

## UE::AnimDatabase::Editor::STimeline::SetModel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorTimeline.cpp, строка 2999 · function

```
void UE::AnimDatabase::Editor::STimeline::SetModel(const TWeakPtr<FTimelineModel> & InModel,const TWeakPtr<FTimelineTracksModel> & InTracksModel)
```

AST · строки 2999–3005

```
3001 Записывает в Model значение InModel
3002 Записывает в TracksModel значение InTracksModel
3003 Вызывает TimeSliderController->SetModel(Model)
3004 Вызывает TransportControls->SetModel(Model)
```

<a id="sym-210119"></a>

## UE::AnimDatabase::Editor::SViewport::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorViewport.cpp, строка 17 · function

```
void UE::AnimDatabase::Editor::SViewport::Construct(const FArguments & InArgs,const TSharedRef<FAssetEditorToolkit> & InAssetEditorToolkit,const TSharedRef<FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

AST · строки 17–32

```
23 Записывает в PreviewScenePtr значение InPreviewScene
24 Записывает в AssetEditorToolkitPtr значение InAssetEditorToolkit
25 Записывает в ModeID значение InModeID
27 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
```

<a id="sym-210120"></a>

## UE::AnimDatabase::Editor::SViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Private/SAnimDatabaseEditorViewport.cpp, строка 34 · function

```
TSharedRef<FEditorViewportClient> UE::AnimDatabase::Editor::SViewport::MakeEditorViewportClient()
```

AST · строки 34–43

```
36 Записывает в ViewportClient значение MakeShared<FViewportClient>(PreviewScenePtr, SharedThis(this), AssetEditorToolkitPtr, ModeID)
37 Записывает в ViewportClient->ViewportType значение LVT_Perspective
38 Записывает в ViewportClient->bSetListenerPosition значение false
39 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
40 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
42 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-210121"></a>

## FAnimDatabaseEditorModule::StartupModule

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditor.h, строка 12 · prototype

```
void FAnimDatabaseEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0210.md#sym-209767)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-210122"></a>

## FAnimDatabaseEditorModule::ShutdownModule

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditor.h, строка 13 · prototype

```
void FAnimDatabaseEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0210.md#sym-209768)

<a id="sym-210123"></a>

## UE::AnimDatabase::Editor::FDatabaseMode::Tick

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorMode.h, строка 22 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0210.md#sym-209771)

<a id="sym-210124"></a>

## UE::AnimDatabase::Editor::FDatabaseMode::Render

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorMode.h, строка 23 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0210.md#sym-209773)

<a id="sym-210125"></a>

## UE::AnimDatabase::Editor::FDatabaseMode::RequiresLegacyViewportInteractions

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorMode.h, строка 24 · function

```
bool UE::AnimDatabase::Editor::FDatabaseMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-210126"></a>

## UE::AnimDatabase::Editor::FPreviewScene::FPreviewScene

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 20 · prototype

```
UE_API UE::AnimDatabase::Editor::FPreviewScene::FPreviewScene(ConstructionValues CVS)
```

[Разбор связанной реализации](symbols-0210.md#sym-209774)

<a id="sym-210127"></a>

## UE::AnimDatabase::Editor::FPreviewScene::~FPreviewScene

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 21 · prototype

```
UE_API UE::AnimDatabase::Editor::FPreviewScene::~FPreviewScene()
```

[Разбор связанной реализации](symbols-0210.md#sym-209775)

<a id="sym-210128"></a>

## UE::AnimDatabase::Editor::FPreviewScene::Tick

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 24 · prototype

```
UE_API void UE::AnimDatabase::Editor::FPreviewScene::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0210.md#sym-209783)

Комментарий исходника

```
Updates the preview scene
```

<a id="sym-210129"></a>

## UE::AnimDatabase::Editor::FPreviewScene::GetCharacterNum

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 27 · prototype

```
UE_API int32 UE::AnimDatabase::Editor::FPreviewScene::GetCharacterNum() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209776)

Комментарий исходника

```
Gets the number of characters in the scene
```

<a id="sym-210130"></a>

## UE::AnimDatabase::Editor::FPreviewScene::AddCharacter

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 30 · prototype

```
UE_API int32 UE::AnimDatabase::Editor::FPreviewScene::AddCharacter()
```

[Разбор связанной реализации](symbols-0210.md#sym-209777)

Комментарий исходника

```
Adds a new character to the scene. Returns the added character index
```

<a id="sym-210131"></a>

## UE::AnimDatabase::Editor::FPreviewScene::RemoveCharacter

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 33 · prototype

```
UE_API int32 UE::AnimDatabase::Editor::FPreviewScene::RemoveCharacter()
```

[Разбор связанной реализации](symbols-0210.md#sym-209778)

Комментарий исходника

```
Removes a character from the scene
```

<a id="sym-210132"></a>

## UE::AnimDatabase::Editor::FPreviewScene::SetCharacterVisibility

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 36 · prototype

```
UE_API void UE::AnimDatabase::Editor::FPreviewScene::SetCharacterVisibility(const int32 CharacterIdx,bool bVisibility)
```

[Разбор связанной реализации](symbols-0210.md#sym-209779)

Комментарий исходника

```
Adjusts the visibility for the given character
```

<a id="sym-210133"></a>

## UE::AnimDatabase::Editor::FPreviewScene::GetCharacterVisibility

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 39 · prototype

```
UE_API bool UE::AnimDatabase::Editor::FPreviewScene::GetCharacterVisibility(const int32 CharacterIdx) const
```

[Разбор связанной реализации](symbols-0210.md#sym-209780)

Комментарий исходника

```
Gets the current visibility of the given character
```

<a id="sym-210134"></a>

## UE::AnimDatabase::Editor::FPreviewScene::GetCharacterActor

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 42 · prototype

```
UE_API ACharacter * UE::AnimDatabase::Editor::FPreviewScene::GetCharacterActor(const int32 CharacterIdx) const
```

[Разбор связанной реализации](symbols-0210.md#sym-209781)

Комментарий исходника

```
Gets the actor associated with a given character
```

<a id="sym-210135"></a>

## UE::AnimDatabase::Editor::FPreviewScene::GetPoseableMeshComponent

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorPreviewScene.h, строка 45 · prototype

```
UE_API UPoseableMeshComponent * UE::AnimDatabase::Editor::FPreviewScene::GetPoseableMeshComponent(const int32 CharacterIdx) const
```

[Разбор связанной реализации](symbols-0210.md#sym-209782)

Комментарий исходника

```
Gets the poseable mesh component associated with a given character
```

<a id="sym-210136"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineFrameRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 28 · prototype

```
UE_API FFrameRate UE::AnimDatabase::Editor::FTimelineModel::GetTimelineFrameRate() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209784)

<a id="sym-210137"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineFrameTime

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 29 · prototype

```
UE_API FFrameTime UE::AnimDatabase::Editor::FTimelineModel::GetTimelineFrameTime() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209785)

<a id="sym-210138"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineViewRangeTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 30 · prototype

```
UE_API FAnimatedRange UE::AnimDatabase::Editor::FTimelineModel::GetTimelineViewRangeTimes() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209787)

<a id="sym-210139"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineWorkingRangeTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 31 · prototype

```
UE_API FAnimatedRange UE::AnimDatabase::Editor::FTimelineModel::GetTimelineWorkingRangeTimes() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209789)

<a id="sym-210140"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineViewRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 32 · prototype

```
UE_API TRange<FFrameNumber> UE::AnimDatabase::Editor::FTimelineModel::GetTimelineViewRange() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209786)

<a id="sym-210141"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineWorkingRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 33 · prototype

```
UE_API TRange<FFrameNumber> UE::AnimDatabase::Editor::FTimelineModel::GetTimelineWorkingRange() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209788)

<a id="sym-210142"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelinePlaybackRangeFrames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 34 · prototype

```
UE_API TRange<FFrameNumber> UE::AnimDatabase::Editor::FTimelineModel::GetTimelinePlaybackRangeFrames() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209790)

<a id="sym-210143"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelinePlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 35 · prototype

```
UE_API float UE::AnimDatabase::Editor::FTimelineModel::GetTimelinePlaybackRate() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209791)

<a id="sym-210144"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineCustomPlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 36 · prototype

```
UE_API float UE::AnimDatabase::Editor::FTimelineModel::GetTimelineCustomPlaybackRate() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209792)

<a id="sym-210145"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineUseCustomPlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 37 · prototype

```
UE_API bool UE::AnimDatabase::Editor::FTimelineModel::GetTimelineUseCustomPlaybackRate() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209793)

<a id="sym-210146"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTimelineSnapOnFrames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 38 · prototype

```
UE_API bool UE::AnimDatabase::Editor::FTimelineModel::GetTimelineSnapOnFrames() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209794)

<a id="sym-210147"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetTransportPlaybackMode

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 39 · prototype

```
UE_API EPlaybackMode::Type UE::AnimDatabase::Editor::FTimelineModel::GetTransportPlaybackMode() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209813)

<a id="sym-210148"></a>

## UE::AnimDatabase::Editor::FTimelineModel::GetLooping

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 40 · prototype

```
UE_API bool UE::AnimDatabase::Editor::FTimelineModel::GetLooping() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209814)

<a id="sym-210149"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineFrameRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 42 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineFrameRate(const FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0210.md#sym-209795)

<a id="sym-210150"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineFrameTime

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 43 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineFrameTime(const FFrameTime InFrameTime)
```

[Разбор связанной реализации](symbols-0210.md#sym-209796)

<a id="sym-210151"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineViewRangeTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 44 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineViewRangeTimes(const FAnimatedRange InViewRange)
```

[Разбор связанной реализации](symbols-0210.md#sym-209797)

<a id="sym-210152"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineWorkingRangeTimes

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 45 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineWorkingRangeTimes(const FAnimatedRange InWorkingRange)
```

[Разбор связанной реализации](symbols-0210.md#sym-209798)

<a id="sym-210153"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelinePlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 46 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelinePlaybackRate(const float InPlaybackRate)
```

[Разбор связанной реализации](symbols-0210.md#sym-209799)

<a id="sym-210154"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineCustomPlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 47 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineCustomPlaybackRate(const float InCustomPlaybackRate)
```

[Разбор связанной реализации](symbols-0210.md#sym-209800)

<a id="sym-210155"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineViewRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 48 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineViewRange(const TRange<FFrameNumber> InViewRange)
```

[Разбор связанной реализации](symbols-0210.md#sym-209801)

<a id="sym-210156"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineWorkingRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 49 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineWorkingRange(const TRange<FFrameNumber> InWorkingRange)
```

[Разбор связанной реализации](symbols-0210.md#sym-209802)

<a id="sym-210157"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelinePlaybackRange

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 50 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelinePlaybackRange(const TRange<FFrameNumber> InPlaybackRange)
```

[Разбор связанной реализации](symbols-0210.md#sym-209803)

<a id="sym-210158"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineUseCustomPlaybackRate

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 51 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineUseCustomPlaybackRate(const bool bInUseCustomPlaybackRate)
```

[Разбор связанной реализации](symbols-0210.md#sym-209807)

<a id="sym-210159"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTimelineSnapOnFrames

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 52 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTimelineSnapOnFrames(const bool bInSnapOnFrames)
```

[Разбор связанной реализации](symbols-0210.md#sym-209805)

<a id="sym-210160"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetTransportPlaybackMode

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 53 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetTransportPlaybackMode(const EPlaybackMode::Type InPlaybackMode)
```

[Разбор связанной реализации](symbols-0210.md#sym-209804)

<a id="sym-210161"></a>

## UE::AnimDatabase::Editor::FTimelineModel::SetLooping

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 54 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::SetLooping(const bool bLooping)
```

[Разбор связанной реализации](symbols-0210.md#sym-209806)

<a id="sym-210162"></a>

## UE::AnimDatabase::Editor::FTimelineModel::UpdateTimelineFrameTime

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 56 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::UpdateTimelineFrameTime(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0210.md#sym-209815)

<a id="sym-210163"></a>

## UE::AnimDatabase::Editor::FTimelineModel::OnTransportStepForward

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 58 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::OnTransportStepForward()
```

[Разбор связанной реализации](symbols-0210.md#sym-209808)

<a id="sym-210164"></a>

## UE::AnimDatabase::Editor::FTimelineModel::OnTransportStepBackward

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 59 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::OnTransportStepBackward()
```

[Разбор связанной реализации](symbols-0210.md#sym-209809)

<a id="sym-210165"></a>

## UE::AnimDatabase::Editor::FTimelineModel::OnTransportToStartFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 60 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::OnTransportToStartFrame()
```

[Разбор связанной реализации](symbols-0210.md#sym-209810)

<a id="sym-210166"></a>

## UE::AnimDatabase::Editor::FTimelineModel::OnTransportToEndFrame

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 61 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::OnTransportToEndFrame()
```

[Разбор связанной реализации](symbols-0210.md#sym-209811)

<a id="sym-210167"></a>

## UE::AnimDatabase::Editor::FTimelineModel::OnTransportPlayPressed

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 62 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineModel::OnTransportPlayPressed()
```

[Разбор связанной реализации](symbols-0210.md#sym-209812)

<a id="sym-210168"></a>

## UE::AnimDatabase::Editor::FTimelineTracksModel::ResetTracks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 153 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineTracksModel::ResetTracks()
```

[Разбор связанной реализации](symbols-0210.md#sym-209816)

Комментарий исходника

```
Resets and removes all the existing tracks
```

<a id="sym-210169"></a>

## UE::AnimDatabase::Editor::FTimelineTracksModel::AddTrack

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 156 · prototype

```
UE_API void UE::AnimDatabase::Editor::FTimelineTracksModel::AddTrack(const UAnimSequence * Sequence,const FLinearColor & RangeColor,const TArrayView<const FName> FrameNames,const TArrayView<const FName> FrameRangeNames,const TArrayView<const FName> FrameAttributeNames,const TArrayView<const FAnimDatabaseFrames> Frames,const TArrayView<const FAnimDatabaseFrameRanges> FrameRanges,const TArrayView<const FAnimDatabaseFrameAttribute> FrameAttributes,const int32 ViewOffset)
```

[Разбор связанной реализации](symbols-0210.md#sym-209817)

Комментарий исходника

```
Adds a new set of tracks for a single sequence for various frames, frame ranges, and frame attributes
```

<a id="sym-210170"></a>

## UE::AnimDatabase::Editor::FTimelineTracksModel::GetRootTracks

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorTimeline.h, строка 168 · prototype

```
UE_API TArray<TSharedRef<FTimelineTrack>> & UE::AnimDatabase::Editor::FTimelineTracksModel::GetRootTracks()
```

[Разбор связанной реализации](symbols-0210.md#sym-209818)

Комментарий исходника

```
Gets a reference to the root track objects
```

<a id="sym-210171"></a>

## UAnimDatabaseEditorAssetDefinition::GetAssetDisplayName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 28 · prototype

```
FText UAnimDatabaseEditorAssetDefinition::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209819)

<a id="sym-210172"></a>

## UAnimDatabaseEditorAssetDefinition::GetAssetColor

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 29 · prototype

```
FLinearColor UAnimDatabaseEditorAssetDefinition::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209820)

<a id="sym-210173"></a>

## UAnimDatabaseEditorAssetDefinition::GetAssetClass

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 30 · prototype

```
TSoftClassPtr<UObject> UAnimDatabaseEditorAssetDefinition::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209821)

<a id="sym-210174"></a>

## UAnimDatabaseEditorAssetDefinition::GetAssetCategories

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 31 · prototype

```
TConstArrayView<FAssetCategoryPath> UAnimDatabaseEditorAssetDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209822)

<a id="sym-210175"></a>

## UAnimDatabaseEditorAssetDefinition::OpenAssets

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 32 · prototype

```
EAssetCommandResult UAnimDatabaseEditorAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0210.md#sym-209823)

<a id="sym-210176"></a>

## UAnimDatabaseEditorFactory::UAnimDatabaseEditorFactory

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 42 · prototype

```
UAnimDatabaseEditorFactory::UAnimDatabaseEditorFactory()
```

[Разбор связанной реализации](symbols-0210.md#sym-209824)

<a id="sym-210177"></a>

## UAnimDatabaseEditorFactory::FactoryCreateNew

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 45 · prototype

```
UObject * UAnimDatabaseEditorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0210.md#sym-209825)

Комментарий исходника

```
UFactory overrides.
```

<a id="sym-210178"></a>

## UAnimDatabaseEditorFactory::GetDisplayName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 46 · prototype

```
FText UAnimDatabaseEditorFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209828)

<a id="sym-210179"></a>

## UAnimDatabaseEditorFactory::GetMenuCategories

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 47 · prototype

```
uint32 UAnimDatabaseEditorFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209829)

<a id="sym-210180"></a>

## UAnimDatabaseEditorFactory::GetToolTip

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 48 · prototype

```
FText UAnimDatabaseEditorFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209830)

<a id="sym-210181"></a>

## UAnimDatabaseEditorFactory::GetDefaultNewAssetName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 49 · prototype

```
FString UAnimDatabaseEditorFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209831)

<a id="sym-210182"></a>

## UAnimDatabaseEditorFactory::ConfigureProperties

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 50 · prototype

```
bool UAnimDatabaseEditorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0210.md#sym-209827)

<a id="sym-210183"></a>

## UAnimDatabaseEditorFactory::ShouldShowInNewMenu

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 51 · prototype

```
bool UAnimDatabaseEditorFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209826)

<a id="sym-210184"></a>

## UE::AnimDatabase::Editor::FQueryDetails::MakeInstance

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 67 · prototype

```
TSharedRef<IDetailCustomization> UE::AnimDatabase::Editor::FQueryDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0210.md#sym-209832)

<a id="sym-210185"></a>

## UE::AnimDatabase::Editor::FQueryDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 69 · prototype

```
void UE::AnimDatabase::Editor::FQueryDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0210.md#sym-209833)

<a id="sym-210186"></a>

## UE::AnimDatabase::Editor::FQueryDetails::OnGenerateRow

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 72 · prototype

```
TSharedRef<ITableRow> UE::AnimDatabase::Editor::FQueryDetails::OnGenerateRow(TSharedPtr<FQueryEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0210.md#sym-209837)

Комментарий исходника

```
Callback to generate a single row of the list of ranges
```

<a id="sym-210187"></a>

## UE::AnimDatabase::Editor::FQueryDetails::OnSelectionChanged

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 75 · prototype

```
void UE::AnimDatabase::Editor::FQueryDetails::OnSelectionChanged(TSharedPtr<FQueryEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0210.md#sym-209836)

Комментарий исходника

```
Callback for when the selection changes
```

<a id="sym-210188"></a>

## UE::AnimDatabase::Editor::FQueryDetails::OnKeyDown

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 78 · prototype

```
FReply UE::AnimDatabase::Editor::FQueryDetails::OnKeyDown(UAnimDatabaseQuery * Query,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0210.md#sym-209835)

Комментарий исходника

```
Callback for when keys are pressed
```

<a id="sym-210189"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::InitAssetEditor

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 94 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimDatabase * InDatabase)
```

[Разбор связанной реализации](symbols-0210.md#sym-209886)

<a id="sym-210190"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 96 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0210.md#sym-209887)

<a id="sym-210191"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 97 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0210.md#sym-209895)

<a id="sym-210192"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::GetToolkitFName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 98 · prototype

```
FName UE::AnimDatabase::Editor::FDatabaseToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209896)

<a id="sym-210193"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 99 · prototype

```
FText UE::AnimDatabase::Editor::FDatabaseToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209897)

<a id="sym-210194"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::GetToolkitName

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 100 · prototype

```
FText UE::AnimDatabase::Editor::FDatabaseToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209898)

<a id="sym-210195"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 101 · prototype

```
FLinearColor UE::AnimDatabase::Editor::FDatabaseToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209899)

<a id="sym-210196"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 102 · prototype

```
FString UE::AnimDatabase::Editor::FDatabaseToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209900)

<a id="sym-210197"></a>

## UE::AnimDatabase::Editor::FDatabaseToolkit::ReconstructTimelineWidget

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorToolkit.h, строка 105 · prototype

```
void UE::AnimDatabase::Editor::FDatabaseToolkit::ReconstructTimelineWidget()
```

[Разбор связанной реализации](symbols-0210.md#sym-209901)

Комментарий исходника

```
Reconstruct the timeline widget. This can be used for when new ranges are selected.
```

<a id="sym-210198"></a>

## UE::AnimDatabase::Editor::FViewportClient::FViewportClient

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 22 · prototype

```
UE_API UE::AnimDatabase::Editor::FViewportClient::FViewportClient(const TWeakPtr<FPreviewScene> InPreviewScene,const TSharedRef<SEditorViewport> & InViewport,const TWeakPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-0210.md#sym-209902)

<a id="sym-210199"></a>

## UE::AnimDatabase::Editor::FViewportClient::~FViewportClient

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 23 · prototype

```
UE_API UE::AnimDatabase::Editor::FViewportClient::~FViewportClient()
```

[Разбор связанной реализации](symbols-0210.md#sym-209903)

<a id="sym-210200"></a>

## UE::AnimDatabase::Editor::FViewportClient::TrackingStarted

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 26 · prototype

```
UE_API void UE::AnimDatabase::Editor::FViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0210.md#sym-209910)

Комментарий исходника

```
~FEditorViewportClient interface
```

<a id="sym-210201"></a>

## UE::AnimDatabase::Editor::FViewportClient::TrackingStopped

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 27 · prototype

```
UE_API void UE::AnimDatabase::Editor::FViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0210.md#sym-209911)

<a id="sym-210202"></a>

## UE::AnimDatabase::Editor::FViewportClient::GetPreviewScene

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 31 · prototype

```
UE_API TWeakPtr<FPreviewScene> UE::AnimDatabase::Editor::FViewportClient::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209905)

Комментарий исходника

```
Get the preview scene we are viewing
```

<a id="sym-210203"></a>

## UE::AnimDatabase::Editor::FViewportClient::GetAssetEditorToolkit

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 34 · prototype

```
UE_API TWeakPtr<FAssetEditorToolkit> UE::AnimDatabase::Editor::FViewportClient::GetAssetEditorToolkit() const
```

[Разбор связанной реализации](symbols-0210.md#sym-209906)

Комментарий исходника

```
Gets the Asset Editor Toolkit we are using
```

<a id="sym-210204"></a>

## UE::AnimDatabase::Editor::FViewportClient::Draw

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 37 · prototype

```
UE_API void UE::AnimDatabase::Editor::FViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0210.md#sym-209909)

Комментарий исходника

```
Custom Draw Function
```

<a id="sym-210205"></a>

## UE::AnimDatabase::Editor::FViewportClient::ClearWarningMessage

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 40 · prototype

```
UE_API void UE::AnimDatabase::Editor::FViewportClient::ClearWarningMessage()
```

[Разбор связанной реализации](symbols-0210.md#sym-209904)

Комментарий исходника

```
Clears the current warning message
```

<a id="sym-210206"></a>

## UE::AnimDatabase::Editor::FViewportClient::SetWarningMessage

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 43 · prototype

```
UE_API void UE::AnimDatabase::Editor::FViewportClient::SetWarningMessage(const FText & InWarningMessage)
```

[Разбор связанной реализации](symbols-0210.md#sym-209907)

Комментарий исходника

```
Sets the current warning message
```

<a id="sym-210207"></a>

## UE::AnimDatabase::Editor::FViewportClient::GetOrMakeDebugDrawBuffer

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/AnimDatabaseEditorViewportClient.h, строка 46 · prototype

```
UE_API const TSharedPtr<FDebugDrawerCanvasBuffer> & UE::AnimDatabase::Editor::FViewportClient::GetOrMakeDebugDrawBuffer()
```

[Разбор связанной реализации](symbols-0210.md#sym-209908)

Комментарий исходника

```
Gets or makes a new DebugDrawCanvasBuffer for this viewport and returns a shared pointer to it
```

<a id="sym-210208"></a>

## UE::AnimDatabase::Editor::STimeline::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 35 · function

```
UE::AnimDatabase::Editor::STimeline::SLATE_BEGIN_ARGS(STimeline)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-210209"></a>

## UE::AnimDatabase::Editor::STimeline::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 46 · prototype

```
UE_API void UE::AnimDatabase::Editor::STimeline::Construct(const FArguments & InArgs,TWeakPtr<FTimelineModel> InModel,TWeakPtr<FTimelineTracksModel> InTracksModel)
```

[Разбор связанной реализации](symbols-0211.md#sym-210096)

Комментарий исходника

```
Construct this widget.
@param InArgs The declaration data for this widget.
@param InModel The model for the anim timeline.
@param InTracksModel The model for the anim timeline tracks.
```

<a id="sym-210210"></a>

## UE::AnimDatabase::Editor::STimeline::SetModel

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 49 · prototype

```
UE_API void UE::AnimDatabase::Editor::STimeline::SetModel(const TWeakPtr<FTimelineModel> & InModel,const TWeakPtr<FTimelineTracksModel> & InTracksModel)
```

[Разбор связанной реализации](symbols-0211.md#sym-210118)

Комментарий исходника

```
Sets the model(s) to use with this timeline widget
```

<a id="sym-210211"></a>

## UE::AnimDatabase::Editor::STimeline::GetGridMetrics

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 52 · prototype

```
UE_API bool UE::AnimDatabase::Editor::STimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210116)

Комментарий исходника

```
Compute a major grid interval and number of minor divisions to display.
```

<a id="sym-210212"></a>

## UE::AnimDatabase::Editor::STimeline::GetTimeSliderController

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 55 · prototype

```
UE_API TSharedPtr<ITimeSliderController> UE::AnimDatabase::Editor::STimeline::GetTimeSliderController() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210117)

Комментарий исходника

```
Get the time slider controller.
```

<a id="sym-210213"></a>

## UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorTimeline.h, строка 58 · prototype

```
UE_API FReply UE::AnimDatabase::Editor::STimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0211.md#sym-210112)

Комментарий исходника

```
Callback for mouse button up
```

<a id="sym-210214"></a>

## UE::AnimDatabase::Editor::SViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorViewport.h, строка 21 · function

```
UE::AnimDatabase::Editor::SViewport::SLATE_BEGIN_ARGS(SViewport)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-210215"></a>

## UE::AnimDatabase::Editor::SViewport::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorViewport.h, строка 22 · prototype

```
UE::AnimDatabase::Editor::SViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-210216"></a>

## UE::AnimDatabase::Editor::SViewport::Construct

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorViewport.h, строка 24 · prototype

```
UE_API void UE::AnimDatabase::Editor::SViewport::Construct(const FArguments & InArgs,const TSharedRef<FAssetEditorToolkit> & InAssetEditorToolkit,const TSharedRef<FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

[Разбор связанной реализации](symbols-0211.md#sym-210119)

<a id="sym-210217"></a>

## UE::AnimDatabase::Editor::SViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/Public/SAnimDatabaseEditorViewport.h, строка 33 · prototype

```
UE_API TSharedRef<FEditorViewportClient> UE::AnimDatabase::Editor::SViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0211.md#sym-210120)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-210218"></a>

## FAnimGenModule::StartupModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGen.cpp, строка 8 · function

```
void FAnimGenModule::StartupModule()
```

AST · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-210219"></a>

## UAnimGenAutoEncoderDebugDraw::InitializeDrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 25 · function

```
void UAnimGenAutoEncoderDebugDraw::InitializeDrawDebug_Implementation(const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & InFrameRanges,const UAnimGenAutoEncoder * InAutoEncoder)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-210220"></a>

## UAnimGenAutoEncoderDebugDraw::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 27 · function

```
void UAnimGenAutoEncoderDebugDraw::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

AST · строки 27–43

```
43 Пустое тело функции.
```

<a id="sym-210221"></a>

## UAnimGenAutoEncoderTrainingSettings::GetSkeleton

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 47 · function

```
USkeleton * UAnimGenAutoEncoderTrainingSettings::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

AST · строки 47–54

```
49 Ветка препроцессора — #if WITH_EDITOR
50   Возвращает !Database ? nullptr : Database->GetSkeleton()
51   Ветка препроцессора — #else
52     Возвращает nullptr
```

<a id="sym-210222"></a>

## UAnimGenAutoEncoderTrainingSettings::ForceRefresh

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 58 · function

```
void UAnimGenAutoEncoderTrainingSettings::ForceRefresh()
```

Выполняет присваивание bForceRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в bForceRefresh значение true
```

<a id="sym-210223"></a>

## UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 63 · function

```
void UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync()
```

AST · строки 63–66

```
65 Вызывает Database.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda([this](const FSoftObjectPath&, UObject*) { ForceRefresh(); }))
```

<a id="sym-210224"></a>

## UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync::__anonc9f609310102

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 65 · function

```
UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync::__anonc9f609310102(const FSoftObjectPath&, UObject*)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает ForceRefresh()
```

<a id="sym-210225"></a>

## UAnimGenAutoEncoderTrainingSettings::PostEditChangeProperty

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 68 · function

```
void UAnimGenAutoEncoderTrainingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & Event)
```

AST · строки 68–75

```
70 Если (Event.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, Database))
72   Вызывает ForceRefresh()
73   Вызывает LoadDatabaseAsync()
```

<a id="sym-210226"></a>

## UAnimGenAutoEncoderTrainingSettings::UpdateQueryEntries

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 77 · function

```
void UAnimGenAutoEncoderTrainingSettings::UpdateQueryEntries()
```

AST · строки 77–145

```
79 Если (const UAnimDatabase* DatabaseObject = Database.Get())
81   Вызывает check(QueryRanges.IsValid())
82   Вызывает QueryEntries.SetNum(QueryRanges.FrameRangeSet->GetTotalRangeNum())
83   Объявляет — int32 QueryEntryIdx = 0;
85   Объявляет — const int32 EntryNum = QueryRanges.FrameRangeSet->GetEntryNum();
87   Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
89     Объявляет — const int32 EntrySequenceIdx = QueryRanges.FrameRangeSet->GetEntrySequence(EntryIdx);
90     Объявляет — const UAnimSequence* AnimSequence = DatabaseObject->GetAnimSequence(EntrySequenceIdx);
91     Объявляет — const bool bIsMirrored = DatabaseObject->GetIsMirrored(EntrySequenceIdx);
93     Объявляет — const int32 RangeNum = QueryRanges.FrameRangeSet->GetEntryRangeNum(EntryIdx);
95     Цикл — for (int32 EntryRangeIdx = 0; EntryRangeIdx < RangeNum; EntryRangeIdx++)
97       Объявляет — TSharedPtr<UE::AnimDatabase::Editor::FQueryEntry>& QueryEntry = QueryEntries[QueryEntryIdx];
98       Если (!QueryEntry.IsValid())
98         Записывает в QueryEntry значение MakeShared<UE::AnimDatabase::Editor::FQueryEntry>()
100       Объявляет — const int32 NewStartFrame = QueryRanges.FrameRangeSet->GetEntryRangeStart(EntryIdx, EntryRangeIdx);
101       Объявляет — const int32 NewStopFrame = QueryRanges.FrameRangeSet->GetEntryRangeStop(EntryIdx, EntryRangeIdx) - 1;
105       Если (QueryEntry->Sequence != AnimSequence || QueryEntry->StartFrame != NewStartFrame || QueryEntry->StopFrame != NewStopFrame || QueryEntry->bIsMirrored != bIsMirrored)
110         Записывает в QueryEntry->Sequence значение AnimSequence
111         Записывает в QueryEntry->StartFrame значение NewStartFrame
112         Записывает в QueryEntry->StopFrame значение NewStopFrame
113         Записывает в QueryEntry->bIsMirrored значение bIsMirrored
114         Записывает в QueryEntry->bIsSelected значение false
119       Объявляет — const uint32 HashData[5] = { (uint32)RangeIndentifierColorSeed, GetTypeHash(AnimSequence), (uint32)QueryEntry->StartFrame, (uint32)QueryEntry->StopFrame, (uint32)QueryEntry->bIsMirrored };
128       Объявляет — const uint32 ColorHash = CityHash32((const char*)HashData, sizeof(HashData));
129       Объявляет — const uint8 Hue = ColorHash & 0x000000FF;
130       Объявляет — const uint8 Saturation = ((ColorHash & 0x0000FF00) >> 8) % 25 + 230;
131       Объявляет — const uint8 Brightness = ((ColorHash & 0x00FF0000) >> 16) % 50 + 205;
133       Записывает в QueryEntry->Color значение FLinearColor::MakeFromHSV8(Hue, Saturation, Brightness)
135       Операция — QueryEntryIdx++
139   Вызывает check(QueryEntryIdx == QueryEntries.Num())
141 Иначе
143   Вызывает QueryEntries.Reset()
```

<a id="sym-210227"></a>

## UAnimGenAutoEncoderTrainingSettings::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 147 · function

```
bool UAnimGenAutoEncoderTrainingSettings::Update()
```

AST · строки 147–236

```
149 Если (const UAnimDatabase* DatabaseObject = Database.Get())
153   Объявляет — bool bQueryUpdateRequired = bForceRefresh;
154   Записывает в bForceRefresh значение false
158   Объявляет — const uint32 CurrentContentHash = DatabaseObject->GetContentHash();
159   Если (CurrentContentHash != DatabaseContentHash)
161     Записывает в DatabaseContentHash значение CurrentContentHash
162     Записывает в bQueryUpdateRequired значение true
167   Если (bQueryUpdateRequired)
169     Если (FrameRanges)
171       Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingTrainingRanges", "Rebuilding Training Frame Ranges"));
172       Вызывает SlowTask.MakeDialog()
174       Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(DatabaseObject, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(DatabaseObject), FrameRanges)
175       Если (!QueryRanges.IsValid())
175         Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeEmptyFrameRanges()
177     Иначе
179       Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(DatabaseObject)
181     Вызывает check(QueryRanges.IsValid())
183     Вызывает UpdateQueryEntries()
186   Вызывает check(QueryRanges.IsValid())
190   Если (bQueryUpdateRequired && (DatabaseDebugDrawer || AutoEncoderDebugDrawer))
192     Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ReinitializingDebugDrawData", "Reinitializing Debug Draw"));
193     Вызывает SlowTask.MakeDialog()
195     Если (DatabaseDebugDrawer)
197       Вызывает DatabaseDebugDrawer->InitializeDrawDebug(DatabaseObject, QueryRanges)
200     Если (AutoEncoderDebugDrawer)
202       Вызывает AutoEncoderDebugDrawer->InitializeDrawDebug(DatabaseObject, QueryRanges, Cast<UAnimGenAutoEncoder>(GetOuter()))
208   Вызывает SelectedRanges.Reset()
210   Объявляет — const int32 QueryRangeNum = QueryEntries.Num();
212   Цикл — for (int32 QueryRangeIdx = 0; QueryRangeIdx < QueryRangeNum; QueryRangeIdx++)
214     Если (QueryEntries[QueryRangeIdx]->bIsSelected)
216       Вызывает SelectedRanges.Add(QueryRangeIdx)
222   Возвращает bQueryUpdateRequired
225 Если (Database.IsNull() && (DatabaseContentHash != 0 || bForceRefresh))
227   Записывает в bForceRefresh значение false
228   Записывает в DatabaseContentHash значение 0
229   Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeEmptyFrameRanges()
230   Вызывает UpdateQueryEntries()
231   Вызывает SelectedRanges.Reset()
232   Возвращает true
235 Возвращает false
```

<a id="sym-210228"></a>

## UAnimGenAutoEncoder::UAnimGenAutoEncoder

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 240 · function

```
UAnimGenAutoEncoder::UAnimGenAutoEncoder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 240–246

```
242 Ветка препроцессора — #if WITH_EDITOR
243   Записывает в ViewportSettings значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UAnimGenAutoEncoderViewportSettings>(this, TEXT("ViewportSettings"))
244   Записывает в TrainingSettings значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UAnimGenAutoEncoderTrainingSettings>(this, TEXT("TrainingSettings"))
```

<a id="sym-210229"></a>

## UAnimGenAutoEncoder::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 248 · function

```
bool UAnimGenAutoEncoder::IsValid() const
```

AST · строки 248–254

```
250 Возвращает !BoneNames.IsEmpty() && EncoderNetwork && EncoderNetwork->GetUpdateNumber() > 0 && DecoderNetwork && DecoderNetwork->GetUpdateNumber() > 0
```

<a id="sym-210230"></a>

## UAnimGenAutoEncoder::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 256 · function

```
void UAnimGenAutoEncoder::Invalidate()
```

AST · строки 256–270

```
258 Записывает в EncoderNetwork значение nullptr
259 Записывает в DecoderNetwork значение nullptr
260 Вызывает BoneNames.Empty()
261 Вызывает BoneParents.Empty()
262 Вызывает DefaultBoneLocations.Empty()
263 Вызывает DefaultBoneRotations.Empty()
264 Вызывает DefaultBoneScales.Empty()
265 Вызывает AutoEncodedBoneLocationIndices.Empty()
266 Вызывает AutoEncodedBoneRotationIndices.Empty()
267 Вызывает AutoEncodedBoneScaleIndices.Empty()
268 Вызывает AttributeNames.Empty()
269 Вызывает AttributeTypes.Empty()
```

<a id="sym-210231"></a>

## UAnimGenAutoEncoder::GetEncodingSize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 272 · function

```
int32 UAnimGenAutoEncoder::GetEncodingSize() const
```

AST · строки 272–275

```
274 Возвращает EncoderNetwork ? EncoderNetwork->GetOutputSize() : 0
```

<a id="sym-210232"></a>

## UAnimGenAutoEncoder::GetPoseVectorSize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 277 · function

```
int32 UAnimGenAutoEncoder::GetPoseVectorSize() const
```

AST · строки 277–284

```
279 Возвращает UE::AnimDatabase::PoseData::PoseVectorSize( AutoEncodedBoneLocationIndices.Num(), AutoEncodedBoneRotationIndices.Num(), AutoEncodedBoneScaleIndices.Num(), AttributeTypes)
```

<a id="sym-210233"></a>

## UAnimGenAutoEncoder::GetBoneNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 286 · function

```
int32 UAnimGenAutoEncoder::GetBoneNum() const
```

Возвращает результат BoneNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает BoneNames.Num()
```

<a id="sym-210234"></a>

## UAnimGenAutoEncoder::GetBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 291 · function

```
FName UAnimGenAutoEncoder::GetBoneName(const int32 BoneIdx) const
```

AST · строки 291–294

```
293 Возвращает BoneNames.IsValidIndex(BoneIdx) ? BoneNames[BoneIdx] : NAME_None
```

<a id="sym-210235"></a>

## UAnimGenAutoEncoder::GetBoneNames

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 296 · function

```
const TArray<FName> & UAnimGenAutoEncoder::GetBoneNames() const
```

Границы Ctags · строки 296–299

```
298 Возвращает BoneNames
```

<a id="sym-210236"></a>

## UAnimGenAutoEncoder::FindBoneIndex

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 301 · function

```
int32 UAnimGenAutoEncoder::FindBoneIndex(const FName BoneName) const
```

Возвращает результат BoneNames.Find с аргументами BoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает BoneNames.Find(BoneName)
```

<a id="sym-210237"></a>

## UAnimGenAutoEncoder::FindBoneIndices

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 306 · function

```
void UAnimGenAutoEncoder::FindBoneIndices(TArray<int32> & OutBoneIndices,const TArray<FName> & InBoneNames) const
```

AST · строки 306–310

```
308 Вызывает OutBoneIndices.SetNumUninitialized(InBoneNames.Num())
309 Вызывает FindBoneIndicesFromArrayViews(OutBoneIndices, InBoneNames)
```

<a id="sym-210238"></a>

## UAnimGenAutoEncoder::FindBoneIndicesFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 312 · function

```
void UAnimGenAutoEncoder::FindBoneIndicesFromArrayViews(TArrayView<int32> OutBoneIndices,const TArrayView<const FName> InBoneNames) const
```

AST · строки 312–320

```
314 Вызывает check(OutBoneIndices.Num() == InBoneNames.Num())
315 Объявляет — const int32 BoneNum = InBoneNames.Num();
316 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
318   Записывает в OutBoneIndices[BoneIdx] значение FindBoneIndex(InBoneNames[BoneIdx])
```

<a id="sym-210239"></a>

## UAnimGenAutoEncoder::GetAttributeNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 322 · function

```
int32 UAnimGenAutoEncoder::GetAttributeNum() const
```

Возвращает результат AttributeNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает AttributeNames.Num()
```

<a id="sym-210240"></a>

## UAnimGenAutoEncoder::GetAttributeName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 327 · function

```
FName UAnimGenAutoEncoder::GetAttributeName(const int32 FrameAttributeIdx) const
```

AST · строки 327–331

```
329 Если (FrameAttributeIdx < 0 || FrameAttributeIdx >= AttributeNames.Num())
329   Возвращает NAME_None
330 Возвращает AttributeNames[FrameAttributeIdx]
```

<a id="sym-210241"></a>

## UAnimGenAutoEncoder::GetAttributeType

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 333 · function

```
EAnimDatabaseAttributeType UAnimGenAutoEncoder::GetAttributeType(const int32 FrameAttributeIdx) const
```

AST · строки 333–337

```
335 Если (FrameAttributeIdx < 0 || FrameAttributeIdx >= AttributeTypes.Num())
335   Возвращает EAnimDatabaseAttributeType::Null
336 Возвращает AttributeTypes[FrameAttributeIdx]
```

<a id="sym-210242"></a>

## UAnimGenAutoEncoder::FindAttributeIndex

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 339 · function

```
int32 UAnimGenAutoEncoder::FindAttributeIndex(const FName FrameAttributeName) const
```

Возвращает результат AttributeNames.Find с аргументами FrameAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает AttributeNames.Find(FrameAttributeName)
```

<a id="sym-210243"></a>

## UAnimGenAutoEncoder::GetAttributeNames

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 344 · function

```
const TArray<FName> & UAnimGenAutoEncoder::GetAttributeNames() const
```

Границы Ctags · строки 344–347

```
346 Возвращает AttributeNames
```

<a id="sym-210244"></a>

## UAnimGenAutoEncoder::GetAttributeTypes

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 349 · function

```
const TArray<EAnimDatabaseAttributeType> & UAnimGenAutoEncoder::GetAttributeTypes() const
```

Границы Ctags · строки 349–352

```
351 Возвращает AttributeTypes
```

<a id="sym-210245"></a>

## UAnimGenAutoEncoder::GetContentHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 354 · function

```
int32 UAnimGenAutoEncoder::GetContentHash() const
```

AST · строки 354–364

```
356 Если (EncoderNetwork && DecoderNetwork)
358   Возвращает EncoderNetwork->GetContentHash() ^ DecoderNetwork->GetContentHash()
360 Иначе
362   Возвращает 0
```

<a id="sym-210246"></a>

## UAnimGenAutoEncoder::GetBoneParents

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 366 · function

```
const TArray<int32> & UAnimGenAutoEncoder::GetBoneParents() const
```

Границы Ctags · строки 366–369

```
368 Возвращает BoneParents
```

<a id="sym-210247"></a>

## UAnimGenAutoEncoder::GetBoneParent

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 371 · function

```
int32 UAnimGenAutoEncoder::GetBoneParent(const int32 BoneIdx) const
```

AST · строки 371–374

```
373 Возвращает BoneParents.IsValidIndex(BoneIdx) ? BoneParents[BoneIdx] : INDEX_NONE
```

<a id="sym-210248"></a>

## UAnimGenAutoEncoder::ToPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 376 · function

```
void UAnimGenAutoEncoder::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const UE::AnimDatabase::FPoseDataConstView & InPoseData) const
```

AST · строки 376–381

```
380 Вызывает ToPoseVectors(OutPoseVectors, InPoseData, UE::Learning::FIndexSet(0, GetBoneNum()))
```

<a id="sym-210249"></a>

## UAnimGenAutoEncoder::FromPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 383 · function

```
void UAnimGenAutoEncoder::FromPoseVectors(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations) const
```

AST · строки 383–390

```
389 Вызывает FromPoseVectors(OutPoseData, InPoseVectors, InRootLocations, InRootRotations, UE::Learning::FIndexSet(0, GetBoneNum()))
```

<a id="sym-210250"></a>

## UAnimGenAutoEncoder::SetDefaultPoseData

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 392 · function

```
void UAnimGenAutoEncoder::SetDefaultPoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData) const
```

AST · строки 392–395

```
394 Вызывает SetDefaultPoseData(OutPoseData, UE::Learning::FIndexSet(0, GetBoneNum()))
```

<a id="sym-210251"></a>

## UAnimGenAutoEncoder::ToPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 397 · function

```
void UAnimGenAutoEncoder::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const UE::AnimDatabase::FPoseDataConstView & InPoseData,const UE::Learning::FIndexSet BoneIndices) const
```

Передаёт управление UE::AnimDatabase::PoseData::ToPoseVectors с аргументами  OutPoseVectors, InPoseData, AutoEncodedBoneLocationIndices, AutoEncodedBoneRotationIndices, AutoEncodedBoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices. Сам вызов записан как отдельная инструкция.

AST · строки 397–412

```
402 Вызывает UE::AnimDatabase::PoseData::ToPoseVectors( OutPoseVectors, InPoseData, AutoEncodedBoneLocationIndices, AutoEncodedBoneRotationIndices, AutoEncodedBoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices)
```

<a id="sym-210252"></a>

## UAnimGenAutoEncoder::FromPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 414 · function

```
void UAnimGenAutoEncoder::FromPoseVectors(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations,const UE::Learning::FIndexSet BoneIndices) const
```

Передаёт управление UE::AnimDatabase::PoseData::FromPoseVectors с аргументами  OutPoseData, InPoseVectors, InRootLocations, InRootRotations, AutoEncodedBoneLocationIndices, AutoEncodedBoneRotationIndices, AutoEncodedBoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices. Сам вызов записан как отдельная инструкция.

AST · строки 414–433

```
421 Вызывает UE::AnimDatabase::PoseData::FromPoseVectors( OutPoseData, InPoseVectors, InRootLocations, InRootRotations, AutoEncodedBoneLocationIndices, AutoEncodedBoneRotationIndices, AutoEncodedBoneScaleIndices, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices)
```

<a id="sym-210253"></a>

## UAnimGenAutoEncoder::SetDefaultPoseData

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 435 · function

```
void UAnimGenAutoEncoder::SetDefaultPoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const UE::Learning::FIndexSet BoneIndices) const
```

Передаёт управление UE::AnimDatabase::PoseData::SetDefaultPoseData с аргументами  OutPoseData, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices. Сам вызов записан как отдельная инструкция.

AST · строки 435–445

```
439 Вызывает UE::AnimDatabase::PoseData::SetDefaultPoseData( OutPoseData, DefaultBoneLocations, DefaultBoneRotations, DefaultBoneScales, BoneIndices)
```

<a id="sym-210254"></a>

## UAnimGenAutoEncoder::NormalizePoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 447 · function

```
void UAnimGenAutoEncoder::NormalizePoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

AST · строки 447–453

```
449 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorOffset.Num())
450 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorScale.Num())
452 Вызывает UE::AnimDatabase::Math::NormalizeInplace(InOutPoseVectors, PoseVectorOffset, PoseVectorScale)
```

<a id="sym-210255"></a>

## UAnimGenAutoEncoder::DenormalizePoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 455 · function

```
void UAnimGenAutoEncoder::DenormalizePoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

AST · строки 455–461

```
457 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorOffset.Num())
458 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorScale.Num())
460 Вызывает UE::AnimDatabase::Math::DenormalizeInplace(InOutPoseVectors, PoseVectorOffset, PoseVectorScale)
```

<a id="sym-210256"></a>

## UAnimGenAutoEncoder::ClampPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 463 · function

```
void UAnimGenAutoEncoder::ClampPoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

AST · строки 463–469

```
465 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorMin.Num())
466 Вызывает check(InOutPoseVectors.Num<1>() == PoseVectorMax.Num())
468 Вызывает UE::AnimDatabase::Math::ClampInplace(InOutPoseVectors, PoseVectorMin, PoseVectorMax)
```

<a id="sym-210257"></a>

## UAnimGenAutoEncoderDebugDraw_ContactTimings::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 473 · function

```
void UAnimGenAutoEncoderDebugDraw_ContactTimings::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

AST · строки 473–534

```
491 Объявляет — const int32 LeftToeBoneIndex = InAutoEncoder->FindBoneIndex(LeftToeBoneName);
492 Объявляет — const int32 LeftToeContactAttributeIndex = InAutoEncoder->FindAttributeIndex(LeftContactCurveAttribute);
494 Если (LeftToeBoneIndex != INDEX_NONE && LeftToeContactAttributeIndex != INDEX_NONE)
496   Вызывает UDrawDebugLibrary::DrawDebugCircle( Drawer, UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(InOriginalPoseState, LeftToeBoneIndex), FRotator::ZeroRotator, UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(OriginalColor), true, ContactCircleRadius * UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute(InOriginalPoseState, LeftToeContactAttributeIndex))
504   Вызывает UDrawDebugLibrary::DrawDebugCircle( Drawer, UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(InReconstructedPoseState, LeftToeBoneIndex), FRotator::ZeroRotator, UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(ReconstructedColor), true, ContactCircleRadius * UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute(InReconstructedPoseState, LeftToeContactAttributeIndex))
513 Объявляет — const int32 RightToeBoneIndex = InAutoEncoder->FindBoneIndex(RightToeBoneName);
514 Объявляет — const int32 RightToeContactAttributeIndex = InAutoEncoder->FindAttributeIndex(RightContactCurveAttribute);
516 Если (RightToeBoneIndex != INDEX_NONE && RightToeContactAttributeIndex != INDEX_NONE)
518   Вызывает UDrawDebugLibrary::DrawDebugCircle( Drawer, UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(InOriginalPoseState, RightToeBoneIndex), FRotator::ZeroRotator, UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(OriginalColor), true, ContactCircleRadius * UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute(InOriginalPoseState, RightToeContactAttributeIndex))
526   Вызывает UDrawDebugLibrary::DrawDebugCircle( Drawer, UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(InReconstructedPoseState, RightToeBoneIndex), FRotator::ZeroRotator, UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(ReconstructedColor), true, ContactCircleRadius * UAnimDatabasePoseStateLibrary::PoseStateFloatAttribute(InReconstructedPoseState, RightToeContactAttributeIndex))
```

<a id="sym-210258"></a>

## UAnimGenAutoEncoderDebugDraw_Attributes::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenAutoEncoder.cpp, строка 536 · function

```
void UAnimGenAutoEncoderDebugDraw_Attributes::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

AST · строки 536–594

```
554 Объявляет — const int32 AttributeNum = UAnimDatabasePoseStateLibrary::PoseStateAttributeNum(InOriginalPoseState);
556 Объявляет — const float Offset = VerticalSpacing + CharacterIdx * 2 * AttributeNum * VerticalSpacing;
558 Объявляет — FDrawDebugCanvasTextSettings Settings;
559 Записывает в Settings.bShadow значение true
561 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
563   Вызывает UDrawDebugLibrary::DrawDebugCanvasStringView( CanvasDrawer, FVector2D(VerticalSpacing, Offset + AttributeIdx * 2 * VerticalSpacing), FString::Printf(TEXT("%s (%s)"), *UAnimDatabasePoseStateLibrary::PoseStateAttributeName(InOriginalPoseState, AttributeIdx).ToString(), UAnimDatabaseFrameAttributeLibrary::AttributeTypeNameInternal(UAnimDatabasePoseStateLibrary::PoseStateAttributeType(InOriginalPoseState, AttributeIdx))), IdentifierColor, Settings)
573 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
575   Вызывает UDrawDebugLibrary::DrawDebugCanvasStringView( CanvasDrawer, FVector2D(VerticalSpacing + PropertyHorizontalOffset, Offset + AttributeIdx * 2 * VerticalSpacing), UAnimDatabasePoseStateLibrary::PoseStateIsAttributeActive(InOriginalPoseState, AttributeIdx) ? *UAnimDatabasePoseStateLibrary::PoseStateAttributeString(InOriginalPoseState, AttributeIdx) : TEXT("Inactive"), OriginalColor, Settings)
584 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
586   Вызывает UDrawDebugLibrary::DrawDebugCanvasStringView( CanvasDrawer, FVector2D(VerticalSpacing + PropertyHorizontalOffset, Offset + AttributeIdx * 2 * VerticalSpacing + VerticalSpacing), UAnimDatabasePoseStateLibrary::PoseStateIsAttributeActive(InReconstructedPoseState, AttributeIdx) ? *UAnimDatabasePoseStateLibrary::PoseStateAttributeString(InReconstructedPoseState, AttributeIdx) : TEXT("Inactive"), ReconstructedColor, Settings)
```

<a id="sym-210259"></a>

## UAnimGenBehavior::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 20 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 20–24

```
22 Вызывает UE_LOGFMT(LogAnimGen, Error, "SpecifyControl must be implemented by Behavior.")
23 Возвращает FAnimGenControlSchemaElement()
```

<a id="sym-210260"></a>

## UAnimGenBehavior::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 26 · function

```
void UAnimGenBehavior::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 26–39

```
39 Пустое тело функции.
```

<a id="sym-210261"></a>

## UAnimGenBehavior::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 41 · function

```
void UAnimGenBehavior::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 41–45

```
43 Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeControlSets must be implemented by Behavior.")
44 Вызывает OutControlSets.Empty()
```

<a id="sym-210262"></a>

## UAnimGenBehavior_Uncontrolled::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 47 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_Uncontrolled::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

Возвращает результат UAnimGenControls::SpecifyNullControl с аргументами InControlSchema. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UAnimGenControls::SpecifyNullControl(InControlSchema)
```

<a id="sym-210263"></a>

## UAnimGenBehavior_Uncontrolled::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 52 · function

```
void UAnimGenBehavior_Uncontrolled::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 52–55

```
54 Вызывает OutControlSets.Add(UAnimGenControls::MakeNullControlSet(InControlObject, InFrameRanges))
```

<a id="sym-210264"></a>

## UAnimGenBehavior_TrajectoryFollow::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 57 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_TrajectoryFollow::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

Возвращает результат UAnimGenControls::SpecifyTrajectoryControl с аргументами InControlSchema, TrajectorySampleNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает UAnimGenControls::SpecifyTrajectoryControl(InControlSchema, TrajectorySampleNum)
```

<a id="sym-210265"></a>

## UAnimGenBehavior_TrajectoryFollow::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 62 · function

```
void UAnimGenBehavior_TrajectoryFollow::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 62–73

```
65 Объявляет — const FAnimDatabaseFrameRanges TrimmedRanges = UAnimDatabaseFrameRangesLibrary::FrameRangesIntersection( InFrameRanges, UAnimDatabaseFrameRangesLibrary::FrameRangesTrim( UAnimDatabaseFrameRangesLibrary::FrameRangesAll(InDatabase), FMath::RoundToInt(TrajectoryPastTime * InDatabase->GetFrameRate().AsDecimal()), FMath::RoundToInt(TrajectoryFutureTime * InDatabase->GetFrameRate().AsDecimal())));
72 Вызывает OutControlSets.Add(UAnimGenControls::MakeTrajectoryControlSetFromDatabase(InControlObject, InDatabase, TrimmedRanges, TrajectorySampleNum, TrajectoryFutureTime, TrajectoryPastTime, TrajectoryForwardVector))
```

<a id="sym-210266"></a>

## UAnimGenBehavior_TrajectoryFollow::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 75 · function

```
void UAnimGenBehavior_TrajectoryFollow::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 75–92

```
90 Объявляет — const FTransform RootTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState);
91 Вызывает UAnimGenControls::DrawDebugTrajectoryControl(Drawer, InControlObject, InControlObjectElement, RootTransform, IdentifierColor, 25.0f, 5.0f, 1.0f, 1.0f)
```

<a id="sym-210267"></a>

## UAnimGenBehavior_VelocityFollow::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 95 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_VelocityFollow::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 95–106

```
97 Возвращает UAnimGenControls::SpecifyStructControlFromArrayViews(InControlSchema, { TEXT("LinearVelocity"), TEXT("AngularVelocity"), }, { UAnimGenControls::SpecifyLinearVelocityControl(InControlSchema), UAnimGenControls::SpecifyAngularVelocityControl(InControlSchema), })
```

<a id="sym-210268"></a>

## UAnimGenBehavior_VelocityFollow::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 108 · function

```
void UAnimGenBehavior_VelocityFollow::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 108–119

```
110 Вызывает OutControlSets.Add(UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("LinearVelocity"), TEXT("AngularVelocity"), }, { UAnimGenControls::MakeRootLinearVelocityControlSetFromDatabase(InControlObject, InDatabase, InFrameRanges), UAnimGenControls::MakeRootAngularVelocityControlSetFromDatabase(InControlObject, InDatabase, InFrameRanges), }))
```

<a id="sym-210269"></a>

## UAnimGenBehavior_VelocityFollow::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 121 · function

```
void UAnimGenBehavior_VelocityFollow::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 121–144

```
136 Объявляет — FAnimGenControlObjectElement LinearVelocityControl, AngularVelocityControl;
137 Вызывает UAnimGenControls::GetStructControlElement(LinearVelocityControl, InControlObject, InControlObjectElement, TEXT("LinearVelocity"))
138 Вызывает UAnimGenControls::GetStructControlElement(AngularVelocityControl, InControlObject, InControlObjectElement, TEXT("AngularVelocity"))
140 Объявляет — const FTransform RootTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState);
142 Вызывает UAnimGenControls::DrawDebugLinearVelocityControl(Drawer, InControlObject, LinearVelocityControl, RootTransform, RootTransform.GetLocation() + FVector(0.0f, 0.0f, 10.0f), IdentifierColor, 1.0f, 1.0f)
143 Вызывает UAnimGenControls::DrawDebugAngularVelocityControl(Drawer, InControlObject, AngularVelocityControl, RootTransform, RootTransform.GetLocation() + FVector(0.0f, 0.0f, 10.0f), IdentifierColor, 1.0f, 1.0f)
```

<a id="sym-210270"></a>

## UAnimGenBehavior_MoveToTarget::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 146 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_MoveToTarget::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 146–157

```
148 Возвращает UAnimGenControls::SpecifyStructControlFromArrayViews(InControlSchema, { TEXT("Location"), TEXT("Direction"), }, { UAnimGenControls::SpecifyLocationControl(InControlSchema), UAnimGenControls::SpecifyOptionalControl(InControlSchema, UAnimGenControls::SpecifyDirectionControl(InControlSchema)), })
```

<a id="sym-210271"></a>

## UAnimGenBehavior_MoveToTarget::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 159 · function

```
void UAnimGenBehavior_MoveToTarget::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 159–183

```
161 Объявляет — const FAnimGenControlSet LocationControlSet = UAnimGenControls::MakeRootLocationAtRangeEndControlSetFromDatabase(InControlObject, InDatabase, InFrameRanges);
162 Объявляет — const FAnimGenControlSet DirectionControlSet = UAnimGenControls::MakeRootDirectionAtRangeEndControlSetFromDatabase(InControlObject, InDatabase, InFrameRanges);
164 Вызывает OutControlSets.Add(UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("Location"), TEXT("Direction"), }, { LocationControlSet, UAnimGenControls::MakeOptionalValidControlSet(InControlObject, DirectionControlSet), }))
174 Вызывает OutControlSets.Add(UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("Location"), TEXT("Direction"), }, { LocationControlSet, UAnimGenControls::MakeOptionalNullControlSet(InControlObject, InFrameRanges), }))
```

<a id="sym-210272"></a>

## UAnimGenBehavior_MoveToTarget::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 185 · function

```
void UAnimGenBehavior_MoveToTarget::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 185–217

```
200 Объявляет — FAnimGenControlObjectElement LocationControl, OptionalDirectionControl;
201 Вызывает UAnimGenControls::GetStructControlElement(LocationControl, InControlObject, InControlObjectElement, TEXT("Location"))
202 Вызывает UAnimGenControls::GetStructControlElement(OptionalDirectionControl, InControlObject, InControlObjectElement, TEXT("Direction"))
204 Объявляет — const FTransform RootTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState);
206 Вызывает UAnimGenControls::DrawDebugLocationControl(Drawer, InControlObject, LocationControl, RootTransform, IdentifierColor, 10.0f, 1.0f)
208 Объявляет — FAnimGenControlObjectElement DirectionControl;
209 Объявляет — EAnimGenOptionalControl OptionalControl;
210 Вызывает UAnimGenControls::GetOptionalControl(OptionalControl, DirectionControl, InControlObject, OptionalDirectionControl)
211 Если (OptionalControl == EAnimGenOptionalControl::Valid)
213   Объявляет — FVector Location = FVector::ZeroVector;
214   Вызывает UAnimGenControls::GetLocationControl(Location, InControlObject, LocationControl, RootTransform)
215   Вызывает UAnimGenControls::DrawDebugDirectionControl(Drawer, InControlObject, DirectionControl, RootTransform, Location + FVector(0.0f, 0.0, 1.0f), IdentifierColor, 25.0f, 1.0f, 1.0f)
```

<a id="sym-210273"></a>

## UAnimGenBehavior_TrajectoryInteraction::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 219 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_TrajectoryInteraction::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 219–238

```
221 Возвращает UAnimGenControls::SpecifyStructControlFromArrayViews(InControlSchema, { TEXT("Trajectory"), TEXT("Interaction") }, { UAnimGenControls::SpecifyTrajectoryControl(InControlSchema, TrajectorySampleNum), UAnimGenControls::SpecifyOptionalControl(InControlSchema, UAnimGenControls::SpecifyStructControlFromArrayViews(InControlSchema, { TEXT("Location"), TEXT("Direction"), }, { UAnimGenControls::SpecifyLocationControl(InControlSchema), UAnimGenControls::SpecifyDirectionControl(InControlSchema) })) })
```

<a id="sym-210274"></a>

## UAnimGenBehavior_TrajectoryInteraction::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 240 · function

```
void UAnimGenBehavior_TrajectoryInteraction::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 240–288

```
243 Объявляет — const FAnimDatabaseFrameRanges TrimmedRanges = UAnimDatabaseFrameRangesLibrary::FrameRangesIntersection( InFrameRanges, UAnimDatabaseFrameRangesLibrary::FrameRangesTrim( UAnimDatabaseFrameRangesLibrary::FrameRangesAll(InDatabase), FMath::RoundToInt(TrajectoryPastTime * InDatabase->GetFrameRate().AsDecimal()), FMath::RoundToInt(TrajectoryFutureTime * InDatabase->GetFrameRate().AsDecimal())));
250 Объявляет — FAnimGenControlSet InteractionFacingControlSet;
252 Если (bUseMirroredInteractionForwardVector)
254   Объявляет — const int32 InteractionBoneIndex = InDatabase->FindBoneIndex(InteractionBoneName);
256   Объявляет — const FAnimDatabaseFrameAttribute GlobalDirectionAttribute = UAnimDatabaseFrameAttributeLibrary::FrameAttributeSelect( UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromNotMirrored(InDatabase, TrimmedRanges), UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttribute(InDatabase, TrimmedRanges, InteractionBoneIndex, InteractionForwardVector), UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttribute(InDatabase, TrimmedRanges, InteractionBoneIndex, InteractionMirroredForwardVector));
261   Записывает в InteractionFacingControlSet значение UAnimGenControls::MakeDirectionControlSet(InControlObject, GlobalDirectionAttribute, UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(InDatabase, TrimmedRanges))
263 Иначе
265   Записывает в InteractionFacingControlSet значение UAnimGenControls::MakeBoneGlobalDirectionControlSetFromName(InControlObject, InDatabase, TrimmedRanges, InteractionBoneName, InteractionForwardVector)
268 Вызывает OutControlSets.Add(UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("Trajectory"), TEXT("Interaction") }, { UAnimGenControls::MakeTrajectoryControlSetFromDatabase(InControlObject, InDatabase, TrimmedRanges, TrajectorySampleNum, TrajectoryFutureTime, TrajectoryPastTime, TrajectoryForwardVector), UAnimGenControls::MakeOptionalControlSet(InControlObject, UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("Location"), TEXT("Direction") }, { UAnimGenControls::MakeBoneGlobalLocationControlSetFromName(InControlObject, InDatabase, TrimmedRanges, InteractionBoneName), InteractionFacingControlSet, }), UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromActiveRanges( InteractionRanges ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(InDatabase, TrimmedRanges, InteractionRanges) : TrimmedRanges, TrimmedRanges)) }))
```

<a id="sym-210275"></a>

## UAnimGenBehavior_TrajectoryInteraction::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 290 · function

```
void UAnimGenBehavior_TrajectoryInteraction::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 290–329

```
305 Объявляет — FAnimGenControlObjectElement TrajectoryControl, InteractionControl;
306 Вызывает UAnimGenControls::GetStructControlElement(TrajectoryControl, InControlObject, InControlObjectElement, TEXT("Trajectory"))
307 Вызывает UAnimGenControls::GetStructControlElement(InteractionControl, InControlObject, InControlObjectElement, TEXT("Interaction"))
309 Объявляет — const FTransform RootTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState);
311 Вызывает UAnimGenControls::DrawDebugTrajectoryControl(Drawer, InControlObject, TrajectoryControl, RootTransform, IdentifierColor, 25.0f, 5.0f, 1.0f, 1.0f)
313 Объявляет — EAnimGenOptionalControl Option;
314 Объявляет — FAnimGenControlObjectElement InteractionControlStruct;
315 Вызывает UAnimGenControls::GetOptionalControl(Option, InteractionControlStruct, InControlObject, InteractionControl)
317 Если (Option == EAnimGenOptionalControl::Valid)
319   Объявляет — FAnimGenControlObjectElement LocationControl, DirectionControl;
320   Вызывает UAnimGenControls::GetStructControlElement(LocationControl, InControlObject, InteractionControlStruct, TEXT("Location"))
321   Вызывает UAnimGenControls::GetStructControlElement(DirectionControl, InControlObject, InteractionControlStruct, TEXT("Direction"))
323   Объявляет — FVector InteractionLocation = FVector::ZeroVector;
324   Вызывает UAnimGenControls::GetLocationControl(InteractionLocation, InControlObject, LocationControl, RootTransform)
326   Вызывает UAnimGenControls::DrawDebugLocationControl(Drawer, InControlObject, LocationControl, RootTransform, IdentifierColor, 10.0f, 2.0f)
327   Вызывает UAnimGenControls::DrawDebugDirectionControl(Drawer, InControlObject, DirectionControl, RootTransform, InteractionLocation, IdentifierColor, 25.0f, 1.0f, 2.0f)
```

<a id="sym-210276"></a>

## UAnimGenBehavior_Tagged::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 332 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_Tagged::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 332–353

```
334 Объявляет — const int32 TagNum = TagRanges.Num();
336 Объявляет — TArray<FName, TInlineAllocator<32>> TagNames;
337 Вызывает TagNames.Reserve(TagNum)
339 Цикл — for (int32 TagIdx = 0; TagIdx < TagNum; TagIdx++)
341   Вызывает TagNames.AddUnique(TagRanges[TagIdx].Name)
344 Возвращает UAnimGenControls::SpecifyStructControlFromArrayViews(InControlSchema, { TEXT("Behavior"), TEXT("Tags"), }, { Behavior ? Behavior->SpecifyControl(InControlSchema) : UAnimGenControls::SpecifyNullControl(InControlSchema), UAnimGenControls::SpecifyNamedInclusiveDiscreteControlFromArrayView(InControlSchema, TagNames), })
```

<a id="sym-210277"></a>

## UAnimGenBehavior_Tagged::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 355 · function

```
void UAnimGenBehavior_Tagged::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 355–395

```
357 Объявляет — const int32 TagNum = TagRanges.Num();
359 Объявляет — TArray<FName, TInlineAllocator<32>> TagNames;
360 Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<32>> TagFrameRanges;
361 Вызывает TagNames.Reserve(TagNum)
362 Вызывает TagFrameRanges.Reserve(TagNum)
364 Цикл — for (int32 TagIdx = 0; TagIdx < TagNum; TagIdx++)
366   Если (TagNames.Contains(TagRanges[TagIdx].Name))
366     Переходит к следующей итерации — continue;
368   Объявляет — const FAnimDatabaseFrameRanges Ranges = UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(InDatabase, InFrameRanges, TagRanges[TagIdx].FrameRanges);
370   Если (Ranges.IsValid() && !Ranges.FrameRangeSet->IsEmpty())
372     Вызывает TagNames.Add(TagRanges[TagIdx].Name)
373     Вызывает TagFrameRanges.Add(Ranges)
377 Объявляет — TArray<FAnimGenControlSet> SubBehaviorControlSets;
378 Если (Behavior)
380   Вызывает Behavior->MakeControlSets(SubBehaviorControlSets, InControlObject, InDatabase, InFrameRanges)
383 Перебор — for (const FAnimGenControlSet& ControlSet : SubBehaviorControlSets)
385   Вызывает OutControlSets.Add(UAnimGenControls::MakeStructControlSetFromArrayViews(InControlObject, { TEXT("Behavior"), TEXT("Tags") }, { ControlSet, UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews(InControlObject, UAnimGenControls::ControlSetFrameRanges(ControlSet), TagNames, TagFrameRanges), }))
```

<a id="sym-210278"></a>

## UAnimGenBehavior_Tagged::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 397 · function

```
void UAnimGenBehavior_Tagged::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 397–443

```
412 Объявляет — FAnimGenControlObjectElement BehaviorControl, TagsControl;
413 Вызывает UAnimGenControls::GetStructControlElement(BehaviorControl, InControlObject, InControlObjectElement, TEXT("Behavior"))
414 Вызывает UAnimGenControls::GetStructControlElement(TagsControl, InControlObject, InControlObjectElement, TEXT("Tags"))
416 Вызывает UAnimGenControls::DrawDebugNamedInclusiveDiscreteControl( Drawer, InControlObject, TagsControl, TEXT(""), UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState).GetLocation() + TagDebugDrawOffset, FRotator(0.0f, -90.0f, 0.0f), 10.0f, IdentifierColor)
426 Если (Behavior)
428   Вызывает Behavior->DrawDebugControl( Drawer, CanvasDrawer, InControlObject, BehaviorControl, InPoseState, InDatabase, InAutoEncoder, CharacterIdx, SequenceIdx, SequenceTime, RangeStart, RangeLength, IdentifierColor)
```

<a id="sym-210279"></a>

## UAnimGenBehavior_Optional::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 445 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_Optional::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 445–451

```
447 Возвращает UAnimGenControls::SpecifyOptionalControl( InControlSchema, Behavior ? Behavior->SpecifyControl(InControlSchema) : UAnimGenControls::SpecifyNullControl(InControlSchema), EncodingSize)
```

<a id="sym-210280"></a>

## UAnimGenBehavior_Optional::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 453 · function

```
void UAnimGenBehavior_Optional::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 453–467

```
455 Объявляет — TArray<FAnimGenControlSet> SubControlSets;
456 Если (Behavior)
458   Вызывает Behavior->MakeControlSets(SubControlSets, InControlObject, InDatabase, InFrameRanges)
461 Перебор — for (const FAnimGenControlSet& SubControlSet : SubControlSets)
463   Вызывает OutControlSets.Add(UAnimGenControls::MakeOptionalValidControlSet(InControlObject, SubControlSet))
466 Вызывает OutControlSets.Add(UAnimGenControls::MakeOptionalNullControlSet(InControlObject, InFrameRanges))
```

<a id="sym-210281"></a>

## UAnimGenBehavior_Optional::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 469 · function

```
void UAnimGenBehavior_Optional::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 469–505

```
484 Объявляет — EAnimGenOptionalControl Option = EAnimGenOptionalControl::Null;
485 Объявляет — FAnimGenControlObjectElement SubControl;
486 Вызывает UAnimGenControls::GetOptionalControl(Option, SubControl, InControlObject, InControlObjectElement)
488 Если (Behavior && Option == EAnimGenOptionalControl::Valid)
490   Вызывает Behavior->DrawDebugControl( Drawer, CanvasDrawer, InControlObject, SubControl, InPoseState, InDatabase, InAutoEncoder, CharacterIdx, SequenceIdx, SequenceTime, RangeStart, RangeLength, IdentifierColor)
```

<a id="sym-210282"></a>

## UAnimGenBehavior_Encoded::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 507 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_Encoded::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 507–515

```
509 Возвращает UAnimGenControls::SpecifyEncodingControl( InControlSchema, Behavior ? Behavior->SpecifyControl(InControlSchema) : UAnimGenControls::SpecifyNullControl(InControlSchema), EncodingSize, HiddenLayerNum, ActivationFunction)
```

<a id="sym-210283"></a>

## UAnimGenBehavior_Encoded::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 517 · function

```
void UAnimGenBehavior_Encoded::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 517–529

```
519 Объявляет — TArray<FAnimGenControlSet> SubControlSets;
520 Если (Behavior)
522   Вызывает Behavior->MakeControlSets(SubControlSets, InControlObject, InDatabase, InFrameRanges)
525 Перебор — for (const FAnimGenControlSet& SubControlSet : SubControlSets)
527   Вызывает OutControlSets.Add(UAnimGenControls::MakeEncodingControlSet(InControlObject, SubControlSet))
```

<a id="sym-210284"></a>

## UAnimGenBehavior_Encoded::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 531 · function

```
void UAnimGenBehavior_Encoded::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 531–566

```
546 Объявляет — FAnimGenControlObjectElement SubControl;
547 Вызывает UAnimGenControls::GetEncodingControl(SubControl, InControlObject, InControlObjectElement)
549 Если (Behavior)
551   Вызывает Behavior->DrawDebugControl( Drawer, CanvasDrawer, InControlObject, SubControl, InPoseState, InDatabase, InAutoEncoder, CharacterIdx, SequenceIdx, SequenceTime, RangeStart, RangeLength, IdentifierColor)
```

<a id="sym-210285"></a>

## UAnimGenBehavior_Multi::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 568 · function

```
FAnimGenControlSchemaElement UAnimGenBehavior_Multi::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

AST · строки 568–585

```
570 Объявляет — TArray<FName, TInlineAllocator<32>> SubBehaviorNames;
571 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<32>> SubBehaviorElements;
573 Объявляет — const int32 BehaviorNum = Behaviors.Num();
575 Цикл — for (int32 BehaviorIdx = 0 ; BehaviorIdx < BehaviorNum; BehaviorIdx++)
577   Если (Behaviors[BehaviorIdx].Behavior)
579     Вызывает SubBehaviorNames.Add(Behaviors[BehaviorIdx].Name)
580     Вызывает SubBehaviorElements.Add(UAnimGenControls::SpecifyEncodingControl(InControlSchema, Behaviors[BehaviorIdx].Behavior->SpecifyControl(InControlSchema)))
584 Возвращает UAnimGenControls::SpecifyExclusiveUnionControlFromArrayViews(InControlSchema, SubBehaviorNames, SubBehaviorElements)
```

<a id="sym-210286"></a>

## UAnimGenBehavior_Multi::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 587 · function

```
void UAnimGenBehavior_Multi::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

AST · строки 587–607

```
589 Объявляет — const int32 BehaviorNum = Behaviors.Num();
591 Цикл — for (int32 BehaviorIdx = 0; BehaviorIdx < BehaviorNum; BehaviorIdx++)
593   Если (Behaviors[BehaviorIdx].Behavior)
595     Объявляет — const FAnimDatabaseFrameRanges BehaviorFramesRanges = Behaviors[BehaviorIdx].FrameRanges ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(InDatabase, InFrameRanges, Behaviors[BehaviorIdx].FrameRanges) : InFrameRanges;
598     Объявляет — TArray<FAnimGenControlSet> SubBehaviorControlSets;
599     Вызывает Behaviors[BehaviorIdx].Behavior->MakeControlSets(SubBehaviorControlSets, InControlObject, InDatabase, BehaviorFramesRanges)
601     Перебор — for (const FAnimGenControlSet& ControlSet : SubBehaviorControlSets)
603       Вызывает OutControlSets.Add(UAnimGenControls::MakeExclusiveUnionControlSet(InControlObject, Behaviors[BehaviorIdx].Name, UAnimGenControls::MakeEncodingControlSet(InControlObject, ControlSet)))
```

<a id="sym-210287"></a>

## UAnimGenBehavior_Multi::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 609 · function

```
void UAnimGenBehavior_Multi::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

AST · строки 609–664

```
624 Объявляет — const FTransform RootTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(InPoseState);
626 Объявляет — FName BehaviorName = NAME_None;
627 Объявляет — FAnimGenControlObjectElement EncodingElement, BehaviorElement;
628 Вызывает UAnimGenControls::GetExclusiveUnionControl(BehaviorName, EncodingElement, InControlObject, InControlObjectElement)
629 Вызывает UAnimGenControls::GetEncodingControl(BehaviorElement, InControlObject, EncodingElement)
631 Объявляет — FDrawDebugStringSettings Settings;
632 Записывает в Settings.Height значение 10.0f
633 Записывает в Settings.bCenterHorizontally значение true
634 Записывает в Settings.bCenterVertically значение true
636 Объявляет — FDrawDebugLineStyle LineStyle;
637 Записывает в LineStyle.Color значение IdentifierColor
639 Вызывает UDrawDebugLibrary::DrawDebugName(Drawer, BehaviorName, RootTransform.GetLocation() + FVector(0.0, 0.0, 240.0f), FRotator(0.0f, -90.0f, 0.0f), LineStyle, true, Settings)
641 Объявляет — const int32 BehaviorNum = Behaviors.Num();
643 Цикл — for (int32 BehaviorIdx = 0; BehaviorIdx < BehaviorNum; BehaviorIdx++)
645   Если (Behaviors[BehaviorIdx].Behavior && Behaviors[BehaviorIdx].Name == BehaviorName)
647     Вызывает Behaviors[BehaviorIdx].Behavior->DrawDebugControl( Drawer, CanvasDrawer, InControlObject, BehaviorElement, InPoseState, InDatabase, InAutoEncoder, CharacterIdx, SequenceIdx, SequenceTime, RangeStart, RangeLength, IdentifierColor)
661     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-210288"></a>

## UAnimGenBehaviorLibrary::MakeUncontrolledBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 668 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeUncontrolledBehaviorControl(FAnimGenControlObject & InControlObject)
```

Возвращает результат UAnimGenControls::MakeNullControl с аргументами InControlObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает UAnimGenControls::MakeNullControl(InControlObject)
```

<a id="sym-210289"></a>

## UAnimGenBehaviorLibrary::MakeIdleBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 673 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeIdleBehaviorControl(FAnimGenControlObject & InControlObject)
```

Возвращает результат UAnimGenControls::MakeNullControl с аргументами InControlObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает UAnimGenControls::MakeNullControl(InControlObject)
```

<a id="sym-210290"></a>

## UAnimGenBehaviorLibrary::MakeTrajectoryFollowBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 678 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTrajectoryFollowBehaviorControl(FAnimGenControlObject & InControlObject,const FTransformTrajectory & TransformTrajectory,const FTransform & RootBoneTransform,const int32 InTrajectorySampleNum,const float InTrajectoryFutureTime,const float InTrajectoryPastTime,const FVector InTrajectoryForwardVector)
```

Возвращает результат UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory с аргументами InControlObject, TransformTrajectory, RootBoneTransform, InTrajectorySampleNum, InTrajectoryFutureTime, InTrajectoryPastTime, InTrajectoryForwardVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–688

```
687 Возвращает UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory(InControlObject, TransformTrajectory, RootBoneTransform, InTrajectorySampleNum, InTrajectoryFutureTime, InTrajectoryPastTime, InTrajectoryForwardVector)
```

<a id="sym-210291"></a>

## UAnimGenBehaviorLibrary::MakeMoveToTargetBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 690 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeMoveToTargetBehaviorControl(FAnimGenControlObject & InControlObject,const FVector TargetLocation,const FVector TargetDirection,const bool bUseTargetDirection,const FTransform & RootBoneTransform)
```

AST · строки 690–708

```
697 Возвращает UAnimGenControls::MakeStructControlFromArrayViews(InControlObject, { TEXT("Location"), TEXT("Direction"), }, { UAnimGenControls::MakeLocationControl(InControlObject, TargetLocation, RootBoneTransform), bUseTargetDirection ? UAnimGenControls::MakeOptionalValidControl(InControlObject, UAnimGenControls::MakeDirectionControl(InControlObject, TargetDirection, RootBoneTransform)) : UAnimGenControls::MakeOptionalNullControl(InControlObject), })
```

<a id="sym-210292"></a>

## UAnimGenBehaviorLibrary::MakeTrajectoryInteractionBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 710 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTrajectoryInteractionBehaviorControl(FAnimGenControlObject & InControlObject,const FTransformTrajectory & TransformTrajectory,const FTransform & RootBoneTransform,const FVector InteractionLocation,const FVector InteractionDirection,const bool bInteractionActive,const int32 InTrajectorySampleNum,const float InTrajectoryFutureTime,const float InTrajectoryPastTime,const FVector InTrajectoryForwardVector)
```

AST · строки 710–741

```
722 Возвращает UAnimGenControls::MakeStructControlFromArrayViews(InControlObject, { TEXT("Trajectory"), TEXT("Interaction") }, { UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory(InControlObject, TransformTrajectory, RootBoneTransform, InTrajectorySampleNum, InTrajectoryFutureTime, InTrajectoryPastTime, InTrajectoryForwardVector), bInteractionActive ? UAnimGenControls::MakeOptionalValidControl(InControlObject, UAnimGenControls::MakeStructControlFromArrayViews(InControlObject, { TEXT("Location"), TEXT("Direction"), }, { UAnimGenControls::MakeLocationControl(InControlObject, InteractionLocation, RootBoneTransform), UAnimGenControls::MakeDirectionControl(InControlObject, InteractionDirection, RootBoneTransform), })) : UAnimGenControls::MakeOptionalNullControl(InControlObject) })
```

<a id="sym-210293"></a>

## UAnimGenBehaviorLibrary::MakeTaggedBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 743 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTaggedBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const TArray<FName> & DesiredTags)
```

Возвращает результат MakeTaggedBehaviorControlFromArrayView с аргументами InControlObject, BehaviorControlElement, DesiredTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–749

```
748 Возвращает MakeTaggedBehaviorControlFromArrayView(InControlObject, BehaviorControlElement, DesiredTags)
```

<a id="sym-210294"></a>

## UAnimGenBehaviorLibrary::MakeTaggedBehaviorControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 751 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTaggedBehaviorControlFromArrayView(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const TArrayView<const FName> DesiredTags)
```

AST · строки 751–765

```
756 Возвращает UAnimGenControls::MakeStructControlFromArrayViews(InControlObject, { TEXT("Behavior"), TEXT("Tags"), }, { BehaviorControlElement, UAnimGenControls::MakeNamedInclusiveDiscreteControlFromArrayView(InControlObject, DesiredTags), })
```

<a id="sym-210295"></a>

## UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 767 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement)
```

Возвращает результат UAnimGenControls::MakeOptionalValidControl с аргументами InControlObject, BehaviorControlElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–772

```
771 Возвращает UAnimGenControls::MakeOptionalValidControl(InControlObject, BehaviorControlElement)
```

<a id="sym-210296"></a>

## UAnimGenBehaviorLibrary::MakeNullOptionalBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 774 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeNullOptionalBehaviorControl(FAnimGenControlObject & InControlObject)
```

Возвращает результат UAnimGenControls::MakeOptionalNullControl с аргументами InControlObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–778

```
777 Возвращает UAnimGenControls::MakeOptionalNullControl(InControlObject)
```

<a id="sym-210297"></a>

## UAnimGenBehaviorLibrary::MakeEncodedBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 780 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeEncodedBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement)
```

Возвращает результат UAnimGenControls::MakeEncodingControl с аргументами InControlObject, BehaviorControlElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–785

```
784 Возвращает UAnimGenControls::MakeEncodingControl(InControlObject, BehaviorControlElement)
```

<a id="sym-210298"></a>

## UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControlOnCondition

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 787 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControlOnCondition(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const bool bCondition)
```

Возвращает результат UAnimGenControls::MakeOptionalControlOnCondition с аргументами InControlObject, BehaviorControlElement, bCondition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–793

```
792 Возвращает UAnimGenControls::MakeOptionalControlOnCondition(InControlObject, BehaviorControlElement, bCondition)
```

<a id="sym-210299"></a>

## UAnimGenBehaviorLibrary::MakeMultiBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 795 · function

```
FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeMultiBehaviorControl(FAnimGenControlObject & InControlObject,const FName Behavior,const FAnimGenControlObjectElement & BehaviorControlElement)
```

AST · строки 795–801

```
800 Возвращает UAnimGenControls::MakeExclusiveUnionControl(InControlObject, Behavior, UAnimGenControls::MakeEncodingControl(InControlObject, BehaviorControlElement))
```

<a id="sym-210300"></a>

## UAnimGenBehaviorLibrary::ProjectOntoFloor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 803 · function

```
FVector UAnimGenBehaviorLibrary::ProjectOntoFloor(const FVector Location,const float FloorHeight)
```

Возвращает результат FVector с аргументами Location.X, Location.Y, FloorHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает FVector(Location.X, Location.Y, FloorHeight)
```

<a id="sym-210301"></a>

## UAnimGenBehaviorLibrary::ClampToMaxDistanceFromVector

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 808 · function

```
FVector UAnimGenBehaviorLibrary::ClampToMaxDistanceFromVector(const FVector InVector,const FVector FromVector,const float MaxDistance)
```

AST · строки 808–824

```
813 Объявляет — const FVector Offset = InVector - FromVector;
814 Объявляет — const float SqDist = Offset.SquaredLength();
816 Если (SqDist > MaxDistance * MaxDistance)
818   Возвращает FromVector + MaxDistance * Offset.GetSafeNormal()
820 Иначе
822   Возвращает InVector
```

<a id="sym-210302"></a>

## UAnimGenBehaviorLibrary::ApplyStickDeadzoneAndSensitivity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 826 · function

```
void UAnimGenBehaviorLibrary::ApplyStickDeadzoneAndSensitivity(FVector & OutAxis,FVector & OutDirection,float & OutLength,bool & bOutNotInDeadzone,const FVector Axis,const float Deadzone,const float Sensitivity)
```

AST · строки 826–853

```
835 Объявляет — const float SafeDeadzone = FMath::Clamp(Deadzone, 0.0f, 1.0f - UE_SMALL_NUMBER);
837 Объявляет — const float AxisLength = Axis.Length();
839 Если (AxisLength < SafeDeadzone)
841   Записывает в OutAxis значение FVector::ZeroVector
842   Записывает в OutDirection значение FVector::ForwardVector
843   Записывает в OutLength значение 0.0f
844   Записывает в bOutNotInDeadzone значение false
846 Иначе
848   Записывает в OutDirection значение Axis.GetUnsafeNormal()
849   Записывает в OutLength значение FMath::Pow((AxisLength - SafeDeadzone) / (1.0f - SafeDeadzone), FMath::Max(Sensitivity, UE_SMALL_NUMBER))
850   Записывает в OutAxis значение OutLength * OutDirection
851   Записывает в bOutNotInDeadzone значение true
```

<a id="sym-210303"></a>

## UAnimGenBehaviorLibrary::IsStickNotInDeadzone

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 855 · function

```
bool UAnimGenBehaviorLibrary::IsStickNotInDeadzone(const FVector Axis,const float Deadzone)
```

AST · строки 855–858

```
857 Возвращает Axis.Length() >= FMath::Clamp(Deadzone, 0.0f, 1.0f - UE_SMALL_NUMBER)
```

<a id="sym-210304"></a>

## UAnimGenBehaviorLibrary::IsStickInDeadzone

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 860 · function

```
bool UAnimGenBehaviorLibrary::IsStickInDeadzone(const FVector Axis,const float Deadzone)
```

AST · строки 860–863

```
862 Возвращает Axis.Length() < FMath::Clamp(Deadzone, 0.0f, 1.0f - UE_SMALL_NUMBER)
```

<a id="sym-210305"></a>

## UAnimGenBehaviorLibrary::ApplyTriggerSensitivity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 865 · function

```
float UAnimGenBehaviorLibrary::ApplyTriggerSensitivity(const float Trigger,const float Sensitivity)
```

AST · строки 865–868

```
867 Возвращает FMath::Pow(Trigger, FMath::Max(Sensitivity, UE_SMALL_NUMBER))
```

<a id="sym-210306"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityFromAxis

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 870 · function

```
void UAnimGenBehaviorLibrary::UpdateDesiredVelocityFromAxis(FVector & OutDesiredVelocity,const FVector Axis,const float VelocitySpeed,const float Deadzone,const float Sensitivity)
```

AST · строки 870–894

```
877 Объявляет — FVector OutAxis = FVector::ZeroVector;
878 Объявляет — FVector OutDirection = FVector::ForwardVector;
879 Объявляет — float OutLength = 0.0f;
880 Объявляет — bool bOutNotInDeadZone = false;
882 Вызывает ApplyStickDeadzoneAndSensitivity( OutAxis, OutDirection, OutLength, bOutNotInDeadZone, Axis, Deadzone, Sensitivity)
893 Записывает в OutDesiredVelocity значение bOutNotInDeadZone ? VelocitySpeed * OutAxis : FVector::ZeroVector
```

<a id="sym-210307"></a>

## UAnimGenBehaviorLibrary::DesiredDirectionToRotation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 896 · function

```
FRotator UAnimGenBehaviorLibrary::DesiredDirectionToRotation(const FVector Direction)
```

AST · строки 896–899

```
898 Возвращает FVector(Direction.Y, -Direction.X, 0.0f).ToOrientationRotator()
```

<a id="sym-210308"></a>

## UAnimGenBehaviorLibrary::DesiredDirectionToRotationQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 901 · function

```
FQuat UAnimGenBehaviorLibrary::DesiredDirectionToRotationQuat(const FVector Direction)
```

AST · строки 901–904

```
903 Возвращает FVector(Direction.Y, -Direction.X, 0.0f).ToOrientationQuat()
```

<a id="sym-210309"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredRotationFromAxis

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 906 · function

```
void UAnimGenBehaviorLibrary::UpdateDesiredRotationFromAxis(FRotator & OutDesiredRotation,const FVector Axis,const float Deadzone,const float Sensitivity)
```

AST · строки 906–930

```
912 Объявляет — FVector OutAxis = FVector::ZeroVector;
913 Объявляет — FVector OutDirection = FVector::ForwardVector;
914 Объявляет — float OutLength = 0.0f;
915 Объявляет — bool bOutNotInDeadZone = false;
917 Вызывает ApplyStickDeadzoneAndSensitivity( OutAxis, OutDirection, OutLength, bOutNotInDeadZone, Axis, Deadzone, Sensitivity)
926 Если (bOutNotInDeadZone)
928   Записывает в OutDesiredRotation значение DesiredDirectionToRotation(OutDirection)
```

<a id="sym-210310"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxes

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 932 · function

```
void UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxes(FVector & OutDesiredVelocity,FRotator & OutDesiredRotation,const FVector VelocityAxis,const FVector FacingAxis,const float VelocitySpeed,const float Deadzone,const float Sensitivity)
```

AST · строки 932–987

```
943 Объявляет — FVector OutVelocityAxis = FVector::ZeroVector;
944 Объявляет — FVector OutVelocityDirection = FVector::ForwardVector;
945 Объявляет — float OutVelocityLength = 0.0f;
946 Объявляет — bool bOutVelocityNotInDeadZone = false;
948 Вызывает ApplyStickDeadzoneAndSensitivity( OutVelocityAxis, OutVelocityDirection, OutVelocityLength, bOutVelocityNotInDeadZone, VelocityAxis, Deadzone, Sensitivity)
959 Объявляет — FVector OutFacingAxis = FVector::ZeroVector;
960 Объявляет — FVector OutFacingDirection = FVector::ForwardVector;
961 Объявляет — float OutFacingLength = 0.0f;
962 Объявляет — bool bOutFacingNotInDeadZone = false;
964 Вызывает ApplyStickDeadzoneAndSensitivity( OutFacingAxis, OutFacingDirection, OutFacingLength, bOutFacingNotInDeadZone, FacingAxis, Deadzone, Sensitivity)
975 Записывает в OutDesiredVelocity значение VelocitySpeed * OutVelocityAxis
979 Если (bOutFacingNotInDeadZone)
981   Записывает в OutDesiredRotation значение DesiredDirectionToRotation(OutFacingDirection)
983 Иначе
983   Если (bOutVelocityNotInDeadZone)
985     Записывает в OutDesiredRotation значение DesiredDirectionToRotation(OutVelocityDirection)
```

<a id="sym-210311"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 989 · function

```
void UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger(FVector & OutDesiredVelocity,FRotator & OutDesiredRotation,const FRotator CameraYawRotation,const FVector VelocityAxis,const float FacingTrigger,const float MinimumSpeed,const float MaximumSpeed,const float Deadzone,const float Sensitivity)
```

AST · строки 989–1039

```
1000 Объявляет — FVector OutVelocityAxis = FVector::ZeroVector;
1001 Объявляет — FVector OutVelocityDirection = FVector::ForwardVector;
1002 Объявляет — float OutVelocityLength = 0.0f;
1003 Объявляет — bool bOutVelocityNotInDeadZone = false;
1005 Вызывает ApplyStickDeadzoneAndSensitivity( OutVelocityAxis, OutVelocityDirection, OutVelocityLength, bOutVelocityNotInDeadZone, CameraYawRotation.RotateVector(VelocityAxis), Deadzone, Sensitivity)
1014 Если (FacingTrigger > 0.0f)
1016   Если (bOutVelocityNotInDeadZone)
1018     Объявляет — const FQuat CameraRotation = CameraYawRotation.RotateVector(-FVector::RightVector).ToOrientationQuat();
1019     Объявляет — const FQuat FacingRotation = DesiredDirectionToRotationQuat(OutVelocityDirection);
1021     Записывает в OutDesiredVelocity значение FMath::Lerp(MinimumSpeed, MaximumSpeed, OutVelocityLength) * OutVelocityDirection
1022     Записывает в OutDesiredRotation значение FQuat::Slerp(FacingRotation, CameraRotation, FacingTrigger).Rotator()
1024   Иначе
1026     Записывает в OutDesiredVelocity значение FVector::ZeroVector
1027     Записывает в OutDesiredRotation значение CameraYawRotation.RotateVector(-FVector::RightVector).ToOrientationRotator()
1030 Иначе
1030   Если (bOutVelocityNotInDeadZone)
1032     Записывает в OutDesiredVelocity значение FMath::Lerp(MinimumSpeed, MaximumSpeed, OutVelocityLength) * OutVelocityDirection
1033     Записывает в OutDesiredRotation значение DesiredDirectionToRotation(OutVelocityDirection)
1035   Иначе
1037     Записывает в OutDesiredVelocity значение FVector::ZeroVector
```

<a id="sym-210312"></a>

## UAnimGenBehaviorLibrary::FindNearestIndexInFloatArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1041 · function

```
int32 UAnimGenBehaviorLibrary::FindNearestIndexInFloatArray(const TArray<float> & Values,const float Value)
```

AST · строки 1041–1063

```
1043 Если (Values.IsEmpty())
1045   Возвращает INDEX_NONE
1048 Объявляет — const int32 Num = Values.Num();
1050 Объявляет — float BestDist = UE_MAX_FLT;
1051 Объявляет — int32 BestIndex = INDEX_NONE;
1052 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1054   Объявляет — const float Dist = FMath::Abs(Values[Idx] - Value);
1055   Если (Dist < BestDist)
1057     Записывает в BestDist значение Dist
1058     Записывает в BestIndex значение Idx
1062 Возвращает BestIndex
```

<a id="sym-210313"></a>

## UAnimGenBehaviorLibrary::CycleNameInArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1065 · function

```
FName UAnimGenBehaviorLibrary::CycleNameInArray(const TArray<FName> & Names,const FName CurrentName,const int32 Steps)
```

Возвращает результат CycleNameInArrayView с аргументами Names, CurrentName, Steps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает CycleNameInArrayView(Names, CurrentName, Steps)
```

<a id="sym-210314"></a>

## UAnimGenBehaviorLibrary::CycleNameInArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1070 · function

```
FName UAnimGenBehaviorLibrary::CycleNameInArrayView(const TArrayView<const FName> Names,const FName CurrentName,const int32 Steps)
```

AST · строки 1070–1079

```
1072 Объявляет — int32 Index = Names.Find(CurrentName);
1073 Если (Index != INDEX_NONE)
1075   Возвращает Names[FMath::WrapExclusive(Index + Steps, 0, Names.Num())]
1078 Возвращает NAME_None
```

<a id="sym-210315"></a>

## UAnimGenBehaviorLibrary::LocationDifferenceBelowThreshold

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1081 · function

```
bool UAnimGenBehaviorLibrary::LocationDifferenceBelowThreshold(const FVector CurrentLocation,const FVector TargetLocation,const float LocationThreshold)
```

AST · строки 1081–1087

```
1086 Возвращает FVector::DistSquared(TargetLocation, CurrentLocation) < LocationThreshold * LocationThreshold
```

<a id="sym-210316"></a>

## UAnimGenBehaviorLibrary::LocationAndDirectionDifferenceBelowThreshold

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1089 · function

```
bool UAnimGenBehaviorLibrary::LocationAndDirectionDifferenceBelowThreshold(const FVector CurrentLocation,const FVector CurrentDirection,const FVector TargetLocation,const FVector TargetDirection,const float LocationThreshold,const float DirectionThresoldAngle)
```

AST · строки 1089–1100

```
1097 Объявляет — const bool bLocationClose = FVector::DistSquared(TargetLocation, CurrentLocation) < LocationThreshold * LocationThreshold;
1098 Объявляет — const bool bDirectionClose = TargetDirection.IsZero() || (FMath::Acos(CurrentDirection.GetSafeNormal().Dot(TargetDirection.GetSafeNormal())) < FMath::DegreesToRadians(DirectionThresoldAngle));
1099 Возвращает bLocationClose && bDirectionClose
```

<a id="sym-210317"></a>

## UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1102 · function

```
FVector UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocity(const FVector Velocity,const TArray<AActor * > & Actors,const AActor * SelfActor,const float MinAvoidanceRadius,const float MaxAvoidanceRadius,const float AvoidanceVelocity)
```

Возвращает результат ApplySimpleAvoidanceToVelocityArrayView с аргументами Velocity, Actors, SelfActor, MinAvoidanceRadius, MaxAvoidanceRadius, AvoidanceVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1102–1111

```
1110 Возвращает ApplySimpleAvoidanceToVelocityArrayView(Velocity, Actors, SelfActor, MinAvoidanceRadius, MaxAvoidanceRadius, AvoidanceVelocity)
```

<a id="sym-210318"></a>

## UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocityArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1113 · function

```
FVector UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocityArrayView(const FVector Velocity,const TArrayView<AActor * const> Actors,const AActor * SelfActor,const float MinAvoidanceRadius,const float MaxAvoidanceRadius,const float AvoidanceVelocity)
```

AST · строки 1113–1146

```
1121 Если (!SelfActor)
1121   Возвращает Velocity
1123 Объявляет — const FVector Location = SelfActor->GetActorLocation();
1125 Объявляет — FVector OutVelocity = Velocity;
1127 Объявляет — const int32 ActorNum = Actors.Num();
1128 Цикл — for (int32 ActorIdx = 0; ActorIdx < ActorNum; ActorIdx++)
1130   Если (Actors[ActorIdx] == SelfActor)
1130     Переходит к следующей итерации — continue;
1132   Объявляет — const FVector ActorLocation = Actors[ActorIdx]->GetActorLocation();
1134   Объявляет — const float Distance = FVector::Distance(Location, ActorLocation);
1135   Объявляет — const float AvoidanceForce = FMath::Clamp((Distance - MinAvoidanceRadius) / FMath::Max(MaxAvoidanceRadius - MinAvoidanceRadius, UE_SMALL_NUMBER), 0.0f, 1.0);
1137   Если (AvoidanceForce < 1.0f)
1139     Объявляет — const FVector AvoidanceDirection = (Location - ActorLocation).GetSafeNormal();
1141     Записывает в OutVelocity значение FMath::Lerp(OutVelocity, AvoidanceDirection * AvoidanceVelocity, 1.0f - AvoidanceForce)
1145 Возвращает OutVelocity
```

<a id="sym-210319"></a>

## UAnimGenBehaviorLibrary::CanLookAtActor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1148 · function

```
bool UAnimGenBehaviorLibrary::CanLookAtActor(const FVector LookAtDirection,const AActor * Actor,const AActor * SelfActor,const float DistanceThreshold,const float DotAngleThreshold)
```

AST · строки 1148–1163

```
1155 Если (!Actor || !SelfActor)
1155   Возвращает false
1157 Объявляет — const FVector ActorLocation = Actor->GetActorLocation();
1158 Объявляет — const FVector SelfActorLocation = SelfActor->GetActorLocation();
1160 Возвращает Actor != SelfActor && FVector::Distance(ActorLocation, SelfActorLocation) < DistanceThreshold && (ActorLocation - SelfActorLocation).GetSafeNormal().Dot(LookAtDirection.GetSafeNormal()) > DotAngleThreshold
```

<a id="sym-210320"></a>

## UAnimGenBehaviorLibrary::FindLookAtActor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1165 · function

```
AActor * UAnimGenBehaviorLibrary::FindLookAtActor(const FVector LookAtDirection,const TArray<AActor * > & Actors,const AActor * SelfActor,const float DistanceThreshold,const float DotAngleThreshold)
```

Возвращает результат FindLookAtActorArrayView с аргументами LookAtDirection, Actors, SelfActor, DistanceThreshold, DotAngleThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1173

```
1172 Возвращает FindLookAtActorArrayView(LookAtDirection, Actors, SelfActor, DistanceThreshold, DotAngleThreshold)
```

<a id="sym-210321"></a>

## UAnimGenBehaviorLibrary::FindLookAtActorArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenBehavior.cpp, строка 1175 · function

```
AActor * UAnimGenBehaviorLibrary::FindLookAtActorArrayView(const FVector LookAtDirection,const TArray<AActor * > & Actors,const AActor * SelfActor,const float DistanceThreshold,const float DotAngleThreshold)
```

AST · строки 1175–1194

```
1182 Если (!SelfActor)
1182   Возвращает nullptr
1184 Объявляет — const int32 ActorNum = Actors.Num();
1185 Цикл — for (int32 ActorIdx = 0; ActorIdx < ActorNum; ActorIdx++)
1187   Если (CanLookAtActor(LookAtDirection, Actors[ActorIdx], SelfActor, DistanceThreshold, DotAngleThreshold))
1189     Возвращает Actors[ActorIdx]
1193 Возвращает nullptr
```

<a id="sym-210322"></a>

## UE::AnimGen::Control::Private::ContainsDuplicates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 33 · function

```
bool UE::AnimGen::Control::Private::ContainsDuplicates(const TArrayView<const int32> Indices)
```

AST · строки 33–38

```
35 Объявляет — TSet<int32, DefaultKeyFuncs<int32>, TInlineSetAllocator<32>> IndicesSet;
36 Вызывает IndicesSet.Append(Indices)
37 Возвращает Indices.Num() != IndicesSet.Num()
```

<a id="sym-210323"></a>

## UE::AnimGen::Control::Private::ContainsDuplicates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 40 · function

```
bool UE::AnimGen::Control::Private::ContainsDuplicates(const TArrayView<const FName> ElementNames)
```

AST · строки 40–45

```
42 Объявляет — TSet<FName, DefaultKeyFuncs<FName>, TInlineSetAllocator<32>> ElementNameSet;
43 Вызывает ElementNameSet.Append(ElementNames)
44 Возвращает ElementNames.Num() != ElementNameSet.Num()
```

<a id="sym-210324"></a>

## UE::AnimGen::Control::Private::GetEncodingActivationFunction

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 47 · function

```
Learning::Observation::EEncodingActivationFunction UE::AnimGen::Control::Private::GetEncodingActivationFunction(const EAnimGenActivationFunction ActivationFunction)
```

AST · строки 47–57

```
49 Выбор ветви — switch (ActivationFunction)
51   Ветка EAnimGenActivationFunction::ReLU
51     Возвращает Learning::Observation::EEncodingActivationFunction::ReLU
52   Ветка EAnimGenActivationFunction::ELU
52     Возвращает Learning::Observation::EEncodingActivationFunction::ELU
53   Ветка EAnimGenActivationFunction::TanH
53     Возвращает Learning::Observation::EEncodingActivationFunction::TanH
54   Ветка EAnimGenActivationFunction::GELU
54     Возвращает Learning::Observation::EEncodingActivationFunction::GELU
55   Ветка default
55     Вызывает checkNoEntry()
55     Возвращает Learning::Observation::EEncodingActivationFunction::ReLU
```

<a id="sym-210325"></a>

## UE::AnimGen::Control::Private::GetObservationTypeString

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 59 · function

```
const TCHAR * UE::AnimGen::Control::Private::GetObservationTypeString(const Learning::Observation::EType ObservationType)
```

AST · строки 59–79

```
61 Выбор ветви — switch (ObservationType)
63   Ветка Learning::Observation::EType::Null
63     Возвращает TEXT("Null")
64   Ветка Learning::Observation::EType::Continuous
64     Возвращает TEXT("Continuous")
65   Ветка Learning::Observation::EType::DiscreteExclusive
65     Возвращает TEXT("DiscreteExclusive")
66   Ветка Learning::Observation::EType::DiscreteInclusive
66     Возвращает TEXT("DiscreteInclusive")
67   Ветка Learning::Observation::EType::NamedDiscreteExclusive
67     Возвращает TEXT("NamedDiscreteExclusive")
68   Ветка Learning::Observation::EType::NamedDiscreteInclusive
68     Возвращает TEXT("NamedDiscreteInclusive")
69   Ветка Learning::Observation::EType::And
69     Возвращает TEXT("Struct")
70   Ветка Learning::Observation::EType::OrExclusive
70     Возвращает TEXT("ExclusiveUnion")
71   Ветка Learning::Observation::EType::OrInclusive
71     Возвращает TEXT("InclusiveUnion")
72   Ветка Learning::Observation::EType::Array
72     Возвращает TEXT("StaticArray")
73   Ветка Learning::Observation::EType::Set
73     Возвращает TEXT("Set")
74   Ветка Learning::Observation::EType::Encoding
74     Возвращает TEXT("Encoding")
75   Ветка default
76     Вызывает checkNoEntry()
77     Возвращает TEXT("Unimplemented")
```

<a id="sym-210326"></a>

## UE::AnimGen::Control::Private::ValidateControlObjectMatchesSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 81 · function

```
bool UE::AnimGen::Control::Private::ValidateControlObjectMatchesSchema(const Learning::Observation::FSchema & Schema,const Learning::Observation::FSchemaElement SchemaElement,const Learning::Observation::FObject & Object,const Learning::Observation::FObjectElement ObjectElement)
```

AST · строки 81–422

```
89 Если (!Schema.IsValid(SchemaElement))
91   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Invalid Control Schema Element.")
92   Возвращает false
95 Если (!Object.IsValid(ObjectElement))
97   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Invalid Control Object Element.")
98   Возвращает false
103 Объявляет — const FName ObservationSchemaElementName = Schema.GetTag(SchemaElement);
104 Объявляет — const FName ObservationObjectElementName = Object.GetTag(ObjectElement);
106 Если (ObservationSchemaElementName != ObservationObjectElementName)
108   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "ValidateControlObjectMatchesSchema: Control name does not match Schema. Expected '{SchemaType}', got '{ObjectType}'.", *ObservationSchemaElementName.ToString(), *ObservationObjectElementName.ToString())
114 Объявляет — const Learning::Observation::EType ObservationSchemaElementType = Schema.GetType(SchemaElement);
115 Объявляет — const Learning::Observation::EType ObservationObjectElementType = Object.GetType(ObjectElement);
117 Если (ObservationSchemaElementType != ObservationObjectElementType)
119   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' type does not match Schema. Expected type '{SchemaType}', got type '{ObjectType}'.", *ObservationSchemaElementName.ToString(), GetObservationTypeString(ObservationSchemaElementType), GetObservationTypeString(ObservationObjectElementType))
123   Возвращает false
128 Выбор ветви — switch (ObservationSchemaElementType)
130   Ветка Learning::Observation::EType::Null
130     Возвращает true
132   Ветка Learning::Observation::EType::Continuous
134     Объявляет — const int32 SchemaElementSize = Schema.GetContinuous(SchemaElement).Num;
135     Объявляет — const int32 ObjectElementSize = Object.GetContinuous(ObjectElement).Values.Num();
137     Если (SchemaElementSize != ObjectElementSize)
139       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' size does not match Schema. Expected '{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaElementSize, ObjectElementSize)
143       Возвращает false
146     Возвращает true
149   Ветка Learning::Observation::EType::DiscreteExclusive
151     Объявляет — const int32 SchemaElementSize = Schema.GetDiscreteExclusive(SchemaElement).Num;
152     Объявляет — const int32 ObjectElementIndex = Object.GetDiscreteExclusive(ObjectElement).DiscreteIndex;
154     Если (ObjectElementIndex < 0 || ObjectElementIndex >= SchemaElementSize)
156       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' index out of range for Schema. Expected '<{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaElementSize, ObjectElementIndex)
160       Возвращает false
163     Возвращает true
166   Ветка Learning::Observation::EType::DiscreteInclusive
168     Объявляет — const int32 SchemaElementSize = Schema.GetDiscreteInclusive(SchemaElement).Num;
169     Объявляет — const TArrayView<const int32> ObjectElementIndices = Object.GetDiscreteInclusive(ObjectElement).DiscreteIndices;
171     Если (ObjectElementIndices.Num() > SchemaElementSize)
173       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' too many indices provided. Expected at most '{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaElementSize, ObjectElementIndices.Num())
177       Возвращает false
180     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < ObjectElementIndices.Num(); SubElementIdx++)
182       Если (ObjectElementIndices[SubElementIdx] < 0 || ObjectElementIndices[SubElementIdx] >= SchemaElementSize)
184         Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' index out of range for Schema. Expected '<{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaElementSize, ObjectElementIndices[SubElementIdx])
188         Возвращает false
192     Возвращает true
195   Ветка Learning::Observation::EType::NamedDiscreteExclusive
197     Объявляет — const Learning::Observation::FSchemaNamedDiscreteExclusiveParameters SchemaParameters = Schema.GetNamedDiscreteExclusive(SchemaElement);
198     Объявляет — const Learning::Observation::FObjectNamedDiscreteExclusiveParameters ObjectParameters = Object.GetNamedDiscreteExclusive(ObjectElement);
200     Объявляет — const int32 SchemaSubElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementName);
202     Если (SchemaSubElementIdx == INDEX_NONE)
204       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' Schema does not include '{ElementName}' control.", *ObservationSchemaElementName.ToString(), *ObjectParameters.ElementName.ToString())
207       Возвращает false
210     Возвращает true
213   Ветка Learning::Observation::EType::NamedDiscreteInclusive
215     Объявляет — const Learning::Observation::FSchemaNamedDiscreteInclusiveParameters SchemaParameters = Schema.GetNamedDiscreteInclusive(SchemaElement);
216     Объявляет — const Learning::Observation::FObjectNamedDiscreteInclusiveParameters ObjectParameters = Object.GetNamedDiscreteInclusive(ObjectElement);
218     Если (ObjectParameters.ElementNames.Num() > SchemaParameters.ElementNames.Num())
220       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' too many sub-controls provided. Expected at most '{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaParameters.ElementNames.Num(), ObjectParameters.ElementNames.Num())
224       Возвращает false
227     Цикл — for (int32 ObjectSubElementIdx = 0; ObjectSubElementIdx < ObjectParameters.ElementNames.Num(); ObjectSubElementIdx++)
229       Объявляет — const int32 SchemaSubElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementNames[ObjectSubElementIdx]);
231       Если (SchemaSubElementIdx == INDEX_NONE)
233         Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' Schema does not include '{ElementName}' control.", *ObservationSchemaElementName.ToString(), *ObjectParameters.ElementNames[ObjectSubElementIdx].ToString())
236         Возвращает false
240     Возвращает true
243   Ветка Learning::Observation::EType::And
245     Объявляет — const Learning::Observation::FSchemaAndParameters SchemaParameters = Schema.GetAnd(SchemaElement);
246     Объявляет — const Learning::Observation::FObjectAndParameters ObjectParameters = Object.GetAnd(ObjectElement);
247     Вызывает check(SchemaParameters.Elements.Num() == SchemaParameters.ElementNames.Num())
248     Вызывает check(ObjectParameters.Elements.Num() == ObjectParameters.ElementNames.Num())
250     Если (SchemaParameters.Elements.Num() != ObjectParameters.Elements.Num())
252       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' number of sub-elements does not match Schema. Expected '{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaParameters.Elements.Num(), ObjectParameters.Elements.Num())
256       Возвращает false
259     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
261       Объявляет — const int32 ObjectElementIdx = ObjectParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
263       Если (ObjectElementIdx == INDEX_NONE)
265         Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' does not include '{ElementName}' control required by Schema.", *ObservationSchemaElementName.ToString(), *SchemaParameters.ElementNames[SchemaElementIdx].ToString())
268         Возвращает false
271       Если (!ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Elements[SchemaElementIdx], Object, ObjectParameters.Elements[ObjectElementIdx]))
277         Возвращает false
281     Возвращает true
284   Ветка Learning::Observation::EType::OrExclusive
286     Объявляет — const Learning::Observation::FSchemaOrExclusiveParameters SchemaParameters = Schema.GetOrExclusive(SchemaElement);
287     Объявляет — const Learning::Observation::FObjectOrExclusiveParameters ObjectParameters = Object.GetOrExclusive(ObjectElement);
288     Вызывает check(SchemaParameters.Elements.Num() == SchemaParameters.ElementNames.Num())
290     Объявляет — const int32 SchemaSubElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementName);
292     Если (SchemaSubElementIdx == INDEX_NONE)
294       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' Schema does not include '{ElementName}' control.", *ObservationSchemaElementName.ToString(), *ObjectParameters.ElementName.ToString())
297       Возвращает false
300     Возвращает ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Elements[SchemaSubElementIdx], Object, ObjectParameters.Element)
307   Ветка Learning::Observation::EType::OrInclusive
309     Объявляет — const Learning::Observation::FSchemaOrInclusiveParameters SchemaParameters = Schema.GetOrInclusive(SchemaElement);
310     Объявляет — const Learning::Observation::FObjectOrInclusiveParameters ObjectParameters = Object.GetOrInclusive(ObjectElement);
312     Если (ObjectParameters.Elements.Num() > SchemaParameters.Elements.Num())
314       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' too many sub-controls provided. Expected at most '{SchemaSize}', got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaParameters.Elements.Num(), ObjectParameters.Elements.Num())
318       Возвращает false
321     Цикл — for (int32 ObjectSubElementIdx = 0; ObjectSubElementIdx < ObjectParameters.Elements.Num(); ObjectSubElementIdx++)
323       Объявляет — const int32 SchemaSubElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementNames[ObjectSubElementIdx]);
325       Если (SchemaSubElementIdx == INDEX_NONE)
327         Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' Schema does not include '{ElementName}' control.", *ObservationSchemaElementName.ToString(), *ObjectParameters.ElementNames[ObjectSubElementIdx].ToString())
330         Возвращает false
333       Если (!ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Elements[SchemaSubElementIdx], Object, ObjectParameters.Elements[ObjectSubElementIdx]))
339         Возвращает false
343     Возвращает true
346   Ветка Learning::Observation::EType::Array
348     Объявляет — const Learning::Observation::FSchemaArrayParameters SchemaParameters = Schema.GetArray(SchemaElement);
349     Объявляет — const Learning::Observation::FObjectArrayParameters ObjectParameters = Object.GetArray(ObjectElement);
351     Если (ObjectParameters.Elements.Num() != SchemaParameters.Num)
353       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' array incorrect size. Expected '{SchemaSize}' elements, got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaParameters.Num, ObjectParameters.Elements.Num())
357       Возвращает false
360     Цикл — for (int32 ElementIdx = 0; ElementIdx < ObjectParameters.Elements.Num(); ElementIdx++)
362       Если (!ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Element, Object, ObjectParameters.Elements[ElementIdx]))
368         Возвращает false
372     Возвращает true
375   Ветка Learning::Observation::EType::Set
377     Объявляет — const Learning::Observation::FSchemaSetParameters SchemaParameters = Schema.GetSet(SchemaElement);
378     Объявляет — const Learning::Observation::FObjectSetParameters ObjectParameters = Object.GetSet(ObjectElement);
380     Если (ObjectParameters.Elements.Num() > SchemaParameters.MaxNum)
382       Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Control '{ControlName}' set too large. Expected at most '{SchemaSize}' elements, got '{ObjectSize}'.", *ObservationSchemaElementName.ToString(), SchemaParameters.MaxNum, ObjectParameters.Elements.Num())
386       Возвращает false
389     Цикл — for (int32 ElementIdx = 0; ElementIdx < ObjectParameters.Elements.Num(); ElementIdx++)
391       Если (!ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Element, Object, ObjectParameters.Elements[ElementIdx]))
397         Возвращает false
401     Возвращает true
404   Ветка Learning::Observation::EType::Encoding
406     Объявляет — const Learning::Observation::FSchemaEncodingParameters SchemaParameters = Schema.GetEncoding(SchemaElement);
407     Объявляет — const Learning::Observation::FObjectEncodingParameters ObjectParameters = Object.GetEncoding(ObjectElement);
409     Возвращает ValidateControlObjectMatchesSchema( Schema, SchemaParameters.Element, Object, ObjectParameters.Element)
416   Ветка default
418     Вызывает checkNoEntry()
419     Возвращает true
```

<a id="sym-210327"></a>

## FAnimGenControlSchema::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 425 · function

```
bool FAnimGenControlSchema::IsValid() const
```

Возвращает результат ObservationSchema.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает ObservationSchema.IsValid()
```

<a id="sym-210328"></a>

## FAnimGenControlSchema::IsElementValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 430 · function

```
bool FAnimGenControlSchema::IsElementValid(const FAnimGenControlSchemaElement & Element) const
```

AST · строки 430–433

```
432 Возвращает IsValid() && ObservationSchema->Schema.IsValid(Element.SchemaElement)
```

<a id="sym-210329"></a>

## FAnimGenControlSchema::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 435 · function

```
void FAnimGenControlSchema::Invalidate()
```

Передаёт управление ObservationSchema.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает ObservationSchema.Reset()
```

<a id="sym-210330"></a>

## FAnimGenControlObject::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 440 · function

```
bool FAnimGenControlObject::IsValid() const
```

Возвращает результат ObservationObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает ObservationObject.IsValid()
```

<a id="sym-210331"></a>

## FAnimGenControlObject::IsElementValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 445 · function

```
bool FAnimGenControlObject::IsElementValid(const FAnimGenControlObjectElement & Element) const
```

AST · строки 445–448

```
447 Возвращает IsValid() && ObservationObject->Object.IsValid(Element.ObjectElement)
```

<a id="sym-210332"></a>

## FAnimGenControlObject::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 450 · function

```
void FAnimGenControlObject::Invalidate()
```

Передаёт управление ObservationObject.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает ObservationObject.Reset()
```

<a id="sym-210333"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 455 · function

```
bool operator ==(const FAnimGenControlSchema & Lhs,const FAnimGenControlSchema & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.ObservationSchema и правого операнда Rhs.ObservationSchema.

AST · строки 455–458

```
457 Возвращает Lhs.ObservationSchema == Rhs.ObservationSchema
```

<a id="sym-210334"></a>

## FAnimGenControlSchema::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 460 · function

```
bool FAnimGenControlSchema::Serialize(FArchive & Ar)
```

AST · строки 460–512

```
462 Объявляет — static constexpr int32 Magic = 0x4aa878ee;
463 Объявляет — static constexpr int32 Version = 0;
465 Если (Ar.IsSaving())
467   Объявляет — int32 SaveMagic = Magic;
468   Объявляет — int32 SaveVersion = Version;
469   Объявляет — bool bSaveIsValid = IsValid();
471   Операция — Ar << SaveMagic
472   Операция — Ar << SaveVersion
473   Операция — Ar << bSaveIsValid
474   Если (bSaveIsValid)
476     Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(ObservationSchema->Lock);
477     Возвращает ObservationSchema->Schema.Serialize(Ar)
480 Иначе
480   Если (Ar.IsLoading())
482     Объявляет — int64 Offset = Ar.Tell();
483     Объявляет — int32 LoadMagic = 0;
484     Объявляет — int32 LoadVersion = 0;
485     Объявляет — bool bLoadIsValid = true;
487     Операция — Ar << LoadMagic
488     Если (!ensure(LoadMagic == Magic))
488       Вызывает Ar.Seek(Offset)
488       Вызывает ObservationSchema.Reset()
488       Возвращает false
489     Операция — Ar << LoadVersion
490     Если (!ensure(LoadVersion == Version))
490       Вызывает Ar.Seek(Offset)
490       Вызывает ObservationSchema.Reset()
490       Возвращает false
491     Операция — Ar << bLoadIsValid
492     Если (bLoadIsValid)
494       Если (ObservationSchema)
496         Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(ObservationSchema->Lock);
497         Возвращает ObservationSchema->Schema.Serialize(Ar)
499       Иначе
501         Записывает в ObservationSchema значение MakeShared<UE::AnimGen::FControlSchema>()
502         Возвращает ObservationSchema->Schema.Serialize(Ar)
505     Иначе
507       Вызывает ObservationSchema.Reset()
511 Возвращает true
```

<a id="sym-210335"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 514 · function

```
bool operator ==(const FAnimGenControlObject & Lhs,const FAnimGenControlObject & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.ObservationObject и правого операнда Rhs.ObservationObject.

AST · строки 514–517

```
516 Возвращает Lhs.ObservationObject == Rhs.ObservationObject
```

<a id="sym-210336"></a>

## FAnimGenControlObject::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 519 · function

```
bool FAnimGenControlObject::Serialize(FArchive & Ar)
```

AST · строки 519–571

```
521 Объявляет — static constexpr int32 Magic = 0x953f2ad0;
522 Объявляет — static constexpr int32 Version = 0;
524 Если (Ar.IsSaving())
526   Объявляет — int32 SaveMagic = Magic;
527   Объявляет — int32 SaveVersion = Version;
528   Объявляет — bool bSaveIsValid = IsValid();
530   Операция — Ar << SaveMagic
531   Операция — Ar << SaveVersion
532   Операция — Ar << bSaveIsValid
533   Если (bSaveIsValid)
535     Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(ObservationObject->Lock);
536     Возвращает ObservationObject->Object.Serialize(Ar)
539 Иначе
539   Если (Ar.IsLoading())
541     Объявляет — int64 Offset = Ar.Tell();
542     Объявляет — int32 LoadMagic = 0;
543     Объявляет — int32 LoadVersion = 0;
544     Объявляет — bool bLoadIsValid = true;
546     Операция — Ar << LoadMagic
547     Если (!ensure(LoadMagic == Magic))
547       Вызывает Ar.Seek(Offset)
547       Вызывает ObservationObject.Reset()
547       Возвращает false
548     Операция — Ar << LoadVersion
549     Если (!ensure(LoadVersion == Version))
549       Вызывает Ar.Seek(Offset)
549       Вызывает ObservationObject.Reset()
549       Возвращает false
550     Операция — Ar << bLoadIsValid
551     Если (bLoadIsValid)
553       Если (ObservationObject)
555         Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(ObservationObject->Lock);
556         Возвращает ObservationObject->Object.Serialize(Ar)
558       Иначе
560         Записывает в ObservationObject значение MakeShared<UE::AnimGen::FControlObject>()
561         Возвращает ObservationObject->Object.Serialize(Ar)
564     Иначе
566       Вызывает ObservationObject.Reset()
570 Возвращает true
```

<a id="sym-210337"></a>

## FAnimGenControlSchemaElement::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 573 · function

```
bool FAnimGenControlSchemaElement::Serialize(FArchive & Ar)
```

AST · строки 573–577

```
575 Операция — Ar << SchemaElement
576 Возвращает true
```

<a id="sym-210338"></a>

## FAnimGenControlObjectElement::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 579 · function

```
bool FAnimGenControlObjectElement::Serialize(FArchive & Ar)
```

AST · строки 579–583

```
581 Операция — Ar << ObjectElement
582 Возвращает true
```

<a id="sym-210339"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 585 · function

```
bool operator ==(const FAnimGenControlSchemaElement & Lhs,const FAnimGenControlSchemaElement & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.SchemaElement и правого операнда Rhs.SchemaElement.

AST · строки 585–588

```
587 Возвращает Lhs.SchemaElement == Rhs.SchemaElement
```

<a id="sym-210340"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 590 · function

```
bool operator ==(const FAnimGenControlObjectElement & Lhs,const FAnimGenControlObjectElement & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.ObjectElement и правого операнда Rhs.ObjectElement.

AST · строки 590–593

```
592 Возвращает Lhs.ObjectElement == Rhs.ObjectElement
```

<a id="sym-210341"></a>

## GetTypeHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 595 · function

```
uint32 GetTypeHash(const FAnimGenControlSchemaElement & Element)
```

Возвращает результат GetTypeHash с аргументами Element.SchemaElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает GetTypeHash(Element.SchemaElement)
```

<a id="sym-210342"></a>

## GetTypeHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 600 · function

```
uint32 GetTypeHash(const FAnimGenControlObjectElement & Element)
```

Возвращает результат GetTypeHash с аргументами Element.ObjectElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает GetTypeHash(Element.ObjectElement)
```

<a id="sym-210343"></a>

## FAnimGenControlSet::GetControls

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 605 · function

```
TArrayView<const FAnimGenControlObjectElement> FAnimGenControlSet::GetControls() const
```

AST · строки 605–608

```
607 Возвращает Data->Controls
```

<a id="sym-210344"></a>

## FAnimGenControlSet::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 610 · function

```
bool FAnimGenControlSet::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает Data.IsValid()
```

<a id="sym-210345"></a>

## FAnimGenControlSet::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 615 · function

```
void FAnimGenControlSet::Invalidate()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает Data.Reset()
```

<a id="sym-210346"></a>

## UAnimGenControls::MakeControlSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 620 · function

```
FAnimGenControlSchema UAnimGenControls::MakeControlSchema()
```

AST · строки 620–626

```
622 Объявляет — FAnimGenControlSchema Schema;
623 Записывает в Schema.ObservationSchema значение MakeShared<UE::AnimGen::FControlSchema>()
624 Вызывает Schema.ObservationSchema->Schema.SetGeneration(FGuid::NewGuid().A)
625 Возвращает Schema
```

<a id="sym-210347"></a>

## UAnimGenControls::MakeControlObject

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 628 · function

```
FAnimGenControlObject UAnimGenControls::MakeControlObject()
```

AST · строки 628–634

```
630 Объявляет — FAnimGenControlObject Object;
631 Записывает в Object.ObservationObject значение MakeShared<UE::AnimGen::FControlObject>()
632 Вызывает Object.ObservationObject->Object.SetGeneration(FGuid::NewGuid().A)
633 Возвращает Object
```

<a id="sym-210348"></a>

## UAnimGenControls::ResetControlSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 636 · function

```
void UAnimGenControls::ResetControlSchema(FAnimGenControlSchema & Schema)
```

AST · строки 636–648

```
638 Если (!Schema.IsValid())
640   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ResetControlSchema: Invalid Control Schema.")
641   Завершает вызов без значения
645 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
646 Вызывает Schema.ObservationSchema->Schema.Reset()
```

<a id="sym-210349"></a>

## UAnimGenControls::ResetControlObject

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 650 · function

```
void UAnimGenControls::ResetControlObject(FAnimGenControlObject & Object)
```

AST · строки 650–662

```
652 Если (!Object.IsValid())
654   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ResetControlObject: Invalid Control Object.")
655   Завершает вызов без значения
659 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
660 Вызывает Object.ObservationObject->Object.Reset()
```

<a id="sym-210350"></a>

## UAnimGenControls::IsControlSchemaValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 664 · function

```
bool UAnimGenControls::IsControlSchemaValid(const FAnimGenControlSchema & Schema)
```

Возвращает результат Schema.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает Schema.IsValid()
```

<a id="sym-210351"></a>

## UAnimGenControls::IsControlObjectValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 669 · function

```
bool UAnimGenControls::IsControlObjectValid(const FAnimGenControlObject & Object)
```

Возвращает результат Object.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Object.IsValid()
```

<a id="sym-210352"></a>

## UAnimGenControls::ValidateControlObjectMatchesSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 674 · function

```
bool UAnimGenControls::ValidateControlObjectMatchesSchema(const FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement SchemaElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement ObjectElement)
```

AST · строки 674–702

```
680 Если (!Schema.IsValid())
682   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Invalid Control Schema.")
683   Возвращает false
686 Если (!Object.IsValid())
688   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ValidateControlObjectMatchesSchema: Invalid Control Object.")
689   Возвращает false
693 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
694 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
696 Возвращает UE::AnimGen::Control::Private::ValidateControlObjectMatchesSchema( Schema.ObservationSchema->Schema, SchemaElement.SchemaElement, Object.ObservationObject->Object, ObjectElement.ObjectElement)
```

<a id="sym-210353"></a>

## UAnimGenControls::SpecifyNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 705 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNullControl(FAnimGenControlSchema & Schema,const FName Tag)
```

AST · строки 705–717

```
707 Если (!Schema.IsValid())
709   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNullControl: Invalid Control Schema.")
710   Возвращает FAnimGenControlSchemaElement()
714 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
715 Возвращает { Schema.ObservationSchema->Schema.CreateNull(Tag) }
```

<a id="sym-210354"></a>

## UAnimGenControls::SpecifyContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 719 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyContinuousControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag)
```

AST · строки 719–737

```
721 Если (!Schema.IsValid())
723   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyContinuousControl: Invalid Control Schema.")
724   Возвращает FAnimGenControlSchemaElement()
727 Если (Size < 0)
729   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyContinuousControl: Invalid Continuous Control Size '{Size}'.", Size)
730   Возвращает FAnimGenControlSchemaElement()
734 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
735 Возвращает { Schema.ObservationSchema->Schema.CreateContinuous({ Size, {}, {}, UE::Learning::Observation::ENormalization::AutoDimensionAverage}, Tag) }
```

<a id="sym-210355"></a>

## UAnimGenControls::SpecifyNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 739 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedExclusiveDiscreteControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag)
```

Возвращает результат SpecifyNamedExclusiveDiscreteControlFromArrayView с аргументами Schema, ElementNames, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает SpecifyNamedExclusiveDiscreteControlFromArrayView(Schema, ElementNames, Tag)
```

<a id="sym-210356"></a>

## UAnimGenControls::SpecifyNamedExclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 744 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedExclusiveDiscreteControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag)
```

AST · строки 744–767

```
746 Если (!Schema.IsValid())
748   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedExclusiveDiscreteControlFromArrayView: Invalid Control Schema.")
749   Возвращает FAnimGenControlSchemaElement()
752 Если (ElementNames.Num() == 0)
754   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyNamedExclusiveDiscreteControlFromArrayView: Specifying zero-sized Discrete Control.")
757 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
759   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedExclusiveDiscreteControlFromArrayView: Element Names contain duplicates.")
760   Возвращает FAnimGenControlSchemaElement()
764 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
765 Возвращает { Schema.ObservationSchema->Schema.CreateNamedDiscreteExclusive({ ElementNames }, Tag) }
```

<a id="sym-210357"></a>

## UAnimGenControls::SpecifyNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 769 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedInclusiveDiscreteControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag)
```

Возвращает результат SpecifyNamedInclusiveDiscreteControlFromArrayView с аргументами Schema, ElementNames, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает SpecifyNamedInclusiveDiscreteControlFromArrayView(Schema, ElementNames, Tag)
```

<a id="sym-210358"></a>

## UAnimGenControls::SpecifyNamedInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 774 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedInclusiveDiscreteControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag)
```

AST · строки 774–792

```
776 Если (!Schema.IsValid())
778   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedInclusiveDiscreteControlFromArrayView: Invalid Control Schema.")
779   Возвращает FAnimGenControlSchemaElement()
782 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
784   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedInclusiveDiscreteControlFromArrayView: Element Names contain duplicates.")
785   Возвращает FAnimGenControlSchemaElement()
789 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
790 Возвращает { Schema.ObservationSchema->Schema.CreateNamedDiscreteInclusive({ ElementNames }, Tag) }
```

<a id="sym-210359"></a>

## UAnimGenControls::SpecifyExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 794 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveDiscreteControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag)
```

AST · строки 794–817

```
796 Если (!Schema.IsValid())
798   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveDiscreteControl: Invalid Control Schema.")
799   Возвращает FAnimGenControlSchemaElement()
802 Если (Size < 0)
804   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveDiscreteControl: Invalid Discrete Control Size '{Size}'.", Size)
805   Возвращает FAnimGenControlSchemaElement()
808 Если (Size == 0)
810   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyExclusiveDiscreteControl: Specifying zero-sized Discrete Control.")
814 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
815 Возвращает { Schema.ObservationSchema->Schema.CreateDiscreteExclusive({ Size }, Tag) }
```

<a id="sym-210360"></a>

## UAnimGenControls::SpecifyInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 819 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveDiscreteControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag)
```

AST · строки 819–842

```
821 Если (!Schema.IsValid())
823   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveDiscreteControl: Invalid Control Schema.")
824   Возвращает FAnimGenControlSchemaElement()
827 Если (Size < 0)
829   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveDiscreteControl: Invalid Discrete Control Size '{Size}'.", Size)
830   Возвращает FAnimGenControlSchemaElement()
833 Если (Size == 0)
835   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyInclusiveDiscreteControl: Specifying zero-sized Discrete Control.")
839 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
840 Возвращает { Schema.ObservationSchema->Schema.CreateDiscreteInclusive({ Size }, Tag) }
```

<a id="sym-210361"></a>

## UAnimGenControls::SpecifyCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 844 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyCountControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 1, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает SpecifyContinuousControl(Schema, 1, Tag)
```

<a id="sym-210362"></a>

## UAnimGenControls::SpecifyStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 849 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const FName Tag)
```

AST · строки 849–892

```
851 Если (Elements.Num() == 0)
853   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyStructControl: Specifying zero-sized Struct Control.")
856 Объявляет — const int32 SubElementNum = Elements.Num();
858 Объявляет — TArray<int32, TInlineAllocator<16>> SubElementIndices;
859 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
860 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SubElements;
861 Вызывает SubElementIndices.Empty(Elements.Num())
862 Вызывает SubElementNames.Empty(Elements.Num())
863 Вызывает SubElements.Empty(Elements.Num())
865 Объявляет — int32 Index = 0;
866 Перебор — for (const TPair<FName, FAnimGenControlSchemaElement>& Element : Elements)
868   Вызывает SubElementIndices.Add(Index)
869   Вызывает SubElementNames.Add(Element.Key)
870   Вызывает SubElements.Add(Element.Value)
871   Операция — Index++
876 Вызывает SubElementIndices.Sort([SubElementNames](const int32 Lhs, const int32 Rhs) { return SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower(); })
881 Объявляет — TArray<FName, TInlineAllocator<16>> SortedSubElementNames;
882 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SortedSubElements;
883 Вызывает SortedSubElementNames.SetNumUninitialized(SubElementNum)
884 Вызывает SortedSubElements.SetNumUninitialized(SubElementNum)
885 Цикл — for (int32 Idx = 0; Idx < SubElementNum; Idx++)
887   Записывает в SortedSubElementNames[Idx] значение SubElementNames[SubElementIndices[Idx]]
888   Записывает в SortedSubElements[Idx] значение SubElements[SubElementIndices[Idx]]
891 Возвращает SpecifyStructControlFromArrayViews(Schema, SortedSubElementNames, SortedSubElements, Tag)
```

<a id="sym-210363"></a>

## UAnimGenControls::SpecifyStructControl::__anon16cccd790102

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 877 · function

```
UAnimGenControls::SpecifyStructControl::__anon16cccd790102(const int32 Lhs, const int32 Rhs)
```

Лямбда AST · строки 877–879

```
876 Захват лямбды — [SubElementNames]
878 Возвращает SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower()
```

<a id="sym-210364"></a>

## UAnimGenControls::SpecifyStructControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 894 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const FName Tag)
```

Возвращает результат SpecifyStructControlFromArrayViews с аргументами Schema, ElementNames, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает SpecifyStructControlFromArrayViews(Schema, ElementNames, Elements, Tag)
```

<a id="sym-210365"></a>

## UAnimGenControls::SpecifyStructControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 899 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const FName Tag)
```

AST · строки 899–946

```
901 Если (!Schema.IsValid())
903   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStructControlFromArrayViews: Invalid Control Schema.")
904   Возвращает FAnimGenControlSchemaElement()
907 Если (Elements.Num() == 0)
909   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyStructControlFromArrayViews: Specifying zero-sized Struct Control.")
912 Если (Elements.Num() != ElementNames.Num())
914   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStructControlFromArrayViews: Number of elements ({ElementNum}) must match number of names ({NameNum}).", Elements.Num(), ElementNames.Num())
915   Возвращает FAnimGenControlSchemaElement()
918 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
920   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStructControlFromArrayViews: Element Names contain duplicates.")
921   Возвращает FAnimGenControlSchemaElement()
924 Объявляет — TArray<UE::Learning::Observation::FSchemaElement, TInlineAllocator<16>> SubElements;
925 Вызывает SubElements.Empty(Elements.Num())
927 Перебор — for (const FAnimGenControlSchemaElement& Element : Elements)
930   Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
932   Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
934     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStructControlFromArrayViews: Invalid Control Schema Element.")
935     Возвращает FAnimGenControlSchemaElement()
939   Вызывает SubElements.Add(Element.SchemaElement)
943 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
944 Возвращает { Schema.ObservationSchema->Schema.CreateAnd({ ElementNames, SubElements }, Tag) }
```

<a id="sym-210366"></a>

## UAnimGenControls::SpecifyExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 948 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const int32 EncodingSize,const FName Tag)
```

AST · строки 948–997

```
950 Если (EncodingSize < 1)
952   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControl: Invalid Control EncodingSize '{Size}' - must be greater than zero.", EncodingSize)
953   Возвращает FAnimGenControlSchemaElement()
956 Если (Elements.Num() == 0)
958   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyExclusiveUnionControl: Specifying zero-sized Exclusive Union Control.")
961 Объявляет — const int32 SubElementNum = Elements.Num();
963 Объявляет — TArray<int32, TInlineAllocator<16>> SubElementIndices;
964 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
965 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SubElements;
966 Вызывает SubElementIndices.Empty(Elements.Num())
967 Вызывает SubElementNames.Empty(Elements.Num())
968 Вызывает SubElements.Empty(Elements.Num())
970 Объявляет — int32 Index = 0;
971 Перебор — for (const TPair<FName, FAnimGenControlSchemaElement>& Element : Elements)
973   Вызывает SubElementIndices.Add(Index)
974   Вызывает SubElementNames.Add(Element.Key)
975   Вызывает SubElements.Add(Element.Value)
976   Операция — Index++
981 Вызывает SubElementIndices.Sort([SubElementNames](const int32 Lhs, const int32 Rhs) { return SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower(); })
986 Объявляет — TArray<FName, TInlineAllocator<16>> SortedSubElementNames;
987 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SortedSubElements;
988 Вызывает SortedSubElementNames.SetNumUninitialized(SubElementNum)
989 Вызывает SortedSubElements.SetNumUninitialized(SubElementNum)
990 Цикл — for (int32 Idx = 0; Idx < SubElementNum; Idx++)
992   Записывает в SortedSubElementNames[Idx] значение SubElementNames[SubElementIndices[Idx]]
993   Записывает в SortedSubElements[Idx] значение SubElements[SubElementIndices[Idx]]
996 Возвращает SpecifyExclusiveUnionControlFromArrayViews(Schema, SortedSubElementNames, SortedSubElements, EncodingSize, Tag)
```

<a id="sym-210367"></a>

## UAnimGenControls::SpecifyExclusiveUnionControl::__anon16cccd790202

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 982 · function

```
UAnimGenControls::SpecifyExclusiveUnionControl::__anon16cccd790202(const int32 Lhs, const int32 Rhs)
```

Лямбда AST · строки 982–984

```
981 Захват лямбды — [SubElementNames]
983 Возвращает SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower()
```

<a id="sym-210368"></a>

## UAnimGenControls::SpecifyExclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 999 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const int32 EncodingSize,const FName Tag)
```

Возвращает результат SpecifyExclusiveUnionControlFromArrayViews с аргументами Schema, ElementNames, Elements, EncodingSize, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1002

```
1001 Возвращает SpecifyExclusiveUnionControlFromArrayViews(Schema, ElementNames, Elements, EncodingSize, Tag)
```

<a id="sym-210369"></a>

## UAnimGenControls::SpecifyExclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1004 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const int32 EncodingSize,const FName Tag)
```

AST · строки 1004–1057

```
1006 Если (!Schema.IsValid())
1008   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControlFromArrayViews: Invalid Control Schema.")
1009   Возвращает FAnimGenControlSchemaElement()
1012 Если (EncodingSize < 1)
1014   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControlFromArrayViews: Invalid Control EncodingSize '{Size}' - must be greater than zero.", EncodingSize)
1015   Возвращает FAnimGenControlSchemaElement()
1018 Если (Elements.Num() == 0)
1020   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyExclusiveUnionControlFromArrayViews: Specifying zero-sized Exclusive Union Control.")
1023 Если (Elements.Num() != ElementNames.Num())
1025   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControlFromArrayViews: Number of elements ({ElementNum}) must match number of names ({NameNum}).", Elements.Num(), ElementNames.Num())
1026   Возвращает FAnimGenControlSchemaElement()
1029 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1031   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControlFromArrayViews: Element Names contain duplicates.")
1032   Возвращает FAnimGenControlSchemaElement()
1035 Объявляет — TArray<UE::Learning::Observation::FSchemaElement, TInlineAllocator<16>> SubElements;
1036 Вызывает SubElements.Empty(Elements.Num())
1038 Перебор — for (const FAnimGenControlSchemaElement& Element : Elements)
1041   Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1043   Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
1045     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyExclusiveUnionControlFromArrayViews: Invalid Control Schema Element.")
1046     Возвращает FAnimGenControlSchemaElement()
1050   Вызывает SubElements.Add(Element.SchemaElement)
1054 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1055 Возвращает { Schema.ObservationSchema->Schema.CreateOrExclusive({ ElementNames, SubElements, EncodingSize }, Tag) }
```

<a id="sym-210370"></a>

## UAnimGenControls::SpecifyInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1059 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

AST · строки 1059–1108

```
1061 Если (AttentionEncodingSize < 1 || AttentionHeadNum < 1 || ValueEncodingSize < 1)
1063   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControl: Invalid Control Parameters: AttentionEncodingSize: {AttentionSize}, AttentionHeadNum: {HeadNum}, ValueEncodingSize: {ValueSize} - must be greater than zero.", AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize)
1064   Возвращает FAnimGenControlSchemaElement()
1067 Если (Elements.Num() == 0)
1069   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyInclusiveUnionControl: Specifying zero-sized Inclusive Union Control.")
1072 Объявляет — const int32 SubElementNum = Elements.Num();
1074 Объявляет — TArray<int32, TInlineAllocator<16>> SubElementIndices;
1075 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
1076 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SubElements;
1077 Вызывает SubElementIndices.Empty(SubElementNum)
1078 Вызывает SubElementNames.Empty(SubElementNum)
1079 Вызывает SubElements.Empty(SubElementNum)
1081 Объявляет — int32 Index = 0;
1082 Перебор — for (const TPair<FName, FAnimGenControlSchemaElement>& Element : Elements)
1084   Вызывает SubElementIndices.Add(Index)
1085   Вызывает SubElementNames.Add(Element.Key)
1086   Вызывает SubElements.Add(Element.Value)
1087   Операция — Index++
1092 Вызывает SubElementIndices.Sort([SubElementNames](const int32 Lhs, const int32 Rhs) { return SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower(); })
1097 Объявляет — TArray<FName, TInlineAllocator<16>> SortedSubElementNames;
1098 Объявляет — TArray<FAnimGenControlSchemaElement, TInlineAllocator<16>> SortedSubElements;
1099 Вызывает SortedSubElementNames.SetNumUninitialized(SubElementNum)
1100 Вызывает SortedSubElements.SetNumUninitialized(SubElementNum)
1101 Цикл — for (int32 Idx = 0; Idx < SubElementNum; Idx++)
1103   Записывает в SortedSubElementNames[Idx] значение SubElementNames[SubElementIndices[Idx]]
1104   Записывает в SortedSubElements[Idx] значение SubElements[SubElementIndices[Idx]]
1107 Возвращает SpecifyInclusiveUnionControlFromArrayViews(Schema, SortedSubElementNames, SortedSubElements, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize, Tag)
```

<a id="sym-210371"></a>

## UAnimGenControls::SpecifyInclusiveUnionControl::__anon16cccd790302

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1093 · function

```
UAnimGenControls::SpecifyInclusiveUnionControl::__anon16cccd790302(const int32 Lhs, const int32 Rhs)
```

Лямбда AST · строки 1093–1095

```
1092 Захват лямбды — [SubElementNames]
1094 Возвращает SubElementNames[Lhs].ToString().ToLower() < SubElementNames[Rhs].ToString().ToLower()
```

<a id="sym-210372"></a>

## UAnimGenControls::SpecifyInclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1110 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

Возвращает результат SpecifyInclusiveUnionControlFromArrayViews с аргументами Schema, ElementNames, Elements, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1110–1113

```
1112 Возвращает SpecifyInclusiveUnionControlFromArrayViews(Schema, ElementNames, Elements, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize, Tag)
```

<a id="sym-210373"></a>

## UAnimGenControls::SpecifyInclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1115 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

AST · строки 1115–1168

```
1117 Если (!Schema.IsValid())
1119   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControlFromArrayViews: Invalid Control Schema.")
1120   Возвращает FAnimGenControlSchemaElement()
1123 Если (AttentionEncodingSize < 1 || AttentionHeadNum < 1 || ValueEncodingSize < 1)
1125   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControlFromArrayViews: Invalid Control Parameters: AttentionEncodingSize: {AttentionSize}, AttentionHeadNum: {HeadNum}, ValueEncodingSize: {ValueSize} - must be greater than zero.", AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize)
1126   Возвращает FAnimGenControlSchemaElement()
1129 Если (Elements.Num() == 0)
1131   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyInclusiveUnionControlFromArrayViews: Specifying zero-sized Inclusive Union Control.")
1134 Если (Elements.Num() != ElementNames.Num())
1136   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControlFromArrayViews: Number of elements ({ElementNum}) must match number of names ({NameNum}).", Elements.Num(), ElementNames.Num())
1137   Возвращает FAnimGenControlSchemaElement()
1140 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1142   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControlFromArrayViews: Element Names contain duplicates.")
1143   Возвращает FAnimGenControlSchemaElement()
1146 Объявляет — TArray<UE::Learning::Observation::FSchemaElement, TInlineAllocator<16>> SubElements;
1147 Вызывает SubElements.Empty(Elements.Num())
1149 Перебор — for (const FAnimGenControlSchemaElement& Element : Elements)
1152   Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1154   Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
1156     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyInclusiveUnionControlFromArrayViews: Invalid Control Schema Element.")
1157     Возвращает FAnimGenControlSchemaElement()
1161   Вызывает SubElements.Add(Element.SchemaElement)
1165 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1166 Возвращает { Schema.ObservationSchema->Schema.CreateOrInclusive({ ElementNames, SubElements, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize }, Tag) }
```

<a id="sym-210374"></a>

## UAnimGenControls::SpecifyStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1170 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyStaticArrayControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 Num,const FName Tag)
```

AST · строки 1170–1203

```
1172 Если (!Schema.IsValid())
1174   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStaticArrayControl: Invalid Control Schema.")
1175   Возвращает FAnimGenControlSchemaElement()
1178 Если (Num < 0)
1180   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStaticArrayControl: Invalid Control Array Num {Num}.", Num)
1181   Возвращает FAnimGenControlSchemaElement()
1184 Если (Num == 0)
1186   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifyStaticArrayControl: Specifying zero-sized Static Array Control.")
1190 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1192 Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
1194   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyStaticArrayControl: Invalid Control Schema Element.")
1195   Возвращает FAnimGenControlSchemaElement()
1200 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1201 Возвращает { Schema.ObservationSchema->Schema.CreateArray({ Element.SchemaElement, Num }, Tag) }
```

<a id="sym-210375"></a>

## UAnimGenControls::SpecifySetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1205 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifySetControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

AST · строки 1205–1244

```
1207 Если (!Schema.IsValid())
1209   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySetControl: Invalid Control Schema.")
1210   Возвращает FAnimGenControlSchemaElement()
1213 Если (MaxNum < 0)
1215   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySetControl: Invalid Control Set MaxNum {MaxNum} - must be greater than or equal to zero.", MaxNum)
1216   Возвращает FAnimGenControlSchemaElement()
1219 Если (MaxNum == 0)
1221   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifySetControl: Specifying zero-sized Set Control.")
1224 Если (AttentionEncodingSize < 1 || AttentionHeadNum < 1 || ValueEncodingSize < 1)
1226   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySetControl: Invalid Control Parameters: AttentionEncodingSize: {AttentionSize}, AttentionHeadNum: {HeadNum}, ValueEncodingSize: {ValueSize} - must be greater than zero.", AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize)
1227   Возвращает FAnimGenControlSchemaElement()
1231 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1233 Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
1235   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySetControl: Invalid Control Schema Element.")
1236   Возвращает FAnimGenControlSchemaElement()
1241 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1242 Возвращает { Schema.ObservationSchema->Schema.CreateSet({ Element.SchemaElement, MaxNum, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize }, Tag) }
```

<a id="sym-210376"></a>

## UAnimGenControls::SpecifyNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1246 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedSparseControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag)
```

Возвращает результат SpecifyNamedSparseControlFromArrayView с аргументами Schema, ElementNames, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает SpecifyNamedSparseControlFromArrayView(Schema, ElementNames, Tag)
```

<a id="sym-210377"></a>

## UAnimGenControls::SpecifyNamedSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1251 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedSparseControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag)
```

AST · строки 1251–1269

```
1253 Если (!Schema.IsValid())
1255   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedSparseControlFromArrayView: Invalid Control Schema.")
1256   Возвращает FAnimGenControlSchemaElement()
1259 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1261   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyNamedSparseControlFromArrayView: Element Names contain duplicates.")
1262   Возвращает FAnimGenControlSchemaElement()
1266 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1267 Возвращает { Schema.ObservationSchema->Schema.CreateNamedSparse({ ElementNames }, Tag) }
```

<a id="sym-210378"></a>

## UAnimGenControls::SpecifySparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1271 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifySparseControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag)
```

AST · строки 1271–1294

```
1273 Если (!Schema.IsValid())
1275   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySparseControl: Invalid Control Schema.")
1276   Возвращает FAnimGenControlSchemaElement()
1279 Если (Size < 0)
1281   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifySparseControl: Invalid Discrete Control Size '{Size}'.", Size)
1282   Возвращает FAnimGenControlSchemaElement()
1285 Если (Size == 0)
1287   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "SpecifySparseControl: Specifying zero-sized Discrete Control.")
1291 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1292 Возвращает { Schema.ObservationSchema->Schema.CreateSparse({ Size }, Tag) }
```

<a id="sym-210379"></a>

## UAnimGenControls::SpecifyPairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1296 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyPairControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element0,const FAnimGenControlSchemaElement Element1,const FName Tag)
```

AST · строки 1296–1299

```
1298 Возвращает SpecifyStructControlFromArrayViews(Schema, { TEXT("Key"), TEXT("Value") }, { Element0, Element1 }, Tag)
```

<a id="sym-210380"></a>

## UAnimGenControls::SpecifyArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1301 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyArrayControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

AST · строки 1301–1304

```
1303 Возвращает SpecifySetControl(Schema, SpecifyPairControl(Schema, SpecifyCountControl(Schema), Element), MaxNum, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize, Tag)
```

<a id="sym-210381"></a>

## UAnimGenControls::SpecifyMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1306 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyMapControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement KeyElement,const FAnimGenControlSchemaElement ValueElement,const int32 MaxNum,const int32 AttentionEncodingSize,const int32 AttentionHeadNum,const int32 ValueEncodingSize,const FName Tag)
```

AST · строки 1306–1309

```
1308 Возвращает SpecifySetControl(Schema, SpecifyPairControl(Schema, KeyElement, ValueElement), MaxNum, AttentionEncodingSize, AttentionHeadNum, ValueEncodingSize, Tag)
```

<a id="sym-210382"></a>

## UAnimGenControls::SpecifyEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1311 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyEnumControl(FAnimGenControlSchema & Schema,const UEnum * Enum,const FName Tag)
```

AST · строки 1311–1327

```
1313 Если (!Enum)
1315   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyEnumControl: Enum is nullptr.")
1316   Возвращает FAnimGenControlSchemaElement()
1319 Объявляет — TArray<FName, TInlineAllocator<32>> EnumNames;
1320 Вызывает EnumNames.SetNumUninitialized(Enum->NumEnums() - 1)
1321 Цикл — for (int32 EnumIdx = 0; EnumIdx < Enum->NumEnums() - 1; EnumIdx++)
1323   Записывает в EnumNames[EnumIdx] значение Enum->GetNameByIndex(EnumIdx)
1326 Возвращает SpecifyNamedExclusiveDiscreteControlFromArrayView(Schema, EnumNames, Tag)
```

<a id="sym-210383"></a>

## UAnimGenControls::SpecifyBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1329 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyBitmaskControl(FAnimGenControlSchema & Schema,const UEnum * Enum,const FName Tag)
```

AST · строки 1329–1351

```
1331 Если (!Enum)
1333   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyBitmaskControl: Enum is nullptr.")
1334   Возвращает FAnimGenControlSchemaElement()
1337 Если (Enum->NumEnums() - 1 > 32)
1339   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyBitmaskControl: Too many values in Enum to use as Bitmask ({EnumSize}).", Enum->NumEnums() - 1)
1340   Возвращает FAnimGenControlSchemaElement()
1343 Объявляет — TArray<FName, TInlineAllocator<32>> EnumNames;
1344 Вызывает EnumNames.SetNumUninitialized(Enum->NumEnums() - 1)
1345 Цикл — for (int32 EnumIdx = 0; EnumIdx < Enum->NumEnums() - 1; EnumIdx++)
1347   Записывает в EnumNames[EnumIdx] значение Enum->GetNameByIndex(EnumIdx)
1350 Возвращает SpecifyNamedInclusiveDiscreteControlFromArrayView(Schema, EnumNames, Tag)
```

<a id="sym-210384"></a>

## UAnimGenControls::SpecifyOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1353 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyOptionalControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 EncodingSize,const FName Tag)
```

AST · строки 1353–1356

```
1355 Возвращает SpecifyExclusiveUnionControlFromArrayViews(Schema, { TEXT("Null"), TEXT("Valid") }, { SpecifyNullControl(Schema), Element }, EncodingSize, Tag)
```

<a id="sym-210385"></a>

## UAnimGenControls::SpecifyEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1358 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyEitherControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement A,const FAnimGenControlSchemaElement B,const int32 EncodingSize,const FName Tag)
```

AST · строки 1358–1361

```
1360 Возвращает SpecifyExclusiveUnionControlFromArrayViews(Schema, { TEXT("A"), TEXT("B") }, { A, B }, EncodingSize, Tag)
```

<a id="sym-210386"></a>

## UAnimGenControls::SpecifyEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1363 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyEncodingControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 EncodingSize,const int32 HiddenLayerNum,const EAnimGenActivationFunction ActivationFunction,const FName Tag)
```

AST · строки 1363–1397

```
1365 Если (!Schema.IsValid())
1367   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyEncodingControl: Invalid Control Schema.")
1368   Возвращает FAnimGenControlSchemaElement()
1371 Если (EncodingSize < 1)
1373   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyEncodingControl: Invalid Control EncodingSize '{EncodingSize}' - must be greater than zero.", EncodingSize)
1374   Возвращает FAnimGenControlSchemaElement()
1377 Если (HiddenLayerNum < 1)
1379   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyEncodingControl: Invalid Control HiddenLayerNum '{LayerNum}' - must be greater than zero.", HiddenLayerNum)
1380   Возвращает FAnimGenControlSchemaElement()
1384 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1386 Если (!Schema.ObservationSchema->Schema.IsValid(Element.SchemaElement))
1388   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "SpecifyEncodingControl: Invalid Control Schema Element.")
1389   Возвращает FAnimGenControlSchemaElement()
1394 Объявляет — UE::AnimGen::FSpinLockScope SchemaLock(Schema.ObservationSchema->Lock);
1395 Возвращает { Schema.ObservationSchema->Schema.CreateEncoding({ Element.SchemaElement, EncodingSize, HiddenLayerNum, UE::AnimGen::Control::Private::GetEncodingActivationFunction(ActivationFunction) }, Tag) }
```

<a id="sym-210387"></a>

## UAnimGenControls::SpecifyBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1399 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyBoolControl(FAnimGenControlSchema & Schema,const FName Tag)
```

AST · строки 1399–1402

```
1401 Возвращает SpecifyNamedExclusiveDiscreteControl(Schema, { TEXT("true"), TEXT("false") }, Tag)
```

<a id="sym-210388"></a>

## UAnimGenControls::SpecifyFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1404 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyFloatControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 1, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1404–1407

```
1406 Возвращает SpecifyContinuousControl(Schema, 1, Tag)
```

<a id="sym-210389"></a>

## UAnimGenControls::SpecifyLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1409 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 3, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1409–1412

```
1411 Возвращает SpecifyContinuousControl(Schema, 3, Tag)
```

<a id="sym-210390"></a>

## UAnimGenControls::SpecifyRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1414 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyRotationControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 6, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1414–1417

```
1416 Возвращает SpecifyContinuousControl(Schema, 6, Tag)
```

<a id="sym-210391"></a>

## UAnimGenControls::SpecifyScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1419 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyScaleControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 3, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1419–1422

```
1421 Возвращает SpecifyContinuousControl(Schema, 3, Tag)
```

<a id="sym-210392"></a>

## UAnimGenControls::SpecifyTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1424 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyTransformControl(FAnimGenControlSchema & Schema,const FName Tag)
```

AST · строки 1424–1438

```
1426 Возвращает SpecifyStructControlFromArrayViews(Schema, { TEXT("Location"), TEXT("Rotation"), TEXT("Scale") }, { SpecifyLocationControl(Schema), SpecifyRotationControl(Schema), SpecifyScaleControl(Schema) }, Tag)
```

<a id="sym-210393"></a>

## UAnimGenControls::SpecifyAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1440 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyAngleControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 2, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1443

```
1442 Возвращает SpecifyContinuousControl(Schema, 2, Tag)
```

<a id="sym-210394"></a>

## UAnimGenControls::SpecifyLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1445 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyLinearVelocityControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 3, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1445–1448

```
1447 Возвращает SpecifyContinuousControl(Schema, 3, Tag)
```

<a id="sym-210395"></a>

## UAnimGenControls::SpecifyAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1450 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyAngularVelocityControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 3, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1450–1453

```
1452 Возвращает SpecifyContinuousControl(Schema, 3, Tag)
```

<a id="sym-210396"></a>

## UAnimGenControls::SpecifyDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1455 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyDirectionControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 3, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1455–1458

```
1457 Возвращает SpecifyContinuousControl(Schema, 3, Tag)
```

<a id="sym-210397"></a>

## UAnimGenControls::SpecifyTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1460 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyTimeControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 1, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1460–1463

```
1462 Возвращает SpecifyContinuousControl(Schema, 1, Tag)
```

<a id="sym-210398"></a>

## UAnimGenControls::SpecifyLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1465 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationsStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag)
```

AST · строки 1465–1468

```
1467 Возвращает SpecifyStaticArrayControl(Schema, SpecifyLocationControl(Schema), Num, Tag)
```

<a id="sym-210399"></a>

## UAnimGenControls::SpecifyLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1470 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyLinearVelocitiesStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag)
```

AST · строки 1470–1473

```
1472 Возвращает SpecifyStaticArrayControl(Schema, SpecifyLinearVelocityControl(Schema), Num, Tag)
```

<a id="sym-210400"></a>

## UAnimGenControls::SpecifyDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1475 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyDirectionsStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag)
```

AST · строки 1475–1478

```
1477 Возвращает SpecifyStaticArrayControl(Schema, SpecifyDirectionControl(Schema), Num, Tag)
```

<a id="sym-210401"></a>

## UAnimGenControls::SpecifyPoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1480 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyPoseControl(FAnimGenControlSchema & Schema,const int32 BoneNum,const FName Tag)
```

AST · строки 1480–1493

```
1482 Возвращает SpecifyStructControlFromArrayViews( Schema, { TEXT("Locations"), TEXT("LinearVelocities"), }, { SpecifyLocationsStaticArrayControl(Schema, BoneNum), SpecifyLinearVelocitiesStaticArrayControl(Schema, BoneNum), }, Tag)
```

<a id="sym-210402"></a>

## UAnimGenControls::SpecifyTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1495 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyTrajectoryControl(FAnimGenControlSchema & Schema,const int32 TrajectorySampleNum,const FName Tag)
```

AST · строки 1495–1508

```
1497 Возвращает SpecifyStructControlFromArrayViews( Schema, { TEXT("Locations"), TEXT("Directions"), }, { SpecifyLocationsStaticArrayControl(Schema, TrajectorySampleNum), SpecifyDirectionsStaticArrayControl(Schema, TrajectorySampleNum), }, Tag)
```

<a id="sym-210403"></a>

## UAnimGenControls::SpecifyLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1510 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationTrajectoryControl(FAnimGenControlSchema & Schema,const int32 TrajectorySampleNum,const FName Tag)
```

Возвращает результат SpecifyLocationsStaticArrayControl с аргументами Schema, TrajectorySampleNum, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1510–1513

```
1512 Возвращает SpecifyLocationsStaticArrayControl(Schema, TrajectorySampleNum, Tag)
```

<a id="sym-210404"></a>

## UAnimGenControls::SpecifyEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1515 · function

```
FAnimGenControlSchemaElement UAnimGenControls::SpecifyEventControl(FAnimGenControlSchema & Schema,const FName Tag)
```

Возвращает результат SpecifyContinuousControl с аргументами Schema, 2, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1518

```
1517 Возвращает SpecifyContinuousControl(Schema, 2, Tag)
```

<a id="sym-210405"></a>

## UAnimGenControls::MakeNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1521 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNullControl(FAnimGenControlObject & Object,const FName Tag)
```

AST · строки 1521–1533

```
1523 Если (!Object.IsValid())
1525   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNullControl: Invalid Control Object.")
1526   Возвращает FAnimGenControlObjectElement()
1530 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1531 Возвращает { Object.ObservationObject->Object.CreateNull(Tag) }
```

<a id="sym-210406"></a>

## UAnimGenControls::MakeContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1535 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeContinuousControl(FAnimGenControlObject & Object,const TArray<float> & Values,const FName Tag)
```

Возвращает результат MakeContinuousControlFromArrayView с аргументами Object, Values, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1538

```
1537 Возвращает MakeContinuousControlFromArrayView(Object, Values, Tag)
```

<a id="sym-210407"></a>

## UAnimGenControls::MakeContinuousControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1540 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeContinuousControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const float> Values,const FName Tag)
```

AST · строки 1540–1557

```
1542 Если (!Object.IsValid())
1544   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeContinuousControlFromArrayView: Invalid Control Object.")
1545   Возвращает FAnimGenControlObjectElement()
1548 Если (Values.Num() == 0)
1550   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "MakeContinuousControlFromArrayView: Creating zero-sized Continuous Control.")
1554 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1555 Возвращает { Object.ObservationObject->Object.CreateContinuous({ Values }, Tag) }
```

<a id="sym-210408"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1559 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNamedExclusiveDiscreteControl(FAnimGenControlObject & Object,const FName ElementName,const FName Tag)
```

AST · строки 1559–1571

```
1561 Если (!Object.IsValid())
1563   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNamedExclusiveDiscreteControl: Invalid Control Object.")
1564   Возвращает FAnimGenControlObjectElement()
1568 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1569 Возвращает { Object.ObservationObject->Object.CreateNamedDiscreteExclusive({ ElementName }, Tag) }
```

<a id="sym-210409"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1573 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNamedInclusiveDiscreteControl(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const FName Tag)
```

Возвращает результат MakeNamedInclusiveDiscreteControlFromArrayView с аргументами Object, ElementNames, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1573–1576

```
1575 Возвращает MakeNamedInclusiveDiscreteControlFromArrayView(Object, ElementNames, Tag)
```

<a id="sym-210410"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1578 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNamedInclusiveDiscreteControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const FName Tag)
```

AST · строки 1578–1596

```
1580 Если (!Object.IsValid())
1582   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlFromArrayView: Invalid Control Object.")
1583   Возвращает FAnimGenControlObjectElement()
1586 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1588   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlFromArrayView: Element Names contain duplicates.")
1589   Возвращает FAnimGenControlObjectElement()
1593 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1594 Возвращает { Object.ObservationObject->Object.CreateNamedDiscreteInclusive({ ElementNames }, Tag) }
```

<a id="sym-210411"></a>

## UAnimGenControls::MakeExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1598 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeExclusiveDiscreteControl(FAnimGenControlObject & Object,const int32 DiscreteIndex,const FName Tag)
```

AST · строки 1598–1610

```
1600 Если (!Object.IsValid())
1602   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeExclusiveDiscreteControl: Invalid Control Object.")
1603   Возвращает FAnimGenControlObjectElement()
1607 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1608 Возвращает { Object.ObservationObject->Object.CreateDiscreteExclusive({ DiscreteIndex }, Tag) }
```

<a id="sym-210412"></a>

## UAnimGenControls::MakeInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1612 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveDiscreteControl(FAnimGenControlObject & Object,const TArray<int32> & DiscreteIndices,const FName Tag)
```

Возвращает результат MakeInclusiveDiscreteControlFromArrayView с аргументами Object, DiscreteIndices, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1612–1615

```
1614 Возвращает MakeInclusiveDiscreteControlFromArrayView(Object, DiscreteIndices, Tag)
```

<a id="sym-210413"></a>

## UAnimGenControls::MakeInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1617 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveDiscreteControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const int32> DiscreteIndices,const FName Tag)
```

AST · строки 1617–1635

```
1619 Если (!Object.IsValid())
1621   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveDiscreteControlFromArrayView: Invalid Control Object.")
1622   Возвращает FAnimGenControlObjectElement()
1625 Если (UE::AnimGen::Control::Private::ContainsDuplicates(DiscreteIndices))
1627   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveDiscreteControlFromArrayView: Indices contain duplicates.")
1628   Возвращает FAnimGenControlObjectElement()
1632 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1633 Возвращает { Object.ObservationObject->Object.CreateDiscreteInclusive({ DiscreteIndices }, Tag) }
```

<a id="sym-210414"></a>

## UAnimGenControls::MakeCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1637 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeCountControl(FAnimGenControlObject & Object,const int32 Num,const int32 MaxNum,const FName Tag)
```

AST · строки 1637–1648

```
1639 Если (MaxNum == 0)
1641   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeCountControl: MaxNum must not be zero for Count Control.")
1642   Возвращает FAnimGenControlObjectElement()
1645 Объявляет — const float Encoded = (float)Num / (float)MaxNum;
1647 Возвращает MakeContinuousControlFromArrayView(Object, { Encoded }, Tag)
```

<a id="sym-210415"></a>

## UAnimGenControls::MakeStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1650 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeStructControl(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlObjectElement> & Elements,const FName Tag)
```

AST · строки 1650–1671

```
1652 Если (Elements.Num() == 0)
1654   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "MakeStructControl: Creating zero-sized Struct Control.")
1657 Объявляет — const int32 SubElementNum = Elements.Num();
1659 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
1660 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
1661 Вызывает SubElementNames.Empty(SubElementNum)
1662 Вызывает SubElements.Empty(SubElementNum)
1664 Перебор — for (const TPair<FName, FAnimGenControlObjectElement>& Element : Elements)
1666   Вызывает SubElementNames.Add(Element.Key)
1667   Вызывает SubElements.Add(Element.Value)
1670 Возвращает MakeStructControlFromArrayViews(Object, SubElementNames, SubElements, Tag)
```

<a id="sym-210416"></a>

## UAnimGenControls::MakeStructControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1673 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeStructControlFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag)
```

Возвращает результат MakeStructControlFromArrayViews с аргументами Object, ElementNames, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1673–1676

```
1675 Возвращает MakeStructControlFromArrayViews(Object, ElementNames, Elements, Tag)
```

<a id="sym-210417"></a>

## UAnimGenControls::MakeStructControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1678 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeStructControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag)
```

AST · строки 1678–1722

```
1680 Если (!Object.IsValid())
1682   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStructControlFromArrayViews: Invalid Control Object.")
1683   Возвращает FAnimGenControlObjectElement()
1686 Если (Elements.Num() == 0)
1688   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "MakeStructControlFromArrayViews: Creating zero-sized Struct Control.")
1691 Если (Elements.Num() != ElementNames.Num())
1693   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStructControlFromArrayViews: Number of elements ({ElementNum}) must match number of names ({NameNum}).", Elements.Num(), ElementNames.Num())
1694   Возвращает FAnimGenControlObjectElement()
1697 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1699   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStructControlFromArrayViews: Element Names contain duplicates.")
1700   Возвращает FAnimGenControlObjectElement()
1704 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1706 Объявляет — TArray<UE::Learning::Observation::FObjectElement, TInlineAllocator<16>> SubElements;
1707 Вызывает SubElements.Empty(Elements.Num())
1709 Перебор — for (const FAnimGenControlObjectElement& Element : Elements)
1711   Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1713     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStructControlFromArrayViews: Invalid Control Object Element.")
1714     Возвращает FAnimGenControlObjectElement()
1717   Вызывает SubElements.Add(Element.ObjectElement)
1720 Возвращает { Object.ObservationObject->Object.CreateAnd({ ElementNames, SubElements }, Tag) }
```

<a id="sym-210418"></a>

## UAnimGenControls::MakeExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1724 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeExclusiveUnionControl(FAnimGenControlObject & Object,const FName ElementName,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 1724–1743

```
1726 Если (!Object.IsValid())
1728   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeExclusiveUnionControl: Invalid Control Object.")
1729   Возвращает FAnimGenControlObjectElement()
1733 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1735 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1737   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeExclusiveUnionControl: Invalid Control Object Element.")
1738   Возвращает FAnimGenControlObjectElement()
1741 Возвращает { Object.ObservationObject->Object.CreateOrExclusive({ ElementName, Element.ObjectElement }, Tag) }
```

<a id="sym-210419"></a>

## UAnimGenControls::MakeInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1745 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControl(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlObjectElement> & Elements,const FName Tag)
```

AST · строки 1745–1761

```
1747 Объявляет — const int32 SubElementNum = Elements.Num();
1749 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
1750 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
1751 Вызывает SubElementNames.Empty(SubElementNum)
1752 Вызывает SubElements.Empty(SubElementNum)
1754 Перебор — for (const TPair<FName, FAnimGenControlObjectElement>& Element : Elements)
1756   Вызывает SubElementNames.Add(Element.Key)
1757   Вызывает SubElements.Add(Element.Value)
1760 Возвращает MakeInclusiveUnionControlFromArrayViews(Object, SubElementNames, SubElements, Tag)
```

<a id="sym-210420"></a>

## UAnimGenControls::MakeInclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1763 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControlFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag)
```

Возвращает результат MakeInclusiveUnionControlFromArrayViews с аргументами Object, ElementNames, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает MakeInclusiveUnionControlFromArrayViews(Object, ElementNames, Elements, Tag)
```

<a id="sym-210421"></a>

## UAnimGenControls::MakeInclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1768 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag)
```

AST · строки 1768–1807

```
1770 Если (!Object.IsValid())
1772   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveUnionControlFromArrayViews: Invalid Control Object.")
1773   Возвращает FAnimGenControlObjectElement()
1776 Если (Elements.Num() != ElementNames.Num())
1778   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveUnionControlFromArrayViews: Number of elements ({ElementNum}) must match number of names ({NameNum}).", Elements.Num(), ElementNames.Num())
1779   Возвращает FAnimGenControlObjectElement()
1782 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1784   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveUnionControlFromArrayViews: Element Names contain duplicates.")
1785   Возвращает FAnimGenControlObjectElement()
1789 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1791 Объявляет — TArray<UE::Learning::Observation::FObjectElement, TInlineAllocator<16>> SubElements;
1792 Вызывает SubElements.Empty(Elements.Num())
1794 Перебор — for (const FAnimGenControlObjectElement& Element : Elements)
1796   Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1798     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeInclusiveUnionControlFromArrayViews: Invalid Control Object Element.")
1799     Возвращает FAnimGenControlObjectElement()
1802   Вызывает SubElements.Add(Element.ObjectElement)
1805 Возвращает { Object.ObservationObject->Object.CreateOrInclusive({ ElementNames, SubElements }, Tag) }
```

<a id="sym-210422"></a>

## UAnimGenControls::MakeStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1809 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeStaticArrayControl(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag)
```

Возвращает результат MakeStaticArrayControlFromArrayView с аргументами Object, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1809–1812

```
1811 Возвращает MakeStaticArrayControlFromArrayView(Object, Elements, Tag)
```

<a id="sym-210423"></a>

## UAnimGenControls::MakeStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1814 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag)
```

AST · строки 1814–1846

```
1816 Если (!Object.IsValid())
1818   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStaticArrayControlFromArrayView: Invalid Control Object.")
1819   Возвращает FAnimGenControlObjectElement()
1822 Если (Elements.Num() == 0)
1824   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "MakeStaticArrayControlFromArrayView: Creating zero-sized Static Array Control.")
1828 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1830 Объявляет — TArray<UE::Learning::Observation::FObjectElement, TInlineAllocator<16>> SubElements;
1831 Вызывает SubElements.Empty(Elements.Num())
1833 Перебор — for (const FAnimGenControlObjectElement& Element : Elements)
1835   Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1837     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeStaticArrayControlFromArrayView: Invalid Control Object Element.")
1838     Возвращает FAnimGenControlObjectElement()
1841   Вызывает SubElements.Add(Element.ObjectElement)
1844 Возвращает { Object.ObservationObject->Object.CreateArray({ SubElements }, Tag) }
```

<a id="sym-210424"></a>

## UAnimGenControls::MakeSetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1848 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeSetControl(FAnimGenControlObject & Object,const TSet<FAnimGenControlObjectElement> & Elements,const FName Tag)
```

AST · строки 1848–1875

```
1850 Если (!Object.IsValid())
1852   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSetControl: Invalid Control Object.")
1853   Возвращает FAnimGenControlObjectElement()
1857 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1859 Объявляет — TArray<UE::Learning::Observation::FObjectElement, TInlineAllocator<16>> SubElements;
1860 Вызывает SubElements.Empty(Elements.Num())
1862 Перебор — for (const FAnimGenControlObjectElement& Element : Elements)
1864   Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1866     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSetControl: Invalid Control Object Element.")
1867     Возвращает FAnimGenControlObjectElement()
1870   Вызывает SubElements.Add(Element.ObjectElement)
1873 Возвращает { Object.ObservationObject->Object.CreateSet({ SubElements }, Tag) }
```

<a id="sym-210425"></a>

## UAnimGenControls::MakeSetControlFromArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1877 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeSetControlFromArray(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag)
```

Возвращает результат MakeSetControlFromArrayView с аргументами Object, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1877–1880

```
1879 Возвращает MakeSetControlFromArrayView(Object, Elements, Tag)
```

<a id="sym-210426"></a>

## UAnimGenControls::MakeSetControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1882 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeSetControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag)
```

AST · строки 1882–1909

```
1884 Если (!Object.IsValid())
1886   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSetControlFromArrayView: Invalid Control Object.")
1887   Возвращает FAnimGenControlObjectElement()
1891 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1893 Объявляет — TArray<UE::Learning::Observation::FObjectElement, TInlineAllocator<16>> SubElements;
1894 Вызывает SubElements.Empty(Elements.Num())
1896 Перебор — for (const FAnimGenControlObjectElement& Element : Elements)
1898   Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
1900     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSetControlFromArrayView: Invalid Control Object Element.")
1901     Возвращает FAnimGenControlObjectElement()
1904   Вызывает SubElements.Add(Element.ObjectElement)
1907 Возвращает { Object.ObservationObject->Object.CreateSet({ SubElements }, Tag) }
```

<a id="sym-210427"></a>

## UAnimGenControls::MakeNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1911 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNamedSparseControl(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<float> & ElementValues,const FName Tag)
```

Возвращает результат MakeNamedSparseControlFromArrayView с аргументами Object, ElementNames, ElementValues, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1911–1914

```
1913 Возвращает MakeNamedSparseControlFromArrayView(Object, ElementNames, ElementValues, Tag)
```

<a id="sym-210428"></a>

## UAnimGenControls::MakeNamedSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1916 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeNamedSparseControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const float> ElementValues,const FName Tag)
```

AST · строки 1916–1940

```
1918 Если (!Object.IsValid())
1920   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNamedSparseControlFromArrayView: Invalid Control Object.")
1921   Возвращает FAnimGenControlObjectElement()
1924 Если (ElementNames.Num() != ElementValues.Num())
1926   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSparseControlFromArrayView: ElementNames must be the same size as ElementValues. Got {Indices} and {Values}.", ElementNames.Num(), ElementValues.Num())
1927   Возвращает FAnimGenControlObjectElement()
1930 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
1932   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeNamedSparseControlFromArrayView: Element Names contain duplicates.")
1933   Возвращает FAnimGenControlObjectElement()
1937 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1938 Возвращает { Object.ObservationObject->Object.CreateNamedSparse({ ElementNames, ElementValues }, Tag) }
```

<a id="sym-210429"></a>

## UAnimGenControls::MakeSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1942 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeSparseControl(FAnimGenControlObject & Object,const TArray<int32> & Indices,const TArray<float> & Values,const FName Tag)
```

Возвращает результат MakeSparseControlFromArrayView с аргументами Object, Indices, Values, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1942–1945

```
1944 Возвращает MakeSparseControlFromArrayView(Object, Indices, Values, Tag)
```

<a id="sym-210430"></a>

## UAnimGenControls::MakeSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1947 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeSparseControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const int32> Indices,const TArrayView<const float> Values,const FName Tag)
```

AST · строки 1947–1971

```
1949 Если (!Object.IsValid())
1951   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSparseControlFromArrayView: Invalid Control Object.")
1952   Возвращает FAnimGenControlObjectElement()
1955 Если (UE::AnimGen::Control::Private::ContainsDuplicates(Indices))
1957   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSparseControlFromArrayView: Indices contain duplicates.")
1958   Возвращает FAnimGenControlObjectElement()
1961 Если (Indices.Num() != Values.Num())
1963   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeSparseControlFromArrayView: Indices must be the same size as Values. Got {Indices} and {Values}.", Indices.Num(), Values.Num())
1964   Возвращает FAnimGenControlObjectElement()
1968 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
1969 Возвращает { Object.ObservationObject->Object.CreateSparse({ Indices, Values }, Tag) }
```

<a id="sym-210431"></a>

## UAnimGenControls::MakePairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1973 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakePairControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Key,const FAnimGenControlObjectElement Value,const FName Tag)
```

AST · строки 1973–1976

```
1975 Возвращает MakeStructControlFromArrayViews(Object, { TEXT("Key"), TEXT("Value") }, { Key, Value }, Tag)
```

<a id="sym-210432"></a>

## UAnimGenControls::MakeArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1978 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeArrayControl(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const int32 MaxNum,const FName Tag)
```

Возвращает результат MakeArrayControlFromArrayView с аргументами Object, Elements, MaxNum, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1978–1981

```
1980 Возвращает MakeArrayControlFromArrayView(Object, Elements, MaxNum, Tag)
```

<a id="sym-210433"></a>

## UAnimGenControls::MakeArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 1983 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const int32 MaxNum,const FName Tag)
```

AST · строки 1983–2000

```
1985 Если (!Object.IsValid())
1987   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeArrayControlFromArrayView: Invalid Control Object.")
1988   Возвращает FAnimGenControlObjectElement()
1991 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
1992 Вызывает SubElements.Empty(Elements.Num())
1994 Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ElementIdx++)
1996   Вызывает SubElements.Add(MakePairControl(Object, MakeCountControl(Object, ElementIdx, MaxNum), Elements[ElementIdx]))
1999 Возвращает MakeSetControlFromArrayView(Object, SubElements, Tag)
```

<a id="sym-210434"></a>

## UAnimGenControls::MakeMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2002 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeMapControl(FAnimGenControlObject & Object,const TMap<FAnimGenControlObjectElement,FAnimGenControlObjectElement> & Map,const FName Tag)
```

AST · строки 2002–2019

```
2004 Если (!Object.IsValid())
2006   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeMapControl: Invalid Control Object.")
2007   Возвращает FAnimGenControlObjectElement()
2010 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
2011 Вызывает SubElements.Empty(Map.Num())
2013 Перебор — for (TPair<FAnimGenControlObjectElement, FAnimGenControlObjectElement> Item : Map)
2015   Вызывает SubElements.Add(MakePairControl(Object, Item.Key, Item.Value))
2018 Возвращает MakeSetControlFromArrayView(Object, SubElements, Tag)
```

<a id="sym-210435"></a>

## UAnimGenControls::MakeMapControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2021 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeMapControlFromArrays(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Keys,const TArray<FAnimGenControlObjectElement> & Values,const FName Tag)
```

Возвращает результат MakeMapControlFromArrayViews с аргументами Object, Keys, Values, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2021–2024

```
2023 Возвращает MakeMapControlFromArrayViews(Object, Keys, Values, Tag)
```

<a id="sym-210436"></a>

## UAnimGenControls::MakeMapControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2026 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeMapControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Keys,const TArrayView<const FAnimGenControlObjectElement> Values,const FName Tag)
```

AST · строки 2026–2049

```
2028 Если (!Object.IsValid())
2030   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeMapControlFromArrayViews: Invalid Control Object.")
2031   Возвращает FAnimGenControlObjectElement()
2034 Если (Keys.Num() != Values.Num())
2036   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeMapControlFromArrayViews: Number of keys ({KeyNum}) must match number of values ({ValueNum}).", Keys.Num(), Values.Num())
2037   Возвращает FAnimGenControlObjectElement()
2040 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
2041 Вызывает SubElements.Empty(Keys.Num())
2043 Цикл — for (int32 ElementIdx = 0; ElementIdx < Keys.Num(); ElementIdx++)
2045   Вызывает SubElements.Add(MakePairControl(Object, Keys[ElementIdx], Values[ElementIdx]))
2048 Возвращает MakeSetControlFromArrayView(Object, SubElements, Tag)
```

<a id="sym-210437"></a>

## UAnimGenControls::MakeEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2051 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEnumControl(FAnimGenControlObject & Object,const UEnum * Enum,const uint8 EnumValue,const FName Tag)
```

AST · строки 2051–2068

```
2053 Если (!Enum)
2055   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeEnumControl: Enum is nullptr.")
2056   Возвращает FAnimGenControlObjectElement()
2059 Объявляет — const int32 EnumValueIndex = Enum->GetIndexByValue(EnumValue);
2061 Если (EnumValueIndex == INDEX_NONE || EnumValueIndex < 0 || EnumValueIndex >= Enum->NumEnums() - 1)
2063   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeEnumControl: EnumValue {EnumValue} not valid for Enum '{EnumName}'.", EnumValue, *Enum->GetName())
2064   Возвращает FAnimGenControlObjectElement()
2067 Возвращает MakeNamedExclusiveDiscreteControl(Object, Enum->GetNameByIndex(EnumValueIndex), Tag)
```

<a id="sym-210438"></a>

## UAnimGenControls::MakeBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2070 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeBitmaskControl(FAnimGenControlObject & Object,const UEnum * Enum,const int32 BitmaskValue,const FName Tag)
```

AST · строки 2070–2096

```
2072 Если (!Enum)
2074   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeBitmaskControl: Enum is nullptr.")
2075   Возвращает FAnimGenControlObjectElement()
2078 Если (Enum->NumEnums() - 1 > 32)
2080   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeBitmaskControl: Too many values in Enum to use as Bitmask ({EnumSize}).", Enum->NumEnums() - 1)
2081   Возвращает FAnimGenControlObjectElement()
2084 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
2085 Вызывает Names.Reserve(Enum->NumEnums() - 1)
2087 Цикл — for (int32 EnumIdx = 0; EnumIdx < Enum->NumEnums() - 1; EnumIdx++)
2089   Если (BitmaskValue & (1 << EnumIdx))
2091     Вызывает Names.Add(Enum->GetNameByIndex(EnumIdx))
2095 Возвращает MakeNamedInclusiveDiscreteControlFromArrayView(Object, Names, Tag)
```

<a id="sym-210439"></a>

## UAnimGenControls::MakeOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2098 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const EAnimGenOptionalControl Option,const FName Tag)
```

AST · строки 2098–2105

```
2100 Возвращает MakeExclusiveUnionControl( Object, Option == EAnimGenOptionalControl::Null ? TEXT("Null") : TEXT("Valid"), Option == EAnimGenOptionalControl::Null ? MakeNullControl(Object) : Element, Tag)
```

<a id="sym-210440"></a>

## UAnimGenControls::MakeOptionalNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2107 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeOptionalNullControl(FAnimGenControlObject & Object,const FName Tag)
```

AST · строки 2107–2110

```
2109 Возвращает MakeExclusiveUnionControl(Object, TEXT("Null"), MakeNullControl(Object), Tag)
```

<a id="sym-210441"></a>

## UAnimGenControls::MakeOptionalValidControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2112 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeOptionalValidControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2112–2115

```
2114 Возвращает MakeExclusiveUnionControl(Object, TEXT("Valid"), Element, Tag)
```

<a id="sym-210442"></a>

## UAnimGenControls::MakeOptionalControlOnCondition

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2117 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControlOnCondition(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const bool bCondition,const FName Tag)
```

AST · строки 2117–2120

```
2119 Возвращает bCondition ? MakeOptionalValidControl(Object, Element, Tag) : MakeOptionalNullControl(Object, Tag)
```

<a id="sym-210443"></a>

## UAnimGenControls::MakeOptionalControlOnConditionWithFunction

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2122 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControlOnConditionWithFunction(FAnimGenControlObject & Object,TFunctionRef<FAnimGenControlObjectElement (FAnimGenControlObject &)> ElementFunction,const bool bCondition,const FName Tag)
```

AST · строки 2122–2125

```
2124 Возвращает bCondition ? MakeOptionalValidControl(Object, ElementFunction(Object), Tag) : MakeOptionalNullControl(Object, Tag)
```

<a id="sym-210444"></a>

## UAnimGenControls::MakeEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2127 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEitherControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const EAnimGenEitherControl Either,const FName Tag)
```

AST · строки 2127–2130

```
2129 Возвращает MakeExclusiveUnionControl(Object, Either == EAnimGenEitherControl::A ? TEXT("A") : TEXT("B"), Element, Tag)
```

<a id="sym-210445"></a>

## UAnimGenControls::MakeEitherAControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2132 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEitherAControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement A,const FName Tag)
```

AST · строки 2132–2135

```
2134 Возвращает MakeExclusiveUnionControl(Object, TEXT("A"), A, Tag)
```

<a id="sym-210446"></a>

## UAnimGenControls::MakeEitherBControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2137 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEitherBControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement B,const FName Tag)
```

AST · строки 2137–2140

```
2139 Возвращает MakeExclusiveUnionControl(Object, TEXT("B"), B, Tag)
```

<a id="sym-210447"></a>

## UAnimGenControls::MakeEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2142 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEncodingControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2142–2161

```
2144 Если (!Object.IsValid())
2146   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeEncodingControl: Invalid Control Object.")
2147   Возвращает FAnimGenControlObjectElement()
2151 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2153 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2155   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "MakeEncodingControl: Invalid Control Object Element.")
2156   Возвращает FAnimGenControlObjectElement()
2159 Возвращает { Object.ObservationObject->Object.CreateEncoding({ Element.ObjectElement }, Tag) }
```

<a id="sym-210448"></a>

## UAnimGenControls::MakeBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2163 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeBoolControl(FAnimGenControlObject & Object,const bool bValue,const FName Tag)
```

AST · строки 2163–2166

```
2165 Возвращает MakeNamedExclusiveDiscreteControl(Object, bValue ? TEXT("true") : TEXT("false"), Tag)
```

<a id="sym-210449"></a>

## UAnimGenControls::MakeFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2168 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeFloatControl(FAnimGenControlObject & Object,const float Value,const FName Tag)
```

Возвращает результат MakeContinuousControlFromArrayView с аргументами Object, { Value }, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2168–2171

```
2170 Возвращает MakeContinuousControlFromArrayView(Object, { Value }, Tag)
```

<a id="sym-210450"></a>

## UAnimGenControls::MakeLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2173 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationControl(FAnimGenControlObject & Object,const FVector Location,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2173–2182

```
2175 Объявляет — const FVector LocalLocation = RelativeTransform.InverseTransformPosition(Location);
2177 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalLocation.X, (float)LocalLocation.Y, (float)LocalLocation.Z, }, Tag)
```

<a id="sym-210451"></a>

## UAnimGenControls::MakeRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2184 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeRotationControl(FAnimGenControlObject & Object,const FRotator Rotation,const FRotator RelativeRotation,const FName Tag)
```

AST · строки 2184–2187

```
2186 Возвращает MakeRotationControlFromQuat(Object, FQuat::MakeFromRotator(Rotation), FQuat::MakeFromRotator(RelativeRotation), Tag)
```

<a id="sym-210452"></a>

## UAnimGenControls::MakeRotationControlFromQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2189 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeRotationControlFromQuat(FAnimGenControlObject & Object,const FQuat Rotation,const FQuat RelativeRotation,const FName Tag)
```

AST · строки 2189–2203

```
2191 Объявляет — const FQuat LocalRotation = RelativeRotation.Inverse() * Rotation;
2192 Объявляет — const FVector LocalAxisForward = LocalRotation.GetForwardVector();
2193 Объявляет — const FVector LocalAxisRight = LocalRotation.GetRightVector();
2195 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalAxisForward.X, (float)LocalAxisForward.Y, (float)LocalAxisForward.Z, (float)LocalAxisRight.X, (float)LocalAxisRight.Y, (float)LocalAxisRight.Z, }, Tag)
```

<a id="sym-210453"></a>

## UAnimGenControls::MakeScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2205 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeScaleControl(FAnimGenControlObject & Object,const FVector Scale,const FVector RelativeScale,const FName Tag)
```

AST · строки 2205–2216

```
2207 Объявляет — const FVector LocalLogScale = UE::AnimDatabase::Math::VectorLogSafe(Scale) - UE::AnimDatabase::Math::VectorLogSafe(RelativeScale);
2211 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalLogScale.X, (float)LocalLogScale.Y, (float)LocalLogScale.Z, }, Tag)
```

<a id="sym-210454"></a>

## UAnimGenControls::MakeTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2218 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeTransformControl(FAnimGenControlObject & Object,const FTransform Transform,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2218–2234

```
2220 Объявляет — const FTransform LocalTransform = Transform * RelativeTransform.Inverse();
2222 Возвращает MakeStructControlFromArrayViews(Object, { TEXT("Location"), TEXT("Rotation"), TEXT("Scale") }, { MakeLocationControl(Object, LocalTransform.GetLocation(), FTransform::Identity), MakeRotationControlFromQuat(Object, LocalTransform.GetRotation(), FQuat::Identity), MakeScaleControl(Object, LocalTransform.GetScale3D(), FVector::OneVector) }, Tag)
```

<a id="sym-210455"></a>

## UAnimGenControls::MakeAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2236 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeAngleControl(FAnimGenControlObject & Object,const float Angle,const float RelativeAngle,const FName Tag)
```

AST · строки 2236–2243

```
2238 Объявляет — const float LocalAngle = FMath::FindDeltaAngleDegrees(RelativeAngle, Angle);
2239 Объявляет — const float EncodedX = FMath::Sin(FMath::DegreesToRadians(LocalAngle));
2240 Объявляет — const float EncodedY = FMath::Cos(FMath::DegreesToRadians(LocalAngle));
2242 Возвращает MakeContinuousControlFromArrayView(Object, { EncodedX, EncodedY }, Tag)
```

<a id="sym-210456"></a>

## UAnimGenControls::MakeAngleControlRadians

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2245 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeAngleControlRadians(FAnimGenControlObject & Object,const float Angle,const float RelativeAngle,const FName Tag)
```

AST · строки 2245–2248

```
2247 Возвращает MakeAngleControl(Object, FMath::RadiansToDegrees(Angle), FMath::RadiansToDegrees(RelativeAngle), Tag)
```

<a id="sym-210457"></a>

## UAnimGenControls::MakeLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2250 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocityControl(FAnimGenControlObject & Object,const FVector LinearVelocity,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2250–2255

```
2252 Объявляет — const FVector LocalLinearVelocity = RelativeTransform.InverseTransformVectorNoScale(LinearVelocity);
2254 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalLinearVelocity.X, (float)LocalLinearVelocity.Y, (float)LocalLinearVelocity.Z }, Tag)
```

<a id="sym-210458"></a>

## UAnimGenControls::MakeAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2257 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeAngularVelocityControl(FAnimGenControlObject & Object,const FVector AngularVelocity,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2257–2262

```
2259 Объявляет — const FVector LocalAngularVelocity = RelativeTransform.InverseTransformVectorNoScale(AngularVelocity);
2261 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalAngularVelocity.X, (float)LocalAngularVelocity.Y, (float)LocalAngularVelocity.Z }, Tag)
```

<a id="sym-210459"></a>

## UAnimGenControls::MakeDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2264 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeDirectionControl(FAnimGenControlObject & Object,const FVector Direction,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2264–2273

```
2266 Объявляет — const FVector LocalDirection = RelativeTransform.InverseTransformVectorNoScale(Direction).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector);
2268 Возвращает MakeContinuousControlFromArrayView(Object, { (float)LocalDirection.X, (float)LocalDirection.Y, (float)LocalDirection.Z, }, Tag)
```

<a id="sym-210460"></a>

## UAnimGenControls::MakeTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2275 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeTimeControl(FAnimGenControlObject & Object,const float Time,const float RelativeTime,const FName Tag)
```

Возвращает результат MakeContinuousControlFromArrayView с аргументами Object, { Time - RelativeTime }, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2278

```
2277 Возвращает MakeContinuousControlFromArrayView(Object, { Time - RelativeTime }, Tag)
```

<a id="sym-210461"></a>

## UAnimGenControls::MakeLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2280 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationsStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeLocationsStaticArrayControlFromArrayView с аргументами Object, Locations, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2283

```
2282 Возвращает MakeLocationsStaticArrayControlFromArrayView(Object, Locations, RelativeTransform, Tag)
```

<a id="sym-210462"></a>

## UAnimGenControls::MakeLocationsStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2285 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationsStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2285–2295

```
2287 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> LocationElements;
2288 Вызывает LocationElements.Reserve(Locations.Num())
2289 Перебор — for (const FVector& Location : Locations)
2291   Вызывает LocationElements.Emplace(MakeLocationControl(Object, Location, RelativeTransform))
2294 Возвращает MakeStaticArrayControlFromArrayView(Object, LocationElements, Tag)
```

<a id="sym-210463"></a>

## UAnimGenControls::MakeLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2297 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocitiesStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & LinearVelocities,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeLinearVelocitiesStaticArrayControlFromArrayView с аргументами Object, LinearVelocities, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2297–2300

```
2299 Возвращает MakeLinearVelocitiesStaticArrayControlFromArrayView(Object, LinearVelocities, RelativeTransform, Tag)
```

<a id="sym-210464"></a>

## UAnimGenControls::MakeLinearVelocitiesStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2302 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocitiesStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2302–2312

```
2304 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> LinearVelocityElements;
2305 Вызывает LinearVelocityElements.Reserve(Locations.Num())
2306 Перебор — for (const FVector& Location : Locations)
2308   Вызывает LinearVelocityElements.Emplace(MakeLinearVelocityControl(Object, Location, RelativeTransform))
2311 Возвращает MakeStaticArrayControlFromArrayView(Object, LinearVelocityElements, Tag)
```

<a id="sym-210465"></a>

## UAnimGenControls::MakeDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2314 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeDirectionsStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & Directions,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeDirectionsStaticArrayControlFromArrayView с аргументами Object, Directions, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2317

```
2316 Возвращает MakeDirectionsStaticArrayControlFromArrayView(Object, Directions, RelativeTransform, Tag)
```

<a id="sym-210466"></a>

## UAnimGenControls::MakeDirectionsStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2319 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeDirectionsStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2319–2329

```
2321 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> DirectionElements;
2322 Вызывает DirectionElements.Reserve(Directions.Num())
2323 Перебор — for (const FVector& Direction : Directions)
2325   Вызывает DirectionElements.Emplace(MakeDirectionControl(Object, Direction, RelativeTransform))
2328 Возвращает MakeStaticArrayControlFromArrayView(Object, DirectionElements, Tag)
```

<a id="sym-210467"></a>

## UAnimGenControls::MakePoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2331 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakePoseControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const TArray<FVector> & LinearVelocities,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakePoseControlFromArrayViews с аргументами Object, Locations, LinearVelocities, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2331–2334

```
2333 Возвращает MakePoseControlFromArrayViews(Object, Locations, LinearVelocities, RelativeTransform, Tag)
```

<a id="sym-210468"></a>

## UAnimGenControls::MakePoseControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2336 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const TArrayView<const FVector> LinearVelocities,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2336–2348

```
2338 Возвращает MakeStructControlFromArrayViews(Object, { TEXT("Locations"), TEXT("LinearVelocities") }, { MakeLocationsStaticArrayControlFromArrayView(Object, Locations, RelativeTransform), MakeLinearVelocitiesStaticArrayControlFromArrayView(Object, LinearVelocities, RelativeTransform), }, Tag)
```

<a id="sym-210469"></a>

## UAnimGenControls::MakePoseControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2350 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromPoseState(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const TArray<int32> & BoneIndices,const FName Tag)
```

Возвращает результат MakePoseControlFromPoseStateArrayViews с аргументами Object, PoseState, BoneIndices, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2350–2353

```
2352 Возвращает MakePoseControlFromPoseStateArrayViews(Object, PoseState, BoneIndices, Tag)
```

<a id="sym-210470"></a>

## UAnimGenControls::MakePoseControlFromPoseStateArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2355 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromPoseStateArrayViews(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const TArrayView<const int32> BoneIndices,const FName Tag)
```

AST · строки 2355–2371

```
2357 Объявляет — const FTransform RelativeTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(PoseState);
2359 Объявляет — TArray<FVector, TInlineAllocator<16>> BoneLocations;
2360 Объявляет — TArray<FVector, TInlineAllocator<16>> BoneLinearVelocities;
2361 Вызывает BoneLocations.Reserve(BoneIndices.Num())
2362 Вызывает BoneLinearVelocities.Reserve(BoneIndices.Num())
2364 Перебор — for (const int32 BoneIdx : BoneIndices)
2366   Вызывает BoneLocations.Emplace(UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLocation(PoseState, BoneIdx))
2367   Вызывает BoneLinearVelocities.Emplace(UAnimDatabasePoseStateLibrary::PoseStateBoneWorldLinearVelocity(PoseState, BoneIdx))
2370 Возвращает MakePoseControlFromArrayViews(Object, BoneLocations, BoneLinearVelocities, RelativeTransform, Tag)
```

<a id="sym-210471"></a>

## UAnimGenControls::MakeTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2373 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const TArray<FVector> & Directions,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeTrajectoryControlFromArrayViews с аргументами Object, Locations, Directions, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2373–2376

```
2375 Возвращает MakeTrajectoryControlFromArrayViews(Object, Locations, Directions, RelativeTransform, Tag)
```

<a id="sym-210472"></a>

## UAnimGenControls::MakeLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2378 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeLocationTrajectoryControlFromArrayViews с аргументами Object, Locations, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2378–2381

```
2380 Возвращает MakeLocationTrajectoryControlFromArrayViews(Object, Locations, RelativeTransform, Tag)
```

<a id="sym-210473"></a>

## UAnimGenControls::MakeTrajectoryControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2383 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 2383–2395

```
2385 Возвращает MakeStructControlFromArrayViews(Object, { TEXT("Locations"), TEXT("Directions") }, { MakeLocationsStaticArrayControlFromArrayView(Object, Locations, RelativeTransform), MakeDirectionsStaticArrayControlFromArrayView(Object, Directions, RelativeTransform), }, Tag)
```

<a id="sym-210474"></a>

## UAnimGenControls::MakeLocationTrajectoryControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2397 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат MakeLocationsStaticArrayControlFromArrayView с аргументами Object, Locations, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2397–2400

```
2399 Возвращает MakeLocationsStaticArrayControlFromArrayView(Object, Locations, RelativeTransform, Tag)
```

<a id="sym-210475"></a>

## UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2402 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory(FAnimGenControlObject & Object,const FTransformTrajectory & TransformTrajectory,const FTransform & RelativeTransform,const int32 SampleNum,const float FutureTime,const float PastTime,const FVector ForwardVector,const FName Tag)
```

AST · строки 2402–2424

```
2404 Если (SampleNum < 0)
2406   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimDatabase, Error, "MakeTrajectoryControlFromTransformTrajectory: Invalid Sample Num: {SampleNum}.", SampleNum)
2407   Возвращает FAnimGenControlObjectElement()
2410 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
2411 Объявляет — TArray<FVector, TInlineAllocator<16>> Directions;
2412 Вызывает Locations.SetNumUninitialized(SampleNum)
2413 Вызывает Directions.SetNumUninitialized(SampleNum)
2415 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
2417   Объявляет — const float Time = (FutureTime + PastTime) * ((float)(SampleIdx) / FMath::Max(SampleNum - 1, 1)) - PastTime;
2418   Объявляет — FTransformTrajectorySample Sample = TransformTrajectory.GetSampleAtTime(Time);
2419   Записывает в Locations[SampleIdx] значение Sample.Position
2420   Записывает в Directions[SampleIdx] значение Sample.Facing.RotateVector(ForwardVector)
2423 Возвращает MakeTrajectoryControlFromArrayViews(Object, Locations, Directions, RelativeTransform, Tag)
```

<a id="sym-210476"></a>

## UAnimGenControls::MakeLocationTrajectoryControlFromTransformTrajectory

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2426 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControlFromTransformTrajectory(FAnimGenControlObject & Object,const FTransformTrajectory & TransformTrajectory,const FTransform & RelativeTransform,const int32 SampleNum,const float FutureTime,const float PastTime,const FName Tag)
```

AST · строки 2426–2445

```
2428 Если (SampleNum < 0)
2430   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimDatabase, Error, "MakeLocationTrajectoryControlFromTransformTrajectory: Invalid Sample Num: {SampleNum}.", SampleNum)
2431   Возвращает FAnimGenControlObjectElement()
2434 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
2435 Вызывает Locations.SetNumUninitialized(SampleNum)
2437 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
2439   Объявляет — const float Time = (FutureTime + PastTime) * ((float)(SampleIdx) / FMath::Max(SampleNum - 1, 1)) - PastTime;
2440   Объявляет — FTransformTrajectorySample Sample = TransformTrajectory.GetSampleAtTime(Time);
2441   Записывает в Locations[SampleIdx] значение Sample.Position
2444 Возвращает MakeLocationTrajectoryControlFromArrayViews(Object, Locations, RelativeTransform, Tag)
```

<a id="sym-210477"></a>

## UAnimGenControls::MakeEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2447 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEventControl(FAnimGenControlObject & Object,const bool bTimeUntilEventKnown,const float TimeUntilEvent,const FName Tag)
```

AST · строки 2447–2469

```
2449 Если (!bTimeUntilEventKnown)
2451   Возвращает MakeContinuousControlFromArrayView(Object, { 0.0f, -1.0f }, Tag)
2457 Иначе
2459   Объявляет — const float Aprehension = 1.0f;
2460   Объявляет — const float AprehensionPadding = 0.1f;
2461   Объявляет — const float ClampedTimeUntilEvent = FMath::Clamp(TimeUntilEvent / (Aprehension + AprehensionPadding), -1.0f, 1.0f);
2463   Возвращает MakeContinuousControlFromArrayView(Object, { FMath::Sin(UE_PI * ClampedTimeUntilEvent), FMath::Cos(UE_PI * ClampedTimeUntilEvent) }, Tag)
```

<a id="sym-210478"></a>

## UAnimGenControls::MakeEventControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2471 · function

```
FAnimGenControlObjectElement UAnimGenControls::MakeEventControlFromPoseState(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const int32 FrameAttributeIndex,const FName Tag)
```

AST · строки 2471–2477

```
2473 Объявляет — bool bTimeUntilEventKnown = false;
2474 Объявляет — float TimeUntilEvent = UE_MAX_FLT;
2475 Вызывает UAnimDatabasePoseStateLibrary::PoseStateEventAttribute(bTimeUntilEventKnown, TimeUntilEvent, PoseState, FrameAttributeIndex)
2476 Возвращает MakeEventControl(Object, bTimeUntilEventKnown, TimeUntilEvent, Tag)
```

<a id="sym-210479"></a>

## UAnimGenControls::GetNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2480 · function

```
bool UAnimGenControls::GetNullControl(const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2480–2513

```
2482 Если (!Object.IsValid())
2484   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNullControl: Invalid Control Object.")
2485   Возвращает false
2489 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2491 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2493   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNullControl: Invalid Control Object Element.")
2494   Возвращает false
2497 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2499   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNullControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2502 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Null)
2504   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNullControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Null))
2508   Возвращает false
2511 Возвращает true
```

<a id="sym-210480"></a>

## UAnimGenControls::GetContinuousControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2515 · function

```
bool UAnimGenControls::GetContinuousControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2515–2553

```
2518 Если (!Object.IsValid())
2520   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlNum: Invalid Control Object.")
2521   Записывает в OutNum значение 0
2522   Возвращает false
2526 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2528 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2530   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlNum: Invalid Control Object Element.")
2531   Записывает в OutNum значение 0
2532   Возвращает false
2535 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2537   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetContinuousControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2540 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Continuous)
2542   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Continuous))
2546   Записывает в OutNum значение 0
2547   Возвращает false
2550 Записывает в OutNum значение Object.ObservationObject->Object.GetContinuous(Element.ObjectElement).Values.Num()
2551 Возвращает true
```

<a id="sym-210481"></a>

## UAnimGenControls::GetContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2555 · function

```
bool UAnimGenControls::GetContinuousControl(TArray<float> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2555–2573

```
2557 Объявляет — int32 OutValueNum = 0;
2558 Если (!GetContinuousControlNum(OutValueNum, Object, Element, Tag))
2560   Вызывает OutValues.Empty()
2561   Возвращает false
2564 Вызывает OutValues.SetNumUninitialized(OutValueNum)
2566 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
2568   Вызывает OutValues.Empty()
2569   Возвращает false
2572 Возвращает true
```

<a id="sym-210482"></a>

## UAnimGenControls::GetContinuousControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2575 · function

```
bool UAnimGenControls::GetContinuousControlToArrayView(TArrayView<float> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2575–2623

```
2577 Если (!Object.IsValid())
2579   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlToArrayView: Invalid Control Object.")
2580   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
2581   Возвращает false
2585 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2587 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2589   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlToArrayView: Invalid Control Object Element.")
2590   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
2591   Возвращает false
2594 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2596   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetContinuousControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2599 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Continuous)
2601   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Continuous))
2605   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
2606   Возвращает false
2609 Объявляет — const TArrayView<const float> Values = Object.ObservationObject->Object.GetContinuous(Element.ObjectElement).Values;
2611 Если (Values.Num() != OutValues.Num())
2613   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetContinuousControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' values but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Values.Num(), OutValues.Num())
2616   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
2617   Возвращает false
2620 Вызывает UE::Learning::Array::Copy<1, float>(OutValues, Values)
2621 Возвращает true
```

<a id="sym-210483"></a>

## UAnimGenControls::GetNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2625 · function

```
bool UAnimGenControls::GetNamedExclusiveDiscreteControl(FName & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2625–2662

```
2627 Если (!Object.IsValid())
2629   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedExclusiveDiscreteControl: Invalid Control Object.")
2630   Записывает в OutElement значение NAME_None
2631   Возвращает false
2635 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2637 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2639   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedExclusiveDiscreteControl: Invalid Control Object Element.")
2640   Записывает в OutElement значение NAME_None
2641   Возвращает false
2644 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2646   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNamedExclusiveDiscreteControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2649 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::NamedDiscreteExclusive)
2651   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedExclusiveDiscreteControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::NamedDiscreteExclusive))
2655   Записывает в OutElement значение NAME_None
2656   Возвращает false
2659 Записывает в OutElement значение Object.ObservationObject->Object.GetNamedDiscreteExclusive(Element.ObjectElement).ElementName
2660 Возвращает true
```

<a id="sym-210484"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2664 · function

```
bool UAnimGenControls::GetNamedInclusiveDiscreteControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2664–2701

```
2666 Если (!Object.IsValid())
2668   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlNum: Invalid Control Object.")
2669   Записывает в OutNum значение 0
2670   Возвращает false
2674 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2676 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2678   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlNum: Invalid Control Object Element.")
2679   Записывает в OutNum значение 0
2680   Возвращает false
2683 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2685   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNamedInclusiveDiscreteControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2688 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::NamedDiscreteInclusive)
2690   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::NamedDiscreteInclusive))
2694   Записывает в OutNum значение 0
2695   Возвращает false
2698 Записывает в OutNum значение Object.ObservationObject->Object.GetNamedDiscreteInclusive(Element.ObjectElement).ElementNames.Num()
2699 Возвращает true
```

<a id="sym-210485"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2703 · function

```
bool UAnimGenControls::GetNamedInclusiveDiscreteControl(TArray<FName> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2703–2721

```
2705 Объявляет — int32 OutValueNum = 0;
2706 Если (!GetNamedInclusiveDiscreteControlNum(OutValueNum, Object, Element, Tag))
2708   Вызывает OutElements.Empty()
2709   Возвращает false
2712 Вызывает OutElements.SetNumUninitialized(OutValueNum)
2714 Если (!GetNamedInclusiveDiscreteControlToArrayView(OutElements, Object, Element, Tag))
2716   Вызывает OutElements.Empty()
2717   Возвращает false
2720 Возвращает true
```

<a id="sym-210486"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2723 · function

```
bool UAnimGenControls::GetNamedInclusiveDiscreteControlToArrayView(TArrayView<FName> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2723–2771

```
2725 Если (!Object.IsValid())
2727   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlToArrayView: Invalid Control Object.")
2728   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
2729   Возвращает false
2733 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2735 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2737   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlToArrayView: Invalid Control Object Element.")
2738   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
2739   Возвращает false
2742 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2744   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNamedInclusiveDiscreteControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2747 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::NamedDiscreteInclusive)
2749   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::NamedDiscreteInclusive))
2753   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
2754   Возвращает false
2757 Объявляет — const TArrayView<const FName> Elements = Object.ObservationObject->Object.GetNamedDiscreteInclusive(Element.ObjectElement).ElementNames;
2759 Если (Elements.Num() != OutElements.Num())
2761   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedInclusiveDiscreteControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' values but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Elements.Num(), OutElements.Num())
2764   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
2765   Возвращает false
2768 Вызывает UE::Learning::Array::Copy<1, FName>(OutElements, Elements)
2769 Возвращает true
```

<a id="sym-210487"></a>

## UAnimGenControls::GetExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2773 · function

```
bool UAnimGenControls::GetExclusiveDiscreteControl(int32 & OutIndex,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2773–2810

```
2775 Если (!Object.IsValid())
2777   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveDiscreteControl: Invalid Control Object.")
2778   Записывает в OutIndex значение 0
2779   Возвращает false
2783 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2785 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2787   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveDiscreteControl: Invalid Control Object Element.")
2788   Записывает в OutIndex значение 0
2789   Возвращает false
2792 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2794   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetExclusiveDiscreteControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2797 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::DiscreteExclusive)
2799   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveDiscreteControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::DiscreteExclusive))
2803   Записывает в OutIndex значение 0
2804   Возвращает false
2807 Записывает в OutIndex значение Object.ObservationObject->Object.GetDiscreteExclusive(Element.ObjectElement).DiscreteIndex
2808 Возвращает true
```

<a id="sym-210488"></a>

## UAnimGenControls::GetInclusiveDiscreteControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2812 · function

```
bool UAnimGenControls::GetInclusiveDiscreteControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2812–2849

```
2814 Если (!Object.IsValid())
2816   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlNum: Invalid Control Object.")
2817   Записывает в OutNum значение 0
2818   Возвращает false
2822 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2824 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2826   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlNum: Invalid Control Object Element.")
2827   Записывает в OutNum значение 0
2828   Возвращает false
2831 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2833   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetInclusiveDiscreteControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2836 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::DiscreteInclusive)
2838   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::DiscreteInclusive))
2842   Записывает в OutNum значение 0
2843   Возвращает false
2846 Записывает в OutNum значение Object.ObservationObject->Object.GetDiscreteInclusive(Element.ObjectElement).DiscreteIndices.Num()
2847 Возвращает true
```

<a id="sym-210489"></a>

## UAnimGenControls::GetInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2851 · function

```
bool UAnimGenControls::GetInclusiveDiscreteControl(TArray<int32> & OutIndices,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2851–2869

```
2853 Объявляет — int32 OutValueNum = 0;
2854 Если (!GetInclusiveDiscreteControlNum(OutValueNum, Object, Element, Tag))
2856   Вызывает OutIndices.Empty()
2857   Возвращает false
2860 Вызывает OutIndices.SetNumUninitialized(OutValueNum)
2862 Если (!GetInclusiveDiscreteControlToArrayView(OutIndices, Object, Element, Tag))
2864   Вызывает OutIndices.Empty()
2865   Возвращает false
2868 Возвращает true
```

<a id="sym-210490"></a>

## UAnimGenControls::GetInclusiveDiscreteControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2871 · function

```
bool UAnimGenControls::GetInclusiveDiscreteControlToArrayView(TArrayView<int32> OutIndices,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2871–2919

```
2873 Если (!Object.IsValid())
2875   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlToArrayView: Invalid Control Object.")
2876   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
2877   Возвращает false
2881 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2883 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2885   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlToArrayView: Invalid Control Object Element.")
2886   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
2887   Возвращает false
2890 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2892   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetInclusiveDiscreteControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2895 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::DiscreteInclusive)
2897   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::DiscreteInclusive))
2901   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
2902   Возвращает false
2905 Объявляет — const TArrayView<const int32> Indices = Object.ObservationObject->Object.GetDiscreteInclusive(Element.ObjectElement).DiscreteIndices;
2907 Если (Indices.Num() != OutIndices.Num())
2909   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveDiscreteControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' values but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Indices.Num(), OutIndices.Num())
2912   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
2913   Возвращает false
2916 Вызывает UE::Learning::Array::Copy<1, int32>(OutIndices, Indices)
2917 Возвращает true
```

<a id="sym-210491"></a>

## UAnimGenControls::GetCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2921 · function

```
bool UAnimGenControls::GetCountControl(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag)
```

AST · строки 2921–2932

```
2923 Объявляет — float FloatNum = 0.0f;
2924 Если (!GetContinuousControlToArrayView(MakeArrayView(&FloatNum, 1), Object, Element, Tag))
2926   Записывает в OutNum значение -1
2927   Возвращает false
2930 Записывает в OutNum значение FMath::RoundToInt(FloatNum * MaxNum)
2931 Возвращает true
```

<a id="sym-210492"></a>

## UAnimGenControls::GetStructControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2934 · function

```
bool UAnimGenControls::GetStructControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2934–2973

```
2936 Если (!Object.IsValid())
2938   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlNum: Invalid Control Object.")
2939   Записывает в OutNum значение 0
2940   Возвращает false
2944 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
2946 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
2948   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlNum: Invalid Control Object Element.")
2949   Записывает в OutNum значение 0
2950   Возвращает false
2953 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
2955   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStructControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
2958 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::And)
2960   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::And))
2964   Записывает в OutNum значение 0
2965   Возвращает false
2968 Объявляет — const UE::Learning::Observation::FObjectAndParameters Parameters = Object.ObservationObject->Object.GetAnd(Element.ObjectElement);
2970 Записывает в OutNum значение Parameters.Elements.Num()
2971 Возвращает true
```

<a id="sym-210493"></a>

## UAnimGenControls::GetStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 2975 · function

```
bool UAnimGenControls::GetStructControl(TMap<FName,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 2975–3002

```
2977 Объявляет — int32 OutElementNum = 0;
2978 Если (!GetStructControlNum(OutElementNum, Object, Element, Tag))
2980   Вызывает OutElements.Empty()
2981   Возвращает false
2984 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
2985 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
2986 Вызывает SubElementNames.SetNumUninitialized(OutElementNum)
2987 Вызывает SubElements.SetNumUninitialized(OutElementNum)
2989 Если (!GetStructControlToArrayViews(SubElementNames, SubElements, Object, Element, Tag))
2991   Вызывает OutElements.Empty()
2992   Возвращает false
2995 Вызывает OutElements.Empty(OutElementNum)
2996 Цикл — for (int32 ElementIdx = 0; ElementIdx < OutElementNum; ElementIdx++)
2998   Вызывает OutElements.Add(SubElementNames[ElementIdx], SubElements[ElementIdx])
3001 Возвращает true
```

<a id="sym-210494"></a>

## UAnimGenControls::GetStructControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3004 · function

```
bool UAnimGenControls::GetStructControlToArrays(TArray<FName> & OutElementNames,TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3004–3025

```
3006 Объявляет — int32 OutElementNum = 0;
3007 Если (!GetStructControlNum(OutElementNum, Object, Element, Tag))
3009   Вызывает OutElementNames.Empty()
3010   Вызывает OutElements.Empty()
3011   Возвращает false
3014 Вызывает OutElementNames.SetNumUninitialized(OutElementNum)
3015 Вызывает OutElements.SetNumUninitialized(OutElementNum)
3017 Если (!GetStructControlToArrayViews(OutElementNames, OutElements, Object, Element, Tag))
3019   Вызывает OutElementNames.Empty()
3020   Вызывает OutElements.Empty()
3021   Возвращает false
3024 Возвращает true
```

<a id="sym-210495"></a>

## UAnimGenControls::GetStructControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3027 · function

```
bool UAnimGenControls::GetStructControlToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3027–3097

```
3029 Если (!Object.IsValid())
3031   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlToArrayViews: Invalid Control Object.")
3032   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3033   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3034   Возвращает false
3038 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3040 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3042   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlToArrayViews: Invalid Control Object Element.")
3043   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3044   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3045   Возвращает false
3048 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3050   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStructControlToArrayViews: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3053 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::And)
3055   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlToArrayViews: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::And))
3059   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3060   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3061   Возвращает false
3064 Объявляет — const UE::Learning::Observation::FObjectAndParameters Parameters = Object.ObservationObject->Object.GetAnd(Element.ObjectElement);
3066 Если (Parameters.Elements.Num() == 0)
3068   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStructControlToArrayViews: Getting zero-sized Struct Control.")
3071 Если (Parameters.Elements.Num() != OutElements.Num())
3073   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlToArrayViews: Control '{ControlName}' size does not match. Control is '{ControlSize}' elements but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Parameters.Elements.Num(), OutElements.Num())
3076   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3077   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3078   Возвращает false
3081 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
3083   Если (!Object.ObservationObject->Object.IsValid(Parameters.Elements[ElementIdx]))
3085     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlToArrayViews: Invalid Control Object.")
3086     Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3087     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3088     Возвращает false
3091   Записывает в OutElementNames[ElementIdx] значение Parameters.ElementNames[ElementIdx]
3092   Записывает в OutElements[ElementIdx] значение { Parameters.Elements[ElementIdx] }
3095 Возвращает true
```

<a id="sym-210496"></a>

## UAnimGenControls::GetStructControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3099 · function

```
bool UAnimGenControls::GetStructControlElement(FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag)
```

AST · строки 3099–3152

```
3101 Если (!Object.IsValid())
3103   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlElement: Invalid Control Object.")
3104   Записывает в OutElement значение FAnimGenControlObjectElement()
3105   Возвращает false
3109 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3111 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3113   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlElement: Invalid Control Object Element.")
3114   Записывает в OutElement значение FAnimGenControlObjectElement()
3115   Возвращает false
3118 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3120   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStructControlElement: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3123 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::And)
3125   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlElement: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::And))
3129   Записывает в OutElement значение FAnimGenControlObjectElement()
3130   Возвращает false
3133 Объявляет — const UE::Learning::Observation::FObjectAndParameters Parameters = Object.ObservationObject->Object.GetAnd(Element.ObjectElement);
3135 Если (Parameters.Elements.Num() == 0)
3137   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStructControlElement: Getting zero-sized Struct Control.")
3140 Объявляет — const int32 ElementIdx = Parameters.ElementNames.Find(ElementName);
3142 Если (ElementIdx == INDEX_NONE)
3144   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStructControlElement: Element '{ElementName}' not found.", *ElementName.ToString())
3145   Записывает в OutElement значение FAnimGenControlObjectElement()
3146   Возвращает false
3149 Записывает в OutElement значение { Parameters.Elements[ElementIdx] }
3150 Возвращает true
```

<a id="sym-210497"></a>

## UAnimGenControls::GetExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3154 · function

```
bool UAnimGenControls::GetExclusiveUnionControl(FName & OutElementName,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3154–3196

```
3156 Если (!Object.IsValid())
3158   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveUnionControl: Invalid Control Object.")
3159   Записывает в OutElementName значение NAME_None
3160   Записывает в OutElement значение FAnimGenControlObjectElement()
3161   Возвращает false
3165 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3167 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3169   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveUnionControl: Invalid Control Object Element.")
3170   Записывает в OutElementName значение NAME_None
3171   Записывает в OutElement значение FAnimGenControlObjectElement()
3172   Возвращает false
3175 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3177   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetExclusiveUnionControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3180 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::OrExclusive)
3182   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetExclusiveUnionControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::OrExclusive))
3186   Записывает в OutElementName значение NAME_None
3187   Записывает в OutElement значение FAnimGenControlObjectElement()
3188   Возвращает false
3191 Объявляет — const UE::Learning::Observation::FObjectOrExclusiveParameters Parameters = Object.ObservationObject->Object.GetOrExclusive(Element.ObjectElement);
3192 Записывает в OutElementName значение Parameters.ElementName
3193 Записывает в OutElement значение { Parameters.Element }
3194 Возвращает true
```

<a id="sym-210498"></a>

## UAnimGenControls::GetInclusiveUnionControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3198 · function

```
bool UAnimGenControls::GetInclusiveUnionControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3198–3237

```
3200 Если (!Object.IsValid())
3202   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlNum: Invalid Control Object.")
3203   Записывает в OutNum значение 0
3204   Возвращает false
3208 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3210 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3212   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlNum: Invalid Control Object Element.")
3213   Записывает в OutNum значение 0
3214   Возвращает false
3217 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3219   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetInclusiveUnionControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3222 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::OrInclusive)
3224   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::OrInclusive))
3228   Записывает в OutNum значение 0
3229   Возвращает false
3232 Объявляет — const UE::Learning::Observation::FObjectOrInclusiveParameters Parameters = Object.ObservationObject->Object.GetOrInclusive(Element.ObjectElement);
3234 Записывает в OutNum значение Parameters.Elements.Num()
3235 Возвращает true
```

<a id="sym-210499"></a>

## UAnimGenControls::GetInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3239 · function

```
bool UAnimGenControls::GetInclusiveUnionControl(TMap<FName,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3239–3266

```
3241 Объявляет — int32 OutElementNum = 0;
3242 Если (!GetInclusiveUnionControlNum(OutElementNum, Object, Element, Tag))
3244   Вызывает OutElements.Empty()
3245   Возвращает false
3248 Объявляет — TArray<FName, TInlineAllocator<16>> SubElementNames;
3249 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> SubElements;
3250 Вызывает SubElementNames.SetNumUninitialized(OutElementNum)
3251 Вызывает SubElements.SetNumUninitialized(OutElementNum)
3253 Если (!GetInclusiveUnionControlToArrayViews(SubElementNames, SubElements, Object, Element, Tag))
3255   Вызывает OutElements.Empty()
3256   Возвращает false
3259 Вызывает OutElements.Empty(OutElementNum)
3260 Цикл — for (int32 ElementIdx = 0; ElementIdx < OutElementNum; ElementIdx++)
3262   Вызывает OutElements.Add(SubElementNames[ElementIdx], SubElements[ElementIdx])
3265 Возвращает true
```

<a id="sym-210500"></a>

## UAnimGenControls::GetInclusiveUnionControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3268 · function

```
bool UAnimGenControls::GetInclusiveUnionControlToArrays(TArray<FName> & OutElementNames,TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3268–3289

```
3270 Объявляет — int32 OutElementNum = 0;
3271 Если (!GetInclusiveUnionControlNum(OutElementNum, Object, Element, Tag))
3273   Вызывает OutElementNames.Empty()
3274   Вызывает OutElements.Empty()
3275   Возвращает false
3278 Вызывает OutElementNames.SetNumUninitialized(OutElementNum)
3279 Вызывает OutElements.SetNumUninitialized(OutElementNum)
3281 Если (!GetInclusiveUnionControlToArrayViews(OutElementNames, OutElements, Object, Element, Tag))
3283   Вызывает OutElementNames.Empty()
3284   Вызывает OutElements.Empty()
3285   Возвращает false
3288 Возвращает true
```

<a id="sym-210501"></a>

## UAnimGenControls::GetInclusiveUnionControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3291 · function

```
bool UAnimGenControls::GetInclusiveUnionControlToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3291–3356

```
3293 Если (!Object.IsValid())
3295   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlToArrayViews: Invalid Control Object.")
3296   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3297   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3298   Возвращает false
3302 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3304 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3306   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlToArrayViews: Invalid Control Object Element.")
3307   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3308   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3309   Возвращает false
3312 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3314   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetInclusiveUnionControlToArrayViews: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3317 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::OrInclusive)
3319   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlToArrayViews: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::OrInclusive))
3323   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3324   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3325   Возвращает false
3328 Объявляет — const UE::Learning::Observation::FObjectOrInclusiveParameters Parameters = Object.ObservationObject->Object.GetOrInclusive(Element.ObjectElement);
3330 Если (Parameters.Elements.Num() != OutElements.Num())
3332   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlToArrayViews: Control '{ControlName}' size does not match. Control is '{ControlSize}' elements but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Parameters.Elements.Num(), OutElements.Num())
3335   Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3336   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3337   Возвращает false
3340 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
3342   Если (!Object.ObservationObject->Object.IsValid(Parameters.Elements[ElementIdx]))
3344     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetInclusiveUnionControlToArrayViews: Invalid Control Object Element.")
3345     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3346     Вызывает UE::Learning::Array::Set<1, FName>(OutElementNames, NAME_None)
3347     Возвращает false
3350   Записывает в OutElementNames[ElementIdx] значение Parameters.ElementNames[ElementIdx]
3351   Записывает в OutElements[ElementIdx] значение { Parameters.Elements[ElementIdx] }
3354 Возвращает true
```

<a id="sym-210502"></a>

## UAnimGenControls::FindInclusiveUnionControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3358 · function

```
bool UAnimGenControls::FindInclusiveUnionControlElement(FAnimGenControlObjectElement & OutElement,bool & bFound,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag)
```

AST · строки 3358–3409

```
3360 Если (!Object.IsValid())
3362   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "FindInclusiveUnionControlElement: Invalid Control Object.")
3363   Записывает в bFound значение false
3364   Записывает в OutElement значение FAnimGenControlObjectElement()
3365   Возвращает false
3369 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3371 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3373   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "FindInclusiveUnionControlElement: Invalid Control Object Element.")
3374   Записывает в bFound значение false
3375   Записывает в OutElement значение FAnimGenControlObjectElement()
3376   Возвращает false
3379 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3381   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "FindInclusiveUnionControlElement: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3384 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::OrInclusive)
3386   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "FindInclusiveUnionControlElement: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::OrInclusive))
3390   Записывает в bFound значение false
3391   Записывает в OutElement значение FAnimGenControlObjectElement()
3392   Возвращает false
3395 Объявляет — const UE::Learning::Observation::FObjectOrInclusiveParameters Parameters = Object.ObservationObject->Object.GetOrInclusive(Element.ObjectElement);
3397 Объявляет — const int32 ElementIndex = Parameters.ElementNames.Find(ElementName);
3398 Если (ElementIndex == INDEX_NONE)
3400   Записывает в bFound значение false
3401   Записывает в OutElement значение FAnimGenControlObjectElement()
3402   Возвращает true
3405 Записывает в bFound значение true
3406 Записывает в OutElement.ObjectElement значение Parameters.Elements[ElementIndex]
3407 Возвращает true
```

<a id="sym-210503"></a>

## UAnimGenControls::SwitchOnHasInclusiveUnionControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3411 · function

```
bool UAnimGenControls::SwitchOnHasInclusiveUnionControlElement(FAnimGenControlObjectElement & OutElement,bool & bFound,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag)
```

Возвращает результат FindInclusiveUnionControlElement с аргументами OutElement, bFound, Object, Element, ElementName, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3411–3414

```
3413 Возвращает FindInclusiveUnionControlElement(OutElement, bFound, Object, Element, ElementName, Tag)
```

<a id="sym-210504"></a>

## UAnimGenControls::GetStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3416 · function

```
bool UAnimGenControls::GetStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3416–3453

```
3418 Если (!Object.IsValid())
3420   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlNum: Invalid Control Object.")
3421   Записывает в OutNum значение 0
3422   Возвращает false
3426 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3428 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3430   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlNum: Invalid Control Object Element.")
3431   Записывает в OutNum значение 0
3432   Возвращает false
3435 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3437   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStaticArrayControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3440 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Array)
3442   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Array))
3446   Записывает в OutNum значение 0
3447   Возвращает false
3450 Записывает в OutNum значение Object.ObservationObject->Object.GetArray(Element.ObjectElement).Elements.Num()
3451 Возвращает true
```

<a id="sym-210505"></a>

## UAnimGenControls::GetStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3455 · function

```
bool UAnimGenControls::GetStaticArrayControl(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3455–3473

```
3457 Объявляет — int32 OutElementNum = 0;
3458 Если (!GetStaticArrayControlNum(OutElementNum, Object, Element, Tag))
3460   Вызывает OutElements.Empty()
3461   Возвращает false
3464 Вызывает OutElements.SetNumUninitialized(OutElementNum)
3466 Если (!GetStaticArrayControlToArrayView(OutElements, Object, Element, Tag))
3468   Вызывает OutElements.Empty()
3469   Возвращает false
3472 Возвращает true
```

<a id="sym-210506"></a>

## UAnimGenControls::GetStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3475 · function

```
bool UAnimGenControls::GetStaticArrayControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3475–3539

```
3477 Если (!Object.IsValid())
3479   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlToArrayView: Invalid Control Object.")
3480   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3481   Возвращает false
3485 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3487 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3489   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlToArrayView: Invalid Control Object Element.")
3490   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3491   Возвращает false
3494 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3496   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStaticArrayControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3499 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Array)
3501   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Array))
3505   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3506   Возвращает false
3509 Объявляет — const UE::Learning::Observation::FObjectArrayParameters Parameters = Object.ObservationObject->Object.GetArray(Element.ObjectElement);
3511 Если (Parameters.Elements.Num() == 0)
3513   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetStaticArrayControlToArrayView: Getting zero-sized Static Array Control.")
3516 Если (Parameters.Elements.Num() != OutElements.Num())
3518   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' elements but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Parameters.Elements.Num(), OutElements.Num())
3521   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3522   Возвращает false
3525 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
3527   Если (!Object.ObservationObject->Object.IsValid(Parameters.Elements[ElementIdx]))
3529     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetStaticArrayControlToArrayView: Invalid Control Object Element.")
3530     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3531     Возвращает false
3534   Записывает в OutElements[ElementIdx] значение { Parameters.Elements[ElementIdx] }
3537 Возвращает true
```

<a id="sym-210507"></a>

## UAnimGenControls::GetSetControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3541 · function

```
bool UAnimGenControls::GetSetControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3541–3578

```
3543 Если (!Object.IsValid())
3545   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlNum: Invalid Control Object.")
3546   Записывает в OutNum значение 0
3547   Возвращает false
3551 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3553 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3555   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlNum: Invalid Control Object Element.")
3556   Записывает в OutNum значение 0
3557   Возвращает false
3560 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3562   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetSetControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3565 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Set)
3567   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Set))
3571   Записывает в OutNum значение 0
3572   Возвращает false
3575 Записывает в OutNum значение Object.ObservationObject->Object.GetSet(Element.ObjectElement).Elements.Num()
3576 Возвращает true
```

<a id="sym-210508"></a>

## UAnimGenControls::GetSetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3580 · function

```
bool UAnimGenControls::GetSetControl(TSet<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3580–3638

```
3582 Если (!Object.IsValid())
3584   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControl: Invalid Control Object.")
3585   Вызывает OutElements.Empty()
3586   Возвращает false
3589 Объявляет — int32 OutElementNum = 0;
3590 Если (!GetSetControlNum(OutElementNum, Object, Element, Tag))
3592   Вызывает OutElements.Empty()
3593   Возвращает false
3597 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3599 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3601   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControl: Invalid Control Object Element.")
3602   Вызывает OutElements.Empty()
3603   Возвращает false
3606 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3608   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetSetControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3611 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Set)
3613   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Set))
3617   Вызывает OutElements.Empty()
3618   Возвращает false
3621 Объявляет — const UE::Learning::Observation::FObjectSetParameters Parameters = Object.ObservationObject->Object.GetSet(Element.ObjectElement);
3623 Вызывает OutElements.Empty(Parameters.Elements.Num())
3624 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
3626   Если (!Object.ObservationObject->Object.IsValid(Parameters.Elements[ElementIdx]))
3628     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControl: Invalid Control Object Element.")
3629     Вызывает OutElements.Empty()
3630     Возвращает false
3633   Вызывает OutElements.Add({ Parameters.Elements[ElementIdx] })
3636 Возвращает true
```

<a id="sym-210509"></a>

## UAnimGenControls::GetSetControlToArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3640 · function

```
bool UAnimGenControls::GetSetControlToArray(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3640–3658

```
3642 Объявляет — int32 OutElementNum = 0;
3643 Если (!GetSetControlNum(OutElementNum, Object, Element, Tag))
3645   Вызывает OutElements.Empty()
3646   Возвращает false
3649 Вызывает OutElements.SetNumUninitialized(OutElementNum)
3651 Если (!GetSetControlToArrayView(OutElements, Object, Element, Tag))
3653   Вызывает OutElements.Empty()
3654   Возвращает false
3657 Возвращает true
```

<a id="sym-210510"></a>

## UAnimGenControls::GetSetControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3660 · function

```
bool UAnimGenControls::GetSetControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3660–3719

```
3662 Если (!Object.IsValid())
3664   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlToArrayView: Invalid Control Object.")
3665   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3666   Возвращает false
3670 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3672 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3674   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlToArrayView: Invalid Control Object Element.")
3675   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3676   Возвращает false
3679 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3681   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetSetControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3684 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Set)
3686   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Set))
3690   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3691   Возвращает false
3694 Объявляет — const UE::Learning::Observation::FObjectSetParameters Parameters = Object.ObservationObject->Object.GetSet(Element.ObjectElement);
3696 Если (Parameters.Elements.Num() != OutElements.Num())
3698   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' elements but asked for '{AskSize}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Parameters.Elements.Num(), OutElements.Num())
3701   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3702   Возвращает false
3705 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
3707   Если (!Object.ObservationObject->Object.IsValid(Parameters.Elements[ElementIdx]))
3709     Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSetControlToArrayView: Invalid Control Object Element.")
3710     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
3711     Возвращает false
3714   Записывает в OutElements[ElementIdx] значение { Parameters.Elements[ElementIdx] }
3717 Возвращает true
```

<a id="sym-210511"></a>

## UAnimGenControls::GetNamedSparseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3721 · function

```
bool UAnimGenControls::GetNamedSparseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3721–3758

```
3723 Если (!Object.IsValid())
3725   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlNum: Invalid Control Object.")
3726   Записывает в OutNum значение 0
3727   Возвращает false
3731 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3733 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3735   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlNum: Invalid Control Object Element.")
3736   Записывает в OutNum значение 0
3737   Возвращает false
3740 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3742   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNamedSparseControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3745 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::NamedSparse)
3747   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::NamedSparse))
3751   Записывает в OutNum значение 0
3752   Возвращает false
3755 Записывает в OutNum значение Object.ObservationObject->Object.GetNamedSparse(Element.ObjectElement).ElementNames.Num()
3756 Возвращает true
```

<a id="sym-210512"></a>

## UAnimGenControls::GetNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3760 · function

```
bool UAnimGenControls::GetNamedSparseControl(TArray<FName> & OutElements,TArray<float> & OutElementValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3760–3781

```
3762 Объявляет — int32 OutElementNum = 0;
3763 Если (!GetNamedSparseControlNum(OutElementNum, Object, Element, Tag))
3765   Вызывает OutElements.Empty()
3766   Вызывает OutElementValues.Empty()
3767   Возвращает false
3770 Вызывает OutElements.SetNumUninitialized(OutElementNum)
3771 Вызывает OutElementValues.SetNumUninitialized(OutElementNum)
3773 Если (!GetNamedSparseControlToArrayView(OutElements, OutElementValues, Object, Element, Tag))
3775   Вызывает OutElements.Empty()
3776   Вызывает OutElementValues.Empty()
3777   Возвращает false
3780 Возвращает true
```

<a id="sym-210513"></a>

## UAnimGenControls::GetNamedSparseControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3783 · function

```
bool UAnimGenControls::GetNamedSparseControlToArrayView(TArrayView<FName> OutElements,TArrayView<float> OutElementValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3783–3838

```
3785 Если (!Object.IsValid())
3787   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlToArrayView: Invalid Control Object.")
3788   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
3789   Вызывает UE::Learning::Array::Zero<1, float>(OutElementValues)
3790   Возвращает false
3794 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3796 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3798   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlToArrayView: Invalid Control Object Element.")
3799   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
3800   Вызывает UE::Learning::Array::Zero<1, float>(OutElementValues)
3801   Возвращает false
3804 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3806   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetNamedSparseControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3809 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::NamedSparse)
3811   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::NamedSparse))
3815   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
3816   Вызывает UE::Learning::Array::Zero<1, float>(OutElementValues)
3817   Возвращает false
3820 Объявляет — const TArrayView<const FName> Elements = Object.ObservationObject->Object.GetNamedSparse(Element.ObjectElement).ElementNames;
3821 Объявляет — const TArrayView<const float> Values = Object.ObservationObject->Object.GetNamedSparse(Element.ObjectElement).Values;
3823 Если (Elements.Num() != OutElements.Num() || Values.Num() != OutElementValues.Num())
3826   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetNamedSparseControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' values but asked for '{AskSize}' and '{AskSize2}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Elements.Num(), OutElements.Num(), OutElementValues.Num())
3829   Вызывает UE::Learning::Array::Set<1, FName>(OutElements, NAME_None)
3830   Вызывает UE::Learning::Array::Zero<1, float>(OutElementValues)
3831   Возвращает false
3834 Вызывает UE::Learning::Array::Copy<1, FName>(OutElements, Elements)
3835 Вызывает UE::Learning::Array::Copy<1, float>(OutElementValues, Values)
3836 Возвращает true
```

<a id="sym-210514"></a>

## UAnimGenControls::GetSparseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3840 · function

```
bool UAnimGenControls::GetSparseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3840–3877

```
3842 Если (!Object.IsValid())
3844   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlNum: Invalid Control Object.")
3845   Записывает в OutNum значение 0
3846   Возвращает false
3850 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3852 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3854   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlNum: Invalid Control Object Element.")
3855   Записывает в OutNum значение 0
3856   Возвращает false
3859 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3861   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetSparseControlNum: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3864 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Sparse)
3866   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlNum: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Sparse))
3870   Записывает в OutNum значение 0
3871   Возвращает false
3874 Записывает в OutNum значение Object.ObservationObject->Object.GetSparse(Element.ObjectElement).DiscreteIndices.Num()
3875 Возвращает true
```

<a id="sym-210515"></a>

## UAnimGenControls::GetSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3879 · function

```
bool UAnimGenControls::GetSparseControl(TArray<int32> & OutIndices,TArray<float> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3879–3900

```
3881 Объявляет — int32 OutIndexNum = 0;
3882 Если (!GetSparseControlNum(OutIndexNum, Object, Element, Tag))
3884   Вызывает OutIndices.Empty()
3885   Вызывает OutValues.Empty()
3886   Возвращает false
3889 Вызывает OutIndices.SetNumUninitialized(OutIndexNum)
3890 Вызывает OutValues.SetNumUninitialized(OutIndexNum)
3892 Если (!GetSparseControlToArrayView(OutIndices, OutValues, Object, Element, Tag))
3894   Вызывает OutIndices.Empty()
3895   Вызывает OutValues.Empty()
3896   Возвращает false
3899 Возвращает true
```

<a id="sym-210516"></a>

## UAnimGenControls::GetSparseControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3902 · function

```
bool UAnimGenControls::GetSparseControlToArrayView(TArrayView<int32> OutIndices,TArrayView<float> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3902–3957

```
3904 Если (!Object.IsValid())
3906   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlToArrayView: Invalid Control Object.")
3907   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
3908   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
3909   Возвращает false
3913 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
3915 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
3917   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlToArrayView: Invalid Control Object Element.")
3918   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
3919   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
3920   Возвращает false
3923 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
3925   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetSparseControlToArrayView: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
3928 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Sparse)
3930   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlToArrayView: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Sparse))
3934   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
3935   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
3936   Возвращает false
3939 Объявляет — const TArrayView<const int32> Indices = Object.ObservationObject->Object.GetSparse(Element.ObjectElement).DiscreteIndices;
3940 Объявляет — const TArrayView<const float> Values = Object.ObservationObject->Object.GetSparse(Element.ObjectElement).Values;
3942 Если (Indices.Num() != OutIndices.Num() || Values.Num() != OutValues.Num())
3945   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetSparseControlToArrayView: Control '{ControlName}' size does not match. Control is '{ControlSize}' values but asked for '{AskSize}' and '{AskSize2}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), Indices.Num(), OutIndices.Num(), OutValues.Num())
3948   Вызывает UE::Learning::Array::Zero<1, int32>(OutIndices)
3949   Вызывает UE::Learning::Array::Zero<1, float>(OutValues)
3950   Возвращает false
3953 Вызывает UE::Learning::Array::Copy<1, int32>(OutIndices, Indices)
3954 Вызывает UE::Learning::Array::Copy<1, float>(OutValues, Values)
3955 Возвращает true
```

<a id="sym-210517"></a>

## UAnimGenControls::GetPairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3959 · function

```
bool UAnimGenControls::GetPairControl(FAnimGenControlObjectElement & OutKey,FAnimGenControlObjectElement & OutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 3959–3983

```
3961 Объявляет — TStaticArray<FName, 2> OutElementNames;
3962 Объявляет — TStaticArray<FAnimGenControlObjectElement, 2> OutElements;
3963 Если (!GetStructControlToArrayViews(OutElementNames, OutElements, Object, Element, Tag))
3965   Записывает в OutKey значение FAnimGenControlObjectElement()
3966   Записывает в OutValue значение FAnimGenControlObjectElement()
3967   Возвращает false
3970 Объявляет — const int32 KeyIndex = MakeArrayView(OutElementNames).Find(TEXT("Key"));
3971 Объявляет — const int32 ValueIndex = MakeArrayView(OutElementNames).Find(TEXT("Value"));
3973 Если (KeyIndex == INDEX_NONE || ValueIndex == INDEX_NONE)
3975   Записывает в OutKey значение FAnimGenControlObjectElement()
3976   Записывает в OutValue значение FAnimGenControlObjectElement()
3977   Возвращает false
3980 Записывает в OutKey значение OutElements[KeyIndex]
3981 Записывает в OutValue значение OutElements[ValueIndex]
3982 Возвращает true
```

<a id="sym-210518"></a>

## UAnimGenControls::GetArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3985 · function

```
bool UAnimGenControls::GetArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetSetControlNum с аргументами OutNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3985–3988

```
3987 Возвращает GetSetControlNum(OutNum, Object, Element, Tag)
```

<a id="sym-210519"></a>

## UAnimGenControls::GetArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 3990 · function

```
bool UAnimGenControls::GetArrayControl(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag)
```

AST · строки 3990–4008

```
3992 Объявляет — int32 OutElementNum = 0;
3993 Если (!GetArrayControlNum(OutElementNum, Object, Element, Tag))
3995   Вызывает OutElements.Empty()
3996   Возвращает false
3999 Вызывает OutElements.SetNumUninitialized(OutElementNum)
4001 Если (!GetArrayControlToArrayView(OutElements, Object, Element, MaxNum, Tag))
4003   Вызывает OutElements.Empty()
4004   Возвращает false
4007 Возвращает true
```

<a id="sym-210520"></a>

## UAnimGenControls::GetArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4010 · function

```
bool UAnimGenControls::GetArrayControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag)
```

AST · строки 4010–4041

```
4012 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Pairs;
4013 Вызывает Pairs.SetNumUninitialized(OutElements.Num())
4014 Если (!GetSetControlToArrayView(Pairs, Object, Element, Tag))
4016   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
4017   Возвращает false
4020 Цикл — for (int32 PairIdx = 0; PairIdx < Pairs.Num(); PairIdx++)
4022   Объявляет — FAnimGenControlObjectElement Key, Value;
4023   Если (!GetPairControl(Key, Value, Object, Pairs[PairIdx]))
4025     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
4026     Возвращает false
4029   Объявляет — int32 Index = INDEX_NONE;
4030   Если (!GetCountControl(Index, Object, Key, MaxNum))
4032     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutElements, FAnimGenControlObjectElement())
4033     Возвращает false
4035   Записывает в Index значение FMath::Clamp(Index, 0, OutElements.Num() - 1)
4037   Записывает в OutElements[Index] значение Value
4040 Возвращает true
```

<a id="sym-210521"></a>

## UAnimGenControls::GetMapControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4043 · function

```
bool UAnimGenControls::GetMapControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetSetControlNum с аргументами OutNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4043–4046

```
4045 Возвращает GetSetControlNum(OutNum, Object, Element, Tag)
```

<a id="sym-210522"></a>

## UAnimGenControls::GetMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4048 · function

```
bool UAnimGenControls::GetMapControl(TMap<FAnimGenControlObjectElement,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4048–4079

```
4050 Объявляет — int32 OutElementNum = 0;
4051 Если (!GetMapControlNum(OutElementNum, Object, Element, Tag))
4053   Вызывает OutElements.Empty()
4054   Возвращает false
4057 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Pairs;
4058 Вызывает Pairs.SetNumUninitialized(OutElementNum)
4059 Если (!GetSetControlToArrayView(Pairs, Object, Element, Tag))
4061   Вызывает OutElements.Empty()
4062   Возвращает false
4065 Вызывает OutElements.Empty(OutElementNum)
4066 Цикл — for (int32 PairIdx = 0; PairIdx < OutElementNum; PairIdx++)
4068   Объявляет — FAnimGenControlObjectElement Key, Value;
4069   Если (!GetPairControl(Key, Value, Object, Pairs[PairIdx]))
4071     Вызывает OutElements.Empty()
4072     Возвращает false
4075   Вызывает OutElements.Add(Key, Value)
4078 Возвращает true
```

<a id="sym-210523"></a>

## UAnimGenControls::GetMapControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4081 · function

```
bool UAnimGenControls::GetMapControlToArrays(TArray<FAnimGenControlObjectElement> & OutKeys,TArray<FAnimGenControlObjectElement> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4081–4101

```
4083 Объявляет — int32 OutElementNum = 0;
4084 Если (!GetMapControlNum(OutElementNum, Object, Element, Tag))
4086   Вызывает OutKeys.Empty()
4087   Вызывает OutValues.Empty()
4088   Возвращает false
4091 Вызывает OutKeys.SetNumUninitialized(OutElementNum)
4092 Вызывает OutValues.SetNumUninitialized(OutElementNum)
4093 Если (!GetMapControlToArrayViews(OutKeys, OutValues, Object, Element, Tag))
4095   Вызывает OutKeys.Empty()
4096   Вызывает OutValues.Empty()
4097   Возвращает false
4100 Возвращает true
```

<a id="sym-210524"></a>

## UAnimGenControls::GetMapControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4103 · function

```
bool UAnimGenControls::GetMapControlToArrayViews(TArrayView<FAnimGenControlObjectElement> OutKeys,TArrayView<FAnimGenControlObjectElement> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4103–4129

```
4105 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Pairs;
4106 Вызывает Pairs.SetNumUninitialized(OutKeys.Num())
4107 Если (!GetSetControlToArrayView(Pairs, Object, Element, Tag))
4109   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutKeys, FAnimGenControlObjectElement())
4110   Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutValues, FAnimGenControlObjectElement())
4111   Возвращает false
4114 Цикл — for (int32 PairIdx = 0; PairIdx < Pairs.Num(); PairIdx++)
4116   Объявляет — FAnimGenControlObjectElement Key, Value;
4117   Если (!GetPairControl(Key, Value, Object, Pairs[PairIdx]))
4119     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutKeys, FAnimGenControlObjectElement())
4120     Вызывает UE::Learning::Array::Set<1, FAnimGenControlObjectElement>(OutValues, FAnimGenControlObjectElement())
4121     Возвращает false
4124   Записывает в OutKeys[PairIdx] значение Key
4125   Записывает в OutValues[PairIdx] значение Value
4128 Возвращает true
```

<a id="sym-210525"></a>

## UAnimGenControls::GetEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4131 · function

```
bool UAnimGenControls::GetEnumControl(uint8 & OutEnumValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const UEnum * Enum,const FName Tag)
```

AST · строки 4131–4149

```
4133 Если (!Enum)
4135   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetEnumControl: Enum is nullptr.")
4136   Записывает в OutEnumValue значение 0
4137   Возвращает false
4140 Объявляет — FName EnumValueNum = NAME_None;
4141 Если (!GetNamedExclusiveDiscreteControl(EnumValueNum, Object, Element, Tag))
4143   Записывает в OutEnumValue значение 0
4144   Возвращает false
4147 Записывает в OutEnumValue значение Enum->GetValueByName(EnumValueNum)
4148 Возвращает true
```

<a id="sym-210526"></a>

## UAnimGenControls::GetBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4151 · function

```
bool UAnimGenControls::GetBitmaskControl(int32 & OutBitmaskValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const UEnum * Enum,const FName Tag)
```

AST · строки 4151–4192

```
4153 Если (!Enum)
4155   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetBitmaskControl: Enum is nullptr.")
4156   Записывает в OutBitmaskValue значение 0
4157   Возвращает false
4160 Если (Enum->NumEnums() - 1 > 32)
4162   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetBitmaskControl: Too many values in Enum to use as Bitmask ({EnumSize}).", Enum->NumEnums() - 1)
4163   Записывает в OutBitmaskValue значение 0
4164   Возвращает false
4167 Объявляет — int32 EnumValueNum;
4168 Если (!GetNamedInclusiveDiscreteControlNum(EnumValueNum, Object, Element, Tag))
4170   Записывает в OutBitmaskValue значение 0
4171   Возвращает false
4174 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
4175 Вызывает Names.SetNumUninitialized(EnumValueNum)
4176 Если (!GetNamedInclusiveDiscreteControlToArrayView(Names, Object, Element, Tag))
4178   Записывает в OutBitmaskValue значение 0
4179   Возвращает false
4182 Записывает в OutBitmaskValue значение 0
4183 Цикл — for (int32 ValueIdx = 0; ValueIdx < EnumValueNum; ValueIdx++)
4185   Если (Names.Contains(Enum->GetNameByIndex(ValueIdx)))
4187     Обновляет OutBitmaskValue операцией |= с (1 << ValueIdx)
4191 Возвращает true
```

<a id="sym-210527"></a>

## UAnimGenControls::GetOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4195 · function

```
bool UAnimGenControls::GetOptionalControl(EAnimGenOptionalControl & OutOption,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4195–4206

```
4197 Объявляет — FName OutName = NAME_None;
4198 Если (!GetExclusiveUnionControl(OutName, OutElement, Object, Element, Tag))
4200   Записывает в OutOption значение EAnimGenOptionalControl::Null
4201   Возвращает false
4204 Записывает в OutOption значение OutName == TEXT("Null") ? EAnimGenOptionalControl::Null : EAnimGenOptionalControl::Valid
4205 Возвращает true
```

<a id="sym-210528"></a>

## UAnimGenControls::GetEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4208 · function

```
bool UAnimGenControls::GetEitherControl(EAnimGenEitherControl & OutEither,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4208–4219

```
4210 Объявляет — FName OutName = NAME_None;
4211 Если (!GetExclusiveUnionControl(OutName, OutElement, Object, Element, Tag))
4213   Записывает в OutEither значение EAnimGenEitherControl::A
4214   Возвращает false
4217 Записывает в OutEither значение OutName == TEXT("A") ? EAnimGenEitherControl::A : EAnimGenEitherControl::B
4218 Возвращает true
```

<a id="sym-210529"></a>

## UAnimGenControls::GetEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4221 · function

```
bool UAnimGenControls::GetEncodingControl(FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4221–4259

```
4223 Если (!Object.IsValid())
4225   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetEncodingControl: Invalid Control Object.")
4226   Записывает в OutElement значение FAnimGenControlObjectElement()
4227   Возвращает false
4231 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(Object.ObservationObject->Lock);
4233 Если (!Object.ObservationObject->Object.IsValid(Element.ObjectElement))
4235   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetEncodingControl: Invalid Control Object Element.")
4236   Записывает в OutElement значение FAnimGenControlObjectElement()
4237   Возвращает false
4240 Если (Object.ObservationObject->Object.GetTag(Element.ObjectElement) != Tag)
4242   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Warning, "GetEncodingControl: Control tag does not match. Control is '{ControlTag}' but asked for '{AskTag}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), *Tag.ToString())
4245 Если (Object.ObservationObject->Object.GetType(Element.ObjectElement) != UE::Learning::Observation::EType::Encoding)
4247   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "GetEncodingControl: Control '{ControlName}' type does not match. Control is '{ControlType}' but asked for '{AskType}'.", *Object.ObservationObject->Object.GetTag(Element.ObjectElement).ToString(), UE::AnimGen::Control::Private::GetObservationTypeString(Object.ObservationObject->Object.GetType(Element.ObjectElement)), UE::AnimGen::Control::Private::GetObservationTypeString(UE::Learning::Observation::EType::Encoding))
4251   Записывает в OutElement значение FAnimGenControlObjectElement()
4252   Возвращает false
4255 Записывает в OutElement значение { Object.ObservationObject->Object.GetEncoding(Element.ObjectElement).Element }
4257 Возвращает true
```

<a id="sym-210530"></a>

## UAnimGenControls::GetBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4261 · function

```
bool UAnimGenControls::GetBoolControl(bool & bOutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4261–4272

```
4263 Объявляет — FName OutElement = NAME_None;
4264 Если (!GetNamedExclusiveDiscreteControl(OutElement, Object, Element, Tag))
4266   Записывает в bOutValue значение false
4267   Возвращает false
4270 Записывает в bOutValue значение OutElement == TEXT("true")
4271 Возвращает true
```

<a id="sym-210531"></a>

## UAnimGenControls::GetFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4274 · function

```
bool UAnimGenControls::GetFloatControl(float & OutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4274–4283

```
4276 Если (!GetContinuousControlToArrayView(MakeArrayView(&OutValue, 1), Object, Element, Tag))
4278   Записывает в OutValue значение 0.0f
4279   Возвращает false
4282 Возвращает true
```

<a id="sym-210532"></a>

## UAnimGenControls::GetLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4285 · function

```
bool UAnimGenControls::GetLocationControl(FVector & OutLocation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4285–4296

```
4287 Объявляет — TStaticArray<float, 3> OutValues;
4288 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4290   Записывает в OutLocation значение FVector::ZeroVector
4291   Возвращает false
4294 Записывает в OutLocation значение RelativeTransform.TransformPosition(FVector(OutValues[0], OutValues[1], OutValues[2]))
4295 Возвращает true
```

<a id="sym-210533"></a>

## UAnimGenControls::GetRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4298 · function

```
bool UAnimGenControls::GetRotationControl(FRotator & OutRotation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FRotator RelativeRotation,const FName Tag)
```

AST · строки 4298–4309

```
4300 Объявляет — FQuat OutRotationQuat;
4301 Если (!GetRotationControlAsQuat(OutRotationQuat, Object, Element, FQuat::MakeFromRotator(RelativeRotation), Tag))
4303   Записывает в OutRotation значение FRotator::ZeroRotator
4304   Возвращает false
4307 Записывает в OutRotation значение OutRotationQuat.Rotator()
4308 Возвращает true
```

<a id="sym-210534"></a>

## UAnimGenControls::GetRotationControlAsQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4311 · function

```
bool UAnimGenControls::GetRotationControlAsQuat(FQuat & OutRotation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FQuat RelativeRotation,const FName Tag)
```

AST · строки 4311–4333

```
4313 Объявляет — TStaticArray<float, 6> OutValues;
4314 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4316   Записывает в OutRotation значение FQuat::Identity
4317   Возвращает false
4320 Объявляет — const FVector LocalAxisForward = FVector(OutValues[0], OutValues[1], OutValues[2]);
4321 Объявляет — const FVector LocalAxisRight = FVector(OutValues[3], OutValues[4], OutValues[5]);
4322 Объявляет — const FVector AxisUp = LocalAxisForward.Cross(LocalAxisRight).GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector);
4323 Объявляет — const FVector AxisRight = AxisUp.Cross(LocalAxisForward).GetSafeNormal(UE_SMALL_NUMBER, FVector::RightVector);
4324 Объявляет — const FVector AxisForward = LocalAxisForward.GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector);
4326 Объявляет — FMatrix RotationMatrix = FMatrix::Identity;
4327 Вызывает RotationMatrix.SetAxis(0, AxisForward)
4328 Вызывает RotationMatrix.SetAxis(1, AxisRight)
4329 Вызывает RotationMatrix.SetAxis(2, AxisUp)
4331 Записывает в OutRotation значение RelativeRotation * RotationMatrix.ToQuat()
4332 Возвращает true
```

<a id="sym-210535"></a>

## UAnimGenControls::GetScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4335 · function

```
bool UAnimGenControls::GetScaleControl(FVector & OutScale,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FVector RelativeScale,const FName Tag)
```

AST · строки 4335–4346

```
4337 Объявляет — TStaticArray<float, 3> OutValues;
4338 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4340   Записывает в OutScale значение FVector::OneVector
4341   Возвращает false
4344 Записывает в OutScale значение RelativeScale * UE::AnimDatabase::Math::VectorExpSafe(FVector(OutValues[0], OutValues[1], OutValues[2]))
4345 Возвращает true
```

<a id="sym-210536"></a>

## UAnimGenControls::GetTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4348 · function

```
bool UAnimGenControls::GetTransformControl(FTransform & OutTransform,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4348–4384

```
4350 Объявляет — TStaticArray<FName, 3> OutElementNames;
4351 Объявляет — TStaticArray<FAnimGenControlObjectElement, 3> OutElements;
4352 Если (!GetStructControlToArrayViews(OutElementNames, OutElements, Object, Element, Tag))
4354   Записывает в OutTransform значение FTransform::Identity
4355   Возвращает false
4358 Объявляет — const int32 LocationElement = MakeArrayView(OutElementNames).Find(TEXT("Location"));
4359 Объявляет — FVector OutLocation;
4360 Если (LocationElement == INDEX_NONE || !GetLocationControl(OutLocation, Object, OutElements[LocationElement], RelativeTransform))
4362   Записывает в OutTransform значение FTransform::Identity
4363   Возвращает false
4366 Объявляет — const int32 RotationElement = MakeArrayView(OutElementNames).Find(TEXT("Rotation"));
4367 Объявляет — FQuat OutRotation;
4368 Если (RotationElement == INDEX_NONE || !GetRotationControlAsQuat(OutRotation, Object, OutElements[RotationElement], RelativeTransform.GetRotation()))
4370   Записывает в OutTransform значение FTransform::Identity
4371   Возвращает false
4374 Объявляет — const int32 ScaleElement = MakeArrayView(OutElementNames).Find(TEXT("Scale"));
4375 Объявляет — FVector OutScale;
4376 Если (ScaleElement == INDEX_NONE || !GetScaleControl(OutScale, Object, OutElements[ScaleElement], RelativeTransform.GetScale3D()))
4378   Записывает в OutTransform значение FTransform::Identity
4379   Возвращает false
4382 Записывает в OutTransform значение FTransform(OutRotation, OutLocation, OutScale)
4383 Возвращает true
```

<a id="sym-210537"></a>

## UAnimGenControls::GetAngleControlRadians

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4386 · function

```
bool UAnimGenControls::GetAngleControlRadians(float & OutAngle,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeAngle,const FName Tag)
```

AST · строки 4386–4397

```
4388 Объявляет — TStaticArray<float, 2> OutValues;
4389 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4391   Записывает в OutAngle значение 0.0f
4392   Возвращает false
4395 Записывает в OutAngle значение RelativeAngle + FMath::Atan2(OutValues[0], OutValues[1])
4396 Возвращает true
```

<a id="sym-210538"></a>

## UAnimGenControls::GetAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4400 · function

```
bool UAnimGenControls::GetAngleControl(float & OutAngle,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeAngle,const FName Tag)
```

AST · строки 4400–4409

```
4402 Если (!GetAngleControlRadians(OutAngle, Object, Element, FMath::DegreesToRadians(RelativeAngle), Tag))
4404   Возвращает false
4407 Записывает в OutAngle значение FMath::RadiansToDegrees(OutAngle)
4408 Возвращает true
```

<a id="sym-210539"></a>

## UAnimGenControls::GetLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4411 · function

```
bool UAnimGenControls::GetLinearVelocityControl(FVector & OutLinearVelocity,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4411–4422

```
4413 Объявляет — TStaticArray<float, 3> OutValues;
4414 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4416   Записывает в OutLinearVelocity значение FVector::ZeroVector
4417   Возвращает false
4420 Записывает в OutLinearVelocity значение RelativeTransform.TransformVectorNoScale(FVector(OutValues[0], OutValues[1], OutValues[2]))
4421 Возвращает true
```

<a id="sym-210540"></a>

## UAnimGenControls::GetAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4424 · function

```
bool UAnimGenControls::GetAngularVelocityControl(FVector & OutAngularVelocity,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4424–4435

```
4426 Объявляет — TStaticArray<float, 3> OutValues;
4427 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4429   Записывает в OutAngularVelocity значение FVector::ZeroVector
4430   Возвращает false
4433 Записывает в OutAngularVelocity значение RelativeTransform.TransformVectorNoScale(FVector(OutValues[0], OutValues[1], OutValues[2]))
4434 Возвращает true
```

<a id="sym-210541"></a>

## UAnimGenControls::GetDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4437 · function

```
bool UAnimGenControls::GetDirectionControl(FVector & OutDirection,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4437–4448

```
4439 Объявляет — TStaticArray<float, 3> OutValues;
4440 Если (!GetContinuousControlToArrayView(OutValues, Object, Element, Tag))
4442   Записывает в OutDirection значение FVector::ForwardVector
4443   Возвращает false
4446 Записывает в OutDirection значение RelativeTransform.TransformVectorNoScale(FVector(OutValues[0], OutValues[1], OutValues[2]).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector))
4447 Возвращает true
```

<a id="sym-210542"></a>

## UAnimGenControls::GetTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4450 · function

```
bool UAnimGenControls::GetTimeControl(float & OutTime,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeTime,const FName Tag)
```

AST · строки 4450–4460

```
4452 Если (!GetContinuousControlToArrayView(MakeArrayView(&OutTime, 1), Object, Element, Tag))
4454   Записывает в OutTime значение 0.0f
4455   Возвращает false
4458 Записывает в OutTime значение OutTime + RelativeTime
4459 Возвращает true
```

<a id="sym-210543"></a>

## UAnimGenControls::GetLocationsStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4462 · function

```
bool UAnimGenControls::GetLocationsStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetStaticArrayControlNum с аргументами OutNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4462–4465

```
4464 Возвращает GetStaticArrayControlNum(OutNum, Object, Element, Tag)
```

<a id="sym-210544"></a>

## UAnimGenControls::GetLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4467 · function

```
bool UAnimGenControls::GetLocationsStaticArrayControl(TArray<FVector> & OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4467–4478

```
4469 Объявляет — int32 Num = 0;
4470 Если (!GetLocationsStaticArrayControlNum(Num, Object, Element, Tag))
4472   Вызывает OutLocations.Empty()
4473   Возвращает false
4476 Вызывает OutLocations.SetNumUninitialized(Num)
4477 Возвращает GetLocationsStaticArrayControlToArrayView(OutLocations, Object, Element, RelativeTransform, Tag)
```

<a id="sym-210545"></a>

## UAnimGenControls::GetLocationsStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4480 · function

```
bool UAnimGenControls::GetLocationsStaticArrayControlToArrayView(TArrayView<FVector> OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4480–4500

```
4482 Объявляет — const int32 ElementNum = OutLocations.Num();
4484 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Elements;
4485 Вызывает Elements.SetNumUninitialized(ElementNum)
4486 Если (!GetStaticArrayControlToArrayView(Elements, Object, Element, Tag))
4488   Возвращает false
4491 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
4493   Если (!GetLocationControl(OutLocations[ElementIdx], Object, Elements[ElementIdx], RelativeTransform))
4495     Возвращает false
4499 Возвращает true
```

<a id="sym-210546"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4502 · function

```
bool UAnimGenControls::GetLinearVelocitiesStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetStaticArrayControlNum с аргументами OutNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4502–4505

```
4504 Возвращает GetStaticArrayControlNum(OutNum, Object, Element, Tag)
```

<a id="sym-210547"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4507 · function

```
bool UAnimGenControls::GetLinearVelocitiesStaticArrayControl(TArray<FVector> & OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4507–4518

```
4509 Объявляет — int32 Num = 0;
4510 Если (!GetLinearVelocitiesStaticArrayControlNum(Num, Object, Element, Tag))
4512   Вызывает OutLinearVelocities.Empty()
4513   Возвращает false
4516 Вызывает OutLinearVelocities.SetNumUninitialized(Num)
4517 Возвращает GetLinearVelocitiesStaticArrayControlToArrayView(OutLinearVelocities, Object, Element, RelativeTransform, Tag)
```

<a id="sym-210548"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4520 · function

```
bool UAnimGenControls::GetLinearVelocitiesStaticArrayControlToArrayView(TArrayView<FVector> OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4520–4540

```
4522 Объявляет — const int32 ElementNum = OutLinearVelocities.Num();
4524 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Elements;
4525 Вызывает Elements.SetNumUninitialized(ElementNum)
4526 Если (!GetStaticArrayControlToArrayView(Elements, Object, Element, Tag))
4528   Возвращает false
4531 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
4533   Если (!GetLinearVelocityControl(OutLinearVelocities[ElementIdx], Object, Elements[ElementIdx], RelativeTransform))
4535     Возвращает false
4539 Возвращает true
```

<a id="sym-210549"></a>

## UAnimGenControls::GetDirectionsStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4542 · function

```
bool UAnimGenControls::GetDirectionsStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetStaticArrayControlNum с аргументами OutNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4542–4545

```
4544 Возвращает GetStaticArrayControlNum(OutNum, Object, Element, Tag)
```

<a id="sym-210550"></a>

## UAnimGenControls::GetDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4547 · function

```
bool UAnimGenControls::GetDirectionsStaticArrayControl(TArray<FVector> & OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4547–4558

```
4549 Объявляет — int32 Num = 0;
4550 Если (!GetDirectionsStaticArrayControlNum(Num, Object, Element, Tag))
4552   Вызывает OutDirections.Empty()
4553   Возвращает false
4556 Вызывает OutDirections.SetNumUninitialized(Num)
4557 Возвращает GetDirectionsStaticArrayControlToArrayView(OutDirections, Object, Element, RelativeTransform, Tag)
```

<a id="sym-210551"></a>

## UAnimGenControls::GetDirectionsStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4560 · function

```
bool UAnimGenControls::GetDirectionsStaticArrayControlToArrayView(TArrayView<FVector> OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4560–4580

```
4562 Объявляет — const int32 ElementNum = OutDirections.Num();
4564 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<16>> Elements;
4565 Вызывает Elements.SetNumUninitialized(ElementNum)
4566 Если (!GetStaticArrayControlToArrayView(Elements, Object, Element, Tag))
4568   Возвращает false
4571 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
4573   Если (!GetDirectionControl(OutDirections[ElementIdx], Object, Elements[ElementIdx], RelativeTransform))
4575     Возвращает false
4579 Возвращает true
```

<a id="sym-210552"></a>

## UAnimGenControls::GetPoseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4582 · function

```
bool UAnimGenControls::GetPoseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4582–4596

```
4584 Объявляет — FAnimGenControlObjectElement LocationsElement;
4585 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4587   Возвращает false
4590 Если (!GetLocationsStaticArrayControlNum(OutNum, Object, LocationsElement))
4592   Возвращает false
4595 Возвращает true
```

<a id="sym-210553"></a>

## UAnimGenControls::GetPoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4598 · function

```
bool UAnimGenControls::GetPoseControl(TArray<FVector> & OutLocations,TArray<FVector> & OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4598–4623

```
4600 Объявляет — FAnimGenControlObjectElement LocationsElement;
4601 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4603   Возвращает false
4606 Если (!GetLocationsStaticArrayControl(OutLocations, Object, LocationsElement, RelativeTransform))
4608   Возвращает false
4611 Объявляет — FAnimGenControlObjectElement LinearVelocitiesElement;
4612 Если (!GetStructControlElement(LinearVelocitiesElement, Object, Element, TEXT("LinearVelocities"), Tag))
4614   Возвращает false
4617 Если (!GetLinearVelocitiesStaticArrayControl(OutLinearVelocities, Object, LinearVelocitiesElement, RelativeTransform))
4619   Возвращает false
4622 Возвращает true
```

<a id="sym-210554"></a>

## UAnimGenControls::GetPoseControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4625 · function

```
bool UAnimGenControls::GetPoseControlToArrayViews(TArrayView<FVector> OutLocations,TArrayView<FVector> OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4625–4650

```
4627 Объявляет — FAnimGenControlObjectElement LocationsElement;
4628 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4630   Возвращает false
4633 Если (!GetLocationsStaticArrayControlToArrayView(OutLocations, Object, LocationsElement, RelativeTransform))
4635   Возвращает false
4638 Объявляет — FAnimGenControlObjectElement LinearVelocitiesElement;
4639 Если (!GetStructControlElement(LinearVelocitiesElement, Object, Element, TEXT("LinearVelocities"), Tag))
4641   Возвращает false
4644 Если (!GetLinearVelocitiesStaticArrayControlToArrayView(OutLinearVelocities, Object, LinearVelocitiesElement, RelativeTransform))
4646   Возвращает false
4649 Возвращает true
```

<a id="sym-210555"></a>

## UAnimGenControls::GetTrajectoryControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4652 · function

```
bool UAnimGenControls::GetTrajectoryControlNum(int32 & OutLocationNum,int32 & OutDirectionNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4652–4677

```
4654 Объявляет — FAnimGenControlObjectElement LocationsElement;
4655 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4657   Возвращает false
4660 Если (!GetLocationsStaticArrayControlNum(OutLocationNum, Object, LocationsElement))
4662   Возвращает false
4665 Объявляет — FAnimGenControlObjectElement DirectionsElement;
4666 Если (!GetStructControlElement(DirectionsElement, Object, Element, TEXT("Directions"), Tag))
4668   Возвращает false
4671 Если (!GetDirectionsStaticArrayControlNum(OutDirectionNum, Object, DirectionsElement))
4673   Возвращает false
4676 Возвращает true
```

<a id="sym-210556"></a>

## UAnimGenControls::GetTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4679 · function

```
bool UAnimGenControls::GetTrajectoryControl(TArray<FVector> & OutLocations,TArray<FVector> & OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4679–4704

```
4681 Объявляет — FAnimGenControlObjectElement LocationsElement;
4682 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4684   Возвращает false
4687 Если (!GetLocationsStaticArrayControl(OutLocations, Object, LocationsElement, RelativeTransform))
4689   Возвращает false
4692 Объявляет — FAnimGenControlObjectElement DirectionsElement;
4693 Если (!GetStructControlElement(DirectionsElement, Object, Element, TEXT("Directions"), Tag))
4695   Возвращает false
4698 Если (!GetDirectionsStaticArrayControl(OutDirections, Object, DirectionsElement, RelativeTransform))
4700   Возвращает false
4703 Возвращает true
```

<a id="sym-210557"></a>

## UAnimGenControls::GetTrajectoryControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4706 · function

```
bool UAnimGenControls::GetTrajectoryControlToArrayViews(TArrayView<FVector> OutLocations,TArrayView<FVector> OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

AST · строки 4706–4731

```
4708 Объявляет — FAnimGenControlObjectElement LocationsElement;
4709 Если (!GetStructControlElement(LocationsElement, Object, Element, TEXT("Locations"), Tag))
4711   Возвращает false
4714 Если (!GetLocationsStaticArrayControlToArrayView(OutLocations, Object, LocationsElement, RelativeTransform))
4716   Возвращает false
4719 Объявляет — FAnimGenControlObjectElement DirectionsElement;
4720 Если (!GetStructControlElement(DirectionsElement, Object, Element, TEXT("Directions"), Tag))
4722   Возвращает false
4725 Если (!GetDirectionsStaticArrayControlToArrayView(OutDirections, Object, DirectionsElement, RelativeTransform))
4727   Возвращает false
4730 Возвращает true
```

<a id="sym-210558"></a>

## UAnimGenControls::GetLocationTrajectoryControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4733 · function

```
bool UAnimGenControls::GetLocationTrajectoryControlNum(int32 & OutLocationNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

Возвращает результат GetLocationsStaticArrayControlNum с аргументами OutLocationNum, Object, Element, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4733–4736

```
4735 Возвращает GetLocationsStaticArrayControlNum(OutLocationNum, Object, Element, Tag)
```

<a id="sym-210559"></a>

## UAnimGenControls::GetLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4738 · function

```
bool UAnimGenControls::GetLocationTrajectoryControl(TArray<FVector> & OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат GetLocationsStaticArrayControl с аргументами OutLocations, Object, Element, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4738–4741

```
4740 Возвращает GetLocationsStaticArrayControl(OutLocations, Object, Element, RelativeTransform, Tag)
```

<a id="sym-210560"></a>

## UAnimGenControls::GetLocationTrajectoryControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4743 · function

```
bool UAnimGenControls::GetLocationTrajectoryControlToArrayViews(TArrayView<FVector> OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FName Tag)
```

Возвращает результат GetLocationsStaticArrayControlToArrayView с аргументами OutLocations, Object, Element, RelativeTransform, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4743–4746

```
4745 Возвращает GetLocationsStaticArrayControlToArrayView(OutLocations, Object, Element, RelativeTransform, Tag)
```

<a id="sym-210561"></a>

## UAnimGenControls::GetEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4748 · function

```
bool UAnimGenControls::GetEventControl(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag)
```

AST · строки 4748–4774

```
4750 Объявляет — TStaticArray<float, 2> Values;
4751 Если (!GetContinuousControlToArrayView(MakeArrayView(Values), Object, Element, Tag))
4753   Записывает в bOutTimeUntilEventKnown значение false
4754   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4755   Возвращает false
4758 Объявляет — const float Aprehension = 1.0f;
4759 Объявляет — const float AprehensionPadding = 0.1f;
4760 Объявляет — const float TimeUntilEvent = (Aprehension + AprehensionPadding) * (FMath::Atan2(Values[0], Values[1]) / UE_PI);
4762 Если (TimeUntilEvent < +Aprehension && TimeUntilEvent > -Aprehension)
4764   Записывает в bOutTimeUntilEventKnown значение true
4765   Записывает в OutTimeUntilEvent значение TimeUntilEvent
4767 Иначе
4769   Записывает в bOutTimeUntilEventKnown значение false
4770   Записывает в OutTimeUntilEvent значение UE_MAX_FLT
4773 Возвращает true
```

<a id="sym-210562"></a>

## UAnimGenControls::FrameAttributeLocationDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4776 · function

```
bool UAnimGenControls::FrameAttributeLocationDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const float Scale,const float Weight,const FName Tag)
```

AST · строки 4776–4787

```
4778 Объявляет — FVector Location;
4779 Если (!GetLocationControl(Location, Object, Element, FTransform::Identity, Tag))
4781   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4782   Возвращает false
4785 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationMatchingDistance(LocationFrameAttribute, Location, Scale, Weight)
4786 Возвращает true
```

<a id="sym-210563"></a>

## UAnimGenControls::FrameAttributeVelocityDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4789 · function

```
bool UAnimGenControls::FrameAttributeVelocityDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & VelocityFrameAttribute,const float Scale,const float Weight,const FName Tag)
```

AST · строки 4789–4800

```
4791 Объявляет — FVector LinearVelocity;
4792 Если (!GetLinearVelocityControl(LinearVelocity, Object, Element, FTransform::Identity, Tag))
4794   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4795   Возвращает false
4798 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeVelocityMatchingDistance(VelocityFrameAttribute, LinearVelocity, Scale, Weight)
4799 Возвращает true
```

<a id="sym-210564"></a>

## UAnimGenControls::FrameAttributeDirectionDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4802 · function

```
bool UAnimGenControls::FrameAttributeDirectionDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & DirectionFrameAttribute,const float Weight,const FName Tag)
```

AST · строки 4802–4813

```
4804 Объявляет — FVector Direction;
4805 Если (!GetDirectionControl(Direction, Object, Element, FTransform::Identity, Tag))
4807   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4808   Возвращает false
4811 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionMatchingDistance(DirectionFrameAttribute, Direction, Weight)
4812 Возвращает true
```

<a id="sym-210565"></a>

## UAnimGenControls::FrameAttributeRotationDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4815 · function

```
bool UAnimGenControls::FrameAttributeRotationDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & RotationFrameAttribute,const float Weight,const FName Tag)
```

AST · строки 4815–4826

```
4817 Объявляет — FQuat Rotation;
4818 Если (!GetRotationControlAsQuat(Rotation, Object, Element, FQuat::Identity, Tag))
4820   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4821   Возвращает false
4824 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeRotationMatchingDistance(RotationFrameAttribute, Rotation, Weight)
4825 Возвращает true
```

<a id="sym-210566"></a>

## UAnimGenControls::FrameAttributeEventDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4828 · function

```
bool UAnimGenControls::FrameAttributeEventDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & EventFrameAttribute,const float Weight,const FName Tag)
```

AST · строки 4828–4840

```
4830 Объявляет — bool bTimeUntilEventKnown;
4831 Объявляет — float TimeUntilEvent;
4832 Если (!GetEventControl(bTimeUntilEventKnown, TimeUntilEvent, Object, Element, Tag))
4834   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4835   Возвращает false
4838 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeEventMatchingDistance(EventFrameAttribute, bTimeUntilEventKnown, TimeUntilEvent, Weight)
4839 Возвращает true
```

<a id="sym-210567"></a>

## UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4842 · function

```
bool UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & DirectionFrameAttributes,const float LocationScale,const float LocationWeight,const float DirectionWeight,const FName Tag)
```

AST · строки 4842–4883

```
4844 Объявляет — int32 LocationNum = 0, DirectionNum = 0;
4845 Если (!GetTrajectoryControlNum(LocationNum, DirectionNum, Object, Element, Tag))
4847   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4848   Возвращает false
4851 Если (LocationFrameAttributes.Num() != LocationNum || DirectionFrameAttributes.Num() != DirectionNum)
4853   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4854   Возвращает false
4857 Объявляет — TArray<FVector, TInlineAllocator<16>> TrajectoryLocations;
4858 Объявляет — TArray<FVector, TInlineAllocator<16>> TrajectoryDirections;
4859 Вызывает TrajectoryLocations.SetNumUninitialized(LocationNum)
4860 Вызывает TrajectoryDirections.SetNumUninitialized(DirectionNum)
4861 Если (!GetTrajectoryControlToArrayViews(TrajectoryLocations, TrajectoryDirections, Object, Element, FTransform::Identity, Tag))
4863   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4864   Возвращает false
4867 Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<32>> FrameAttributes;
4868 Вызывает FrameAttributes.SetNum(LocationNum + DirectionNum)
4870 Вызывает ParallelFor(LocationNum + DirectionNum, [&](int32 Idx) { if (Idx < LocationNum) { FrameAttributes[Idx] = UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationMatchingDistance(LocationFrameAttributes[Idx], TrajectoryLocations[Idx], LocationScale, LocationWeight); } else { FrameAttributes[Idx] = UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionMatchingDistance(DirectionFrameAttributes[Idx - LocationNum], TrajectoryDirections[Idx - LocationNum], DirectionWeight); } })
4881 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeSumFromArrayView(FrameAttributes)
4882 Возвращает true
```

<a id="sym-210568"></a>

## UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl::__anon16cccd790402

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4870 · function

```
UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl::__anon16cccd790402(int32 Idx)
```

Лямбда AST · строки 4870–4879

```
4870 Захват лямбды — [&]
4871 Если (Idx < LocationNum)
4873   Записывает в FrameAttributes[Idx] значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeLocationMatchingDistance(LocationFrameAttributes[Idx], TrajectoryLocations[Idx], LocationScale, LocationWeight)
4875 Иначе
4877   Записывает в FrameAttributes[Idx] значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeDirectionMatchingDistance(DirectionFrameAttributes[Idx - LocationNum], TrajectoryDirections[Idx - LocationNum], DirectionWeight)
```

<a id="sym-210569"></a>

## UAnimGenControls::FrameAttributePoseDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4885 · function

```
bool UAnimGenControls::FrameAttributePoseDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & LinearVelocityFrameAttributes,const float LocationScale,const float LinearVelocityScale,const float LocationWeight,const float LinearVelocityWeight,const float BlendTime,const FName Tag)
```

AST · строки 4885–4929

```
4887 Объявляет — int32 BoneNum = 0;
4888 Если (!GetPoseControlNum(BoneNum, Object, Element, Tag))
4890   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4891   Возвращает false
4894 Если (LocationFrameAttributes.Num() != BoneNum || LinearVelocityFrameAttributes.Num() != BoneNum)
4896   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4897   Возвращает false
4900 Объявляет — TArray<FVector, TInlineAllocator<16>> BoneLocations;
4901 Объявляет — TArray<FVector, TInlineAllocator<16>> BoneLinearVelocities;
4902 Вызывает BoneLocations.SetNumUninitialized(BoneNum)
4903 Вызывает BoneLinearVelocities.SetNumUninitialized(BoneNum)
4904 Если (!GetPoseControlToArrayViews(BoneLocations, BoneLinearVelocities, Object, Element, FTransform::Identity, Tag))
4906   Записывает в OutFrameAttribute значение FAnimDatabaseFrameAttribute()
4907   Возвращает false
4910 Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<32>> FrameAttributes;
4911 Вызывает FrameAttributes.SetNum(BoneNum)
4913 Вызывает ParallelFor(BoneNum, [&](int32 Idx){ FrameAttributes[Idx] = UAnimDatabaseFrameAttributeLibrary::FrameAttributeInertializationMatchingDistance( LocationFrameAttributes[Idx], LinearVelocityFrameAttributes[Idx], BoneLocations[Idx], BoneLinearVelocities[Idx], BlendTime, LocationScale, LinearVelocityScale, LocationWeight, LinearVelocityWeight); })
4927 Записывает в OutFrameAttribute значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeSumFromArrayView(FrameAttributes)
4928 Возвращает true
```

<a id="sym-210570"></a>

## UAnimGenControls::FrameAttributePoseDistanceFromControl::__anon16cccd790502

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4913 · function

```
UAnimGenControls::FrameAttributePoseDistanceFromControl::__anon16cccd790502(int32 Idx)
```

Лямбда AST · строки 4913–4925

```
4913 Захват лямбды — [&]
4915 Записывает в FrameAttributes[Idx] значение UAnimDatabaseFrameAttributeLibrary::FrameAttributeInertializationMatchingDistance( LocationFrameAttributes[Idx], LinearVelocityFrameAttributes[Idx], BoneLocations[Idx], BoneLinearVelocities[Idx], BlendTime, LocationScale, LinearVelocityScale, LocationWeight, LinearVelocityWeight)
```

<a id="sym-210571"></a>

## UAnimGenControls::ControlSetFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4931 · function

```
FAnimDatabaseFrameRanges UAnimGenControls::ControlSetFrameRanges(const FAnimGenControlSet & ControlSet)
```

AST · строки 4931–4942

```
4933 Если (!ControlSet.IsValid())
4935   Вызывает UE_ANIMGEN_LOG_ONCE(LogAnimGen, Error, "ControlSetFrameRanges: Invalid ControlSet.")
4936   Возвращает FAnimDatabaseFrameRanges()
4939 Объявляет — FAnimDatabaseFrameRanges Tag;
4940 Записывает в Tag.FrameRangeSet значение MakeShared<UE::Learning::FFrameRangeSet>(ControlSet.Data->FrameRangeSet)
4941 Возвращает Tag
```

<a id="sym-210572"></a>

## UAnimGenControls::MakeEmptyControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4944 · function

```
FAnimGenControlSet UAnimGenControls::MakeEmptyControlSet()
```

AST · строки 4944–4949

```
4946 Объявляет — FAnimGenControlSet ControlSet;
4947 Записывает в ControlSet.Data значение MakeShared<UE::AnimGen::FControlSetData>()
4948 Возвращает ControlSet
```

<a id="sym-210573"></a>

## UAnimGenControls::MakeNullControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4951 · function

```
FAnimGenControlSet UAnimGenControls::MakeNullControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetTag,const FName Tag)
```

AST · строки 4951–4971

```
4953 Если (!ControlSetTag.IsValid())
4955   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNullControlSet: Invalid ControlSetTag.")
4956   Возвращает FAnimGenControlSet()
4959 Объявляет — const int32 FrameNum = ControlSetTag.FrameRangeSet->GetTotalFrameNum();
4961 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
4962 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
4963 Записывает в ControlSet.Data->FrameRangeSet значение *ControlSetTag.FrameRangeSet
4965 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4967   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeNullControl(Object, Tag)
4970 Возвращает ControlSet
```

<a id="sym-210574"></a>

## UAnimGenControls::MakeBoolControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4973 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & BoolFrameAttribute,const FName Tag)
```

AST · строки 4973–4993

```
4975 Если (!BoolFrameAttribute.IsValid())
4977   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeBoolControlSet: Invalid FrameAttribute.")
4978   Возвращает FAnimGenControlSet()
4981 Объявляет — const int32 FrameNum = BoolFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
4983 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
4984 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
4985 Записывает в ControlSet.Data->FrameRangeSet значение BoolFrameAttribute.FrameAttribute->FrameRangeSet
4987 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
4989   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeBoolControl(Object, BoolFrameAttribute.GetAsBool(FrameIdx), Tag)
4992 Возвращает ControlSet
```

<a id="sym-210575"></a>

## UAnimGenControls::MakeFloatControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 4995 · function

```
FAnimGenControlSet UAnimGenControls::MakeFloatControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const FName Tag)
```

AST · строки 4995–5015

```
4997 Если (!FloatFrameAttribute.IsValid())
4999   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeFloatControlSet: Invalid FrameAttribute.")
5000   Возвращает FAnimGenControlSet()
5003 Объявляет — const int32 FrameNum = FloatFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5005 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5006 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5007 Записывает в ControlSet.Data->FrameRangeSet значение FloatFrameAttribute.FrameAttribute->FrameRangeSet
5009 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5011   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeFloatControl(Object, FloatFrameAttribute.GetAsFloat(FrameIdx), Tag)
5014 Возвращает ControlSet
```

<a id="sym-210576"></a>

## UAnimGenControls::MakeLocationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5017 · function

```
FAnimGenControlSet UAnimGenControls::MakeLocationControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5017–5047

```
5019 Если (!LocationFrameAttribute.IsValid() || !RelativeTransformFrameAttribute.IsValid())
5021   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationControlSet: Invalid FrameAttribute.")
5022   Возвращает FAnimGenControlSet()
5025 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(LocationFrameAttribute, RelativeTransformFrameAttribute))
5027   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationControlSet: LocationFrameAttribute Tag and RelativeTransformFrameAttribute Tag must be equal.")
5028   Возвращает FAnimGenControlSet()
5031 Объявляет — const int32 FrameNum = LocationFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5033 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5034 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5035 Записывает в ControlSet.Data->FrameRangeSet значение LocationFrameAttribute.FrameAttribute->FrameRangeSet
5037 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5039   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeLocationControl( Object, LocationFrameAttribute.GetAsLocationDouble(FrameIdx), RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5046 Возвращает ControlSet
```

<a id="sym-210577"></a>

## UAnimGenControls::MakeRotationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5049 · function

```
FAnimGenControlSet UAnimGenControls::MakeRotationControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & RotationFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5049–5079

```
5051 Если (!RotationFrameAttribute.IsValid() || !RelativeTransformFrameAttribute.IsValid())
5053   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeRotationControlSet: Invalid FrameAttribute.")
5054   Возвращает FAnimGenControlSet()
5057 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RotationFrameAttribute, RelativeTransformFrameAttribute))
5059   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeRotationControlSet: RotationFrameAttribute Tag and RelativeTransformFrameAttribute Tag must be equal.")
5060   Возвращает FAnimGenControlSet()
5063 Объявляет — const int32 FrameNum = RotationFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5065 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5066 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5067 Записывает в ControlSet.Data->FrameRangeSet значение RotationFrameAttribute.FrameAttribute->FrameRangeSet
5069 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5071   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeRotationControlFromQuat( Object, RotationFrameAttribute.GetAsRotationDouble(FrameIdx), RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx).GetRotation(), Tag)
5078 Возвращает ControlSet
```

<a id="sym-210578"></a>

## UAnimGenControls::MakeLinearVelocityControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5081 · function

```
FAnimGenControlSet UAnimGenControls::MakeLinearVelocityControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & LinearVelocityFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5081–5111

```
5083 Если (!LinearVelocityFrameAttribute.IsValid() || !RelativeTransformFrameAttribute.IsValid())
5085   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLinearVelocityControlSet: Invalid FrameAttribute.")
5086   Возвращает FAnimGenControlSet()
5089 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(LinearVelocityFrameAttribute, RelativeTransformFrameAttribute))
5091   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLinearVelocityControlSet: LinearVelocityFrameAttribute Tag and RelativeTransformFrameAttribute Tag must be equal.")
5092   Возвращает FAnimGenControlSet()
5095 Объявляет — const int32 FrameNum = LinearVelocityFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5097 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5098 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5099 Записывает в ControlSet.Data->FrameRangeSet значение LinearVelocityFrameAttribute.FrameAttribute->FrameRangeSet
5101 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5103   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeLinearVelocityControl( Object, LinearVelocityFrameAttribute.GetAsVelocityDouble(FrameIdx), RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5110 Возвращает ControlSet
```

<a id="sym-210579"></a>

## UAnimGenControls::MakeAngularVelocityControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5113 · function

```
FAnimGenControlSet UAnimGenControls::MakeAngularVelocityControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & AngularVelocityFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5113–5143

```
5115 Если (!AngularVelocityFrameAttribute.IsValid() || !RelativeTransformFrameAttribute.IsValid())
5117   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeAngularVelocityControlSet: Invalid FrameAttribute.")
5118   Возвращает FAnimGenControlSet()
5121 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(AngularVelocityFrameAttribute, RelativeTransformFrameAttribute))
5123   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeAngularVelocityControlSet: AngularVelocityFrameAttribute Tag and RelativeTransformFrameAttribute Tag must be equal.")
5124   Возвращает FAnimGenControlSet()
5127 Объявляет — const int32 FrameNum = AngularVelocityFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5129 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5130 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5131 Записывает в ControlSet.Data->FrameRangeSet значение AngularVelocityFrameAttribute.FrameAttribute->FrameRangeSet
5133 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5135   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeAngularVelocityControl( Object, FMath::RadiansToDegrees(AngularVelocityFrameAttribute.GetAsVelocityDouble(FrameIdx)), RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5142 Возвращает ControlSet
```

<a id="sym-210580"></a>

## UAnimGenControls::MakeDirectionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5145 · function

```
FAnimGenControlSet UAnimGenControls::MakeDirectionControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & DirectionFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5145–5175

```
5147 Если (!DirectionFrameAttribute.IsValid() || !RelativeTransformFrameAttribute.IsValid())
5149   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeDirectionControlSet: Invalid FrameAttribute.")
5150   Возвращает FAnimGenControlSet()
5153 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(DirectionFrameAttribute, RelativeTransformFrameAttribute))
5155   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeDirectionControlSet: DirectionFrameAttribute Tag and RelativeTransformFrameAttribute Tag must be equal.")
5156   Возвращает FAnimGenControlSet()
5159 Объявляет — const int32 FrameNum = DirectionFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5161 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5162 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5163 Записывает в ControlSet.Data->FrameRangeSet значение DirectionFrameAttribute.FrameAttribute->FrameRangeSet
5165 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5167   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeDirectionControl( Object, DirectionFrameAttribute.GetAsDirectionDouble(FrameIdx), RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5174 Возвращает ControlSet
```

<a id="sym-210581"></a>

## UAnimGenControls::MakeTimeControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5177 · function

```
FAnimGenControlSet UAnimGenControls::MakeTimeControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & TimeFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTimeFrameAttribute,const FName Tag)
```

AST · строки 5177–5207

```
5179 Если (!TimeFrameAttribute.IsValid() || !RelativeTimeFrameAttribute.IsValid())
5181   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTimeControlSet: Invalid FrameAttribute.")
5182   Возвращает FAnimGenControlSet()
5185 Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(TimeFrameAttribute, RelativeTimeFrameAttribute))
5187   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTimeControlSet: TimeFrameAttribute Tag and RelativeTimeFrameAttribute Tag must be equal.")
5188   Возвращает FAnimGenControlSet()
5191 Объявляет — const int32 FrameNum = TimeFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5193 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5194 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5195 Записывает в ControlSet.Data->FrameRangeSet значение TimeFrameAttribute.FrameAttribute->FrameRangeSet
5197 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5199   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeTimeControl( Object, TimeFrameAttribute.GetAsFloat(FrameIdx), RelativeTimeFrameAttribute.GetAsFloat(FrameIdx), Tag)
5206 Возвращает ControlSet
```

<a id="sym-210582"></a>

## UAnimGenControls::MakeExclusiveDiscreteControlSetFromConstant

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5209 · function

```
FAnimGenControlSet UAnimGenControls::MakeExclusiveDiscreteControlSetFromConstant(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetTag,const int32 DiscreteIndex,const int32 Size,const FName Tag)
```

AST · строки 5209–5229

```
5211 Если (!ControlSetTag.IsValid())
5213   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeExclusiveDiscreteControlSetFromConstant: Invalid ControlSetTag.")
5214   Возвращает FAnimGenControlSet()
5217 Объявляет — const int32 FrameNum = ControlSetTag.FrameRangeSet->GetTotalFrameNum();
5219 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5220 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5221 Записывает в ControlSet.Data->FrameRangeSet значение *ControlSetTag.FrameRangeSet
5223 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5225   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeExclusiveDiscreteControl(Object, DiscreteIndex, Tag)
5228 Возвращает ControlSet
```

<a id="sym-210583"></a>

## UAnimGenControls::MakeTrajectoryControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5231 · function

```
FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & DirectionFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

Возвращает результат MakeTrajectoryControlSetFromArrayViews с аргументами Object, LocationFrameAttributes, DirectionFrameAttributes, RelativeTransformFrameAttribute, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5231–5234

```
5233 Возвращает MakeTrajectoryControlSetFromArrayViews(Object, LocationFrameAttributes, DirectionFrameAttributes, RelativeTransformFrameAttribute, Tag)
```

<a id="sym-210584"></a>

## UAnimGenControls::MakeTrajectoryControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5236 · function

```
FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const TArrayView<const FAnimDatabaseFrameAttribute> DirectionFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5236–5302

```
5238 Если (!RelativeTransformFrameAttribute.IsValid())
5240   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTrajectoryControlSetFromArrayViews: Invalid Frame Attribute.")
5241   Возвращает FAnimGenControlSet()
5244 Если (LocationFrameAttributes.Num() != DirectionFrameAttributes.Num())
5246   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTrajectoryControlSetFromArrayViews: Number of Location FrameAttributes and Direction FrameAttributes don't match: {LocationNum} and {DirectionNum}.", LocationFrameAttributes.Num(), DirectionFrameAttributes.Num())
5247   Возвращает FAnimGenControlSet()
5250 Если (LocationFrameAttributes.Num() == 0 || DirectionFrameAttributes.Num() == 0)
5252   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTrajectoryControlSetFromArrayViews: Empty FrameAttributes.")
5253   Возвращает FAnimGenControlSet()
5256 Объявляет — const int32 FrameAttributeNum = LocationFrameAttributes.Num();
5258 Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5260   Если (!LocationFrameAttributes[FrameAttributeIdx].IsValid() || !DirectionFrameAttributes[FrameAttributeIdx].IsValid())
5262     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTrajectoryControlSetFromArrayViews: Invalid Frame Attribute.")
5263     Возвращает FAnimGenControlSet()
5266   Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RelativeTransformFrameAttribute, LocationFrameAttributes[FrameAttributeIdx]) || !UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RelativeTransformFrameAttribute, DirectionFrameAttributes[FrameAttributeIdx]))
5269     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeTrajectoryControlSetFromArrayViews: All FrameAttribute Tags must be equal.")
5270     Возвращает FAnimGenControlSet()
5274 Объявляет — const int32 FrameNum = RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5276 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5277 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5278 Записывает в ControlSet.Data->FrameRangeSet значение RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet
5280 Объявляет — TArray<FVector, TInlineAllocator<32>> Locations;
5281 Объявляет — TArray<FVector, TInlineAllocator<32>> Directions;
5282 Вызывает Locations.SetNumUninitialized(FrameAttributeNum)
5283 Вызывает Directions.SetNumUninitialized(FrameAttributeNum)
5285 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5287   Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5289     Записывает в Locations[FrameAttributeIdx] значение LocationFrameAttributes[FrameAttributeIdx].GetAsLocationDouble(FrameIdx)
5290     Записывает в Directions[FrameAttributeIdx] значение DirectionFrameAttributes[FrameAttributeIdx].GetAsDirectionDouble(FrameIdx)
5293   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeTrajectoryControlFromArrayViews( Object, Locations, Directions, RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5301 Возвращает ControlSet
```

<a id="sym-210585"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5304 · function

```
FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

Возвращает результат MakeLocationTrajectoryControlSetFromArrayView с аргументами Object, LocationFrameAttributes, RelativeTransformFrameAttribute, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5304–5307

```
5306 Возвращает MakeLocationTrajectoryControlSetFromArrayView(Object, LocationFrameAttributes, RelativeTransformFrameAttribute, Tag)
```

<a id="sym-210586"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSetFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5309 · function

```
FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSetFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5309–5366

```
5311 Если (!RelativeTransformFrameAttribute.IsValid())
5313   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationTrajectoryControlSetFromArrayView: Invalid Frame Attribute.")
5314   Возвращает FAnimGenControlSet()
5317 Если (LocationFrameAttributes.Num() == 0)
5319   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationTrajectoryControlSetFromArrayView: Empty FrameAttributes.")
5320   Возвращает FAnimGenControlSet()
5323 Объявляет — const int32 FrameAttributeNum = LocationFrameAttributes.Num();
5325 Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5327   Если (!LocationFrameAttributes[FrameAttributeIdx].IsValid())
5329     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationTrajectoryControlSetFromArrayView: Invalid Frame Attribute.")
5330     Возвращает FAnimGenControlSet()
5333   Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RelativeTransformFrameAttribute, LocationFrameAttributes[FrameAttributeIdx]))
5335     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeLocationTrajectoryControlSetFromArrayView: All FrameAttribute Tags must be equal.")
5336     Возвращает FAnimGenControlSet()
5340 Объявляет — const int32 FrameNum = RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5342 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5343 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5344 Записывает в ControlSet.Data->FrameRangeSet значение RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet
5346 Объявляет — TArray<FVector, TInlineAllocator<32>> Locations;
5347 Объявляет — TArray<FVector, TInlineAllocator<32>> Directions;
5348 Вызывает Locations.SetNumUninitialized(FrameAttributeNum)
5349 Вызывает Directions.SetNumUninitialized(FrameAttributeNum)
5351 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5353   Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5355     Записывает в Locations[FrameAttributeIdx] значение LocationFrameAttributes[FrameAttributeIdx].GetAsLocationDouble(FrameIdx)
5358   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeLocationTrajectoryControlFromArrayViews( Object, Locations, RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5365 Возвращает ControlSet
```

<a id="sym-210587"></a>

## UAnimGenControls::MakePoseControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5368 · function

```
FAnimGenControlSet UAnimGenControls::MakePoseControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & LinearVelocityFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

Возвращает результат MakePoseControlSetFromArrayViews с аргументами Object, LocationFrameAttributes, LinearVelocityFrameAttributes, RelativeTransformFrameAttribute, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5368–5371

```
5370 Возвращает MakePoseControlSetFromArrayViews(Object, LocationFrameAttributes, LinearVelocityFrameAttributes, RelativeTransformFrameAttribute, Tag)
```

<a id="sym-210588"></a>

## UAnimGenControls::MakePoseControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5373 · function

```
FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const TArrayView<const FAnimDatabaseFrameAttribute> LinearVelocityFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag)
```

AST · строки 5373–5439

```
5375 Если (!RelativeTransformFrameAttribute.IsValid())
5377   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakePoseControlSetFromArrayViews: Invalid Frame Attribute.")
5378   Возвращает FAnimGenControlSet()
5381 Если (LocationFrameAttributes.Num() != LinearVelocityFrameAttributes.Num())
5383   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakePoseControlSetFromArrayViews: Number of Location FrameAttributes and LinearVelocity FrameAttributes don't match: {LocationNum} and {DirectionNum}.", LocationFrameAttributes.Num(), LinearVelocityFrameAttributes.Num())
5384   Возвращает FAnimGenControlSet()
5387 Если (LocationFrameAttributes.Num() == 0 || LinearVelocityFrameAttributes.Num() == 0)
5389   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakePoseControlSetFromArrayViews: Empty FrameAttributes.")
5390   Возвращает FAnimGenControlSet()
5393 Объявляет — const int32 FrameAttributeNum = LocationFrameAttributes.Num();
5395 Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5397   Если (!LocationFrameAttributes[FrameAttributeIdx].IsValid() || !LinearVelocityFrameAttributes[FrameAttributeIdx].IsValid())
5399     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakePoseControlSetFromArrayViews: Invalid Frame Attribute.")
5400     Возвращает FAnimGenControlSet()
5403   Если (!UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RelativeTransformFrameAttribute, LocationFrameAttributes[FrameAttributeIdx]) || !UAnimDatabaseFrameAttributeLibrary::FrameAttributeFrameRangesEqual(RelativeTransformFrameAttribute, LinearVelocityFrameAttributes[FrameAttributeIdx]))
5406     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakePoseControlSetFromArrayViews: All FrameAttribute Tags must be equal.")
5407     Возвращает FAnimGenControlSet()
5411 Объявляет — const int32 FrameNum = RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5413 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5414 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5415 Записывает в ControlSet.Data->FrameRangeSet значение RelativeTransformFrameAttribute.FrameAttribute->FrameRangeSet
5417 Объявляет — TArray<FVector, TInlineAllocator<32>> Locations;
5418 Объявляет — TArray<FVector, TInlineAllocator<32>> LinearVelocities;
5419 Вызывает Locations.SetNumUninitialized(FrameAttributeNum)
5420 Вызывает LinearVelocities.SetNumUninitialized(FrameAttributeNum)
5422 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5424   Цикл — for (int32 FrameAttributeIdx = 0; FrameAttributeIdx < FrameAttributeNum; FrameAttributeIdx++)
5426     Записывает в Locations[FrameAttributeIdx] значение LocationFrameAttributes[FrameAttributeIdx].GetAsLocationDouble(FrameIdx)
5427     Записывает в LinearVelocities[FrameAttributeIdx] значение LinearVelocityFrameAttributes[FrameAttributeIdx].GetAsVelocityDouble(FrameIdx)
5430   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakePoseControlFromArrayViews( Object, Locations, LinearVelocities, RelativeTransformFrameAttribute.GetAsTransformDouble(FrameIdx), Tag)
5438 Возвращает ControlSet
```

<a id="sym-210589"></a>

## UAnimGenControls::MakeStructControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5441 · function

```
FAnimGenControlSet UAnimGenControls::MakeStructControlSet(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlSet> & Elements,const FName Tag)
```

AST · строки 5441–5488

```
5443 Объявляет — const int32 ElementNum = Elements.Num();
5445 Если (ElementNum == 0)
5447   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSet: Empty Element Map.")
5448   Возвращает FAnimGenControlSet()
5451 Объявляет — TArray<FName, TInlineAllocator<32>> Keys;
5452 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<32>> Values;
5453 Вызывает Elements.GetKeys(Keys)
5454 Вызывает Values.SetNum(Keys.Num())
5456 Перебор — for (const TPair<FName, FAnimGenControlSet>& Element : Elements)
5458   Если (!Element.Value.IsValid())
5460     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSet: Invalid Control Set.")
5461     Возвращает FAnimGenControlSet()
5464   Если (!UE::Learning::FrameRangeSet::Equal(Elements.begin()->Value.Data->FrameRangeSet, Element.Value.Data->FrameRangeSet))
5466     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSet: All Element Tags must be equal.")
5467     Возвращает FAnimGenControlSet()
5471 Объявляет — const int32 FrameNum = Elements.begin()->Value.Data->FrameRangeSet.GetTotalFrameNum();
5473 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5474 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5475 Записывает в ControlSet.Data->FrameRangeSet значение Elements.begin()->Value.Data->FrameRangeSet
5477 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5479   Цикл — for (int32 KeyIdx = 0; KeyIdx < Keys.Num(); KeyIdx++)
5481     Записывает в Values[KeyIdx] значение Elements[Keys[KeyIdx]].Data->Controls[FrameIdx]
5484   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeStructControlFromArrayViews(Object, Keys, Values, Tag)
5487 Возвращает ControlSet
```

<a id="sym-210590"></a>

## UAnimGenControls::MakeStructControlSetFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5490 · function

```
FAnimGenControlSet UAnimGenControls::MakeStructControlSetFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,TArray<FAnimGenControlSet> & Elements,const FName Tag)
```

Возвращает результат MakeStructControlSetFromArrayViews с аргументами Object, ElementNames, Elements, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5490–5493

```
5492 Возвращает MakeStructControlSetFromArrayViews(Object, ElementNames, Elements, Tag)
```

<a id="sym-210591"></a>

## UAnimGenControls::MakeStructControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5495 · function

```
FAnimGenControlSet UAnimGenControls::MakeStructControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,TArrayView<const FAnimGenControlSet> Elements,const FName Tag)
```

AST · строки 5495–5544

```
5497 Если (Elements.Num() == 0)
5499   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSetFromArrayViews: Empty Element Map.")
5500   Возвращает FAnimGenControlSet()
5503 Если (Elements.Num() != ElementNames.Num())
5505   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSetFromArrayViews: Element names and Element Counts don't match. Got {ElementNamesNum} and {ElementsNum}", ElementNames.Num(), Elements.Num())
5506   Возвращает FAnimGenControlSet()
5509 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<32>> Values;
5510 Вызывает Values.SetNum(Elements.Num())
5512 Перебор — for (const FAnimGenControlSet& Element : Elements)
5514   Если (!Element.IsValid())
5516     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSetFromArrayViews: Invalid Control Set.")
5517     Возвращает FAnimGenControlSet()
5520   Если (!UE::Learning::FrameRangeSet::Equal(Elements.begin()->Data->FrameRangeSet, Element.Data->FrameRangeSet))
5522     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeStructControlSetFromArrayViews: All Element Tags must be equal.")
5523     Возвращает FAnimGenControlSet()
5527 Объявляет — const int32 FrameNum = Elements.begin()->Data->FrameRangeSet.GetTotalFrameNum();
5529 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5530 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5531 Записывает в ControlSet.Data->FrameRangeSet значение Elements.begin()->Data->FrameRangeSet
5533 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5535   Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ElementIdx++)
5537     Записывает в Values[ElementIdx] значение Elements[ElementIdx].Data->Controls[FrameIdx]
5540   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeStructControlFromArrayViews(Object, ElementNames, Values, Tag)
5543 Возвращает ControlSet
```

<a id="sym-210592"></a>

## UAnimGenControls::MakeExclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5546 · function

```
FAnimGenControlSet UAnimGenControls::MakeExclusiveUnionControlSet(FAnimGenControlObject & Object,const FName ElementName,const FAnimGenControlSet & Element,const FName Tag)
```

AST · строки 5546–5566

```
5548 Если (!Element.IsValid())
5550   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeExclusiveUnionControlSet: Invalid Control Set.")
5551   Возвращает FAnimGenControlSet()
5554 Объявляет — const int32 FrameNum = Element.Data->FrameRangeSet.GetTotalFrameNum();
5556 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5557 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5558 Записывает в ControlSet.Data->FrameRangeSet значение Element.Data->FrameRangeSet
5560 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5562   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeExclusiveUnionControl(Object, ElementName, Element.Data->Controls[FrameIdx], Tag)
5565 Возвращает ControlSet
```

<a id="sym-210593"></a>

## UAnimGenControls::MakeEmptyInclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5568 · function

```
FAnimGenControlSet UAnimGenControls::MakeEmptyInclusiveUnionControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetTag,const FName Tag)
```

AST · строки 5568–5588

```
5570 Если (!ControlSetTag.IsValid())
5572   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeEmptyInclusiveUnionControlSet: Invalid Frame Ranges.")
5573   Возвращает FAnimGenControlSet()
5576 Объявляет — const int32 FrameNum = ControlSetTag.FrameRangeSet->GetTotalFrameNum();
5578 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5579 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5580 Записывает в ControlSet.Data->FrameRangeSet значение *ControlSetTag.FrameRangeSet
5582 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5584   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeInclusiveUnionControlFromArrayViews(Object, {}, {}, Tag)
5587 Возвращает ControlSet
```

<a id="sym-210594"></a>

## UAnimGenControls::MakeInclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5590 · function

```
FAnimGenControlSet UAnimGenControls::MakeInclusiveUnionControlSet(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlSet> & Elements,const FName Tag)
```

AST · строки 5590–5635

```
5592 Если (Elements.Num() == 0)
5594   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeInclusiveUnionControlSet: Empty Element Map. Use MakeEmptyInclusiveUnionControlSet instead.")
5595   Возвращает FAnimGenControlSet()
5598 Объявляет — TArray<FName, TInlineAllocator<32>> Keys;
5599 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<32>> Values;
5600 Вызывает Elements.GetKeys(Keys)
5601 Вызывает Values.SetNum(Keys.Num())
5603 Перебор — for (const TPair<FName, FAnimGenControlSet>& Element : Elements)
5605   Если (!Element.Value.IsValid())
5607     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeInclusiveUnionControlSet: Invalid Control Set.")
5608     Возвращает FAnimGenControlSet()
5611   Если (!UE::Learning::FrameRangeSet::Equal(Elements.begin()->Value.Data->FrameRangeSet, Element.Value.Data->FrameRangeSet))
5613     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeInclusiveUnionControlSet: All Element Tags must be equal.")
5614     Возвращает FAnimGenControlSet()
5618 Объявляет — const int32 FrameNum = Elements.begin()->Value.Data->FrameRangeSet.GetTotalFrameNum();
5620 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5621 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5622 Записывает в ControlSet.Data->FrameRangeSet значение Elements.begin()->Value.Data->FrameRangeSet
5624 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5626   Цикл — for (int32 KeyIdx = 0; KeyIdx < Keys.Num(); KeyIdx++)
5628     Записывает в Values[KeyIdx] значение Elements[Keys[KeyIdx]].Data->Controls[FrameIdx]
5631   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeInclusiveUnionControlFromArrayViews(Object, Keys, Values, Tag)
5634 Возвращает ControlSet
```

<a id="sym-210595"></a>

## UAnimGenControls::MakeOptionalNullControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5637 · function

```
FAnimGenControlSet UAnimGenControls::MakeOptionalNullControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetTag,const FName Tag)
```

AST · строки 5637–5657

```
5639 Если (!ControlSetTag.IsValid())
5641   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalNullControlSet: Invalid Frame Ranges.")
5642   Возвращает FAnimGenControlSet()
5645 Объявляет — const int32 FrameNum = ControlSetTag.FrameRangeSet->GetTotalFrameNum();
5647 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5648 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5649 Записывает в ControlSet.Data->FrameRangeSet значение *ControlSetTag.FrameRangeSet
5651 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5653   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeOptionalNullControl(Object, Tag)
5656 Возвращает ControlSet
```

<a id="sym-210596"></a>

## UAnimGenControls::MakeOptionalValidControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5659 · function

```
FAnimGenControlSet UAnimGenControls::MakeOptionalValidControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & InControlSet,const FName Tag)
```

AST · строки 5659–5679

```
5661 Если (!InControlSet.IsValid())
5663   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalValidControlSet: Invalid Control Set.")
5664   Возвращает FAnimGenControlSet()
5667 Объявляет — const int32 FrameNum = InControlSet.Data->FrameRangeSet.GetTotalFrameNum();
5669 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5670 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5671 Записывает в ControlSet.Data->FrameRangeSet значение InControlSet.Data->FrameRangeSet
5673 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5675   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeOptionalValidControl(Object, InControlSet.Data->Controls[FrameIdx], Tag)
5678 Возвращает ControlSet
```

<a id="sym-210597"></a>

## UAnimGenControls::MakeOptionalControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5681 · function

```
FAnimGenControlSet UAnimGenControls::MakeOptionalControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & InControlSet,const FAnimDatabaseFrameAttribute & ValidFrameAttribute,const FName Tag)
```

AST · строки 5681–5726

```
5683 Если (!InControlSet.IsValid())
5685   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalControlSet: Invalid Control Set.")
5686   Возвращает FAnimGenControlSet()
5689 Если (!ValidFrameAttribute.IsValid())
5691   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalControlSet: Invalid Frame Attribute.")
5692   Возвращает FAnimGenControlSet()
5695 Объявляет — const int32 FrameNum = InControlSet.Data->FrameRangeSet.GetTotalFrameNum();
5697 Если (!UE::Learning::FrameRangeSet::Equal(InControlSet.Data->FrameRangeSet, ValidFrameAttribute.FrameAttribute->FrameRangeSet))
5699   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalControlSet: Control Set and ValidFrameAttribute Tags must be equal.")
5700   Возвращает FAnimGenControlSet()
5703 Если (ValidFrameAttribute.Type != EAnimDatabaseAttributeType::Bool)
5705   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeOptionalControlSet: ValidFrameAttribute must be of Bool type.")
5706   Возвращает FAnimGenControlSet()
5709 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5710 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5711 Записывает в ControlSet.Data->FrameRangeSet значение InControlSet.Data->FrameRangeSet
5713 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5715   Если (ValidFrameAttribute.GetAsBool(FrameIdx))
5717     Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeOptionalValidControl(Object, InControlSet.Data->Controls[FrameIdx], Tag)
5719   Иначе
5721     Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeOptionalNullControl(Object, Tag)
5725 Возвращает ControlSet
```

<a id="sym-210598"></a>

## UAnimGenControls::MakeEnumControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5728 · function

```
FAnimGenControlSet UAnimGenControls::MakeEnumControlSet(FAnimGenControlObject & Object,const UEnum * Enum,const uint8 EnumValue,const FAnimDatabaseFrameRanges & ControlSetTag,const FName Tag)
```

AST · строки 5728–5748

```
5730 Если (!ControlSetTag.IsValid())
5732   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeEnumControlSet: Invalid Frame Ranges.")
5733   Возвращает FAnimGenControlSet()
5736 Объявляет — const int32 FrameNum = ControlSetTag.FrameRangeSet->GetTotalFrameNum();
5738 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5739 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5740 Записывает в ControlSet.Data->FrameRangeSet значение *ControlSetTag.FrameRangeSet
5742 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5744   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeEnumControl(Object, Enum, EnumValue, Tag)
5747 Возвращает ControlSet
```

<a id="sym-210599"></a>

## UAnimGenControls::MakeEventControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5750 · function

```
FAnimGenControlSet UAnimGenControls::MakeEventControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & EventFrameAttribute,const FName Tag)
```

AST · строки 5750–5774

```
5752 Если (!EventFrameAttribute.IsValid())
5754   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeEventControlSet: Invalid Frame Attribute.")
5755   Возвращает FAnimGenControlSet()
5758 Объявляет — const int32 FrameNum = EventFrameAttribute.FrameAttribute->FrameRangeSet.GetTotalFrameNum();
5760 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5761 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5762 Записывает в ControlSet.Data->FrameRangeSet значение EventFrameAttribute.FrameAttribute->FrameRangeSet
5764 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5766   Объявляет — bool bTimeUntilEventKnown = false;
5767   Объявляет — float TimeUntilEvent = UE_MAX_FLT;
5768   Вызывает EventFrameAttribute.GetAsEvent(bTimeUntilEventKnown, TimeUntilEvent, FrameIdx)
5770   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeEventControl(Object, bTimeUntilEventKnown, TimeUntilEvent, Tag)
5773 Возвращает ControlSet
```

<a id="sym-210600"></a>

## UAnimGenControls::MakeSetControlSetFromArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5776 · function

```
FAnimGenControlSet UAnimGenControls::MakeSetControlSetFromArray(FAnimGenControlObject & Object,const TArray<FAnimGenControlSet> & Elements,const TArray<FAnimDatabaseFrameAttribute> & ElementMasks,const FName Tag)
```

Возвращает результат MakeSetControlSetFromArrayView с аргументами Object, Elements, ElementMasks, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5776–5779

```
5778 Возвращает MakeSetControlSetFromArrayView(Object, Elements, ElementMasks, Tag)
```

<a id="sym-210601"></a>

## UAnimGenControls::MakeSetControlSetFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5781 · function

```
FAnimGenControlSet UAnimGenControls::MakeSetControlSetFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlSet> Elements,const TArrayView<const FAnimDatabaseFrameAttribute> ElementMasks,const FName Tag)
```

AST · строки 5781–5858

```
5783 Если (Elements.Num() == 0)
5785   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: Empty Set.")
5786   Возвращает FAnimGenControlSet()
5789 Объявляет — TArray<FAnimGenControlObjectElement, TInlineAllocator<32>> SetControls;
5790 Вызывает SetControls.Reserve(Elements.Num())
5792 Объявляет — const int32 ElementNum = Elements.Num();
5794 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
5796   Если (!Elements[ElementIdx].IsValid())
5798     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: Invalid Control Set.")
5799     Возвращает FAnimGenControlSet()
5802   Если (!UE::Learning::FrameRangeSet::Equal(Elements.begin()->Data->FrameRangeSet, Elements[ElementIdx].Data->FrameRangeSet))
5804     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: All Element Tags must be equal.")
5805     Возвращает FAnimGenControlSet()
5808   Если (ElementIdx < ElementMasks.Num())
5810     Если (!ElementMasks[ElementIdx].IsValid())
5812       Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: Invalid Frame Attribute.")
5813       Возвращает FAnimGenControlSet()
5816     Если (ElementMasks[ElementIdx].Type != EAnimDatabaseAttributeType::Bool)
5818       Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: Element Masks FrameAttributes must be of Bool type.")
5819       Возвращает FAnimGenControlSet()
5822     Если (!UE::Learning::FrameRangeSet::Equal(Elements.begin()->Data->FrameRangeSet, ElementMasks[ElementIdx].FrameAttribute->FrameRangeSet))
5824       Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeSetControlSetFromArrayView: All Element Tags must be equal.")
5825       Возвращает FAnimGenControlSet()
5830 Объявляет — const int32 FrameNum = Elements.begin()->Data->FrameRangeSet.GetTotalFrameNum();
5832 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5833 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5834 Записывает в ControlSet.Data->FrameRangeSet значение Elements.begin()->Data->FrameRangeSet
5836 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5838   Вызывает SetControls.Reset()
5839   Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ElementIdx++)
5841     Если (ElementIdx < ElementMasks.Num())
5843       Если (ElementMasks[ElementIdx].GetAsBool(FrameIdx))
5845         Вызывает SetControls.Add(Elements[ElementIdx].Data->Controls[FrameIdx])
5848     Иначе
5850       Вызывает SetControls.Add(Elements[ElementIdx].Data->Controls[FrameIdx])
5854   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeSetControlFromArrayView(Object, SetControls, Tag)
5857 Возвращает ControlSet
```

<a id="sym-210602"></a>

## UAnimGenControls::MakeEncodingControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5860 · function

```
FAnimGenControlSet UAnimGenControls::MakeEncodingControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & Element,const FName Tag)
```

AST · строки 5860–5880

```
5862 Если (!Element.IsValid())
5864   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeEncodingControlSet: Invalid Control Set.")
5865   Возвращает FAnimGenControlSet()
5868 Объявляет — const int32 FrameNum = Element.Data->FrameRangeSet.GetTotalFrameNum();
5870 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5871 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5872 Записывает в ControlSet.Data->FrameRangeSet значение Element.Data->FrameRangeSet
5874 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5876   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeEncodingControl(Object,Element.Data->Controls[FrameIdx], Tag)
5879 Возвращает ControlSet
```

<a id="sym-210603"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5882 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameRanges> & ElementMap,const FName Tag)
```

AST · строки 5882–5892

```
5884 Объявляет — TArray<FName, TInlineAllocator<16>> ElementNames;
5885 Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<16>> ElementFrameRanges;
5886 Перебор — for (const TPair<FName, FAnimDatabaseFrameRanges>& Element : ElementMap)
5888   Вызывает ElementNames.Add(Element.Key)
5889   Вызывает ElementFrameRanges.Add(Element.Value)
5891 Возвращает MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews(Object, FrameRanges, ElementNames, ElementFrameRanges, Tag)
```

<a id="sym-210604"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5894 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameRanges> ElementFrameRanges,const FName Tag)
```

AST · строки 5894–5953

```
5896 Если (!FrameRanges.IsValid())
5898   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
5899   Возвращает FAnimGenControlSet()
5902 Объявляет — const int32 FrameNum = FrameRanges.FrameRangeSet->GetTotalFrameNum();
5904 Если (ElementNames.Num() != ElementFrameRanges.Num())
5906   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews: ElementNames and ElementFrameRanges must match in size.")
5907   Возвращает FAnimGenControlSet()
5910 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
5912   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews: Element Names contain duplicates.")
5913   Возвращает FAnimGenControlSet()
5916 Объявляет — const int32 ElementNum = ElementNames.Num();
5918 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
5920   Если (!ElementFrameRanges[ElementIdx].IsValid())
5922     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
5923     Возвращает FAnimGenControlSet()
5927 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
5928 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
5929 Записывает в ControlSet.Data->FrameRangeSet значение *FrameRanges.FrameRangeSet
5931 Объявляет — TArray<FAnimDatabaseFrameAttribute> ElementAttributes;
5932 Вызывает ElementAttributes.SetNum(ElementNum)
5933 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRangesArrayViews(ElementAttributes, ElementFrameRanges, FrameRanges)
5935 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
5936 Вызывает Names.Reserve(ElementNum)
5938 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
5940   Вызывает Names.Reset()
5941   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
5943     Если (ElementAttributes[ElementIdx].GetAsBool(FrameIdx))
5945       Вызывает Names.Add(ElementNames[ElementIdx])
5949   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeNamedInclusiveDiscreteControlFromArrayView(Object, Names, Tag)
5952 Возвращает ControlSet
```

<a id="sym-210605"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5955 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStates(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,TSubclassOf<UAnimNotifyState>> & AnimNotifyStateMap,const FName Tag)
```

AST · строки 5955–5965

```
5957 Объявляет — TArray<FName, TInlineAllocator<16>> ElementNames;
5958 Объявляет — TArray<TSubclassOf<UAnimNotifyState>, TInlineAllocator<16>> ElementAnimNotifyStates;
5959 Перебор — for (const TPair<FName, TSubclassOf<UAnimNotifyState>>& Element : AnimNotifyStateMap)
5961   Вызывает ElementNames.Add(Element.Key)
5962   Вызывает ElementAnimNotifyStates.Add(Element.Value)
5964 Возвращает MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(Object, Database, FrameRanges, ElementNames, ElementAnimNotifyStates, Tag)
```

<a id="sym-210606"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5967 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const TSubclassOf<UAnimNotifyState>> ElementAnimNotifyStates,const FName Tag)
```

AST · строки 5967–5976

```
5969 Объявляет — const int32 ElementNum = ElementAnimNotifyStates.Num();
5970 Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<16>> ElementFrameRanges;
5971 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
5973   Вызывает ElementFrameRanges.Add(UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromAnimNotifyState(Database, FrameRanges, ElementAnimNotifyStates[ElementIdx]))
5975 Возвращает MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews(Object, FrameRanges, ElementNames, ElementFrameRanges, Tag)
```

<a id="sym-210607"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5978 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameRanges> & ElementMap,const FName DefaultElementName,const FName Tag)
```

AST · строки 5978–5988

```
5980 Объявляет — TArray<FName, TInlineAllocator<16>> ElementNames;
5981 Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<16>> ElementFrameRanges;
5982 Перебор — for (const TPair<FName, FAnimDatabaseFrameRanges>& Element : ElementMap)
5984   Вызывает ElementNames.Add(Element.Key)
5985   Вызывает ElementFrameRanges.Add(Element.Value)
5987 Возвращает MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews(Object, FrameRanges, ElementNames, ElementFrameRanges, DefaultElementName, Tag)
```

<a id="sym-210608"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 5990 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameRanges> ElementFrameRanges,const FName DefaultElementName,const FName Tag)
```

AST · строки 5990–6049

```
5992 Если (!FrameRanges.IsValid())
5994   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
5995   Возвращает FAnimGenControlSet()
5998 Объявляет — const int32 FrameNum = FrameRanges.FrameRangeSet->GetTotalFrameNum();
6000 Если (ElementNames.Num() != ElementFrameRanges.Num())
6002   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews: ElementNames and ElementFrameRanges must match in size.")
6003   Возвращает FAnimGenControlSet()
6006 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
6008   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews: Element Names contain duplicates.")
6009   Возвращает FAnimGenControlSet()
6012 Объявляет — const int32 ElementNum = ElementNames.Num();
6014 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
6016   Если (!ElementFrameRanges[ElementIdx].IsValid())
6018     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
6019     Возвращает FAnimGenControlSet()
6023 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
6024 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
6025 Записывает в ControlSet.Data->FrameRangeSet значение *FrameRanges.FrameRangeSet
6027 Объявляет — TArray<FAnimDatabaseFrameAttribute> ElementAttributes;
6028 Вызывает ElementAttributes.SetNum(ElementNum)
6029 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributesFromActiveRangesArrayViews(ElementAttributes, ElementFrameRanges, FrameRanges)
6031 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
6033   Объявляет — bool bElementFound = false;
6034   Объявляет — FName ElementName = NAME_None;
6035   Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
6037     Если (ElementAttributes[ElementIdx].GetAsBool(FrameIdx))
6039       Записывает в bElementFound значение true
6040       Записывает в ElementName значение ElementNames[ElementIdx]
6041       Выходит из ближайшего цикла или switch — break;
6045   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeNamedExclusiveDiscreteControl(Object, bElementFound ? ElementName : DefaultElementName, Tag)
6048 Возвращает ControlSet
```

<a id="sym-210609"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6051 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStates(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,TSubclassOf<UAnimNotifyState>> & AnimNotifyStateMap,const FName DefaultElementName,const FName Tag)
```

AST · строки 6051–6061

```
6053 Объявляет — TArray<FName, TInlineAllocator<16>> ElementNames;
6054 Объявляет — TArray<TSubclassOf<UAnimNotifyState>, TInlineAllocator<16>> ElementAnimNotifyStates;
6055 Перебор — for (const TPair<FName, TSubclassOf<UAnimNotifyState>>& Element : AnimNotifyStateMap)
6057   Вызывает ElementNames.Add(Element.Key)
6058   Вызывает ElementAnimNotifyStates.Add(Element.Value)
6060 Возвращает MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(Object, Database, FrameRanges, ElementNames, ElementAnimNotifyStates, DefaultElementName, Tag)
```

<a id="sym-210610"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6063 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const TSubclassOf<UAnimNotifyState>> ElementAnimNotifyStates,const FName DefaultElementName,const FName Tag)
```

AST · строки 6063–6072

```
6065 Объявляет — const int32 ElementNum = ElementAnimNotifyStates.Num();
6066 Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<16>> ElementFrameRanges;
6067 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
6069   Вызывает ElementFrameRanges.Add(UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromAnimNotifyState(Database, FrameRanges, ElementAnimNotifyStates[ElementIdx]))
6071 Возвращает MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews(Object, FrameRanges, ElementNames, ElementFrameRanges, DefaultElementName, Tag)
```

<a id="sym-210611"></a>

## UAnimGenControls::MakeNamedSparseControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6074 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedSparseControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameAttribute> & ElementMap,const FName Tag)
```

AST · строки 6074–6085

```
6076 Объявляет — TArray<FName, TInlineAllocator<16>> ElementNames;
6077 Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<16>> ElementAttributes;
6078 Перебор — for (const TPair<FName, FAnimDatabaseFrameAttribute>& Element : ElementMap)
6080   Вызывает ElementNames.Add(Element.Key)
6081   Вызывает ElementAttributes.Add(Element.Value)
6084 Возвращает MakeNamedSparseControlSetFromFrameRangesArrayViews(Object, FrameRanges, ElementNames, ElementAttributes, Tag)
```

<a id="sym-210612"></a>

## UAnimGenControls::MakeNamedSparseControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6087 · function

```
FAnimGenControlSet UAnimGenControls::MakeNamedSparseControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameAttribute> ElementFrameValues,const FName Tag)
```

AST · строки 6087–6172

```
6089 Если (!FrameRanges.IsValid())
6091   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedSparseControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
6092   Возвращает FAnimGenControlSet()
6095 Объявляет — const int32 FrameNum = FrameRanges.FrameRangeSet->GetTotalFrameNum();
6097 Если (ElementNames.Num() != ElementFrameValues.Num())
6099   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedSparseControlSetFromFrameRangesArrayViews: ElementNames and ElementFrameValues must match in size.")
6100   Возвращает FAnimGenControlSet()
6103 Если (UE::AnimGen::Control::Private::ContainsDuplicates(ElementNames))
6105   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedSparseControlSetFromFrameRangesArrayViews: Element Names contain duplicates.")
6106   Возвращает FAnimGenControlSet()
6109 Объявляет — const int32 ElementNum = ElementNames.Num();
6111 Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
6113   Если (!ElementFrameValues[ElementIdx].IsValid())
6115     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedSparseControlSetFromFrameRangesArrayViews: Invalid Frame Ranges.")
6116     Возвращает FAnimGenControlSet()
6119   Если (ElementFrameValues[ElementIdx].Type != EAnimDatabaseAttributeType::Float)
6121     Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeNamedSparseControlSetFromFrameRangesArrayViews: All attributes must be of type Float, got {Type}.", UAnimDatabaseFrameAttributeLibrary::AttributeTypeNameInternal(ElementFrameValues[ElementIdx].Type))
6123     Возвращает FAnimGenControlSet()
6127 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
6128 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
6129 Записывает в ControlSet.Data->FrameRangeSet значение *FrameRanges.FrameRangeSet
6131 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
6132 Объявляет — TArray<float, TInlineAllocator<32>> Values;
6133 Вызывает Names.Reserve(ElementNum)
6134 Вызывает Values.Reserve(ElementNum)
6136 Объявляет — const int32 EntryNum = FrameRanges.FrameRangeSet->GetEntryNum();
6138 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
6140   Объявляет — const int32 SequenceIdx = FrameRanges.FrameRangeSet->GetEntrySequence(EntryIdx);
6142   Объявляет — const int32 RangeNum = FrameRanges.FrameRangeSet->GetEntryRangeNum(EntryIdx);
6144   Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
6146     Объявляет — const int32 RangeStart = FrameRanges.FrameRangeSet->GetEntryRangeStart(EntryIdx, RangeIdx);
6147     Объявляет — const int32 RangeFrameNum = FrameRanges.FrameRangeSet->GetEntryRangeLength(EntryIdx, RangeIdx);
6148     Объявляет — const int32 RangeOffset = FrameRanges.FrameRangeSet->GetEntryRangeOffset(EntryIdx, RangeIdx);
6150     Цикл — for (int32 RangeFrameIdx = 0; RangeFrameIdx < RangeFrameNum; RangeFrameIdx++)
6152       Вызывает Names.Reset()
6153       Вызывает Values.Reset()
6154       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
6156         Объявляет — int32 ElementEntryIdx = INDEX_NONE, ElementRangeIdx = INDEX_NONE, ElementRangeFrame = INDEX_NONE;
6157         Если (ElementFrameValues[ElementIdx].FrameAttribute->FrameRangeSet.Find(ElementEntryIdx, ElementRangeIdx, ElementRangeFrame, SequenceIdx, RangeStart + RangeFrameIdx))
6159           Объявляет — const int32 ElementFrame = ElementFrameValues[ElementIdx].FrameAttribute->FrameRangeSet.GetEntryRangeOffset(ElementEntryIdx, ElementRangeIdx) + ElementRangeFrame;
6161           Вызывает Names.Add(ElementNames[ElementIdx])
6162           Вызывает Values.Add(ElementFrameValues[ElementIdx].GetAsFloat(ElementFrame))
6166       Записывает в ControlSet.Data->Controls[RangeOffset + RangeFrameIdx] значение MakeNamedSparseControlFromArrayView(Object, Names, Values, Tag)
6171 Возвращает ControlSet
```

<a id="sym-210613"></a>

## UAnimGenControls::MakeRootLinearVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6174 · function

```
FAnimGenControlSet UAnimGenControls::MakeRootLinearVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6174–6180

```
6176 Возвращает MakeLinearVelocityControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootLinearVelocityFrameAttribute(Database, FrameRanges), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210614"></a>

## UAnimGenControls::MakeRootAngularVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6182 · function

```
FAnimGenControlSet UAnimGenControls::MakeRootAngularVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6182–6188

```
6184 Возвращает MakeAngularVelocityControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootAngularVelocityFrameAttribute(Database, FrameRanges), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210615"></a>

## UAnimGenControls::MakeFutureRootLinearVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6190 · function

```
FAnimGenControlSet UAnimGenControls::MakeFutureRootLinearVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float FutureTime,const FName Tag)
```

AST · строки 6190–6196

```
6192 Возвращает MakeLinearVelocityControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootLinearVelocityFrameAttribute(Database, FrameRanges, FutureTime), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210616"></a>

## UAnimGenControls::MakeFutureRootDirectionControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6198 · function

```
FAnimGenControlSet UAnimGenControls::MakeFutureRootDirectionControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float FutureTime,const FVector ForwardVector,const FName Tag)
```

AST · строки 6198–6204

```
6200 Возвращает MakeDirectionControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionFrameAttribute(Database, FrameRanges, FutureTime, ForwardVector), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210617"></a>

## UAnimGenControls::MakeRootLocationAtRangeEndControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6206 · function

```
FAnimGenControlSet UAnimGenControls::MakeRootLocationAtRangeEndControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6206–6212

```
6208 Возвращает MakeLocationControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootLocationAtRangeEndFrameAttribute(Database, FrameRanges), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210618"></a>

## UAnimGenControls::MakeRootDirectionAtRangeEndControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6214 · function

```
FAnimGenControlSet UAnimGenControls::MakeRootDirectionAtRangeEndControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FVector ForwardVector,const FName Tag)
```

AST · строки 6214–6220

```
6216 Возвращает MakeDirectionControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeRootDirectionAtRangeEndFrameAttribute(Database, FrameRanges, ForwardVector), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210619"></a>

## UAnimGenControls::MakeTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6222 · function

```
FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum,const float FutureTime,const float PastTime,const FVector ForwardVector,const FName Tag)
```

AST · строки 6222–6233

```
6224 Объявляет — TArray<FAnimDatabaseFrameAttribute> TrajectoryLocations;
6225 Объявляет — TArray<FAnimDatabaseFrameAttribute> TrajectoryDirections;
6226 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeTrajectoryFrameAttribute(TrajectoryLocations, TrajectoryDirections, Database, FrameRanges, SampleNum, FutureTime, PastTime, ForwardVector)
6228 Возвращает MakeTrajectoryControlSet(Object, TrajectoryLocations, TrajectoryDirections, UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210620"></a>

## UAnimGenControls::MakeLookAtTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6235 · function

```
FAnimGenControlSet UAnimGenControls::MakeLookAtTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 LookAtBoneIndex,const int32 SampleNum,const float FutureTime,const float PastTime,const FVector LocalDirection,const float DirectionSmoothingAmount,const FName Tag)
```

AST · строки 6235–6246

```
6237 Объявляет — TArray<FAnimDatabaseFrameAttribute> TrajectoryLocations;
6238 Объявляет — TArray<FAnimDatabaseFrameAttribute> TrajectoryDirections;
6239 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeLookAtTrajectoryFrameAttribute(TrajectoryLocations, TrajectoryDirections, Database, FrameRanges, LookAtBoneIndex, SampleNum, FutureTime, PastTime, LocalDirection, DirectionSmoothingAmount)
6241 Возвращает MakeTrajectoryControlSet(Object, TrajectoryLocations, TrajectoryDirections, UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210621"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6248 · function

```
FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum,const float FutureTime,const float PastTime,const FName Tag)
```

AST · строки 6248–6257

```
6250 Объявляет — TArray<FAnimDatabaseFrameAttribute> TrajectoryLocations;
6251 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeLocationTrajectoryFrameAttribute(TrajectoryLocations, Database, FrameRanges, SampleNum, FutureTime, PastTime)
6253 Возвращает MakeLocationTrajectoryControlSet(Object, TrajectoryLocations, UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210622"></a>

## UAnimGenControls::MakeBoolControlSetFromConstant

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6259 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromConstant(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const bool bValue,const FName Tag)
```

AST · строки 6259–6279

```
6261 Если (!FrameRanges.IsValid())
6263   Вызывает UE_LOGFMT(LogAnimGen, Error, "MakeBoolControlSetFromConstant: Invalid Frame Ranges.")
6264   Возвращает FAnimGenControlSet()
6267 Объявляет — const int32 FrameNum = FrameRanges.FrameRangeSet->GetTotalFrameNum();
6269 Объявляет — FAnimGenControlSet ControlSet = MakeEmptyControlSet();
6270 Вызывает ControlSet.Data->Controls.SetNumUninitialized(FrameNum)
6271 Записывает в ControlSet.Data->FrameRangeSet значение *FrameRanges.FrameRangeSet
6273 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
6275   Записывает в ControlSet.Data->Controls[FrameIdx] значение MakeBoolControl(Object, bValue, Tag)
6278 Возвращает ControlSet
```

<a id="sym-210623"></a>

## UAnimGenControls::MakeBoolControlSetFromMirrored

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6281 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromMirrored(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6281–6284

```
6283 Возвращает MakeBoolControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromMirrored(Database, FrameRanges), Tag)
```

<a id="sym-210624"></a>

## UAnimGenControls::MakeBoolControlSetFromNotMirrored

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6286 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromNotMirrored(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6286–6289

```
6288 Возвращает MakeBoolControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromNotMirrored(Database, FrameRanges), Tag)
```

<a id="sym-210625"></a>

## UAnimGenControls::MakeBoolControlSetFromActiveRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6291 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromActiveRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & Active,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6291–6294

```
6293 Возвращает MakeBoolControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoolFrameAttributeFromActiveRanges(Active, FrameRanges), Tag)
```

<a id="sym-210626"></a>

## UAnimGenControls::MakeBoolControlSetFromAnimNotifyState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6296 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromAnimNotifyState(FAnimGenControlObject & Object,const UAnimDatabase * Database,const TSubclassOf<UAnimNotifyState> AnimNotifyState,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag)
```

AST · строки 6296–6299

```
6298 Возвращает MakeBoolControlSetFromActiveRanges(Object, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromAnimNotifyState(Database, FrameRanges, AnimNotifyState), FrameRanges, Tag)
```

<a id="sym-210627"></a>

## UAnimGenControls::MakeBoneGlobalLocationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6301 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FName Tag)
```

AST · строки 6301–6307

```
6303 Возвращает MakeLocationControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationFrameAttribute(Database, FrameRanges, BoneIndex), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210628"></a>

## UAnimGenControls::MakeBoneGlobalLocationControlSetFromName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6309 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationControlSetFromName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FName Tag)
```

AST · строки 6309–6312

```
6311 Возвращает MakeBoneGlobalLocationControlSet(Object, Database, FrameRanges, Database->FindBoneIndex(BoneName), Tag)
```

<a id="sym-210629"></a>

## UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6314 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames,const FName Tag)
```

AST · строки 6314–6320

```
6316 Возвращает MakeLocationControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalLocationAtNearestFramesFrameAttribute(Database, FrameRanges, BoneIndex, Frames), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210630"></a>

## UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabaseBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6322 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabaseBoneName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FAnimDatabaseFrames & Frames,const FName Tag)
```

AST · строки 6322–6325

```
6324 Возвращает MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabase(Object, Database, FrameRanges, Database->FindBoneIndex(BoneName), Frames, Tag)
```

<a id="sym-210631"></a>

## UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6327 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames,const FVector LocalDirection,const FName Tag)
```

AST · строки 6327–6333

```
6329 Возвращает MakeDirectionControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionAtNearestFramesFrameAttribute(Database, FrameRanges, BoneIndex, Frames, LocalDirection), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210632"></a>

## UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabaseBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6335 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabaseBoneName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FAnimDatabaseFrames & Frames,const FVector LocalDirection,const FName Tag)
```

AST · строки 6335–6338

```
6337 Возвращает MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabase(Object, Database, FrameRanges, Database->FindBoneIndex(BoneName), Frames, LocalDirection, Tag)
```

<a id="sym-210633"></a>

## UAnimGenControls::MakeBoneGlobalDirectionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6340 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FVector ForwardVector,const FName Tag)
```

AST · строки 6340–6346

```
6342 Возвращает MakeDirectionControlSet(Object, UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalDirectionFrameAttribute(Database, FrameRanges, BoneIndex, ForwardVector, 0.0f), UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210634"></a>

## UAnimGenControls::MakeBoneGlobalDirectionControlSetFromName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6348 · function

```
FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionControlSetFromName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FVector ForwardVector,const FName Tag)
```

AST · строки 6348–6351

```
6350 Возвращает MakeBoneGlobalDirectionControlSet(Object, Database, FrameRanges, Database->FindBoneIndex(BoneName), ForwardVector, Tag)
```

<a id="sym-210635"></a>

## UAnimGenControls::MakePoseControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6353 · function

```
FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const FName Tag)
```

Возвращает результат MakePoseControlSetFromDatabaseArrayView с аргументами Object, Database, FrameRanges, BoneIndices, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6353–6356

```
6355 Возвращает MakePoseControlSetFromDatabaseArrayView(Object, Database, FrameRanges, BoneIndices, Tag)
```

<a id="sym-210636"></a>

## UAnimGenControls::MakePoseControlSetFromDatabaseArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6358 · function

```
FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromDatabaseArrayView(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices,const FName Tag)
```

AST · строки 6358–6376

```
6360 Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<8>> BoneLocationAttributes;
6361 Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<8>> BoneVelocityAttributes;
6362 Вызывает BoneLocationAttributes.SetNum(BoneIndices.Num())
6363 Вызывает BoneVelocityAttributes.SetNum(BoneIndices.Num())
6364 Вызывает UAnimDatabaseFrameAttributeLibrary::MakeBoneGlobalFrameAttributesFromArrayViews( BoneLocationAttributes, {}, {}, BoneVelocityAttributes, {}, {}, Database, FrameRanges, BoneIndices, {}, {}, BoneIndices, {}, {})
6372 Возвращает MakePoseControlSetFromArrayViews(Object, BoneLocationAttributes, BoneVelocityAttributes, UAnimDatabaseFrameAttributeLibrary::MakeRootTransformFrameAttribute(Database, FrameRanges), Tag)
```

<a id="sym-210637"></a>

## UAnimGenControls::MakeTimeUntilNearestAnimNotifyControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6378 · function

```
FAnimGenControlSet UAnimGenControls::MakeTimeUntilNearestAnimNotifyControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,TSubclassOf<UAnimNotify> AnimNotifyClass,const FName Tag)
```

AST · строки 6378–6386

```
6380 Возвращает MakeTimeControlSet( Object, UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromNearestFrameSequenceTimes( FrameRanges, UAnimDatabaseFramesLibrary::MakeFramesFromAnimNotify(Database, FrameRanges, AnimNotifyClass), Database->GetFrameRate()), UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromSequenceTimes(FrameRanges, Database->GetFrameRate()), Tag)
```

<a id="sym-210638"></a>

## UAnimGenControls::DrawDebugLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6388 · function

```
bool UAnimGenControls::DrawDebugLocationControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FLinearColor DrawColor,const float DrawRadius,const float Thickness,const int32 SegmentNum,const FName Tag)
```

AST · строки 6388–6402

```
6390 Объявляет — FVector Location;
6391 Если (!GetLocationControl(Location, Object, Element, RelativeTransform, Tag))
6393   Возвращает false
6396 Объявляет — FDrawDebugLineStyle LineStyle;
6397 Записывает в LineStyle.Color значение DrawColor
6398 Записывает в LineStyle.Thickness значение Thickness
6400 Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere(Drawer, Location, FRotator::ZeroRotator, LineStyle, true, DrawRadius)
6401 Возвращает true
```

<a id="sym-210639"></a>

## UAnimGenControls::DrawDebugRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6404 · function

```
bool UAnimGenControls::DrawDebugRotationControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FVector DrawLocation,const float DrawRadius,const float Thickness,const FName Tag)
```

AST · строки 6404–6418

```
6406 Объявляет — FQuat Rotation;
6407 Если (!GetRotationControlAsQuat(Rotation, Object, Element, RelativeTransform.GetRotation(), Tag))
6409   Возвращает false
6412 Объявляет — FDrawDebugLineStyle LineStyle;
6413 Записывает в LineStyle.Color значение FLinearColor::White
6414 Записывает в LineStyle.Thickness значение Thickness
6416 Вызывает UDrawDebugLibrary::DrawDebugRotation(Drawer, DrawLocation, Rotation.Rotator(), LineStyle, true, DrawRadius)
6417 Возвращает true
```

<a id="sym-210640"></a>

## UAnimGenControls::DrawDebugLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6420 · function

```
bool UAnimGenControls::DrawDebugLinearVelocityControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FVector DrawLocation,const FLinearColor DrawColor,const float DrawVelocityScale,const float Thickness,const FName Tag)
```

AST · строки 6420–6434

```
6422 Объявляет — FVector LinearVelocity;
6423 Если (!GetLinearVelocityControl(LinearVelocity, Object, Element, RelativeTransform, Tag))
6425   Возвращает false
6428 Объявляет — FDrawDebugLineStyle LineStyle;
6429 Записывает в LineStyle.Color значение DrawColor
6430 Записывает в LineStyle.Thickness значение Thickness
6432 Вызывает UDrawDebugLibrary::DrawDebugLine(Drawer, DrawLocation, DrawLocation + DrawVelocityScale * LinearVelocity, LineStyle)
6433 Возвращает true
```

<a id="sym-210641"></a>

## UAnimGenControls::DrawDebugAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6436 · function

```
bool UAnimGenControls::DrawDebugAngularVelocityControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FVector DrawLocation,const FLinearColor DrawColor,const float DrawVelocityScale,const float Thickness,const FName Tag)
```

AST · строки 6436–6450

```
6438 Объявляет — FVector AngularVelocity;
6439 Если (!GetAngularVelocityControl(AngularVelocity, Object, Element, RelativeTransform, Tag))
6441   Возвращает false
6444 Объявляет — FDrawDebugLineStyle LineStyle;
6445 Записывает в LineStyle.Color значение DrawColor
6446 Записывает в LineStyle.Thickness значение Thickness
6448 Вызывает UDrawDebugLibrary::DrawDebugLine(Drawer, DrawLocation, DrawLocation + DrawVelocityScale * AngularVelocity, LineStyle)
6449 Возвращает true
```

<a id="sym-210642"></a>

## UAnimGenControls::DrawDebugDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6452 · function

```
bool UAnimGenControls::DrawDebugDirectionControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FVector DrawLocation,const FLinearColor DrawColor,const float DrawArrowLength,const float ArrowHeadScale,const float Thickness,const FName Tag)
```

AST · строки 6452–6466

```
6454 Объявляет — FVector Direction;
6455 Если (!GetDirectionControl(Direction, Object, Element, RelativeTransform, Tag))
6457   Возвращает false
6460 Объявляет — FDrawDebugLineStyle LineStyle;
6461 Записывает в LineStyle.Color значение DrawColor
6462 Записывает в LineStyle.Thickness значение Thickness
6464 Вызывает UDrawDebugLibrary::DrawDebugDirection(Drawer, DrawLocation, Direction, LineStyle, true, DrawArrowLength, ArrowHeadScale)
6465 Возвращает true
```

<a id="sym-210643"></a>

## UAnimGenControls::DrawDebugPoseControlFromPoseStateArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6468 · function

```
bool UAnimGenControls::DrawDebugPoseControlFromPoseStateArrayViews(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabasePoseState & PoseState,const TArrayView<const int32> BoneIndices,const FLinearColor DrawColor,const float DrawVelocityLineScale,const float Thickness,const FName Tag)
```

AST · строки 6468–6493

```
6470 Объявляет — const int32 BoneNum = BoneIndices.Num();
6472 Объявляет — const FTransform RelativeTransform = UAnimDatabasePoseStateLibrary::PoseStateRootTransform(PoseState);
6474 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
6475 Объявляет — TArray<FVector, TInlineAllocator<16>> LinearVelocities;
6476 Вызывает Locations.SetNumUninitialized(BoneNum)
6477 Вызывает LinearVelocities.SetNumUninitialized(BoneNum)
6478 Если (!GetPoseControlToArrayViews(Locations, LinearVelocities, Object, Element, RelativeTransform, Tag))
6480   Возвращает false
6483 Объявляет — FDrawDebugLineStyle LineStyle;
6484 Записывает в LineStyle.Color значение DrawColor
6485 Записывает в LineStyle.Thickness значение Thickness
6487 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
6489   Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere(Drawer, Locations[BoneIdx], FRotator::ZeroRotator, LineStyle, true, 10.0f)
6490   Вызывает UDrawDebugLibrary::DrawDebugLine(Drawer, Locations[BoneIdx], Locations[BoneIdx] + DrawVelocityLineScale * LinearVelocities[BoneIdx], LineStyle)
6492 Возвращает true
```

<a id="sym-210644"></a>

## UAnimGenControls::DrawDebugPoseControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6495 · function

```
bool UAnimGenControls::DrawDebugPoseControlFromPoseState(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabasePoseState & PoseState,const TArray<int32> & BoneIndices,const FLinearColor DrawColor,const float DrawVelocityLineScale,const float Thickness,const FName Tag)
```

Возвращает результат DrawDebugPoseControlFromPoseStateArrayViews с аргументами Drawer, Object, Element, PoseState, BoneIndices, DrawColor, DrawVelocityLineScale, Thickness, Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6495–6498

```
6497 Возвращает DrawDebugPoseControlFromPoseStateArrayViews(Drawer, Object, Element, PoseState, BoneIndices, DrawColor, DrawVelocityLineScale, Thickness, Tag)
```

<a id="sym-210645"></a>

## UAnimGenControls::DrawDebugTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6500 · function

```
bool UAnimGenControls::DrawDebugTrajectoryControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FLinearColor DrawColor,const float DrawArrowLength,const float PointRadius,const float ArrowHeadScale,const float Thickness,const int32 SegmentNum,const FName Tag)
```

AST · строки 6500–6531

```
6502 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
6503 Объявляет — TArray<FVector, TInlineAllocator<16>> Directions;
6505 Объявляет — int32 LocationNum = 0, DirectionNum = 0;
6506 Если (!GetTrajectoryControlNum(LocationNum, DirectionNum, Object, Element, Tag))
6508   Возвращает false
6511 Если (!ensure(LocationNum == DirectionNum))
6513   Возвращает false
6516 Вызывает Locations.SetNumUninitialized(LocationNum)
6517 Вызывает Directions.SetNumUninitialized(DirectionNum)
6518 Если (!GetTrajectoryControlToArrayViews(Locations, Directions, Object, Element, RelativeTransform, Tag))
6520   Возвращает false
6523 Объявляет — FDrawDebugLineStyle LineStyle;
6524 Записывает в LineStyle.Color значение DrawColor
6525 Записывает в LineStyle.Thickness значение Thickness
6527 Вызывает UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews( Drawer, Locations, Directions, FTransform::Identity, LineStyle, true, DrawArrowLength, PointRadius, ArrowHeadScale, SegmentNum)
6530 Возвращает true
```

<a id="sym-210646"></a>

## UAnimGenControls::DrawDebugLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6533 · function

```
bool UAnimGenControls::DrawDebugLocationTrajectoryControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform,const FLinearColor DrawColor,const float PointRadius,const float Thickness,const int32 SegmentNum,const FName Tag)
```

AST · строки 6533–6556

```
6535 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
6537 Объявляет — int32 LocationNum = 0;
6538 Если (!GetLocationTrajectoryControlNum(LocationNum, Object, Element, Tag))
6540   Возвращает false
6543 Вызывает Locations.SetNumUninitialized(LocationNum)
6544 Если (!GetLocationTrajectoryControlToArrayViews(Locations, Object, Element, RelativeTransform, Tag))
6546   Возвращает false
6549 Объявляет — FDrawDebugLineStyle LineStyle;
6550 Записывает в LineStyle.Color значение DrawColor
6551 Записывает в LineStyle.Thickness значение Thickness
6553 Вызывает UDrawDebugLibrary::DrawDebugLocationsArrayView(Drawer, Locations, LineStyle, true, PointRadius, SegmentNum)
6555 Возвращает true
```

<a id="sym-210647"></a>

## UAnimGenControls::DrawDebugNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6558 · function

```
bool UAnimGenControls::DrawDebugNamedExclusiveDiscreteControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale,const FLinearColor DrawColor,const float Thickness,const FName Tag)
```

AST · строки 6558–6583

```
6560 Объявляет — FName Name = NAME_None;
6561 Если (!GetNamedExclusiveDiscreteControl(Name, Object, Element, Tag))
6563   Возвращает false
6566 Объявляет — FDrawDebugStringSettings Settings;
6567 Записывает в Settings.Height значение Scale
6568 Записывает в Settings.bCenterHorizontally значение true
6569 Записывает в Settings.bCenterVertically значение true
6571 Объявляет — FDrawDebugLineStyle LineStyle;
6572 Записывает в LineStyle.Color значение DrawColor
6574 Объявляет — FString String = Name.ToString();
6576 Если (Label != NAME_None)
6578   Записывает в String значение Label.ToString() + String
6581 Вызывает UDrawDebugLibrary::DrawDebugString(Drawer, String, Location, Rotation, LineStyle, true, Settings)
6582 Возвращает true
```

<a id="sym-210648"></a>

## UAnimGenControls::DrawDebugNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6585 · function

```
bool UAnimGenControls::DrawDebugNamedInclusiveDiscreteControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale,const FLinearColor DrawColor,const float Thickness,const FName Tag)
```

AST · строки 6585–6624

```
6587 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
6588 Объявляет — int32 NameNum = 0;
6589 Если (!GetNamedInclusiveDiscreteControlNum(NameNum, Object, Element, Tag))
6591   Возвращает false
6594 Вызывает Names.Init(NAME_None, NameNum)
6595 Если (!GetNamedInclusiveDiscreteControlToArrayView(Names, Object, Element, Tag))
6597   Возвращает false
6599 Объявляет — FString String;
6600 Цикл — for (int32 NameIdx = 0; NameIdx < NameNum; NameIdx++)
6602   Записывает в String значение String.Append(Names[NameIdx].ToString())
6603   Если (NameIdx != NameNum - 1)
6605     Записывает в String значение String.Append(TEXT(" | "))
6609 Объявляет — FDrawDebugStringSettings Settings;
6610 Записывает в Settings.Height значение Scale
6611 Записывает в Settings.bCenterHorizontally значение true
6612 Записывает в Settings.bCenterVertically значение true
6614 Объявляет — FDrawDebugLineStyle LineStyle;
6615 Записывает в LineStyle.Color значение DrawColor
6617 Если (Label != NAME_None)
6619   Записывает в String значение Label.ToString() + String
6622 Вызывает UDrawDebugLibrary::DrawDebugString(Drawer, String, Location, Rotation, LineStyle, true, Settings)
6623 Возвращает true
```

<a id="sym-210649"></a>

## UAnimGenControls::DrawDebugNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenControl.cpp, строка 6626 · function

```
bool UAnimGenControls::DrawDebugNamedSparseControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale,const FLinearColor DrawColor,const float Thickness,const FName Tag)
```

AST · строки 6626–6667

```
6628 Объявляет — TArray<FName, TInlineAllocator<32>> Names;
6629 Объявляет — TArray<float, TInlineAllocator<32>> Values;
6630 Объявляет — int32 NameNum = 0;
6631 Если (!GetNamedSparseControlNum(NameNum, Object, Element, Tag))
6633   Возвращает false
6636 Вызывает Names.Init(NAME_None, NameNum)
6637 Вызывает Values.Init(0.0f, NameNum)
6638 Если (!GetNamedSparseControlToArrayView(Names, Values, Object, Element, Tag))
6640   Возвращает false
6642 Объявляет — FString String;
6643 Цикл — for (int32 NameIdx = 0; NameIdx < NameNum; NameIdx++)
6645   Записывает в String значение String.Append(FString::Printf(TEXT("%s: % 7.2f"), *Names[NameIdx].ToString(), Values[NameIdx]))
6646   Если (NameIdx != NameNum - 1)
6648     Записывает в String значение String.Append(TEXT(" | "))
6652 Объявляет — FDrawDebugStringSettings Settings;
6653 Записывает в Settings.Height значение Scale
6654 Записывает в Settings.bCenterHorizontally значение true
6655 Записывает в Settings.bCenterVertically значение true
6657 Объявляет — FDrawDebugLineStyle LineStyle;
6658 Записывает в LineStyle.Color значение DrawColor
6660 Если (Label != NAME_None)
6662   Записывает в String значение Label.ToString() + String
6665 Вызывает UDrawDebugLibrary::DrawDebugString(Drawer, String, Location, Rotation, LineStyle, true, Settings)
6666 Возвращает true
```

<a id="sym-210650"></a>

## UAnimGenControllerTrainingSettings::ForceRefresh

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 28 · function

```
void UAnimGenControllerTrainingSettings::ForceRefresh()
```

Выполняет присваивание bForceRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bForceRefresh значение true
```

<a id="sym-210651"></a>

## UAnimGenControllerTrainingSettings::LoadDatabaseAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 33 · function

```
void UAnimGenControllerTrainingSettings::LoadDatabaseAsync()
```

AST · строки 33–36

```
35 Вызывает Database.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda([this](const FSoftObjectPath&, UObject*) { ForceRefresh(); }))
```

<a id="sym-210652"></a>

## UAnimGenControllerTrainingSettings::LoadDatabaseAsync::__anon4d3ec2dc0102

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 35 · function

```
UAnimGenControllerTrainingSettings::LoadDatabaseAsync::__anon4d3ec2dc0102(const FSoftObjectPath&, UObject*)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Вызывает ForceRefresh()
```

<a id="sym-210653"></a>

## UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 38 · function

```
void UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync()
```

AST · строки 38–41

```
40 Вызывает AutoEncoder.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda([this](const FSoftObjectPath&, UObject*) { ForceRefresh(); }))
```

<a id="sym-210654"></a>

## UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync::__anon4d3ec2dc0202

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 40 · function

```
UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync::__anon4d3ec2dc0202(const FSoftObjectPath&, UObject*)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Вызывает ForceRefresh()
```

<a id="sym-210655"></a>

## UAnimGenControllerTrainingSettings::PostEditChangeProperty

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 43 · function

```
void UAnimGenControllerTrainingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & Event)
```

AST · строки 43–55

```
45 Если (Event.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, Database))
47   Вызывает ForceRefresh()
48   Вызывает LoadDatabaseAsync()
50 Иначе
50   Если (Event.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, AutoEncoder))
52     Вызывает ForceRefresh()
53     Вызывает LoadAutoEncoderAsync()
```

<a id="sym-210656"></a>

## UAnimGenControllerTrainingSettings::UpdateQueryEntries

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 57 · function

```
void UAnimGenControllerTrainingSettings::UpdateQueryEntries()
```

AST · строки 57–139

```
59 Если (Database && AutoEncoder)
61   Объявляет — const int32 ControlSetNum = ControlSets.Num();
63   Объявляет — int32 TotalRangeNum = 0;
64   Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
66     Вызывает check(ControlSets[ControlSetIdx].IsValid())
67     Обновляет TotalRangeNum операцией += с ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalRangeNum()
70   Вызывает QueryEntries.SetNum(TotalRangeNum)
71   Объявляет — int32 QueryEntryIdx = 0;
73   Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
75     Объявляет — const UE::Learning::FFrameRangeSet& FrameRangeSet = ControlSets[ControlSetIdx].Data->FrameRangeSet;
77     Объявляет — const int32 EntryNum = FrameRangeSet.GetEntryNum();
79     Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
81       Объявляет — const int32 EntrySequenceIdx = FrameRangeSet.GetEntrySequence(EntryIdx);
82       Объявляет — const UAnimSequence* AnimSequence = Database->GetAnimSequence(EntrySequenceIdx);
83       Объявляет — const bool bIsMirrored = Database->GetIsMirrored(EntrySequenceIdx);
85       Объявляет — const int32 RangeNum = FrameRangeSet.GetEntryRangeNum(EntryIdx);
87       Цикл — for (int32 EntryRangeIdx = 0; EntryRangeIdx < RangeNum; EntryRangeIdx++)
89         Объявляет — TSharedPtr<UE::AnimDatabase::Editor::FQueryEntry>& QueryEntry = QueryEntries[QueryEntryIdx];
90         Если (!QueryEntry.IsValid())
90           Записывает в QueryEntry значение MakeShared<UE::AnimDatabase::Editor::FQueryEntry>()
92         Объявляет — const int32 NewStartFrame = FrameRangeSet.GetEntryRangeStart(EntryIdx, EntryRangeIdx);
93         Объявляет — const int32 NewStopFrame = FrameRangeSet.GetEntryRangeStop(EntryIdx, EntryRangeIdx) - 1;
97         Если (QueryEntry->Sequence != AnimSequence || QueryEntry->StartFrame != NewStartFrame || QueryEntry->StopFrame != NewStopFrame || QueryEntry->bIsMirrored != bIsMirrored)
102           Записывает в QueryEntry->Sequence значение AnimSequence
103           Записывает в QueryEntry->StartFrame значение NewStartFrame
104           Записывает в QueryEntry->StopFrame значение NewStopFrame
105           Записывает в QueryEntry->bIsMirrored значение bIsMirrored
106           Записывает в QueryEntry->bIsSelected значение false
111         Объявляет — const uint32 HashData[6] = { (uint32)RangeIndentifierColorSeed, (uint32)ControlSetIdx, GetTypeHash(AnimSequence), (uint32)QueryEntry->StartFrame, (uint32)QueryEntry->StopFrame, (uint32)QueryEntry->bIsMirrored };
121         Объявляет — const uint32 ColorHash = CityHash32((const char*)HashData, sizeof(HashData));
122         Объявляет — const uint8 Hue = ColorHash & 0x000000FF;
123         Объявляет — const uint8 Saturation = ((ColorHash & 0x0000FF00) >> 8) % 25 + 230;
124         Объявляет — const uint8 Brightness = ((ColorHash & 0x00FF0000) >> 16) % 50 + 205;
126         Записывает в QueryEntry->Color значение FLinearColor::MakeFromHSV8(Hue, Saturation, Brightness)
128         Операция — QueryEntryIdx++
133   Вызывает check(QueryEntryIdx == QueryEntries.Num())
135 Иначе
137   Вызывает QueryEntries.Reset()
```

<a id="sym-210657"></a>

## UAnimGenControllerTrainingSettings::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 141 · function

```
bool UAnimGenControllerTrainingSettings::Update()
```

AST · строки 141–253

```
143 Если (const UAnimDatabase* DatabaseObject = Database.Get())
145   Объявляет — bool bControlSetsUpdateRequired = bForceRefresh;
146   Записывает в bForceRefresh значение false
150   Объявляет — const uint32 CurrentContentHash = DatabaseObject->GetContentHash();
151   Если (CurrentContentHash != DatabaseContentHash)
153     Записывает в DatabaseContentHash значение CurrentContentHash
154     Записывает в bControlSetsUpdateRequired значение true
159   Если (bControlSetsUpdateRequired)
163     Если (!FrameRanges)
165       Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(DatabaseObject)
167     Иначе
169       Объявляет — FScopedSlowTask SlowTaskRanges(0.0f, LOCTEXT("RebuildingTrainingRanges", "Rebuilding Training Frame Ranges"));
170       Вызывает SlowTaskRanges.MakeDialog()
172       Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(DatabaseObject, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(DatabaseObject), FrameRanges)
173       Если (!QueryRanges.IsValid())
173         Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeEmptyFrameRanges()
178     Если (Behavior)
180       Объявляет — FScopedSlowTask SlowTaskControls(0.0f, LOCTEXT("RebuildingControlSets", "Rebuilding Control Sets"));
181       Вызывает SlowTaskControls.MakeDialog()
183       Записывает в ControlSchema значение UAnimGenControls::MakeControlSchema()
184       Записывает в ControlObject значение UAnimGenControls::MakeControlObject()
185       Записывает в ControlSchemaElement значение FAnimGenControlSchemaElement()
186       Вызывает ControlSets.Empty()
187       Записывает в ControlSchemaElement значение Behavior->SpecifyControl(ControlSchema)
188       Если (ControlSchema.ObservationSchema->Schema.IsValid(ControlSchemaElement.SchemaElement))
190         Вызывает Behavior->MakeControlSets(ControlSets, ControlObject, DatabaseObject, QueryRanges)
191         Объявляет — const int32 ControlSetNum = ControlSets.Num();
192         Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
194           Если (!ControlSets[ControlSetIdx].IsValid())
196             Вызывает ControlSets.Empty()
197             Выходит из ближайшего цикла или switch — break;
201       Иначе
203         Вызывает ControlSets.Empty()
208       Если (DebugDrawer)
210         Объявляет — FScopedSlowTask SlowTaskDebugDraw(0.0f, LOCTEXT("ReinitializingDebugDrawData", "Reinitializing Debug Draw"));
211         Вызывает SlowTaskDebugDraw.MakeDialog()
213         Вызывает DebugDrawer->InitializeDrawDebug(DatabaseObject, QueryRanges)
216     Иначе
218       Вызывает ControlSets.Empty()
221     Вызывает UpdateQueryEntries()
226   Вызывает SelectedRanges.Reset()
228   Объявляет — const int32 QueryRangeNum = QueryEntries.Num();
230   Цикл — for (int32 QueryRangeIdx = 0; QueryRangeIdx < QueryRangeNum; QueryRangeIdx++)
232     Если (QueryEntries[QueryRangeIdx]->bIsSelected)
234       Вызывает SelectedRanges.Add(QueryRangeIdx)
238   Возвращает bControlSetsUpdateRequired
241 Если (Database.IsNull() && (DatabaseContentHash != 0 || bForceRefresh))
243   Записывает в bForceRefresh значение false
244   Записывает в DatabaseContentHash значение 0
245   Записывает в QueryRanges значение UAnimDatabaseFrameRangesLibrary::MakeEmptyFrameRanges()
246   Вызывает ControlSets.Reset()
247   Вызывает UpdateQueryEntries()
248   Вызывает SelectedRanges.Reset()
249   Возвращает true
252 Возвращает false
```

<a id="sym-210658"></a>

## UAnimGenController::UAnimGenController

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 257 · function

```
UAnimGenController::UAnimGenController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 257–263

```
259 Ветка препроцессора — #if WITH_EDITOR
260   Записывает в TrainingSettings значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UAnimGenControllerTrainingSettings>(this, TEXT("TrainingSettings"))
261   Записывает в ViewportSettings значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UAnimGenControllerViewportSettings>(this, TEXT("ViewportSettings"))
```

<a id="sym-210659"></a>

## UAnimGenController::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 265 · function

```
bool UAnimGenController::IsValid() const
```

AST · строки 265–277

```
267 Возвращает AutoEncoder && AutoEncoder->IsValid() && AutoEncoder->GetEncodingSize() == EncodedPoseMeans.Num() && ControlSchema.IsValid() && ControlSchema.IsElementValid(ControlSchemaElement) && ControlEncoderNetwork && ControlEncoderNetwork->GetUpdateNumber() > 0 && LOD0Network && LOD0Network->GetUpdateNumber() > 0 && LOD1Network && LOD1Network->GetUpdateNumber() > 0 && LOD2Network && LOD2Network->GetUpdateNumber() > 0
```

<a id="sym-210660"></a>

## UAnimGenController::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 279 · function

```
void UAnimGenController::Invalidate()
```

AST · строки 279–298

```
281 Записывает в AutoEncoder значение nullptr
282 Записывает в ControlEncoderNetwork значение nullptr
283 Записывает в LOD0Network значение nullptr
284 Записывает в LOD1Network значение nullptr
285 Записывает в LOD2Network значение nullptr
286 Записывает в FrameRate значение FFrameRate(60, 1)
287 Записывает в ControlVectorSize значение 0
288 Записывает в EncodedControlVectorSize значение 0
289 Записывает в ControlDistributionVectorSize значение 0
291 Ветка препроцессора — #if WITH_EDITOR
292   Записывает в TrainedFrameRangesContentHash значение 0
293   Записывает в TrainedAutoEncoderContentHash значение 0
294   Записывает в TrainedSchemaCompatibilityHash значение 0
295   Записывает в ControlEncoderSize значение 0
296   Записывает в DenoiserSize значение 0
```

<a id="sym-210661"></a>

## UAnimGenController::NormalizeEncodedPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 301 · function

```
void UAnimGenController::NormalizeEncodedPoseVectors(const TLearningArrayView<2,float> OutNormalizedEncodedPoseVectors,const TLearningArrayView<2,const float> InUnnormalizedEncodedPoseVectors) const
```

AST · строки 301–313

```
305 Объявляет — const int32 FrameNum = OutNormalizedEncodedPoseVectors.Num<0>();
306 Объявляет — const int32 DimNum = OutNormalizedEncodedPoseVectors.Num<1>();
307 Вызывает check(FrameNum == InUnnormalizedEncodedPoseVectors.Num<0>())
308 Вызывает check(DimNum == InUnnormalizedEncodedPoseVectors.Num<1>())
309 Вызывает check(DimNum == EncodedPoseMeans.Num())
311 Вызывает UE::Learning::Array::Copy(OutNormalizedEncodedPoseVectors, InUnnormalizedEncodedPoseVectors)
312 Вызывает UE::AnimDatabase::Math::NormalizeInplace(OutNormalizedEncodedPoseVectors, EncodedPoseMeans, EncodedPoseNormalizationScale)
```

<a id="sym-210662"></a>

## UAnimGenController::NormalizeEncodedPoseVectorsInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 315 · function

```
void UAnimGenController::NormalizeEncodedPoseVectorsInplace(const TLearningArrayView<2,float> InOutEncodedPoseVectors) const
```

AST · строки 315–322

```
317 Объявляет — const int32 FrameNum = InOutEncodedPoseVectors.Num<0>();
318 Объявляет — const int32 DimNum = InOutEncodedPoseVectors.Num<1>();
319 Вызывает check(DimNum == EncodedPoseMeans.Num())
321 Вызывает UE::AnimDatabase::Math::NormalizeInplace(InOutEncodedPoseVectors, EncodedPoseMeans, EncodedPoseNormalizationScale)
```

<a id="sym-210663"></a>

## UAnimGenController::DenormalizeEncodedPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 324 · function

```
void UAnimGenController::DenormalizeEncodedPoseVectors(const TLearningArrayView<2,float> OutUnnormalizedEncodedPoseVectors,const TLearningArrayView<2,const float> InNormalizedEncodedPoseVectors) const
```

AST · строки 324–336

```
328 Объявляет — const int32 FrameNum = OutUnnormalizedEncodedPoseVectors.Num<0>();
329 Объявляет — const int32 DimNum = OutUnnormalizedEncodedPoseVectors.Num<1>();
330 Вызывает check(FrameNum == InNormalizedEncodedPoseVectors.Num<0>())
331 Вызывает check(DimNum == InNormalizedEncodedPoseVectors.Num<1>())
332 Вызывает check(DimNum == EncodedPoseMeans.Num())
334 Вызывает UE::Learning::Array::Copy(OutUnnormalizedEncodedPoseVectors, InNormalizedEncodedPoseVectors)
335 Вызывает UE::AnimDatabase::Math::DenormalizeInplace(OutUnnormalizedEncodedPoseVectors, EncodedPoseMeans, EncodedPoseNormalizationScale)
```

<a id="sym-210664"></a>

## UAnimGenController::ClampNormalizedPoseVectorsInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 338 · function

```
void UAnimGenController::ClampNormalizedPoseVectorsInplace(const TLearningArrayView<2,float> InOutNormalizedEncodedPoseVectors) const
```

AST · строки 338–347

```
341 Объявляет — const int32 DimNum = InOutNormalizedEncodedPoseVectors.Num<1>();
342 Вызывает check(DimNum == EncodedPoseMeans.Num())
343 Вызывает check(DimNum == EncodedPoseMins.Num())
344 Вызывает check(DimNum == EncodedPoseMaxs.Num())
346 Вызывает UE::AnimDatabase::Math::ClampNormalizedInplace(InOutNormalizedEncodedPoseVectors, EncodedPoseMeans, EncodedPoseNormalizationScale, EncodedPoseMins, EncodedPoseMaxs)
```

<a id="sym-210665"></a>

## UAnimGenController::ScaleSamplingNoiseInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenController.cpp, строка 349 · function

```
void UAnimGenController::ScaleSamplingNoiseInplace(const TLearningArrayView<2,float> InOutSamplingNoise) const
```

AST · строки 349–355

```
351 Объявляет — const int32 DimNum = InOutSamplingNoise.Num<1>();
352 Вызывает check(DimNum == NormalizedPoseStds.Num())
354 Вызывает UE::AnimDatabase::Math::ScaleInplace(InOutSamplingNoise, NormalizedPoseStds)
```

<a id="sym-210666"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimGenLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimGen)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-210667"></a>

## FAnimNode_AnimGenController::Initialize_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimNode_AnimGenController.cpp, строка 33 · function

```
void FAnimNode_AnimGenController::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 33–43

```
35 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
37 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
39 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
41 Записывает в RandomState значение Seed
42 Записывает в RootMotionProvider значение UE::Anim::IAnimRootMotionProvider::Get()
```

<a id="sym-210668"></a>

## FAnimNode_AnimGenController::Update_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimNode_AnimGenController.cpp, строка 45 · function

```
void FAnimNode_AnimGenController::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 45–639

```
47 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Update_AnyThread)
51 Вызывает FAnimNode_Base::Update_AnyThread(Context)
53 Объявляет — const float DeltaTime = Context.GetDeltaTime();
55 Записывает в bPoseStateRequiresReset значение bPoseStateRequiresReset || (bResetOnBecomingRelevant && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter()))
59 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
61 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
65 Если (!Controller || !Controller->IsValid())
65   Записывает в ActiveController значение nullptr
65   Завершает вызов без значения
69 Если (Controller != ActiveController || PoseVectorSize != ActiveController->AutoEncoder->GetPoseVectorSize() || EncodedPoseVectorSize != ActiveController->AutoEncoder->GetEncodingSize() || ControlSchemaHash != UE::Learning::Observation::GetSchemaObjectsCompatibilityHash( ActiveController->ControlSchema.ObservationSchema->Schema, ActiveController->ControlSchemaElement.SchemaElement) || ControlVectorSize != ActiveController->ControlSchema.ObservationSchema->Schema.GetObservationVectorSize(ActiveController->ControlSchemaElement.SchemaElement) || EncodedControlVectorSize != ActiveController->ControlSchema.ObservationSchema->Schema.GetEncodedVectorSize(ActiveController->ControlSchemaElement.SchemaElement) || ControlDistributionVectorSize != ActiveController->ControlSchema.ObservationSchema->Schema.GetObservationDistributionVectorSize(ActiveController->ControlSchemaElement.SchemaElement))
81   Записывает в ActiveController значение Controller
85   Объявляет — const FAnimGenControlSchema& ControlSchema = ActiveController->ControlSchema;
86   Объявляет — const FAnimGenControlSchemaElement& ControlSchemaElement = ActiveController->ControlSchemaElement;
87   Вызывает check(ControlSchema.ObservationSchema.IsValid() && ControlSchema.ObservationSchema->Schema.IsValid(ControlSchemaElement.SchemaElement))
89   Записывает в ControlSchemaHash значение UE::Learning::Observation::GetSchemaObjectsCompatibilityHash(ControlSchema.ObservationSchema->Schema, ControlSchemaElement.SchemaElement)
90   Записывает в ControlVectorSize значение ControlSchema.ObservationSchema->Schema.GetObservationVectorSize(ControlSchemaElement.SchemaElement)
91   Записывает в EncodedControlVectorSize значение ControlSchema.ObservationSchema->Schema.GetEncodedVectorSize(ControlSchemaElement.SchemaElement)
92   Записывает в ControlDistributionVectorSize значение ControlSchema.ObservationSchema->Schema.GetObservationDistributionVectorSize(ControlSchemaElement.SchemaElement)
94   Вызывает ControlVector.SetNumUninitialized({ 1, ControlVectorSize })
95   Вызывает EncodedControlVector.SetNumUninitialized({ 1, EncodedControlVectorSize })
96   Вызывает UE::Learning::Array::Zero(ControlVector)
97   Вызывает UE::Learning::Array::Zero(EncodedControlVector)
101   Вызывает check(ActiveController->ControlEncoderNetwork)
102   Вызывает check(ActiveController->LOD0Network)
103   Вызывает check(ActiveController->LOD1Network)
104   Вызывает check(ActiveController->LOD2Network)
106   Записывает в ControlEncoderInference значение Controller->ControlEncoderNetwork->GetNetwork()->CreateInferenceObject(1)
107   Записывает в LOD0Inference значение Controller->LOD0Network->GetNetwork()->CreateInferenceObject(1)
108   Записывает в LOD1Inference значение Controller->LOD1Network->GetNetwork()->CreateInferenceObject(1)
109   Записывает в LOD2Inference значение Controller->LOD2Network->GetNetwork()->CreateInferenceObject(1)
111   Вызывает check(ActiveController->AutoEncoder)
112   Записывает в EncoderInference значение ActiveController->AutoEncoder->EncoderNetwork->GetNetwork()->CreateInferenceObject(1)
113   Записывает в DecoderInference значение ActiveController->AutoEncoder->DecoderNetwork->GetNetwork()->CreateInferenceObject(1)
117   Объявляет — const int32 RequiredBoneNum = ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices.Num();
119   Вызывает PrevPoseData.Resize(1, RequiredBoneNum, ActiveController->AutoEncoder->GetAttributeTypes(), ActiveController->AutoEncoder->GetAttributeNames())
120   Вызывает CurrPoseData.Resize(1, RequiredBoneNum, ActiveController->AutoEncoder->GetAttributeTypes(), ActiveController->AutoEncoder->GetAttributeNames())
121   Вызывает OutputPoseData.Resize(1, RequiredBoneNum, ActiveController->AutoEncoder->GetAttributeTypes(), ActiveController->AutoEncoder->GetAttributeNames())
123   Вызывает ActiveController->AutoEncoder->SetDefaultPoseData(PrevPoseData.View(), ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices)
124   Вызывает ActiveController->AutoEncoder->SetDefaultPoseData(CurrPoseData.View(), ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices)
125   Вызывает ActiveController->AutoEncoder->SetDefaultPoseData(OutputPoseData.View(), ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices)
129   Записывает в PoseVectorSize значение ActiveController->AutoEncoder->GetPoseVectorSize()
130   Записывает в EncodedPoseVectorSize значение ActiveController->AutoEncoder->GetEncodingSize()
132   Вызывает PoseVector.SetNumUninitialized({ 1, PoseVectorSize })
133   Вызывает UnnormalizedEncodedPoseVector.SetNumUninitialized({ 1, EncodedPoseVectorSize })
134   Вызывает EncodedPoseVector.SetNumUninitialized({ 1, EncodedPoseVectorSize })
135   Вызывает EncodedPoseVectorBlock.SetNumUninitialized({ 4, EncodedPoseVectorSize })
136   Вызывает DenoiserInputVector.SetNumUninitialized({ 1, EncodedPoseVectorSize * 5 + EncodedControlVectorSize })
137   Вызывает UE::Learning::Array::Zero(PoseVector)
138   Вызывает UE::Learning::Array::Zero(UnnormalizedEncodedPoseVector)
139   Вызывает UE::Learning::Array::Zero(EncodedPoseVector)
140   Вызывает UE::Learning::Array::Zero(EncodedPoseVectorBlock)
141   Вызывает UE::Learning::Array::Zero(DenoiserInputVector)
145   Записывает в bPoseStateRequiresReset значение true
148 Вызывает check(ActiveController && ActiveController->IsValid())
152 Объявляет — const FAnimGenControlSchema& ControlSchema = ActiveController->ControlSchema;
153 Объявляет — const FAnimGenControlSchemaElement& ControlSchemaElement = ActiveController->ControlSchemaElement;
154 Вызывает check(ControlSchema.IsValid() && ControlSchema.IsElementValid(ControlSchemaElement))
156 Если (!UAnimGenControls::ValidateControlObjectMatchesSchema( ControlSchema, ControlSchemaElement, ControlObject, ControlObjectElement))
162   Если (ControlObject.IsValid())
164     Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(ControlObject.ObservationObject->Lock);
166     Вызывает ControlObject.ObservationObject->Object.Reset()
169   Записывает в bPoseStateRequiresReset значение true
170   Записывает в bControlsValid значение false
171   Завершает вызов без значения
177 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(ControlObject.ObservationObject->Lock);
179 Если (ControlObject.IsValid() && ControlObject.IsElementValid(ControlObjectElement))
181   Вызывает UE::Learning::Observation::SetVectorFromObject( ControlVector[0], ControlSchema.ObservationSchema->Schema, ControlSchemaElement.SchemaElement, ControlObject.ObservationObject->Object, ControlObjectElement.ObjectElement)
188   Записывает в bControlsValid значение true
190 Иначе
192   Записывает в bPoseStateRequiresReset значение true
193   Записывает в bControlsValid значение false
194   Завершает вызов без значения
201 Объявляет — UE::AnimGen::FSpinLockScope ObjectLock(ControlObject.ObservationObject->Lock);
203 Вызывает ControlObject.ObservationObject->Object.Reset()
208 Вызывает UE::Learning::Observation::ClampToObservationDistributionMinMax( ControlVector[0], ActiveController->ControlVectorDistributionMins, ActiveController->ControlVectorDistributionMaxs, ControlSchema.ObservationSchema->Schema, ControlSchemaElement.SchemaElement)
217 Объявляет — UAnimGenAutoEncoder* AutoEncoder = ActiveController->AutoEncoder;
218 Вызывает check(AutoEncoder&& AutoEncoder->IsValid())
220 Если (bPoseStateRequiresReset)
224   Вызывает AutoEncoder->SetDefaultPoseData(PrevPoseData.View(), AutoEncoder->AutoEncodedRequiredBoneIndices)
225   Вызывает AutoEncoder->SetDefaultPoseData(CurrPoseData.View(), AutoEncoder->AutoEncodedRequiredBoneIndices)
229   Объявляет — const UE::PoseSearch::FPoseHistoryProvider* PoseHistoryProvider = Context.GetMessage<UE::PoseSearch::FPoseHistoryProvider>();
230   Объявляет — const UE::PoseSearch::IPoseHistory* PoseHistory = PoseHistoryProvider ? PoseHistoryProvider->GetPoseHistoryPtr() : nullptr;
232   Если (PoseHistory)
236     Объявляет — FTransform CurrRootTransform = FTransform::Identity;
238     Если (PoseHistory->GetTransformAtTime(0.0f, CurrRootTransform, Context.AnimInstanceProxy->GetSkeleton(), 0, UE::PoseSearch::WorldSpaceIndexType))
240       Записывает в CurrPoseData.RootData.RootLocations[0] значение CurrRootTransform.GetLocation()
241       Записывает в CurrPoseData.RootData.RootRotations[0] значение ((FQuat4f)CurrRootTransform.GetRotation()).GetNormalized()
242       Записывает в CurrPoseData.RootData.RootScales[0] значение (FVector3f)CurrRootTransform.GetScale3D()
244       Объявляет — FTransform PrevRootTransform = FTransform::Identity;
246       Если (DeltaTime > UE_SMALL_NUMBER && PoseHistory->GetTransformAtTime(-DeltaTime, PrevRootTransform, Context.AnimInstanceProxy->GetSkeleton(), 0, UE::PoseSearch::WorldSpaceIndexType))
249         Объявляет — const FVector3f RootLinearVelocity = (FVector3f)(CurrRootTransform.GetLocation() - PrevRootTransform.GetLocation()) / DeltaTime;
250         Объявляет — const FVector3f RootAngularVelocity = (FVector3f)(CurrRootTransform.GetRotation() * PrevRootTransform.GetRotation().Inverse()).GetShortestArcWith(FQuat::Identity).ToRotationVector() / DeltaTime;
251         Объявляет — const FVector3f RootScalarVelocity = UE::AnimDatabase::Math::VectorLogSafe(UE::AnimDatabase::Math::VectorDivMax((FVector3f)CurrRootTransform.GetScale3D(), (FVector3f)PrevRootTransform.GetScale3D())) / DeltaTime;
253         Записывает в PrevPoseData.RootData.RootLocations[0] значение PrevRootTransform.GetLocation()
254         Записывает в PrevPoseData.RootData.RootRotations[0] значение ((FQuat4f)PrevRootTransform.GetRotation()).GetNormalized()
255         Записывает в PrevPoseData.RootData.RootScales[0] значение (FVector3f)PrevRootTransform.GetScale3D()
257         Записывает в CurrPoseData.RootData.RootLinearVelocities[0] значение RootLinearVelocity
258         Записывает в CurrPoseData.RootData.RootAngularVelocities[0] значение RootAngularVelocity
259         Записывает в CurrPoseData.RootData.RootScalarVelocities[0] значение RootScalarVelocity
261         Записывает в PrevPoseData.RootData.RootLinearVelocities[0] значение RootLinearVelocity
262         Записывает в PrevPoseData.RootData.RootAngularVelocities[0] значение RootAngularVelocity
263         Записывает в PrevPoseData.RootData.RootScalarVelocities[0] значение RootScalarVelocity
265       Иначе
267         Записывает в PrevPoseData.RootData.RootLocations[0] значение CurrRootTransform.GetLocation()
268         Записывает в PrevPoseData.RootData.RootRotations[0] значение ((FQuat4f)CurrRootTransform.GetRotation()).GetNormalized()
269         Записывает в PrevPoseData.RootData.RootScales[0] значение (FVector3f)CurrRootTransform.GetScale3D()
272     Иначе
274       Объявляет — const FTransform ComponentRootTransform = Context.AnimInstanceProxy->GetComponentTransform();
276       Записывает в CurrPoseData.RootData.RootLocations[0] значение ComponentRootTransform.GetLocation()
277       Записывает в CurrPoseData.RootData.RootRotations[0] значение ((FQuat4f)ComponentRootTransform.GetRotation()).GetNormalized()
278       Записывает в CurrPoseData.RootData.RootScales[0] значение (FVector3f)ComponentRootTransform.GetScale3D()
280       Записывает в PrevPoseData.RootData.RootLocations[0] значение ComponentRootTransform.GetLocation()
281       Записывает в PrevPoseData.RootData.RootRotations[0] значение ((FQuat4f)ComponentRootTransform.GetRotation()).GetNormalized()
282       Записывает в PrevPoseData.RootData.RootScales[0] значение (FVector3f)ComponentRootTransform.GetScale3D()
287     Объявляет — const int32 RequiredBoneNum = AutoEncoder->AutoEncodedRequiredBoneIndices.Num();
289     Цикл — for (int32 RequiredBoneIdx = 0; RequiredBoneIdx < RequiredBoneNum; RequiredBoneIdx++)
291       Объявляет — const int32 AutoEncoderBoneIdx = AutoEncoder->AutoEncodedRequiredBoneIndices[RequiredBoneIdx];
292       Объявляет — const int32 AutoEncoderParentIdx = ActiveController->AutoEncoder->GetBoneParent(AutoEncoderBoneIdx);
293       Если (AutoEncoderParentIdx == INDEX_NONE)
293         Переходит к следующей итерации — continue;
295       Объявляет — const int32 SkeletonBoneIdx = Context.AnimInstanceProxy->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(AutoEncoder->GetBoneName(AutoEncoderBoneIdx));
296       Объявляет — const int32 SkeletonParentIdx = Context.AnimInstanceProxy->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(AutoEncoder->GetBoneName(AutoEncoderParentIdx));
297       Если (SkeletonBoneIdx == INDEX_NONE || SkeletonParentIdx == INDEX_NONE)
297         Переходит к следующей итерации — continue;
299       Объявляет — FTransform CurrBoneTransform = FTransform::Identity;
300       Объявляет — FTransform CurrParentTransform = FTransform::Identity;
302       Если (PoseHistory->GetTransformAtTime(0.0f, CurrBoneTransform, Context.AnimInstanceProxy->GetSkeleton(), SkeletonBoneIdx) && PoseHistory->GetTransformAtTime(0.0f, CurrParentTransform, Context.AnimInstanceProxy->GetSkeleton(), SkeletonParentIdx))
305         Объявляет — FTransform CurrTransform = CurrBoneTransform * CurrParentTransform.Inverse();
307         Записывает в CurrPoseData.LocalBoneData.BoneLocations[0][RequiredBoneIdx] значение (FVector3f)CurrTransform.GetLocation()
308         Записывает в CurrPoseData.LocalBoneData.BoneRotations[0][RequiredBoneIdx] значение (FQuat4f)CurrTransform.GetRotation()
309         Записывает в CurrPoseData.LocalBoneData.BoneScales[0][RequiredBoneIdx] значение (FVector3f)CurrTransform.GetScale3D()
311         Объявляет — FTransform PrevBoneTransform = FTransform::Identity;
312         Объявляет — FTransform PrevParentTransform = FTransform::Identity;
314         Если (DeltaTime > UE_SMALL_NUMBER && PoseHistory->GetTransformAtTime(-DeltaTime, PrevBoneTransform, Context.AnimInstanceProxy->GetSkeleton(), SkeletonBoneIdx) && PoseHistory->GetTransformAtTime(-DeltaTime, PrevParentTransform, Context.AnimInstanceProxy->GetSkeleton(), SkeletonParentIdx))
318           Объявляет — FTransform PrevTransform = PrevBoneTransform * PrevParentTransform.Inverse();
320           Объявляет — const FVector3f LinearVelocity = (FVector3f)(CurrTransform.GetLocation() - PrevTransform.GetLocation()) / DeltaTime;
321           Объявляет — const FVector3f AngularVelocity = (FVector3f)(CurrTransform.GetRotation() * PrevTransform.GetRotation().Inverse()).GetShortestArcWith(FQuat::Identity).ToRotationVector() / DeltaTime;
322           Объявляет — const FVector3f ScalarVelocity = UE::AnimDatabase::Math::VectorLogSafe(UE::AnimDatabase::Math::VectorDivMax((FVector3f)CurrTransform.GetScale3D(), (FVector3f)PrevTransform.GetScale3D())) / DeltaTime;
324           Записывает в PrevPoseData.LocalBoneData.BoneLocations[0][RequiredBoneIdx] значение (FVector3f)PrevTransform.GetLocation()
325           Записывает в PrevPoseData.LocalBoneData.BoneRotations[0][RequiredBoneIdx] значение (FQuat4f)PrevTransform.GetRotation()
326           Записывает в PrevPoseData.LocalBoneData.BoneScales[0][RequiredBoneIdx] значение (FVector3f)PrevTransform.GetScale3D()
328           Записывает в CurrPoseData.LocalBoneData.BoneLinearVelocities[0][RequiredBoneIdx] значение LinearVelocity
329           Записывает в CurrPoseData.LocalBoneData.BoneAngularVelocities[0][RequiredBoneIdx] значение AngularVelocity
330           Записывает в CurrPoseData.LocalBoneData.BoneScalarVelocities[0][RequiredBoneIdx] значение ScalarVelocity
332           Записывает в PrevPoseData.LocalBoneData.BoneLinearVelocities[0][RequiredBoneIdx] значение LinearVelocity
333           Записывает в PrevPoseData.LocalBoneData.BoneAngularVelocities[0][RequiredBoneIdx] значение AngularVelocity
334           Записывает в PrevPoseData.LocalBoneData.BoneScalarVelocities[0][RequiredBoneIdx] значение ScalarVelocity
336         Иначе
338           Записывает в PrevPoseData.LocalBoneData.BoneLocations[0][RequiredBoneIdx] значение (FVector3f)CurrTransform.GetLocation()
339           Записывает в PrevPoseData.LocalBoneData.BoneRotations[0][RequiredBoneIdx] значение (FQuat4f)CurrTransform.GetRotation()
340           Записывает в PrevPoseData.LocalBoneData.BoneScales[0][RequiredBoneIdx] значение (FVector3f)CurrTransform.GetScale3D()
345   Иначе
347     Объявляет — const FTransform ComponentRootTransform = Context.AnimInstanceProxy->GetComponentTransform();
349     Записывает в CurrPoseData.RootData.RootLocations[0] значение ComponentRootTransform.GetLocation()
350     Записывает в CurrPoseData.RootData.RootRotations[0] значение ((FQuat4f)ComponentRootTransform.GetRotation()).GetNormalized()
351     Записывает в CurrPoseData.RootData.RootScales[0] значение (FVector3f)ComponentRootTransform.GetScale3D()
353     Записывает в PrevPoseData.RootData.RootLocations[0] значение ComponentRootTransform.GetLocation()
354     Записывает в PrevPoseData.RootData.RootRotations[0] значение ((FQuat4f)ComponentRootTransform.GetRotation()).GetNormalized()
355     Записывает в PrevPoseData.RootData.RootScales[0] значение (FVector3f)ComponentRootTransform.GetScale3D()
358   Вызывает AutoEncoder->ToPoseVectors(PoseVector, CurrPoseData.ConstView(), AutoEncoder->AutoEncodedRequiredBoneIndices)
359   Вызывает AutoEncoder->ClampPoseVectors(PoseVector)
360   Вызывает AutoEncoder->NormalizePoseVectors(PoseVector)
364   Если (EncoderInference->GetInputSize() == PoseVector.Num<1>() && EncoderInference->GetOutputSize() == UnnormalizedEncodedPoseVector.Num<1>())
367     Вызывает EncoderInference->Evaluate(UnnormalizedEncodedPoseVector, PoseVector)
369   Иначе
371     Вызывает UE::Learning::Array::Zero(UnnormalizedEncodedPoseVector)
376   Вызывает ActiveController->NormalizeEncodedPoseVectors(EncodedPoseVector, UnnormalizedEncodedPoseVector)
377   Вызывает ActiveController->ClampNormalizedPoseVectorsInplace(EncodedPoseVector)
382 Если (ControlVector.Num<1>() == ControlEncoderInference->GetInputSize() && EncodedControlVector.Num<1>() == ControlEncoderInference->GetOutputSize())
385   Вызывает ControlEncoderInference->Evaluate(EncodedControlVector, ControlVector)
387 Иначе
389   Вызывает UE::Learning::Array::Zero(EncodedControlVector)
394 Если (DenoiserInputVector.Num() == LOD0Inference->GetInputSize() && DenoiserInputVector.Num() == LOD1Inference->GetInputSize() && DenoiserInputVector.Num() == LOD2Inference->GetInputSize() && EncodedPoseVectorBlock.Num() == LOD0Inference->GetOutputSize() && EncodedPoseVectorBlock.Num() == LOD1Inference->GetOutputSize() && EncodedPoseVectorBlock.Num() == LOD2Inference->GetOutputSize())
401   Если (bForceEvaluation || bPoseStateRequiresReset || EvaluationPeriodInFrames == 0.0f || (BlockTime + DeltaTime) * ActiveController->FrameRate.AsDecimal() >= EvaluationPeriodInFrames)
403     Вызывает UE::Learning::Random::SampleClippedGaussianArray(EncodedPoseVectorBlock.Flatten(), RandomState, 0.0f, 1.0f, 3.0f)
404     Вызывает ActiveController->ScaleSamplingNoiseInplace(EncodedPoseVectorBlock)
406     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(0 * EncodedPoseVectorSize, EncodedPoseVectorSize), EncodedPoseVector[0])
407     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(1 * EncodedPoseVectorSize, EncodedPoseVectorSize), EncodedPoseVectorBlock[0])
408     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(2 * EncodedPoseVectorSize, EncodedPoseVectorSize), EncodedPoseVectorBlock[1])
409     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(3 * EncodedPoseVectorSize, EncodedPoseVectorSize), EncodedPoseVectorBlock[2])
410     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(4 * EncodedPoseVectorSize, EncodedPoseVectorSize), EncodedPoseVectorBlock[3])
411     Вызывает UE::Learning::Array::Copy(DenoiserInputVector[0].Slice(5 * EncodedPoseVectorSize, EncodedControlVectorSize), EncodedControlVector[0])
413     Выбор ветви — switch (LODLevel)
415       Ветка default
416       Ветка 0
416         Вызывает LOD0Inference->Evaluate(TLearningArrayView<2, float>(EncodedPoseVectorBlock.GetData(), { 1, 4 * EncodedPoseVectorSize }), DenoiserInputVector)
416         Выходит из ближайшего цикла или switch — break;
417       Ветка 1
417         Вызывает LOD1Inference->Evaluate(TLearningArrayView<2, float>(EncodedPoseVectorBlock.GetData(), { 1, 4 * EncodedPoseVectorSize }), DenoiserInputVector)
417         Выходит из ближайшего цикла или switch — break;
418       Ветка 2
418         Вызывает LOD2Inference->Evaluate(TLearningArrayView<2, float>(EncodedPoseVectorBlock.GetData(), { 1, 4 * EncodedPoseVectorSize }), DenoiserInputVector)
418         Выходит из ближайшего цикла или switch — break;
421     Записывает в BlockTime значение DeltaTime
423   Иначе
425     Обновляет BlockTime операцией += с DeltaTime
430   Объявляет — const float PoseIndex = BlockTime * ActiveController->FrameRate.AsDecimal();
432   Если (PoseIndex <= 1.0f)
434     Вызывает UE::AnimDatabase::Math::LerpToTargetInplace( EncodedPoseVector[0], EncodedPoseVectorBlock[0], FMath::Clamp(PoseIndex, 0.0f, 1.0f))
439   Иначе
439     Если (PoseIndex > 1.0f && PoseIndex <= 2.0f)
441       Вызывает UE::AnimDatabase::Math::ArrayInterpolateLinear( EncodedPoseVector[0], EncodedPoseVectorBlock[0], EncodedPoseVectorBlock[1], FMath::Clamp(PoseIndex - 1.0f, 0.0f, 1.0f))
447     Иначе
447       Если (PoseIndex > 2.0f && PoseIndex <= 4.0f)
449         Вызывает UE::AnimDatabase::Math::ArrayInterpolateLinear( EncodedPoseVector[0], EncodedPoseVectorBlock[1], EncodedPoseVectorBlock[2], FMath::Clamp((PoseIndex - 2.0f) / 2.0f, 0.0f, 1.0f))
455       Иначе
455         Если (PoseIndex > 4.0f && PoseIndex <= 8.0f)
457           Вызывает UE::AnimDatabase::Math::ArrayInterpolateLinear( EncodedPoseVector[0], EncodedPoseVectorBlock[2], EncodedPoseVectorBlock[3], FMath::Clamp((PoseIndex - 4.0f) / 4.0f, 0.0f, 1.0f))
463         Иначе
465           Вызывает UE::Learning::Array::Copy(EncodedPoseVector[0], EncodedPoseVectorBlock[3])
470   Вызывает ActiveController->ClampNormalizedPoseVectorsInplace(EncodedPoseVector)
475 Вызывает ActiveController->DenormalizeEncodedPoseVectors(UnnormalizedEncodedPoseVector, EncodedPoseVector)
477 Если (DecoderInference->GetInputSize() == UnnormalizedEncodedPoseVector.Num<1>() && DecoderInference->GetOutputSize() == PoseVector.Num<1>())
480   Вызывает DecoderInference->Evaluate(PoseVector, UnnormalizedEncodedPoseVector)
482 Иначе
484   Вызывает UE::Learning::Array::Zero(PoseVector)
489 Записывает в PrevPoseData значение CurrPoseData
493 Объявляет — const FTransform ComponentTransform = Context.AnimInstanceProxy->GetComponentTransform();
495 Вызывает AutoEncoder->DenormalizePoseVectors(PoseVector)
496 Вызывает AutoEncoder->ClampPoseVectors(PoseVector)
497 Вызывает AutoEncoder->FromPoseVectors(OutputPoseData.View(), PoseVector, { ComponentTransform.GetLocation() }, { (FQuat4f)ComponentTransform.GetRotation() }, ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices)
502 Записывает в CurrPoseData.RootData значение OutputPoseData.RootData
504 Если (bPoseStateRequiresReset)
506   Записывает в CurrPoseData.LocalBoneData значение OutputPoseData.LocalBoneData
507   Записывает в CurrPoseData.AttributeData значение OutputPoseData.AttributeData
509 Иначе
511   Вызывает UE::AnimDatabase::PoseData::DampInplaceUsingAdaptiveVelocityIntegrationMix( CurrPoseData.LocalBoneData.View(), OutputPoseData.LocalBoneData.ConstView(), DeltaTime, MinPoseSmoothingTime, MaxPoseSmoothingTime)
518   Вызывает UE::AnimDatabase::PoseData::DampAttributesInPlace( CurrPoseData.AttributeData.View(), OutputPoseData.AttributeData.ConstView(), DeltaTime, AttributeSmoothingTime)
527 Записывает в PoseDeltaTime значение DeltaTime
531 Вызывает AnimNotifyEvents.Reset()
533 Перебор — for (const FAnimGenControllerAnimNotifyOutput& AnimNotifyOutput : AnimNotifyOutputs)
535   Если (!AnimNotifyOutput.AnimNotify)
535     Переходит к следующей итерации — continue;
536   Если (AnimNotifyOutput.AutoEncoderAttributeName == NAME_None)
536     Переходит к следующей итерации — continue;
538   Объявляет — const int32 AttributeIdx = AutoEncoder->FindAttributeIndex(AnimNotifyOutput.AutoEncoderAttributeName);
539   Если (AttributeIdx == INDEX_NONE)
541     Вызывает Context.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeAnimNotifyMapAttributeNotFoundWarning", "Cannot create Anim Notify from channel '{0}' - not found in AutoEncoder."), FText::FromString(AnimNotifyOutput.AutoEncoderAttributeName.ToString())))
544     Переходит к следующей итерации — continue;
547   Если (AutoEncoder->GetAttributeType(AttributeIdx) != EAnimDatabaseAttributeType::Event)
549     Вызывает Context.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeAnimNotifyMapAttributeWrongTypeWarning", "Cannot create Anim Notify from channel '{0}' - channel is not Event type."), FText::FromString(AnimNotifyOutput.AutoEncoderAttributeName.ToString())))
552     Переходит к следующей итерации — continue;
555   Если (!PrevPoseData.AttributeData.GetAttributeActive(0, AttributeIdx) || !CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx))
558     Переходит к следующей итерации — continue;
561   Объявляет — bool bPrevTimeUntilEventKnown = false;
562   Объявляет — bool bCurrTimeUntilEventKnown = false;
563   Объявляет — float PrevTimeUntilEvent = UE_MAX_FLT;
564   Объявляет — float CurrTimeUntilEvent = UE_MAX_FLT;
565   Вызывает PrevPoseData.AttributeData.GetEvent(bPrevTimeUntilEventKnown, PrevTimeUntilEvent, 0, AttributeIdx)
566   Вызывает CurrPoseData.AttributeData.GetEvent(bCurrTimeUntilEventKnown, CurrTimeUntilEvent, 0, AttributeIdx)
568   Если (bPrevTimeUntilEventKnown && bCurrTimeUntilEventKnown && PrevTimeUntilEvent > AnimNotifyOutput.Apprehension && CurrTimeUntilEvent < AnimNotifyOutput.Apprehension && FMath::Abs(PrevTimeUntilEvent - CurrTimeUntilEvent) < 0.1f)
574     Объявляет — FAnimNotifyEvent& NotifyEvent = AnimNotifyEvents.AddDefaulted_GetRef();
575     Записывает в NotifyEvent.Notify значение AnimNotifyOutput.AnimNotify
576     Записывает в NotifyEvent.NotifyName значение AnimNotifyOutput.AutoEncoderAttributeName
582 Перебор — for (const FAnimGenControllerAnimNotifyStateOutput& AnimNotifyStateOutput : AnimNotifyStateOutputs)
584   Если (!AnimNotifyStateOutput.AnimNotifyState)
584     Переходит к следующей итерации — continue;
585   Если (AnimNotifyStateOutput.AutoEncoderAttributeName == NAME_None)
585     Переходит к следующей итерации — continue;
587   Объявляет — const int32 AttributeIdx = AutoEncoder->FindAttributeIndex(AnimNotifyStateOutput.AutoEncoderAttributeName);
588   Если (AttributeIdx == INDEX_NONE)
590     Вызывает Context.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeAnimNotifyStateMapAttributeNotFoundWarning", "Cannot create Anim Notify State from channel '{0}' - not found in AutoEncoder."), FText::FromString(AnimNotifyStateOutput.AutoEncoderAttributeName.ToString())))
593     Переходит к следующей итерации — continue;
596   Объявляет — const EAnimDatabaseAttributeType Type = AutoEncoder->GetAttributeType(AttributeIdx);
598   Если (!AnimNotifyStateOutput.bOutputAutoEncoderAttributeActive && Type != EAnimDatabaseAttributeType::Bool && Type != EAnimDatabaseAttributeType::Float)
600     Вызывает Context.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeAnimNotifyStateMapAttributeWrongTypeWarning", "Cannot create Anim Notify State from channel '{0}' - channel is not Bool or Float type."), FText::FromString(AnimNotifyStateOutput.AutoEncoderAttributeName.ToString())))
603     Переходит к следующей итерации — continue;
606   Если (!CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx))
608     Переходит к следующей итерации — continue;
611   Если (AnimNotifyStateOutput.bOutputAutoEncoderAttributeActive || (Type == EAnimDatabaseAttributeType::Bool && CurrPoseData.AttributeData.GetBool(0, AttributeIdx)) || (Type == EAnimDatabaseAttributeType::Float && CurrPoseData.AttributeData.GetFloat(0, AttributeIdx) != 0.0f))
615     Объявляет — FAnimNotifyEvent& NotifyEvent = AnimNotifyEvents.AddDefaulted_GetRef();
616     Записывает в NotifyEvent.NotifyStateClass значение AnimNotifyStateOutput.AnimNotifyState
617     Записывает в NotifyEvent.NotifyName значение AnimNotifyStateOutput.AutoEncoderAttributeName
623 Вызывает AnimNotifyEventReferences.Reset()
624 Объявляет — const int32 AnimNotifyEventNum = AnimNotifyEvents.Num();
625 Цикл — for (int32 AnimNotifyEventIdx = 0; AnimNotifyEventIdx < AnimNotifyEventNum; AnimNotifyEventIdx++)
627   Объявляет — FAnimNotifyEventReference& EventReference = AnimNotifyEventReferences.Emplace_GetRef(&AnimNotifyEvents[AnimNotifyEventIdx], Context.GetAnimInstanceObject());
629   Объявляет — FAnimTickRecord TickRecord;
630   Записывает в TickRecord.bActiveContext значение true
631   Вызывает EventReference.GatherTickRecordData(TickRecord)
634 Вызывает Context.AnimInstanceProxy->AddAnimNotifies(AnimNotifyEventReferences, 1.0f)
638 Записывает в bPoseStateRequiresReset значение false
```

<a id="sym-210669"></a>

## FAnimNode_AnimGenController::Evaluate_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Private/AnimNode_AnimGenController.cpp, строка 641 · function

```
void FAnimNode_AnimGenController::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 641–995

```
643 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
645 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread)
649 Вызывает Output.ResetToRefPose()
651 Если (!ActiveController || !bControlsValid)
651   Завершает вызов без значения
652 Вызывает check(ActiveController->IsValid())
654 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetBoneContainer();
655 Объявляет — TArrayView<FTransform> CompactBones = Output.Pose.GetMutableBones();
656 Объявляет — const int32 CompactBoneNum = CompactBones.Num();
661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread::OutputPose)
663 Цикл — for (int32 BoneIdx = 0; BoneIdx < CompactBoneNum; BoneIdx++)
665   Объявляет — const int32 PoseBoneIdx = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(FCompactPoseBoneIndex(BoneIdx)).GetInt();
666   Если (PoseBoneIdx != INDEX_NONE)
668     Объявляет — const int32 MeshBoneIdx = BoneContainer.GetMeshPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(PoseBoneIdx)).GetInt();
670     Если (BoneContainer.GetReferenceSkeleton().IsValidIndex(MeshBoneIdx))
672       Объявляет — const int32 AutoEncoderBoneIdx = ActiveController->AutoEncoder->FindBoneIndex(BoneContainer.GetReferenceSkeleton().GetBoneName(MeshBoneIdx));
674       Если (AutoEncoderBoneIdx != INDEX_NONE)
676         Объявляет — const int32 RequiredBoneIdx = ActiveController->AutoEncoder->AutoEncodedRequiredBoneIndices.Find(AutoEncoderBoneIdx);
678         Если (RequiredBoneIdx != INDEX_NONE)
680           Записывает в CompactBones[BoneIdx] значение FTransform( ((FQuat)CurrPoseData.LocalBoneData.BoneRotations[0][RequiredBoneIdx]).GetNormalized(), (FVector)CurrPoseData.LocalBoneData.BoneLocations[0][RequiredBoneIdx], (FVector)CurrPoseData.LocalBoneData.BoneScales[0][RequiredBoneIdx])
694 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread::OutputBones)
696 Перебор — for (const FAnimGenControllerBoneOutput& BoneOutput : BoneOutputs)
698   Если (BoneOutput.AutoEncoderAttributeName == NAME_None || BoneOutput.OutputBoneName == NAME_None)
700     Переходит к следующей итерации — continue;
703   Объявляет — const int32 AttributeIdx = ActiveController->AutoEncoder->FindAttributeIndex(BoneOutput.AutoEncoderAttributeName);
705   Если (AttributeIdx == INDEX_NONE)
707     Вызывает Output.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeTransformMapAttributeNotFoundWarning", "Cannot set bone from attribute '{0}' - not found in AutoEncoder."), FText::FromString(BoneOutput.AutoEncoderAttributeName.ToString())))
710     Переходит к следующей итерации — continue;
713   Объявляет — const EAnimDatabaseAttributeType Type = ActiveController->AutoEncoder->GetAttributeType(AttributeIdx);
715   Если (Type != EAnimDatabaseAttributeType::Transform && Type != EAnimDatabaseAttributeType::Location && Type != EAnimDatabaseAttributeType::Rotation && Type != EAnimDatabaseAttributeType::Scale)
720     Вызывает Output.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeTransformMapAttributeWrongTypeWarning", "Cannot set bone from attribute '{0}' - attribute is not Transform, Location, Rotation, or Scale type."), FText::FromString(BoneOutput.AutoEncoderAttributeName.ToString())))
723     Переходит к следующей итерации — continue;
726   Если (CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx))
728     Объявляет — const int32 PoseBoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(BoneOutput.OutputBoneName);
730     Если (PoseBoneIndex != INDEX_NONE)
732       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(PoseBoneIndex));
734       Если (CompactBoneIndex.IsValid() && CompactBoneIndex >= 0 && CompactBoneIndex < CompactBones.Num())
736         Выбор ветви — switch (Type)
738           Ветка EAnimDatabaseAttributeType::Transform
740             Объявляет — const FTransform3f BoneTransform = CurrPoseData.AttributeData.GetTransform(0, AttributeIdx);
742             Записывает в CompactBones[CompactBoneIndex.GetInt()] значение FTransform( ((FQuat)BoneTransform.GetRotation()).GetNormalized(), (FVector)BoneTransform.GetLocation(), (FVector)BoneTransform.GetScale3D())
746             Выходит из ближайшего цикла или switch — break;
748           Ветка EAnimDatabaseAttributeType::Location
750             Вызывает CompactBones[CompactBoneIndex.GetInt()].SetLocation((FVector)CurrPoseData.AttributeData.GetLocation(0, AttributeIdx))
751             Выходит из ближайшего цикла или switch — break;
753           Ветка EAnimDatabaseAttributeType::Rotation
755             Вызывает CompactBones[CompactBoneIndex.GetInt()].SetRotation(((FQuat)CurrPoseData.AttributeData.GetRotation(0, AttributeIdx)).GetNormalized())
756             Выходит из ближайшего цикла или switch — break;
758           Ветка EAnimDatabaseAttributeType::Scale
760             Вызывает CompactBones[CompactBoneIndex.GetInt()].SetScale3D((FVector)CurrPoseData.AttributeData.GetScale(0, AttributeIdx))
761             Выходит из ближайшего цикла или switch — break;
763           Ветка default
765             Вызывает checkNoEntry()
778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread::OutputCurves)
780 Вызывает OutputCurves.Reset()
782 Перебор — for (const FAnimGenControllerCurveOutput& CurveOutput : CurveOutputs)
784   Если (CurveOutput.AutoEncoderAttributeName == NAME_None || CurveOutput.OutputCurveName == NAME_None)
786     Переходит к следующей итерации — continue;
789   Объявляет — const int32 AttributeIdx = ActiveController->AutoEncoder->FindAttributeIndex(CurveOutput.AutoEncoderAttributeName);
791   Если (AttributeIdx == INDEX_NONE)
793     Вызывает Output.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeCurveMapAttributeNotFoundWarning", "Cannot create curve from attribute '{0}' - not found in AutoEncoder."), FText::FromString(CurveOutput.AutoEncoderAttributeName.ToString())))
796     Переходит к следующей итерации — continue;
799   Объявляет — const EAnimDatabaseAttributeType Type = ActiveController->AutoEncoder->GetAttributeType(AttributeIdx);
801   Если (!CurveOutput.bOutputAutoEncoderAttributeActive && Type != EAnimDatabaseAttributeType::Float && Type != EAnimDatabaseAttributeType::Angle && Type != EAnimDatabaseAttributeType::Bool)
806     Вызывает Output.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeCurveMapAttributeWrongTypeWarning", "Cannot create curve from attribute '{0}' - attribute is not Float, Angle, or Bool type."), FText::FromString(CurveOutput.AutoEncoderAttributeName.ToString())))
809     Переходит к следующей итерации — continue;
812   Если (CurveOutput.bOutputAutoEncoderAttributeActive)
814     Вызывает OutputCurves.Add({ CurveOutput.OutputCurveName, CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx) ? 1.0f : 0.0f })
816   Иначе
818     Если (CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx))
820       Выбор ветви — switch (Type)
822         Ветка EAnimDatabaseAttributeType::Float
822           Вызывает OutputCurves.Add({ CurveOutput.OutputCurveName, CurrPoseData.AttributeData.GetFloat(0, AttributeIdx) })
822           Выходит из ближайшего цикла или switch — break;
823         Ветка EAnimDatabaseAttributeType::Bool
823           Вызывает OutputCurves.Add({ CurveOutput.OutputCurveName, CurrPoseData.AttributeData.GetBool(0, AttributeIdx) ? 1.0f : 0.0f })
823           Выходит из ближайшего цикла или switch — break;
824         Ветка EAnimDatabaseAttributeType::Angle
824           Вызывает OutputCurves.Add({ CurveOutput.OutputCurveName, FMath::RadiansToDegrees(CurrPoseData.AttributeData.GetAngle(0, AttributeIdx)) })
824           Выходит из ближайшего цикла или switch — break;
825         Ветка default
825           Вызывает checkNoEntry()
831 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Output.Curve, OutputCurves)
837 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread::OutputAttributes)
839 Перебор — for (const FAnimGenControllerAttributeOutput& AttributeOutput : AttributeOutputs)
841   Если (AttributeOutput.AutoEncoderAttributeName == NAME_None || AttributeOutput.OutputBoneName == NAME_None || AttributeOutput.OutputAttributeName == NAME_None)
845     Переходит к следующей итерации — continue;
848   Объявляет — const int32 AttributeIdx = ActiveController->AutoEncoder->FindAttributeIndex(AttributeOutput.AutoEncoderAttributeName);
850   Если (AttributeIdx == INDEX_NONE)
852     Вызывает Output.LogMessage(EMessageSeverity::Warning, FText::Format( LOCTEXT("AttributeAttributeMapAttributeNotFoundWarning", "Cannot create attribute from attribute '{0}' - not found in AutoEncoder."), FText::FromString(AttributeOutput.AutoEncoderAttributeName.ToString())))
855     Переходит к следующей итерации — continue;
858   Объявляет — const int32 PoseBoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(AttributeOutput.OutputBoneName);
860   Если (PoseBoneIndex != INDEX_NONE)
862     Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(PoseBoneIndex));
864     Если (CompactBoneIndex.IsValid() && CompactBoneIndex >= 0 && CompactBoneIndex < CompactBones.Num())
866       Объявляет — UE::Anim::FAttributeId AttributeId(AttributeOutput.OutputAttributeName, CompactBoneIndex);
868       Если (AttributeOutput.bOutputAutoEncoderAttributeActive)
870         Объявляет — FIntegerAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FIntegerAnimationAttribute>(AttributeId);
871         Записывает в Attr->Value значение CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx) ? 1 : 0
872         Выходит из ближайшего цикла или switch — break;
874       Иначе
874         Если (CurrPoseData.AttributeData.GetAttributeActive(0, AttributeIdx))
876           Объявляет — const EAnimDatabaseAttributeType Type = ActiveController->AutoEncoder->GetAttributeType(AttributeIdx);
878           Выбор ветви — switch (Type)
880             Ветка EAnimDatabaseAttributeType::Null
880               Выходит из ближайшего цикла или switch — break;
881             Ветка EAnimDatabaseAttributeType::Bool
883               Объявляет — FIntegerAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FIntegerAnimationAttribute>(AttributeId);
884               Записывает в Attr->Value значение CurrPoseData.AttributeData.GetBool(0, AttributeIdx) ? 1 : 0
885               Выходит из ближайшего цикла или switch — break;
887             Ветка EAnimDatabaseAttributeType::Float
889               Объявляет — FFloatAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FFloatAnimationAttribute>(AttributeId);
890               Записывает в Attr->Value значение CurrPoseData.AttributeData.GetFloat(0, AttributeIdx)
891               Выходит из ближайшего цикла или switch — break;
893             Ветка EAnimDatabaseAttributeType::Location
895               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
896               Записывает в Attr->Value значение (FVector)CurrPoseData.AttributeData.GetLocation(0, AttributeIdx)
897               Выходит из ближайшего цикла или switch — break;
899             Ветка EAnimDatabaseAttributeType::Rotation
901               Объявляет — FQuaternionAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FQuaternionAnimationAttribute>(AttributeId);
902               Записывает в Attr->Value значение ((FQuat)CurrPoseData.AttributeData.GetRotation(0, AttributeIdx)).GetNormalized()
903               Выходит из ближайшего цикла или switch — break;
905             Ветка EAnimDatabaseAttributeType::Scale
907               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
908               Записывает в Attr->Value значение (FVector)CurrPoseData.AttributeData.GetScale(0, AttributeIdx)
909               Выходит из ближайшего цикла или switch — break;
911             Ветка EAnimDatabaseAttributeType::LinearVelocity
913               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
914               Записывает в Attr->Value значение (FVector)CurrPoseData.AttributeData.GetLinearVelocity(0, AttributeIdx)
915               Выходит из ближайшего цикла или switch — break;
917             Ветка EAnimDatabaseAttributeType::AngularVelocity
919               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
920               Записывает в Attr->Value значение (FVector)FMath::RadiansToDegrees(CurrPoseData.AttributeData.GetAngularVelocity(0, AttributeIdx))
921               Выходит из ближайшего цикла или switch — break;
923             Ветка EAnimDatabaseAttributeType::ScalarVelocity
925               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
926               Записывает в Attr->Value значение (FVector)CurrPoseData.AttributeData.GetScalarVelocity(0, AttributeIdx)
927               Выходит из ближайшего цикла или switch — break;
929             Ветка EAnimDatabaseAttributeType::Direction
931               Объявляет — FVectorAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FVectorAnimationAttribute>(AttributeId);
932               Записывает в Attr->Value значение ((FVector)CurrPoseData.AttributeData.GetDirection(0, AttributeIdx)).GetSafeNormal()
933               Выходит из ближайшего цикла или switch — break;
935             Ветка EAnimDatabaseAttributeType::Transform
937               Объявляет — FTransformAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FTransformAnimationAttribute>(AttributeId);
939               Объявляет — const FTransform3f Transform = CurrPoseData.AttributeData.GetTransform(0, AttributeIdx);
941               Записывает в Attr->Value значение FTransform( ((FQuat)Transform.GetRotation()).GetNormalized(), (FVector)Transform.GetLocation(), (FVector)Transform.GetScale3D())
946               Выходит из ближайшего цикла или switch — break;
948             Ветка EAnimDatabaseAttributeType::Angle
950               Объявляет — FFloatAnimationAttribute* Attr = Output.CustomAttributes.FindOrAdd<FFloatAnimationAttribute>(AttributeId);
951               Записывает в Attr->Value значение FMath::RadiansToDegrees(CurrPoseData.AttributeData.GetAngle(0, AttributeIdx))
952               Выходит из ближайшего цикла или switch — break;
954             Ветка default
965 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNode_AnimGenController::Evaluate_AnyThread::OutputRootMotion)
967 Если (RootMotionProvider)
969   Объявляет — FVector LocalRootLinearVelocity = (FVector)CurrPoseData.RootData.RootRotations[0].UnrotateVector( CurrPoseData.RootData.RootLinearVelocities[0]);
972   Объявляет — FVector LocalRootAngularVelocity = (FVector)CurrPoseData.RootData.RootRotations[0].UnrotateVector( CurrPoseData.RootData.RootAngularVelocities[0]);
975   Если (bApplyRootVelocityDeadzone)
977     Если (LocalRootLinearVelocity.SquaredLength() < FMath::Square(RootLinearVelocityDeadzone))
979       Записывает в LocalRootLinearVelocity значение FVector::ZeroVector
982     Если (LocalRootAngularVelocity.SquaredLength() < FMath::Square(FMath::DegreesToRadians(RootAngularVelocityDeadzone)))
984       Записывает в LocalRootAngularVelocity значение FVector::ZeroVector
988   Объявляет — const FTransform RootMotionDelta = FTransform( FQuat::MakeFromRotationVector(PoseDeltaTime * LocalRootAngularVelocity), PoseDeltaTime * LocalRootLinearVelocity);
992   Вызывает RootMotionProvider->SetRootMotion(RootMotionDelta, Output.CustomAttributes)
```

<a id="sym-210670"></a>

## FAnimGenModule::StartupModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGen.h, строка 12 · prototype

```
void FAnimGenModule::StartupModule()
```

[Разбор связанной реализации](symbols-0211.md#sym-210218)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-210671"></a>

## UAnimGenAutoEncoderDebugDraw::InitializeDrawDebug

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 45 · prototype

```
UE_API void UAnimGenAutoEncoderDebugDraw::InitializeDrawDebug(const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const UAnimGenAutoEncoder * InAutoEncoder)
```

Явное объявление · строки 45–45

```
45 Событие UAnimGenAutoEncoderDebugDraw::InitializeDrawDebug допускает переопределение в Blueprint. Нативная точка реализации — InitializeDrawDebug_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0211.md#sym-210219)

<a id="sym-210672"></a>

## UAnimGenAutoEncoderDebugDraw::DrawDebug

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 51 · prototype

```
UE_API void UAnimGenAutoEncoderDebugDraw::DrawDebug(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

Явное объявление · строки 51–51

```
51 Событие UAnimGenAutoEncoderDebugDraw::DrawDebug допускает переопределение в Blueprint. Нативная точка реализации — DrawDebug_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0211.md#sym-210220)

<a id="sym-210673"></a>

## UAnimGenAutoEncoderViewportSettings::RebuildVisualizationEncoding

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 264 · function

```
void UAnimGenAutoEncoderViewportSettings::RebuildVisualizationEncoding()
```

Выполняет присваивание bForceRebuildEncodingVisualization из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–264

```
264 Записывает в bForceRebuildEncodingVisualization значение true
```

<a id="sym-210674"></a>

## UAnimGenAutoEncoderTrainingSettings::ForceRefresh

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 316 · prototype

```
UE_API void UAnimGenAutoEncoderTrainingSettings::ForceRefresh()
```

[Разбор связанной реализации](symbols-0211.md#sym-210222)

Комментарий исходника

```
Forces the Update function to refresh the internal state
```

<a id="sym-210675"></a>

## UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 319 · prototype

```
UE_API void UAnimGenAutoEncoderTrainingSettings::LoadDatabaseAsync()
```

[Разбор связанной реализации](symbols-0211.md#sym-210223)

Комментарий исходника

```
Load the current database.
```

<a id="sym-210676"></a>

## UAnimGenAutoEncoderTrainingSettings::PostEditChangeProperty

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 322 · prototype

```
UE_API void UAnimGenAutoEncoderTrainingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0211.md#sym-210225)

Комментарий исходника

```
We use this async load changes to Database
```

<a id="sym-210677"></a>

## UAnimGenAutoEncoderTrainingSettings::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 364 · prototype

```
UE_API bool UAnimGenAutoEncoderTrainingSettings::Update()
```

[Разбор связанной реализации](symbols-0211.md#sym-210227)

Комментарий исходника

```
Checks if QueryRanges needs updating, and if so updates it. returns true if QueryRanges was updated (and therefore the UI may need updating),
otherwise false.
```

<a id="sym-210678"></a>

## UAnimGenAutoEncoderTrainingSettings::UpdateQueryEntries

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 369 · prototype

```
UE_API void UAnimGenAutoEncoderTrainingSettings::UpdateQueryEntries()
```

[Разбор связанной реализации](symbols-0211.md#sym-210226)

Комментарий исходника

```
Internal function for updating the QueryEntries array from an updated QueryRanges
```

<a id="sym-210679"></a>

## UAnimGenAutoEncoderTrainingSettings::GetSkeleton

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 494 · prototype

```
USkeleton * UAnimGenAutoEncoderTrainingSettings::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0211.md#sym-210221)

<a id="sym-210680"></a>

## UAnimGenAutoEncoder::UAnimGenAutoEncoder

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 512 · prototype

```
UE_API UAnimGenAutoEncoder::UAnimGenAutoEncoder(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0211.md#sym-210228)

<a id="sym-210681"></a>

## UAnimGenAutoEncoder::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 518 · prototype

```
UE_API bool UAnimGenAutoEncoder::IsValid() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210229)

Комментарий исходника

```
Check if the AutoEncoder is valid and trained
```

<a id="sym-210682"></a>

## UAnimGenAutoEncoder::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 522 · prototype

```
UE_API void UAnimGenAutoEncoder::Invalidate()
```

[Разбор связанной реализации](symbols-0211.md#sym-210230)

Комментарий исходника

```
Invalidate the AutoEncoder and reset back to a default state
```

<a id="sym-210683"></a>

## UAnimGenAutoEncoder::GetEncodingSize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 526 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetEncodingSize() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210231)

Комментарий исходника

```
Gets the encoding size used by the AutoEncoder
```

<a id="sym-210684"></a>

## UAnimGenAutoEncoder::GetPoseVectorSize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 530 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetPoseVectorSize() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210232)

Комментарий исходника

```
Gets the pose vector size used by the AutoEncoder
```

<a id="sym-210685"></a>

## UAnimGenAutoEncoder::GetBoneNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 536 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetBoneNum() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210233)

Комментарий исходника

```
Gets the number of bones used by the AutoEncoder
```

<a id="sym-210686"></a>

## UAnimGenAutoEncoder::GetBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 540 · prototype

```
UE_API FName UAnimGenAutoEncoder::GetBoneName(const int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210234)

Комментарий исходника

```
Gets the bone name for a given AutoEncoder bone index
```

<a id="sym-210687"></a>

## UAnimGenAutoEncoder::GetBoneNames

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 544 · prototype

```
UE_API const TArray<FName> & UAnimGenAutoEncoder::GetBoneNames() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210235)

Комментарий исходника

```
Gets the array of bone names for the AutoEncoder
```

<a id="sym-210688"></a>

## UAnimGenAutoEncoder::FindBoneIndex

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 548 · prototype

```
UE_API int32 UAnimGenAutoEncoder::FindBoneIndex(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210236)

Комментарий исходника

```
Finds the AutoEncoder bone index corresponding to a bone name
```

<a id="sym-210689"></a>

## UAnimGenAutoEncoder::FindBoneIndices

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 552 · prototype

```
UE_API void UAnimGenAutoEncoder::FindBoneIndices(TArray<int32> & OutBoneIndices,const TArray<FName> & BoneInBoneNamesNames) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210237)

Комментарий исходника

```
Finds the AutoEncoder bone indices corresponding to the given bone names
```

<a id="sym-210690"></a>

## UAnimGenAutoEncoder::FindBoneIndicesFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 553 · prototype

```
UE_API void UAnimGenAutoEncoder::FindBoneIndicesFromArrayViews(TArrayView<int32> OutBoneIndices,const TArrayView<const FName> InBoneNames) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210238)

<a id="sym-210691"></a>

## UAnimGenAutoEncoder::GetBoneParents

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 557 · prototype

```
UE_API const TArray<int32> & UAnimGenAutoEncoder::GetBoneParents() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210246)

Комментарий исходника

```
Gets the array of bone parent indices for the AutoEncoder
```

<a id="sym-210692"></a>

## UAnimGenAutoEncoder::GetBoneParent

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 561 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetBoneParent(const int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210247)

Комментарий исходника

```
Gets the parent for a given AutoEncoder bone index
```

<a id="sym-210693"></a>

## UAnimGenAutoEncoder::GetAttributeNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 567 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetAttributeNum() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210239)

Комментарий исходника

```
Gets the number of attributes this AutoEncoder is trained on
```

<a id="sym-210694"></a>

## UAnimGenAutoEncoder::GetAttributeName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 571 · prototype

```
UE_API FName UAnimGenAutoEncoder::GetAttributeName(const int32 AttributeIdx) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210240)

Комментарий исходника

```
Gets the name of the attribute with the given index
```

<a id="sym-210695"></a>

## UAnimGenAutoEncoder::GetAttributeType

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 575 · prototype

```
UE_API EAnimDatabaseAttributeType UAnimGenAutoEncoder::GetAttributeType(const int32 AttributeIdx) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210241)

Комментарий исходника

```
Gets the type of the attribute with the given index
```

<a id="sym-210696"></a>

## UAnimGenAutoEncoder::FindAttributeIndex

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 579 · prototype

```
UE_API int32 UAnimGenAutoEncoder::FindAttributeIndex(const FName AttributeName) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210242)

Комментарий исходника

```
Finds the attribute index for a given name
```

<a id="sym-210697"></a>

## UAnimGenAutoEncoder::GetAttributeNames

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 583 · prototype

```
UE_API const TArray<FName> & UAnimGenAutoEncoder::GetAttributeNames() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210243)

Комментарий исходника

```
Gets an array of all of the trained attribute names
```

<a id="sym-210698"></a>

## UAnimGenAutoEncoder::GetAttributeTypes

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 587 · prototype

```
UE_API const TArray<EAnimDatabaseAttributeType> & UAnimGenAutoEncoder::GetAttributeTypes() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210244)

Комментарий исходника

```
Gets an array of all of the trained attribute types *
```

<a id="sym-210699"></a>

## UAnimGenAutoEncoder::GetContentHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 596 · prototype

```
UE_API int32 UAnimGenAutoEncoder::GetContentHash() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210245)

Комментарий исходника

```
Gets a hash value which can be used to test if the underlying content of the auto-encoder networks has changed. This hash should
not be relied on for detecting changes with certainty, and so should only be used for non-critical purposes (e.g. UI updates).
```

<a id="sym-210700"></a>

## UAnimGenAutoEncoder::ToPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 601 · prototype

```
UE_API void UAnimGenAutoEncoder::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const UE::AnimDatabase::FPoseDataConstView & InPoseData) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210248)

Комментарий исходника

```
Converts the given pose data to pose vectors according to this AutoEncoder
```

<a id="sym-210701"></a>

## UAnimGenAutoEncoder::ToPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 606 · prototype

```
UE_API void UAnimGenAutoEncoder::ToPoseVectors(const TLearningArrayView<2,float> OutPoseVectors,const UE::AnimDatabase::FPoseDataConstView & InPoseData,const UE::Learning::FIndexSet BoneIndices) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210251)

Комментарий исходника

```
Converts the given pose data to pose vectors according to this AutoEncoder
```

<a id="sym-210702"></a>

## UAnimGenAutoEncoder::FromPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 612 · prototype

```
UE_API void UAnimGenAutoEncoder::FromPoseVectors(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210249)

Комментарий исходника

```
Get the pose data from the given pose vectors according to this AutoEncoder
```

<a id="sym-210703"></a>

## UAnimGenAutoEncoder::FromPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 619 · prototype

```
UE_API void UAnimGenAutoEncoder::FromPoseVectors(const UE::AnimDatabase::FPoseDataView & OutPoseData,const TLearningArrayView<2,const float> InPoseVectors,const TLearningArrayView<1,const FVector> InRootLocations,const TLearningArrayView<1,const FQuat4f> InRootRotations,const UE::Learning::FIndexSet BoneIndices) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210252)

Комментарий исходника

```
Get the pose data from the given pose vectors according to this AutoEncoder
```

<a id="sym-210704"></a>

## UAnimGenAutoEncoder::SetDefaultPoseData

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 627 · prototype

```
UE_API void UAnimGenAutoEncoder::SetDefaultPoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210250)

Комментарий исходника

```
Sets the given pose data to the default pose of this AutoEncoder
```

<a id="sym-210705"></a>

## UAnimGenAutoEncoder::SetDefaultPoseData

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 631 · prototype

```
UE_API void UAnimGenAutoEncoder::SetDefaultPoseData(const UE::AnimDatabase::FPoseDataView & OutPoseData,const UE::Learning::FIndexSet BoneIndices) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210253)

Комментарий исходника

```
Sets the given pose data to the default pose of this AutoEncoder
```

<a id="sym-210706"></a>

## UAnimGenAutoEncoder::NormalizePoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 636 · prototype

```
UE_API void UAnimGenAutoEncoder::NormalizePoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210254)

Комментарий исходника

```
Normalizes the given pose vectors according to this AutoEncoder
```

<a id="sym-210707"></a>

## UAnimGenAutoEncoder::DenormalizePoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 639 · prototype

```
UE_API void UAnimGenAutoEncoder::DenormalizePoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210255)

Комментарий исходника

```
Denormalizes the given pose vectors according to this AutoEncoder
```

<a id="sym-210708"></a>

## UAnimGenAutoEncoder::ClampPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 642 · prototype

```
UE_API void UAnimGenAutoEncoder::ClampPoseVectors(TLearningArrayView<2,float> InOutPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210256)

Комментарий исходника

```
Clamps the given pose vectors according to this AutoEncoder
```

<a id="sym-210709"></a>

## UAnimGenAutoEncoderDebugDraw_ContactTimings::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 816 · prototype

```
void UAnimGenAutoEncoderDebugDraw_ContactTimings::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

[Разбор связанной реализации](symbols-0211.md#sym-210257)

<a id="sym-210710"></a>

## UAnimGenAutoEncoderDebugDraw_Attributes::DrawDebug_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenAutoEncoder.h, строка 861 · prototype

```
void UAnimGenAutoEncoderDebugDraw_Attributes::DrawDebug_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimDatabasePoseState & InOriginalPoseState,const FAnimDatabasePoseState & InReconstructedPoseState,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges,const FTransform & RangeViewportTransform,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor,const FLinearColor & OriginalColor,const FLinearColor & ReconstructedColor)
```

[Разбор связанной реализации](symbols-0211.md#sym-210258)

<a id="sym-210711"></a>

## UAnimGenBehavior::SpecifyControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 35 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior::SpecifyControl(FAnimGenControlSchema & InControlSchema) const
```

Явное объявление · строки 35–35

```
35 Событие UAnimGenBehavior::SpecifyControl допускает переопределение в Blueprint. Нативная точка реализации — SpecifyControl_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0211.md#sym-210259)

<a id="sym-210712"></a>

## UAnimGenBehavior::MakeControlSets

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 39 · prototype

```
UE_API void UAnimGenBehavior::MakeControlSets(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

Явное объявление · строки 39–39

```
39 Событие UAnimGenBehavior::MakeControlSets допускает переопределение в Blueprint. Нативная точка реализации — MakeControlSets_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0211.md#sym-210261)

<a id="sym-210713"></a>

## UAnimGenBehavior::DrawDebugControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 43 · prototype

```
UE_API void UAnimGenBehavior::DrawDebugControl(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

Явное объявление · строки 43–43

```
43 Событие UAnimGenBehavior::DrawDebugControl допускает переопределение в Blueprint. Нативная точка реализации — DrawDebugControl_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0211.md#sym-210260)

<a id="sym-210714"></a>

## UAnimGenBehavior_Uncontrolled::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 71 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_Uncontrolled::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210262)

<a id="sym-210715"></a>

## UAnimGenBehavior_Uncontrolled::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 73 · prototype

```
UE_API void UAnimGenBehavior_Uncontrolled::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210263)

<a id="sym-210716"></a>

## UAnimGenBehavior_TrajectoryFollow::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 117 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_TrajectoryFollow::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210264)

<a id="sym-210717"></a>

## UAnimGenBehavior_TrajectoryFollow::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 119 · prototype

```
UE_API void UAnimGenBehavior_TrajectoryFollow::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210265)

<a id="sym-210718"></a>

## UAnimGenBehavior_TrajectoryFollow::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 121 · prototype

```
UE_API void UAnimGenBehavior_TrajectoryFollow::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210266)

<a id="sym-210719"></a>

## UAnimGenBehavior_VelocityFollow::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 149 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_VelocityFollow::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210267)

<a id="sym-210720"></a>

## UAnimGenBehavior_VelocityFollow::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 151 · prototype

```
UE_API void UAnimGenBehavior_VelocityFollow::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210268)

<a id="sym-210721"></a>

## UAnimGenBehavior_VelocityFollow::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 153 · prototype

```
UE_API void UAnimGenBehavior_VelocityFollow::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210269)

<a id="sym-210722"></a>

## UAnimGenBehavior_MoveToTarget::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 181 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_MoveToTarget::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210270)

<a id="sym-210723"></a>

## UAnimGenBehavior_MoveToTarget::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 183 · prototype

```
UE_API void UAnimGenBehavior_MoveToTarget::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210271)

<a id="sym-210724"></a>

## UAnimGenBehavior_MoveToTarget::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 185 · prototype

```
UE_API void UAnimGenBehavior_MoveToTarget::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210272)

<a id="sym-210725"></a>

## UAnimGenBehavior_TrajectoryInteraction::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 258 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_TrajectoryInteraction::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210273)

<a id="sym-210726"></a>

## UAnimGenBehavior_TrajectoryInteraction::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 260 · prototype

```
UE_API void UAnimGenBehavior_TrajectoryInteraction::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210274)

<a id="sym-210727"></a>

## UAnimGenBehavior_TrajectoryInteraction::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 262 · prototype

```
UE_API void UAnimGenBehavior_TrajectoryInteraction::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210275)

<a id="sym-210728"></a>

## UAnimGenBehavior_Tagged::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 308 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_Tagged::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210276)

<a id="sym-210729"></a>

## UAnimGenBehavior_Tagged::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 310 · prototype

```
UE_API void UAnimGenBehavior_Tagged::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210277)

<a id="sym-210730"></a>

## UAnimGenBehavior_Tagged::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 312 · prototype

```
UE_API void UAnimGenBehavior_Tagged::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210278)

<a id="sym-210731"></a>

## UAnimGenBehavior_Optional::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 354 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_Optional::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210279)

<a id="sym-210732"></a>

## UAnimGenBehavior_Optional::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 356 · prototype

```
UE_API void UAnimGenBehavior_Optional::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210280)

<a id="sym-210733"></a>

## UAnimGenBehavior_Optional::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 358 · prototype

```
UE_API void UAnimGenBehavior_Optional::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210281)

<a id="sym-210734"></a>

## UAnimGenBehavior_Encoded::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 408 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_Encoded::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210282)

<a id="sym-210735"></a>

## UAnimGenBehavior_Encoded::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 410 · prototype

```
UE_API void UAnimGenBehavior_Encoded::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210283)

<a id="sym-210736"></a>

## UAnimGenBehavior_Encoded::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 412 · prototype

```
UE_API void UAnimGenBehavior_Encoded::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210284)

<a id="sym-210737"></a>

## UAnimGenBehavior_Multi::SpecifyControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 471 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenBehavior_Multi::SpecifyControl_Implementation(FAnimGenControlSchema & InControlSchema) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210285)

<a id="sym-210738"></a>

## UAnimGenBehavior_Multi::MakeControlSets_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 473 · prototype

```
UE_API void UAnimGenBehavior_Multi::MakeControlSets_Implementation(TArray<FAnimGenControlSet> & OutControlSets,FAnimGenControlObject & InControlObject,const UAnimDatabase * InDatabase,const FAnimDatabaseFrameRanges & InFrameRanges) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210286)

<a id="sym-210739"></a>

## UAnimGenBehavior_Multi::DrawDebugControl_Implementation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 475 · prototype

```
UE_API void UAnimGenBehavior_Multi::DrawDebugControl_Implementation(const FDebugDrawer & Drawer,const FDebugDrawer & CanvasDrawer,const FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement InControlObjectElement,const FAnimDatabasePoseState & InPoseState,const UAnimDatabase * InDatabase,const UAnimGenAutoEncoder * InAutoEncoder,const int32 CharacterIdx,const int32 SequenceIdx,const float SequenceTime,const int32 RangeStart,const int32 RangeLength,const FLinearColor & IdentifierColor) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210287)

<a id="sym-210740"></a>

## UAnimGenBehaviorLibrary::MakeUncontrolledBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 503 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeUncontrolledBehaviorControl(FAnimGenControlObject & InControlObject)
```

[Разбор связанной реализации](symbols-0211.md#sym-210288)

Комментарий исходника

```
Make a control object element for the Uncontrolled Behavior
```

<a id="sym-210741"></a>

## UAnimGenBehaviorLibrary::MakeIdleBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 507 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeIdleBehaviorControl(FAnimGenControlObject & InControlObject)
```

[Разбор связанной реализации](symbols-0211.md#sym-210289)

Комментарий исходника

```
Make a control object element for the Idle Behavior
```

<a id="sym-210742"></a>

## UAnimGenBehaviorLibrary::MakeTrajectoryFollowBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 511 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTrajectoryFollowBehaviorControl(FAnimGenControlObject & InControlObject,const FTransformTrajectory & TransformTrajectory,const FTransform & RootBoneTransform,const int32 InTrajectorySampleNum=4,const float InTrajectoryFutureTime=1.0f,const float InTrajectoryPastTime=0.0f,const FVector InTrajectoryForwardVector=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0211.md#sym-210290)

Комментарий исходника

```
Make a control object element for the Trajectory Following Behavior
```

<a id="sym-210743"></a>

## UAnimGenBehaviorLibrary::MakeMoveToTargetBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 522 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeMoveToTargetBehaviorControl(FAnimGenControlObject & InControlObject,const FVector TargetLocation,const FVector TargetDirection,const bool bUseTargetDirection,const FTransform & RootBoneTransform)
```

[Разбор связанной реализации](symbols-0211.md#sym-210291)

Комментарий исходника

```
Make a control object element for the Move To Target Behavior
```

<a id="sym-210744"></a>

## UAnimGenBehaviorLibrary::MakeTrajectoryInteractionBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 531 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTrajectoryInteractionBehaviorControl(FAnimGenControlObject & InControlObject,const FTransformTrajectory & TransformTrajectory,const FTransform & RootBoneTransform,const FVector InteractionLocation=FVector::ZeroVector,const FVector InteractionDirection=FVector::ForwardVector,const bool bInteractionActive=false,const int32 InTrajectorySampleNum=4,const float InTrajectoryFutureTime=1.0f,const float InTrajectoryPastTime=0.0f,const FVector InTrajectoryForwardVector=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0211.md#sym-210292)

Комментарий исходника

```
Make a control object element for the Trajectory Interaction Behavior
```

<a id="sym-210745"></a>

## UAnimGenBehaviorLibrary::MakeTaggedBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 545 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTaggedBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const TArray<FName> & DesiredTags)
```

[Разбор связанной реализации](symbols-0211.md#sym-210293)

Комментарий исходника

```
Make a control object element for the Tagged Behavior
```

<a id="sym-210746"></a>

## UAnimGenBehaviorLibrary::MakeTaggedBehaviorControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 550 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeTaggedBehaviorControlFromArrayView(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const TArrayView<const FName> DesiredTags)
```

[Разбор связанной реализации](symbols-0211.md#sym-210294)

<a id="sym-210747"></a>

## UAnimGenBehaviorLibrary::MakeMultiBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 557 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeMultiBehaviorControl(FAnimGenControlObject & InControlObject,const FName Behavior,const FAnimGenControlObjectElement & BehaviorControlElement)
```

[Разбор связанной реализации](symbols-0211.md#sym-210299)

Комментарий исходника

```
Make a control object element for the Multi Behavior
```

<a id="sym-210748"></a>

## UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 564 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement)
```

[Разбор связанной реализации](symbols-0211.md#sym-210295)

Комментарий исходника

```
Make a valid control object element for the Optional Behavior
```

<a id="sym-210749"></a>

## UAnimGenBehaviorLibrary::MakeNullOptionalBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 570 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeNullOptionalBehaviorControl(FAnimGenControlObject & InControlObject)
```

[Разбор связанной реализации](symbols-0211.md#sym-210296)

Комментарий исходника

```
Make a null control object element for the Optional Behavior
```

<a id="sym-210750"></a>

## UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControlOnCondition

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 574 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeValidOptionalBehaviorControlOnCondition(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement,const bool bCondition)
```

[Разбор связанной реализации](symbols-0211.md#sym-210298)

<a id="sym-210751"></a>

## UAnimGenBehaviorLibrary::MakeEncodedBehaviorControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 581 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenBehaviorLibrary::MakeEncodedBehaviorControl(FAnimGenControlObject & InControlObject,const FAnimGenControlObjectElement & BehaviorControlElement)
```

[Разбор связанной реализации](symbols-0211.md#sym-210297)

Комментарий исходника

```
Make a control object element for the Encoded Behavior
```

<a id="sym-210752"></a>

## UAnimGenBehaviorLibrary::ProjectOntoFloor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 589 · prototype

```
UE_API FVector UAnimGenBehaviorLibrary::ProjectOntoFloor(const FVector Location,const float FloorHeight=0.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210300)

Комментарий исходника

```
Projects a location onto the floor plane given by the provided height
```

<a id="sym-210753"></a>

## UAnimGenBehaviorLibrary::ClampToMaxDistanceFromVector

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 593 · prototype

```
UE_API FVector UAnimGenBehaviorLibrary::ClampToMaxDistanceFromVector(const FVector InVector,const FVector FromVector,const float MaxDistance=100.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210301)

Комментарий исходника

```
Clamps one vector to some maximum distance from another vector
```

<a id="sym-210754"></a>

## UAnimGenBehaviorLibrary::ApplyStickDeadzoneAndSensitivity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 600 · prototype

```
UE_API void UAnimGenBehaviorLibrary::ApplyStickDeadzoneAndSensitivity(FVector & OutAxis,FVector & OutDirection,float & OutLength,bool & bOutNotInDeadzone,const FVector Axis,const float Deadzone=0.2f,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210302)

Комментарий исходника

```
Apply proper dead-zone and sensitivity treatment to stick input
```

<a id="sym-210755"></a>

## UAnimGenBehaviorLibrary::ApplyTriggerSensitivity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 611 · prototype

```
UE_API float UAnimGenBehaviorLibrary::ApplyTriggerSensitivity(const float Trigger,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210305)

Комментарий исходника

```
Apply sensitivity to a trigger value
```

<a id="sym-210756"></a>

## UAnimGenBehaviorLibrary::IsStickNotInDeadzone

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 615 · prototype

```
UE_API bool UAnimGenBehaviorLibrary::IsStickNotInDeadzone(const FVector Axis,const float Deadzone=0.2f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210303)

Комментарий исходника

```
Check if the stick is not in the deadzone
```

<a id="sym-210757"></a>

## UAnimGenBehaviorLibrary::IsStickInDeadzone

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 619 · prototype

```
UE_API bool UAnimGenBehaviorLibrary::IsStickInDeadzone(const FVector Axis,const float Deadzone=0.2f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210304)

Комментарий исходника

```
Check if the stick is in the deadzone
```

<a id="sym-210758"></a>

## UAnimGenBehaviorLibrary::DesiredDirectionToRotation

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 623 · prototype

```
UE_API FRotator UAnimGenBehaviorLibrary::DesiredDirectionToRotation(const FVector Direction)
```

[Разбор связанной реализации](symbols-0211.md#sym-210307)

Комментарий исходника

```
Convert a desired direction to a desired rotation
```

<a id="sym-210759"></a>

## UAnimGenBehaviorLibrary::DesiredDirectionToRotationQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 627 · prototype

```
UE_API FQuat UAnimGenBehaviorLibrary::DesiredDirectionToRotationQuat(const FVector Direction)
```

[Разбор связанной реализации](symbols-0211.md#sym-210308)

Комментарий исходника

```
Convert a desired direction to a desired rotation quaternion
```

<a id="sym-210760"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityFromAxis

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 631 · prototype

```
UE_API void UAnimGenBehaviorLibrary::UpdateDesiredVelocityFromAxis(FVector & DesiredVelocity,const FVector Axis,const float VelocitySpeed=150.0f,const float Deadzone=0.2f,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210306)

Комментарий исходника

```
Update the desired velocity from a stick axis
```

<a id="sym-210761"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredRotationFromAxis

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 640 · prototype

```
UE_API void UAnimGenBehaviorLibrary::UpdateDesiredRotationFromAxis(FRotator & DesiredRotation,const FVector Axis,const float Deadzone=0.2f,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210309)

Комментарий исходника

```
Update the desired rotation from a stick axis
```

<a id="sym-210762"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxes

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 648 · prototype

```
UE_API void UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxes(FVector & DesiredVelocity,FRotator & DesiredRotation,const FVector VelocityAxis,const FVector FacingAxis,const float VelocitySpeed=150.0f,const float Deadzone=0.2f,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210310)

Комментарий исходника

```
Update the desired velocity and rotation from two stick axes
```

<a id="sym-210763"></a>

## UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 659 · prototype

```
UE_API void UAnimGenBehaviorLibrary::UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger(FVector & DesiredVelocity,FRotator & DesiredRotation,const FRotator CameraYawRotation,const FVector VelocityAxis,const float FacingTrigger,const float MinimumSpeed=75.0f,const float MaximumSpeed=150.0f,const float Deadzone=0.2f,const float Sensitivity=2.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210311)

Комментарий исходника

```
Update the desired velocity and rotation from a stick axes and camera trigger
```

<a id="sym-210764"></a>

## UAnimGenBehaviorLibrary::FindNearestIndexInFloatArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 672 · prototype

```
UE_API int32 UAnimGenBehaviorLibrary::FindNearestIndexInFloatArray(const TArray<float> & Values,const float Value)
```

[Разбор связанной реализации](symbols-0211.md#sym-210312)

Комментарий исходника

```
Find the index of the most similar value in an array of floats
```

<a id="sym-210765"></a>

## UAnimGenBehaviorLibrary::CycleNameInArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 676 · prototype

```
UE_API FName UAnimGenBehaviorLibrary::CycleNameInArray(const TArray<FName> & Names,const FName CurrentName,const int32 Steps=1)
```

[Разбор связанной реализации](symbols-0211.md#sym-210313)

Комментарий исходника

```
Cycle through an array of names and return the current name
```

<a id="sym-210766"></a>

## UAnimGenBehaviorLibrary::CycleNameInArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 677 · prototype

```
UE_API FName UAnimGenBehaviorLibrary::CycleNameInArrayView(const TArrayView<const FName> Names,const FName CurrentName,const int32 Steps=1)
```

[Разбор связанной реализации](symbols-0211.md#sym-210314)

<a id="sym-210767"></a>

## UAnimGenBehaviorLibrary::LocationDifferenceBelowThreshold

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 681 · prototype

```
UE_API bool UAnimGenBehaviorLibrary::LocationDifferenceBelowThreshold(const FVector CurrentLocation,const FVector TargetLocation,const float LocationThreshold=25.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210315)

Комментарий исходника

```
Check if two locations are within some distance threshold
```

<a id="sym-210768"></a>

## UAnimGenBehaviorLibrary::LocationAndDirectionDifferenceBelowThreshold

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 688 · prototype

```
UE_API bool UAnimGenBehaviorLibrary::LocationAndDirectionDifferenceBelowThreshold(const FVector CurrentLocation,const FVector CurrentDirection,const FVector TargetLocation,const FVector TargetDirection,const float LocationThreshold=25.0f,const float DirectionThresoldAngle=10.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210316)

Комментарий исходника

```
Check if locations and directions are within some distance and angle threshold (in degrees)
```

<a id="sym-210769"></a>

## UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocity

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 700 · prototype

```
UE_API FVector UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocity(const FVector Velocity,const TArray<AActor * > & Actors,const AActor * SelfActor,const float MinAvoidanceRadius=25.0f,const float MaxAvoidanceRadius=150.0f,const float AvoidanceVelocity=200.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210317)

Комментарий исходника

```
Applies a simple avoidance heuristic to a movement velocity
```

<a id="sym-210770"></a>

## UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocityArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 708 · prototype

```
UE_API FVector UAnimGenBehaviorLibrary::ApplySimpleAvoidanceToVelocityArrayView(const FVector Velocity,const TArrayView<AActor * const> Actors,const AActor * SelfActor,const float MinAvoidanceRadius=25.0f,const float MaxAvoidanceRadius=150.0f,const float AvoidanceVelocity=200.0f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210318)

<a id="sym-210771"></a>

## UAnimGenBehaviorLibrary::CanLookAtActor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 718 · prototype

```
UE_API bool UAnimGenBehaviorLibrary::CanLookAtActor(const FVector LookAtDirection,const AActor * Actor,const AActor * SelfActor,const float DistanceThreshold=200.0f,const float DotAngleThreshold=0.75f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210319)

Комментарий исходника

```
Checks if an actor can look at another actor according to some distance and angle thresholds
```

<a id="sym-210772"></a>

## UAnimGenBehaviorLibrary::FindLookAtActor

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 727 · prototype

```
UE_API AActor * UAnimGenBehaviorLibrary::FindLookAtActor(const FVector LookAtDirection,const TArray<AActor * > & Actors,const AActor * SelfActor,const float DistanceThreshold=200.0f,const float DotAngleThreshold=0.75f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210320)

Комментарий исходника

```
Finds an actor to look-at according to some distance and angle thresholds
```

<a id="sym-210773"></a>

## UAnimGenBehaviorLibrary::FindLookAtActorArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenBehavior.h, строка 734 · prototype

```
UE_API AActor * UAnimGenBehaviorLibrary::FindLookAtActorArrayView(const FVector LookAtDirection,const TArray<AActor * > & Actors,const AActor * SelfActor,const float DistanceThreshold=200.0f,const float DotAngleThreshold=0.75f)
```

[Разбор связанной реализации](symbols-0211.md#sym-210321)

<a id="sym-210774"></a>

## FAnimGenControlSchemaElement::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 32 · prototype

```
UE_API bool FAnimGenControlSchemaElement::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0211.md#sym-210337)

Комментарий исходника

```
Custom Serialization
```

<a id="sym-210775"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 37 · prototype

```
UE_API bool operator ==(const FAnimGenControlSchemaElement & Lhs,const FAnimGenControlSchemaElement & Rhs)
```

[Разбор связанной реализации](symbols-0211.md#sym-210339)

<a id="sym-210776"></a>

## GetTypeHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 39 · prototype

```
UE_API uint32 GetTypeHash(const FAnimGenControlSchemaElement & Element)
```

[Разбор связанной реализации](symbols-0211.md#sym-210341)

<a id="sym-210777"></a>

## FAnimGenControlObjectElement::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 58 · prototype

```
UE_API bool FAnimGenControlObjectElement::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0211.md#sym-210338)

Комментарий исходника

```
Custom Serialization
```

<a id="sym-210778"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 63 · prototype

```
UE_API bool operator ==(const FAnimGenControlObjectElement & Lhs,const FAnimGenControlObjectElement & Rhs)
```

[Разбор связанной реализации](symbols-0211.md#sym-210340)

<a id="sym-210779"></a>

## GetTypeHash

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 65 · prototype

```
UE_API uint32 GetTypeHash(const FAnimGenControlObjectElement & Element)
```

[Разбор связанной реализации](symbols-0211.md#sym-210342)

<a id="sym-210780"></a>

## UE::AnimGen::FSpinLockScope::FSpinLockScope

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 96 · function

```
UE_NODISCARD_CTOR UE::AnimGen::FSpinLockScope::FSpinLockScope(FSpinLock & InLock)
```

Передаёт управление Lock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 96–100

```
99 Вызывает Lock.Lock()
```

<a id="sym-210781"></a>

## UE::AnimGen::FSpinLockScope::~FSpinLockScope

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 102 · function

```
UE::AnimGen::FSpinLockScope::~FSpinLockScope()
```

Передаёт управление Lock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Lock.Unlock()
```

<a id="sym-210782"></a>

## UE::AnimGen::FSpinLockScope::UE_NONCOPYABLE

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 110 · prototype

```
UE::AnimGen::FSpinLockScope::UE_NONCOPYABLE(FSpinLockScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-210783"></a>

## FAnimGenControlSchema::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 121 · prototype

```
UE_API bool FAnimGenControlSchema::IsValid() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210327)

Комментарий исходника

```
Check if the schema is valid
```

<a id="sym-210784"></a>

## FAnimGenControlSchema::IsElementValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 124 · prototype

```
UE_API bool FAnimGenControlSchema::IsElementValid(const FAnimGenControlSchemaElement & Element) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210328)

Комментарий исходника

```
Check if the given element is valid for this schema
```

<a id="sym-210785"></a>

## FAnimGenControlSchema::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 127 · prototype

```
UE_API void FAnimGenControlSchema::Invalidate()
```

[Разбор связанной реализации](symbols-0211.md#sym-210329)

Комментарий исходника

```
Invalidate the schema
```

<a id="sym-210786"></a>

## FAnimGenControlSchema::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 130 · prototype

```
UE_API bool FAnimGenControlSchema::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0211.md#sym-210334)

Комментарий исходника

```
Custom Serialization
```

<a id="sym-210787"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 135 · prototype

```
UE_API bool operator ==(const FAnimGenControlSchema & Lhs,const FAnimGenControlSchema & Rhs)
```

[Разбор связанной реализации](symbols-0211.md#sym-210333)

<a id="sym-210788"></a>

## FAnimGenControlObject::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 154 · prototype

```
UE_API bool FAnimGenControlObject::IsValid() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210330)

Комментарий исходника

```
Check if the control object is valid
```

<a id="sym-210789"></a>

## FAnimGenControlObject::IsElementValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 157 · prototype

```
UE_API bool FAnimGenControlObject::IsElementValid(const FAnimGenControlObjectElement & Element) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210331)

Комментарий исходника

```
Check if the given element is valid for this control object
```

<a id="sym-210790"></a>

## FAnimGenControlObject::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 160 · prototype

```
UE_API void FAnimGenControlObject::Invalidate()
```

[Разбор связанной реализации](symbols-0211.md#sym-210332)

Комментарий исходника

```
Invalidate the control object
```

<a id="sym-210791"></a>

## FAnimGenControlObject::Serialize

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 163 · prototype

```
UE_API bool FAnimGenControlObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0211.md#sym-210336)

Комментарий исходника

```
Custom Serialization
```

<a id="sym-210792"></a>

## operator ==

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 168 · prototype

```
UE_API bool operator ==(const FAnimGenControlObject & Lhs,const FAnimGenControlObject & Rhs)
```

[Разбор связанной реализации](symbols-0211.md#sym-210335)

<a id="sym-210793"></a>

## FAnimGenControlSet::GetControls

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 213 · prototype

```
UE_API TArrayView<const FAnimGenControlObjectElement> FAnimGenControlSet::GetControls() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210343)

Комментарий исходника

```
Get the array of control object elements for this control set
```

<a id="sym-210794"></a>

## FAnimGenControlSet::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 216 · prototype

```
UE_API bool FAnimGenControlSet::IsValid() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210344)

Комментарий исходника

```
Check if this control set is valid
```

<a id="sym-210795"></a>

## FAnimGenControlSet::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 219 · prototype

```
UE_API void FAnimGenControlSet::Invalidate()
```

[Разбор связанной реализации](symbols-0211.md#sym-210345)

Комментарий исходника

```
* Invalidate this control set
```

<a id="sym-210796"></a>

## UAnimGenControls::MakeControlSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 233 · prototype

```
UE_API FAnimGenControlSchema UAnimGenControls::MakeControlSchema()
```

[Разбор связанной реализации](symbols-0211.md#sym-210346)

<a id="sym-210797"></a>

## UAnimGenControls::MakeControlObject

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 236 · prototype

```
UE_API FAnimGenControlObject UAnimGenControls::MakeControlObject()
```

[Разбор связанной реализации](symbols-0211.md#sym-210347)

<a id="sym-210798"></a>

## UAnimGenControls::ResetControlSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 239 · prototype

```
UE_API void UAnimGenControls::ResetControlSchema(FAnimGenControlSchema & Schema)
```

[Разбор связанной реализации](symbols-0211.md#sym-210348)

<a id="sym-210799"></a>

## UAnimGenControls::ResetControlObject

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 242 · prototype

```
UE_API void UAnimGenControls::ResetControlObject(FAnimGenControlObject & Object)
```

[Разбор связанной реализации](symbols-0211.md#sym-210349)

<a id="sym-210800"></a>

## UAnimGenControls::IsControlSchemaValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 245 · prototype

```
UE_API bool UAnimGenControls::IsControlSchemaValid(const FAnimGenControlSchema & Schema)
```

[Разбор связанной реализации](symbols-0211.md#sym-210350)

<a id="sym-210801"></a>

## UAnimGenControls::IsControlObjectValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 248 · prototype

```
UE_API bool UAnimGenControls::IsControlObjectValid(const FAnimGenControlObject & Object)
```

[Разбор связанной реализации](symbols-0211.md#sym-210351)

<a id="sym-210802"></a>

## UAnimGenControls::ValidateControlObjectMatchesSchema

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 251 · prototype

```
UE_API bool UAnimGenControls::ValidateControlObjectMatchesSchema(const FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement SchemaElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement ObjectElement)
```

[Разбор связанной реализации](symbols-0211.md#sym-210352)

<a id="sym-210803"></a>

## UAnimGenControls::SpecifyNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 260 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNullControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("NullControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210353)

<a id="sym-210804"></a>

## UAnimGenControls::SpecifyContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 263 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyContinuousControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210354)

<a id="sym-210805"></a>

## UAnimGenControls::SpecifyNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 266 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedExclusiveDiscreteControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210355)

<a id="sym-210806"></a>

## UAnimGenControls::SpecifyNamedExclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 267 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedExclusiveDiscreteControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210356)

<a id="sym-210807"></a>

## UAnimGenControls::SpecifyNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 270 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedInclusiveDiscreteControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210357)

<a id="sym-210808"></a>

## UAnimGenControls::SpecifyNamedInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 271 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedInclusiveDiscreteControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210358)

<a id="sym-210809"></a>

## UAnimGenControls::SpecifyExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 274 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveDiscreteControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag=TEXT ("ExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210359)

<a id="sym-210810"></a>

## UAnimGenControls::SpecifyInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 277 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveDiscreteControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210360)

<a id="sym-210811"></a>

## UAnimGenControls::SpecifyCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 280 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyCountControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("CountControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210361)

<a id="sym-210812"></a>

## UAnimGenControls::SpecifyStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 283 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210362)

<a id="sym-210813"></a>

## UAnimGenControls::SpecifyStructControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 286 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210364)

<a id="sym-210814"></a>

## UAnimGenControls::SpecifyStructControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 287 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyStructControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210365)

<a id="sym-210815"></a>

## UAnimGenControls::SpecifyExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 290 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const int32 EncodingSize=128,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210366)

<a id="sym-210816"></a>

## UAnimGenControls::SpecifyExclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 293 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const int32 EncodingSize=128,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210368)

<a id="sym-210817"></a>

## UAnimGenControls::SpecifyExclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 295 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyExclusiveUnionControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const int32 EncodingSize=128,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210369)

<a id="sym-210818"></a>

## UAnimGenControls::SpecifyInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 298 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControl(FAnimGenControlSchema & Schema,const TMap<FName,FAnimGenControlSchemaElement> & Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210370)

<a id="sym-210819"></a>

## UAnimGenControls::SpecifyInclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 301 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControlFromArrays(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const TArray<FAnimGenControlSchemaElement> & Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210372)

<a id="sym-210820"></a>

## UAnimGenControls::SpecifyInclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 302 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyInclusiveUnionControlFromArrayViews(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlSchemaElement> Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210373)

<a id="sym-210821"></a>

## UAnimGenControls::SpecifyStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 305 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyStaticArrayControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 Num,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210374)

<a id="sym-210822"></a>

## UAnimGenControls::SpecifySetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 308 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifySetControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210375)

<a id="sym-210823"></a>

## UAnimGenControls::SpecifyNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 311 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedSparseControl(FAnimGenControlSchema & Schema,const TArray<FName> & ElementNames,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210376)

<a id="sym-210824"></a>

## UAnimGenControls::SpecifyNamedSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 312 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyNamedSparseControlFromArrayView(FAnimGenControlSchema & Schema,const TArrayView<const FName> ElementNames,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210377)

<a id="sym-210825"></a>

## UAnimGenControls::SpecifySparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 315 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifySparseControl(FAnimGenControlSchema & Schema,const int32 Size,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210378)

<a id="sym-210826"></a>

## UAnimGenControls::SpecifyPairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 318 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyPairControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Key,const FAnimGenControlSchemaElement Value,const FName Tag=TEXT ("PairControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210379)

<a id="sym-210827"></a>

## UAnimGenControls::SpecifyArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 321 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyArrayControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210380)

<a id="sym-210828"></a>

## UAnimGenControls::SpecifyMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 324 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyMapControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement KeyElement,const FAnimGenControlSchemaElement ValueElement,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210381)

<a id="sym-210829"></a>

## UAnimGenControls::SpecifyEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 327 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyEnumControl(FAnimGenControlSchema & Schema,const UEnum * Enum,const FName Tag=TEXT ("EnumControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210382)

<a id="sym-210830"></a>

## UAnimGenControls::SpecifyBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 330 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyBitmaskControl(FAnimGenControlSchema & Schema,const UEnum * Enum,const FName Tag=TEXT ("BitmaskControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210383)

<a id="sym-210831"></a>

## UAnimGenControls::SpecifyOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 333 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyOptionalControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 EncodingSize=128,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210384)

<a id="sym-210832"></a>

## UAnimGenControls::SpecifyEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 336 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyEitherControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement A,const FAnimGenControlSchemaElement B,const int32 EncodingSize=128,const FName Tag=TEXT ("EitherControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210385)

<a id="sym-210833"></a>

## UAnimGenControls::SpecifyEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 339 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyEncodingControl(FAnimGenControlSchema & Schema,const FAnimGenControlSchemaElement Element,const int32 EncodingSize=128,const int32 HiddenLayerNum=1,const EAnimGenActivationFunction ActivationFunction=EAnimGenActivationFunction::ELU,const FName Tag=TEXT ("EncodingControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210386)

<a id="sym-210834"></a>

## UAnimGenControls::SpecifyBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 342 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyBoolControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210387)

<a id="sym-210835"></a>

## UAnimGenControls::SpecifyFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 345 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyFloatControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("FloatControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210388)

<a id="sym-210836"></a>

## UAnimGenControls::SpecifyLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 348 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210389)

<a id="sym-210837"></a>

## UAnimGenControls::SpecifyRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 351 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyRotationControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210390)

<a id="sym-210838"></a>

## UAnimGenControls::SpecifyScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 354 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyScaleControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("ScaleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210391)

<a id="sym-210839"></a>

## UAnimGenControls::SpecifyTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 357 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyTransformControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("TransformControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210392)

<a id="sym-210840"></a>

## UAnimGenControls::SpecifyAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 360 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyAngleControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("AngleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210393)

<a id="sym-210841"></a>

## UAnimGenControls::SpecifyLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 363 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyLinearVelocityControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210394)

<a id="sym-210842"></a>

## UAnimGenControls::SpecifyAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 366 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyAngularVelocityControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210395)

<a id="sym-210843"></a>

## UAnimGenControls::SpecifyDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 369 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyDirectionControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210396)

<a id="sym-210844"></a>

## UAnimGenControls::SpecifyTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 372 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyTimeControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("TimeControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210397)

<a id="sym-210845"></a>

## UAnimGenControls::SpecifyLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 376 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationsStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210398)

<a id="sym-210846"></a>

## UAnimGenControls::SpecifyLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 379 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyLinearVelocitiesStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210399)

<a id="sym-210847"></a>

## UAnimGenControls::SpecifyDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 382 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyDirectionsStaticArrayControl(FAnimGenControlSchema & Schema,const int32 Num,const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210400)

<a id="sym-210848"></a>

## UAnimGenControls::SpecifyPoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 386 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyPoseControl(FAnimGenControlSchema & Schema,const int32 BoneNum,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210401)

<a id="sym-210849"></a>

## UAnimGenControls::SpecifyTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 389 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyTrajectoryControl(FAnimGenControlSchema & Schema,const int32 TrajectorySampleNum,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210402)

<a id="sym-210850"></a>

## UAnimGenControls::SpecifyLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 392 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyLocationTrajectoryControl(FAnimGenControlSchema & Schema,const int32 TrajectorySampleNum,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210403)

<a id="sym-210851"></a>

## UAnimGenControls::SpecifyEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 396 · prototype

```
UE_API FAnimGenControlSchemaElement UAnimGenControls::SpecifyEventControl(FAnimGenControlSchema & Schema,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210404)

<a id="sym-210852"></a>

## UAnimGenControls::MakeNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 402 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNullControl(FAnimGenControlObject & Object,const FName Tag=TEXT ("NullControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210405)

<a id="sym-210853"></a>

## UAnimGenControls::MakeContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 405 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeContinuousControl(FAnimGenControlObject & Object,const TArray<float> & Values,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210406)

<a id="sym-210854"></a>

## UAnimGenControls::MakeContinuousControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 406 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeContinuousControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const float> Values,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210407)

<a id="sym-210855"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 409 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNamedExclusiveDiscreteControl(FAnimGenControlObject & Object,const FName ElementName,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210408)

<a id="sym-210856"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 412 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNamedInclusiveDiscreteControl(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210409)

<a id="sym-210857"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 413 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNamedInclusiveDiscreteControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210410)

<a id="sym-210858"></a>

## UAnimGenControls::MakeExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 416 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeExclusiveDiscreteControl(FAnimGenControlObject & Object,const int32 DiscreteIndex,const FName Tag=TEXT ("ExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210411)

<a id="sym-210859"></a>

## UAnimGenControls::MakeInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 419 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveDiscreteControl(FAnimGenControlObject & Object,const TArray<int32> & DiscreteIndices,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210412)

<a id="sym-210860"></a>

## UAnimGenControls::MakeInclusiveDiscreteControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 420 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveDiscreteControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const int32> DiscreteIndices,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210413)

<a id="sym-210861"></a>

## UAnimGenControls::MakeCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 423 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeCountControl(FAnimGenControlObject & Object,const int32 Num,const int32 MaxNum,const FName Tag=TEXT ("CountControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210414)

<a id="sym-210862"></a>

## UAnimGenControls::MakeStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 426 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeStructControl(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210415)

<a id="sym-210863"></a>

## UAnimGenControls::MakeStructControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 429 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeStructControlFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210416)

<a id="sym-210864"></a>

## UAnimGenControls::MakeStructControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 430 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeStructControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210417)

<a id="sym-210865"></a>

## UAnimGenControls::MakeExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 433 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeExclusiveUnionControl(FAnimGenControlObject & Object,const FName ElementName,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210418)

<a id="sym-210866"></a>

## UAnimGenControls::MakeInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 436 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControl(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210419)

<a id="sym-210867"></a>

## UAnimGenControls::MakeInclusiveUnionControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 439 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControlFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210420)

<a id="sym-210868"></a>

## UAnimGenControls::MakeInclusiveUnionControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 440 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeInclusiveUnionControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210421)

<a id="sym-210869"></a>

## UAnimGenControls::MakeStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 443 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeStaticArrayControl(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210422)

<a id="sym-210870"></a>

## UAnimGenControls::MakeStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 444 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210423)

<a id="sym-210871"></a>

## UAnimGenControls::MakeSetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 447 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeSetControl(FAnimGenControlObject & Object,const TSet<FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210424)

<a id="sym-210872"></a>

## UAnimGenControls::MakeSetControlFromArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 450 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeSetControlFromArray(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210425)

<a id="sym-210873"></a>

## UAnimGenControls::MakeSetControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 451 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeSetControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210426)

<a id="sym-210874"></a>

## UAnimGenControls::MakeNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 454 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNamedSparseControl(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,const TArray<float> & ElementValues,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210427)

<a id="sym-210875"></a>

## UAnimGenControls::MakeNamedSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 455 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeNamedSparseControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,const TArrayView<const float> ElementValues,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210428)

<a id="sym-210876"></a>

## UAnimGenControls::MakeSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 458 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeSparseControl(FAnimGenControlObject & Object,const TArray<int32> & Indices,const TArray<float> & Values,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210429)

<a id="sym-210877"></a>

## UAnimGenControls::MakeSparseControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 459 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeSparseControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const int32> Indices,const TArrayView<const float> Values,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210430)

<a id="sym-210878"></a>

## UAnimGenControls::MakePairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 463 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakePairControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Key,const FAnimGenControlObjectElement Value,const FName Tag=TEXT ("PairControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210431)

<a id="sym-210879"></a>

## UAnimGenControls::MakeArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 466 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeArrayControl(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Elements,const int32 MaxNum,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210432)

<a id="sym-210880"></a>

## UAnimGenControls::MakeArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 467 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Elements,const int32 MaxNum,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210433)

<a id="sym-210881"></a>

## UAnimGenControls::MakeMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 470 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeMapControl(FAnimGenControlObject & Object,const TMap<FAnimGenControlObjectElement,FAnimGenControlObjectElement> & Map,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210434)

<a id="sym-210882"></a>

## UAnimGenControls::MakeMapControlFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 473 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeMapControlFromArrays(FAnimGenControlObject & Object,const TArray<FAnimGenControlObjectElement> & Keys,const TArray<FAnimGenControlObjectElement> & Values,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210435)

<a id="sym-210883"></a>

## UAnimGenControls::MakeMapControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 474 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeMapControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlObjectElement> Keys,const TArrayView<const FAnimGenControlObjectElement> Values,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210436)

<a id="sym-210884"></a>

## UAnimGenControls::MakeEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 477 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEnumControl(FAnimGenControlObject & Object,const UEnum * Enum,const uint8 EnumValue,const FName Tag=TEXT ("EnumControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210437)

<a id="sym-210885"></a>

## UAnimGenControls::MakeBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 480 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeBitmaskControl(FAnimGenControlObject & Object,const UEnum * Enum,const int32 BitmaskValue,const FName Tag=TEXT ("BitmaskControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210438)

<a id="sym-210886"></a>

## UAnimGenControls::MakeOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 483 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const EAnimGenOptionalControl Option,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210439)

<a id="sym-210887"></a>

## UAnimGenControls::MakeOptionalNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 486 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeOptionalNullControl(FAnimGenControlObject & Object,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210440)

<a id="sym-210888"></a>

## UAnimGenControls::MakeOptionalValidControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 489 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeOptionalValidControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210441)

<a id="sym-210889"></a>

## UAnimGenControls::MakeOptionalControlOnCondition

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 492 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControlOnCondition(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const bool bCondition,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210442)

<a id="sym-210890"></a>

## UAnimGenControls::MakeOptionalControlOnConditionWithFunction

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 493 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeOptionalControlOnConditionWithFunction(FAnimGenControlObject & Object,TFunctionRef<FAnimGenControlObjectElement (FAnimGenControlObject &)> ElementFunction,const bool bCondition,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210443)

<a id="sym-210891"></a>

## UAnimGenControls::MakeEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 496 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEitherControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const EAnimGenEitherControl Either,const FName Tag=TEXT ("EitherControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210444)

<a id="sym-210892"></a>

## UAnimGenControls::MakeEitherAControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 499 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEitherAControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement A,const FName Tag=TEXT ("EitherControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210445)

<a id="sym-210893"></a>

## UAnimGenControls::MakeEitherBControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 502 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEitherBControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement B,const FName Tag=TEXT ("EitherControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210446)

<a id="sym-210894"></a>

## UAnimGenControls::MakeEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 505 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEncodingControl(FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("EncodingControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210447)

<a id="sym-210895"></a>

## UAnimGenControls::MakeBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 508 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeBoolControl(FAnimGenControlObject & Object,const bool bValue,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210448)

<a id="sym-210896"></a>

## UAnimGenControls::MakeFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 511 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeFloatControl(FAnimGenControlObject & Object,const float Value,const FName Tag=TEXT ("FloatControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210449)

<a id="sym-210897"></a>

## UAnimGenControls::MakeLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 514 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationControl(FAnimGenControlObject & Object,const FVector Location,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210450)

<a id="sym-210898"></a>

## UAnimGenControls::MakeRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 517 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeRotationControl(FAnimGenControlObject & Object,const FRotator Rotation,const FRotator RelativeRotation=FRotator::ZeroRotator,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210451)

<a id="sym-210899"></a>

## UAnimGenControls::MakeRotationControlFromQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 520 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeRotationControlFromQuat(FAnimGenControlObject & Object,const FQuat Rotation,const FQuat RelativeRotation,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210452)

<a id="sym-210900"></a>

## UAnimGenControls::MakeScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 523 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeScaleControl(FAnimGenControlObject & Object,const FVector Scale,const FVector RelativeScale=FVector (1,1,1),const FName Tag=TEXT ("ScaleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210453)

<a id="sym-210901"></a>

## UAnimGenControls::MakeTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 526 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeTransformControl(FAnimGenControlObject & Object,const FTransform Transform,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TransformControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210454)

<a id="sym-210902"></a>

## UAnimGenControls::MakeAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 529 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeAngleControl(FAnimGenControlObject & Object,const float Angle,const float RelativeAngle=0.0f,const FName Tag=TEXT ("AngleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210455)

<a id="sym-210903"></a>

## UAnimGenControls::MakeAngleControlRadians

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 532 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeAngleControlRadians(FAnimGenControlObject & Object,const float Angle,const float RelativeAngle=0.0f,const FName Tag=TEXT ("AngleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210456)

<a id="sym-210904"></a>

## UAnimGenControls::MakeLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 535 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocityControl(FAnimGenControlObject & Object,const FVector LinearVelocity,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210457)

<a id="sym-210905"></a>

## UAnimGenControls::MakeAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 538 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeAngularVelocityControl(FAnimGenControlObject & Object,const FVector AngularVelocity,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210458)

<a id="sym-210906"></a>

## UAnimGenControls::MakeDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 541 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeDirectionControl(FAnimGenControlObject & Object,const FVector Direction,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210459)

<a id="sym-210907"></a>

## UAnimGenControls::MakeTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 544 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeTimeControl(FAnimGenControlObject & Object,const float Time,const float RelativeTime=0.0f,const FName Tag=TEXT ("TimeControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210460)

<a id="sym-210908"></a>

## UAnimGenControls::MakeLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 548 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationsStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210461)

<a id="sym-210909"></a>

## UAnimGenControls::MakeLocationsStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 549 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationsStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210462)

<a id="sym-210910"></a>

## UAnimGenControls::MakeLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 552 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocitiesStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & LinearVelocities,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210463)

<a id="sym-210911"></a>

## UAnimGenControls::MakeLinearVelocitiesStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 553 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLinearVelocitiesStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> LinearVelocities,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210464)

<a id="sym-210912"></a>

## UAnimGenControls::MakeDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 556 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeDirectionsStaticArrayControl(FAnimGenControlObject & Object,const TArray<FVector> & Directions,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210465)

<a id="sym-210913"></a>

## UAnimGenControls::MakeDirectionsStaticArrayControlFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 557 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeDirectionsStaticArrayControlFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210466)

<a id="sym-210914"></a>

## UAnimGenControls::MakePoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 560 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakePoseControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const TArray<FVector> & LinearVelocities,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210467)

<a id="sym-210915"></a>

## UAnimGenControls::MakePoseControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 561 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const TArrayView<const FVector> LinearVelocities,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210468)

<a id="sym-210916"></a>

## UAnimGenControls::MakePoseControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 564 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromPoseState(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const TArray<int32> & BoneIndices,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210469)

<a id="sym-210917"></a>

## UAnimGenControls::MakePoseControlFromPoseStateArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 565 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakePoseControlFromPoseStateArrayViews(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const TArrayView<const int32> BoneIndices,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210470)

<a id="sym-210918"></a>

## UAnimGenControls::MakeTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 568 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const TArray<FVector> & Directions,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210471)

<a id="sym-210919"></a>

## UAnimGenControls::MakeTrajectoryControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 569 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210473)

<a id="sym-210920"></a>

## UAnimGenControls::MakeLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 572 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControl(FAnimGenControlObject & Object,const TArray<FVector> & Locations,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210472)

<a id="sym-210921"></a>

## UAnimGenControls::MakeLocationTrajectoryControlFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 573 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControlFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FVector> Locations,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210474)

<a id="sym-210922"></a>

## UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 576 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeTrajectoryControlFromTransformTrajectory(FAnimGenControlObject & Object,const FTransformTrajectory & TransformTrajectory,const FTransform & RelativeTransform=FTransform (),const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector ForwardVector=FVector (0,1,0),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210475)

<a id="sym-210923"></a>

## UAnimGenControls::MakeLocationTrajectoryControlFromTransformTrajectory

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 579 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeLocationTrajectoryControlFromTransformTrajectory(FAnimGenControlObject & Object,const FTransformTrajectory & TransformTrajectory,const FTransform & RelativeTransform=FTransform (),const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210476)

<a id="sym-210924"></a>

## UAnimGenControls::MakeEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 582 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEventControl(FAnimGenControlObject & Object,const bool bTimeUntilEventKnown,const float TimeUntilEvent,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210477)

<a id="sym-210925"></a>

## UAnimGenControls::MakeEventControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 585 · prototype

```
UE_API FAnimGenControlObjectElement UAnimGenControls::MakeEventControlFromPoseState(FAnimGenControlObject & Object,const FAnimDatabasePoseState & PoseState,const int32 FrameAttributeIndex,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210478)

<a id="sym-210926"></a>

## UAnimGenControls::GetNullControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 590 · prototype

```
UE_API bool UAnimGenControls::GetNullControl(const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NullControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210479)

<a id="sym-210927"></a>

## UAnimGenControls::GetContinuousControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 593 · prototype

```
UE_API bool UAnimGenControls::GetContinuousControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210480)

<a id="sym-210928"></a>

## UAnimGenControls::GetContinuousControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 596 · prototype

```
UE_API bool UAnimGenControls::GetContinuousControl(TArray<float> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210481)

<a id="sym-210929"></a>

## UAnimGenControls::GetContinuousControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 597 · prototype

```
UE_API bool UAnimGenControls::GetContinuousControlToArrayView(TArrayView<float> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ContinuousControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210482)

<a id="sym-210930"></a>

## UAnimGenControls::GetNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 600 · prototype

```
UE_API bool UAnimGenControls::GetNamedExclusiveDiscreteControl(FName & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210483)

<a id="sym-210931"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 603 · prototype

```
UE_API bool UAnimGenControls::GetNamedInclusiveDiscreteControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210484)

<a id="sym-210932"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 606 · prototype

```
UE_API bool UAnimGenControls::GetNamedInclusiveDiscreteControl(TArray<FName> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210485)

<a id="sym-210933"></a>

## UAnimGenControls::GetNamedInclusiveDiscreteControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 607 · prototype

```
UE_API bool UAnimGenControls::GetNamedInclusiveDiscreteControlToArrayView(TArrayView<FName> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210486)

<a id="sym-210934"></a>

## UAnimGenControls::GetExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 610 · prototype

```
UE_API bool UAnimGenControls::GetExclusiveDiscreteControl(int32 & OutIndex,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210487)

<a id="sym-210935"></a>

## UAnimGenControls::GetInclusiveDiscreteControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 613 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveDiscreteControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210488)

<a id="sym-210936"></a>

## UAnimGenControls::GetInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 616 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveDiscreteControl(TArray<int32> & OutIndices,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210489)

<a id="sym-210937"></a>

## UAnimGenControls::GetInclusiveDiscreteControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 617 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveDiscreteControlToArrayView(TArrayView<int32> OutIndices,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210490)

<a id="sym-210938"></a>

## UAnimGenControls::GetCountControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 620 · prototype

```
UE_API bool UAnimGenControls::GetCountControl(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag=TEXT ("CountControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210491)

<a id="sym-210939"></a>

## UAnimGenControls::GetStructControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 623 · prototype

```
UE_API bool UAnimGenControls::GetStructControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210492)

<a id="sym-210940"></a>

## UAnimGenControls::GetStructControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 626 · prototype

```
UE_API bool UAnimGenControls::GetStructControl(TMap<FName,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210493)

<a id="sym-210941"></a>

## UAnimGenControls::GetStructControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 629 · prototype

```
UE_API bool UAnimGenControls::GetStructControlToArrays(TArray<FName> & OutElementNames,TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210494)

<a id="sym-210942"></a>

## UAnimGenControls::GetStructControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 630 · prototype

```
UE_API bool UAnimGenControls::GetStructControlToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210495)

<a id="sym-210943"></a>

## UAnimGenControls::GetStructControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 633 · prototype

```
UE_API bool UAnimGenControls::GetStructControlElement(FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210496)

<a id="sym-210944"></a>

## UAnimGenControls::GetExclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 636 · prototype

```
UE_API bool UAnimGenControls::GetExclusiveUnionControl(FName & OutElementName,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210497)

<a id="sym-210945"></a>

## UAnimGenControls::GetInclusiveUnionControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 639 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveUnionControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210498)

<a id="sym-210946"></a>

## UAnimGenControls::GetInclusiveUnionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 642 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveUnionControl(TMap<FName,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210499)

<a id="sym-210947"></a>

## UAnimGenControls::GetInclusiveUnionControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 645 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveUnionControlToArrays(TArray<FName> & OutElementNames,TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210500)

<a id="sym-210948"></a>

## UAnimGenControls::GetInclusiveUnionControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 646 · prototype

```
UE_API bool UAnimGenControls::GetInclusiveUnionControlToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210501)

<a id="sym-210949"></a>

## UAnimGenControls::FindInclusiveUnionControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 649 · prototype

```
UE_API bool UAnimGenControls::FindInclusiveUnionControlElement(FAnimGenControlObjectElement & OutElement,bool & bFound,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210502)

<a id="sym-210950"></a>

## UAnimGenControls::SwitchOnHasInclusiveUnionControlElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 652 · prototype

```
UE_API bool UAnimGenControls::SwitchOnHasInclusiveUnionControlElement(FAnimGenControlObjectElement & OutElement,bool & bFound,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName ElementName,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210503)

<a id="sym-210951"></a>

## UAnimGenControls::GetStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 655 · prototype

```
UE_API bool UAnimGenControls::GetStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210504)

<a id="sym-210952"></a>

## UAnimGenControls::GetStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 658 · prototype

```
UE_API bool UAnimGenControls::GetStaticArrayControl(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210505)

<a id="sym-210953"></a>

## UAnimGenControls::GetStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 659 · prototype

```
UE_API bool UAnimGenControls::GetStaticArrayControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("StaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210506)

<a id="sym-210954"></a>

## UAnimGenControls::GetSetControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 662 · prototype

```
UE_API bool UAnimGenControls::GetSetControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210507)

<a id="sym-210955"></a>

## UAnimGenControls::GetSetControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 665 · prototype

```
UE_API bool UAnimGenControls::GetSetControl(TSet<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210508)

<a id="sym-210956"></a>

## UAnimGenControls::GetSetControlToArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 668 · prototype

```
UE_API bool UAnimGenControls::GetSetControlToArray(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210509)

<a id="sym-210957"></a>

## UAnimGenControls::GetSetControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 669 · prototype

```
UE_API bool UAnimGenControls::GetSetControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210510)

<a id="sym-210958"></a>

## UAnimGenControls::GetNamedSparseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 672 · prototype

```
UE_API bool UAnimGenControls::GetNamedSparseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210511)

<a id="sym-210959"></a>

## UAnimGenControls::GetNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 675 · prototype

```
UE_API bool UAnimGenControls::GetNamedSparseControl(TArray<FName> & OutElements,TArray<float> & OutElementValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210512)

<a id="sym-210960"></a>

## UAnimGenControls::GetNamedSparseControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 676 · prototype

```
UE_API bool UAnimGenControls::GetNamedSparseControlToArrayView(TArrayView<FName> OutElements,TArrayView<float> OutElementValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210513)

<a id="sym-210961"></a>

## UAnimGenControls::GetSparseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 679 · prototype

```
UE_API bool UAnimGenControls::GetSparseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210514)

<a id="sym-210962"></a>

## UAnimGenControls::GetSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 682 · prototype

```
UE_API bool UAnimGenControls::GetSparseControl(TArray<int32> & OutIndices,TArray<float> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210515)

<a id="sym-210963"></a>

## UAnimGenControls::GetSparseControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 683 · prototype

```
UE_API bool UAnimGenControls::GetSparseControlToArrayView(TArrayView<int32> OutIndices,TArrayView<float> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("SparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210516)

<a id="sym-210964"></a>

## UAnimGenControls::GetPairControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 686 · prototype

```
UE_API bool UAnimGenControls::GetPairControl(FAnimGenControlObjectElement & OutKey,FAnimGenControlObjectElement & OutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("PairControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210517)

<a id="sym-210965"></a>

## UAnimGenControls::GetArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 689 · prototype

```
UE_API bool UAnimGenControls::GetArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210518)

<a id="sym-210966"></a>

## UAnimGenControls::GetArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 692 · prototype

```
UE_API bool UAnimGenControls::GetArrayControl(TArray<FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210519)

<a id="sym-210967"></a>

## UAnimGenControls::GetArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 693 · prototype

```
UE_API bool UAnimGenControls::GetArrayControlToArrayView(TArrayView<FAnimGenControlObjectElement> OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const int32 MaxNum,const FName Tag=TEXT ("ArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210520)

<a id="sym-210968"></a>

## UAnimGenControls::GetMapControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 696 · prototype

```
UE_API bool UAnimGenControls::GetMapControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210521)

<a id="sym-210969"></a>

## UAnimGenControls::GetMapControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 699 · prototype

```
UE_API bool UAnimGenControls::GetMapControl(TMap<FAnimGenControlObjectElement,FAnimGenControlObjectElement> & OutElements,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210522)

<a id="sym-210970"></a>

## UAnimGenControls::GetMapControlToArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 702 · prototype

```
UE_API bool UAnimGenControls::GetMapControlToArrays(TArray<FAnimGenControlObjectElement> & OutKeys,TArray<FAnimGenControlObjectElement> & OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210523)

<a id="sym-210971"></a>

## UAnimGenControls::GetMapControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 703 · prototype

```
UE_API bool UAnimGenControls::GetMapControlToArrayViews(TArrayView<FAnimGenControlObjectElement> OutKeys,TArrayView<FAnimGenControlObjectElement> OutValues,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("MapControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210524)

<a id="sym-210972"></a>

## UAnimGenControls::GetEnumControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 706 · prototype

```
UE_API bool UAnimGenControls::GetEnumControl(uint8 & OutEnumValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const UEnum * Enum,const FName Tag=TEXT ("EnumControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210525)

<a id="sym-210973"></a>

## UAnimGenControls::GetBitmaskControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 709 · prototype

```
UE_API bool UAnimGenControls::GetBitmaskControl(int32 & OutBitmaskValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const UEnum * Enum,const FName Tag=TEXT ("BitmaskControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210526)

<a id="sym-210974"></a>

## UAnimGenControls::GetOptionalControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 712 · prototype

```
UE_API bool UAnimGenControls::GetOptionalControl(EAnimGenOptionalControl & OutOption,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210527)

<a id="sym-210975"></a>

## UAnimGenControls::GetEitherControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 715 · prototype

```
UE_API bool UAnimGenControls::GetEitherControl(EAnimGenEitherControl & OutEither,FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("EitherControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210528)

<a id="sym-210976"></a>

## UAnimGenControls::GetEncodingControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 718 · prototype

```
UE_API bool UAnimGenControls::GetEncodingControl(FAnimGenControlObjectElement & OutElement,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("EncodingControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210529)

<a id="sym-210977"></a>

## UAnimGenControls::GetBoolControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 721 · prototype

```
UE_API bool UAnimGenControls::GetBoolControl(bool & bOutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210530)

<a id="sym-210978"></a>

## UAnimGenControls::GetFloatControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 724 · prototype

```
UE_API bool UAnimGenControls::GetFloatControl(float & OutValue,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("FloatControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210531)

<a id="sym-210979"></a>

## UAnimGenControls::GetLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 727 · prototype

```
UE_API bool UAnimGenControls::GetLocationControl(FVector & OutLocation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210532)

<a id="sym-210980"></a>

## UAnimGenControls::GetRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 730 · prototype

```
UE_API bool UAnimGenControls::GetRotationControl(FRotator & OutRotation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FRotator RelativeRotation=FRotator::ZeroRotator,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210533)

<a id="sym-210981"></a>

## UAnimGenControls::GetRotationControlAsQuat

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 733 · prototype

```
UE_API bool UAnimGenControls::GetRotationControlAsQuat(FQuat & OutRotation,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FQuat RelativeRotation,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210534)

<a id="sym-210982"></a>

## UAnimGenControls::GetScaleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 736 · prototype

```
UE_API bool UAnimGenControls::GetScaleControl(FVector & OutScale,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FVector RelativeScale=FVector (1,1,1),const FName Tag=TEXT ("ScaleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210535)

<a id="sym-210983"></a>

## UAnimGenControls::GetTransformControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 739 · prototype

```
UE_API bool UAnimGenControls::GetTransformControl(FTransform & OutTransform,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TransformControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210536)

<a id="sym-210984"></a>

## UAnimGenControls::GetAngleControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 742 · prototype

```
UE_API bool UAnimGenControls::GetAngleControl(float & OutAngle,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeAngle=0.0f,const FName Tag=TEXT ("AngleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210538)

<a id="sym-210985"></a>

## UAnimGenControls::GetAngleControlRadians

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 745 · prototype

```
UE_API bool UAnimGenControls::GetAngleControlRadians(float & OutAngle,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeAngle=0.0f,const FName Tag=TEXT ("AngleControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210537)

<a id="sym-210986"></a>

## UAnimGenControls::GetLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 748 · prototype

```
UE_API bool UAnimGenControls::GetLinearVelocityControl(FVector & OutLinearVelocity,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210539)

<a id="sym-210987"></a>

## UAnimGenControls::GetAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 751 · prototype

```
UE_API bool UAnimGenControls::GetAngularVelocityControl(FVector & OutAngularVelocity,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210540)

<a id="sym-210988"></a>

## UAnimGenControls::GetDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 754 · prototype

```
UE_API bool UAnimGenControls::GetDirectionControl(FVector & OutDirection,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210541)

<a id="sym-210989"></a>

## UAnimGenControls::GetTimeControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 757 · prototype

```
UE_API bool UAnimGenControls::GetTimeControl(float & OutTime,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const float RelativeTime=0.0f,const FName Tag=TEXT ("TimeControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210542)

<a id="sym-210990"></a>

## UAnimGenControls::GetLocationsStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 762 · prototype

```
UE_API bool UAnimGenControls::GetLocationsStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210543)

<a id="sym-210991"></a>

## UAnimGenControls::GetLocationsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 765 · prototype

```
UE_API bool UAnimGenControls::GetLocationsStaticArrayControl(TArray<FVector> & OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210544)

<a id="sym-210992"></a>

## UAnimGenControls::GetLocationsStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 766 · prototype

```
UE_API bool UAnimGenControls::GetLocationsStaticArrayControlToArrayView(TArrayView<FVector> OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210545)

<a id="sym-210993"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 769 · prototype

```
UE_API bool UAnimGenControls::GetLinearVelocitiesStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210546)

<a id="sym-210994"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 772 · prototype

```
UE_API bool UAnimGenControls::GetLinearVelocitiesStaticArrayControl(TArray<FVector> & OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210547)

<a id="sym-210995"></a>

## UAnimGenControls::GetLinearVelocitiesStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 773 · prototype

```
UE_API bool UAnimGenControls::GetLinearVelocitiesStaticArrayControlToArrayView(TArrayView<FVector> OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LinearVelocitiesStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210548)

<a id="sym-210996"></a>

## UAnimGenControls::GetDirectionsStaticArrayControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 776 · prototype

```
UE_API bool UAnimGenControls::GetDirectionsStaticArrayControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210549)

<a id="sym-210997"></a>

## UAnimGenControls::GetDirectionsStaticArrayControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 779 · prototype

```
UE_API bool UAnimGenControls::GetDirectionsStaticArrayControl(TArray<FVector> & OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210550)

<a id="sym-210998"></a>

## UAnimGenControls::GetDirectionsStaticArrayControlToArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 780 · prototype

```
UE_API bool UAnimGenControls::GetDirectionsStaticArrayControlToArrayView(TArrayView<FVector> OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("DirectionsStaticArrayControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210551)

<a id="sym-210999"></a>

## UAnimGenControls::GetPoseControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 784 · prototype

```
UE_API bool UAnimGenControls::GetPoseControlNum(int32 & OutNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210552)

<a id="sym-211000"></a>

## UAnimGenControls::GetPoseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 787 · prototype

```
UE_API bool UAnimGenControls::GetPoseControl(TArray<FVector> & OutLocations,TArray<FVector> & OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210553)

