# Записи 965001–966000

[По модулям](README.md) · [Предыдущий том](symbols-0965.md) · [Следующий том](symbols-0967.md)

<a id="sym-965001"></a>

## UE::SlateReflector::SWidgetSearchPanel::NodeMatchesFilters

Source/Developer/SlateReflector/Private/Widgets/SWidgetSearchPanel.h, строка 71 · prototype

```
bool UE::SlateReflector::SWidgetSearchPanel::NodeMatchesFilters(const TSharedRef<FWidgetReflectorNodeBase> & Node,const FSearchFilters & Filters) const
```

[Разбор связанной реализации](symbols-0965.md#sym-964989)

<a id="sym-965002"></a>

## UE::SlateReflector::SWidgetSearchPanel::HandleGenerateRow

Source/Developer/SlateReflector/Private/Widgets/SWidgetSearchPanel.h, строка 73 · prototype

```
TSharedRef<ITableRow> UE::SlateReflector::SWidgetSearchPanel::HandleGenerateRow(TSharedPtr<FWidgetSearchResultEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0965.md#sym-964990)

<a id="sym-965003"></a>

## UE::SlateReflector::SWidgetSearchPanel::HandleSelectionChanged

Source/Developer/SlateReflector/Private/Widgets/SWidgetSearchPanel.h, строка 74 · prototype

```
void UE::SlateReflector::SWidgetSearchPanel::HandleSelectionChanged(TSharedPtr<FWidgetSearchResultEntry> Item,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0965.md#sym-964991)

<a id="sym-965004"></a>

## UE::SlateReflector::SWidgetSearchPanel::IsAllLiveWidgetsMode

Source/Developer/SlateReflector/Private/Widgets/SWidgetSearchPanel.h, строка 77 · prototype

```
bool UE::SlateReflector::SWidgetSearchPanel::IsAllLiveWidgetsMode() const
```

[Разбор связанной реализации](symbols-0965.md#sym-964985)

Комментарий исходника

```
Returns true if the "Search all live widgets" checkbox is currently checked.
```

<a id="sym-965005"></a>

## SScrollableSnapshotImage::SLATE_BEGIN_ARGS

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 36 · function

```
SScrollableSnapshotImage::SLATE_BEGIN_ARGS(SScrollableSnapshotImage)
```

AST · строки 36–40

```
37 Инициализирует — : _SnapshotData(nullptr)
39 Записывает в _Visibility значение EVisibility::Visible
```

<a id="sym-965006"></a>

## SScrollableSnapshotImage::SLATE_ARGUMENT

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 42 · prototype

```
SScrollableSnapshotImage::SLATE_ARGUMENT(const FWidgetSnapshotData *,SnapshotData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-965007"></a>

## SScrollableSnapshotImage::SScrollableSnapshotImage

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 48 · function

```
SLATE_END_ARGS () SScrollableSnapshotImage::SScrollableSnapshotImage()
```

AST · строки 48–55

```
49 Инициализирует — : PhysicalOffset(ForceInitToZero) , CachedSize(ForceInitToZero) , ScrollyZoomy(false) , SnapshotDataPtr(nullptr) , bIsPicking(false)
54 Пустое тело функции.
```

<a id="sym-965008"></a>

## SScrollableSnapshotImage::Construct

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 57 · function

```
void SScrollableSnapshotImage::Construct(const FArguments & InArgs)
```

AST · строки 57–71

```
59 Записывает в SnapshotDataPtr значение InArgs._SnapshotData
60 Вызывает check(SnapshotDataPtr)
62 Записывает в SelectedWindowIndex значение INDEX_NONE
64 Записывает в OnWidgetPathPicked значение InArgs._OnWidgetPathPicked
66 Операция — ChildSlot [ SNew(SImage) .Image(this, &SScrollableSnapshotImage::GetSelectedWindowTextureBrush) ]
```

<a id="sym-965009"></a>

## SScrollableSnapshotImage::SetSelectedWindowIndex

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 73 · function

```
void SScrollableSnapshotImage::SetSelectedWindowIndex(const int32 InIndex)
```

AST · строки 73–78

```
75 Записывает в SelectedWindowIndex значение InIndex
76 Вызывает PickedWidgets.Reset()
77 Записывает в PhysicalOffset значение FVector2f::ZeroVector
```

<a id="sym-965010"></a>

## SScrollableSnapshotImage::GetSelectedWindowIndex

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 80 · function

```
int32 SScrollableSnapshotImage::GetSelectedWindowIndex() const
```

AST · строки 80–83

```
82 Возвращает SelectedWindowIndex
```

<a id="sym-965011"></a>

## SScrollableSnapshotImage::GetSelectedWindowTextureBrush

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 85 · function

```
const FSlateBrush * SScrollableSnapshotImage::GetSelectedWindowTextureBrush() const
```

Возвращает результат SnapshotDataPtr->GetBrush с аргументами SelectedWindowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает SnapshotDataPtr->GetBrush(SelectedWindowIndex)
```

<a id="sym-965012"></a>

## SScrollableSnapshotImage::SetNavigationSimulation

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 90 · function

```
void SScrollableSnapshotImage::SetNavigationSimulation(TSharedPtr<SNavigationSimulationSnapshotList> InNavigationSimulationOverlay)
```

Выполняет присваивание NavigationSimulationOverlay из InNavigationSimulationOverlay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в NavigationSimulationOverlay значение InNavigationSimulationOverlay
```

<a id="sym-965013"></a>

## SScrollableSnapshotImage::SetIsPicking

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 95 · function

```
void SScrollableSnapshotImage::SetIsPicking(const bool InIsPicking)
```

Выполняет присваивание bIsPicking из InIsPicking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bIsPicking значение InIsPicking
```

<a id="sym-965014"></a>

## SScrollableSnapshotImage::GetIsPicking

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 100 · function

```
bool SScrollableSnapshotImage::GetIsPicking() const
```

AST · строки 100–103

```
102 Возвращает bIsPicking
```

<a id="sym-965015"></a>

## SScrollableSnapshotImage::SetSelectedWidgets

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 105 · function

```
void SScrollableSnapshotImage::SetSelectedWidgets(const TArray<TSharedRef<FWidgetReflectorNodeBase>> & InSelectedWidgets)
```

Выполняет присваивание SelectedWidgets из InSelectedWidgets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в SelectedWidgets значение InSelectedWidgets
```

<a id="sym-965016"></a>

## SScrollableSnapshotImage::OnArrangeChildren

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 110 · function

```
void SScrollableSnapshotImage::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 110–125

```
112 Записывает в CachedSize значение AllottedGeometry.GetLocalSize()
114 Объявляет — const TSharedRef<SWidget>& ChildWidget = ChildSlot.GetWidget();
115 Если (ChildWidget->GetVisibility() != EVisibility::Collapsed)
117   Объявляет — const FVector2f& WidgetDesiredSize = ChildWidget->GetDesiredSize();
120   Объявляет — SScrollableSnapshotImage* const NonConstThis = const_cast<SScrollableSnapshotImage*>(this);
121   Вызывает NonConstThis->ClampViewOffset(WidgetDesiredSize, CachedSize)
123   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ChildWidget, PhysicalOffset, WidgetDesiredSize))
```

<a id="sym-965017"></a>

## SScrollableSnapshotImage::Tick

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 127 · function

```
void SScrollableSnapshotImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление ScrollyZoomy.Tick с аргументами InDeltaTime, *this. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает ScrollyZoomy.Tick(InDeltaTime, *this)
```

<a id="sym-965018"></a>

## SScrollableSnapshotImage::OnMouseButtonDown

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 132 · function

```
FReply SScrollableSnapshotImage::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ScrollyZoomy.OnMouseButtonDown с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ScrollyZoomy.OnMouseButtonDown(MouseEvent)
```

<a id="sym-965019"></a>

## SScrollableSnapshotImage::OnMouseButtonUp

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 137 · function

```
FReply SScrollableSnapshotImage::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 137–140

```
139 Возвращает ScrollyZoomy.OnMouseButtonUp(AsShared(), MyGeometry, MouseEvent)
```

<a id="sym-965020"></a>

## SScrollableSnapshotImage::OnMouseMove

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 142 · function

```
FReply SScrollableSnapshotImage::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 142–206

```
144 Операция — struct FWidgetPicker { static bool FindWidgetsUnderPoint(const FVector2f& InHitTestPoint, const FVector2f& InWindowPosition, const TSharedRef<FWidgetReflectorNodeBase>& InWidget, TArray<TSharedRef<FWidgetReflectorNodeBase>>& OutWidgets) { const bool bNeedsHitTesting = InWidget->GetHitTestInfo().IsHitTestVisible || InWidget->GetHitTestInfo().AreChildrenHitTestVisible; if (bNeedsHitTesting) { const FSlateRect HitTestRect = FSlateRect::FromPointAndExtent( InWidget->GetAccumulatedLayoutTransform().GetTranslation() - InWindowPosition, TransformPoint(InWidget->GetAccumulatedLayoutTransform().GetScale(), InWidget->GetLocalSize()) ); if (HitTestRect.ContainsPoint(InHitTestPoint)) { OutWidgets.Add(InWidget); if (InWidget->GetHitTestInfo().AreChildrenHitTestVisible) { for (const auto& ChildWidget : InWidget->GetChildNodes()) { if (FindWidgetsUnderPoint(InHitTestPoint, InWindowPosition, ChildWidget, OutWidgets)) { return true; } } } return InWidget->GetHitTestInfo().IsHitTestVisible; } } return false; } }
179 Если (bIsPicking)
182   Объявляет — const FVector2f& ScreenMousePos = MouseEvent.GetScreenSpacePosition();
183   Объявляет — const FVector2f LocalMousePos = MyGeometry.AbsoluteToLocal(ScreenMousePos);
184   Объявляет — const FVector2f ScrolledPos = LocalMousePos - PhysicalOffset;
186   Вызывает PickedWidgets.Reset()
188   Объявляет — TSharedPtr<FWidgetReflectorNodeBase> Window = SnapshotDataPtr->GetWindow(SelectedWindowIndex);
189   Если (Window.IsValid())
191     Вызывает FWidgetPicker::FindWidgetsUnderPoint( ScrolledPos, Window->GetAccumulatedLayoutTransform().GetTranslation(), Window.ToSharedRef(), PickedWidgets )
199   Если (PickedWidgets.Num() > 0)
201     Вызывает OnWidgetPathPicked.ExecuteIfBound(PickedWidgets)
205 Возвращает ScrollyZoomy.OnMouseMove(AsShared(), *this, MyGeometry, MouseEvent)
```

<a id="sym-965021"></a>

## SScrollableSnapshotImage::OnMouseMove::FWidgetPicker::FindWidgetsUnderPoint

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 146 · function

```
bool SScrollableSnapshotImage::OnMouseMove::FWidgetPicker::FindWidgetsUnderPoint(const FVector2f & InHitTestPoint,const FVector2f & InWindowPosition,const TSharedRef<FWidgetReflectorNodeBase> & InWidget,TArray<TSharedRef<FWidgetReflectorNodeBase>> & OutWidgets)
```

AST · строки 146–176

```
148 Объявляет — const bool bNeedsHitTesting = InWidget->GetHitTestInfo().IsHitTestVisible || InWidget->GetHitTestInfo().AreChildrenHitTestVisible;
149 Если (bNeedsHitTesting)
151   Объявляет — const FSlateRect HitTestRect = FSlateRect::FromPointAndExtent( InWidget->GetAccumulatedLayoutTransform().GetTranslation() - InWindowPosition, TransformPoint(InWidget->GetAccumulatedLayoutTransform().GetScale(), InWidget->GetLocalSize()) );
156   Если (HitTestRect.ContainsPoint(InHitTestPoint))
158     Вызывает OutWidgets.Add(InWidget)
160     Если (InWidget->GetHitTestInfo().AreChildrenHitTestVisible)
162       Перебор — for (const auto& ChildWidget : InWidget->GetChildNodes())
164         Если (FindWidgetsUnderPoint(InHitTestPoint, InWindowPosition, ChildWidget, OutWidgets))
166           Возвращает true
171     Возвращает InWidget->GetHitTestInfo().IsHitTestVisible
175 Возвращает false
```

<a id="sym-965022"></a>

## SScrollableSnapshotImage::OnMouseLeave

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 208 · function

```
void SScrollableSnapshotImage::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 208–211

```
210 Вызывает ScrollyZoomy.OnMouseLeave(AsShared(), MouseEvent)
```

<a id="sym-965023"></a>

## SScrollableSnapshotImage::OnMouseWheel

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 213 · function

```
FReply SScrollableSnapshotImage::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ScrollyZoomy.OnMouseWheel с аргументами MouseEvent, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает ScrollyZoomy.OnMouseWheel(MouseEvent, *this)
```

<a id="sym-965024"></a>

## SScrollableSnapshotImage::OnCursorQuery

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 218 · function

```
FCursorReply SScrollableSnapshotImage::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 218–228

```
220 Объявляет — FCursorReply Reply = ScrollyZoomy.OnCursorQuery();
222 Если (!Reply.IsEventHandled() && !bIsPicking)
224   Записывает в Reply значение FCursorReply::Cursor(EMouseCursor::GrabHand)
227 Возвращает Reply
```

<a id="sym-965025"></a>

## SScrollableSnapshotImage::OnPaint

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 230 · function

```
int32 SScrollableSnapshotImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 230–288

```
232 Объявляет — FSlateClippingZone ClippingZone(AllottedGeometry);
233 Вызывает OutDrawElements.PushClip(ClippingZone)
235 Записывает в LayerId значение Super::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
236 Записывает в LayerId значение ScrollyZoomy.PaintSoftwareCursorIfNeeded(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
238 Объявляет — TSharedPtr<FWidgetReflectorNodeBase> Window = SnapshotDataPtr->GetWindow(SelectedWindowIndex);
239 Если (Window.IsValid())
241   Объявляет — static const FName DebugBorderBrush = TEXT("Debug.Border");
242   Объявляет — const FVector2D RootDrawOffset = PhysicalOffset - Window->GetAccumulatedLayoutTransform().GetTranslation();
243   Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(DebugBorderBrush);
244   Если (bIsPicking)
246     Объявляет — const FLinearColor TopmostWidgetColor(1.0f, 0.0f, 0.0f);
247     Объявляет — const FLinearColor LeafmostWidgetColor(0.0f, 1.0f, 0.0f);
249     Цикл — for (int32 WidgetIndex = 0; WidgetIndex < PickedWidgets.Num(); ++WidgetIndex)
251       Объявляет — const TSharedRef<FWidgetReflectorNodeBase>& PickedWidget = PickedWidgets[WidgetIndex];
252       Объявляет — const float ColorFactor = static_cast<float>(WidgetIndex)/ static_cast<float>(PickedWidgets.Num());
253       Объявляет — const FLinearColor Tint(1.0f - ColorFactor, ColorFactor, 0.0f, 1.0f);
255       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformPoint(PickedWidget->GetAccumulatedLayoutTransform().GetScale(), PickedWidget->GetLocalSize()), FSlateLayoutTransform(RootDrawOffset + PickedWidget->GetAccumulatedLayoutTransform().GetTranslation())), Brush, ESlateDrawEffect::None, FMath::Lerp(TopmostWidgetColor, LeafmostWidgetColor, ColorFactor) )
265   Иначе
267     Перебор — for (const auto& SelectedWidget : SelectedWidgets)
269       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformPoint(SelectedWidget->GetAccumulatedLayoutTransform().GetScale(), SelectedWidget->GetLocalSize()), FSlateLayoutTransform(RootDrawOffset + SelectedWidget->GetAccumulatedLayoutTransform().GetTranslation())), Brush, ESlateDrawEffect::None, SelectedWidget->GetTint() )
280   Если (NavigationSimulationOverlay)
282     Вызывает NavigationSimulationOverlay->PaintNodesWithOffset(AllottedGeometry, OutDrawElements, LayerId, RootDrawOffset)
286 Вызывает OutDrawElements.PopClip()
287 Возвращает LayerId
```

<a id="sym-965026"></a>

## SScrollableSnapshotImage::ScrollBy

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 290 · function

```
bool SScrollableSnapshotImage::ScrollBy(const FVector2D & Offset)
```

AST · строки 290–300

```
292 Объявляет — const FVector2f PrevPhysicalOffset = PhysicalOffset;
293 Обновляет PhysicalOffset операцией += с UE::Slate::CastToVector2f(Offset)
295 Объявляет — const TSharedRef<SWidget>& ChildWidget = ChildSlot.GetWidget();
296 Объявляет — const FVector2f& WidgetDesiredSize = ChildWidget->GetDesiredSize();
297 Вызывает ClampViewOffset(WidgetDesiredSize, CachedSize)
299 Возвращает PhysicalOffset != PrevPhysicalOffset
```

<a id="sym-965027"></a>

## SScrollableSnapshotImage::ZoomBy

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 302 · function

```
bool SScrollableSnapshotImage::ZoomBy(const float Amount)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–305

```
304 Возвращает false
```

<a id="sym-965028"></a>

## SScrollableSnapshotImage::GetZoomLevel

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 307 · function

```
float SScrollableSnapshotImage::GetZoomLevel() const
```

AST · строки 307–310

```
309 Возвращает 1.0f
```

<a id="sym-965029"></a>

## SScrollableSnapshotImage::ClampViewOffset

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 313 · function

```
void SScrollableSnapshotImage::ClampViewOffset(const FVector2f & ViewportSize,const FVector2f & LocalSize)
```

AST · строки 313–317

```
315 Записывает в PhysicalOffset.X значение ClampViewOffsetAxis(ViewportSize.X, LocalSize.X, PhysicalOffset.X)
316 Записывает в PhysicalOffset.Y значение ClampViewOffsetAxis(ViewportSize.Y, LocalSize.Y, PhysicalOffset.Y)
```

<a id="sym-965030"></a>

## SScrollableSnapshotImage::ClampViewOffsetAxis

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 319 · function

```
float SScrollableSnapshotImage::ClampViewOffsetAxis(const float ViewportSize,const float LocalSize,const float CurrentOffset)
```

AST · строки 319–344

```
321 Если (ViewportSize <= LocalSize)
324   Возвращает 0.0f
329 Объявляет — const float MaxScrollOffset = LocalSize - ViewportSize;
332 Если (CurrentOffset < MaxScrollOffset)
334   Возвращает MaxScrollOffset
338 Если (CurrentOffset > 0.0f)
340   Возвращает 0.0f
343 Возвращает CurrentOffset
```

<a id="sym-965031"></a>

## FWidgetSnapshotData::~FWidgetSnapshotData

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 368 · function

```
FWidgetSnapshotData::~FWidgetSnapshotData()
```

Передаёт управление DestroyBrushes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает DestroyBrushes()
```

<a id="sym-965032"></a>

## FWidgetSnapshotData::ClearSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 373 · function

```
void FWidgetSnapshotData::ClearSnapshot()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает Reset()
```

<a id="sym-965033"></a>

## FWidgetSnapshotData::TakeSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 378 · function

```
void FWidgetSnapshotData::TakeSnapshot(bool bSimulateNavigation)
```

AST · строки 378–384

```
380 Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
381 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
383 Вызывает CreateSnapshot(VisibleWindows, bSimulateNavigation)
```

<a id="sym-965034"></a>

## FWidgetSnapshotData::CreateSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 386 · function

```
void FWidgetSnapshotData::CreateSnapshot(const TArray<TSharedRef<SWindow>> & VisibleWindows,bool bSimulateNavigation)
```

AST · строки 386–411

```
388 Вызывает Reset()
389 Вызывает Reserve(VisibleWindows.Num())
391 Перебор — for (const TSharedRef<SWindow>& VisibleWindow : VisibleWindows)
394   Вызывает Windows.Add(FWidgetReflectorNodeUtils::NewSnapshotNodeTreeFrom(FArrangedWidget(VisibleWindow, VisibleWindow->GetWindowGeometryInScreen())))
396   Если (bSimulateNavigation)
398     Объявляет — TArray<FSlateNavigationEventSimulator::FSimulationResult> NavigationSimulation;
399     Записывает в NavigationSimulation значение FSlateReflectorModule::GetModulePtr()->GetNavigationEventSimulator()->SimulateForEachWidgets(VisibleWindow, 0, ENavigationGenesis::Controller, FSlateNavigationEventSimulator::ENavigationStyle::FourCardinalDirections)
400     Объявляет — FWidgetSnapshotNavigationSimulationData SimulationData;
401     Записывает в SimulationData.SimulationData значение FNavigationSimulationNodeUtils::BuildNavigationSimulationNodeListForSnapshot(NavigationSimulation)
402     Вызывает NavigationSimulationData.Add(MoveTemp(SimulationData))
406   Объявляет — FWidgetSnapshotTextureData& TextureData = WindowTextureData[WindowTextureData.AddDefaulted()];
407   Вызывает FSlateApplication::Get().TakeScreenshot(VisibleWindow, TextureData.ColorData, TextureData.Dimensions)
410 Вызывает CreateBrushes()
```

<a id="sym-965035"></a>

## FWidgetSnapshotData::SaveSnapshotToFile

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 413 · function

```
bool FWidgetSnapshotData::SaveSnapshotToFile(const FString & InFilename) const
```

AST · строки 413–430

```
415 Объявляет — TSharedRef<FJsonObject> RootJsonObject = SaveSnapshotAsJson();
417 Объявляет — FArchive* const FileAr = IFileManager::Get().CreateFileWriter(*InFilename);
418 Если (FileAr)
420   Операция — typedef TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>> FStringWriter;
421   Операция — typedef TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>> FStringWriterFactory;
423   Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(FileAr);
424   Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
425   Вызывает FileAr->Close()
426   Возвращает true
429 Возвращает false
```

<a id="sym-965036"></a>

## FWidgetSnapshotData::SaveSnapshotToBuffer

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 432 · function

```
void FWidgetSnapshotData::SaveSnapshotToBuffer(TArray<uint8> & OutData) const
```

AST · строки 432–450

```
434 Объявляет — TSharedRef<FJsonObject> RootJsonObject = SaveSnapshotAsJson();
436 Операция — typedef TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>> FStringWriter;
437 Операция — typedef TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>> FStringWriterFactory;
439 Объявляет — FArrayWriter TmpJsonData;
440 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&TmpJsonData);
441 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
443 Вызывает OutData.Reset()
444 Объявляет — FMemoryWriter BufferWriter(OutData);
446 Объявляет — int32 UncompressedDataSize = TmpJsonData.Num();
447 Операция — BufferWriter << UncompressedDataSize
449 Вызывает BufferWriter.SerializeCompressed(TmpJsonData.GetData(), TmpJsonData.Num(), NAME_Zlib)
```

<a id="sym-965037"></a>

## FWidgetSnapshotData::SaveSnapshotAsJson

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 454 · function

```
TSharedRef<FJsonObject> FWidgetSnapshotData::SaveSnapshotAsJson() const
```

AST · строки 454–541

```
456 Вызывает check(Windows.Num() == WindowTextureData.Num())
458 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShared<FJsonObject>();
461 Вызывает RootJsonObject->SetNumberField(TEXT("Version"), SnapshotJsonVersion)
465 Объявляет — TArray<TSharedPtr<FJsonValue>> WindowsJsonArray;
466 Перебор — for (const TSharedPtr<FWidgetReflectorNodeBase>& Window : Windows)
468   Вызывает check(Window->GetNodeType() == EWidgetReflectorNodeType::Snapshot)
469   Вызывает WindowsJsonArray.Add(FSnapshotWidgetReflectorNode::ToJson(StaticCastSharedRef<FSnapshotWidgetReflectorNode>(Window.ToSharedRef())))
471 Вызывает RootJsonObject->SetArrayField(TEXT("Windows"), WindowsJsonArray)
475 Объявляет — TArray<TSharedPtr<FJsonValue>> NavigationDataArray;
477 Перебор — for (const FWidgetSnapshotNavigationSimulationData& NavigationSimulation : NavigationSimulationData)
479   Объявляет — TSharedRef<FJsonObject> NavigationData = MakeShared<FJsonObject>();
480   Объявляет — TArray<TSharedPtr<FJsonValue>> SimulationDataArray;
481   Перебор — for (const FNavigationSimulationWidgetNodePtr& SimulationData : NavigationSimulation.SimulationData)
483     Вызывает check(SimulationData.Get())
484     Вызывает SimulationDataArray.Add(FNavigationSimulationWidgetNode::ToJson(*SimulationData.Get()))
486   Вызывает NavigationData->SetArrayField(TEXT("SimulationData"), SimulationDataArray)
487   Вызывает NavigationDataArray.Add(MakeShared<FJsonValueObject>(NavigationData))
489 Вызывает RootJsonObject->SetArrayField(TEXT("NavigationData"), NavigationDataArray)
493 Объявляет — TArray<TSharedPtr<FJsonValue>> TexturesJsonArray;
494 Перебор — for (const FWidgetSnapshotTextureData& TextureData : WindowTextureData)
496   Объявляет — TSharedRef<FJsonObject> TextureDataJsonObject = MakeShareable(new FJsonObject());
499   Объявляет — TArray<TSharedPtr<FJsonValue>> StructJsonArray;
500   Вызывает StructJsonArray.Add(MakeShareable(new FJsonValueNumber(TextureData.Dimensions.X)))
501   Вызывает StructJsonArray.Add(MakeShareable(new FJsonValueNumber(TextureData.Dimensions.Y)))
502   Вызывает TextureDataJsonObject->SetArrayField(TEXT("Dimensions"), StructJsonArray)
507   Объявляет — const int32 UncompressedDataSizeBytes = TextureData.ColorData.Num() * sizeof(FColor);
508   Объявляет — TArray<uint8> CompressedDataBuffer;
509   Вызывает CompressedDataBuffer.AddZeroed(FCompression::CompressMemoryBound(NAME_Zlib, UncompressedDataSizeBytes))
510   Объявляет — int32 CompressedDataSize = CompressedDataBuffer.Num();
511   Если (FCompression::CompressMemory(NAME_Zlib, CompressedDataBuffer.GetData(), CompressedDataSize, TextureData.ColorData.GetData(), UncompressedDataSizeBytes))
513     Вызывает TextureDataJsonObject->SetBoolField(TEXT("IsCompressed"), true)
514     Вызывает TextureDataJsonObject->SetNumberField(TEXT("UncompressedSize"), UncompressedDataSizeBytes)
517     Вызывает CompressedDataBuffer.SetNum(CompressedDataSize, EAllowShrinking::No)
519     Объявляет — const FString EncodedTextureData = FBase64::Encode(CompressedDataBuffer);
520     Вызывает TextureDataJsonObject->SetStringField(TEXT("TextureData"), EncodedTextureData)
522   Иначе
524     Вызывает TextureDataJsonObject->SetBoolField(TEXT("IsCompressed"), false)
527     Объявляет — TArray<uint8> TextureDataBytes;
528     Вызывает TextureDataBytes.Append(reinterpret_cast<const uint8*>(TextureData.ColorData.GetData()), TextureData.ColorData.Num() * sizeof(FColor))
530     Объявляет — const FString EncodedTextureData = FBase64::Encode(TextureDataBytes);
531     Вызывает TextureDataJsonObject->SetStringField(TEXT("TextureData"), EncodedTextureData)
535   Вызывает TexturesJsonArray.Add(MakeShareable(new FJsonValueObject(TextureDataJsonObject)))
537 Вызывает RootJsonObject->SetArrayField(TEXT("Textures"), TexturesJsonArray)
540 Возвращает RootJsonObject
```

<a id="sym-965038"></a>

## FWidgetSnapshotData::LoadSnapshotFromFile

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 543 · function

```
bool FWidgetSnapshotData::LoadSnapshotFromFile(const FString & InFilename)
```

AST · строки 543–570

```
545 Объявляет — bool bJsonLoaded = false;
546 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
549 Объявляет — FArchive* FileAr = IFileManager::Get().CreateFileReader(*InFilename);
550 Если (FileAr)
552   Операция — typedef TJsonReader<TCHAR> FJsonReader;
553   Операция — typedef TJsonReaderFactory<TCHAR> FJsonReaderFactory;
555   Объявляет — TSharedRef<FJsonReader> Reader = FJsonReaderFactory::Create(FileAr);
556   Записывает в bJsonLoaded значение FJsonSerializer::Deserialize(Reader, RootJsonObject)
557   Вызывает FileAr->Close()
558   Записывает в FileAr значение nullptr
562 Если (bJsonLoaded)
564   Вызывает check(RootJsonObject.IsValid())
565   Вызывает LoadSnapshotFromJson(RootJsonObject.ToSharedRef())
566   Возвращает true
569 Возвращает false
```

<a id="sym-965039"></a>

## FWidgetSnapshotData::LoadSnapshotFromBuffer

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 572 · function

```
void FWidgetSnapshotData::LoadSnapshotFromBuffer(const TArray<uint8> & InData)
```

AST · строки 572–604

```
574 Объявляет — int32 UncompressedDataSize = 0;
575 Объявляет — TArray<uint8> UncompressedData;
578 Объявляет — FMemoryReader BufferReader(InData);
580 Операция — BufferReader << UncompressedDataSize
582 Вызывает UncompressedData.AddZeroed(UncompressedDataSize)
583 Вызывает BufferReader.SerializeCompressed(UncompressedData.GetData(), UncompressedDataSize, NAME_Zlib)
586 Объявляет — bool bJsonLoaded = false;
587 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
589 Если (UncompressedData.Num() > 0)
591   Операция — typedef TJsonReader<TCHAR> FJsonReader;
592   Операция — typedef TJsonReaderFactory<TCHAR> FJsonReaderFactory;
594   Объявляет — FMemoryReader UncompressedDataReader(UncompressedData);
595   Объявляет — TSharedRef<FJsonReader> Reader = FJsonReaderFactory::Create(&UncompressedDataReader);
596   Записывает в bJsonLoaded значение FJsonSerializer::Deserialize(Reader, RootJsonObject)
599 Если (bJsonLoaded)
601   Вызывает check(RootJsonObject.IsValid())
602   Вызывает LoadSnapshotFromJson(RootJsonObject.ToSharedRef())
```

<a id="sym-965040"></a>

## FWidgetSnapshotData::LoadSnapshotFromJson

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 606 · function

```
void FWidgetSnapshotData::LoadSnapshotFromJson(const TSharedRef<FJsonObject> & InRootJsonObject)
```

AST · строки 606–683

```
608 Вызывает Reset()
611 Объявляет — const double VersionNumber = InRootJsonObject->GetNumberField(TEXT("Version"));
612 Если (VersionNumber < SnapshotJsonVersion)
614   Вызывает UE_LOGF(LogSlate, Error, "The version of the snapshot (%f) is older than the current version (%f). New fields will be initialized to their defaulted value.", VersionNumber, SnapshotJsonVersion)
619 Объявляет — const TArray<TSharedPtr<FJsonValue>>& WindowsJsonArray = InRootJsonObject->GetArrayField(TEXT("Windows"));
620 Перебор — for (const TSharedPtr<FJsonValue>& WindowJsonValue : WindowsJsonArray)
622   Вызывает Windows.Add(FSnapshotWidgetReflectorNode::FromJson(WindowJsonValue.ToSharedRef()))
627 Объявляет — const TArray<TSharedPtr<FJsonValue>>& NavigationDataJsonArray = InRootJsonObject->GetArrayField(TEXT("NavigationData"));
628 Перебор — for (const TSharedPtr<FJsonValue>& NavigationDataJsonValue : NavigationDataJsonArray)
630   Объявляет — FWidgetSnapshotNavigationSimulationData NavigationData;
631   Объявляет — const TSharedPtr<FJsonObject>& NavigationDataJsonObject = NavigationDataJsonValue->AsObject();
632   Объявляет — const TArray<TSharedPtr<FJsonValue>>& SimulationDataJsonArray = NavigationDataJsonObject->GetArrayField(TEXT("SimulationData"));
633   Перебор — for (const TSharedPtr<FJsonValue>& SimulationDataJsonValue : SimulationDataJsonArray)
635     Объявляет — FNavigationSimulationWidgetNodePtr SimulationData = FNavigationSimulationWidgetNode::FromJson(SimulationDataJsonValue.ToSharedRef());
636     Вызывает NavigationData.SimulationData.Add(SimulationData)
638   Вызывает NavigationSimulationData.Add(MoveTemp(NavigationData))
643 Объявляет — const TArray<TSharedPtr<FJsonValue>>& TexturesJsonArray = InRootJsonObject->GetArrayField(TEXT("Textures"));
644 Перебор — for (const TSharedPtr<FJsonValue>& TextureDataJsonValue : TexturesJsonArray)
646   Объявляет — const TSharedPtr<FJsonObject>& TextureDataJsonObject = TextureDataJsonValue->AsObject();
647   Вызывает check(TextureDataJsonObject.IsValid())
649   Объявляет — FWidgetSnapshotTextureData TextureData;
652   Объявляет — const TArray<TSharedPtr<FJsonValue>>& StructJsonArray = TextureDataJsonObject->GetArrayField(TEXT("Dimensions"));
653   Вызывает check(StructJsonArray.Num() == 2)
655   Записывает в TextureData.Dimensions.X значение (int32)(StructJsonArray[0]->AsNumber())
656   Записывает в TextureData.Dimensions.Y значение (int32)(StructJsonArray[1]->AsNumber())
660   Объявляет — const FString EncodedTextureData = TextureDataJsonObject->GetStringField(TEXT("TextureData"));
661   Объявляет — TArray<uint8> DecodedTextureDataBytes;
662   Вызывает FBase64::Decode(EncodedTextureData, DecodedTextureDataBytes)
664   Объявляет — const bool bIsCompressed = TextureDataJsonObject->GetBoolField(TEXT("IsCompressed"));
665   Если (bIsCompressed)
667     Объявляет — const int32 UncompressedDataSizeBytes = (int32)(TextureDataJsonObject->GetNumberField(TEXT("UncompressedSize")));
668     Вызывает TextureData.ColorData.AddZeroed(UncompressedDataSizeBytes / sizeof(FColor))
670     Вызывает FCompression::UncompressMemory(NAME_Zlib, TextureData.ColorData.GetData(), UncompressedDataSizeBytes, DecodedTextureDataBytes.GetData(), DecodedTextureDataBytes.Num())
672   Иначе
674     Вызывает TextureData.ColorData.Append(reinterpret_cast<const FColor*>(DecodedTextureDataBytes.GetData()), DecodedTextureDataBytes.Num() / sizeof(FColor))
678   Вызывает WindowTextureData.Add(TextureData)
682 Вызывает CreateBrushes()
```

<a id="sym-965041"></a>

## FWidgetSnapshotData::IsEmpty

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 685 · function

```
bool FWidgetSnapshotData::IsEmpty() const
```

AST · строки 685–688

```
687 Возвращает Windows.Num() == 0
```

<a id="sym-965042"></a>

## FWidgetSnapshotData::Num

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 690 · function

```
int32 FWidgetSnapshotData::Num() const
```

Возвращает результат Windows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает Windows.Num()
```

<a id="sym-965043"></a>

## FWidgetSnapshotData::GetWindowsPtr

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 695 · function

```
const TArray<TSharedPtr<FWidgetReflectorNodeBase>> & FWidgetSnapshotData::GetWindowsPtr() const
```

Границы Ctags · строки 695–698

```
697 Возвращает Windows
```

<a id="sym-965044"></a>

## FWidgetSnapshotData::GetWindowsRef

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 700 · function

```
TArray<TSharedRef<FWidgetReflectorNodeBase>> FWidgetSnapshotData::GetWindowsRef() const
```

AST · строки 700–709

```
702 Объявляет — TArray<TSharedRef<FWidgetReflectorNodeBase>> RetWindows;
703 Вызывает RetWindows.Reserve(Windows.Num())
704 Перебор — for (const auto& Window : Windows)
706   Вызывает RetWindows.Add(Window.ToSharedRef())
708 Возвращает RetWindows
```

<a id="sym-965045"></a>

## FWidgetSnapshotData::GetWindow

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 711 · function

```
TSharedPtr<FWidgetReflectorNodeBase> FWidgetSnapshotData::GetWindow(const int32 WindowIndex) const
```

AST · строки 711–716

```
713 Возвращает (Windows.IsValidIndex(WindowIndex)) ? TSharedPtr<FWidgetReflectorNodeBase>(Windows[WindowIndex]) : TSharedPtr<FWidgetReflectorNodeBase>(nullptr)
```

<a id="sym-965046"></a>

## FWidgetSnapshotData::GetNavigationSimulation

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 718 · function

```
const FWidgetSnapshotNavigationSimulationData & FWidgetSnapshotData::GetNavigationSimulation(const int32 WindowIndex) const
```

Границы Ctags · строки 718–723

```
720 Возвращает (NavigationSimulationData.IsValidIndex(WindowIndex)) ? NavigationSimulationData[WindowIndex] : EmptyNavigationSimulationData
```

<a id="sym-965047"></a>

## FWidgetSnapshotData::GetBrush

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 725 · function

```
const FSlateBrush * FWidgetSnapshotData::GetBrush(const int32 WindowIndex) const
```

AST · строки 725–728

```
727 Возвращает (WindowTextureBrushes.IsValidIndex(WindowIndex)) ? WindowTextureBrushes[WindowIndex].Get() : nullptr
```

<a id="sym-965048"></a>

## FWidgetSnapshotData::CreateBrushes

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 730 · function

```
void FWidgetSnapshotData::CreateBrushes()
```

AST · строки 730–762

```
732 Вызывает DestroyBrushes()
734 Вызывает WindowTextureBrushes.Reserve(WindowTextureData.Num())
736 Объявляет — static int32 TextureIndex = 0;
737 Перебор — for (const FWidgetSnapshotTextureData& TextureData : WindowTextureData)
739   Если (TextureData.ColorData.Num() > 0)
741     Объявляет — TArray<uint8> TextureDataAsBGRABytes;
742     Вызывает TextureDataAsBGRABytes.Reserve(TextureData.ColorData.Num() * 4)
743     Перебор — for (const FColor& PixelColor : TextureData.ColorData)
745       Вызывает TextureDataAsBGRABytes.Add(PixelColor.B)
746       Вызывает TextureDataAsBGRABytes.Add(PixelColor.G)
747       Вызывает TextureDataAsBGRABytes.Add(PixelColor.R)
748       Вызывает TextureDataAsBGRABytes.Add(PixelColor.A)
751     Вызывает WindowTextureBrushes.Add(FSlateDynamicImageBrush::CreateWithImageData( *FString::Printf(TEXT("FWidgetSnapshotData_WindowTextureBrush_%d"), TextureIndex++), FVector2D((float)TextureData.Dimensions.X, (float)TextureData.Dimensions.Y), TextureDataAsBGRABytes ))
757   Иначе
759     Вызывает WindowTextureBrushes.Add(nullptr)
```

<a id="sym-965049"></a>

## FWidgetSnapshotData::DestroyBrushes

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 764 · function

```
void FWidgetSnapshotData::DestroyBrushes()
```

AST · строки 764–775

```
766 Перебор — for (const auto& WindowTextureBrush : WindowTextureBrushes)
768   Если (WindowTextureBrush.IsValid())
770     Вызывает WindowTextureBrush->ReleaseResource()
774 Вызывает WindowTextureBrushes.Reset()
```

<a id="sym-965050"></a>

## FWidgetSnapshotData::Reserve

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 777 · function

```
void FWidgetSnapshotData::Reserve(const int32 NumWindows)
```

AST · строки 777–783

```
779 Вызывает Windows.Reserve(NumWindows)
780 Вызывает NavigationSimulationData.Reserve(NumWindows)
781 Вызывает WindowTextureData.Reserve(NumWindows)
782 Вызывает WindowTextureBrushes.Reserve(NumWindows)
```

<a id="sym-965051"></a>

## FWidgetSnapshotData::Reset

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 785 · function

```
void FWidgetSnapshotData::Reset()
```

AST · строки 785–793

```
787 Вызывает DestroyBrushes()
789 Вызывает Windows.Reset()
790 Вызывает NavigationSimulationData.Reset()
791 Вызывает WindowTextureData.Reset()
792 Вызывает WindowTextureBrushes.Reset()
```

<a id="sym-965052"></a>

## SWidgetSnapshotVisualizer::Construct

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 796 · function

```
void SWidgetSnapshotVisualizer::Construct(const FArguments & InArgs)
```

AST · строки 796–897

```
798 Записывает в SnapshotDataPtr значение InArgs._SnapshotData
799 Вызывает check(SnapshotDataPtr)
800 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilderGlobal(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
801 Вызывает ToolbarBuilderGlobal.SetStyle(&FAppStyle::Get(), "SlimToolBar")
802 Вызывает SAssignNew(WindowPickerCombo, SComboBox<TSharedPtr<FWidgetReflectorNodeBase>>) .OptionsSource(&SnapshotDataPtr->GetWindowsPtr()) .OnSelectionChanged(this, &SWidgetSnapshotVisualizer::OnWindowSelectionChanged) .OnGenerateWidget(this, &SWidgetSnapshotVisualizer::GenerateWindowPickerComboItem) [ SNew(STextBlock) .Text(this, &SWidgetSnapshotVisualizer::GetSelectedWindowComboItemText) ] .IsEnabled(this, &SWidgetSnapshotVisualizer::HasValidSnapshot)
812 Вызывает ToolbarBuilderGlobal.BeginSection("Picking")
815 Объявляет — FTextBuilder TooltipText;
816 Вызывает ToolbarBuilderGlobal.AddWidget(WindowPickerCombo.ToSharedRef())
817 Вызывает ToolbarBuilderGlobal.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SWidgetSnapshotVisualizer::OnPickWidgetClicked), FCanExecuteAction::CreateSP(this, &SWidgetSnapshotVisualizer::HasValidSnapshot), FGetActionCheckState::CreateSP(this, &SWidgetSnapshotVisualizer::GetPickWidgetColor) ), NAME_None, MakeAttributeSP(this, &SWidgetSnapshotVisualizer::GetPickWidgetText), TooltipText.ToText(), FSlateIcon(FWidgetReflectorStyle::GetStyleSetName(), "Icon.HitTestPicking"), EUserInterfaceActionType::ToggleButton )
829 Ветка препроцессора — #if SLATE_REFLECTOR_HAS_DESKTOP_PLATFORM
831   Вызывает ToolbarBuilderGlobal.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SWidgetSnapshotVisualizer::OnSaveSnapshotClicked), FCanExecuteAction::CreateSP(this, &SWidgetSnapshotVisualizer::HasValidSnapshot), FGetActionCheckState() ), NAME_None, LOCTEXT("SaveSnapshotButtonText", "Save Snapshot"), TooltipText.ToText(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save"), EUserInterfaceActionType::Button )
847 Вызывает ToolbarBuilderGlobal.EndSection()
848 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor::Gray) // Darken the outer border .Padding(2.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ ToolbarBuilderGlobal.MakeWidget() ] +SVerticalBox::Slot() .Padding(2.f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) + SSplitter::Slot() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FCoreStyle::Get().GetBrush(TEXT("FocusRectangle"))) [ SAssignNew(SnapshotImage, SScrollableSnapshotImage) .SnapshotData(InArgs._SnapshotData) .OnWidgetPathPicked(InArgs._OnWidgetPathPicked) ] ] + SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) [ SAssignNew(NavigationSimulationList, SNavigationSimulationSnapshotList, InArgs._OnSnapshotWidgetSelected, InArgs._OnSnapshotWidgetSelected) .ListItemsSource(&SnapshotDataPtr->GetNavigationSimulation(0).SimulationData) .Visibility(this, &SWidgetSnapshotVisualizer::HandleGetNavigationSimulationListVisibility) ] ] ] ]
894 Вызывает SnapshotImage->SetNavigationSimulation(NavigationSimulationList)
896 Вызывает SnapshotDataUpdated()
```

<a id="sym-965053"></a>

## SWidgetSnapshotVisualizer::SnapshotDataUpdated

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 899 · function

```
void SWidgetSnapshotVisualizer::SnapshotDataUpdated()
```

AST · строки 899–916

```
901 Если (SnapshotImage.IsValid())
903   Вызывает SnapshotImage->SetSelectedWindowIndex(0)
906 Если (WindowPickerCombo.IsValid())
908   Вызывает WindowPickerCombo->RefreshOptions()
909   Вызывает WindowPickerCombo->SetSelectedItem(SnapshotDataPtr->GetWindow(0))
912 Если (NavigationSimulationList.IsValid())
914   Вызывает NavigationSimulationList->SetListItemsSource(SnapshotDataPtr->GetNavigationSimulation(0).SimulationData)
```

<a id="sym-965054"></a>

## SWidgetSnapshotVisualizer::SetSelectedWidgets

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 918 · function

```
void SWidgetSnapshotVisualizer::SetSelectedWidgets(const TArray<TSharedRef<FWidgetReflectorNodeBase>> & InSelectedWidgets)
```

AST · строки 918–929

```
920 Если (SnapshotImage.IsValid())
922   Вызывает SnapshotImage->SetSelectedWidgets(InSelectedWidgets)
924 Если (NavigationSimulationList)
926   Объявляет — FNavigationSimulationWidgetInfo::TPointerAsInt PointerAsInt = InSelectedWidgets.Num() > 0 ? InSelectedWidgets.Last()->GetWidgetAddress() : 0;
927   Вызывает NavigationSimulationList->SelectSnapshotWidget(PointerAsInt)
```

<a id="sym-965055"></a>

## SWidgetSnapshotVisualizer::OnPreviewKeyDown

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 931 · function

```
FReply SWidgetSnapshotVisualizer::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 931–939

```
933 Если (SnapshotImage.IsValid() && InKeyEvent.GetKey() == EKeys::Escape)
935   Вызывает SnapshotImage->SetIsPicking(false)
938 Возвращает FReply::Unhandled()
```

<a id="sym-965056"></a>

## SWidgetSnapshotVisualizer::OnWindowSelectionChanged

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 941 · function

```
void SWidgetSnapshotVisualizer::OnWindowSelectionChanged(TSharedPtr<FWidgetReflectorNodeBase> InWindow,ESelectInfo::Type InReason)
```

AST · строки 941–954

```
943 Объявляет — int32 SelectedWindowIndex = INDEX_NONE;
944 Вызывает SnapshotDataPtr->GetWindowsPtr().Find(InWindow, SelectedWindowIndex)
946 Если (SnapshotImage.IsValid())
948   Вызывает SnapshotImage->SetSelectedWindowIndex(SelectedWindowIndex)
950 Если (NavigationSimulationList.IsValid())
952   Вызывает NavigationSimulationList->SetListItemsSource(SnapshotDataPtr->GetNavigationSimulation(SelectedWindowIndex).SimulationData)
```

<a id="sym-965057"></a>

## SWidgetSnapshotVisualizer::GetWindowPickerComboItemText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 956 · function

```
FText SWidgetSnapshotVisualizer::GetWindowPickerComboItemText(TSharedPtr<FWidgetReflectorNodeBase> InWindow)
```

AST · строки 956–959

```
958 Возвращает FText::Format(LOCTEXT("WidgetComboItemFmt", "{0} - {1}"), InWindow->GetWidgetType(), InWindow->GetWidgetReadableLocation())
```

<a id="sym-965058"></a>

## SWidgetSnapshotVisualizer::GetSelectedWindowComboItemText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 961 · function

```
FText SWidgetSnapshotVisualizer::GetSelectedWindowComboItemText() const
```

AST · строки 961–966

```
963 Объявляет — const int32 SelectedWindowIndex = SnapshotImage.IsValid() ? SnapshotImage->GetSelectedWindowIndex() : INDEX_NONE;
964 Объявляет — TSharedPtr<FWidgetReflectorNodeBase> SelectedWindowPtr = SnapshotDataPtr->GetWindow(SelectedWindowIndex);
965 Возвращает (SelectedWindowPtr.IsValid()) ? GetWindowPickerComboItemText(SelectedWindowPtr) : FText::GetEmpty()
```

<a id="sym-965059"></a>

## SWidgetSnapshotVisualizer::GenerateWindowPickerComboItem

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 968 · function

```
TSharedRef<SWidget> SWidgetSnapshotVisualizer::GenerateWindowPickerComboItem(TSharedPtr<FWidgetReflectorNodeBase> InWindow) const
```

AST · строки 968–972

```
970 Возвращает SNew(STextBlock) .Text(GetWindowPickerComboItemText(InWindow))
```

<a id="sym-965060"></a>

## SWidgetSnapshotVisualizer::GetPickWidgetText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 974 · function

```
FText SWidgetSnapshotVisualizer::GetPickWidgetText() const
```

AST · строки 974–978

```
976 Объявляет — const bool bIsPicking = SnapshotImage.IsValid() && SnapshotImage->GetIsPicking();
977 Возвращает (bIsPicking) ? LOCTEXT("PickingWidget", "Picking (Esc to Stop)") : LOCTEXT("PickSnapshotWidget", "Pick Snapshot Widget")
```

<a id="sym-965061"></a>

## SWidgetSnapshotVisualizer::GetPickWidgetColor

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 980 · function

```
ECheckBoxState SWidgetSnapshotVisualizer::GetPickWidgetColor() const
```

AST · строки 980–986

```
982 Объявляет — const bool bIsPicking = SnapshotImage.IsValid() && SnapshotImage->GetIsPicking();
983 Возвращает bIsPicking ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-965062"></a>

## SWidgetSnapshotVisualizer::OnPickWidgetClicked

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 988 · function

```
void SWidgetSnapshotVisualizer::OnPickWidgetClicked()
```

AST · строки 988–995

```
990 Если (SnapshotImage.IsValid())
992   Вызывает SnapshotImage->SetIsPicking(!SnapshotImage->GetIsPicking())
```

<a id="sym-965063"></a>

## SWidgetSnapshotVisualizer::HasValidSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 997 · function

```
bool SWidgetSnapshotVisualizer::HasValidSnapshot() const
```

AST · строки 997–1000

```
999 Возвращает SnapshotDataPtr && !SnapshotDataPtr->IsEmpty()
```

<a id="sym-965064"></a>

## SWidgetSnapshotVisualizer::HandleGetNavigationSimulationListVisibility

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 1002 · function

```
EVisibility SWidgetSnapshotVisualizer::HandleGetNavigationSimulationListVisibility() const
```

AST · строки 1002–1009

```
1004 Если (SnapshotDataPtr && SnapshotDataPtr->GetNavigationSimulation(0).SimulationData.Num() != 0)
1006   Возвращает EVisibility::Visible
1008 Возвращает EVisibility::Collapsed
```

<a id="sym-965065"></a>

## SWidgetSnapshotVisualizer::OnSaveSnapshotClicked

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.cpp, строка 1013 · function

```
void SWidgetSnapshotVisualizer::OnSaveSnapshotClicked()
```

AST · строки 1013–1039

```
1015 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1017 Если (DesktopPlatform)
1019   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
1021   Объявляет — TArray<FString> SaveFilenames;
1022   Объявляет — const bool bOpened = DesktopPlatform->SaveFileDialog( (ParentWindow.IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr, LOCTEXT("SaveSnapshotDialogTitle", "Save Widget Snapshot").ToString(), FPaths::GameAgnosticSavedDir(), TEXT(""), TEXT("Slate Widget Snapshot (*.widgetsnapshot)|*.widgetsnapshot"), EFileDialogFlags::None, SaveFilenames );
1032   Если (SaveFilenames.Num() > 0)
1034     Вызывает SnapshotDataPtr->SaveSnapshotToFile(SaveFilenames[0])
```

<a id="sym-965066"></a>

## FWidgetSnapshotData::~FWidgetSnapshotData

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 48 · prototype

```
FWidgetSnapshotData::~FWidgetSnapshotData()
```

[Разбор связанной реализации](symbols-0966.md#sym-965031)

Комментарий исходника

```
Destructor
```

<a id="sym-965067"></a>

## FWidgetSnapshotData::ClearSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 51 · prototype

```
void FWidgetSnapshotData::ClearSnapshot()
```

[Разбор связанной реализации](symbols-0966.md#sym-965032)

Комментарий исходника

```
Clear the current snapshot data so that we can reclaim the memory
```

<a id="sym-965068"></a>

## FWidgetSnapshotData::TakeSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 54 · prototype

```
void FWidgetSnapshotData::TakeSnapshot(bool bSimulateNavigation)
```

[Разбор связанной реализации](symbols-0966.md#sym-965033)

Комментарий исходника

```
Take a snapshot of all of the windows that are currently open
```

<a id="sym-965069"></a>

## FWidgetSnapshotData::CreateSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 57 · prototype

```
void FWidgetSnapshotData::CreateSnapshot(const TArray<TSharedRef<SWindow>> & VisibleWindows,bool bSimulateNavigation)
```

[Разбор связанной реализации](symbols-0966.md#sym-965034)

Комментарий исходника

```
Create a snapshot of the given windows
```

<a id="sym-965070"></a>

## FWidgetSnapshotData::SaveSnapshotToFile

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 60 · prototype

```
bool FWidgetSnapshotData::SaveSnapshotToFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965035)

Комментарий исходника

```
Save this snapshot data to the given file. The data will be saved as uncompressed JSON data.
```

<a id="sym-965071"></a>

## FWidgetSnapshotData::SaveSnapshotToBuffer

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 63 · prototype

```
void FWidgetSnapshotData::SaveSnapshotToBuffer(TArray<uint8> & OutData) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965036)

Комментарий исходника

```
Save this snapshot data to the given buffer. The data will be saved as zlib compressed JSON data.
```

<a id="sym-965072"></a>

## FWidgetSnapshotData::SaveSnapshotAsJson

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 66 · prototype

```
TSharedRef<FJsonObject> FWidgetSnapshotData::SaveSnapshotAsJson() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965037)

Комментарий исходника

```
Create a JSON object that represents the snapshot data.
```

<a id="sym-965073"></a>

## FWidgetSnapshotData::LoadSnapshotFromFile

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 69 · prototype

```
bool FWidgetSnapshotData::LoadSnapshotFromFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0966.md#sym-965038)

Комментарий исходника

```
Populate this snapshot data from the given file.
```

<a id="sym-965074"></a>

## FWidgetSnapshotData::LoadSnapshotFromBuffer

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 72 · prototype

```
void FWidgetSnapshotData::LoadSnapshotFromBuffer(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0966.md#sym-965039)

Комментарий исходника

```
Populate this snapshot data from the given buffer.
```

<a id="sym-965075"></a>

## FWidgetSnapshotData::LoadSnapshotFromJson

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 75 · prototype

```
void FWidgetSnapshotData::LoadSnapshotFromJson(const TSharedRef<FJsonObject> & InRootJsonObject)
```

[Разбор связанной реализации](symbols-0966.md#sym-965040)

Комментарий исходника

```
Populate this snapshot data from the given JSON object
```

<a id="sym-965076"></a>

## FWidgetSnapshotData::IsEmpty

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 78 · prototype

```
bool FWidgetSnapshotData::IsEmpty() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965041)

Комментарий исходника

```
Check to see whether this snapshot is empty (contains no windows)
```

<a id="sym-965077"></a>

## FWidgetSnapshotData::Num

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 81 · prototype

```
int32 FWidgetSnapshotData::Num() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965042)

Комментарий исходника

```
Get the number of windows this snapshot contains
```

<a id="sym-965078"></a>

## FWidgetSnapshotData::GetWindowsPtr

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 84 · prototype

```
const TArray<TSharedPtr<FWidgetReflectorNodeBase>> & FWidgetSnapshotData::GetWindowsPtr() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965043)

Комментарий исходника

```
Get the internal windows array
```

<a id="sym-965079"></a>

## FWidgetSnapshotData::GetWindowsRef

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 87 · prototype

```
TArray<TSharedRef<FWidgetReflectorNodeBase>> FWidgetSnapshotData::GetWindowsRef() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965044)

Комментарий исходника

```
Get the internal windows array, but with each window converted to a TSharedRef
```

<a id="sym-965080"></a>

## FWidgetSnapshotData::GetWindow

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 90 · prototype

```
TSharedPtr<FWidgetReflectorNodeBase> FWidgetSnapshotData::GetWindow(const int32 WindowIndex) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965045)

Комментарий исходника

```
Get the window for the given index, or null if the index is invalid
```

<a id="sym-965081"></a>

## FWidgetSnapshotData::GetNavigationSimulation

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 93 · prototype

```
const FWidgetSnapshotNavigationSimulationData & FWidgetSnapshotData::GetNavigationSimulation(const int32 WindowIndex) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965046)

Комментарий исходника

```
Get the navigation simulation for the given index, or null if the index is invalid or not navigation data was created
```

<a id="sym-965082"></a>

## FWidgetSnapshotData::GetBrush

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 96 · prototype

```
const FSlateBrush * FWidgetSnapshotData::GetBrush(const int32 WindowIndex) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965047)

Комментарий исходника

```
Get the brush for the given index, or null if the index is invalid
```

<a id="sym-965083"></a>

## FWidgetSnapshotData::CreateBrushes

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 100 · prototype

```
void FWidgetSnapshotData::CreateBrushes()
```

[Разбор связанной реализации](symbols-0966.md#sym-965048)

Комментарий исходника

```
Create the dynamic Slate brushes from the texture data for each window
```

<a id="sym-965084"></a>

## FWidgetSnapshotData::DestroyBrushes

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 103 · prototype

```
void FWidgetSnapshotData::DestroyBrushes()
```

[Разбор связанной реализации](symbols-0966.md#sym-965049)

Комментарий исходника

```
Destroy the dynamic Slate brushes for each window
```

<a id="sym-965085"></a>

## FWidgetSnapshotData::Reserve

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 106 · prototype

```
void FWidgetSnapshotData::Reserve(const int32 NumWindows)
```

[Разбор связанной реализации](symbols-0966.md#sym-965050)

Комментарий исходника

```
Reserve space in all of our internal arrays for the given number of entries
```

<a id="sym-965086"></a>

## FWidgetSnapshotData::Reset

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 109 · prototype

```
void FWidgetSnapshotData::Reset()
```

[Разбор связанной реализации](symbols-0966.md#sym-965051)

Комментарий исходника

```
Reset our internal arrays
```

<a id="sym-965087"></a>

## SWidgetSnapshotVisualizer::DECLARE_DELEGATE_OneParam

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 133 · prototype

```
SWidgetSnapshotVisualizer::DECLARE_DELEGATE_OneParam(FOnWidgetPathPicked,const TArray<TSharedRef<FWidgetReflectorNodeBase>> &)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetPathPicked,const TArray<TSharedRef<FWidgetReflectorNodeBase>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965088"></a>

## SWidgetSnapshotVisualizer::DECLARE_DELEGATE_OneParam

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 134 · prototype

```
SWidgetSnapshotVisualizer::DECLARE_DELEGATE_OneParam(FOnSnapshotWidgetAction,FWidgetReflectorNodeBase::TPointerAsInt)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSnapshotWidgetAction,FWidgetReflectorNodeBase::TPointerAsInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965089"></a>

## SWidgetSnapshotVisualizer::SLATE_BEGIN_ARGS

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 136 · function

```
SWidgetSnapshotVisualizer::SLATE_BEGIN_ARGS(SWidgetSnapshotVisualizer)
```

AST · строки 136–138

```
137 Инициализирует — : _SnapshotData(nullptr)
138 Пустое тело функции.
```

<a id="sym-965090"></a>

## SWidgetSnapshotVisualizer::SLATE_ARGUMENT

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 140 · prototype

```
SWidgetSnapshotVisualizer::SLATE_ARGUMENT(const FWidgetSnapshotData *,SnapshotData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-965091"></a>

## SWidgetSnapshotVisualizer::SnapshotDataUpdated

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 150 · prototype

```
void SWidgetSnapshotVisualizer::SnapshotDataUpdated()
```

[Разбор связанной реализации](symbols-0966.md#sym-965053)

Комментарий исходника

```
Called when the snapshot data we're observing is changed. This allows us to update our view.
```

<a id="sym-965092"></a>

## SWidgetSnapshotVisualizer::SetSelectedWidgets

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 153 · prototype

```
void SWidgetSnapshotVisualizer::SetSelectedWidgets(const TArray<TSharedRef<FWidgetReflectorNodeBase>> & InSelectedWidgets)
```

[Разбор связанной реализации](symbols-0966.md#sym-965054)

Комментарий исходника

```
Called to update the list of selected widgets
```

<a id="sym-965093"></a>

## SWidgetSnapshotVisualizer::OnPreviewKeyDown

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 156 · prototype

```
FReply SWidgetSnapshotVisualizer::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0966.md#sym-965055)

Комментарий исходника

```
SWidget interface
```

<a id="sym-965094"></a>

## SWidgetSnapshotVisualizer::OnWindowSelectionChanged

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 160 · prototype

```
void SWidgetSnapshotVisualizer::OnWindowSelectionChanged(TSharedPtr<FWidgetReflectorNodeBase> InWindow,ESelectInfo::Type InReason)
```

[Разбор связанной реализации](symbols-0966.md#sym-965056)

Комментарий исходника

```
Called when the selected window is changed in the combo box. Used to update our view.
```

<a id="sym-965095"></a>

## SWidgetSnapshotVisualizer::GetWindowPickerComboItemText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 163 · prototype

```
FText SWidgetSnapshotVisualizer::GetWindowPickerComboItemText(TSharedPtr<FWidgetReflectorNodeBase> InWindow)
```

[Разбор связанной реализации](symbols-0966.md#sym-965057)

Комментарий исходника

```
Get the combo item text to use for the given window
```

<a id="sym-965096"></a>

## SWidgetSnapshotVisualizer::GetSelectedWindowComboItemText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 166 · prototype

```
FText SWidgetSnapshotVisualizer::GetSelectedWindowComboItemText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965058)

Комментарий исходника

```
Get the combo item text for the currently selected window
```

<a id="sym-965097"></a>

## SWidgetSnapshotVisualizer::GenerateWindowPickerComboItem

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 169 · prototype

```
TSharedRef<SWidget> SWidgetSnapshotVisualizer::GenerateWindowPickerComboItem(TSharedPtr<FWidgetReflectorNodeBase> InWindow) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965059)

Комментарий исходника

```
Create a widget for the items in the window picker combo box
```

<a id="sym-965098"></a>

## SWidgetSnapshotVisualizer::GetPickWidgetText

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 172 · prototype

```
FText SWidgetSnapshotVisualizer::GetPickWidgetText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965060)

Комментарий исходника

```
Get the current text to use for the "Pick Snapshot Widget" button
```

<a id="sym-965099"></a>

## SWidgetSnapshotVisualizer::GetPickWidgetColor

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 175 · prototype

```
ECheckBoxState SWidgetSnapshotVisualizer::GetPickWidgetColor() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965061)

Комментарий исходника

```
Get the current check state to use for the "Pick Snapshot Widget" button
```

<a id="sym-965100"></a>

## SWidgetSnapshotVisualizer::OnPickWidgetClicked

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 178 · prototype

```
void SWidgetSnapshotVisualizer::OnPickWidgetClicked()
```

[Разбор связанной реализации](symbols-0966.md#sym-965062)

Комментарий исходника

```
Called when the "Pick Snapshot Widget" button is clicked
```

<a id="sym-965101"></a>

## SWidgetSnapshotVisualizer::HasValidSnapshot

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 181 · prototype

```
bool SWidgetSnapshotVisualizer::HasValidSnapshot() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965063)

Комментарий исходника

```
Is there any snapshot data to save, visualized...
```

<a id="sym-965102"></a>

## SWidgetSnapshotVisualizer::HandleGetNavigationSimulationListVisibility

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 184 · prototype

```
EVisibility SWidgetSnapshotVisualizer::HandleGetNavigationSimulationListVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965064)

Комментарий исходника

```
Should we show the Navigation Event Simulation List.
```

<a id="sym-965103"></a>

## SWidgetSnapshotVisualizer::OnSaveSnapshotClicked

Source/Developer/SlateReflector/Private/Widgets/SWidgetSnapshotVisualizer.h, строка 188 · prototype

```
void SWidgetSnapshotVisualizer::OnSaveSnapshotClicked()
```

[Разбор связанной реализации](symbols-0966.md#sym-965065)

Комментарий исходника

```
Called when the "Save Snapshot" button is clicked
```

<a id="sym-965104"></a>

## INavigationEventSimulationView::SLATE_BEGIN_ARGS

Source/Developer/SlateReflector/Public/INavigationEventSimulationView.h, строка 14 · function

```
INavigationEventSimulationView::SLATE_BEGIN_ARGS(INavigationEventSimulationView)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-965105"></a>

## INavigationEventSimulationView::SLATE_END_ARGS

Source/Developer/SlateReflector/Public/INavigationEventSimulationView.h, строка 15 · prototype

```
INavigationEventSimulationView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-965106"></a>

## INavigationEventSimulationView::SelectWidget

Source/Developer/SlateReflector/Public/INavigationEventSimulationView.h, строка 18 · prototype

```
void INavigationEventSimulationView::SelectWidget(const TSharedPtr<SWidget> & Widget)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965107"></a>

## INavigationEventSimulationView::PaintSimuationResult

Source/Developer/SlateReflector/Public/INavigationEventSimulationView.h, строка 19 · prototype

```
int32 INavigationEventSimulationView::PaintSimuationResult(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965108"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FSimpleWidgetDelegate,TWeakPtr<const SWidget>)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FSimpleWidgetDelegate,TWeakPtr<const SWidget>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965109"></a>

## ISlateReflectorModule::DisplayWidgetReflector

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 33 · prototype

```
void ISlateReflectorModule::DisplayWidgetReflector()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965110"></a>

## ISlateReflectorModule::DisplayTextureAtlasVisualizer

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 38 · prototype

```
void ISlateReflectorModule::DisplayTextureAtlasVisualizer()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965111"></a>

## ISlateReflectorModule::DisplayFontAtlasVisualizer

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 43 · prototype

```
void ISlateReflectorModule::DisplayFontAtlasVisualizer()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965112"></a>

## ISlateReflectorModule::RegisterTabSpawner

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 50 · prototype

```
void ISlateReflectorModule::RegisterTabSpawner(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965113"></a>

## ISlateReflectorModule::UnregisterTabSpawner

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 53 · prototype

```
void ISlateReflectorModule::UnregisterTabSpawner()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965114"></a>

## ISlateReflectorModule::GetNavigationEventSimulator

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 56 · prototype

```
FSlateNavigationEventSimulator * ISlateReflectorModule::GetNavigationEventSimulator() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965115"></a>

## ISlateReflectorModule::CreateNavigationEventSimulationView

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 59 · prototype

```
TSharedRef<INavigationEventSimulationView> ISlateReflectorModule::CreateNavigationEventSimulationView(const FNavigationEventSimulationViewArgs & DetailsViewArgs)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965116"></a>

## ISlateReflectorModule::~ISlateReflectorModule

Source/Developer/SlateReflector/Public/ISlateReflectorModule.h, строка 64 · prototype

```
ISlateReflectorModule::~ISlateReflectorModule()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965117"></a>

## FSlateNavigationEventSimulator::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 44 · prototype

```
FSlateNavigationEventSimulator::DECLARE_DELEGATE_RetVal_TwoParams(TOptional<FWidgetPath>,FHandleNavigation,uint32,const TSharedPtr<SWidget> &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FWidgetPath>,FHandleNavigation,uint32,const TSharedPtr<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-965118"></a>

## FSlateNavigationEventSimulator::ToText

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 51 · prototype

```
UE_API FText FSlateNavigationEventSimulator::ToText(ENavigationStyle NavigationStyle)
```

[Разбор связанной реализации](symbols-0965.md#sym-964277)

<a id="sym-965119"></a>

## FSlateNavigationEventSimulator::ToText

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 59 · prototype

```
UE_API FText FSlateNavigationEventSimulator::ToText(ERoutedReason RoutedReason)
```

[Разбор связанной реализации](symbols-0965.md#sym-964278)

<a id="sym-965120"></a>

## FSlateNavigationEventSimulator::FSimulatedReply::FSimulatedReply

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 63 · prototype

```
FSlateNavigationEventSimulator::FSimulatedReply::FSimulatedReply()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965121"></a>

## FSlateNavigationEventSimulator::FSimulatedReply::FSimulatedReply

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 64 · prototype

```
FSlateNavigationEventSimulator::FSimulatedReply::FSimulatedReply(const FNavigationReply &)
```

[Разбор связанной реализации](symbols-0965.md#sym-964279)

<a id="sym-965122"></a>

## FSlateNavigationEventSimulator::FSimulationResult::IsHandled

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 105 · function

```
bool FSlateNavigationEventSimulator::FSimulationResult::IsHandled() const
```

AST · строки 105–105

```
105 Возвращает NavigationDestination.IsValid() || bAlwaysHandleNavigationAttempt || bHandledByViewport
```

<a id="sym-965123"></a>

## FSlateNavigationEventSimulator::FSimulationResult::IsValid

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 106 · function

```
bool FSlateNavigationEventSimulator::FSimulationResult::IsValid() const
```

Результат определяет оператор != для левого операнда NavigationType и правого операнда EUINavigation::Invalid.

AST · строки 106–106

```
106 Возвращает NavigationType != EUINavigation::Invalid
```

<a id="sym-965124"></a>

## FSlateNavigationEventSimulator::SimulateForEachWidgets

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 113 · prototype

```
UE_API TArray<FSimulationResult> FSlateNavigationEventSimulator::SimulateForEachWidgets(const FWidgetPath & WidgetPath,int32 UserIndex,ENavigationGenesis Genesis,ENavigationStyle Navigation)
```

Комментарий исходника

```
Simulate for each widgets that are enabled and support keyboard focus
```

<a id="sym-965125"></a>

## FSlateNavigationEventSimulator::SimulateForEachWidgets

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 114 · prototype

```
UE_API TArray<FSimulationResult> FSlateNavigationEventSimulator::SimulateForEachWidgets(const TSharedRef<SWindow> & Window,int32 UserIndex,ENavigationGenesis Genesis,ENavigationStyle Navigation)
```

Реализация для этой записи пока не установлена.

<a id="sym-965126"></a>

## FSlateNavigationEventSimulator::SimulateForEachWidgets

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 115 · prototype

```
UE_API TArray<FSimulationResult> FSlateNavigationEventSimulator::SimulateForEachWidgets(const FWidgetPath & WidgetPath,int32 UserIndex,ENavigationGenesis Genesis,EUINavigation Navigation)
```

Реализация для этой записи пока не установлена.

<a id="sym-965127"></a>

## FSlateNavigationEventSimulator::SimulateForEachWidgets

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 116 · prototype

```
UE_API TArray<FSimulationResult> FSlateNavigationEventSimulator::SimulateForEachWidgets(const TSharedRef<SWindow> & Window,int32 UserIndex,ENavigationGenesis Genesis,EUINavigation Navigation)
```

Реализация для этой записи пока не установлена.

<a id="sym-965128"></a>

## FSlateNavigationEventSimulator::Simulate

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 121 · prototype

```
UE_API TArray<FSimulationResult> FSlateNavigationEventSimulator::Simulate(const FWidgetPath & WidgetPath,int32 UserIndex,ENavigationGenesis Genesis,ENavigationStyle Navigation)
```

Комментарий исходника

```
Simulate a navigation event for a widget
```

<a id="sym-965129"></a>

## FSlateNavigationEventSimulator::Simulate

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 122 · prototype

```
UE_API FSimulationResult FSlateNavigationEventSimulator::Simulate(const FWidgetPath & WidgetPath,int32 UserIndex,ENavigationGenesis Genesis,EUINavigation Navigation)
```

[Разбор связанной реализации](symbols-0965.md#sym-964287)

<a id="sym-965130"></a>

## FSlateNavigationEventSimulator::InterpretResult

Source/Developer/SlateReflector/Public/SlateNavigationEventSimulator.h, строка 129 · prototype

```
FSimulationResult FSlateNavigationEventSimulator::InterpretResult(const FWidgetPath & WidgetPath,const FNavigationEvent & NavigationEvent,const FNavigationReply & Reply,const FArrangedWidget & BoundaryWidget)
```

[Разбор связанной реализации](symbols-0965.md#sym-964288)

<a id="sym-965131"></a>

## FDefaultSourceCodeAccessor::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 7 · function

```
bool FDefaultSourceCodeAccessor::CanAccessSourceCode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7–10

```
9 Возвращает false
```

<a id="sym-965132"></a>

## FDefaultSourceCodeAccessor::GetFName

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 12 · function

```
FName FDefaultSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FName("None")
```

<a id="sym-965133"></a>

## FDefaultSourceCodeAccessor::GetNameText

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 17 · function

```
FText FDefaultSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "DefaultDisplayName", "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("DefaultDisplayName", "None")
```

<a id="sym-965134"></a>

## FDefaultSourceCodeAccessor::GetDescriptionText

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 22 · function

```
FText FDefaultSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "DefaultDisplayDesc", "Do not open source code files.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("DefaultDisplayDesc", "Do not open source code files.")
```

<a id="sym-965135"></a>

## FDefaultSourceCodeAccessor::OpenSolution

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 27 · function

```
bool FDefaultSourceCodeAccessor::OpenSolution()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-965136"></a>

## FDefaultSourceCodeAccessor::OpenSolutionAtPath

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 32 · function

```
bool FDefaultSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-965137"></a>

## FDefaultSourceCodeAccessor::DoesSolutionExist

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 37 · function

```
bool FDefaultSourceCodeAccessor::DoesSolutionExist() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-965138"></a>

## FDefaultSourceCodeAccessor::OpenFileAtLine

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 42 · function

```
bool FDefaultSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-965139"></a>

## FDefaultSourceCodeAccessor::OpenSourceFiles

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 47 · function

```
bool FDefaultSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-965140"></a>

## FDefaultSourceCodeAccessor::AddSourceFiles

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 52 · function

```
bool FDefaultSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-965141"></a>

## FDefaultSourceCodeAccessor::SaveAllOpenDocuments

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 57 · function

```
bool FDefaultSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-965142"></a>

## FDefaultSourceCodeAccessor::Tick

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.cpp, строка 62 · function

```
void FDefaultSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-965143"></a>

## FDefaultSourceCodeAccessor::RefreshAvailability

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 12 · function

```
void FDefaultSourceCodeAccessor::RefreshAvailability()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-965144"></a>

## FDefaultSourceCodeAccessor::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 13 · prototype

```
bool FDefaultSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965131)

<a id="sym-965145"></a>

## FDefaultSourceCodeAccessor::GetFName

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 14 · prototype

```
FName FDefaultSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965132)

<a id="sym-965146"></a>

## FDefaultSourceCodeAccessor::GetNameText

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 15 · prototype

```
FText FDefaultSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965133)

<a id="sym-965147"></a>

## FDefaultSourceCodeAccessor::GetDescriptionText

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 16 · prototype

```
FText FDefaultSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965134)

<a id="sym-965148"></a>

## FDefaultSourceCodeAccessor::OpenSolution

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 17 · prototype

```
bool FDefaultSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0966.md#sym-965135)

<a id="sym-965149"></a>

## FDefaultSourceCodeAccessor::OpenSolutionAtPath

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 18 · prototype

```
bool FDefaultSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0966.md#sym-965136)

<a id="sym-965150"></a>

## FDefaultSourceCodeAccessor::DoesSolutionExist

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 19 · prototype

```
bool FDefaultSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965137)

<a id="sym-965151"></a>

## FDefaultSourceCodeAccessor::OpenFileAtLine

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 20 · prototype

```
bool FDefaultSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0966.md#sym-965138)

<a id="sym-965152"></a>

## FDefaultSourceCodeAccessor::OpenSourceFiles

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 21 · prototype

```
bool FDefaultSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0966.md#sym-965139)

<a id="sym-965153"></a>

## FDefaultSourceCodeAccessor::AddSourceFiles

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 22 · prototype

```
bool FDefaultSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0966.md#sym-965140)

<a id="sym-965154"></a>

## FDefaultSourceCodeAccessor::SaveAllOpenDocuments

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 23 · prototype

```
bool FDefaultSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965141)

<a id="sym-965155"></a>

## FDefaultSourceCodeAccessor::Tick

Source/Developer/SourceCodeAccess/Private/DefaultSourceCodeAccessor.h, строка 24 · prototype

```
void FDefaultSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0966.md#sym-965142)

<a id="sym-965156"></a>

## ISourceCodeAccessor::GetStyleSet

Source/Developer/SourceCodeAccess/Private/ISourceCodeAccessor.cpp, строка 7 · function

```
FName ISourceCodeAccessor::GetStyleSet() const
```

Возвращает результат FAppStyle::GetAppStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FAppStyle::GetAppStyleSetName()
```

<a id="sym-965157"></a>

## IMPLEMENT_MODULE

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FSourceCodeAccessModule,SourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-965158"></a>

## LLM_DEFINE_TAG

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 16 · prototype

```
LLM_DEFINE_TAG(SourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-965159"></a>

## FSourceCodeAccessModule::FSourceCodeAccessModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 21 · function

```
FSourceCodeAccessModule::FSourceCodeAccessModule()
```

AST · строки 21–23

```
22 Инициализирует — : CurrentSourceCodeAccessor(nullptr)
23 Пустое тело функции.
```

<a id="sym-965160"></a>

## FSourceCodeAccessModule::StartupModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 26 · function

```
void FSourceCodeAccessModule::StartupModule()
```

AST · строки 26–50

```
28 Вызывает LLM_SCOPE_BYTAG(SourceCodeAccess)
30 Вызывает GetMutableDefault<USourceCodeAccessSettings>()->LoadConfig()
33 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FSourceCodeAccessModule::HandleModularFeatureRegistered)
34 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddRaw(this, &FSourceCodeAccessModule::HandleModularFeatureUnregistered)
37 Вызывает IModularFeatures::Get().RegisterModularFeature(SourceCodeAccessorFeatureName, &DefaultSourceCodeAccessor)
40 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
42 Если (SettingsModule != nullptr)
44   Вызывает SettingsModule->RegisterSettings("Editor", "General", "Source Code", LOCTEXT("TargetSettingsName", "Source Code"), LOCTEXT("TargetSettingsDescription", "Control how the editor accesses source code."), GetMutableDefault<USourceCodeAccessSettings>() )
```

<a id="sym-965161"></a>

## FSourceCodeAccessModule::ShutdownModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 53 · function

```
void FSourceCodeAccessModule::ShutdownModule()
```

AST · строки 53–69

```
56 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
58 Если (SettingsModule != nullptr)
60   Вызывает SettingsModule->UnregisterSettings("Editor", "General", "Source Code")
64 Вызывает IModularFeatures::Get().UnregisterModularFeature(SourceCodeAccessorFeatureName, &DefaultSourceCodeAccessor)
67 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
68 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-965162"></a>

## FSourceCodeAccessModule::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 72 · function

```
bool FSourceCodeAccessModule::CanAccessSourceCode() const
```

Возвращает результат CurrentSourceCodeAccessor->CanAccessSourceCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает CurrentSourceCodeAccessor->CanAccessSourceCode()
```

<a id="sym-965163"></a>

## FSourceCodeAccessModule::CanCompileSourceCode

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 77 · function

```
bool FSourceCodeAccessModule::CanCompileSourceCode() const
```

AST · строки 77–86

```
79 Ветка препроцессора — #if PLATFORM_WINDOWS
81   Возвращает IsSourceCodeAccessorAvailable("VisualStudio2022") || IsSourceCodeAccessorAvailable("VisualStudio2026")
82   Ветка препроцессора — #else
84     Возвращает CanAccessSourceCode()
```

<a id="sym-965164"></a>

## FSourceCodeAccessModule::IsSourceCodeAccessorAvailable

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 88 · function

```
bool FSourceCodeAccessModule::IsSourceCodeAccessorAvailable(FName Name) const
```

AST · строки 88–98

```
90 Перебор — for (ISourceCodeAccessor* Accessor : IModularFeatures::Get().GetModularFeatureImplementations<ISourceCodeAccessor>(SourceCodeAccessorFeatureName))
92   Если (Accessor->GetFName() == Name)
94     Возвращает Accessor->CanAccessSourceCode()
97 Возвращает false
```

<a id="sym-965165"></a>

## FSourceCodeAccessModule::GetAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 100 · function

```
ISourceCodeAccessor & FSourceCodeAccessModule::GetAccessor() const
```

Границы Ctags · строки 100–103

```
102 Возвращает *CurrentSourceCodeAccessor
```

<a id="sym-965166"></a>

## FSourceCodeAccessModule::SetAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 106 · function

```
void FSourceCodeAccessModule::SetAccessor(const FName & InName)
```

AST · строки 106–126

```
108 Объявляет — const int32 FeatureCount = IModularFeatures::Get().GetModularFeatureImplementationCount(SourceCodeAccessorFeatureName);
109 Цикл — for(int32 FeatureIndex = 0; FeatureIndex < FeatureCount; FeatureIndex++)
111   Объявляет — IModularFeature* Feature = IModularFeatures::Get().GetModularFeatureImplementation(SourceCodeAccessorFeatureName, FeatureIndex);
112   Вызывает check(Feature)
114   Объявляет — ISourceCodeAccessor& Accessor = *static_cast<ISourceCodeAccessor*>(Feature);
115   Если (InName == Accessor.GetFName())
117     Записывает в CurrentSourceCodeAccessor значение static_cast<ISourceCodeAccessor*>(Feature)
118     Если (FSlateApplication::IsInitialized())
120       Вызывает FSlateApplication::Get().SetWidgetReflectorSourceAccessDelegate( FAccessSourceCode::CreateRaw( CurrentSourceCodeAccessor, &ISourceCodeAccessor::OpenFileAtLine ) )
121       Вызывает FSlateApplication::Get().SetWidgetReflectorQuerySourceAccessDelegate( FQueryAccessSourceCode::CreateRaw( CurrentSourceCodeAccessor, &ISourceCodeAccessor::CanAccessSourceCode ) )
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-965167"></a>

## FSourceCodeAccessModule::OnLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 129 · function

```
FLaunchingCodeAccessor & FSourceCodeAccessModule::OnLaunchingCodeAccessor()
```

Границы Ctags · строки 129–132

```
131 Возвращает LaunchingCodeAccessorDelegate
```

<a id="sym-965168"></a>

## FSourceCodeAccessModule::OnDoneLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 134 · function

```
FDoneLaunchingCodeAccessor & FSourceCodeAccessModule::OnDoneLaunchingCodeAccessor()
```

Границы Ctags · строки 134–137

```
136 Возвращает DoneLaunchingCodeAccessorDelegate
```

<a id="sym-965169"></a>

## FSourceCodeAccessModule::OnOpenFileFailed

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 140 · function

```
FOpenFileFailed & FSourceCodeAccessModule::OnOpenFileFailed()
```

Границы Ctags · строки 140–143

```
142 Возвращает OpenFileFailedDelegate
```

<a id="sym-965170"></a>

## FSourceCodeAccessModule::HandleModularFeatureRegistered

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 146 · function

```
void FSourceCodeAccessModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 146–173

```
148 Если (Type == SourceCodeAccessorFeatureName)
150   Записывает в CurrentSourceCodeAccessor значение &DefaultSourceCodeAccessor
152   Объявляет — const FString PreferredAccessor = GetDefault<USourceCodeAccessSettings>()->PreferredAccessor;
154   Объявляет — const int32 FeatureCount = IModularFeatures::Get().GetModularFeatureImplementationCount(Type);
155   Цикл — for(int32 FeatureIndex = 0; FeatureIndex < FeatureCount; FeatureIndex++)
157     Объявляет — IModularFeature* Feature = IModularFeatures::Get().GetModularFeatureImplementation(Type, FeatureIndex);
158     Вызывает check(Feature)
160     Объявляет — ISourceCodeAccessor& Accessor = *static_cast<ISourceCodeAccessor*>(Feature);
161     Если (PreferredAccessor == Accessor.GetFName().ToString())
163       Записывает в CurrentSourceCodeAccessor значение static_cast<ISourceCodeAccessor*>(Feature)
164       Если (FSlateApplication::IsInitialized())
166         Вызывает FSlateApplication::Get().SetWidgetReflectorSourceAccessDelegate( FAccessSourceCode::CreateRaw( CurrentSourceCodeAccessor, &ISourceCodeAccessor::OpenFileAtLine ) )
167         Вызывает FSlateApplication::Get().SetWidgetReflectorQuerySourceAccessDelegate( FQueryAccessSourceCode::CreateRaw( CurrentSourceCodeAccessor, &ISourceCodeAccessor::CanAccessSourceCode ) )
169       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-965171"></a>

## FSourceCodeAccessModule::HandleModularFeatureUnregistered

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.cpp, строка 176 · function

```
void FSourceCodeAccessModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 176–182

```
178 Если (Type == SourceCodeAccessorFeatureName && CurrentSourceCodeAccessor == static_cast<ISourceCodeAccessor*>(ModularFeature))
180   Записывает в CurrentSourceCodeAccessor значение &DefaultSourceCodeAccessor
```

<a id="sym-965172"></a>

## FSourceCodeAccessModule::FSourceCodeAccessModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 18 · prototype

```
FSourceCodeAccessModule::FSourceCodeAccessModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965159)

Комментарий исходника

```
Default constructor.
```

<a id="sym-965173"></a>

## FSourceCodeAccessModule::StartupModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 24 · prototype

```
void FSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965160)

<a id="sym-965174"></a>

## FSourceCodeAccessModule::ShutdownModule

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 25 · prototype

```
void FSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965161)

<a id="sym-965175"></a>

## FSourceCodeAccessModule::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 31 · prototype

```
bool FSourceCodeAccessModule::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965162)

<a id="sym-965176"></a>

## FSourceCodeAccessModule::CanCompileSourceCode

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 32 · prototype

```
bool FSourceCodeAccessModule::CanCompileSourceCode() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965163)

<a id="sym-965177"></a>

## FSourceCodeAccessModule::GetAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 33 · prototype

```
ISourceCodeAccessor & FSourceCodeAccessModule::GetAccessor() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965165)

<a id="sym-965178"></a>

## FSourceCodeAccessModule::SetAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 34 · prototype

```
void FSourceCodeAccessModule::SetAccessor(const FName & InName)
```

[Разбор связанной реализации](symbols-0966.md#sym-965166)

<a id="sym-965179"></a>

## FSourceCodeAccessModule::OnLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 35 · prototype

```
FLaunchingCodeAccessor & FSourceCodeAccessModule::OnLaunchingCodeAccessor()
```

[Разбор связанной реализации](symbols-0966.md#sym-965167)

<a id="sym-965180"></a>

## FSourceCodeAccessModule::OnDoneLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 36 · prototype

```
FDoneLaunchingCodeAccessor & FSourceCodeAccessModule::OnDoneLaunchingCodeAccessor()
```

[Разбор связанной реализации](symbols-0966.md#sym-965168)

<a id="sym-965181"></a>

## FSourceCodeAccessModule::OnOpenFileFailed

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 37 · prototype

```
FOpenFileFailed & FSourceCodeAccessModule::OnOpenFileFailed()
```

[Разбор связанной реализации](symbols-0966.md#sym-965169)

<a id="sym-965182"></a>

## FSourceCodeAccessModule::HandleModularFeatureRegistered

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 42 · prototype

```
void FSourceCodeAccessModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0966.md#sym-965170)

Комментарий исходника

```
Handle when one of the modular features we are interested in is registered
```

<a id="sym-965183"></a>

## FSourceCodeAccessModule::HandleModularFeatureUnregistered

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 45 · prototype

```
void FSourceCodeAccessModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0966.md#sym-965171)

Комментарий исходника

```
Handle when one of the modular features we are interested in is unregistered
```

<a id="sym-965184"></a>

## FSourceCodeAccessModule::IsSourceCodeAccessorAvailable

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessModule.h, строка 48 · prototype

```
bool FSourceCodeAccessModule::IsSourceCodeAccessorAvailable(FName Name) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965164)

Комментарий исходника

```
Checks if a source code accessor with the given name is available
```

<a id="sym-965185"></a>

## USourceCodeAccessSettings::USourceCodeAccessSettings

Source/Developer/SourceCodeAccess/Private/SourceCodeAccessSettings.cpp, строка 8 · function

```
USourceCodeAccessSettings::USourceCodeAccessSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–24

```
9 Инициализирует — : Super(ObjectInitializer)
11 Ветка препроцессора — #if PLATFORM_WINDOWS
12   Записывает в PreferredAccessor значение TEXT("VisualStudioSourceCodeAccessor")
13   Ветка препроцессора — #elif PLATFORM_MAC
14     Записывает в PreferredAccessor значение TEXT("XCodeSourceCodeAccessor")
15     Ветка препроцессора — #elif PLATFORM_LINUX
16       Если (!GConfig->GetString(TEXT("/Script/SourceCodeAccess.SourceCodeAccessSettings"), TEXT("PreferredAccessor"), PreferredAccessor, GEditorSettingsIni))
19         Записывает в PreferredAccessor значение TEXT("VisualStudioCode")
22       Вызывает UE_LOGF(LogHAL, Log, "Linux SourceCodeAccessSettings: %ls", *PreferredAccessor)
```

<a id="sym-965186"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE(FLaunchingCodeAccessor)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FLaunchingCodeAccessor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-965187"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDoneLaunchingCodeAccessor,const bool)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FDoneLaunchingCodeAccessor,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965188"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOpenFileFailed,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOpenFileFailed,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965189"></a>

## ISourceCodeAccessModule::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 35 · prototype

```
bool ISourceCodeAccessModule::CanAccessSourceCode() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965190"></a>

## ISourceCodeAccessModule::CanCompileSourceCode

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 41 · prototype

```
bool ISourceCodeAccessModule::CanCompileSourceCode() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965191"></a>

## ISourceCodeAccessModule::GetAccessor

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 47 · prototype

```
ISourceCodeAccessor & ISourceCodeAccessModule::GetAccessor() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965192"></a>

## ISourceCodeAccessModule::SetAccessor

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 53 · prototype

```
void ISourceCodeAccessModule::SetAccessor(const FName & InName)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965193"></a>

## ISourceCodeAccessModule::OnLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 56 · prototype

```
FLaunchingCodeAccessor & ISourceCodeAccessModule::OnLaunchingCodeAccessor()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965194"></a>

## ISourceCodeAccessModule::OnDoneLaunchingCodeAccessor

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 59 · prototype

```
FDoneLaunchingCodeAccessor & ISourceCodeAccessModule::OnDoneLaunchingCodeAccessor()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965195"></a>

## ISourceCodeAccessModule::OnOpenFileFailed

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessModule.h, строка 62 · prototype

```
FOpenFileFailed & ISourceCodeAccessModule::OnOpenFileFailed()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965196"></a>

## ISourceCodeAccessor::~ISourceCodeAccessor

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 14 · prototype

```
ISourceCodeAccessor::~ISourceCodeAccessor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965197"></a>

## ISourceCodeAccessor::RefreshAvailability

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 21 · prototype

```
void ISourceCodeAccessor::RefreshAvailability()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965198"></a>

## ISourceCodeAccessor::CanAccessSourceCode

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 27 · prototype

```
bool ISourceCodeAccessor::CanAccessSourceCode() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965199"></a>

## ISourceCodeAccessor::GetFName

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 33 · prototype

```
FName ISourceCodeAccessor::GetFName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965200"></a>

## ISourceCodeAccessor::GetNameText

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 39 · prototype

```
FText ISourceCodeAccessor::GetNameText() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965201"></a>

## ISourceCodeAccessor::GetDescriptionText

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 45 · prototype

```
FText ISourceCodeAccessor::GetDescriptionText() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965202"></a>

## ISourceCodeAccessor::OpenSolution

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 51 · prototype

```
bool ISourceCodeAccessor::OpenSolution()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965203"></a>

## ISourceCodeAccessor::OpenSolutionAtPath

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 58 · prototype

```
bool ISourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965204"></a>

## ISourceCodeAccessor::DoesSolutionExist

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 64 · prototype

```
bool ISourceCodeAccessor::DoesSolutionExist() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965205"></a>

## ISourceCodeAccessor::OpenFileAtLine

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 73 · prototype

```
bool ISourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965206"></a>

## ISourceCodeAccessor::OpenSourceFiles

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 79 · prototype

```
bool ISourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965207"></a>

## ISourceCodeAccessor::AddSourceFiles

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 87 · prototype

```
bool ISourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965208"></a>

## ISourceCodeAccessor::SaveAllOpenDocuments

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 94 · prototype

```
bool ISourceCodeAccessor::SaveAllOpenDocuments() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965209"></a>

## ISourceCodeAccessor::Tick

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 100 · prototype

```
void ISourceCodeAccessor::Tick(const float DeltaTime)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965210"></a>

## ISourceCodeAccessor::GetOpenIconName

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 106 · function

```
FName ISourceCodeAccessor::GetOpenIconName() const
```

Возвращает результат FName с аргументами "MainFrame.OpenSourceCodeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FName("MainFrame.OpenSourceCodeEditor")
```

<a id="sym-965211"></a>

## ISourceCodeAccessor::GetRefreshIconName

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 115 · function

```
FName ISourceCodeAccessor::GetRefreshIconName() const
```

Возвращает результат FName с аргументами "MainFrame.RefreshSourceCodeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FName("MainFrame.RefreshSourceCodeEditor")
```

<a id="sym-965212"></a>

## ISourceCodeAccessor::GetStyleSet

Source/Developer/SourceCodeAccess/Public/ISourceCodeAccessor.h, строка 125 · prototype

```
FName ISourceCodeAccessor::GetStyleSet() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965156)

Комментарий исходника

```
Get the style set where custom icons for the editors are defined.
By default uses FAppStyle::GetAppStyleSetName() == "CoreStyle"
@return the default style set for icons
```

<a id="sym-965213"></a>

## FDefaultSourceControlProvider::Init

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 12 · function

```
void FDefaultSourceControlProvider::Init(bool bForceConnection)
```

AST · строки 12–15

```
14 Вызывает FMessageLog("SourceControl").Info(LOCTEXT("SourceControlDisabled", "Revision control is disabled"))
```

<a id="sym-965214"></a>

## FDefaultSourceControlProvider::Close

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 17 · function

```
void FDefaultSourceControlProvider::Close()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-965215"></a>

## FDefaultSourceControlProvider::GetStatusText

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 22 · function

```
FText FDefaultSourceControlProvider::GetStatusText() const
```

Возвращает результат LOCTEXT с аргументами "SourceControlDisabled", "Revision control is disabled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("SourceControlDisabled", "Revision control is disabled")
```

<a id="sym-965216"></a>

## FDefaultSourceControlProvider::GetStatus

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 28 · function

```
TMap<ISourceControlProvider::EStatus,FString> FDefaultSourceControlProvider::GetStatus() const
```

AST · строки 28–34

```
30 Объявляет — TMap<EStatus, FString> Result;
31 Вызывает Result.Add(EStatus::Enabled, IsEnabled() ? TEXT("Yes") : TEXT("No") )
32 Вызывает Result.Add(EStatus::Connected, (IsEnabled() && IsAvailable()) ? TEXT("Yes") : TEXT("No") )
33 Возвращает Result
```

<a id="sym-965217"></a>

## FDefaultSourceControlProvider::IsAvailable

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 36 · function

```
bool FDefaultSourceControlProvider::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-965218"></a>

## FDefaultSourceControlProvider::IsEnabled

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 41 · function

```
bool FDefaultSourceControlProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-965219"></a>

## FDefaultSourceControlProvider::GetName

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 46 · function

```
const FName & FDefaultSourceControlProvider::GetName(void) const
```

Границы Ctags · строки 46–50

```
48 Объявляет — static FName ProviderName("None");
49 Возвращает ProviderName
```

<a id="sym-965220"></a>

## FDefaultSourceControlProvider::GetState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 52 · function

```
ECommandResult::Type FDefaultSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlState,ESPMode::ThreadSafe>> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 52–55

```
54 Возвращает ECommandResult::Failed
```

<a id="sym-965221"></a>

## FDefaultSourceControlProvider::GetState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 57 · function

```
ECommandResult::Type FDefaultSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 57–60

```
59 Возвращает ECommandResult::Failed
```

<a id="sym-965222"></a>

## FDefaultSourceControlProvider::GetCachedStateByPredicate

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 62 · function

```
TArray<FSourceControlStateRef> FDefaultSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

AST · строки 62–65

```
64 Возвращает TArray<FSourceControlStateRef>()
```

<a id="sym-965223"></a>

## FDefaultSourceControlProvider::RegisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 67 · function

```
FDelegateHandle FDefaultSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FDelegateHandle()
```

<a id="sym-965224"></a>

## FDefaultSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 72 · function

```
void FDefaultSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-965225"></a>

## FDefaultSourceControlProvider::Execute

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 77 · function

```
ECommandResult::Type FDefaultSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 77–80

```
79 Возвращает ECommandResult::Failed
```

<a id="sym-965226"></a>

## FDefaultSourceControlProvider::CanExecuteOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 82 · function

```
bool FDefaultSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-965227"></a>

## FDefaultSourceControlProvider::CanCancelOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 87 · function

```
bool FDefaultSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-965228"></a>

## FDefaultSourceControlProvider::CancelOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 92 · function

```
void FDefaultSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-965229"></a>

## FDefaultSourceControlProvider::UsesLocalReadOnlyState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 96 · function

```
bool FDefaultSourceControlProvider::UsesLocalReadOnlyState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–99

```
98 Возвращает true
```

<a id="sym-965230"></a>

## FDefaultSourceControlProvider::UsesChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 101 · function

```
bool FDefaultSourceControlProvider::UsesChangelists() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-965231"></a>

## FDefaultSourceControlProvider::UsesUncontrolledChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 106 · function

```
bool FDefaultSourceControlProvider::UsesUncontrolledChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-965232"></a>

## FDefaultSourceControlProvider::UsesCheckout

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 111 · function

```
bool FDefaultSourceControlProvider::UsesCheckout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-965233"></a>

## FDefaultSourceControlProvider::UsesFileRevisions

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 116 · function

```
bool FDefaultSourceControlProvider::UsesFileRevisions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-965234"></a>

## FDefaultSourceControlProvider::UsesSnapshots

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 121 · function

```
bool FDefaultSourceControlProvider::UsesSnapshots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-965235"></a>

## FDefaultSourceControlProvider::UsesSoftRevertOnDelete

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 126 · function

```
bool FDefaultSourceControlProvider::UsesSoftRevertOnDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–129

```
128 Возвращает false
```

<a id="sym-965236"></a>

## FDefaultSourceControlProvider::AllowsDiffAgainstDepot

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 131 · function

```
bool FDefaultSourceControlProvider::AllowsDiffAgainstDepot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-965237"></a>

## FDefaultSourceControlProvider::HasChangesToSync

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 136 · function

```
TOptional<bool> FDefaultSourceControlProvider::HasChangesToSync() const
```

AST · строки 136–139

```
138 Возвращает TOptional<bool>()
```

<a id="sym-965238"></a>

## FDefaultSourceControlProvider::HasChangesToCheckIn

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 141 · function

```
TOptional<bool> FDefaultSourceControlProvider::HasChangesToCheckIn() const
```

AST · строки 141–144

```
143 Возвращает TOptional<bool>()
```

<a id="sym-965239"></a>

## FDefaultSourceControlProvider::Tick

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 146 · function

```
void FDefaultSourceControlProvider::Tick()
```

AST · строки 146–149

```
147 Пустое тело функции.
```

<a id="sym-965240"></a>

## FDefaultSourceControlProvider::GetLabels

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 151 · function

```
TArray<TSharedRef<ISourceControlLabel>> FDefaultSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

AST · строки 151–154

```
153 Возвращает TArray< TSharedRef<ISourceControlLabel> >()
```

<a id="sym-965241"></a>

## FDefaultSourceControlProvider::GetChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 156 · function

```
TArray<FSourceControlChangelistRef> FDefaultSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 156–159

```
158 Возвращает TArray<FSourceControlChangelistRef>()
```

<a id="sym-965242"></a>

## FDefaultSourceControlProvider::MakeSettingsWidget

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.cpp, строка 162 · function

```
TSharedRef<class SWidget> FDefaultSourceControlProvider::MakeSettingsWidget() const
```

AST · строки 162–165

```
164 Возвращает SNullWidget::NullWidget
```

<a id="sym-965243"></a>

## FDefaultSourceControlProvider::Init

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 17 · prototype

```
void FDefaultSourceControlProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0966.md#sym-965213)

Комментарий исходника

```
ISourceControlProvider implementation
```

<a id="sym-965244"></a>

## FDefaultSourceControlProvider::Close

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 18 · prototype

```
void FDefaultSourceControlProvider::Close()
```

[Разбор связанной реализации](symbols-0966.md#sym-965214)

<a id="sym-965245"></a>

## FDefaultSourceControlProvider::GetStatusText

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 19 · prototype

```
FText FDefaultSourceControlProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965215)

<a id="sym-965246"></a>

## FDefaultSourceControlProvider::GetStatus

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 20 · prototype

```
TMap<EStatus,FString> FDefaultSourceControlProvider::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-965247"></a>

## FDefaultSourceControlProvider::IsAvailable

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 21 · prototype

```
bool FDefaultSourceControlProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965217)

<a id="sym-965248"></a>

## FDefaultSourceControlProvider::IsEnabled

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 22 · prototype

```
bool FDefaultSourceControlProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965218)

<a id="sym-965249"></a>

## FDefaultSourceControlProvider::GetName

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 23 · prototype

```
const FName & FDefaultSourceControlProvider::GetName(void) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965219)

<a id="sym-965250"></a>

## FDefaultSourceControlProvider::QueryStateBranchConfig

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 24 · function

```
bool FDefaultSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-965251"></a>

## FDefaultSourceControlProvider::RegisterStateBranches

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 25 · function

```
void FDefaultSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-965252"></a>

## FDefaultSourceControlProvider::GetStateBranchIndex

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 26 · function

```
int32 FDefaultSourceControlProvider::GetStateBranchIndex(const FString & BranchName) const
```

AST · строки 26–26

```
26 Возвращает INDEX_NONE
```

<a id="sym-965253"></a>

## FDefaultSourceControlProvider::GetStateBranchAtIndex

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 27 · function

```
bool FDefaultSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-965254"></a>

## FDefaultSourceControlProvider::GetState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 28 · prototype

```
ECommandResult::Type FDefaultSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-965255"></a>

## FDefaultSourceControlProvider::GetState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 29 · prototype

```
ECommandResult::Type FDefaultSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965221)

<a id="sym-965256"></a>

## FDefaultSourceControlProvider::GetCachedStateByPredicate

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 30 · prototype

```
TArray<FSourceControlStateRef> FDefaultSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965222)

<a id="sym-965257"></a>

## FDefaultSourceControlProvider::RegisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 31 · prototype

```
FDelegateHandle FDefaultSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

[Разбор связанной реализации](symbols-0966.md#sym-965223)

<a id="sym-965258"></a>

## FDefaultSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 32 · prototype

```
void FDefaultSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0966.md#sym-965224)

<a id="sym-965259"></a>

## FDefaultSourceControlProvider::Execute

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 33 · prototype

```
ECommandResult::Type FDefaultSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965225)

<a id="sym-965260"></a>

## FDefaultSourceControlProvider::CanExecuteOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 34 · prototype

```
bool FDefaultSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965226)

<a id="sym-965261"></a>

## FDefaultSourceControlProvider::CanCancelOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 35 · prototype

```
bool FDefaultSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965227)

<a id="sym-965262"></a>

## FDefaultSourceControlProvider::CancelOperation

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 36 · prototype

```
void FDefaultSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0966.md#sym-965228)

<a id="sym-965263"></a>

## FDefaultSourceControlProvider::UsesLocalReadOnlyState

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 37 · prototype

```
bool FDefaultSourceControlProvider::UsesLocalReadOnlyState() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965229)

<a id="sym-965264"></a>

## FDefaultSourceControlProvider::UsesChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 38 · prototype

```
bool FDefaultSourceControlProvider::UsesChangelists() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965230)

<a id="sym-965265"></a>

## FDefaultSourceControlProvider::UsesUncontrolledChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 39 · prototype

```
bool FDefaultSourceControlProvider::UsesUncontrolledChangelists() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965231)

<a id="sym-965266"></a>

## FDefaultSourceControlProvider::UsesCheckout

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 40 · prototype

```
bool FDefaultSourceControlProvider::UsesCheckout() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965232)

<a id="sym-965267"></a>

## FDefaultSourceControlProvider::UsesFileRevisions

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 41 · prototype

```
bool FDefaultSourceControlProvider::UsesFileRevisions() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965233)

<a id="sym-965268"></a>

## FDefaultSourceControlProvider::UsesSnapshots

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 42 · prototype

```
bool FDefaultSourceControlProvider::UsesSnapshots() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965234)

<a id="sym-965269"></a>

## FDefaultSourceControlProvider::UsesSoftRevertOnDelete

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 43 · prototype

```
bool FDefaultSourceControlProvider::UsesSoftRevertOnDelete() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965235)

<a id="sym-965270"></a>

## FDefaultSourceControlProvider::AllowsDiffAgainstDepot

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 44 · prototype

```
bool FDefaultSourceControlProvider::AllowsDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965236)

<a id="sym-965271"></a>

## FDefaultSourceControlProvider::HasChangesToSync

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 45 · prototype

```
TOptional<bool> FDefaultSourceControlProvider::HasChangesToSync() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965237)

<a id="sym-965272"></a>

## FDefaultSourceControlProvider::HasChangesToCheckIn

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 46 · prototype

```
TOptional<bool> FDefaultSourceControlProvider::HasChangesToCheckIn() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965238)

<a id="sym-965273"></a>

## FDefaultSourceControlProvider::Tick

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 47 · prototype

```
void FDefaultSourceControlProvider::Tick()
```

[Разбор связанной реализации](symbols-0966.md#sym-965239)

<a id="sym-965274"></a>

## FDefaultSourceControlProvider::GetLabels

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 48 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> FDefaultSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965240)

<a id="sym-965275"></a>

## FDefaultSourceControlProvider::GetChangelists

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 49 · prototype

```
TArray<FSourceControlChangelistRef> FDefaultSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965241)

<a id="sym-965276"></a>

## FDefaultSourceControlProvider::MakeSettingsWidget

Source/Developer/SourceControl/Private/DefaultSourceControlProvider.h, строка 51 · prototype

```
TSharedRef<class SWidget> FDefaultSourceControlProvider::MakeSettingsWidget() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965242)

<a id="sym-965277"></a>

## ISourceControlProvider::Init

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 10 · function

```
ISourceControlProvider::FInitResult ISourceControlProvider::Init(EInitFlags Flags)
```

AST · строки 10–21

```
14 Объявляет — const bool bForceConnection = EnumHasAnyFlags(Flags, EInitFlags::AttemptConnection);
15 Вызывает Init(bForceConnection)
17 Объявляет — FInitResult Result;
18 Записывает в Result.bIsAvailable значение IsAvailable()
20 Возвращает Result
```

<a id="sym-965278"></a>

## ISourceControlProvider::Login

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 23 · function

```
ECommandResult::Type ISourceControlProvider::Login(const FString & InPassword,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 23–28

```
25 Объявляет — TSharedRef<FConnect, ESPMode::ThreadSafe> ConnectOperation = ISourceControlOperation::Create<FConnect>();
26 Вызывает ConnectOperation->SetPassword(InPassword)
27 Возвращает Execute(ConnectOperation, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965279"></a>

## ISourceControlProvider::RegisterStateBranches

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 30 · function

```
void ISourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const TArray<FString> & ContentRoots)
```

AST · строки 30–37

```
32 Если (ContentRoots.Num() > 0)
34   Вызывает ensureMsgf(ContentRoots.Num() >= 1, TEXT("This provider does not support multiple content roots, only using the first provided root (%s)"), *ContentRoots[0])
35   Вызывает RegisterStateBranches(BranchNames, ContentRoots[0])
```

<a id="sym-965280"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 39 · function

```
ECommandResult::Type ISourceControlProvider::GetState(const TArray<UPackage * > & InPackages,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 39–43

```
41 Объявляет — TArray<FString> Files = SourceControlHelpers::PackageFilenames(InPackages);
42 Возвращает GetState(Files, OutState, InStateCacheUsage)
```

<a id="sym-965281"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 45 · function

```
FSourceControlStatePtr ISourceControlProvider::GetState(const UPackage * InPackage,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 45–48

```
47 Возвращает GetState(SourceControlHelpers::PackageFilename(InPackage), InStateCacheUsage)
```

<a id="sym-965282"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 50 · function

```
FSourceControlStatePtr ISourceControlProvider::GetState(const FString & InFile,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 50–62

```
52 Объявляет — TArray< FSourceControlStateRef > States;
53 Если (GetState( { InFile }, States, InStateCacheUsage) == ECommandResult::Succeeded)
55   Если (!States.IsEmpty())
57     Объявляет — FSourceControlStateRef State = States[0];
58     Возвращает State
61 Возвращает nullptr
```

<a id="sym-965283"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 64 · function

```
FSourceControlChangelistStatePtr ISourceControlProvider::GetState(const FSourceControlChangelistRef & InChangelist,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 64–76

```
66 Объявляет — TArray< FSourceControlChangelistStateRef > States;
67 Если (GetState( { InChangelist }, States, InStateCacheUsage) == ECommandResult::Succeeded)
69   Если (!States.IsEmpty())
71     Объявляет — FSourceControlChangelistStatePtr State = States[0];
72     Возвращает State
75 Возвращает nullptr
```

<a id="sym-965284"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 78 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

Возвращает результат Execute с аргументами InOperation, nullptr, InFiles, InConcurrency, InOperationCompleteDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Execute(InOperation, nullptr, InFiles, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965285"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 83 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 83–86

```
85 Возвращает Execute(InOperation, nullptr, TArray<FString>(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965286"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 88 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const UPackage * InPackage,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 88–91

```
90 Возвращает Execute(InOperation, SourceControlHelpers::PackageFilename(InPackage), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965287"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 93 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const FString & InFile,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 93–101

```
95 Объявляет — TArray<FString> FileArray;
96 Если (!InFile.IsEmpty())
98   Вызывает FileArray.Add(InFile)
100 Возвращает Execute(InOperation, FileArray, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965288"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 103 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const TArray<UPackage * > & InPackages,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 103–107

```
105 Объявляет — TArray<FString> FileArray = SourceControlHelpers::PackageFilenames(InPackages);
106 Возвращает Execute(InOperation, nullptr, FileArray, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965289"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 109 · function

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 109–112

```
111 Возвращает Execute(InOperation, InChangelist, TArray<FString>(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-965290"></a>

## ISourceControlProvider::GetLabel

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 114 · function

```
TSharedPtr<class ISourceControlLabel> ISourceControlProvider::GetLabel(const FString & InLabelName) const
```

AST · строки 114–123

```
116 Объявляет — TArray< TSharedRef<class ISourceControlLabel> > Labels = GetLabels(InLabelName);
117 Если (Labels.Num() > 0)
119   Возвращает Labels[0]
122 Возвращает nullptr
```

<a id="sym-965291"></a>

## ISourceControlProvider::TryToDownloadFileFromBackgroundThread

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 125 · function

```
bool ISourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const FString & InFile)
```

AST · строки 125–131

```
127 Объявляет — TArray<FString> FileArray;
128 Вызывает FileArray.Add(InFile)
130 Возвращает TryToDownloadFileFromBackgroundThread(InOperation, FileArray)
```

<a id="sym-965292"></a>

## ISourceControlProvider::TryToDownloadFileFromBackgroundThread

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 133 · function

```
bool ISourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const TArray<FString> & InFiles)
```

AST · строки 133–143

```
136 Объявляет — FFormatNamedArguments Arguments;
137 Вызывает Arguments.Add(TEXT("ProviderName"), FText::FromName(GetName()))
138 Объявляет — FText Message = FText::Format(LOCTEXT("UnsupportedOperationTryToDownloadFileFromBackgroundThread", "TryToDownloadFileFromBackgroundThread is not supported by revision control provider '{ProviderName}'"), Arguments);
140 Вызывает InOperation->AddErrorMessge(Message)
142 Возвращает false
```

<a id="sym-965293"></a>

## ISourceControlProvider::SwitchWorkspace

Source/Developer/SourceControl/Private/ISourceControlProvider.cpp, строка 145 · function

```
ECommandResult::Type ISourceControlProvider::SwitchWorkspace(FStringView NewWorkspaceName,FSourceControlResultInfo & OutResultInfo,FString * OutOldWorkspaceName)
```

AST · строки 145–154

```
147 Объявляет — FFormatNamedArguments Arguments;
148 Вызывает Arguments.Add(TEXT("ProviderName"), FText::FromName(GetName()))
149 Объявляет — FText Message = FText::Format(LOCTEXT("UnsupportedOperationSwitchWorkspace", "SwitchWorkspace is not supported by revision control provider '{ProviderName}'"), Arguments);
151 Вызывает OutResultInfo.ErrorMessages.Add(Message)
153 Возвращает ECommandResult::Failed
```

<a id="sym-965294"></a>

## FRevisionControlStyleManager::~FRevisionControlStyleManager

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 20 · function

```
FRevisionControlStyleManager::~FRevisionControlStyleManager()
```

AST · строки 20–26

```
22 Если (DefaultRevisionControlStyleInstance.IsValid())
24   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*DefaultRevisionControlStyleInstance)
```

<a id="sym-965295"></a>

## FRevisionControlStyleManager::ReloadTextures

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 30 · function

```
void FRevisionControlStyleManager::ReloadTextures()
```

AST · строки 30–33

```
32 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-965296"></a>

## FRevisionControlStyleManager::Get

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 35 · function

```
const ISlateStyle & FRevisionControlStyleManager::Get()
```

Границы Ctags · строки 35–50

```
38 Если (const ISlateStyle* RevisionControlStyle = FSlateStyleRegistry::FindSlateStyle(CurrentRevisionControlStyleName))
40   Возвращает *RevisionControlStyle
43 Если (!DefaultRevisionControlStyleInstance.IsValid())
45   Записывает в DefaultRevisionControlStyleInstance значение MakeShared<FDefaultRevisionControlStyle>()
46   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*DefaultRevisionControlStyleInstance)
49 Возвращает *DefaultRevisionControlStyleInstance
```

<a id="sym-965297"></a>

## FRevisionControlStyleManager::GetStyleSetName

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 52 · function

```
FName FRevisionControlStyleManager::GetStyleSetName()
```

AST · строки 52–55

```
54 Возвращает Get().GetStyleSetName()
```

<a id="sym-965298"></a>

## FRevisionControlStyleManager::SetActiveRevisionControlStyle

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 57 · function

```
void FRevisionControlStyleManager::SetActiveRevisionControlStyle(FName InNewActiveRevisionControlStyleName)
```

AST · строки 57–66

```
60 Если (!FSlateStyleRegistry::FindSlateStyle(InNewActiveRevisionControlStyleName))
62   Вызывает UE_LOGF(LogSlate, Error, "Could not set the active revision control style, make sure the style you are setting exists and is registered with the FSlateStyleRegistry")
65 Записывает в CurrentRevisionControlStyleName значение InNewActiveRevisionControlStyleName
```

<a id="sym-965299"></a>

## FRevisionControlStyleManager::ResetToDefaultRevisionControlStyle

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 68 · function

```
void FRevisionControlStyleManager::ResetToDefaultRevisionControlStyle()
```

AST · строки 68–71

```
70 Вызывает SetActiveRevisionControlStyle(DefaultRevisionControlStyleInstance ? DefaultRevisionControlStyleInstance->GetStyleSetName() : NAME_None)
```

<a id="sym-965300"></a>

## FDefaultRevisionControlStyle::FDefaultRevisionControlStyle

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 75 · function

```
FDefaultRevisionControlStyle::FDefaultRevisionControlStyle()
```

AST · строки 75–202

```
75 Инициализирует — : FSlateStyleSet(StyleName)
77 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
82 Записывает в BranchedColor значение FLinearColor::FromSRGBColor(FColor::FromHex("#00E4A0"))
84 Записывает в StatusCheckedOutColor значение FLinearColor::FromSRGBColor(FColor::FromHex("#1FE44B"))
85 Записывает в StatusCheckedOutByOtherUserColor значение FLinearColor::FromSRGBColor(FColor::FromHex("#EF3535"))
86 Записывает в StatusNotAtHeadRevisionColor значение FLinearColor::FromSRGBColor(FColor::FromHex("#E1FF3D"))
88 Записывает в SnapshotHistoryAdded значение FStyleColors::AccentBlue
89 Записывает в SnapshotHistoryModified значение FLinearColor::FromSRGBColor(FColor::FromHex("#F0AD4E"))
90 Записывает в SnapshotHistoryRemoved значение FLinearColor::FromSRGBColor(FColor::FromHex("#CD3642"))
93 Вызывает Set("RevisionControl.Icon", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/Status/RevisionControl", CoreStyleConstants::Icon16x16))
94 Вызывает Set("RevisionControl.Icon.ConnectedBadge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/Status/RevisionControlBadgeConnected", CoreStyleConstants::Icon16x16, FStyleColors::Success))
95 Вызывает Set("RevisionControl.Icon.WarningBadge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/Status/RevisionControlBadgeWarning", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
99 Вызывает Set("RevisionControl.Actions.Sync", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Sync", CoreStyleConstants::Icon16x16))
100 Вызывает Set("RevisionControl.Actions.CheckOut", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle", CoreStyleConstants::Icon16x16))
101 Вызывает Set("RevisionControl.Actions.SyncAndCheckOut", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_SyncAndCheckOut", CoreStyleConstants::Icon16x16))
102 Вызывает Set("RevisionControl.Actions.MakeWritable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/edit", CoreStyleConstants::Icon16x16))
103 Вызывает Set("RevisionControl.Actions.Add", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_MarkedForAdd", CoreStyleConstants::Icon16x16))
104 Вызывает Set("RevisionControl.Actions.Submit", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckIn", CoreStyleConstants::Icon16x16))
105 Вызывает Set("RevisionControl.Actions.Connect", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/Status/RevisionControl", CoreStyleConstants::Icon16x16))
106 Вызывает Set("RevisionControl.Actions.History", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Recent", CoreStyleConstants::Icon16x16))
107 Вызывает Set("RevisionControl.Actions.Diff", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Diff", CoreStyleConstants::Icon16x16))
108 Вызывает Set("RevisionControl.Actions.Revert", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/icon_SCC_Revert", CoreStyleConstants::Icon16x16))
109 Вызывает Set("RevisionControl.Actions.Merge", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Merge", CoreStyleConstants::Icon16x16))
110 Вызывает Set("RevisionControl.Actions.Refresh", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Update", CoreStyleConstants::Icon16x16))
111 Вызывает Set("RevisionControl.Actions.ChangeSettings", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/icon_SCC_Change_Source_Control_Settings", CoreStyleConstants::Icon16x16))
112 Вызывает Set("RevisionControl.Actions.Rewind", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Rewind", CoreStyleConstants::Icon16x16))
116 Вызывает Set("RevisionControl.Locked", new CORE_IMAGE_BRUSH_SVG("Starship/Common/lock", CoreStyleConstants::Icon16x16))
117 Вызывает Set("RevisionControl.Unlocked", new CORE_IMAGE_BRUSH_SVG("Starship/Common/lock-unlocked", CoreStyleConstants::Icon16x16))
119 Вызывает Set("RevisionControl.Shelved", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_Shelved", CoreStyleConstants::Icon16x16))
120 Вызывает Set("RevisionControl.CheckedOut", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_CheckedOut", CoreStyleConstants::Icon16x16, StatusCheckedOutColor))
122 Вызывает Set("RevisionControl.OpenForAdd", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_MarkedForAdd", CoreStyleConstants::Icon16x16, FStyleColors::AccentBlue))
123 Вызывает Set("RevisionControl.MarkedForDelete", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_MarkedForDelete", CoreStyleConstants::Icon16x16, FStyleColors::Error))
125 Вызывает Set("RevisionControl.CheckedOutByOtherUser", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckedOther", CoreStyleConstants::Icon16x16, StatusCheckedOutByOtherUserColor))
126 Вызывает Set("RevisionControl.CheckedOutByOtherUserBadge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckedOtherBadge", CoreStyleConstants::Icon16x16, FStyleColors::AccentBlue))
128 Вызывает Set("RevisionControl.CheckedOutByOtherUserOtherBranch", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckedBranch", CoreStyleConstants::Icon16x16, BranchedColor))
129 Вызывает Set("RevisionControl.CheckedOutByOtherUserOtherBranchBadge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckedOtherBadge", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
131 Вызывает Set("RevisionControl.ModifiedOtherBranch", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_ModifiedOtherBranch", CoreStyleConstants::Icon16x16, BranchedColor))
132 Вызывает Set("RevisionControl.ModifiedBadge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_BranchModifiedBadge", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
133 Вызывает Set("RevisionControl.ModifiedLocally", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_ModifiedLocally", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
135 Вызывает Set("RevisionControl.NotAtHeadRevision", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_NewerVersion", CoreStyleConstants::Icon16x16, StatusNotAtHeadRevisionColor))
136 Вызывает Set("RevisionControl.NotInDepot", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_NotInDepot", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
138 Вызывает Set("RevisionControl.Branched", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_Branched", CoreStyleConstants::Icon16x16, BranchedColor))
140 Вызывает Set("RevisionControl.Conflicted", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Conflicted", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
141 Вызывает Set("RevisionControl.Merged", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Merged", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
144 Вызывает Set("RevisionControl.ChangelistsTab", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle", CoreStyleConstants::Icon16x16))
145 Вызывает Set("RevisionControl.ConflictResolutionTab", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Conflicted", CoreStyleConstants::Icon16x16))
146 Вызывает Set("RevisionControl.SnapshotHistoryTab", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Rewind", CoreStyleConstants::Icon16x16))
147 Вызывает Set("RevisionControl.BranchExplorerTab", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_BranchExplorer", CoreStyleConstants::Icon16x16))
149 Вызывает Set("RevisionControl.StatusBar.AtLatestRevision", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_StatusRemoteUpToDate", CoreStyleConstants::Icon16x16))
150 Вызывает Set("RevisionControl.StatusBar.NotAtLatestRevision", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_StatusRemoteDownload", CoreStyleConstants::Icon16x16, StatusNotAtHeadRevisionColor))
151 Вызывает Set("RevisionControl.StatusBar.NoLocalChanges", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_StatusLocalUpToDate", CoreStyleConstants::Icon16x16))
152 Вызывает Set("RevisionControl.StatusBar.HasLocalChanges", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_StatusLocalUpload", CoreStyleConstants::Icon16x16, FStyleColors::AccentBlue))
153 Вызывает Set("RevisionControl.StatusBar.Conflict", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Conflicted", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
154 Вызывает Set("RevisionControl.StatusBar.ConflictUpcoming", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-triangle", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
155 Вызывает Set("RevisionControl.StatusBar.Promote", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Promote", CoreStyleConstants::Icon16x16))
157 Вызывает Set("RevisionControl.ShowMenu.CheckedOut", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/SCC_CheckedOut", CoreStyleConstants::Icon16x16))
158 Вызывает Set("RevisionControl.ShowMenu.OpenForAdd", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_MarkedForAdd", CoreStyleConstants::Icon16x16))
159 Вызывает Set("RevisionControl.ShowMenu.CheckedOutByOtherUser", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckedOther", CoreStyleConstants::Icon16x16))
160 Вызывает Set("RevisionControl.ShowMenu.NotAtHeadRevision", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_NewerVersion", CoreStyleConstants::Icon16x16))
162 Вызывает Set("RevisionControl.Promote.Large", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Promote_Large", CoreStyleConstants::Icon32x32))
164 Вызывает Set("RevisionControl.ConflictResolution.OpenExternal", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_ConflictResolution_OpenExternal", CoreStyleConstants::Icon16x16))
165 Вызывает Set("RevisionControl.ConflictResolution.Clear", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_ConflictResolution_Clear", CoreStyleConstants::Icon16x16))
167 Вызывает Set("RevisionControl.SnapshotHistory.Added", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Added", CoreStyleConstants::Icon14x14, SnapshotHistoryAdded))
168 Вызывает Set("RevisionControl.SnapshotHistory.Modified", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Modified", CoreStyleConstants::Icon14x14, SnapshotHistoryModified))
169 Вызывает Set("RevisionControl.SnapshotHistory.Removed", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Removed", CoreStyleConstants::Icon14x14, SnapshotHistoryRemoved))
171 Вызывает Set("RevisionControl.SnapshotHistory.ToolTip.Added", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Added", CoreStyleConstants::Icon14x14))
172 Вызывает Set("RevisionControl.SnapshotHistory.ToolTip.Modified", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Modified", CoreStyleConstants::Icon14x14))
173 Вызывает Set("RevisionControl.SnapshotHistory.ToolTip.Removed", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Removed", CoreStyleConstants::Icon14x14))
175 Вызывает Set("RevisionControl.BranchExplorer.BranchList.Branch", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Branch", CoreStyleConstants::Icon16x16))
176 Вызывает Set("RevisionControl.BranchExplorer.BranchList.PersonalBranch", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Developer", CoreStyleConstants::Icon16x16))
177 Вызывает Set("RevisionControl.BranchExplorer.Merge", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Merged", CoreStyleConstants::Icon16x16))
178 Вызывает Set("RevisionControl.BranchExplorer.NewBranch", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_NewBranch", CoreStyleConstants::Icon16x16))
180 Вызывает Set("RevisionControl.Cross", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close", CoreStyleConstants::Icon16x16))
181 Вызывает Set("RevisionControl.Inspect", new CORE_IMAGE_BRUSH_SVG("Starship/Common/visible", CoreStyleConstants::Icon16x16))
183 Вызывает Set("RevisionControl.Filter.ResetToDefault", new CORE_IMAGE_BRUSH_SVG("Starship/Common/ResetToDefault", CoreStyleConstants::Icon16x16))
186 Вызывает Set("RevisionControl.VerticalLine", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_VerticalLine", CoreStyleConstants::Icon26x26))
187 Вызывает Set("RevisionControl.VerticalLineStart", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_VerticalLineStart", CoreStyleConstants::Icon26x26))
188 Вызывает Set("RevisionControl.VerticalLineEnd", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_VerticalLineEnd", CoreStyleConstants::Icon26x26))
189 Вызывает Set("RevisionControl.VerticalLineDashed", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_VerticalLineDashed", CoreStyleConstants::Icon26x26))
190 Вызывает Set("RevisionControl.CheckCircleLine_Check", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckCircleLine_Check", CoreStyleConstants::Icon26x26))
191 Вызывает Set("RevisionControl.CheckCircleLine_Circle", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckCircleLine_Circle", CoreStyleConstants::Icon26x26))
192 Вызывает Set("RevisionControl.LineCircle", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_LineCircle", CoreStyleConstants::Icon26x26))
193 Вызывает Set("RevisionControl.CheckInAvailable", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckInAvailable", CoreStyleConstants::Icon26x26))
194 Вызывает Set("RevisionControl.Rewound", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_Rewound", CoreStyleConstants::Icon26x26))
195 Вызывает Set("RevisionControl.CheckInAvailableRewound", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_CheckInAvailableRewound", CoreStyleConstants::Icon26x26))
196 Вызывает Set("RevisionControl.ConflictedState", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_ConflictedState", CoreStyleConstants::Icon26x26))
197 Вызывает Set("RevisionControl.BranchPoint_Branch", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_BranchCircle_Branch", CoreStyleConstants::Icon26x26))
198 Вызывает Set("RevisionControl.BranchPoint_Circle", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_BranchCircle_Circle", CoreStyleConstants::Icon26x26))
200 Вызывает Set("RevisionControl.File", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_File", CoreStyleConstants::Icon6x8))
201 Вызывает Set("RevisionControl.DiskSize", new CORE_IMAGE_BRUSH_SVG("Starship/SourceControl/RC_DiskSize", CoreStyleConstants::Icon8x8))
```

<a id="sym-965301"></a>

## FDefaultRevisionControlStyle::~FDefaultRevisionControlStyle

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 204 · function

```
FDefaultRevisionControlStyle::~FDefaultRevisionControlStyle()
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-965302"></a>

## FDefaultRevisionControlStyle::GetStyleSetName

Source/Developer/SourceControl/Private/RevisionControlStyle/RevisionControlStyle.cpp, строка 208 · function

```
const FName & FDefaultRevisionControlStyle::GetStyleSetName() const
```

Границы Ctags · строки 208–211

```
210 Возвращает StyleName
```

<a id="sym-965303"></a>

## DisplaySyncStatus

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 33 · function

```
bool DisplaySyncStatus()
```

AST · строки 33–49

```
35 Объявляет — const bool bDisplaySourceControlSyncStatus = SourceControlCVars::CVarSourceControlDisplaySyncStatus.GetValueOnAnyThread();
37 Если (bDisplaySourceControlSyncStatus)
39   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
40   Если (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
44     Возвращает true
48 Возвращает false
```

<a id="sym-965304"></a>

## DisplayCheckInStatus

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 51 · function

```
bool DisplayCheckInStatus()
```

AST · строки 51–67

```
53 Объявляет — const bool bDisplaySourceControlCheckInStatus = SourceControlCVars::CVarSourceControlDisplayCheckInStatus.GetValueOnAnyThread();
55 Если (bDisplaySourceControlCheckInStatus)
57   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
58   Если (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
62     Возвращает true
66 Возвращает false
```

<a id="sym-965305"></a>

## DisplayRestoreAsLatestStatus

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 69 · function

```
bool DisplayRestoreAsLatestStatus()
```

Возвращает результат DisplayCheckInStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает DisplayCheckInStatus()
```

<a id="sym-965306"></a>

## SSourceControlControls::Construct

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 80 · function

```
void SSourceControlControls::Construct(const FArguments & InArgs)
```

AST · строки 80–207

```
82 Записывает в IsMiddleSeparatorEnabled значение InArgs._IsEnabledMiddleSeparator
83 Записывает в IsRightSeparatorEnabled значение InArgs._IsEnabledRightSeparator
85 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Check In Changes Button .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Static(&SSourceControlControls::GetSourceControlCheckInStatusToolTipText) .Visibility_Static(&SSourceControlControls::GetSourceControlCheckInStatusVisibility) .IsEnabled_Static(&SSourceControlControls::IsSourceControlCheckInEnabled) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Static(&SSourceControlControls::GetSourceControlCheckInStatusIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(5, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Static(&SSourceControlControls::GetSourceControlCheckInStatusText) ] ] .OnClicked_Static(&SSourceControlControls::OnSourceControlCheckInChangesClicked) ] + SHorizontalBox::Slot() // Restore as Latest button .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Static(&SSourceControlControls::GetSourceControlRestoreAsLatestToolTipText) .Visibility_Static(&SSourceControlControls::GetSourceControlRestoreAsLatestVisibility) .IsEnabled_Static(&SSourceControlControls::IsSourceControlRestoreAsLatestEnabled) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Static(&SSourceControlControls::GetSourceControlRestoreAsLatestStatusIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(5, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Static(&SSourceControlControls::GetSourceControlRestoreAsLatestText) ] ] .OnClicked_Static(&SSourceControlControls::OnSourceControlRestoreAsLatestClicked) ] +SHorizontalBox::Slot() // Check In Kebab Combo button .AutoWidth() [ SNew(SComboButton) .ContentPadding(FMargin(7.f, 0.f)) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("StatusBar.StatusBarEllipsisComboButton")) .MenuPlacement(MenuPlacement_AboveAnchor) .Visibility_Static(&SSourceControlControls::GetSourceControlCheckInStatusVisibility) .OnGetMenuContent(InArgs._OnGenerateKebabMenu) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Visibility(this, &SSourceControlControls::GetSourceControlMiddleSeparatorVisibility) .Thickness(1.0) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() // Sync Latest Button .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Static(&SSourceControlControls::GetSourceControlSyncStatusToolTipText) .Visibility_Static(&SSourceControlControls::GetSourceControlSyncStatusVisibility) .IsEnabled_Static(&SSourceControlControls::IsSourceControlSyncEnabled) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Static(&SSourceControlControls::GetSourceControlSyncStatusIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(5, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Static(&SSourceControlControls::GetSourceControlSyncStatusText) ] ] .OnClicked_Static(&SSourceControlControls::OnSourceControlSyncClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Visibility(this, &SSourceControlControls::GetSourceControlRightSeparatorVisibility) .Thickness(1.0) .Orientation(EOrientation::Orient_Vertical) ] ]
```

<a id="sym-965307"></a>

## SSourceControlControls::GetNumConflictsRemaining

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 209 · function

```
int32 SSourceControlControls::GetNumConflictsRemaining()
```

AST · строки 209–212

```
211 Возвращает NumConflictsRemaining.IsBound() ? NumConflictsRemaining.Execute() : 0
```

<a id="sym-965308"></a>

## SSourceControlControls::GetNumConflictsUpcoming

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 214 · function

```
int32 SSourceControlControls::GetNumConflictsUpcoming()
```

AST · строки 214–217

```
216 Возвращает NumConflictsUpcoming.IsBound() ? NumConflictsUpcoming.Execute() : 0
```

<a id="sym-965309"></a>

## SSourceControlControls::HasSourceControlChangesToSync

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 221 · function

```
bool SSourceControlControls::HasSourceControlChangesToSync()
```

AST · строки 221–228

```
223 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
224 Возвращает SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().HasChangesToSync().IsSet() && SourceControlModule.GetProvider().HasChangesToSync().GetValue()
```

<a id="sym-965310"></a>

## SSourceControlControls::IsSourceControlSyncEnabled

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 230 · function

```
bool SSourceControlControls::IsSourceControlSyncEnabled()
```

AST · строки 230–243

```
232 Если (!HasSourceControlChangesToSync())
234   Возвращает false
237 Если (IsSyncLatestEnabled.IsBound())
239   Возвращает IsSyncLatestEnabled.Execute()
242 Возвращает false
```

<a id="sym-965311"></a>

## SSourceControlControls::GetSourceControlSyncStatusVisibility

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 245 · function

```
EVisibility SSourceControlControls::GetSourceControlSyncStatusVisibility()
```

AST · строки 245–266

```
247 Если (!GIsEditor)
250   Возвращает EVisibility::Visible
253 Объявляет — bool bVisibleSourceControlSyncStatus = false;
254 Если (IsSyncLatestVisible.IsBound())
256   Записывает в bVisibleSourceControlSyncStatus значение IsSyncLatestVisible.Execute()
259 Объявляет — bool bDisplaySourceControlSyncStatus = DisplaySyncStatus();
260 Если (bVisibleSourceControlSyncStatus && bDisplaySourceControlSyncStatus)
262   Возвращает EVisibility::Visible
265 Возвращает EVisibility::Collapsed
```

<a id="sym-965312"></a>

## SSourceControlControls::GetSourceControlRightSeparatorVisibility

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 268 · function

```
EVisibility SSourceControlControls::GetSourceControlRightSeparatorVisibility() const
```

AST · строки 268–277

```
270 Объявляет — EVisibility StatusVisibility = GetSourceControlSyncStatusVisibility();
271 Если (StatusVisibility != EVisibility::Visible)
273   Возвращает StatusVisibility
276 Возвращает IsRightSeparatorEnabled.Get(true) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-965313"></a>

## SSourceControlControls::GetSourceControlSyncStatusText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 279 · function

```
FText SSourceControlControls::GetSourceControlSyncStatusText()
```

AST · строки 279–287

```
281 Если (HasSourceControlChangesToSync())
283   Возвращает LOCTEXT("SyncLatestButtonNotAtHeadText", "Sync Latest")
286 Возвращает LOCTEXT("SyncLatestButtonAtHeadText", "At Latest")
```

<a id="sym-965314"></a>

## SSourceControlControls::GetSourceControlSyncStatusToolTipText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 289 · function

```
FText SSourceControlControls::GetSourceControlSyncStatusToolTipText()
```

AST · строки 289–305

```
291 Если (GetNumConflictsRemaining() > 0)
293   Возвращает LOCTEXT("SyncLatestButtonNotAtHeadTooltipTextConflict", "Some of your local changes are still in conflict. Click here to review these conflicts.")
295 Если (GetNumConflictsUpcoming() > 0)
297   Возвращает LOCTEXT("SyncLatestButtonNotAtHeadTooltipTextConflictUpcoming", "Some of your local changes conflict with later revisions on the project. Sync Latest or Check In Changes to review and address these issues.")
299 Если (HasSourceControlChangesToSync())
301   Возвращает LOCTEXT("SyncLatestButtonNotAtHeadTooltipText", "Sync to the latest revision for this project.")
304 Возвращает LOCTEXT("SyncLatestButtonAtHeadTooltipText", "Currently at the latest revision for this project.")
```

<a id="sym-965315"></a>

## SSourceControlControls::GetSourceControlSyncStatusIcon

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 307 · function

```
const FSlateBrush * SSourceControlControls::GetSourceControlSyncStatusIcon()
```

AST · строки 307–328

```
309 Объявляет — static const FSlateBrush* ConflictBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.Conflict");
310 Объявляет — static const FSlateBrush* ConflictUpcomingBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.ConflictUpcoming");
311 Объявляет — static const FSlateBrush* AtHeadBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.AtLatestRevision");
312 Объявляет — static const FSlateBrush* NotAtHeadBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.NotAtLatestRevision");
314 Если (GetNumConflictsRemaining() > 0)
316   Возвращает ConflictBrush
318 Если (GetNumConflictsUpcoming() > 0)
320   Возвращает ConflictUpcomingBrush
322 Если (HasSourceControlChangesToSync())
324   Возвращает NotAtHeadBrush
327 Возвращает AtHeadBrush
```

<a id="sym-965316"></a>

## SSourceControlControls::OnSourceControlSyncClicked

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 330 · function

```
FReply SSourceControlControls::OnSourceControlSyncClicked()
```

AST · строки 330–348

```
332 Если (GetNumConflictsRemaining() > 0)
334   Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusConflictResolution")))
336     Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
339 Иначе
339   Если (HasSourceControlChangesToSync())
341     Если (OnSyncLatestClicked.IsBound())
343       Вызывает OnSyncLatestClicked.Execute()
347 Возвращает FReply::Handled()
```

<a id="sym-965317"></a>

## SSourceControlControls::HasSourceControlChangesToCheckIn

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 352 · function

```
bool SSourceControlControls::HasSourceControlChangesToCheckIn()
```

AST · строки 352–364

```
354 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
355 Если (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable())
357   Объявляет — TOptional<bool> Result = SourceControlModule.GetProvider().HasChangesToCheckIn();
358   Если (Result.IsSet())
360     Возвращает Result.GetValue()
363 Возвращает false
```

<a id="sym-965318"></a>

## SSourceControlControls::IsSourceControlCheckInEnabled

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 366 · function

```
bool SSourceControlControls::IsSourceControlCheckInEnabled()
```

AST · строки 366–379

```
368 Если (!HasSourceControlChangesToCheckIn())
370   Возвращает false
373 Если (IsCheckInChangesEnabled.IsBound())
375   Возвращает IsCheckInChangesEnabled.Execute()
378 Возвращает false
```

<a id="sym-965319"></a>

## SSourceControlControls::GetSourceControlCheckInStatusVisibility

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 381 · function

```
EVisibility SSourceControlControls::GetSourceControlCheckInStatusVisibility()
```

AST · строки 381–402

```
383 Если (!GIsEditor)
386   Возвращает EVisibility::Visible
389 Объявляет — bool bVisibleSourceControlCheckInStatus = false;
390 Если (IsCheckInChangesVisible.IsBound())
392   Записывает в bVisibleSourceControlCheckInStatus значение IsCheckInChangesVisible.Execute()
395 Объявляет — bool bDisplaySourceControlCheckInStatus = DisplayCheckInStatus();
396 Если (bVisibleSourceControlCheckInStatus && bDisplaySourceControlCheckInStatus)
398   Возвращает EVisibility::Visible
401 Возвращает EVisibility::Collapsed
```

<a id="sym-965320"></a>

## SSourceControlControls::GetSourceControlMiddleSeparatorVisibility

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 404 · function

```
EVisibility SSourceControlControls::GetSourceControlMiddleSeparatorVisibility() const
```

AST · строки 404–413

```
406 Объявляет — EVisibility StatusVisibility = GetSourceControlCheckInStatusVisibility();
407 Если (StatusVisibility != EVisibility::Visible)
409   Возвращает StatusVisibility
412 Возвращает IsMiddleSeparatorEnabled.Get(true) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-965321"></a>

## SSourceControlControls::GetSourceControlCheckInStatusText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 415 · function

```
FText SSourceControlControls::GetSourceControlCheckInStatusText()
```

AST · строки 415–423

```
417 Если (HasSourceControlChangesToCheckIn())
419   Возвращает LOCTEXT("CheckInButtonChangesText", "Check In Changes")
422 Возвращает LOCTEXT("CheckInButtonNoChangesText", "No Changes")
```

<a id="sym-965322"></a>

## SSourceControlControls::GetSourceControlCheckInStatusToolTipText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 425 · function

```
FText SSourceControlControls::GetSourceControlCheckInStatusToolTipText()
```

AST · строки 425–441

```
427 Если (GetNumConflictsRemaining() > 0)
429   Возвращает LOCTEXT("CheckInButtonChangesTooltipTextConflict", "Some of your local changes are still in conflict. Click here to review these conflicts.")
431 Если (GetNumConflictsUpcoming() > 0)
433   Возвращает LOCTEXT("CheckInButtonChangesTooltipTextConflictUpcoming", "Some of your local changes conflict with later revisions on the project. Sync Latest or Check In Changes to review and address these issues.")
435 Если (HasSourceControlChangesToCheckIn())
437   Возвращает LOCTEXT("CheckInButtonChangesTooltipText", "Check in change(s) to this project.")
440 Возвращает LOCTEXT("CheckInButtonNoChangesTooltipText", "No changes to check in for this project.")
```

<a id="sym-965323"></a>

## SSourceControlControls::GetSourceControlCheckInStatusIcon

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 443 · function

```
const FSlateBrush * SSourceControlControls::GetSourceControlCheckInStatusIcon()
```

AST · строки 443–464

```
445 Объявляет — static const FSlateBrush* ConflictBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.Conflict");
446 Объявляет — static const FSlateBrush* ConflictUpcomingBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.ConflictUpcoming");
447 Объявляет — static const FSlateBrush* NoLocalChangesBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.NoLocalChanges");
448 Объявляет — static const FSlateBrush* HasLocalChangesBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.HasLocalChanges");
450 Если (GetNumConflictsRemaining() > 0)
452   Возвращает ConflictBrush
454 Если (GetNumConflictsUpcoming() > 0)
456   Возвращает ConflictUpcomingBrush
458 Если (HasSourceControlChangesToCheckIn())
460   Возвращает HasLocalChangesBrush
463 Возвращает NoLocalChangesBrush
```

<a id="sym-965324"></a>

## SSourceControlControls::OnSourceControlCheckInChangesClicked

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 466 · function

```
FReply SSourceControlControls::OnSourceControlCheckInChangesClicked()
```

AST · строки 466–484

```
468 Если (GetNumConflictsRemaining() > 0)
470   Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusConflictResolution")))
472     Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
475 Иначе
475   Если (HasSourceControlChangesToCheckIn())
477     Если (OnCheckInChangesClicked.IsBound())
479       Вызывает OnCheckInChangesClicked.Execute()
483 Возвращает FReply::Handled()
```

<a id="sym-965325"></a>

## SSourceControlControls::IsSourceControlRestoreAsLatestEnabled

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 488 · function

```
bool SSourceControlControls::IsSourceControlRestoreAsLatestEnabled()
```

AST · строки 488–496

```
490 Если (IsRestoreAsLatestEnabled.IsBound())
492   Возвращает IsRestoreAsLatestEnabled.Execute()
495 Возвращает false
```

<a id="sym-965326"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestVisibility

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 498 · function

```
EVisibility SSourceControlControls::GetSourceControlRestoreAsLatestVisibility()
```

AST · строки 498–513

```
500 Объявляет — bool bVisibleSourceControlRestoreAsLatestStatus = false;
501 Если (IsRestoreAsLatestVisible.IsBound())
503   Записывает в bVisibleSourceControlRestoreAsLatestStatus значение IsRestoreAsLatestVisible.Execute()
506 Объявляет — bool bDisplaySourceControlRestoreAsLatestStatus = DisplayRestoreAsLatestStatus();
507 Если (bVisibleSourceControlRestoreAsLatestStatus && bDisplaySourceControlRestoreAsLatestStatus)
509   Возвращает EVisibility::Visible
512 Возвращает EVisibility::Collapsed
```

<a id="sym-965327"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 515 · function

```
FText SSourceControlControls::GetSourceControlRestoreAsLatestText()
```

Возвращает результат LOCTEXT с аргументами "RestoreAsLatestButtonText", "Restore as Latest". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает LOCTEXT("RestoreAsLatestButtonText", "Restore as Latest")
```

<a id="sym-965328"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestToolTipText

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 520 · function

```
FText SSourceControlControls::GetSourceControlRestoreAsLatestToolTipText()
```

AST · строки 520–528

```
522 Если (GetNumConflictsRemaining() > 0)
524   Возвращает LOCTEXT("RestoreAsLatestTooltipTextConflict", "Some of your local changes are still in conflict. Click here to review these conflicts.")
527 Возвращает LOCTEXT("RestoreAsLatestTooltipText", "Restore this revision to be the latest version of the project for all team members.")
```

<a id="sym-965329"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestStatusIcon

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 530 · function

```
const FSlateBrush * SSourceControlControls::GetSourceControlRestoreAsLatestStatusIcon()
```

AST · строки 530–541

```
532 Объявляет — static const FSlateBrush* ConflictBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.Conflict");
533 Объявляет — static const FSlateBrush* PromoteBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.Promote");
535 Если (GetNumConflictsRemaining() > 0)
537   Возвращает ConflictBrush
540 Возвращает PromoteBrush
```

<a id="sym-965330"></a>

## SSourceControlControls::OnSourceControlRestoreAsLatestClicked

Source/Developer/SourceControl/Private/SSourceControlControls.cpp, строка 543 · function

```
FReply SSourceControlControls::OnSourceControlRestoreAsLatestClicked()
```

AST · строки 543–561

```
545 Если (GetNumConflictsRemaining() > 0)
547   Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusConflictResolution")))
549     Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
552 Иначе
554   Если (OnRestoreAsLatestClicked.IsBound())
556     Вызывает OnRestoreAsLatestClicked.Execute()
560 Возвращает FReply::Handled()
```

<a id="sym-965331"></a>

## SSourceControlLogin::Construct

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 32 · function

```
void SSourceControlLogin::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 32–164

```
34 Записывает в ParentWindowPtr значение InArgs._ParentWindow
35 Записывает в SourceControlLoginClosed значение InArgs._OnSourceControlLoginClosed
37 Записывает в ConnectionState значение ELoginConnectionState::Disconnected
39 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
41 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
42   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
43   Объявляет — TSharedRef<class IMessageLogListing> MessageLogListing = MessageLogModule.GetLogListing("SourceControl");
46 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(480.f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 16.0f, 16.0f, 0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SSourceControlPicker) .IsEnabled( this, &SSourceControlLogin::AreControlsEnabled ) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SettingsBorder, SBox) .Visibility(this, &SSourceControlLogin::GetSettingsVisibility) .IsEnabled(this, &SSourceControlLogin::AreControlsEnabled) [ SourceControlModule.GetProvider().MakeSettingsWidget() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Visibility(this, &SSourceControlLogin::GetDisabledTextVisibility) .WrapTextAt(450.0f) .Text(LOCTEXT("SourceControlDisabledText", "Revision control is currently disabled.\n\nTo enable, select a provider from the drop-down box above and enter your credentials.")) ] ] #if WITH_UNREAL_DEVELOPER_TOOLS +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(0.0f) [ SNew(SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Visibility(this, &SSourceControlLogin::GetSettingsVisibility) .IsEnabled(this, &SSourceControlLogin::AreControlsEnabled) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("LogTitle", "Revision Control Log")) ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ SNew(SBox) .HeightOverride(250.0f) [ MessageLogModule.CreateLogListingWidget(MessageLogListing) ] ] ] ] #endif +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(8.0f, 16.0f, 8.0f, 16.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SThrobber) .Visibility(this, &SSourceControlLogin::GetThrobberVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f, 0.0f)) [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("AcceptSettings", "Accept Settings")) .OnClicked( this, &SSourceControlLogin::OnAcceptSettings ) .IsEnabled( this, &SSourceControlLogin::IsAcceptSettingsEnabled ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f, 0.0f)) [ SNew(SButton) .VAlign(VAlign_Center) .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("RunWithoutSourceControl", "Disable Revision Control")) .OnClicked( this, &SSourceControlLogin::OnDisableSourceControl ) .IsEnabled( this, &SSourceControlLogin::AreControlsEnabled ) ] ] ] ] ] ]
```

<a id="sym-965332"></a>

## SSourceControlLogin::RefreshSettings

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 166 · function

```
void SSourceControlLogin::RefreshSettings()
```

AST · строки 166–170

```
168 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
169 Вызывает SettingsBorder->SetContent(SourceControlModule.GetProvider().MakeSettingsWidget())
```

<a id="sym-965333"></a>

## SSourceControlLogin::OnAcceptSettings

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 172 · function

```
FReply SSourceControlLogin::OnAcceptSettings()
```

AST · строки 172–195

```
174 Записывает в ConnectionState значение ELoginConnectionState::Connecting
177 Если ( ParentWindowPtr.IsValid() && ( FSlateApplication::Get().GetActiveModalWindow() == ParentWindowPtr.Pin() ) )
179   Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SSourceControlLogin::TickSourceControlModule ) )
182 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
183 Объявляет — ECommandResult::Type Result = SourceControlModule.GetProvider().Login(FString(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SSourceControlLogin::SourceControlOperationComplete));
184 Если (Result == ECommandResult::Succeeded)
186   Вызывает SaveSettingsToDisk()
188 Иначе
188   Если (Result == ECommandResult::Failed)
190     Вызывает DisplayConnectionError()
191     Записывает в ConnectionState значение ELoginConnectionState::Disconnected
194 Возвращает FReply::Handled()
```

<a id="sym-965334"></a>

## SSourceControlLogin::ConfirmDisableSourceControl

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 197 · function

```
bool SSourceControlLogin::ConfirmDisableSourceControl() const
```

AST · строки 197–205

```
199 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
200 Если (SourceControlModule.GetSourceControlProviderChanging().IsBound())
202   Возвращает SourceControlModule.GetSourceControlProviderChanging().Execute()
204 Возвращает true
```

<a id="sym-965335"></a>

## SSourceControlLogin::OnDisableSourceControl

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 207 · function

```
FReply SSourceControlLogin::OnDisableSourceControl()
```

AST · строки 207–225

```
209 Если (ConfirmDisableSourceControl() == false)
211   Возвращает FReply::Handled()
214 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
215 Вызывает SourceControlModule.SetProvider("None")
216 Если (ParentWindowPtr.IsValid())
218   Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
220 Вызывает SourceControlLoginClosed.ExecuteIfBound(false)
222 Вызывает SaveSettingsToDisk()
224 Возвращает FReply::Handled()
```

<a id="sym-965336"></a>

## SSourceControlLogin::SourceControlOperationComplete

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 227 · function

```
void SSourceControlLogin::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 227–247

```
229 Если (InResult == ECommandResult::Succeeded)
231   Записывает в ConnectionState значение ELoginConnectionState::Connected
232   Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
233   Вызывает SourceControlModule.SaveSettings()
234   Вызывает DisplayConnectionSuccess()
235   Вызывает SourceControlLoginClosed.ExecuteIfBound(true)
236   Если (ParentWindowPtr.IsValid())
238     Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
241 Иначе
243   Записывает в ConnectionState значение ELoginConnectionState::Disconnected
244   Объявляет — TSharedRef<FConnect, ESPMode::ThreadSafe> ConnectOperation = StaticCastSharedRef<FConnect>(InOperation);
245   Вызывает DisplayConnectionError(ConnectOperation->GetErrorText())
```

<a id="sym-965337"></a>

## SSourceControlLogin::DisplayConnectionError

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 249 · function

```
void SSourceControlLogin::DisplayConnectionError(const FText & InErrorText)
```

AST · строки 249–269

```
251 Объявляет — FMessageLog SourceControlLog("SourceControl");
252 Если (InErrorText.IsEmpty())
254   Вызывает SourceControlLog.Error(LOCTEXT("FailedToConnect", "Failed to connect to revision control. Check your settings and connection then try again."))
256 Иначе
258   Вызывает SourceControlLog.Error(FText::Format(LOCTEXT("ConnectionErrorFormat", "Connection Error: {0}"), InErrorText))
261 Вызывает SourceControlLog.Notify()
264 Объявляет — auto PinnedActiveTimer = ActiveTimerHandle.Pin();
265 Если ( PinnedActiveTimer.IsValid() )
267   Вызывает UnRegisterActiveTimer( PinnedActiveTimer.ToSharedRef() )
```

<a id="sym-965338"></a>

## SSourceControlLogin::DisplayConnectionSuccess

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 271 · function

```
void SSourceControlLogin::DisplayConnectionSuccess() const
```

AST · строки 271–279

```
273 Объявляет — FNotificationInfo Info( LOCTEXT("ConnectionSuccessful", "Connection to revision control was successful!") );
274 Записывает в Info.bFireAndForget значение true
275 Записывает в Info.bUseSuccessFailIcons значение true
276 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
278 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-965339"></a>

## SSourceControlLogin::GetThrobberVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 281 · function

```
EVisibility SSourceControlLogin::GetThrobberVisibility() const
```

AST · строки 281–284

```
283 Возвращает ConnectionState == ELoginConnectionState::Connecting ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-965340"></a>

## SSourceControlLogin::AreControlsEnabled

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 286 · function

```
bool SSourceControlLogin::AreControlsEnabled() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда ELoginConnectionState::Disconnected.

AST · строки 286–289

```
288 Возвращает ConnectionState == ELoginConnectionState::Disconnected
```

<a id="sym-965341"></a>

## SSourceControlLogin::IsAcceptSettingsEnabled

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 291 · function

```
bool SSourceControlLogin::IsAcceptSettingsEnabled() const
```

AST · строки 291–295

```
293 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
294 Возвращает AreControlsEnabled() && SourceControlModule.GetProvider().GetName() != "None"
```

<a id="sym-965342"></a>

## SSourceControlLogin::GetSettingsVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 297 · function

```
EVisibility SSourceControlLogin::GetSettingsVisibility() const
```

AST · строки 297–301

```
299 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
300 Возвращает SourceControlModule.GetProvider().GetName() == "None" ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-965343"></a>

## SSourceControlLogin::GetDisabledTextVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 303 · function

```
EVisibility SSourceControlLogin::GetDisabledTextVisibility() const
```

AST · строки 303–307

```
305 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
306 Возвращает SourceControlModule.GetProvider().GetName() == "None" ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-965344"></a>

## SSourceControlLogin::TickSourceControlModule

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 309 · function

```
EActiveTimerReturnType SSourceControlLogin::TickSourceControlModule(double InCurrentTime,float InDeltaTime)
```

AST · строки 309–313

```
311 Вызывает FSourceControlModule::Get().Tick()
312 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-965345"></a>

## SSourceControlLogin::SaveSettingsToDisk

Source/Developer/SourceControl/Private/SSourceControlLogin.cpp, строка 315 · function

```
void SSourceControlLogin::SaveSettingsToDisk() const
```

AST · строки 315–319

```
317 Вызывает check(::IsInGameThread())
318 Вызывает GConfig->Flush(false, USourceControlHelpers::GetSettingsIni())
```

<a id="sym-965346"></a>

## SSourceControlLogin::SLATE_BEGIN_ARGS

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 34 · function

```
SSourceControlLogin::SLATE_BEGIN_ARGS(SSourceControlLogin)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-965347"></a>

## SSourceControlLogin::Construct

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 46 · prototype

```
void SSourceControlLogin::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0966.md#sym-965331)

<a id="sym-965348"></a>

## SSourceControlLogin::RefreshSettings

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 51 · prototype

```
void SSourceControlLogin::RefreshSettings()
```

[Разбор связанной реализации](symbols-0966.md#sym-965332)

Комментарий исходника

```
Refresh the displayed settings. Usually called when a provider is changed.
```

<a id="sym-965349"></a>

## SSourceControlLogin::TickSourceControlModule

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 56 · prototype

```
EActiveTimerReturnType SSourceControlLogin::TickSourceControlModule(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0966.md#sym-965344)

Комментарий исходника

```
Ticks the source control module (only necessary if the login window is modal)
```

<a id="sym-965350"></a>

## SSourceControlLogin::OnAcceptSettings

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 59 · prototype

```
FReply SSourceControlLogin::OnAcceptSettings()
```

[Разбор связанной реализации](symbols-0966.md#sym-965333)

Комментарий исходника

```
Delegate called when the user clicks the 'Accept Settings' button
```

<a id="sym-965351"></a>

## SSourceControlLogin::OnDisableSourceControl

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 62 · prototype

```
FReply SSourceControlLogin::OnDisableSourceControl()
```

[Разбор связанной реализации](symbols-0966.md#sym-965335)

Комментарий исходника

```
Delegate called when the user clicks the 'Disable Source Control' button
```

<a id="sym-965352"></a>

## SSourceControlLogin::DisplayConnectionError

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 65 · prototype

```
void SSourceControlLogin::DisplayConnectionError(const FText & InErrorText=FText ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965337)

Комментарий исходника

```
Called when a connection attempt fails
```

<a id="sym-965353"></a>

## SSourceControlLogin::DisplayConnectionSuccess

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 68 · prototype

```
void SSourceControlLogin::DisplayConnectionSuccess() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965338)

Комментарий исходника

```
Called when a connection attempt succeeds
```

<a id="sym-965354"></a>

## SSourceControlLogin::SourceControlOperationComplete

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 71 · prototype

```
void SSourceControlLogin::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0966.md#sym-965336)

Комментарий исходника

```
Delegate called form the source control system when a login attempt has completed
```

<a id="sym-965355"></a>

## SSourceControlLogin::AreControlsEnabled

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 74 · prototype

```
bool SSourceControlLogin::AreControlsEnabled() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965340)

Комментарий исходника

```
Delegate to determine control enabled state
```

<a id="sym-965356"></a>

## SSourceControlLogin::IsAcceptSettingsEnabled

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 77 · prototype

```
bool SSourceControlLogin::IsAcceptSettingsEnabled() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965341)

Комментарий исходника

```
Delegate to determine 'accept settings' button enabled state
```

<a id="sym-965357"></a>

## SSourceControlLogin::GetThrobberVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 80 · prototype

```
EVisibility SSourceControlLogin::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965339)

Комментарий исходника

```
Delegate to determine visibility of the throbber
```

<a id="sym-965358"></a>

## SSourceControlLogin::GetSettingsVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 83 · prototype

```
EVisibility SSourceControlLogin::GetSettingsVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965342)

Комментарий исходника

```
Delegate to determine visibility of the settings widget
```

<a id="sym-965359"></a>

## SSourceControlLogin::GetDisabledTextVisibility

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 86 · prototype

```
EVisibility SSourceControlLogin::GetDisabledTextVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965343)

Комментарий исходника

```
Delegate to determine visibility of the disabled text widget
```

<a id="sym-965360"></a>

## SSourceControlLogin::ConfirmDisableSourceControl

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 89 · prototype

```
bool SSourceControlLogin::ConfirmDisableSourceControl() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965334)

Комментарий исходника

```
Requests confirmation of disabling source control
```

<a id="sym-965361"></a>

## SSourceControlLogin::SaveSettingsToDisk

Source/Developer/SourceControl/Private/SSourceControlLogin.h, строка 92 · prototype

```
void SSourceControlLogin::SaveSettingsToDisk() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965345)

Комментарий исходника

```
Flushes all current revision control settings to disk
```

<a id="sym-965362"></a>

## SSourceControlPicker::Construct

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 21 · function

```
void SSourceControlPicker::Construct(const FArguments & InArgs)
```

AST · строки 21–50

```
23 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .FillWidth(1.0f) .Padding(FMargin(0.0f, 0.0f, 16.0f, 10.0f)) [ SNew( STextBlock ) .Text( LOCTEXT("ProviderLabel", "Provider") ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .FillWidth(2.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &SSourceControlPicker::OnGetMenuContent) .ToolTipText( LOCTEXT("ChooseProvider", "Choose the revision control provider you want to use before you edit login settings.") ) .ButtonContent() [ SNew( STextBlock ) .Text(this, &SSourceControlPicker::OnGetButtonText) ] ] ]
```

<a id="sym-965363"></a>

## SSourceControlPicker::ChangeSourceControlProvider

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 52 · function

```
void SSourceControlPicker::ChangeSourceControlProvider(int32 ProviderIndex) const
```

AST · строки 52–70

```
54 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
56 Если (CurrentProviderIndex != ProviderIndex)
58   Если (ConfirmProviderChanging() == false)
60     Завершает вызов без значения
64 Вызывает SourceControlModule.SetCurrentSourceControlProvider(ProviderIndex)
66 Если (SourceControlModule.GetLoginWidget().IsValid())
68   Вызывает SourceControlModule.GetLoginWidget()->RefreshSettings()
```

<a id="sym-965364"></a>

## SSourceControlPicker::ConfirmProviderChanging

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 72 · function

```
bool SSourceControlPicker::ConfirmProviderChanging() const
```

AST · строки 72–80

```
74 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
75 Если (SourceControlModule.GetSourceControlProviderChanging().IsBound())
77   Возвращает SourceControlModule.GetSourceControlProviderChanging().Execute()
79 Возвращает true
```

<a id="sym-965365"></a>

## SSourceControlPicker::OnGetMenuContent

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 82 · function

```
TSharedRef<SWidget> SSourceControlPicker::OnGetMenuContent()
```

AST · строки 82–129

```
84 Объявляет — FSourceControlModule& SourceControlModule = FSourceControlModule::Get();
86 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
89 Объявляет — TArray< TPair<FName, int32> > SortedProviderNames;
90 Объявляет — const int NumProviders = SourceControlModule.GetNumSourceControlProviders();
91 Вызывает SortedProviderNames.Reserve(NumProviders)
92 Цикл — for(int ProviderIndex = 0; ProviderIndex < NumProviders; ++ProviderIndex)
94   Объявляет — const FName ProviderName = SourceControlModule.GetSourceControlProviderName(ProviderIndex);
95   Объявляет — int32 ProviderSortKey = ProviderName == FName("None") ? -1 * ProviderIndex : ProviderIndex;
96   Вызывает SortedProviderNames.Emplace(ProviderName, ProviderSortKey)
98   Если (ProviderName == FSourceControlModule::Get().GetProvider().GetName())
100     Записывает в CurrentProviderIndex значение ProviderIndex
105 Вызывает SortedProviderNames.Sort([](const TPair<FName, int32>& One, const TPair<FName, int32>& Two) { return One.Value < Two.Value; })
110 Цикл — for(auto SortedProviderNameIter = SortedProviderNames.CreateConstIterator(); SortedProviderNameIter; ++SortedProviderNameIter)
112   Объявляет — const FText ProviderText = GetProviderText(SortedProviderNameIter->Key);
113   Объявляет — const int32 ProviderIndex = SortedProviderNameIter->Value;
115   Объявляет — FFormatNamedArguments Arguments;
116   Вызывает Arguments.Add( TEXT("ProviderName"), ProviderText )
117   Вызывает MenuBuilder.AddMenuEntry( ProviderText, FText::Format(LOCTEXT("SourceControlProvider_Tooltip", "Use {ProviderName} as revision control provider"), Arguments), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SSourceControlPicker::ChangeSourceControlProvider, FMath::Abs(ProviderIndex) ), FCanExecuteAction() ) )
128 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-965366"></a>

## SSourceControlPicker::OnGetMenuContent::__anon57e4f1590102

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 106 · function

```
SSourceControlPicker::OnGetMenuContent::__anon57e4f1590102(const TPair<FName, int32>& One, const TPair<FName, int32>& Two)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает One.Value < Two.Value
```

<a id="sym-965367"></a>

## SSourceControlPicker::OnGetButtonText

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 131 · function

```
FText SSourceControlPicker::OnGetButtonText() const
```

AST · строки 131–134

```
133 Возвращает GetProviderText( ISourceControlModule::Get().GetProvider().GetName() )
```

<a id="sym-965368"></a>

## SSourceControlPicker::GetProviderText

Source/Developer/SourceControl/Private/SSourceControlPicker.cpp, строка 136 · function

```
FText SSourceControlPicker::GetProviderText(const FName & InName) const
```

AST · строки 136–150

```
138 Если (InName == "None")
140   Возвращает LOCTEXT("NoProviderDescription", "None  (revision control disabled)")
144 Если (InName == "Git")
146   Возвращает LOCTEXT( "GitBetaProviderName", "Git  (beta version)" )
149 Возвращает FText::FromName(InName)
```

<a id="sym-965369"></a>

## SSourceControlPicker::SLATE_BEGIN_ARGS

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 21 · function

```
SSourceControlPicker::SLATE_BEGIN_ARGS(SSourceControlPicker)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-965370"></a>

## SSourceControlPicker::Construct

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 27 · prototype

```
void SSourceControlPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0966.md#sym-965362)

<a id="sym-965371"></a>

## SSourceControlPicker::ChangeSourceControlProvider

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 32 · prototype

```
void SSourceControlPicker::ChangeSourceControlProvider(int32 ProviderIndex) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965363)

Комментарий исходника

```
Delegate called when changing source control providers
```

<a id="sym-965372"></a>

## SSourceControlPicker::OnGetMenuContent

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 35 · prototype

```
TSharedRef<SWidget> SSourceControlPicker::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0966.md#sym-965365)

Комментарий исходника

```
Get the content for the drop-down menu for picking providers
```

<a id="sym-965373"></a>

## SSourceControlPicker::OnGetButtonText

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 38 · prototype

```
FText SSourceControlPicker::OnGetButtonText() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965367)

Комментарий исходника

```
Get the button text for the drop-down
```

<a id="sym-965374"></a>

## SSourceControlPicker::GetProviderText

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 41 · prototype

```
FText SSourceControlPicker::GetProviderText(const FName & InName) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965368)

Комментарий исходника

```
Get the text to be displayed given the name of the provider
```

<a id="sym-965375"></a>

## SSourceControlPicker::ConfirmProviderChanging

Source/Developer/SourceControl/Private/SSourceControlPicker.h, строка 44 · prototype

```
bool SSourceControlPicker::ConfirmProviderChanging() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965364)

Комментарий исходника

```
Requests confirmation for the change of provider
```

<a id="sym-965376"></a>

## SSourceControlProgress::SLATE_BEGIN_ARGS

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 36 · function

```
SSourceControlProgress::SLATE_BEGIN_ARGS(SSourceControlProgress)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-965377"></a>

## SSourceControlProgress::Construct

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 47 · function

```
void SSourceControlProgress::Construct(const FArguments & InArgs)
```

AST · строки 47–134

```
49 Записывает в OnCancelled значение InArgs._OnCancelled
50 Записывает в bCancelClicked значение false
51 Записывает в TimeStamp значение FPlatformTime::Seconds()
53 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::Get().GetBrush("ChildWindow.Background") ) .Padding(16.0f) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(500.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(STextBlock) .Text(InArgs._Text) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) .Visibility(this, &SSourceControlProgress::GetWarningVisibility) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SourceControl.ProgressWindow.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("LongTaskMessage", "Operation is taking a long time to complete. Click cancel to stop the current operation, you can try again later.")) .WrapTextAt(450.0f) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SThrobber) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ // buttons SNew(SUniformGridPanel) .SlotPadding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ContinueButtonLabel", "Continue")) .OnClicked(this, &SSourceControlProgress::OnContinueClicked) .Visibility(this, &SSourceControlProgress::GetWarningVisibility) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked(this, &SSourceControlProgress::OnCancelClicked) .IsEnabled(this, &SSourceControlProgress::IsCancelEnabled) .Visibility(this, &SSourceControlProgress::GetCancelVisibility) ] ] ] ] ])
```

<a id="sym-965378"></a>

## SSourceControlProgress::GetCancelVisibility

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 139 · function

```
EVisibility SSourceControlProgress::GetCancelVisibility() const
```

AST · строки 139–142

```
141 Возвращает OnCancelled.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-965379"></a>

## SSourceControlProgress::GetWarningVisibility

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 145 · function

```
EVisibility SSourceControlProgress::GetWarningVisibility() const
```

AST · строки 145–157

```
147 Если (!OnCancelled.IsBound())
149   Возвращает EVisibility::Collapsed
151 Иначе
151   Если (FPlatformTime::Seconds() - TimeStamp > SourceControlConstants::OperationTimeOut)
153     Возвращает EVisibility::Visible
156 Возвращает EVisibility::Hidden
```

<a id="sym-965380"></a>

## SSourceControlProgress::OnContinueClicked

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 160 · function

```
FReply SSourceControlProgress::OnContinueClicked()
```

AST · строки 160–164

```
162 Записывает в TimeStamp значение FPlatformTime::Seconds()
163 Возвращает FReply::Handled()
```

<a id="sym-965381"></a>

## SSourceControlProgress::OnCancelClicked

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 167 · function

```
FReply SSourceControlProgress::OnCancelClicked()
```

AST · строки 167–172

```
169 Записывает в bCancelClicked значение true
170 Вызывает OnCancelled.ExecuteIfBound()
171 Возвращает FReply::Handled()
```

<a id="sym-965382"></a>

## SSourceControlProgress::IsCancelEnabled

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 175 · function

```
bool SSourceControlProgress::IsCancelEnabled() const
```

Возвращает результат применения оператора ! к bCancelClicked.

AST · строки 175–178

```
177 Возвращает !bCancelClicked
```

<a id="sym-965383"></a>

## FScopedSourceControlProgress::FScopedSourceControlProgress

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 194 · function

```
FScopedSourceControlProgress::FScopedSourceControlProgress(const FText & InText,const FSimpleDelegate & InOnCancelled)
```

AST · строки 194–222

```
196 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
197   Если (!(FApp::IsUnattended() || IsRunningCommandlet()) && !InText.IsEmpty())
199     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .IsPopupWindow(true) .SupportsMaximize(false) .SupportsMinimize(false) .CreateTitleBar(false) .SizingRule(ESizingRule::Autosized);
206     Записывает в WindowPtr значение Window
208     Вызывает Window->SetContent( SNew(SSourceControlProgress) .Text(InText) .OnCancelled(InOnCancelled) )
214     Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
215     Вызывает FSlateApplication::Get().AddModalWindow(Window, RootWindow, true)
217     Вызывает Window->ShowWindow()
219     Вызывает Tick()
```

<a id="sym-965384"></a>

## FScopedSourceControlProgress::~FScopedSourceControlProgress

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 224 · function

```
FScopedSourceControlProgress::~FScopedSourceControlProgress()
```

AST · строки 224–232

```
226 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
227   Если (WindowPtr.IsValid())
229     Вызывает WindowPtr.Pin()->RequestDestroyWindow()
```

<a id="sym-965385"></a>

## FScopedSourceControlProgress::Tick

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 234 · function

```
void FScopedSourceControlProgress::Tick()
```

AST · строки 234–255

```
236 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
237   Если (!(FApp::IsUnattended() || IsRunningCommandlet()) && WindowPtr.IsValid() && FSlateApplication::Get().CanDisplayWindows())
240     Объявляет — bool bIsTicking = FSlateApplication::Get().IsTicking();
243     Вызывает FSlateApplication::Get().Tick()
246     Если (!bIsTicking && GIsRHIInitialized)
248       Вызывает ENQUEUE_RENDER_COMMAND(EndFrameCmd)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.EndFrame(); })
252     Вызывает FSlateApplication::Get().GetRenderer()->Sync()
```

<a id="sym-965386"></a>

## FScopedSourceControlProgress::Tick::__anonb7337f3b0102

Source/Developer/SourceControl/Private/ScopedSourceControlProgress.cpp, строка 248 · function

```
FScopedSourceControlProgress::Tick::__anonb7337f3b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Вызывает RHICmdList.EndFrame()
```

<a id="sym-965387"></a>

## FSourceControlAssetDataCache::Startup

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 30 · function

```
void FSourceControlAssetDataCache::Startup()
```

AST · строки 30–68

```
32 Объявляет — ISourceControlModule& SCCModule = ISourceControlModule::Get();
34 Записывает в ProviderChangedDelegateHandle значение SCCModule.RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateLambda([](ISourceControlProvider& OldProvider, ISourceControlProvider& NewProvider) { ISourceControlModule::Get().GetAssetDataCache().OnSourceControlProviderChanged(OldProvider, NewProvider); }))
39 Ветка препроцессора — #if WITH_EDITOR
40   Объявляет — auto ClearCachedAssetData = [](const UObject* Object) { // Transient packages should not be saved, therefore we can skip the asset data cache update for them to mitigate the perf impact of this call if (UPackage* Package = Object->GetPackage(); Package && !Package->HasAnyFlags(RF_Transient)) { FString Filename = USourceControlHelpers::PackageFilename(Package); ISourceControlModule::Get().GetAssetDataCache().ClearAssetData(Filename); } };
50   Записывает в ActorLabelChangedDelegateHandle значение FCoreDelegates::OnActorLabelChanged.AddLambda(ClearCachedAssetData)
52   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddLambda([this, &ClearCachedAssetData]() { FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")); AssetUpdatedDelegateHandle = AssetRegistryModule.Get().OnAssetUpdated().AddLambda([&ClearCachedAssetData](const FAssetData& AssetData) { if (UObject* Object = AssetData.FastGetAsset()) { ClearCachedAssetData(Object); } }); })
65 Записывает в bIsSourceControlDialogShown значение false
66 Записывает в bIsUpdateHistoryInFlight значение false
67 Записывает в bIsDownloadFileInFlight значение false
```

<a id="sym-965388"></a>

## FSourceControlAssetDataCache::Startup::__anon7fc309d60102

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 35 · function

```
FSourceControlAssetDataCache::Startup::__anon7fc309d60102(ISourceControlProvider& OldProvider, ISourceControlProvider& NewProvider)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Вызывает ISourceControlModule::Get().GetAssetDataCache().OnSourceControlProviderChanged(OldProvider, NewProvider)
```

<a id="sym-965389"></a>

## FSourceControlAssetDataCache::Startup::__anon7fc309d60202

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 41 · function

```
FSourceControlAssetDataCache::Startup::__anon7fc309d60202(const UObject* Object)
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — []
43 Если (UPackage* Package = Object->GetPackage(); Package && !Package->HasAnyFlags(RF_Transient))
45   Объявляет — FString Filename = USourceControlHelpers::PackageFilename(Package);
46   Вызывает ISourceControlModule::Get().GetAssetDataCache().ClearAssetData(Filename)
```

<a id="sym-965390"></a>

## FSourceControlAssetDataCache::Startup::__anon7fc309d60302

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 53 · function

```
FSourceControlAssetDataCache::Startup::__anon7fc309d60302()
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [this, &ClearCachedAssetData]
54 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
55 Записывает в AssetUpdatedDelegateHandle значение AssetRegistryModule.Get().OnAssetUpdated().AddLambda([&ClearCachedAssetData](const FAssetData& AssetData) { if (UObject* Object = AssetData.FastGetAsset()) { ClearCachedAssetData(Object); } })
```

<a id="sym-965391"></a>

## FSourceControlAssetDataCache::Startup::__anon7fc309d60302::__anon7fc309d60402

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 56 · function

```
FSourceControlAssetDataCache::Startup::__anon7fc309d60302::__anon7fc309d60402(const FAssetData& AssetData)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [&ClearCachedAssetData]
57 Если (UObject* Object = AssetData.FastGetAsset())
59   Вызывает ClearCachedAssetData(Object)
```

<a id="sym-965392"></a>

## FSourceControlAssetDataCache::Shutdown

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 70 · function

```
void FSourceControlAssetDataCache::Shutdown()
```

AST · строки 70–85

```
72 Ветка препроцессора — #if WITH_EDITOR
73   Вызывает FCoreDelegates::OnActorLabelChanged.Remove(ActorLabelChangedDelegateHandle)
75   Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
77     Вызывает AssetRegistryModule->Get().OnAssetUpdated().Remove(AssetUpdatedDelegateHandle)
81 Объявляет — ISourceControlModule& SCCModule = ISourceControlModule::Get();
82 Вызывает SCCModule.UnregisterProviderChanged(ProviderChangedDelegateHandle)
84 Вызывает ClearPendingTasks()
```

<a id="sym-965393"></a>

## FSourceControlAssetDataCache::GetAssetDataArray

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 87 · function

```
bool FSourceControlAssetDataCache::GetAssetDataArray(FSourceControlStateRef InFileState,FAssetDataArrayPtr & OutAssetDataArrayPtr)
```

AST · строки 87–110

```
89 Если (bIsSourceControlDialogShown)
91   Возвращает false
94 Объявляет — FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(InFileState->GetFilename());
96 Если (AssetDataEntry == nullptr)
98   Записывает в AssetDataEntry значение AddAssetInformationEntry(InFileState)
101 Вызывает check(AssetDataEntry != nullptr)
103 Если (AssetDataEntry->bInitialized)
105   Записывает в OutAssetDataArrayPtr значение AssetDataEntry->AssetDataArrayPtr
106   Возвращает true
109 Возвращает false
```

<a id="sym-965394"></a>

## FSourceControlAssetDataCache::AddAssetInformationEntry

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 112 · function

```
FSourceControlAssetDataEntry * FSourceControlAssetDataCache::AddAssetInformationEntry(FSourceControlStateRef InFileState)
```

AST · строки 112–157

```
114 Объявляет — FString Filename = InFileState->GetFilename();
115 Объявляет — FSourceControlAssetDataEntry* AssetDataEntry = &AssetDataCache.Add(Filename);
117 Вызывает check(AssetDataEntry != nullptr)
118 Вызывает check(!AssetDataEntry->AssetDataArrayPtr.IsValid())
120 Записывает в AssetDataEntry->bInitialized значение false
121 Записывает в AssetDataEntry->AssetDataArrayPtr значение MakeShared<TArray<FAssetData>>()
126 Если (!InFileState->IsDeleted())
128   Записывает в AssetDataEntry->bInitialized значение USourceControlHelpers::GetAssetData(Filename, *AssetDataEntry->AssetDataArrayPtr)
132 Если (IAssetRegistry::Get()->IsPathBeautificationNeeded(Filename) && (InFileState->IsDeleted() || (AssetDataEntry->AssetDataArrayPtr->Num() == 0)))
134   Вызывает check(!AssetDataEntry->bInitialized)
136   Объявляет — const bool bPrefersDownloadFile = ISourceControlModule::Get().GetProvider().GetName() == SourceControlProviders::GetUrcProviderName();
137   Если (bPrefersDownloadFile)
139     Вызывает FilesToDownload.Add(Filename)
141   Иначе
141     Если (InFileState->GetHistorySize() > 0)
143       Вызывает AssetDataToFetch.Enqueue(InFileState)
145     Иначе
147       Вызывает FileHistoryToUpdate.Add(Filename)
150 Иначе
153   Записывает в AssetDataEntry->bInitialized значение true
156 Возвращает AssetDataEntry
```

<a id="sym-965395"></a>

## FSourceControlAssetDataCache::Tick

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 159 · function

```
void FSourceControlAssetDataCache::Tick()
```

AST · строки 159–166

```
161 Вызывает DispatchDownloadFile()
162 Вызывает DispatchUpdateHistory()
163 Вызывает DispatchFetchAssetData()
165 Вызывает UpdatePendingAssetData()
```

<a id="sym-965396"></a>

## FSourceControlAssetDataCache::OnSourceControlDialogShown

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 168 · function

```
void FSourceControlAssetDataCache::OnSourceControlDialogShown()
```

AST · строки 168–172

```
170 Вызывает ClearPendingTasks()
171 Записывает в bIsSourceControlDialogShown значение true
```

<a id="sym-965397"></a>

## FSourceControlAssetDataCache::OnSourceControlDialogClosed

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 174 · function

```
void FSourceControlAssetDataCache::OnSourceControlDialogClosed()
```

Выполняет присваивание bIsSourceControlDialogShown из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в bIsSourceControlDialogShown значение false
```

<a id="sym-965398"></a>

## FSourceControlAssetDataCache::DispatchDownloadFile

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 179 · function

```
void FSourceControlAssetDataCache::DispatchDownloadFile()
```

AST · строки 179–233

```
181 Если (bIsDownloadFileInFlight || !AssetDataToLoad.IsEmpty())
183   Завершает вызов без значения
186 Если (FilesToDownload.Num() == 0)
188   Завершает вызов без значения
191 Объявляет — const int32 MaxFilesPerRequest = 100;
192 Объявляет — const int32 NumItemsAvailable = FilesToDownload.Num();
193 Объявляет — const int32 NumItemsToDispatch = FMath::Min(MaxFilesPerRequest, NumItemsAvailable);
195 Объявляет — TSet<FString> Filenames;
196 Объявляет — TArray<FString> FilesToDispatch;
197 Вызывает Filenames.Reserve(NumItemsToDispatch)
198 Вызывает FilesToDispatch.Reserve(NumItemsToDispatch)
200 Цикл — for (int32 Index = 0; Index < FilesToDownload.Num() && FilesToDispatch.Num() < NumItemsToDispatch; /* */)
202   Объявляет — const FString Filename = FPaths::GetCleanFilename(FilesToDownload[Index]);
203   Если (Filenames.Contains(Filename))
207     Операция — ++Index
209   Иначе
211     Вызывает Filenames.Add(Filename)
212     Вызывает FilesToDispatch.Add(FilesToDownload[Index])
213     Вызывает FilesToDownload.RemoveAtSwap(Index)
217 Объявляет — const FString TargetDirectory = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("SCCAssetData"), FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower));
218 Вызывает FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*TargetDirectory)
220 Записывает в bIsDownloadFileInFlight значение true
222 Объявляет — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> DownloadOperation = ISourceControlOperation::Create<FDownloadFile>(TargetDirectory);
223 Вызывает DownloadOperation->SetEnableErrorLogging(false)
225 Вызывает ISourceControlModule::Get().GetProvider().Execute(DownloadOperation, FilesToDispatch, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [FilesToDispatch](const FSourceControlOperationRef& Operation, ECommandResult::Type InResult) { ISourceControlModule::Get().GetAssetDataCache().OnDownloadFileComplete(FilesToDispatch, Operation, InResult); } ) )
```

<a id="sym-965399"></a>

## FSourceControlAssetDataCache::DispatchDownloadFile::__anon7fc309d60502

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 228 · function

```
FSourceControlAssetDataCache::DispatchDownloadFile::__anon7fc309d60502(const FSourceControlOperationRef& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [FilesToDispatch]
229 Вызывает ISourceControlModule::Get().GetAssetDataCache().OnDownloadFileComplete(FilesToDispatch, Operation, InResult)
```

<a id="sym-965400"></a>

## FSourceControlAssetDataCache::OnDownloadFileComplete

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 235 · function

```
void FSourceControlAssetDataCache::OnDownloadFileComplete(const TArray<FString> & InDispatchedFiles,const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 235–271

```
237 Записывает в bIsDownloadFileInFlight значение false
239 Объявляет — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> DownloadOperation = StaticCastSharedRef<FDownloadFile>(InOperation);
241 Объявляет — const FString DiffDirectory = FPaths::DiffDir();
242 Объявляет — const FString TargetDirectory = DownloadOperation->GetTargetDirectory();
244 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
245 Перебор — for (const FString& Filename : InDispatchedFiles)
247   Объявляет — FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(Filename);
248   Если (AssetDataEntry == nullptr || AssetDataEntry->bInitialized)
250     Переходит к следующей итерации — continue;
253   Объявляет — const FString TempFileName = FPaths::Combine(TargetDirectory, FPaths::GetCleanFilename(Filename));
254   Если (!PlatformFile.FileExists(*TempFileName) || PlatformFile.FileSize(*TempFileName) == 0)
257     Записывает в AssetDataEntry->bInitialized значение true
258     Переходит к следующей итерации — continue;
262   Объявляет — const FString DestFileName = FPaths::Combine(DiffDirectory, FString::Printf(TEXT("temp-adc-%s"), *FPaths::GetCleanFilename(Filename)));
263   Вызывает PlatformFile.DeleteFile(*DestFileName)
264   Вызывает PlatformFile.MoveFile(*DestFileName, *TempFileName)
266   Объявляет — FAssetDataToLoad ToLoad = { DestFileName, Filename };
267   Вызывает AssetDataToLoad.Enqueue(MoveTemp(ToLoad))
270 Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteDirectoryRecursively(*TargetDirectory)
```

<a id="sym-965401"></a>

## FSourceControlAssetDataCache::DispatchUpdateHistory

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 273 · function

```
void FSourceControlAssetDataCache::DispatchUpdateHistory()
```

AST · строки 273–311

```
275 Если (bIsUpdateHistoryInFlight)
277   Завершает вызов без значения
280 Если (FileHistoryToUpdate.Num() == 0)
282   Завершает вызов без значения
285 Объявляет — const int32 MaxStatusDispatchesPerRequest = 100;
286 Объявляет — const int32 NumItemsAvailable = FileHistoryToUpdate.Num();
287 Объявляет — const int32 NumItemsToDispatch = FMath::Min(MaxStatusDispatchesPerRequest, NumItemsAvailable);
289 Объявляет — TArray<FString> FilesToDispatch;
290 Вызывает FilesToDispatch.Reserve(NumItemsToDispatch)
291 Цикл — for (int32 Index = 0; Index < NumItemsToDispatch; ++Index)
293   Вызывает FilesToDispatch.Add(FileHistoryToUpdate[Index])
295 Вызывает FileHistoryToUpdate.RemoveAt(0, NumItemsToDispatch)
297 Записывает в bIsUpdateHistoryInFlight значение true
299 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
300 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
301 Вызывает UpdateStatusOperation->SetQuiet(true)
303 Вызывает ISourceControlModule::Get().GetProvider().Execute(UpdateStatusOperation, FilesToDispatch, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [FilesToDispatch](const FSourceControlOperationRef& Operation, ECommandResult::Type InResult) { ISourceControlModule::Get().GetAssetDataCache().OnUpdateHistoryComplete(FilesToDispatch, Operation, InResult); } ) )
```

<a id="sym-965402"></a>

## FSourceControlAssetDataCache::DispatchUpdateHistory::__anon7fc309d60602

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 306 · function

```
FSourceControlAssetDataCache::DispatchUpdateHistory::__anon7fc309d60602(const FSourceControlOperationRef& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [FilesToDispatch]
307 Вызывает ISourceControlModule::Get().GetAssetDataCache().OnUpdateHistoryComplete(FilesToDispatch, Operation, InResult)
```

<a id="sym-965403"></a>

## FSourceControlAssetDataCache::OnUpdateHistoryComplete

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 313 · function

```
void FSourceControlAssetDataCache::OnUpdateHistoryComplete(const TArray<FString> & InUpdatedFiles,const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 313–344

```
315 Записывает в bIsUpdateHistoryInFlight значение false
317 Если (InResult == ECommandResult::Failed)
319   Вызывает UE_LOGF(LogSourceControl, Warning, "AssetDataCache: UpdateHistory Failed.")
320   Завершает вызов без значения
323 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
325 Перебор — for (const FString& Filename : InUpdatedFiles)
328   Если (FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(Filename))
330     Объявляет — FSourceControlStatePtr FileState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use);
331     Вызывает check(FileState.IsValid())
333     Если (FileState->GetHistorySize() > 0)
335       Вызывает AssetDataToFetch.Enqueue(FileState)
337     Иначе
340       Записывает в AssetDataEntry->bInitialized значение true
```

<a id="sym-965404"></a>

## FSourceControlAssetDataCache::ClearAssetData

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 346 · function

```
void FSourceControlAssetDataCache::ClearAssetData(const FString & InFilename)
```

AST · строки 346–355

```
348 Если (FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(InFilename))
350   Если (AssetDataEntry->bInitialized)
352     Вызывает AssetDataCache.Remove(InFilename)
```

<a id="sym-965405"></a>

## FSourceControlAssetDataCache::DispatchFetchAssetData

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 357 · function

```
void FSourceControlAssetDataCache::DispatchFetchAssetData()
```

AST · строки 357–376

```
359 Объявляет — FSourceControlStatePtr FileState;
360 Объявляет — const uint32 MaxAsyncTask = static_cast<uint32>(CVarSourceControlAssetDataCacheMaxAsyncTask.GetValueOnGameThread());
362 Вызывает check(MaxAsyncTask > 0)
364 Цикл с условием — while ((CurrentAsyncTask < MaxAsyncTask) && AssetDataToFetch.Dequeue(FileState))
366   Вызывает check(FileState.IsValid())
367   Объявляет — FSourceControlStateRef FileStateRef = FileState.ToSharedRef();
368   Объявляет — FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(FileStateRef->GetFilename());
370   Вызывает check(AssetDataEntry != nullptr)
371   Операция — ++CurrentAsyncTask
372   Записывает в AssetDataEntry->FetchAssetDataTask значение Async(EAsyncExecution::TaskGraph, [FileStateRef]() { ISourceControlModule::Get().GetAssetDataCache().FetchAssetData(FileStateRef); }, []() { ISourceControlModule::Get().GetAssetDataCache().OnFetchAssetDataComplete(); })
```

<a id="sym-965406"></a>

## FSourceControlAssetDataCache::DispatchFetchAssetData::__anon7fc309d60702

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 373 · function

```
FSourceControlAssetDataCache::DispatchFetchAssetData::__anon7fc309d60702()
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [FileStateRef]
373 Вызывает ISourceControlModule::Get().GetAssetDataCache().FetchAssetData(FileStateRef)
```

<a id="sym-965407"></a>

## FSourceControlAssetDataCache::DispatchFetchAssetData::__anon7fc309d60802

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 374 · function

```
FSourceControlAssetDataCache::DispatchFetchAssetData::__anon7fc309d60802()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — []
374 Вызывает ISourceControlModule::Get().GetAssetDataCache().OnFetchAssetDataComplete()
```

<a id="sym-965408"></a>

## FSourceControlAssetDataCache::FetchAssetData

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 378 · function

```
void FSourceControlAssetDataCache::FetchAssetData(FSourceControlStateRef InFileState)
```

AST · строки 378–403

```
380 Если (FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(InFileState->GetFilename()))
382   Вызывает check(!AssetDataEntry->bInitialized)
383   Вызывает check(AssetDataEntry->AssetDataArrayPtr.IsValid())
385   Если (InFileState->GetHistorySize() > 0)
387     Если (TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = InFileState->GetHistoryItem(0))
389       Объявляет — const int64 MaxFetchSize = (1 << 20);
390       Объявляет — const bool bShouldGetFile = (MaxFetchSize < 0 || MaxFetchSize > static_cast<int64>(Revision->GetFileSize()));
391       Если (bShouldGetFile)
393         Объявляет — FString TempFileName;
394         Если (Revision->Get(TempFileName, EConcurrency::Asynchronous))
396           Объявляет — FAssetDataToLoad ToLoad = { TempFileName, InFileState->GetFilename() };
397           Вызывает AssetDataToLoad.Enqueue(MoveTemp(ToLoad))
```

<a id="sym-965409"></a>

## FSourceControlAssetDataCache::OnFetchAssetDataComplete

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 405 · function

```
void FSourceControlAssetDataCache::OnFetchAssetDataComplete()
```

AST · строки 405–408

```
407 Операция — --CurrentAsyncTask
```

<a id="sym-965410"></a>

## FSourceControlAssetDataCache::UpdatePendingAssetData

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 410 · function

```
void FSourceControlAssetDataCache::UpdatePendingAssetData()
```

AST · строки 410–424

```
412 Объявляет — FAssetDataToLoad ToLoad;
414 Цикл с условием — while (AssetDataToLoad.Dequeue(ToLoad))
416   Объявляет — FSourceControlAssetDataEntry* AssetDataEntry = AssetDataCache.Find(ToLoad.Filename);
418   Вызывает check(AssetDataEntry != nullptr)
419   Вызывает USourceControlHelpers::GetAssetData(ToLoad.TempFilename, *(AssetDataEntry->AssetDataArrayPtr), nullptr)
422   Записывает в AssetDataEntry->bInitialized значение true
```

<a id="sym-965411"></a>

## FSourceControlAssetDataCache::OnSourceControlProviderChanged

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 426 · function

```
void FSourceControlAssetDataCache::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

Передаёт управление ClearPendingTasks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает ClearPendingTasks()
```

<a id="sym-965412"></a>

## FSourceControlAssetDataCache::ClearPendingTasks

Source/Developer/SourceControl/Private/SourceControlAssetDataCache.cpp, строка 431 · function

```
void FSourceControlAssetDataCache::ClearPendingTasks()
```

AST · строки 431–462

```
433 Объявляет — TArray<FString> EntriesToRemove;
436 Перебор — for (auto& Pair : AssetDataCache)
438   Объявляет — FAssetDataCache::KeyType& Filename = Pair.Key;
439   Объявляет — FAssetDataCache::ValueType& AssetDataEntry = Pair.Value;
441   Если (AssetDataEntry.bInitialized)
443     Переходит к следующей итерации — continue;
446   Вызывает AssetDataEntry.FetchAssetDataTask.Wait()
447   Вызывает AssetDataEntry.FetchAssetDataTask.Reset()
448   Вызывает EntriesToRemove.Add(Filename)
452 Перебор — for (const FString& Entry : EntriesToRemove)
454   Вызывает AssetDataCache.Remove(Entry)
458 Вызывает FileHistoryToUpdate.Reset()
459 Вызывает FilesToDownload.Reset()
460 Вызывает AssetDataToFetch.Empty()
461 Вызывает AssetDataToLoad.Empty()
```

<a id="sym-965413"></a>

## __anonee9619b40111::CanQuerySourceControl

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 26 · function

```
bool __anonee9619b40111::CanQuerySourceControl(const FString & AbsPathname)
```

AST · строки 26–41

```
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Объявляет — FString PackageName;
30   Если (FPackageName::TryConvertFilenameToLongPackageName(AbsPathname, PackageName))
32     Если (UPackage* Package = FindPackage(nullptr, *PackageName))
35       Возвращает Package->GetHasBeenEndLoaded()
40 Возвращает true
```

<a id="sym-965414"></a>

## FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 45 · function

```
FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor()
```

AST · строки 45–64

```
46 Инициализирует — : ProbationPeriodPolicy(FTimespan::FromSeconds(1)) , RemainingPeriodPolicy(FTimespan::FromSeconds(5)) , RefreshPeriodPolicy(FTimespan::FromMinutes(5))
50 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FSourceControlFileStatusMonitor::Tick))
51 Вызывает SetSuspendMonitoringPolicy([]() { #if SOURCE_CONTROL_WITH_SLATE if (!FApp::IsUnattended() && FSlateApplication::IsInitialized()) { // By default, suspend monitoring if the user didn't interact for the last 5 minutes. return FPlatformTime::Seconds() - FSlateApplication::Get().GetLastUserInteractionTime() > FTimespan::FromMinutes(5).GetTotalSeconds(); } #endif //SOURCE_CONTROL_WITH_SLATE // Without slate there is not user interaction, so we always suspend the monitoring return true; })
```

<a id="sym-965415"></a>

## FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor::__anonee9619b40202

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 52 · function

```
FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor::__anonee9619b40202()
```

Лямбда AST · строки 52–63

```
51 Захват лямбды — []
53 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
54   Если (!FApp::IsUnattended() && FSlateApplication::IsInitialized())
57     Возвращает FPlatformTime::Seconds() - FSlateApplication::Get().GetLastUserInteractionTime() > FTimespan::FromMinutes(5).GetTotalSeconds()
62 Возвращает true
```

<a id="sym-965416"></a>

## FSourceControlFileStatusMonitor::~FSourceControlFileStatusMonitor

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 66 · function

```
FSourceControlFileStatusMonitor::~FSourceControlFileStatusMonitor()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-965417"></a>

## FSourceControlFileStatusMonitor::FindFileStatus

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 71 · function

```
TSharedPtr<FSourceControlFileStatusMonitor::FSourceControlFileStatus> FSourceControlFileStatusMonitor::FindFileStatus(const FString & AbsPathname) const
```

AST · строки 71–78

```
73 Если (const TSharedPtr<FSourceControlFileStatus>* FileStatus = MonitoredFiles.Find(AbsPathname))
75   Возвращает *FileStatus
77 Возвращает nullptr
```

<a id="sym-965418"></a>

## FSourceControlFileStatusMonitor::OnSourceControlProviderChanged

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 80 · function

```
void FSourceControlFileStatusMonitor::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 80–101

```
82 Вызывает ensure(IsInGameThread())
85 Вызывает RequestedStatusFiles.Reset()
86 Перебор — for (const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Pair : MonitoredFiles)
88   Если (Pair.Value->FileState)
90     Перебор — for (TPair<uintptr_t, FOnSourceControlFileStatus>& OwnerDelegatePair : Pair.Value->OwnerDelegateMap)
92       Вызывает OwnerDelegatePair.Value.ExecuteIfBound(Pair.Key, nullptr)
94     Записывает в Pair.Value->LastStatusCheckTimestampSecs значение 0.0
95     Вызывает Pair.Value->FileState.Reset()
98 Записывает в NewAddedFileCount значение MonitoredFiles.Num()
99 Записывает в LastAddedFileTimeSecs значение FPlatformTime::Seconds()
100 Записывает в OldestFileStatusTimeSecs значение 0.0
```

<a id="sym-965419"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFile

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 103 · function

```
void FSourceControlFileStatusMonitor::StartMonitoringFile(uintptr_t OwnerId,const FString & AbsPathname,FOnSourceControlFileStatus OnSourceControlFileStatus)
```

AST · строки 103–132

```
105 Вызывает ensure(IsInGameThread())
108 Если (TSharedPtr<FSourceControlFileStatus> FileStatus = FindFileStatus(AbsPathname))
111   Объявляет — FOnSourceControlFileStatus& OnSourceControlFileStatusDelegate = FileStatus->OwnerDelegateMap.FindOrAdd(OwnerId);
112   Записывает в OnSourceControlFileStatusDelegate значение OnSourceControlFileStatus
115   Если (FileStatus->FileState)
117     Вызывает OnSourceControlFileStatusDelegate.ExecuteIfBound(AbsPathname, FileStatus->FileState.Get())
120 Иначе
122   Вызывает MonitoredFiles.Emplace(AbsPathname, MakeShared<FSourceControlFileStatus>(OwnerId, MoveTemp(OnSourceControlFileStatus)))
123   Записывает в LastAddedFileTimeSecs значение FPlatformTime::Seconds()
124   Операция — ++NewAddedFileCount
127 Если (!SourceControlProviderChangedDelegateHandle.IsValid())
129   Записывает в SourceControlProviderChangedDelegateHandle значение ISourceControlModule::Get().RegisterProviderChanged( FSourceControlProviderChanged::FDelegate::CreateSP(this, &FSourceControlFileStatusMonitor::OnSourceControlProviderChanged))
```

<a id="sym-965420"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 134 · function

```
void FSourceControlFileStatusMonitor::StartMonitoringFiles(uintptr_t OwnerId,const TArray<FString> & AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

AST · строки 134–140

```
136 Перебор — for (const FString& AbsPathname : AbsPathnames)
138   Вызывает StartMonitoringFile(OwnerId, AbsPathname, OnSourceControlledFileStatus)
```

<a id="sym-965421"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 142 · function

```
void FSourceControlFileStatusMonitor::StartMonitoringFiles(uintptr_t OwnerId,const TSet<FString> & AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

AST · строки 142–148

```
144 Перебор — for (const FString& AbsPathname : AbsPathnames)
146   Вызывает StartMonitoringFile(OwnerId, AbsPathname, OnSourceControlledFileStatus)
```

<a id="sym-965422"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFile

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 150 · function

```
void FSourceControlFileStatusMonitor::StopMonitoringFile(uintptr_t OwnerId,const FString & AbsPathname)
```

AST · строки 150–161

```
152 Вызывает ensure(IsInGameThread())
154 Если (TSharedPtr<FSourceControlFileStatus> FileStatus = FindFileStatus(AbsPathname))
156   Если (FileStatus->OwnerDelegateMap.Remove(OwnerId) > 0 && FileStatus->OwnerDelegateMap.IsEmpty())
158     Вызывает MonitoredFiles.Remove(AbsPathname)
```

<a id="sym-965423"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 163 · function

```
void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId,const TArray<FString> & AbsPathnames)
```

AST · строки 163–169

```
165 Перебор — for (const FString& AbsPathname : AbsPathnames)
167   Вызывает StopMonitoringFile(OwnerId, AbsPathname)
```

<a id="sym-965424"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 171 · function

```
void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId,const TSet<FString> & AbsPathnames)
```

AST · строки 171–177

```
173 Перебор — for (const FString& AbsPathname : AbsPathnames)
175   Вызывает StopMonitoringFile(OwnerId, AbsPathname)
```

<a id="sym-965425"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 179 · function

```
void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId)
```

AST · строки 179–190

```
181 Вызывает ensure(IsInGameThread())
183 Цикл — for (auto It = MonitoredFiles.CreateIterator(); It; ++It)
185   Если (It->Value->OwnerDelegateMap.Remove(OwnerId) > 0 && It->Value->OwnerDelegateMap.IsEmpty())
187     Вызывает It.RemoveCurrent()
```

<a id="sym-965426"></a>

## FSourceControlFileStatusMonitor::SetMonitoringFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 192 · function

```
void FSourceControlFileStatusMonitor::SetMonitoringFiles(uintptr_t OwnerId,TSet<FString> && AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

AST · строки 192–243

```
194 Цикл — for (auto It = MonitoredFiles.CreateIterator(); It; ++It)
196   Объявляет — const FString& MonitoredAbsPathname = It->Key;
197   Объявляет — TSharedPtr<FSourceControlFileStatus>& MonitoredFileInfo = It->Value;
198   Объявляет — FOnSourceControlFileStatus* OwnerCallbackDelegate = MonitoredFileInfo->OwnerDelegateMap.Find(OwnerId);
201   Если (AbsPathnames.Contains(MonitoredAbsPathname))
204     Если (OwnerCallbackDelegate)
207       Записывает в *OwnerCallbackDelegate значение OnSourceControlledFileStatus
209     Иначе
211       Вызывает MonitoredFileInfo->OwnerDelegateMap.Add(OwnerId, OnSourceControlledFileStatus)
214       Если (MonitoredFileInfo->FileState)
216         Вызывает OnSourceControlledFileStatus.ExecuteIfBound(MonitoredAbsPathname, MonitoredFileInfo->FileState.Get())
221     Вызывает AbsPathnames.Remove(MonitoredAbsPathname)
223   Иначе
223     Если (OwnerCallbackDelegate)
225       Если (MonitoredFileInfo->OwnerDelegateMap.Num() > 1)
228         Вызывает MonitoredFileInfo->OwnerDelegateMap.Remove(OwnerId)
230       Иначе
233         Вызывает It.RemoveCurrent()
239 Перебор — for (const FString& AbsPathname : AbsPathnames)
241   Вызывает StartMonitoringFile(OwnerId, AbsPathname, OnSourceControlledFileStatus)
```

<a id="sym-965427"></a>

## FSourceControlFileStatusMonitor::GetMonitoredFiles

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 245 · function

```
TSet<FString> FSourceControlFileStatusMonitor::GetMonitoredFiles(uintptr_t OwnerId)
```

AST · строки 245–256

```
247 Объявляет — TSet<FString> Pathnames;
248 Перебор — for (const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Pair : MonitoredFiles)
250   Если (!Pair.Value->OwnerDelegateMap.Contains(OwnerId))
252     Вызывает Pathnames.Add(Pair.Key)
255 Возвращает Pathnames
```

<a id="sym-965428"></a>

## FSourceControlFileStatusMonitor::GetStatusAge

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 258 · function

```
TOptional<FTimespan> FSourceControlFileStatusMonitor::GetStatusAge(const FString & AbsPathname) const
```

AST · строки 258–266

```
260 Объявляет — TOptional<FTimespan> Age;
261 Если (TSharedPtr<FSourceControlFileStatus> FileStatus = FindFileStatus(AbsPathname))
263   Вызывает Age.Emplace(FTimespan::FromSeconds(FileStatus->FileState ? FPlatformTime::Seconds() - FileStatus->LastStatusCheckTimestampSecs : 0.0))
265 Возвращает Age
```

<a id="sym-965429"></a>

## FSourceControlFileStatusMonitor::Tick

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 268 · function

```
bool FSourceControlFileStatusMonitor::Tick(float DeltaTime)
```

AST · строки 268–383

```
270 Вызывает ensure(IsInGameThread())
273 Если (!ISourceControlModule::Get().IsEnabled() || !ISourceControlModule::Get().GetProvider().IsAvailable() || MonitoredFiles.IsEmpty() || HasOngoingRequest())
275   Возвращает true
279 Если (SuspendMonitoringPolicy && SuspendMonitoringPolicy())
281   Возвращает true
284 Объявляет — const double NowSecs = FPlatformTime::Seconds();
287 Если (NewAddedFileCount == 0 && NowSecs - OldestFileStatusTimeSecs < RefreshPeriodPolicy.GetTotalSeconds() && LastRemainingFileTimeSecs == 0.f)
289   Возвращает true
293 Если (NewAddedFileCount == 0 && NowSecs - LastRemainingFileTimeSecs < RemainingPeriodPolicy.GetTotalSeconds() && LastRemainingFileTimeSecs != 0.f)
295   Возвращает true
299 Если (NowSecs - LastAddedFileTimeSecs < ProbationPeriodPolicy.GetTotalSeconds() && NewAddedFileCount < MaxFileNumPerRequestPolicy)
301   Возвращает true
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlFileStatusMonitor::Tick)
306 Объявляет — TArray<const TPair<FString, TSharedPtr<FSourceControlFileStatus>>*> NewFiles;
307 Вызывает NewFiles.Reserve(NewAddedFileCount)
309 Объявляет — TArray<const TPair<FString, TSharedPtr<FSourceControlFileStatus>>*> RefreshedFiles;
310 Вызывает RefreshedFiles.Reserve(MonitoredFiles.Num())
313 Перебор — for (const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Pair : MonitoredFiles)
315   Если (!Pair.Value->FileState.IsValid())
317     Вызывает NewFiles.Add(&Pair)
319   Иначе
319     Если (NowSecs - Pair.Value->LastStatusCheckTimestampSecs >= RefreshPeriodPolicy.GetTotalSeconds())
321       Вызывает RefreshedFiles.Add(&Pair)
326 Если (NewFiles.Num() < MaxFileNumPerRequestPolicy && NewFiles.Num() + RefreshedFiles.Num() > MaxFileNumPerRequestPolicy)
329   Вызывает RefreshedFiles.Sort([](const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Lhs, const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Rhs) { // Sort ascending as we are going to use Last()/Pop() later, so the oldest must be at the end. return Lhs.Value->LastStatusCheckTimestampSecs > Rhs.Value->LastStatusCheckTimestampSecs; })
336 Объявляет — uint32 NewFilesRemaining = NewFiles.Num();
337 Объявляет — uint32 RefreshedFilesRemaining = RefreshedFiles.Num();
339 Вызывает RequestedStatusFiles.Reserve(RequestedStatusFiles.Num() + NewFiles.Num() + RefreshedFiles.Num())
340 Цикл с условием — while (RequestedStatusFiles.Num() < MaxFileNumPerRequestPolicy)
342   Если (NewFiles.Num() > 0)
344     Объявляет — const FString& AbsPathname = NewFiles.Last()->Key;
345     Если (CanQuerySourceControl(AbsPathname))
347       Вызывает RequestedStatusFiles.Emplace(AbsPathname)
348       Операция — NewFilesRemaining--
350     Вызывает NewFiles.Pop(EAllowShrinking::No)
352   Иначе
352     Если (RefreshedFiles.Num())
354       Объявляет — const FString& AbsPathname = RefreshedFiles.Last()->Key;
355       Если (CanQuerySourceControl(AbsPathname))
357         Вызывает RequestedStatusFiles.Emplace(AbsPathname)
358         Операция — RefreshedFilesRemaining--
360       Вызывает RefreshedFiles.Pop(EAllowShrinking::No)
362     Иначе
364       Выходит из ближайшего цикла или switch — break;
369 Записывает в NewAddedFileCount значение NewFiles.Num()
370 Записывает в LastRemainingFileTimeSecs значение NewFilesRemaining > 0 ? FPlatformTime::Seconds() : 0.f
372 Если (RequestedStatusFiles.Num())
374   Записывает в LastSourceControlCheckSecs значение NowSecs
376   Объявляет — TSharedRef<FUpdateStatus> UpdateStatusRequest = ISourceControlOperation::Create<FUpdateStatus>();
378   Вызывает ISourceControlModule::Get().GetProvider().Execute(UpdateStatusRequest, RequestedStatusFiles, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate))
382 Возвращает true
```

<a id="sym-965430"></a>

## FSourceControlFileStatusMonitor::Tick::__anonee9619b40302

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 330 · function

```
FSourceControlFileStatusMonitor::Tick::__anonee9619b40302(const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Lhs, const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Rhs)
```

Лямбда AST · строки 330–333

```
329 Захват лямбды — []
332 Возвращает Lhs.Value->LastStatusCheckTimestampSecs > Rhs.Value->LastStatusCheckTimestampSecs
```

<a id="sym-965431"></a>

## FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate

Source/Developer/SourceControl/Private/SourceControlFileStatusMonitor.cpp, строка 385 · function

```
void FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate(const TSharedRef<ISourceControlOperation> & InOperation,ECommandResult::Type InResult)
```

AST с фрагментами · строки 385–426

```
387 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate)
389 Вызывает ensure(IsInGameThread())
391 Объявляет — const double NowSecs = FPlatformTime::Seconds();
393 Операция — ON_SCOPE_EXIT { RequestedStatusFiles.Reset()
397 Записывает в OldestFileStatusTimeSecs значение NowSecs
398 Перебор — for (const TPair<FString, TSharedPtr<FSourceControlFileStatus>>& Pair : MonitoredFiles)
400   Записывает в OldestFileStatusTimeSecs значение FMath::Min(OldestFileStatusTimeSecs, Pair.Value->LastStatusCheckTimestampSecs)
```

<a id="sym-965432"></a>

## SourceControlHelpersInternal::LogError

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 50 · function

```
void SourceControlHelpersInternal::LogError(const FText & ErrorText,bool bSilent)
```

AST · строки 50–58

```
52 Записывает в LastErrorText значение ErrorText
54 Если (!bSilent)
56   Вызывает FMessageLog("SourceControl").Error(LastErrorText)
```

<a id="sym-965433"></a>

## SourceControlHelpersInternal::VerifySourceControl

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 61 · function

```
ISourceControlProvider * SourceControlHelpersInternal::VerifySourceControl(bool bSilent)
```

AST · строки 61–85

```
63 Объявляет — ISourceControlModule& SCModule = ISourceControlModule::Get();
65 Если (!SCModule.IsEnabled())
67   Вызывает LogError(LOCTEXT("SourceControlDisabled", "Revision control is not enabled."), bSilent)
69   Возвращает nullptr
72 Объявляет — ISourceControlProvider* Provider = &SCModule.GetProvider();
74 Если (!Provider->IsAvailable())
76   Вызывает LogError(LOCTEXT("SourceControlServerUnavailable", "Revision control server is currently not available."), bSilent)
78   Возвращает nullptr
82 Записывает в LastErrorText значение FText::GetEmpty()
84 Возвращает Provider
```

<a id="sym-965434"></a>

## SourceControlHelpersInternal::ConvertFileToQualifiedPath

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 95 · function

```
FString SourceControlHelpersInternal::ConvertFileToQualifiedPath(const FString & InFile,bool bSilent,bool bAllowDirectories=false,const TCHAR * AssociatedExtension=nullptr)
```

AST · строки 95–204

```
98 Объявляет — FString SCFile;
100 Если (InFile.IsEmpty())
102   Вызывает LogError(LOCTEXT("UnspecifiedFile", "File not specified"), bSilent)
104   Возвращает SCFile
121 Записывает в SCFile значение InFile
125 Если (SCFile[SCFile.Len() - 1] == '\'')
127   Записывает в SCFile значение FPackageName::ExportTextPathToObjectPath(SCFile)
131 Если (SCFile[0] == TEXT('/') && FPackageName::IsValidLongPackageName(SCFile, /*bIncludeReadOnlyRoots*/false))
134   Объявляет — bool bPackage = true;
137   Если (!FPackageName::DoesPackageExist(SCFile, &SCFile))
140     Если (FPackageName::TryConvertLongPackageNameToFilename(SCFile, SCFile))
142       Если (bAllowDirectories && FPaths::DirectoryExists(SCFile))
145         Обновляет SCFile операцией /= с FString()
147       Иначе
147         Если (AssociatedExtension)
150           Обновляет SCFile операцией += с AssociatedExtension
152         Иначе
155           Объявляет — UPackage* Package = FindPackage(nullptr, *SCFile);
156           Обновляет SCFile операцией += с (Package && Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension())
159     Иначе
161       Записывает в bPackage значение false
165   Если (bPackage)
167     Записывает в SCFile значение FPaths::ConvertRelativePathToFull(SCFile)
169     Возвращает SCFile
178 Если (!FPaths::IsRelative(SCFile))
180   Возвращает SCFile
185 Записывает в SCFile значение FPaths::ConvertRelativePathToFull(InFile)
187 Если (FPaths::FileExists(SCFile) || (bAllowDirectories && FPaths::DirectoryExists(SCFile)))
189   Возвращает SCFile
193 Записывает в SCFile значение FPaths::ConvertRelativePathToFull(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), InFile)
195 Если (FPaths::FileExists(SCFile) || (bAllowDirectories && FPaths::DirectoryExists(SCFile)))
197   Возвращает SCFile
201 Записывает в SCFile значение FPaths::ConvertRelativePathToFull(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), InFile)
203 Возвращает SCFile
```

<a id="sym-965435"></a>

## SourceControlHelpersInternal::ConvertFilesToQualifiedPaths

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 215 · function

```
bool SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(const TArray<FString> & InFiles,TArray<FString> & OutFilePaths,bool bSilent,bool bAllowDirectories=false)
```

AST · строки 215–243

```
217 Объявляет — uint32 SkipNum = 0u;
219 Перебор — for (const FString& File : InFiles)
221   Объявляет — FString SCFile = ConvertFileToQualifiedPath(File, bSilent, bAllowDirectories);
223   Если (SCFile.IsEmpty())
225     Операция — SkipNum++
227   Иначе
229     Вызывает OutFilePaths.Add(MoveTemp(SCFile))
233 Если (SkipNum)
235   Объявляет — FFormatNamedArguments Arguments;
236   Вызывает Arguments.Add(TEXT("SkipNum"), FText::AsNumber(SkipNum))
237   Вызывает LogError(FText::Format(LOCTEXT("FilesSkipped", "During conversion to qualified file paths, {SkipNum} files were skipped!"), Arguments), bSilent)
239   Возвращает false
242 Возвращает true
```

<a id="sym-965436"></a>

## SourceControlHelpersInternal::RunQueryFileStates

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 245 · function

```
void SourceControlHelpersInternal::RunQueryFileStates(TConstArrayView<FString> InFiles,EConcurrency::Type InConcurrencyType,bool bSilent,bool bUseSourceControlStateCache,TFunction<void (FSourceControlState)> FileStateCallback)
```

AST · строки 245–304

```
248 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
249 Если (!Provider)
251   Завершает вызов без значения
254 Объявляет — TArray<FString> SCFilesToUpdate;
255 Перебор — for (const FString& File : InFiles)
258   Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(File, bSilent);
260   Если (SCFile.IsEmpty())
263     Объявляет — FFormatNamedArguments Arguments;
264     Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(File))
265     Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotResolveFilepath", "Could not resolve file path for '{InFile}'."), Arguments), bSilent)
266     Переходит к следующей итерации — continue;
268   Вызывает SCFilesToUpdate.Emplace(MoveTemp(SCFile))
271 Объявляет — auto SetStatusAndRunCallback = [](const TArray<FString>& InFilesToUpdate, const ISourceControlProvider* Provider, const TFunction<void(FSourceControlState)>& InCallbackFn) { TArray<FSourceControlStateRef> SCStates; const_cast<ISourceControlProvider*>(Provider)->GetState(InFilesToUpdate, SCStates, EStateCacheUsage::Use); for (const FSourceControlStatePtr SCState : SCStates) { FSourceControlState State; State.SetFromStatus(SCState); InCallbackFn(State); } };
284 Если (!bUseSourceControlStateCache)
288   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
289   Вызывает UpdateStatusOperation->SetUpdateModifiedState(true)
291   Вызывает ISourceControlModule::Get().GetProvider().Execute( UpdateStatusOperation, SCFilesToUpdate, InConcurrencyType, FSourceControlOperationComplete::CreateLambda([FileStateCallback, Provider, SCFilesToUpdate, SetStatusAndRunCallback](const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult) { SetStatusAndRunCallback(SCFilesToUpdate, Provider, FileStateCallback); }))
300 Иначе
302   Вызывает SetStatusAndRunCallback(SCFilesToUpdate, Provider, FileStateCallback)
```

<a id="sym-965437"></a>

## SourceControlHelpersInternal::RunQueryFileStates::__anon15b9913b0102

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 272 · function

```
SourceControlHelpersInternal::RunQueryFileStates::__anon15b9913b0102(const TArray<FString>& InFilesToUpdate, const ISourceControlProvider* Provider, const TFunction<void(FSourceControlState)>& InCallbackFn)
```

Лямбда AST · строки 272–282

```
271 Захват лямбды — []
273 Объявляет — TArray<FSourceControlStateRef> SCStates;
274 Вызывает const_cast<ISourceControlProvider*>(Provider)->GetState(InFilesToUpdate, SCStates, EStateCacheUsage::Use)
276 Перебор — for (const FSourceControlStatePtr SCState : SCStates)
278   Объявляет — FSourceControlState State;
279   Вызывает State.SetFromStatus(SCState)
280   Вызывает InCallbackFn(State)
```

<a id="sym-965438"></a>

## SourceControlHelpersInternal::RunQueryFileStates::__anon15b9913b0202

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 296 · function

```
SourceControlHelpersInternal::RunQueryFileStates::__anon15b9913b0202(const FSourceControlOperationRef& InOperation, ECommandResult::Type InResult)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [FileStateCallback, Provider, SCFilesToUpdate, SetStatusAndRunCallback]
297 Вызывает SetStatusAndRunCallback(SCFilesToUpdate, Provider, FileStateCallback)
```

<a id="sym-965439"></a>

## USourceControlHelpers::CurrentProvider

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 309 · function

```
FString USourceControlHelpers::CurrentProvider()
```

AST · строки 309–315

```
312 Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
314 Возвращает Provider.GetName().ToString()
```

<a id="sym-965440"></a>

## USourceControlHelpers::IsEnabled

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 318 · function

```
bool USourceControlHelpers::IsEnabled()
```

AST · строки 318–321

```
320 Возвращает ISourceControlModule::Get().IsEnabled()
```

<a id="sym-965441"></a>

## USourceControlHelpers::IsAvailable

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 324 · function

```
bool USourceControlHelpers::IsAvailable()
```

AST · строки 324–329

```
326 Объявляет — ISourceControlModule& SCModule = ISourceControlModule::Get();
328 Возвращает SCModule.IsEnabled() && SCModule.GetProvider().IsAvailable()
```

<a id="sym-965442"></a>

## USourceControlHelpers::LastErrorMsg

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 332 · function

```
FText USourceControlHelpers::LastErrorMsg()
```

AST · строки 332–335

```
334 Возвращает SourceControlHelpersInternal::LastErrorText
```

<a id="sym-965443"></a>

## USourceControlHelpers::SyncFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 338 · function

```
bool USourceControlHelpers::SyncFile(const FString & InFile,bool bSilent)
```

AST · строки 338–369

```
341 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent, /*bAllowDirectories*/true);
343 Если (SCFile.IsEmpty())
345   Возвращает false
349 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
351 Если (!Provider)
353   Возвращает false
356 Если (Provider->Execute(ISourceControlOperation::Create<FSync>(), SCFile) == ECommandResult::Succeeded)
358   Возвращает true
363 Объявляет — FFormatNamedArguments Arguments;
364 Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
365 Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
367 Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("SyncFailed", "Failed to sync file '{InFile}' ({SCFile})."), Arguments), bSilent)
368 Возвращает false
```

<a id="sym-965444"></a>

## USourceControlHelpers::SyncFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 372 · function

```
bool USourceControlHelpers::SyncFiles(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 372–397

```
375 Если (InFiles.IsEmpty())
377   Возвращает true
380 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
382 Если (!Provider)
384   Возвращает false
387 Объявляет — TArray<FString> FilePaths;
390 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, FilePaths, bSilent, /*bAllowDirectories*/true);
394 Объявляет — ECommandResult::Type Result = Provider->Execute(ISourceControlOperation::Create<FSync>(), FilePaths);
396 Возвращает !bFilesSkipped && (Result == ECommandResult::Succeeded)
```

<a id="sym-965445"></a>

## LogCheckoutFailure

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 399 · function

```
void LogCheckoutFailure(const FString & InFile,const FString & SCFile,FSourceControlStatePtr SCState,bool bCheckoutFailed,bool bSilent)
```

AST · строки 399–428

```
401 Объявляет — FString SimultaneousCheckoutUser;
402 Объявляет — FFormatNamedArguments Arguments;
403 Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
404 Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
406 Если (bCheckoutFailed)
408   Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CheckoutFailed", "Failed to check out file '{InFile}' ({SCFile})."), Arguments), bSilent)
410 Иначе
410   Если (!SCState->IsSourceControlled())
412     Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("NotSourceControlled", "Could not check out the file '{InFile}' because it is not under revision control ({SCFile})."), Arguments), bSilent)
414   Иначе
414     Если (!SCState->IsCurrent())
416       Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("NotAtHeadRevision", "File '{InFile}' is not at head revision ({SCFile})."), Arguments), bSilent)
418     Иначе
418       Если (SCState->IsCheckedOutOther(&(SimultaneousCheckoutUser)))
420         Вызывает Arguments.Add(TEXT("SimultaneousCheckoutUser"), FText::FromString(SimultaneousCheckoutUser))
421         Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("SimultaneousCheckout", "File '{InFile}' is checked out by another ({SimultaneousCheckoutUser}) ({SCFile})."), Arguments), bSilent)
423       Иначе
426         Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDetermineState", "Could not determine revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
```

<a id="sym-965446"></a>

## USourceControlHelpers::CheckOutFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 430 · function

```
bool USourceControlHelpers::CheckOutFile(const FString & InFile,bool bSilent)
```

AST · строки 430–477

```
433 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
435 Если (SCFile.IsEmpty())
437   Возвращает false
441 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
443 Если (!Provider)
445   Возвращает false
448 Объявляет — FSourceControlStatePtr SCState = Provider->GetState(SCFile, EStateCacheUsage::ForceUpdate);
450 Если (!SCState.IsValid())
452   Вызывает LogCheckoutFailure(InFile, SCFile, SCState, false, bSilent)
453   Возвращает false
456 Если (SCState->IsCheckedOut() || SCState->IsAdded())
459   Возвращает true
462 Объявляет — bool bCheckOutFailed = false;
464 Если (SCState->CanCheckout())
466   Если (Provider->Execute(ISourceControlOperation::Create<FCheckOut>(), SCFile) == ECommandResult::Succeeded)
468     Возвращает true
471   Записывает в bCheckOutFailed значение true
474 Вызывает LogCheckoutFailure(InFile, SCFile, SCState, bCheckOutFailed, bSilent)
476 Возвращает false
```

<a id="sym-965447"></a>

## USourceControlHelpers::CheckOutFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 479 · function

```
bool USourceControlHelpers::CheckOutFiles(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 479–534

```
482 Если (InFiles.IsEmpty())
484   Возвращает true
489 Объявляет — TArray<FString> SCFiles;
490 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, SCFiles, bSilent);
491 Объявляет — const int32 NumFiles = SCFiles.Num();
494 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
495 Если (!Provider)
498   Возвращает false
501 Объявляет — TArray<FSourceControlStateRef> SCStates;
502 Вызывает Provider->GetState(SCFiles, SCStates, EStateCacheUsage::ForceUpdate)
504 Объявляет — TArray<FString> SCFilesToCheckout;
505 Объявляет — bool bCannotCheckoutAtLeastOneFile = false;
506 Цикл — for (int32 Index = 0; Index < NumFiles; ++Index)
508   Объявляет — FString SCFile = SCFiles[Index];
509   Объявляет — FSourceControlStateRef SCState = SCStates[Index];
513   Если (!SCState->IsCheckedOut() && !SCState->IsAdded())
515     Если (SCState->CanCheckout())
517       Вызывает SCFilesToCheckout.Add(SCFile)
519     Иначе
521       Записывает в bCannotCheckoutAtLeastOneFile значение true
522       Вызывает LogCheckoutFailure(InFiles[Index], SCFile, SCState, false, bSilent)
527 Объявляет — bool bSuccess = !bFilesSkipped && !bCannotCheckoutAtLeastOneFile;
528 Если (bSuccess && SCFilesToCheckout.Num())
530   Записывает в bSuccess значение Provider->Execute(ISourceControlOperation::Create<FCheckOut>(), SCFilesToCheckout) == ECommandResult::Succeeded
533 Возвращает bSuccess
```

<a id="sym-965448"></a>

## USourceControlHelpers::CheckOutOrAddFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 537 · function

```
bool USourceControlHelpers::CheckOutOrAddFile(const FString & InFile,bool bSilent)
```

AST · строки 537–630

```
540 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
542 Если (SCFile.IsEmpty())
544   Возвращает false
548 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
550 Если (!Provider)
552   Возвращает false
555 Объявляет — FSourceControlStatePtr SCState = Provider->GetState(SCFile, EStateCacheUsage::ForceUpdate);
557 Если (!SCState.IsValid())
560   Объявляет — FFormatNamedArguments Arguments;
561   Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
562   Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
563   Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDetermineState", "Could not determine revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
565   Возвращает false
568 Если (SCState->IsCheckedOut() || SCState->IsAdded())
571   Возвращает true
575 Объявляет — TArray<FString> FilesToBeCheckedOut;
576 Вызывает FilesToBeCheckedOut.Add(SCFile)
578 Если (SCState->CanCheckout())
580   Если (Provider->Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToBeCheckedOut) != ECommandResult::Succeeded)
582     Объявляет — FFormatNamedArguments Arguments;
583     Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
584     Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
585     Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CheckoutFailed", "Failed to check out file '{InFile}' ({SCFile})."), Arguments), bSilent)
587     Возвращает false
590   Возвращает true
593 Объявляет — bool bAddFail = false;
595 Если (!SCState->IsSourceControlled())
597   Если (Provider->Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToBeCheckedOut) == ECommandResult::Succeeded)
599     Возвращает true
602   Записывает в bAddFail значение true
602   Операция — ;
605 Объявляет — FString SimultaneousCheckoutUser;
606 Объявляет — FFormatNamedArguments Arguments;
607 Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
608 Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
610 Если (bAddFail)
612   Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("AddFailed", "Failed to add file '{InFile}' to revision control ({SCFile})."), Arguments), bSilent)
614 Иначе
614   Если (!SCState->IsCurrent())
616     Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("NotAtHeadRevision", "File '{InFile}' is not at head revision ({SCFile})."), Arguments), bSilent)
618   Иначе
618     Если (SCState->IsCheckedOutOther(&(SimultaneousCheckoutUser)))
620       Вызывает Arguments.Add(TEXT("SimultaneousCheckoutUser"), FText::FromString(SimultaneousCheckoutUser))
621       Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("SimultaneousCheckout", "File '{InFile}' is checked out by another ({SimultaneousCheckoutUser}) ({SCFile})."), Arguments), bSilent)
623     Иначе
626       Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDetermineState", "Could not determine revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
629 Возвращает false
```

<a id="sym-965449"></a>

## USourceControlHelpers::CheckOutOrAddFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 632 · function

```
bool USourceControlHelpers::CheckOutOrAddFiles(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 632–707

```
635 Если (InFiles.IsEmpty())
637   Возвращает true
642 Объявляет — TArray<FString> SCFiles;
643 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, SCFiles, bSilent);
644 Объявляет — const int32 NumFiles = SCFiles.Num();
647 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
648 Если (!Provider)
651   Возвращает false
654 Объявляет — TArray<FSourceControlStateRef> SCStates;
655 Вызывает Provider->GetState(SCFiles, SCStates, EStateCacheUsage::ForceUpdate)
657 Объявляет — TArray<FString> SCFilesToAdd;
658 Объявляет — TArray<FString> SCFilesToCheckout;
659 Объявляет — bool bCannotAddAtLeastOneFile = false;
660 Объявляет — bool bCannotCheckoutAtLeastOneFile = false;
661 Цикл — for (int32 Index = 0; Index < NumFiles; ++Index)
663   Объявляет — FString SCFile = SCFiles[Index];
664   Объявляет — FSourceControlStateRef SCState = SCStates[Index];
668   Если (!SCState->IsCheckedOut() && !SCState->IsAdded())
670     Если (!SCState->IsSourceControlled())
672       Если (SCState->CanAdd())
674         Вызывает SCFilesToAdd.Add(SCFile)
676       Иначе
678         Записывает в bCannotAddAtLeastOneFile значение true
681     Иначе
683       Если (SCState->CanCheckout())
685         Вызывает SCFilesToCheckout.Add(SCFile)
687       Иначе
689         Записывает в bCannotCheckoutAtLeastOneFile значение true
695 Объявляет — bool bSuccess = !bFilesSkipped && !bCannotCheckoutAtLeastOneFile && !bCannotAddAtLeastOneFile;
696 Если (SCFilesToAdd.Num())
698   Обновляет bSuccess операцией &= с Provider->Execute(ISourceControlOperation::Create<FMarkForAdd>(), SCFilesToAdd) == ECommandResult::Succeeded
701 Если (SCFilesToCheckout.Num())
703   Обновляет bSuccess операцией &= с Provider->Execute(ISourceControlOperation::Create<FCheckOut>(), SCFilesToCheckout) == ECommandResult::Succeeded
706 Возвращает bSuccess
```

<a id="sym-965450"></a>

## USourceControlHelpers::MarkFileForAdd

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 709 · function

```
bool USourceControlHelpers::MarkFileForAdd(const FString & InFile,bool bSilent)
```

AST · строки 709–756

```
712 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
714 Если (SCFile.IsEmpty())
716   Возвращает false
720 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
722 Если (!Provider)
724   Возвращает false
728 Объявляет — FSourceControlStatePtr SCState = Provider->GetState(SCFile, EStateCacheUsage::Use);
730 Если (!SCState.IsValid())
733   Объявляет — FFormatNamedArguments Arguments;
734   Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
735   Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
736   Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDetermineState", "Could not determine revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
738   Возвращает false
742 Если (SCState->IsUnknown() || (!SCState->IsSourceControlled() && !SCState->IsAdded()))
744   Если (Provider->Execute(ISourceControlOperation::Create<FMarkForAdd>(), SCFile) != ECommandResult::Succeeded)
746     Объявляет — FFormatNamedArguments Arguments;
747     Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
748     Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
749     Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("MarkForAddFailed", "Failed to add file '{InFile}' to revision control ({SCFile})."), Arguments), bSilent)
751     Возвращает false
755 Возвращает true
```

<a id="sym-965451"></a>

## USourceControlHelpers::MarkFilesForAdd

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 759 · function

```
bool USourceControlHelpers::MarkFilesForAdd(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 759–784

```
762 Если (InFiles.IsEmpty())
764   Возвращает true
767 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
769 Если (!Provider)
771   Возвращает false
774 Объявляет — TArray<FString> FilePaths;
777 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, FilePaths, bSilent);
781 Объявляет — ECommandResult::Type Result = Provider->Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilePaths);
783 Возвращает !bFilesSkipped && (Result == ECommandResult::Succeeded)
```

<a id="sym-965452"></a>

## USourceControlHelpers::MarkFileForDelete

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 787 · function

```
bool USourceControlHelpers::MarkFileForDelete(const FString & InFile,bool bSilent)
```

AST · строки 787–865

```
790 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
792 Если (SCFile.IsEmpty())
794   Возвращает false
798 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
800 Если (!Provider)
804   Возвращает false
807 Объявляет — FSourceControlStatePtr SCState = Provider->GetState(SCFile, EStateCacheUsage::ForceUpdate);
809 Если (!SCState.IsValid())
812   Объявляет — FFormatNamedArguments Arguments;
813   Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
814   Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
815   Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDetermineState", "Could not determine revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
817   Возвращает false
820 Если (SCState->IsSourceControlled())
822   Объявляет — bool bAdded = SCState->IsAdded();
824   Если (bAdded || SCState->IsCheckedOut())
826     Если (Provider->Execute(ISourceControlOperation::Create<FRevert>(), SCFile) != ECommandResult::Succeeded)
828       Объявляет — FFormatNamedArguments Arguments;
829       Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
830       Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
831       Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotRevert", "Could not revert revision control state of file '{InFile}' ({SCFile})."), Arguments), bSilent)
833       Возвращает false
837   Если (!bAdded)
840     Если (Provider->Execute(ISourceControlOperation::Create<FDelete>(), SCFile) != ECommandResult::Succeeded)
842       Объявляет — FFormatNamedArguments Arguments;
843       Вызывает Arguments.Add(TEXT("InFile"), FText::FromString(InFile))
844       Вызывает Arguments.Add(TEXT("SCFile"), FText::FromString(SCFile))
845       Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotDelete", "Could not delete file '{InFile}' from revision control ({SCFile})."), Arguments), bSilent)
847       Возвращает false
853 Объявляет — IFileManager& FileManager = IFileManager::Get();
855 Если (FileManager.FileExists(*SCFile))
859   Возвращает FileManager.Delete(*SCFile, false, true)
861 Иначе
863   Возвращает true
```

<a id="sym-965453"></a>

## USourceControlHelpers::MarkFilesForDelete

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 868 · function

```
bool USourceControlHelpers::MarkFilesForDelete(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 868–950

```
871 Если (InFiles.IsEmpty())
873   Возвращает true
878 Объявляет — TArray<FString> SCFiles;
879 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, SCFiles, bSilent);
880 Объявляет — const int32 NumFiles = SCFiles.Num();
883 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
884 Если (!Provider)
888   Возвращает false
891 Объявляет — TArray<FSourceControlStateRef> SCStates;
892 Вызывает Provider->GetState(SCFiles, SCStates, EStateCacheUsage::ForceUpdate)
894 Объявляет — TArray<FString> SCFilesToRevert;
895 Объявляет — TArray<FString> SCFilesToMarkForDelete;
896 Объявляет — bool bCannotDeleteAtLeastOneFile = false;
897 Цикл — for (int32 Index = 0; Index < NumFiles; ++Index)
899   Объявляет — FString SCFile = SCFiles[Index];
900   Объявляет — FSourceControlStateRef SCState = SCStates[Index];
904   Если (SCState->IsSourceControlled())
906     Объявляет — bool bAdded = SCState->IsAdded();
907     Если (bAdded || SCState->IsCheckedOut())
909       Вызывает SCFilesToRevert.Add(SCFile)
912     Если (!bAdded)
914       Если (SCState->CanDelete())
916         Вызывает SCFilesToMarkForDelete.Add(SCFile)
918       Иначе
920         Записывает в bCannotDeleteAtLeastOneFile значение true
926 Объявляет — bool bSuccess = !bFilesSkipped && !bCannotDeleteAtLeastOneFile;
927 Если (SCFilesToRevert.Num())
929   Обновляет bSuccess операцией &= с Provider->Execute(ISourceControlOperation::Create<FRevert>(), SCFilesToRevert) == ECommandResult::Succeeded
932 Если (SCFilesToMarkForDelete.Num())
934   Обновляет bSuccess операцией &= с Provider->Execute(ISourceControlOperation::Create<FDelete>(), SCFilesToMarkForDelete) == ECommandResult::Succeeded
938 Объявляет — IFileManager& FileManager = IFileManager::Get();
939 Перебор — for (FString SCFile : SCFiles)
941   Если (FileManager.FileExists(*SCFile))
945     Обновляет bSuccess операцией &= с FileManager.Delete(*SCFile, false, true)
949 Возвращает bSuccess
```

<a id="sym-965454"></a>

## USourceControlHelpers::RevertFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 953 · function

```
bool USourceControlHelpers::RevertFile(const FString & InFile,bool bSilent)
```

AST · строки 953–975

```
956 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
958 Если (SCFile.IsEmpty())
960   Возвращает false
964 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
966 Если (!Provider)
968   Возвращает false
972 Объявляет — ECommandResult::Type Result = Provider->Execute(ISourceControlOperation::Create<FRevert>(), SCFile);
974 Возвращает Result == ECommandResult::Succeeded
```

<a id="sym-965455"></a>

## USourceControlHelpers::ApplyOperationAndReloadPackages

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 978 · function

```
bool USourceControlHelpers::ApplyOperationAndReloadPackages(const TArray<FString> & InFilenames,const TFunctionRef<bool (const TArray<FString> &)> & InOperation,bool bReloadWorld,bool bInteractive)
```

AST · строки 978–1347

```
980 Объявляет — const double TimeStarted = FPlatformTime::Seconds();
982 Объявляет — double TimeTakenFlush = 0;
983 Объявляет — double TimeTakenReload = 0;
984 Объявляет — double TimeTakenOperation = 0;
985 Объявляет — double TimeTakenUnload = 0;
987 Объявляет — TArray<FString> PackageNames;
988 Объявляет — TArray<FString> PackageFilenames;
989 Объявляет — TArray<FString> FilteredPackages;
990 Объявляет — TArray<FString> NotFoundPackages;
991 Объявляет — TArray<UPackage*> UnlinkPackages;
998 Объявляет — TMap<FString, FString> MapPackageNamesToFilenames;
1000 Объявляет — bool bSuccess = false;
1003 Перебор — for (const FString& Filename : InFilenames)
1005   Объявляет — FString Result;
1007   Если (FPackageName::TryConvertFilenameToLongPackageName(Filename, Result))
1009     Объявляет — FString Extension = FPaths::GetExtension(Filename);
1010     Если (Extension == TEXT("umap"))
1012       Вызывает MapPackageNamesToFilenames.Add(Result, Filename)
1015     Вызывает PackageNames.Add(MoveTemp(Result))
1017   Иначе
1019     Вызывает PackageNames.Add(Filename)
1025 Объявляет — TSet<UPackage*> UniqueLoadedPackages;
1026 Вызывает PackageNames.RemoveAll([&FilteredPackages, &UniqueLoadedPackages, &NotFoundPackages, &UnlinkPackages, bReloadWorld](const FString& PackageName) -> bool { UPackage* Package = FindPackage(NULL, *PackageName); if (Package != nullptr) { if (UWorld* World = UWorld::FindWorldInPackage(Package)) { if (!bReloadWorld) { FilteredPackages.Emplace(PackageName); return true; // remove the package } } else if (UObject* Asset = Package->FindAssetInPackage()) { if (Asset->IsPackageExternal()) { const bool bIsAssetPartOfWorld = Asset->GetWorld() && Asset->GetWorld()->GetPackage(); // In case this is an explicit world object/actor reload or just an external object unload/detach it if (bReloadWorld || !bIsAssetPartOfWorld) { // detach linker on the object UnlinkPackages.Emplace(Package); // track its world for reloading - not the object package itself if (bIsAssetPartOfWorld) { UniqueLoadedPackages.Add(Asset->GetWorld()->GetPackage()); } return false; } else { FilteredPackages.Emplace(PackageName); return true; // remove the package } } } UniqueLoadedPackages.Add(Package); } else { NotFoundPackages.Add(PackageName); } return false; // do not remove the package })
1077 Если (!FilteredPackages.IsEmpty())
1079   Объявляет — TStringBuilder<2048> Builder;
1080   Вызывает Builder.Join(FilteredPackages, TEXT(", "))
1081   Объявляет — const FString Packages = *Builder;
1083   Вызывает UE_LOGF(LogSourceControl, Warning, "This operation could not complete on the following map or external packages, please unload them before retrying : %ls", *Packages)
1084   Возвращает false
1088 Если (!NotFoundPackages.IsEmpty() && bReloadWorld)
1090   Объявляет — const FString& ExternalActorsFolderName = FPackagePath::GetExternalActorsFolderName();
1091   Объявляет — const FString& ExternalObjectsFolderName = FPackagePath::GetExternalObjectsFolderName();
1093   Объявляет — TArray<FString> ExternalFolderNames;
1094   Вызывает ExternalFolderNames.Add(ExternalActorsFolderName)
1095   Вызывает ExternalFolderNames.Add(ExternalObjectsFolderName)
1098   Объявляет — TSet<FString> NotFoundExternalPaths;
1099   Перебор — for (const FString& ExternalFolderName : ExternalFolderNames)
1101     Перебор — for (const FString& PackageName : NotFoundPackages)
1103       Объявляет — int32 Index = PackageName.Find(ExternalFolderName);
1104       Если (Index != INDEX_NONE)
1109         Обновляет Index операцией += с ExternalFolderName.Len()
1110         Обновляет Index операцией += с 1
1112         Записывает в Index значение PackageName.Find("/", ESearchCase::IgnoreCase, ESearchDir::FromStart, Index)
1113         Если (Index != INDEX_NONE)
1115           Вызывает NotFoundExternalPaths.Add(PackageName.Left(Index))
1122   Цикл — for (TObjectIterator<ULevel> LevelIt; LevelIt; ++LevelIt)
1124     Объявляет — ULevel* Level = (*LevelIt);
1125     Если (Level->IsUsingExternalActors())
1127       Объявляет — const FString& ExternalActorPath = ULevel::GetExternalActorsPath(Level->GetPackage());
1128       Если (NotFoundExternalPaths.Contains(ExternalActorPath))
1130         Вызывает UniqueLoadedPackages.Add(Level->GetWorld()->GetPackage())
1133     Если (Level->IsUsingExternalObjects())
1135       Объявляет — const TArray<FString> ExternalObjectPaths = ULevel::GetExternalObjectsPaths(Level->GetPackage()->GetName());
1136       Перебор — for (const FString& ExternalObjectPath : ExternalObjectPaths)
1138         Если (NotFoundExternalPaths.Contains(ExternalObjectPath))
1140           Вызывает UniqueLoadedPackages.Add(Level->GetWorld()->GetPackage())
1148 Объявляет — TArray<UPackage*> LoadedPackages = UniqueLoadedPackages.Array();
1151 Вызывает UnlinkPackages.Append(LoadedPackages)
1152 Если (UnlinkPackages.Num() > 0)
1154   Объявляет — const double TimeStartedFlush = FPlatformTime::Seconds();
1156   Объявляет — TArray<UObject*> LoadedObjects;
1157   Объявляет — TArray<int32> PendingPackageRequestIds;
1158   Вызывает LoadedObjects.Reserve(UnlinkPackages.Num())
1159   Вызывает PendingPackageRequestIds.Reserve(UnlinkPackages.Num())
1160   Перебор — for (UPackage* Package : UnlinkPackages)
1162     Вызывает LoadedObjects.Emplace(Package)
1164     Если (!Package->IsFullyLoaded())
1166       Вызывает PendingPackageRequestIds.Emplace(LoadPackageAsync(Package->GetName()))
1170   Вызывает FlushAsyncLoading(PendingPackageRequestIds)
1171   Вызывает ResetLoaders(LoadedObjects)
1173   Записывает в TimeTakenFlush значение FPlatformTime::Seconds() - TimeStartedFlush
1176 Цикл — for (int32 PackageIndex = 0; PackageIndex < PackageNames.Num(); PackageIndex++)
1178   Если (MapPackageNamesToFilenames.Contains(PackageNames[PackageIndex]))
1180     Вызывает PackageFilenames.Add(MapPackageNamesToFilenames[PackageNames[PackageIndex]])
1182   Иначе
1184     Вызывает PackageFilenames.Add(PackageFilename(PackageNames[PackageIndex]))
1190 Объявляет — const double TimeStartedOperation = FPlatformTime::Seconds();
1192 Записывает в bSuccess значение InOperation(PackageFilenames)
1194 Записывает в TimeTakenOperation значение FPlatformTime::Seconds() - TimeStartedOperation
1198 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1199 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsMissingOnDisk;
1200 Вызывает LoadedPackages.RemoveAll([&](UPackage* InPackage) -> bool { const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension); if (!FPaths::FileExists(PackageFilename)) { TArray<FAssetData> Assets; AssetRegistryModule.Get().GetAssetsByPackageName(*InPackage->GetName(), Assets); for (const FAssetData& Asset : Assets) { if (UObject* ObjectToDelete = Asset.FastGetAsset()) { ObjectsMissingOnDisk.Add(ObjectToDelete); } } return true; // remove package } return false; // keep package })
1222 Если (LoadedPackages.Num() > 0)
1224   Объявляет — const double TimeStartedReload = FPlatformTime::Seconds();
1226   Объявляет — FBookmarkScoped BookmarkScoped;
1227   Объявляет — FScopedSlowTask SlowTaskScoped(1.f, NSLOCTEXT("SourceControl", "Reload", "Reloading..."));
1228   Вызывает SlowTaskScoped.MakeDialog()
1229   Вызывает SlowTaskScoped.EnterProgressFrame(1.f)
1230   Вызывает SlowTaskScoped.ForceRefresh()
1233   Объявляет — TArray<UPackage*> LoadedWorldPackages;
1234   Объявляет — TArray<UPackage*> LoadedNonWorldPackages;
1235   Вызывает LoadedWorldPackages.Reserve(LoadedPackages.Num())
1236   Вызывает LoadedNonWorldPackages.Reserve(LoadedPackages.Num())
1238   Перебор — for (UPackage* Package : LoadedPackages)
1240     Если (UWorld::FindWorldInPackage(Package))
1242       Вызывает LoadedWorldPackages.Add(Package)
1244     Иначе
1246       Вызывает LoadedNonWorldPackages.Add(Package)
1251   Если (LoadedNonWorldPackages.Num() > 0)
1253     Объявляет — FText OutReloadErrorMsg;
1254     Вызывает UPackageTools::ReloadPackages(LoadedNonWorldPackages, OutReloadErrorMsg, bInteractive ? EReloadPackagesInteractionMode::Interactive : EReloadPackagesInteractionMode::AssumePositive)
1255     Если (!OutReloadErrorMsg.IsEmpty())
1257       Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *OutReloadErrorMsg.ToString())
1262   Если (LoadedWorldPackages.Num() > 0)
1264     Объявляет — FText OutReloadErrorMsg;
1265     Вызывает UPackageTools::ReloadPackages(LoadedWorldPackages, OutReloadErrorMsg, bInteractive ? EReloadPackagesInteractionMode::Interactive : EReloadPackagesInteractionMode::AssumePositive)
1266     Если (!OutReloadErrorMsg.IsEmpty())
1268       Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *OutReloadErrorMsg.ToString())
1272   Записывает в TimeTakenReload значение FPlatformTime::Seconds() - TimeStartedReload
1276 Объявляет — TArray<UObject*> ObjectsToDelete;
1277 Если (ObjectsMissingOnDisk.Num() > 0)
1279   Перебор — for (TWeakObjectPtr<UObject> Object : ObjectsMissingOnDisk)
1281     Если (UObject* ObjectToDelete = Object.Get())
1283       Вызывает ObjectsToDelete.Add(ObjectToDelete)
1289 Если (ObjectsToDelete.Num() > 0)
1291   Объявляет — const double TimeStartedUnload = FPlatformTime::Seconds();
1293   Если (ObjectTools::DeleteObjectsUnchecked(ObjectsToDelete) != ObjectsToDelete.Num())
1295     Вызывает UE_LOGF(LogSourceControl, Warning, "Failed to unload some assets.")
1298   Записывает в TimeTakenUnload значение FPlatformTime::Seconds() - TimeStartedUnload
1303 Вызывает ISourceControlModule::Get().GetProvider().Execute(ISourceControlOperation::Create<FUpdateStatus>(), PackageFilenames, EConcurrency::Asynchronous)
1306 Объявляет — const double TimeTaken = FPlatformTime::Seconds() - TimeStarted;
1307 Если (TimeTaken > 1.f)
1309   Объявляет — TStringBuilder<512> TimingMessage;
1310   Вызывает TimingMessage.Appendf(TEXT("ApplyOperationAndReloadPackages on %d file(s) took %.3fs"), InFilenames.Num(), TimeTaken)
1311   Если (TimeTakenOperation > 0)
1313     Вызывает TimingMessage.Appendf(TEXT(" - operation: %.3fs"), TimeTakenOperation)
1315   Если (TimeTakenReload > 0)
1317     Вызывает TimingMessage.Appendf(TEXT(" - reload: %.3fs"), TimeTakenReload)
1319   Если (TimeTakenFlush > 0)
1321     Вызывает TimingMessage.Appendf(TEXT(" - flush: %.3fs"), TimeTakenFlush)
1323   Если (TimeTakenUnload > 0)
1325     Вызывает TimingMessage.Appendf(TEXT(" - unload: %.3fs"), TimeTakenUnload)
1327   Если (bReloadWorld)
1329     Вызывает TimingMessage.Appendf(TEXT(" - ReloadWorld"))
1331   Вызывает UE_LOGF(LogSourceControl, Log, "%ls", *TimingMessage)
1333   Если (FEngineAnalytics::IsAvailable())
1335     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1336     Вызывает Attributes.Emplace(TEXT("Duration.Seconds"), TimeTaken)
1337     Вызывает Attributes.Emplace(TEXT("Duration.Seconds.Operation"), TimeTakenOperation)
1338     Вызывает Attributes.Emplace(TEXT("Duration.Seconds.Reload"), TimeTakenReload)
1339     Вызывает Attributes.Emplace(TEXT("Duration.Seconds.Flush"), TimeTakenFlush)
1340     Вызывает Attributes.Emplace(TEXT("Duration.Seconds.Unload"), TimeTakenUnload)
1342     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.SourceControl.ApplyOperationAndReloadPackages"), Attributes)
1346 Возвращает bSuccess
```

<a id="sym-965456"></a>

## USourceControlHelpers::ApplyOperationAndReloadPackages::__anon15b9913b0302

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1027 · function

```
bool USourceControlHelpers::ApplyOperationAndReloadPackages::__anon15b9913b0302(const FString& PackageName)
```

Лямбда AST · строки 1027–1075

```
1026 Захват лямбды — [&FilteredPackages, &UniqueLoadedPackages, &NotFoundPackages, &UnlinkPackages, bReloadWorld]
1028 Объявляет — UPackage* Package = FindPackage(NULL, *PackageName);
1030 Если (Package != nullptr)
1032   Если (UWorld* World = UWorld::FindWorldInPackage(Package))
1034     Если (!bReloadWorld)
1036       Вызывает FilteredPackages.Emplace(PackageName)
1037       Возвращает true
1040   Иначе
1040     Если (UObject* Asset = Package->FindAssetInPackage())
1042       Если (Asset->IsPackageExternal())
1044         Объявляет — const bool bIsAssetPartOfWorld = Asset->GetWorld() && Asset->GetWorld()->GetPackage();
1046         Если (bReloadWorld || !bIsAssetPartOfWorld)
1049           Вызывает UnlinkPackages.Emplace(Package)
1052           Если (bIsAssetPartOfWorld)
1054             Вызывает UniqueLoadedPackages.Add(Asset->GetWorld()->GetPackage())
1057           Возвращает false
1059         Иначе
1061           Вызывает FilteredPackages.Emplace(PackageName)
1062           Возвращает true
1067   Вызывает UniqueLoadedPackages.Add(Package)
1069 Иначе
1071   Вызывает NotFoundPackages.Add(PackageName)
1074 Возвращает false
```

<a id="sym-965457"></a>

## USourceControlHelpers::ApplyOperationAndReloadPackages::__anon15b9913b0402

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1201 · function

```
bool USourceControlHelpers::ApplyOperationAndReloadPackages::__anon15b9913b0402(UPackage* InPackage)
```

Лямбда AST · строки 1201–1219

```
1200 Захват лямбды — [&]
1202 Объявляет — const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1203 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension);
1204 Если (!FPaths::FileExists(PackageFilename))
1206   Объявляет — TArray<FAssetData> Assets;
1207   Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(*InPackage->GetName(), Assets)
1209   Перебор — for (const FAssetData& Asset : Assets)
1211     Если (UObject* ObjectToDelete = Asset.FastGetAsset())
1213       Вызывает ObjectsMissingOnDisk.Add(ObjectToDelete)
1216   Возвращает true
1218 Возвращает false
```

<a id="sym-965458"></a>

## USourceControlHelpers::GetSourceControlLocations

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1349 · function

```
TArray<FString> USourceControlHelpers::GetSourceControlLocations(const bool bContentOnly)
```

AST · строки 1349–1386

```
1351 Объявляет — TArray<FString> SourceControlLocations;
1353 Объявляет — TArray<FSourceControlProjectInfo> CustomProjects = ISourceControlModule::Get().GetCustomProjects();
1354 Если (CustomProjects.IsEmpty())
1356   Объявляет — TArray<FString> RootPaths;
1357   Вызывает FPackageName::QueryRootContentPaths(RootPaths)
1358   Перебор — for (const FString& RootPath : RootPaths)
1360     Объявляет — const FString RootPathOnDisk = FPackageName::LongPackageNameToFilename(RootPath);
1361     Вызывает SourceControlLocations.Add(FPaths::ConvertRelativePathToFull(RootPathOnDisk))
1364   Если (!bContentOnly)
1366     Вызывает SourceControlLocations.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectConfigDir()))
1367     Вызывает SourceControlLocations.Add(FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()))
1370 Иначе
1372   Перебор — for (FSourceControlProjectInfo& ProjectInfo : CustomProjects)
1374     Перебор — for (FString& ContentDir : ProjectInfo.ContentDirectories)
1376       Вызывает SourceControlLocations.Add(FPaths::ConvertRelativePathToFull(MoveTemp(ContentDir)))
1378     Если (!bContentOnly)
1380       Вызывает SourceControlLocations.Add(FPaths::ConvertRelativePathToFull(MoveTemp(ProjectInfo.ProjectDirectory)))
1385 Возвращает SourceControlLocations
```

<a id="sym-965459"></a>

## USourceControlHelpers::ListRevertablePackages

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1388 · function

```
bool USourceControlHelpers::ListRevertablePackages(TArray<FString> & OutRevertablePackageNames)
```

AST · строки 1388–1457

```
1390 Если (!ISourceControlModule::Get().IsEnabled() || !ISourceControlModule::Get().GetProvider().IsAvailable())
1392   Возвращает false
1396 Объявляет — TArray<FString> Filenames = GetSourceControlLocations();
1398 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1399 Объявляет — FSourceControlOperationRef Operation = ISourceControlOperation::Create<FUpdateStatus>();
1400 Если (SourceControlProvider.Execute(Operation, Filenames) != ECommandResult::Succeeded)
1402   Возвращает false
1406 Объявляет — TMap<FString, FSourceControlStatePtr> PackageStates;
1407 Вызывает FEditorFileUtils::FindAllSubmittablePackageFiles(PackageStates, true)
1409 Объявляет — TArray<FString> PackageNames;
1410 Вызывает PackageStates.GetKeys(PackageNames)
1411 Объявляет — TMap<FString, FString> FileNamesToPackageNames;
1414 Объявляет — TArray<FSourceControlStateRef> PendingDeleteItems = SourceControlProvider.GetCachedStateByPredicate( [&PackageNames, &FileNamesToPackageNames](const FSourceControlStateRef& State) { const FString& Filename = State->GetFilename(); if (FPackageName::IsPackageFilename(Filename)) { FString PackageName; FString FailureReason; if (!FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageName, &FailureReason)) { UE_LOGF(LogSourceControl, Warning, "%ls", *FailureReason); return false; } if (State->IsDeleted() && !PackageNames.Contains(PackageName)) { FileNamesToPackageNames.Add(Filename, PackageName); return true; } } return false; } );
1441 Перебор — for (FSourceControlStateRef& Item : PendingDeleteItems)
1443   Объявляет — const FString* PackageName = FileNamesToPackageNames.Find(Item->GetFilename());
1444   Если (PackageName)
1446     Вызывает PackageStates.Add(*PackageName, Item)
1450 Перебор — for (auto& PackageState : PackageStates)
1452   Объявляет — const FString PackageName = PackageState.Key;
1453   Вызывает OutRevertablePackageNames.Add(PackageName)
1456 Возвращает true
```

<a id="sym-965460"></a>

## USourceControlHelpers::ListRevertablePackages::__anon15b9913b0502

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1416 · function

```
USourceControlHelpers::ListRevertablePackages::__anon15b9913b0502(const FSourceControlStateRef& State)
```

Лямбда AST · строки 1416–1437

```
1415 Захват лямбды — [&PackageNames, &FileNamesToPackageNames]
1417 Объявляет — const FString& Filename = State->GetFilename();
1419 Если (FPackageName::IsPackageFilename(Filename))
1421   Объявляет — FString PackageName;
1422   Объявляет — FString FailureReason;
1423   Если (!FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageName, &FailureReason))
1425     Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *FailureReason)
1426     Возвращает false
1429   Если (State->IsDeleted() && !PackageNames.Contains(PackageName))
1431     Вызывает FileNamesToPackageNames.Add(Filename, PackageName)
1432     Возвращает true
1436 Возвращает false
```

<a id="sym-965461"></a>

## USourceControlHelpers::RevertAllChangesAndReloadWorld

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1459 · function

```
bool USourceControlHelpers::RevertAllChangesAndReloadWorld()
```

AST · строки 1459–1465

```
1461 Объявляет — TArray<FString> PackagesToReload;
1462 Вызывает ListRevertablePackages(PackagesToReload)
1464 Возвращает RevertAndReloadPackages(PackagesToReload, /*bRevertAll=*/true, /*bReloadWorld=*/true)
```

<a id="sym-965462"></a>

## USourceControlHelpers::RevertAndReloadPackages

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1467 · function

```
bool USourceControlHelpers::RevertAndReloadPackages(const TArray<FString> & InPackagesToRevert,bool bRevertAll,bool bReloadWorld)
```

AST · строки 1467–1516

```
1469 Объявляет — auto RevertOperation = [bRevertAll](const TArray<FString>& InPackagesToRevert) -> bool { auto OperationCompleteCallback = FSourceControlOperationComplete::CreateLambda([InPackagesToRevert](const FSourceControlOperationRef& Operation, ECommandResult::Type InResult) { if (Operation->GetName() == TEXT("Revert")) { TSharedRef<FRevert> RevertOperation = StaticCastSharedRef<FRevert>(Operation); ISourceControlModule::Get().GetOnFilesDeleted().Broadcast(RevertOperation->GetDeletedFiles()); // The revert may have caused added files to return to an uncontrolled state when not deleting newly added files // Handle that here, and return any newly uncontrolled files to the default uncontrolled changelist so they're not left in limbo if (GEditor && !RevertOperation->ShouldDeleteNewFiles()) { TArray<FSourceControlStateRef> SCStates; if (ISourceControlModule::Get().GetProvider().GetState(InPackagesToRevert, SCStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded) { TArray<FString> NewlyUncontrolledFiles; for (const FSourceControlStateRef& SCState : SCStates) { if (!SCState->IsSourceControlled()) { NewlyUncontrolledFiles.Add(SCState->GetFilename()); } } if (NewlyUncontrolledFiles.Num() > 0) { FScopedDisableSourceControl DisableSourceControl; GEditor->AddDeferredMarkForAddFiles(NewlyUncontrolledFiles); GEditor->RunDeferredMarkForAddFiles(); } } } } }); auto RevertOperation = ISourceControlOperation::Create<FRevert>(); if (bRevertAll) { RevertOperation->SetRevertAll(true); } return ISourceControlModule::Get().GetProvider().Execute(RevertOperation, InPackagesToRevert, EConcurrency::Synchronous, OperationCompleteCallback) == ECommandResult::Succeeded; };
1515 Возвращает ApplyOperationAndReloadPackages(InPackagesToRevert,RevertOperation, bReloadWorld)
```

<a id="sym-965463"></a>

## USourceControlHelpers::RevertAndReloadPackages::__anon15b9913b0602

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1470 · function

```
bool USourceControlHelpers::RevertAndReloadPackages::__anon15b9913b0602(const TArray<FString>& InPackagesToRevert)
```

Лямбда AST · строки 1470–1513

```
1469 Захват лямбды — [bRevertAll]
1471 Объявляет — auto OperationCompleteCallback = FSourceControlOperationComplete::CreateLambda([InPackagesToRevert](const FSourceControlOperationRef& Operation, ECommandResult::Type InResult) { if (Operation->GetName() == TEXT("Revert")) { TSharedRef<FRevert> RevertOperation = StaticCastSharedRef<FRevert>(Operation); ISourceControlModule::Get().GetOnFilesDeleted().Broadcast(RevertOperation->GetDeletedFiles()); // The revert may have caused added files to return to an uncontrolled state when not deleting newly added files // Handle that here, and return any newly uncontrolled files to the default uncontrolled changelist so they're not left in limbo if (GEditor && !RevertOperation->ShouldDeleteNewFiles()) { TArray<FSourceControlStateRef> SCStates; if (ISourceControlModule::Get().GetProvider().GetState(InPackagesToRevert, SCStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded) { TArray<FString> NewlyUncontrolledFiles; for (const FSourceControlStateRef& SCState : SCStates) { if (!SCState->IsSourceControlled()) { NewlyUncontrolledFiles.Add(SCState->GetFilename()); } } if (NewlyUncontrolledFiles.Num() > 0) { FScopedDisableSourceControl DisableSourceControl; GEditor->AddDeferredMarkForAddFiles(NewlyUncontrolledFiles); GEditor->RunDeferredMarkForAddFiles(); } } } } });
1505 Объявляет — auto RevertOperation = ISourceControlOperation::Create<FRevert>();
1507 Если (bRevertAll)
1509   Вызывает RevertOperation->SetRevertAll(true)
1512 Возвращает ISourceControlModule::Get().GetProvider().Execute(RevertOperation, InPackagesToRevert, EConcurrency::Synchronous, OperationCompleteCallback) == ECommandResult::Succeeded
```

<a id="sym-965464"></a>

## USourceControlHelpers::RevertAndReloadPackages::__anon15b9913b0602::__anon15b9913b0702

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1472 · function

```
USourceControlHelpers::RevertAndReloadPackages::__anon15b9913b0602::__anon15b9913b0702(const FSourceControlOperationRef& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 1472–1503

```
1471 Захват лямбды — [InPackagesToRevert]
1473 Если (Operation->GetName() == TEXT("Revert"))
1475   Объявляет — TSharedRef<FRevert> RevertOperation = StaticCastSharedRef<FRevert>(Operation);
1476   Вызывает ISourceControlModule::Get().GetOnFilesDeleted().Broadcast(RevertOperation->GetDeletedFiles())
1480   Если (GEditor && !RevertOperation->ShouldDeleteNewFiles())
1482     Объявляет — TArray<FSourceControlStateRef> SCStates;
1483     Если (ISourceControlModule::Get().GetProvider().GetState(InPackagesToRevert, SCStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded)
1485       Объявляет — TArray<FString> NewlyUncontrolledFiles;
1486       Перебор — for (const FSourceControlStateRef& SCState : SCStates)
1488         Если (!SCState->IsSourceControlled())
1490           Вызывает NewlyUncontrolledFiles.Add(SCState->GetFilename())
1494       Если (NewlyUncontrolledFiles.Num() > 0)
1496         Объявляет — FScopedDisableSourceControl DisableSourceControl;
1497         Вызывает GEditor->AddDeferredMarkForAddFiles(NewlyUncontrolledFiles)
1498         Вызывает GEditor->RunDeferredMarkForAddFiles()
```

<a id="sym-965465"></a>

## USourceControlHelpers::RevertFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1519 · function

```
bool USourceControlHelpers::RevertFiles(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 1519–1565

```
1522 Если (InFiles.IsEmpty())
1524   Возвращает true
1529 Объявляет — TArray<FString> SCFiles;
1530 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, SCFiles, bSilent);
1531 Объявляет — const int32 NumFiles = SCFiles.Num();
1534 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1535 Если (!Provider)
1538   Возвращает false
1541 Объявляет — TArray<FSourceControlStateRef> SCStates;
1542 Вызывает Provider->GetState(SCFiles, SCStates, EStateCacheUsage::ForceUpdate)
1544 Объявляет — TArray<FString> SCFilesToRevert;
1545 Цикл — for (int32 Index = 0; Index < NumFiles; ++Index)
1547   Объявляет — FString SCFile = SCFiles[Index];
1548   Объявляет — FSourceControlStateRef SCState = SCStates[Index];
1552   Если (SCState->CanRevert())
1554     Вызывает SCFilesToRevert.Add(SCFile)
1558 Объявляет — bool bSuccess = !bFilesSkipped;
1559 Если (SCFilesToRevert.Num())
1561   Обновляет bSuccess операцией &= с Provider->Execute(ISourceControlOperation::Create<FRevert>(), SCFilesToRevert) == ECommandResult::Succeeded
1564 Возвращает bSuccess
```

<a id="sym-965466"></a>

## USourceControlHelpers::RevertUnchangedFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1568 · function

```
bool USourceControlHelpers::RevertUnchangedFile(const FString & InFile,bool bSilent)
```

AST · строки 1568–1596

```
1571 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
1573 Если (SCFile.IsEmpty())
1575   Возвращает false
1579 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1581 Если (!Provider)
1583   Возвращает false
1589 Объявляет — TArray<FString> InFiles;
1590 Вызывает InFiles.Add(SCFile)
1592 Вызывает RevertUnchangedFiles(*Provider, InFiles)
1595 Возвращает true
```

<a id="sym-965467"></a>

## USourceControlHelpers::RevertUnchangedFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1599 · function

```
bool USourceControlHelpers::RevertUnchangedFiles(const TArray<FString> & InFiles,bool bSilent)
```

AST · строки 1599–1626

```
1602 Если (InFiles.IsEmpty())
1604   Возвращает true
1608 Объявляет — TArray<FString> FilePaths;
1609 Вызывает SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, FilePaths, bSilent)
1611 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1613 Если (!Provider)
1615   Возвращает false
1622 Вызывает RevertUnchangedFiles(*Provider, FilePaths)
1625 Возвращает true
```

<a id="sym-965468"></a>

## USourceControlHelpers::CheckInFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1629 · function

```
bool USourceControlHelpers::CheckInFile(const FString & InFile,const FString & InDescription,bool bSilent,bool bKeepCheckedOut)
```

AST · строки 1629–1655

```
1632 Объявляет — FString SCFile = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InFile, bSilent);
1634 Если (SCFile.IsEmpty())
1636   Возвращает false
1640 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1642 Если (!Provider)
1644   Возвращает false
1647 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOp = ISourceControlOperation::Create<FCheckIn>();
1648 Вызывает CheckInOp->SetDescription(FText::FromString(InDescription))
1650 Вызывает CheckInOp->SetKeepCheckedOut(bKeepCheckedOut)
1652 Объявляет — ECommandResult::Type Result = Provider->Execute(CheckInOp, SCFile);
1654 Возвращает Result == ECommandResult::Succeeded
```

<a id="sym-965469"></a>

## USourceControlHelpers::CheckInFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1658 · function

```
bool USourceControlHelpers::CheckInFiles(const TArray<FString> & InFiles,const FString & InDescription,bool bSilent,bool bKeepCheckedOut)
```

AST · строки 1658–1688

```
1661 Если (InFiles.IsEmpty())
1663   Возвращает true
1666 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1668 Если (!Provider)
1670   Возвращает false
1673 Объявляет — TArray<FString> FilePaths;
1676 Объявляет — bool bFilesSkipped = !SourceControlHelpersInternal::ConvertFilesToQualifiedPaths(InFiles, FilePaths, bSilent);
1680 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOp = ISourceControlOperation::Create<FCheckIn>();
1681 Вызывает CheckInOp->SetDescription(FText::FromString(InDescription))
1683 Вызывает CheckInOp->SetKeepCheckedOut(bKeepCheckedOut)
1685 Объявляет — ECommandResult::Type Result = Provider->Execute(CheckInOp, FilePaths);
1687 Возвращает !bFilesSkipped && (Result == ECommandResult::Succeeded)
```

<a id="sym-965470"></a>

## USourceControlHelpers::CopyFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1691 · function

```
bool USourceControlHelpers::CopyFile(const FString & InSourcePath,const FString & InDestPath,bool bSilent)
```

AST · строки 1691–1724

```
1694 Объявляет — FString SCSource = SourceControlHelpersInternal::ConvertFileToQualifiedPath(InSourcePath, bSilent);
1696 Если (SCSource.IsEmpty())
1698   Возвращает false
1702 Объявляет — FString SCSourcExt(FPaths::GetExtension(SCSource, true));
1703 Объявляет — FString SCDest(SourceControlHelpersInternal::ConvertFileToQualifiedPath(InDestPath, bSilent, /*bAllowDirectories*/false, *SCSourcExt));
1705 Если (SCDest.IsEmpty())
1707   Возвращает false
1711 Объявляет — ISourceControlProvider* Provider = SourceControlHelpersInternal::VerifySourceControl(bSilent);
1713 Если (!Provider)
1715   Возвращает false
1718 Объявляет — TSharedRef<FCopy, ESPMode::ThreadSafe> CopyOp = ISourceControlOperation::Create<FCopy>();
1719 Вызывает CopyOp->SetDestination(SCDest)
1721 Объявляет — ECommandResult::Type Result = Provider->Execute(CopyOp, SCSource);
1723 Возвращает Result == ECommandResult::Succeeded
```

<a id="sym-965471"></a>

## USourceControlHelpers::QueryFileStates

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1726 · function

```
TArray<FSourceControlState> USourceControlHelpers::QueryFileStates(const TArray<FString> InFiles,bool bSilent,bool bUseSourceControlStateCache)
```

AST · строки 1726–1737

```
1728 Объявляет — TArray<FSourceControlState> States;
1730 Вызывает SourceControlHelpersInternal::RunQueryFileStates(InFiles, EConcurrency::Synchronous, bSilent, bUseSourceControlStateCache, [&States](FSourceControlState FileStateOut) { States.Emplace(MoveTemp(FileStateOut)); })
1736 Возвращает States
```

<a id="sym-965472"></a>

## USourceControlHelpers::QueryFileStates::__anon15b9913b0802

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1732 · function

```
USourceControlHelpers::QueryFileStates::__anon15b9913b0802(FSourceControlState FileStateOut)
```

Лямбда AST · строки 1732–1734

```
1731 Захват лямбды — [&States]
1733 Вызывает States.Emplace(MoveTemp(FileStateOut))
```

<a id="sym-965473"></a>

## USourceControlHelpers::QueryFileState

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1739 · function

```
FSourceControlState USourceControlHelpers::QueryFileState(const FString & InFile,bool bSilent,bool bUseSourceControlStateCache)
```

AST · строки 1739–1750

```
1741 Объявляет — FSourceControlState State;
1742 Записывает в State.Filename значение InFile
1743 Вызывает SourceControlHelpersInternal::RunQueryFileStates(TArray<FString> {InFile}, EConcurrency::Synchronous, bSilent, bUseSourceControlStateCache, [&State](FSourceControlState FileStateOut) { State = MoveTemp(FileStateOut); })
1749 Возвращает State
```

<a id="sym-965474"></a>

## USourceControlHelpers::QueryFileState::__anon15b9913b0902

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1745 · function

```
USourceControlHelpers::QueryFileState::__anon15b9913b0902(FSourceControlState FileStateOut)
```

Лямбда AST · строки 1745–1747

```
1744 Захват лямбды — [&State]
1746 Записывает в State значение MoveTemp(FileStateOut)
```

<a id="sym-965475"></a>

## USourceControlHelpers::AsyncQueryFileStates

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1752 · function

```
void USourceControlHelpers::AsyncQueryFileStates(FQueryFileStateDelegate FileStateCallback,TArray<FString> InFiles,bool bSilent)
```

AST · строки 1752–1760

```
1754 Объявляет — bool constexpr bUseCachedSourceControlState = false;
1755 Вызывает SourceControlHelpersInternal::RunQueryFileStates(InFiles, EConcurrency::Asynchronous, bSilent, bUseCachedSourceControlState, [FileStateCallback](FSourceControlState InState) { FileStateCallback.ExecuteIfBound(InState); })
```

<a id="sym-965476"></a>

## USourceControlHelpers::AsyncQueryFileStates::__anon15b9913b0a02

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1757 · function

```
USourceControlHelpers::AsyncQueryFileStates::__anon15b9913b0a02(FSourceControlState InState)
```

Лямбда AST · строки 1757–1759

```
1756 Захват лямбды — [FileStateCallback]
1758 Вызывает FileStateCallback.ExecuteIfBound(InState)
```

<a id="sym-965477"></a>

## USourceControlHelpers::AsyncQueryFileState

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1762 · function

```
void USourceControlHelpers::AsyncQueryFileState(FQueryFileStateDelegate FileStateCallback,const FString & InFile,bool bSilent)
```

Передаёт управление AsyncQueryFileStates с аргументами FileStateCallback, TArray<FString> {InFile}, bSilent. Сам вызов записан как отдельная инструкция.

AST · строки 1762–1765

```
1764 Вызывает AsyncQueryFileStates(FileStateCallback, TArray<FString> {InFile}, bSilent)
```

<a id="sym-965478"></a>

## USourceControlHelpers::GetFilesInDepotAtPath

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1767 · function

```
bool USourceControlHelpers::GetFilesInDepotAtPath(const FString & Path,TArray<FString> & OutFilesList,bool bIncludeDeleted,bool bSilent,bool bIsFileRegexSearch)
```

AST · строки 1767–1772

```
1769 Объявляет — TArray<FString> Paths;
1770 Вызывает Paths.Add(Path)
1771 Возвращает GetFilesInDepotAtPaths(Paths, OutFilesList, bIncludeDeleted, bSilent, bIsFileRegexSearch)
```

<a id="sym-965479"></a>

## USourceControlHelpers::GetFilesInDepotAtPaths

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1774 · function

```
bool USourceControlHelpers::GetFilesInDepotAtPaths(const TArray<FString> & Paths,TArray<FString> & OutFilesList,bool bIncludeDeleted,bool bSilent,bool bIsFileRegexSearch)
```

AST · строки 1774–1821

```
1776 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USourceControlHelpers::GetFilesInDepotAtPaths)
1778 Объявляет — bool bSuccess = false;
1779 Если (ISourceControlModule::Get().IsEnabled())
1781   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1782   Если (SourceControlProvider.IsAvailable())
1784     Объявляет — TArray<FString> PathsToQuery;
1785     Перебор — for (const FString& Path : Paths)
1787       Объявляет — FString RelativePath;
1788       Вызывает FPackageName::TryConvertLongPackageNameToFilename(Path, RelativePath)
1789       Вызывает FPaths::RemoveDuplicateSlashes(RelativePath)
1790       Вызывает PathsToQuery.Add(RelativePath)
1793     Объявляет — TSharedRef<FGetFileList, ESPMode::ThreadSafe> Operation = ISourceControlOperation::Create<FGetFileList>();
1794     Вызывает Operation->SetIncludeDeleted(bIncludeDeleted)
1795     Вызывает Operation->SetQuiet(bSilent)
1796     Вызывает Operation->SetSearchPattern(PathsToQuery)
1797     Если (bIsFileRegexSearch)
1799       Вызывает Operation->SetMethodUsed(FGetFileList::EGetFileListMethod::FileRegexSearch)
1802     Объявляет — ECommandResult::Type Result = SourceControlProvider.Execute(Operation, PathsToQuery, EConcurrency::Synchronous);
1803     Записывает в bSuccess значение (Result == ECommandResult::Succeeded)
1805     Если (!bSuccess)
1807       Перебор — for (const FString& Path : Paths)
1809         Объявляет — FFormatNamedArguments Arguments;
1810         Вызывает Arguments.Add(TEXT("Path"), FText::FromString(Path))
1811         Вызывает SourceControlHelpersInternal::LogError(FText::Format(LOCTEXT("CouldNotGetFileList", "Could not get file list at path: {Path}."), Arguments), bSilent)
1814     Иначе
1816       Записывает в OutFilesList значение Operation->GetFilesList()
1820 Возвращает bSuccess
```

<a id="sym-965480"></a>

## PackageFilename_Internal

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1823 · function

```
FString PackageFilename_Internal(const FString & InPackageName)
```

AST · строки 1823–1843

```
1825 Объявляет — FString Filename = InPackageName;
1828 Если ( !FPackageName::IsMemoryPackage(InPackageName) && !FPackageName::DoesPackageExist(InPackageName, &Filename) )
1832   Объявляет — const bool bIncludeReadOnlyRoots = false;
1833   Если ( FPackageName::IsValidLongPackageName(InPackageName, bIncludeReadOnlyRoots) )
1835     Объявляет — UPackage* Package = FindPackage(nullptr, *InPackageName);
1837     Объявляет — const FString PackageExtension = Package && Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1838     Записывает в Filename значение FPackageName::LongPackageNameToFilename(InPackageName, PackageExtension)
1842 Возвращает Filename
```

<a id="sym-965481"></a>

## USourceControlHelpers::PackageFilename

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1846 · function

```
FString USourceControlHelpers::PackageFilename(const FString & InPackageName)
```

AST · строки 1846–1849

```
1848 Возвращает FPaths::ConvertRelativePathToFull(PackageFilename_Internal(InPackageName))
```

<a id="sym-965482"></a>

## USourceControlHelpers::PackageFilename

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1852 · function

```
FString USourceControlHelpers::PackageFilename(const UPackage * InPackage)
```

AST · строки 1852–1870

```
1854 Объявляет — FString Filename;
1855 Если (InPackage != nullptr)
1858   Объявляет — FString PackageLoadedPath = InPackage->GetLoadedPath().GetPackageName();
1859   Если (!InPackage->GetLoadedPath().IsEmpty() && FPackageName::IsMemoryPackage(PackageLoadedPath))
1861     Объявляет — const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1862     Записывает в Filename значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(PackageLoadedPath, PackageExtension))
1864   Иначе
1866     Записывает в Filename значение FPaths::ConvertRelativePathToFull(PackageFilename_Internal(InPackage->GetName()))
1869 Возвращает Filename
```

<a id="sym-965483"></a>

## USourceControlHelpers::PackageFilenames

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1873 · function

```
TArray<FString> USourceControlHelpers::PackageFilenames(const TArray<UPackage * > & InPackages)
```

AST · строки 1873–1884

```
1875 Объявляет — TArray<FString> OutNames;
1876 Вызывает OutNames.Reserve(InPackages.Num())
1878 Цикл — for (int32 PackageIndex = 0; PackageIndex < InPackages.Num(); PackageIndex++)
1880   Вызывает OutNames.Add(FPaths::ConvertRelativePathToFull(PackageFilename(InPackages[PackageIndex])))
1883 Возвращает OutNames
```

<a id="sym-965484"></a>

## USourceControlHelpers::PackageFilenames

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1887 · function

```
TArray<FString> USourceControlHelpers::PackageFilenames(const TArray<FString> & InPackageNames)
```

AST · строки 1887–1898

```
1889 Объявляет — TArray<FString> OutNames;
1890 Вызывает OutNames.Reserve(InPackageNames.Num())
1892 Цикл — for (int32 PackageIndex = 0; PackageIndex < InPackageNames.Num(); PackageIndex++)
1894   Вызывает OutNames.Add(FPaths::ConvertRelativePathToFull(PackageFilename_Internal(InPackageNames[PackageIndex])))
1897 Возвращает OutNames
```

<a id="sym-965485"></a>

## USourceControlHelpers::AbsoluteFilenames

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1901 · function

```
TArray<FString> USourceControlHelpers::AbsoluteFilenames(const TArray<FString> & InFileNames)
```

AST · строки 1901–1921

```
1903 Объявляет — TArray<FString> AbsoluteFiles;
1904 Вызывает AbsoluteFiles.Reserve(InFileNames.Num())
1906 Перебор — for (const FString& FileName : InFileNames)
1908   Если (!FPaths::IsRelative(FileName))
1910     Вызывает AbsoluteFiles.Add(FileName)
1912   Иначе
1914     Вызывает AbsoluteFiles.Add(FPaths::ConvertRelativePathToFull(FileName))
1917   Вызывает FPaths::NormalizeFilename(AbsoluteFiles[AbsoluteFiles.Num() - 1])
1920 Возвращает AbsoluteFiles
```

<a id="sym-965486"></a>

## USourceControlHelpers::RevertUnchangedFiles

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1924 · function

```
void USourceControlHelpers::RevertUnchangedFiles(ISourceControlProvider & InProvider,const TArray<FString> & InFiles)
```

AST · строки 1924–1948

```
1927 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
1928 Вызывает UpdateStatusOperation->SetUpdateModifiedState(true)
1929 Вызывает InProvider.Execute(UpdateStatusOperation, InFiles)
1931 Объявляет — TArray<FString> UnchangedFiles;
1932 Объявляет — TArray< TSharedRef<ISourceControlState, ESPMode::ThreadSafe> > OutStates;
1933 Вызывает InProvider.GetState(InFiles, OutStates, EStateCacheUsage::Use)
1935 Цикл — for(TArray< TSharedRef<ISourceControlState, ESPMode::ThreadSafe> >::TConstIterator It(OutStates); It; It++)
1937   Объявляет — TSharedRef<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = *It;
1938   Если (SourceControlState->IsCheckedOut() && !SourceControlState->IsModified())
1940     Вызывает UnchangedFiles.Add(SourceControlState->GetFilename())
1944 Если (UnchangedFiles.Num())
1946   Вызывает InProvider.Execute( ISourceControlOperation::Create<FRevert>(), UnchangedFiles )
```

<a id="sym-965487"></a>

## USourceControlHelpers::AnnotateFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1951 · function

```
bool USourceControlHelpers::AnnotateFile(ISourceControlProvider & InProvider,const FString & InLabel,const FString & InFile,TArray<FAnnotationLine> & OutLines)
```

AST · строки 1951–1970

```
1953 Объявляет — TArray< TSharedRef<ISourceControlLabel> > Labels = InProvider.GetLabels( InLabel );
1954 Если (Labels.Num() > 0)
1956   Объявляет — TSharedRef<ISourceControlLabel> Label = Labels[0];
1957   Объявляет — TArray< TSharedRef<ISourceControlRevision, ESPMode::ThreadSafe> > Revisions;
1958   Вызывает Label->GetFileRevisions(InFile, Revisions)
1959   Если (Revisions.Num() > 0)
1961     Объявляет — TSharedRef<ISourceControlRevision, ESPMode::ThreadSafe> Revision = Revisions[0];
1962     Если (Revision->GetAnnotated(OutLines))
1964       Возвращает true
1969 Возвращает false
```

<a id="sym-965488"></a>

## USourceControlHelpers::AnnotateFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 1972 · function

```
bool USourceControlHelpers::AnnotateFile(ISourceControlProvider & InProvider,int32 InCheckInIdentifier,const FString & InFile,TArray<FAnnotationLine> & OutLines)
```

AST · строки 1972–1997

```
1974 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
1975 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
1976 Если (InProvider.Execute(UpdateStatusOperation, InFile) == ECommandResult::Succeeded)
1978   Объявляет — FSourceControlStatePtr State = InProvider.GetState(InFile, EStateCacheUsage::Use);
1979   Если (State.IsValid())
1981     Цикл — for(int32 HistoryIndex = State->GetHistorySize() - 1; HistoryIndex >= 0; HistoryIndex--)
1984       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = State->GetHistoryItem(HistoryIndex);
1985       Если (Revision.IsValid() && Revision->GetCheckInIdentifier() >= InCheckInIdentifier)
1987         Если (Revision->GetAnnotated(OutLines))
1989           Возвращает true
1996 Возвращает false
```

<a id="sym-965489"></a>

## USourceControlHelpers::CheckoutOrMarkForAdd

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2000 · function

```
bool USourceControlHelpers::CheckoutOrMarkForAdd(const FString & InDestFile,const FText & InFileDescription,const FOnPostCheckOut & OnPostCheckOut,FText & OutFailReason)
```

AST · строки 2000–2051

```
2002 Объявляет — bool bSucceeded = true;
2004 Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
2007 Если (ISourceControlModule::Get().IsEnabled())
2009   Объявляет — FSourceControlStatePtr SourceControlState = Provider.GetState(InDestFile, EStateCacheUsage::ForceUpdate);
2010   Если (SourceControlState.IsValid())
2012     Если (SourceControlState->IsSourceControlled() && SourceControlState->CanCheckout())
2014       Объявляет — ECommandResult::Type Result = Provider.Execute(ISourceControlOperation::Create<FCheckOut>(), InDestFile);
2015       Записывает в bSucceeded значение (Result == ECommandResult::Succeeded)
2016       Если (!bSucceeded)
2018         Записывает в OutFailReason значение FText::Format(LOCTEXT("SourceControlCheckoutError", "Could not check out {0} file."), InFileDescription)
2024 Если (bSucceeded)
2026   Если (OnPostCheckOut.IsBound())
2028     Записывает в bSucceeded значение OnPostCheckOut.Execute(InDestFile, InFileDescription, OutFailReason)
2033 Если (bSucceeded && ISourceControlModule::Get().IsEnabled())
2035   Объявляет — FSourceControlStatePtr SourceControlState = Provider.GetState(InDestFile, EStateCacheUsage::Use);
2036   Если (SourceControlState.IsValid())
2038     Если (!SourceControlState->IsSourceControlled())
2040       Объявляет — ECommandResult::Type Result = Provider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), InDestFile);
2041       Записывает в bSucceeded значение (Result == ECommandResult::Succeeded)
2042       Если (!bSucceeded)
2044         Записывает в OutFailReason значение FText::Format(LOCTEXT("SourceControlMarkForAddError", "Could not mark {0} file for add."), InFileDescription)
2050 Возвращает bSucceeded
```

<a id="sym-965490"></a>

## USourceControlHelpers::CopyFileUnderSourceControl

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2054 · function

```
bool USourceControlHelpers::CopyFileUnderSourceControl(const FString & InDestFile,const FString & InSourceFile,const FText & InFileDescription,FText & OutFailReason)
```

AST · строки 2054–2073

```
2056 Операция — struct Local { static bool CopyFile(const FString& InDestinationFile, const FText& InFileDesc, FText& OutFailureReason, FString InFileToCopy) { const bool bReplace = true; const bool bEvenIfReadOnly = true; bool bSucceeded = (IFileManager::Get().Copy(*InDestinationFile, *InFileToCopy, bReplace, bEvenIfReadOnly) == COPY_OK); if (!bSucceeded) { OutFailureReason = FText::Format(LOCTEXT("ExternalImageCopyError", "Could not overwrite {0} file."), InFileDesc); } return bSucceeded; } }
2072 Возвращает CheckoutOrMarkForAdd(InDestFile, InFileDescription, FOnPostCheckOut::CreateStatic(&Local::CopyFile, InSourceFile), OutFailReason)
```

<a id="sym-965491"></a>

## USourceControlHelpers::CopyFileUnderSourceControl::Local::CopyFile

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2058 · function

```
bool USourceControlHelpers::CopyFileUnderSourceControl::Local::CopyFile(const FString & InDestinationFile,const FText & InFileDesc,FText & OutFailureReason,FString InFileToCopy)
```

AST · строки 2058–2069

```
2060 Объявляет — const bool bReplace = true;
2061 Объявляет — const bool bEvenIfReadOnly = true;
2062 Объявляет — bool bSucceeded = (IFileManager::Get().Copy(*InDestinationFile, *InFileToCopy, bReplace, bEvenIfReadOnly) == COPY_OK);
2063 Если (!bSucceeded)
2065   Записывает в OutFailureReason значение FText::Format(LOCTEXT("ExternalImageCopyError", "Could not overwrite {0} file."), InFileDesc)
2068 Возвращает bSucceeded
```

<a id="sym-965492"></a>

## __anon15b9913b0b11::CopyPackage_Internal

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2077 · function

```
bool __anon15b9913b0b11::CopyPackage_Internal(UPackage * DestPackage,UPackage * SourcePackage,FCopy::ECopyMethod CopyMethod,EStateCacheUsage::Type StateCacheUsage)
```

AST · строки 2077–2099

```
2079 Если (ISourceControlModule::Get().IsEnabled())
2081   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2083   Объявляет — const FString SourceFilename = USourceControlHelpers::PackageFilename(SourcePackage);
2084   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SourceFilename, StateCacheUsage);
2085   Если (SourceControlState.IsValid() && SourceControlState->IsSourceControlled())
2087     Объявляет — FString DestinationPath = USourceControlHelpers::PackageFilename(DestPackage);
2088     Объявляет — FSourceControlStatePtr DestinationState = SourceControlProvider.GetState(DestinationPath, StateCacheUsage);
2089     Объявляет — TSharedRef<FCopy, ESPMode::ThreadSafe> CopyOperation = ISourceControlOperation::Create<FCopy>();
2090     Вызывает CopyOperation->SetDestination(DestinationPath)
2091     Записывает в CopyOperation->CopyMethod значение CopyMethod
2092     Записывает в CopyOperation->ResolveMethod значение (DestinationState.IsValid() && !DestinationState->CanRevert() && !IFileManager::Get().FileExists(*DestinationPath)) ? FCopy::EResolveMethod::AcceptSource : FCopy::EResolveMethod::AcceptTarget
2094     Возвращает (SourceControlProvider.Execute(CopyOperation, SourceFilename) == ECommandResult::Succeeded)
2098 Возвращает false
```

<a id="sym-965493"></a>

## USourceControlHelpers::BranchPackage

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2102 · function

```
bool USourceControlHelpers::BranchPackage(UPackage * DestPackage,UPackage * SourcePackage,EStateCacheUsage::Type StateCacheUsage)
```

Возвращает результат CopyPackage_Internal с аргументами DestPackage, SourcePackage, FCopy::ECopyMethod::Branch, StateCacheUsage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2102–2105

```
2104 Возвращает CopyPackage_Internal(DestPackage, SourcePackage, FCopy::ECopyMethod::Branch, StateCacheUsage)
```

<a id="sym-965494"></a>

## USourceControlHelpers::CopyPackage

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2107 · function

```
bool USourceControlHelpers::CopyPackage(UPackage * DestPackage,UPackage * SourcePackage,EStateCacheUsage::Type StateCacheUsage)
```

Возвращает результат CopyPackage_Internal с аргументами DestPackage, SourcePackage, FCopy::ECopyMethod::Add, StateCacheUsage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2107–2110

```
2109 Возвращает CopyPackage_Internal(DestPackage, SourcePackage, FCopy::ECopyMethod::Add, StateCacheUsage)
```

<a id="sym-965495"></a>

## USourceControlHelpers::GetSettingsIni

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2113 · function

```
const FString & USourceControlHelpers::GetSettingsIni()
```

Границы Ctags · строки 2113–2129

```
2115 Если (ISourceControlModule::Get().GetUseGlobalSettings())
2117   Возвращает GetGlobalSettingsIni()
2119 Иначе
2121   Объявляет — static FString SourceControlSettingsIni;
2122   Если (SourceControlSettingsIni.Len() == 0)
2124     Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
2125     Вызывает Context.Load(TEXT("SourceControlSettings"), SourceControlSettingsIni)
2127   Возвращает SourceControlSettingsIni
```

<a id="sym-965496"></a>

## USourceControlHelpers::GetGlobalSettingsIni

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2132 · function

```
const FString & USourceControlHelpers::GetGlobalSettingsIni()
```

Границы Ctags · строки 2132–2143

```
2134 Объявляет — static FString SourceControlGlobalSettingsIni;
2135 Если (SourceControlGlobalSettingsIni.Len() == 0)
2137   Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
2138   Записывает в Context.GeneratedConfigDir значение FPaths::EngineSavedDir() + TEXT("Config/")
2139   Записывает в Context.ProjectConfigDir значение ("")
2140   Вызывает Context.Load(TEXT("SourceControlSettings"), SourceControlGlobalSettingsIni)
2142 Возвращает SourceControlGlobalSettingsIni
```

<a id="sym-965497"></a>

## USourceControlHelpers::GetAssetData

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2145 · function

```
bool USourceControlHelpers::GetAssetData(const FString & InFileName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies)
```

AST · строки 2145–2156

```
2147 Объявляет — FString PackageName;
2148 Если (FPackageName::TryConvertFilenameToLongPackageName(InFileName, PackageName))
2150   Возвращает GetAssetData(InFileName, PackageName, OutAssets, OutDependencies)
2152 Иначе
2154   Возвращает false
```

<a id="sym-965498"></a>

## USourceControlHelpers::GetAssetDataFromPackage

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2158 · function

```
bool USourceControlHelpers::GetAssetDataFromPackage(const FString & PackageName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies)
```

AST · строки 2158–2161

```
2160 Возвращает GetAssetData(PackageFilename(PackageName), PackageName, OutAssets, OutDependencies)
```

<a id="sym-965499"></a>

## USourceControlHelpers::GetAssetData

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2163 · function

```
bool USourceControlHelpers::GetAssetData(const FString & InFileName,const FString & InPackageName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies)
```

AST · строки 2163–2208

```
2165 Объявляет — const bool bGetDependencies = (OutDependencies != nullptr);
2166 Вызывает OutAssets.Reset()
2167 Если (bGetDependencies)
2169   Вызывает OutDependencies->Reset()
2173 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2174 Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(*InPackageName, OutAssets, true)
2176 Если (OutAssets.Num() > 0)
2179   Если (bGetDependencies)
2181     Вызывает AssetRegistryModule.Get().GetDependencies(*InPackageName, *OutDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
2184   Возвращает true
2188 Объявляет — EPackageExtension PackageExtension = FPackagePath::ParseExtension(InFileName);
2190 Если (PackageExtension == EPackageExtension::Unspecified || PackageExtension == EPackageExtension::Custom)
2193   Возвращает false
2197 Объявляет — IAssetRegistry::FLoadPackageRegistryData LoadedData(bGetDependencies);
2199 Вызывает AssetRegistryModule.Get().LoadPackageRegistryData(InFileName, LoadedData)
2200 Записывает в OutAssets значение MoveTemp(LoadedData.Data)
2202 Если (bGetDependencies)
2204   Записывает в *OutDependencies значение MoveTemp(LoadedData.DataDependencies)
2207 Возвращает OutAssets.Num() > 0
```

<a id="sym-965500"></a>

## USourceControlHelpers::GetAssetDataFromFileHistory

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2210 · function

```
bool USourceControlHelpers::GetAssetDataFromFileHistory(const FString & InFileName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies,int64 MaxFetchSize)
```

AST · строки 2210–2230

```
2212 Вызывает OutAssets.Reset()
2214 Если (OutDependencies)
2216   Вызывает OutDependencies->Reset()
2219 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2221 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(InFileName, EStateCacheUsage::Use);
2222 Если (SourceControlState.IsValid())
2224   Возвращает GetAssetDataFromFileHistory(SourceControlState, OutAssets, OutDependencies, MaxFetchSize)
2226 Иначе
2228   Возвращает false
```

<a id="sym-965501"></a>

## USourceControlHelpers::GetAssetDataFromFileHistory

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2232 · function

```
bool USourceControlHelpers::GetAssetDataFromFileHistory(FSourceControlStatePtr InSourceControlState,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies,int64 MaxFetchSize)
```

AST · строки 2232–2267

```
2234 Вызывает check(InSourceControlState.IsValid())
2235 Вызывает OutAssets.Reset()
2237 Если (OutDependencies)
2239   Вызывает OutDependencies->Reset()
2243 Если (InSourceControlState->GetHistorySize() == 0)
2245   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2246   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
2247   Вызывает UpdateStatusOperation->SetUpdateHistory(true)
2248   Вызывает UpdateStatusOperation->SetQuiet(true)
2249   Вызывает SourceControlProvider.Execute(UpdateStatusOperation, InSourceControlState->GetFilename())
2252 Если (InSourceControlState->GetHistorySize() > 0)
2254   Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = InSourceControlState->GetHistoryItem(0);
2255   Вызывает check(Revision.IsValid())
2257   Объявляет — const bool bShouldGetFile = (MaxFetchSize < 0 || MaxFetchSize >(int64)Revision->GetFileSize());
2259   Объявляет — FString TempFileName;
2260   Если (bShouldGetFile && Revision->Get(TempFileName))
2262     Возвращает GetAssetData(TempFileName, OutAssets, OutDependencies)
2266 Возвращает false
```

<a id="sym-965502"></a>

## FScopedSourceControl::FScopedSourceControl

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2269 · function

```
FScopedSourceControl::FScopedSourceControl()
```

AST · строки 2269–2276

```
2271 Записывает в bInitSourceControl значение !ISourceControlModule::Get().GetProvider().IsAvailable()
2272 Если (bInitSourceControl)
2274   Вызывает ISourceControlModule::Get().GetProvider().Init()
```

<a id="sym-965503"></a>

## FScopedSourceControl::~FScopedSourceControl

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2279 · function

```
FScopedSourceControl::~FScopedSourceControl()
```

AST · строки 2279–2285

```
2281 Если (bInitSourceControl)
2283   Вызывает ISourceControlModule::Get().GetProvider().Close()
```

<a id="sym-965504"></a>

## FScopedSourceControl::GetProvider

Source/Developer/SourceControl/Private/SourceControlHelpers.cpp, строка 2288 · function

```
ISourceControlProvider & FScopedSourceControl::GetProvider()
```

Границы Ctags · строки 2288–2291

```
2290 Возвращает ISourceControlModule::Get().GetProvider()
```

<a id="sym-965505"></a>

## FSourceControlInitSettings::FSourceControlInitSettings

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 7 · function

```
FSourceControlInitSettings::FSourceControlInitSettings(EBehavior InBehavior)
```

AST · строки 7–11

```
8 Инициализирует — : OverrideBehavior(InBehavior)
9 Пустое тело функции.
```

<a id="sym-965506"></a>

## FSourceControlInitSettings::FSourceControlInitSettings

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 13 · function

```
FSourceControlInitSettings::FSourceControlInitSettings(EBehavior InBehavior,ECmdLineFlags InCmdLineFlags)
```

AST · строки 13–18

```
14 Инициализирует — : OverrideBehavior(InBehavior) , CmdLineFlags(InCmdLineFlags)
16 Пустое тело функции.
```

<a id="sym-965507"></a>

## FSourceControlInitSettings::SetConfigBehavior

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 20 · function

```
void FSourceControlInitSettings::SetConfigBehavior(EConfigBehavior InBehavior)
```

Выполняет присваивание ConfigBehavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в ConfigBehavior значение InBehavior
```

<a id="sym-965508"></a>

## FSourceControlInitSettings::CanWriteToConfigFile

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 25 · function

```
bool FSourceControlInitSettings::CanWriteToConfigFile() const
```

Результат определяет оператор == для левого операнда ConfigBehavior и правого операнда EConfigBehavior::ReadWrite.

AST · строки 25–28

```
27 Возвращает ConfigBehavior == EConfigBehavior::ReadWrite
```

<a id="sym-965509"></a>

## FSourceControlInitSettings::CanReadFromConfigFile

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 30 · function

```
bool FSourceControlInitSettings::CanReadFromConfigFile() const
```

Результат определяет оператор != для левого операнда ConfigBehavior и правого операнда EConfigBehavior::None.

AST · строки 30–33

```
32 Возвращает ConfigBehavior != EConfigBehavior::None
```

<a id="sym-965510"></a>

## FSourceControlInitSettings::AddSetting

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 35 · function

```
void FSourceControlInitSettings::AddSetting(FStringView SettingName,FStringView SettingValue)
```

AST · строки 35–38

```
37 Вызывает Settings.Add(FString(SettingName), FString(SettingValue))
```

<a id="sym-965511"></a>

## FSourceControlInitSettings::OverrideSetting

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 40 · function

```
void FSourceControlInitSettings::OverrideSetting(FStringView SettingName,FString & InOutSettingValue)
```

AST · строки 40–53

```
42 Объявляет — const int32 Hash = GetTypeHash(SettingName);
43 Объявляет — FString* InitialValue = Settings.FindByHash(Hash, SettingName);
45 Если (InitialValue != nullptr)
47   Записывает в InOutSettingValue значение *InitialValue
49 Иначе
49   Если (OverrideBehavior == EBehavior::OverrideAll)
51     Вызывает InOutSettingValue.Empty()
```

<a id="sym-965512"></a>

## FSourceControlInitSettings::HasOverrides

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 55 · function

```
bool FSourceControlInitSettings::HasOverrides() const
```

AST · строки 55–58

```
57 Возвращает !Settings.IsEmpty()
```

<a id="sym-965513"></a>

## FSourceControlInitSettings::IsOverridden

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 60 · function

```
bool FSourceControlInitSettings::IsOverridden(FStringView SettingName) const
```

AST · строки 60–64

```
62 Объявляет — const int32 Hash = GetTypeHash(SettingName);
63 Возвращает Settings.FindByHash(Hash, SettingName) != nullptr
```

<a id="sym-965514"></a>

## FSourceControlInitSettings::SetCmdLineFlags

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 66 · function

```
void FSourceControlInitSettings::SetCmdLineFlags(ECmdLineFlags Flags)
```

Выполняет присваивание CmdLineFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в CmdLineFlags значение Flags
```

<a id="sym-965515"></a>

## FSourceControlInitSettings::ShouldReadFromCmdLine

Source/Developer/SourceControl/Private/SourceControlInitSettings.cpp, строка 71 · function

```
bool FSourceControlInitSettings::ShouldReadFromCmdLine() const
```

Результат определяет оператор == для левого операнда CmdLineFlags и правого операнда ECmdLineFlags::ReadAll.

AST · строки 71–74

```
73 Возвращает CmdLineFlags == ECmdLineFlags::ReadAll
```

<a id="sym-965516"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-965517"></a>

## FScopedDisableSourceControl::FScopedDisableSourceControl

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 43 · function

```
FScopedDisableSourceControl::FScopedDisableSourceControl(const bool InDisable)
```

AST · строки 43–51

```
44 Инициализирует — : bDisabled(InDisable)
46 Вызывает checkf(IsInGameThread(), TEXT("FScopedDisableSourceControl should only be used from the game thread!"))
47 Если (bDisabled)
49   Операция — ++FSourceControlModule::Get().TemporarilyDisabledCount
```

<a id="sym-965518"></a>

## FScopedDisableSourceControl::~FScopedDisableSourceControl

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 53 · function

```
FScopedDisableSourceControl::~FScopedDisableSourceControl()
```

AST · строки 53–60

```
55 Вызывает checkf(IsInGameThread(), TEXT("FScopedDisableSourceControl should only be used from the game thread!"))
56 Если (bDisabled)
58   Операция — --FSourceControlModule::Get().TemporarilyDisabledCount
```

<a id="sym-965519"></a>

## FSourceControlModule::FSourceControlModule

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 62 · function

```
FSourceControlModule::FSourceControlModule()
```

AST · строки 62–66

```
63 Инициализирует — : CurrentSourceControlProvider(NULL) , TemporarilyDisabledCount(0)
65 Пустое тело функции.
```

<a id="sym-965520"></a>

## FSourceControlModule::StartupModule

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 68 · function

```
void FSourceControlModule::StartupModule()
```

AST · строки 68–93

```
71 Вызывает SourceControlSettings.LoadSettings()
74 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FSourceControlModule::HandleModularFeatureRegistered)
75 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddRaw(this, &FSourceControlModule::HandleModularFeatureUnregistered)
78 Вызывает IModularFeatures::Get().RegisterModularFeature( SourceControlFeatureName, &DefaultSourceControlProvider )
80 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
82   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
83   Вызывает MessageLogModule.RegisterLogListing("SourceControl", LOCTEXT("SourceControlLogLabel", "Revision Control"))
86 Вызывает AssetDataCache.Startup()
88 Ветка препроцессора — #if WITH_EDITOR
89   Вызывает FEditorDelegates::OnAssetsCanDelete.AddRaw(this, &FSourceControlModule::OnAssetsCanDelete)
92 Записывает в SourceControlFileStatusMonitor значение MakeShared<FSourceControlFileStatusMonitor>()
```

<a id="sym-965521"></a>

## FSourceControlModule::ShutdownModule

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 95 · function

```
void FSourceControlModule::ShutdownModule()
```

AST · строки 95–122

```
97 Вызывает AssetDataCache.Shutdown()
99 Вызывает GetProvider().Close()
101 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
103   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
105     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
106     Вызывает MessageLogModule.UnregisterLogListing("SourceControl")
111 Вызывает IModularFeatures::Get().UnregisterModularFeature( SourceControlFeatureName, &DefaultSourceControlProvider )
114 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
115 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
117 Ветка препроцессора — #if WITH_EDITOR
118   Вызывает FEditorDelegates::OnAssetsCanDelete.RemoveAll(this)
121 Вызывает SourceControlFileStatusMonitor.Reset()
```

<a id="sym-965522"></a>

## FSourceControlModule::SaveSettings

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 124 · function

```
void FSourceControlModule::SaveSettings()
```

Передаёт управление SourceControlSettings.SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает SourceControlSettings.SaveSettings()
```

<a id="sym-965523"></a>

## FSourceControlModule::ShowLoginDialog

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 129 · function

```
void FSourceControlModule::ShowLoginDialog(const FSourceControlLoginClosed & InOnSourceControlLoginClosed,ELoginWindowMode::Type InLoginWindowMode,EOnLoginWindowStartup::Type InOnLoginWindowStartup)
```

AST · строки 129–217

```
131 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
133   Вызывает AssetDataCache.OnSourceControlDialogShown()
136   Записывает в ActiveProviderName значение GetProvider().GetName().ToString()
139   Объявляет — ELoginWindowMode::Type LoginWindowMode = InLoginWindowMode;
140   Если (SourceControlCVars::CVarSourceControlEnableLoginDialogModal.GetValueOnAnyThread())
142     Записывает в LoginWindowMode значение ELoginWindowMode::Modal
146   Если (LoginWindowMode == ELoginWindowMode::Modal && SourceControlLoginPtr.IsValid())
149     Вызывает SourceControlLoginWindowPtr->SetOnWindowClosed(FOnWindowClosed())
150     Вызывает SourceControlLoginWindowPtr->RequestDestroyWindow()
151     Записывает в SourceControlLoginWindowPtr значение NULL
152     Записывает в SourceControlLoginPtr значение NULL
155   Если (SourceControlLoginWindowPtr.IsValid())
157     Вызывает SourceControlLoginWindowPtr->BringToFront()
159   Иначе
164     Если (InOnLoginWindowStartup == EOnLoginWindowStartup::ResetProviderToNone)
166       Вызывает SetProvider("None")
170     Операция — ++TemporarilyDisabledCount
173     Записывает в SourceControlLoginWindowPtr значение SNew(SWindow) .Title( LOCTEXT("SourceControlLoginTitle", "Revision Control Login") ) .HasCloseButton(false) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::Autosized )
181     Вызывает SourceControlLoginWindowPtr->SetOnWindowClosed(FOnWindowClosed::CreateRaw(this, &FSourceControlModule::OnSourceControlDialogClosed))
184     Вызывает SourceControlLoginWindowPtr->SetContent( SAssignNew(SourceControlLoginPtr, SSourceControlLogin) .ParentWindow(SourceControlLoginWindowPtr) .OnSourceControlLoginClosed(InOnSourceControlLoginClosed) )
190     Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
191     Если (RootWindow.IsValid())
193       Если (LoginWindowMode == ELoginWindowMode::Modal)
195         Вызывает FSlateApplication::Get().AddModalWindow(SourceControlLoginWindowPtr.ToSharedRef(), RootWindow)
197       Иначе
199         Вызывает FSlateApplication::Get().AddWindowAsNativeChild(SourceControlLoginWindowPtr.ToSharedRef(), RootWindow.ToSharedRef())
202     Иначе
204       Если (LoginWindowMode == ELoginWindowMode::Modal)
206         Вызывает FSlateApplication::Get().AddModalWindow(SourceControlLoginWindowPtr.ToSharedRef(), RootWindow)
208       Иначе
210         Вызывает FSlateApplication::Get().AddWindow(SourceControlLoginWindowPtr.ToSharedRef())
214   Ветка препроцессора — #else
215     Вызывает STUBBED("FSourceControlModule::ShowLoginDialog - no Slate")
```

<a id="sym-965524"></a>

## FSourceControlModule::OnSourceControlDialogClosed

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 219 · function

```
void FSourceControlModule::OnSourceControlDialogClosed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 219–235

```
221 Записывает в SourceControlLoginWindowPtr значение NULL
222 Записывает в SourceControlLoginPtr значение NULL
223 Операция — --TemporarilyDisabledCount
225 Ветка препроцессора — #if WITH_EDITOR
226   Объявляет — FString NewProvider = CurrentSourceControlProvider->GetName().ToString();
227   Если ( FEngineAnalytics::IsAvailable() && !ActiveProviderName.Equals( NewProvider, ESearchCase::IgnoreCase ))
229     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT( "Editor.Usage.SourceControl" ), TEXT( "Provider" ), NewProvider )
230     Записывает в ActiveProviderName значение NewProvider
234 Вызывает AssetDataCache.OnSourceControlDialogClosed()
```

<a id="sym-965525"></a>

## FSourceControlModule::InitializeSourceControlProviders

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 237 · function

```
void FSourceControlModule::InitializeSourceControlProviders()
```

AST · строки 237–264

```
239 Объявляет — int32 SourceControlCount = IModularFeatures::Get().GetModularFeatureImplementationCount(SourceControlFeatureName);
240 Если ( SourceControlCount > 0 )
242   Объявляет — FString PreferredSourceControlProvider = SourceControlSettings.GetProvider();
243   Объявляет — TArray<ISourceControlProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ISourceControlProvider>(SourceControlFeatureName);
244   Цикл — for(auto It(Providers.CreateIterator()); It; It++)
246     Объявляет — ISourceControlProvider* Provider = *It;
247     Если (PreferredSourceControlProvider == Provider->GetName().ToString())
249       Записывает в CurrentSourceControlProvider значение Provider
250       Выходит из ближайшего цикла или switch — break;
255   Если ( CurrentSourceControlProvider == NULL )
257     Записывает в CurrentSourceControlProvider значение &DefaultSourceControlProvider
261 Вызывает check(CurrentSourceControlProvider)
263 Вызывает CurrentSourceControlProvider->Init(false)
```

<a id="sym-965526"></a>

## FSourceControlModule::GetProviderNames

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 266 · function

```
void FSourceControlModule::GetProviderNames(TArray<FName> & OutProviderNames)
```

AST · строки 266–276

```
268 Вызывает OutProviderNames.Reset()
270 Объявляет — int32 ProviderCount = GetNumSourceControlProviders();
271 Цикл — for ( int32 ProviderIndex = 0; ProviderIndex < ProviderCount; ProviderIndex++ )
273   Объявляет — FName ProviderName = GetSourceControlProviderName(ProviderIndex);
274   Вызывает OutProviderNames.Add(ProviderName)
```

<a id="sym-965527"></a>

## FSourceControlModule::Tick

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 278 · function

```
void FSourceControlModule::Tick()
```

AST · строки 278–325

```
280 Если (CurrentSourceControlProvider != nullptr)
282   Объявляет — ISourceControlProvider& Provider = GetProvider();
285   Вызывает Provider.Tick()
287   Вызывает AssetDataCache.Tick()
290   Если (TemporarilyDisabledCount == 0)
293     Объявляет — const int32 Delay = SourceControlCVars::CVarSourceControlIntervalBatchStatusUpdate.GetValueOnGameThread();
296     Объявляет — const FDateTime Now = FDateTime::UtcNow();
297     Если ((PendingStatusUpdateFiles.Num() > 0) && (PendingStatusUpdateQueuedTime + FTimespan::FromSeconds(Delay) < Now))
300       Объявляет — const int32 MaxStatusDispatchesPerRequest = GetSourceControlFileStatusMonitor().GetMaxFilePerRequestPolicy();
303       Объявляет — TArray<FString> FilesToDispatch;
304       Вызывает FilesToDispatch.Reserve(MaxStatusDispatchesPerRequest)
305       Перебор — for (const FString& Filename : PendingStatusUpdateFiles)
307         Если (FilesToDispatch.Num() >= MaxStatusDispatchesPerRequest)
309           Выходит из ближайшего цикла или switch — break;
311         Вызывает FilesToDispatch.Add(Filename)
314       Если (FilesToDispatch.Num() > 0)
317         Вызывает PendingStatusUpdateFiles.RemoveAt(0, FilesToDispatch.Num())
320         Вызывает Provider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), FilesToDispatch, EConcurrency::Asynchronous)
```

<a id="sym-965528"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 327 · function

```
void FSourceControlModule::QueueStatusUpdate(const TArray<UPackage * > & InPackages)
```

AST · строки 327–336

```
329 Если (IsEnabled())
331   Перебор — for (UPackage* Package: InPackages)
333     Вызывает QueueStatusUpdate(Package)
```

<a id="sym-965529"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 338 · function

```
void FSourceControlModule::QueueStatusUpdate(const TArray<FString> & InFilenames)
```

AST · строки 338–347

```
340 Если (IsEnabled())
342   Перебор — for (const FString& Filename : InFilenames)
344     Вызывает QueueStatusUpdate(Filename)
```

<a id="sym-965530"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 349 · function

```
void FSourceControlModule::QueueStatusUpdate(UPackage * InPackage)
```

AST · строки 349–355

```
351 Если (IsEnabled())
353   Вызывает QueueStatusUpdate(SourceControlHelpers::PackageFilename(InPackage))
```

<a id="sym-965531"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 357 · function

```
void FSourceControlModule::QueueStatusUpdate(const FString & InFilename)
```

AST · строки 357–372

```
359 Если (IsEnabled())
361   Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = GetProvider().GetState(InFilename, EStateCacheUsage::Use);
362   Если (SourceControlState.IsValid())
364     Объявляет — FTimespan TimeSinceLastUpdate = FDateTime::Now() - SourceControlState->GetTimeStamp();
365     Если (TimeSinceLastUpdate > SourceControlConstants::StateRefreshInterval)
367       Вызывает PendingStatusUpdateFiles.AddUnique(InFilename)
368       Записывает в PendingStatusUpdateQueuedTime значение FDateTime::UtcNow()
```

<a id="sym-965532"></a>

## FSourceControlModule::IsEnabled

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 374 · function

```
bool FSourceControlModule::IsEnabled() const
```

AST · строки 374–377

```
376 Возвращает TemporarilyDisabledCount == 0 && GetProvider().IsEnabled()
```

<a id="sym-965533"></a>

## FSourceControlModule::GetProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 379 · function

```
ISourceControlProvider & FSourceControlModule::GetProvider() const
```

Границы Ctags · строки 379–382

```
381 Возвращает *CurrentSourceControlProvider
```

<a id="sym-965534"></a>

## FSourceControlModule::CreateProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 384 · function

```
TUniquePtr<ISourceControlProvider> FSourceControlModule::CreateProvider(const FName & ProviderName,const FStringView & OwnerName,const FSourceControlInitSettings & InitialSettings) const
```

AST · строки 384–397

```
386 Объявляет — TArray<ISourceControlProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ISourceControlProvider>(SourceControlFeatureName);
387 Перебор — for (const ISourceControlProvider* DefaultProvider : Providers)
389   Если (DefaultProvider->GetName() == ProviderName)
391     Возвращает DefaultProvider->Create(OwnerName, InitialSettings)
396 Возвращает TUniquePtr<ISourceControlProvider>()
```

<a id="sym-965535"></a>

## FSourceControlModule::GetAssetDataCache

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 399 · function

```
FSourceControlAssetDataCache & FSourceControlModule::GetAssetDataCache()
```

Границы Ctags · строки 399–402

```
401 Возвращает AssetDataCache
```

<a id="sym-965536"></a>

## FSourceControlModule::SetProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 404 · function

```
void FSourceControlModule::SetProvider(const FName & InName)
```

AST · строки 404–418

```
406 Объявляет — TArray<ISourceControlProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ISourceControlProvider>(SourceControlFeatureName);
407 Цикл — for(auto It(Providers.CreateIterator()); It; It++)
409   Объявляет — ISourceControlProvider* Provider = *It;
410   Если (InName == Provider->GetName())
412     Вызывает SetCurrentSourceControlProvider(*Provider)
413     Завершает вызов без значения
417 Вызывает UE_LOGF(LogSourceControl, Fatal, "Tried to set unknown revision control provider: %ls", *InName.ToString())
```

<a id="sym-965537"></a>

## FSourceControlModule::ClearCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 420 · function

```
void FSourceControlModule::ClearCurrentSourceControlProvider()
```

AST · строки 420–437

```
422 Если ( !CurrentSourceControlProvider || CurrentSourceControlProvider != &DefaultSourceControlProvider )
424   Объявляет — ISourceControlProvider* OldSourceControlProvider = CurrentSourceControlProvider;
425   Если (CurrentSourceControlProvider)
427     Вызывает CurrentSourceControlProvider->Close()
430   Записывает в CurrentSourceControlProvider значение &DefaultSourceControlProvider
432   Если (OldSourceControlProvider)
434     Вызывает OnSourceControlProviderChanged.Broadcast(*OldSourceControlProvider, *CurrentSourceControlProvider)
```

<a id="sym-965538"></a>

## FSourceControlModule::GetNumSourceControlProviders

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 439 · function

```
int32 FSourceControlModule::GetNumSourceControlProviders()
```

AST · строки 439–442

```
441 Возвращает IModularFeatures::Get().GetModularFeatureImplementationCount(SourceControlFeatureName)
```

<a id="sym-965539"></a>

## FSourceControlModule::SetCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 444 · function

```
void FSourceControlModule::SetCurrentSourceControlProvider(int32 ProviderIndex)
```

AST · строки 444–449

```
446 Объявляет — TArray<ISourceControlProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ISourceControlProvider>(SourceControlFeatureName);
447 Вызывает check(Providers.IsValidIndex(ProviderIndex))
448 Вызывает SetCurrentSourceControlProvider(*Providers[ProviderIndex])
```

<a id="sym-965540"></a>

## FSourceControlModule::SetCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 451 · function

```
void FSourceControlModule::SetCurrentSourceControlProvider(ISourceControlProvider & InProvider)
```

AST · строки 451–474

```
454 Если (&InProvider == CurrentSourceControlProvider)
456   Завершает вызов без значения
459 Вызывает ClearCurrentSourceControlProvider()
461 Объявляет — ISourceControlProvider* OldSourceControlProvider = CurrentSourceControlProvider;
463 Записывает в CurrentSourceControlProvider значение &InProvider
464 Вызывает CurrentSourceControlProvider->Init(false)
466 Вызывает SourceControlSettings.SetProvider(CurrentSourceControlProvider->GetName().ToString())
468 Вызывает SaveSettings()
470 Если (OldSourceControlProvider)
472   Вызывает OnSourceControlProviderChanged.Broadcast(*OldSourceControlProvider, *CurrentSourceControlProvider)
```

<a id="sym-965541"></a>

## FSourceControlModule::GetSourceControlProviderName

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 476 · function

```
FName FSourceControlModule::GetSourceControlProviderName(int32 ProviderIndex)
```

AST · строки 476–481

```
478 Объявляет — TArray<ISourceControlProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ISourceControlProvider>(SourceControlFeatureName);
479 Вызывает check(Providers.IsValidIndex(ProviderIndex))
480 Возвращает Providers[ProviderIndex]->GetName()
```

<a id="sym-965542"></a>

## FSourceControlModule::GetLoginWidget

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 483 · function

```
TSharedPtr<class SSourceControlLogin> FSourceControlModule::GetLoginWidget() const
```

AST · строки 483–486

```
485 Возвращает SourceControlLoginPtr
```

<a id="sym-965543"></a>

## FSourceControlModule::HandleModularFeatureRegistered

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 488 · function

```
void FSourceControlModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 488–494

```
490 Если (Type == SourceControlFeatureName)
492   Вызывает InitializeSourceControlProviders()
```

<a id="sym-965544"></a>

## FSourceControlModule::HandleModularFeatureUnregistered

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 496 · function

```
void FSourceControlModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 496–502

```
498 Если (Type == SourceControlFeatureName && CurrentSourceControlProvider == static_cast<ISourceControlProvider*>(ModularFeature))
500   Вызывает ClearCurrentSourceControlProvider()
```

<a id="sym-965545"></a>

## FSourceControlModule::OnAssetsCanDelete

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 505 · function

```
void FSourceControlModule::OnAssetsCanDelete(const TArray<UObject * > & InObjects,FCanDeleteAssetResult & OutCanDeleteAssetResult) const
```

AST · строки 505–546

```
507 Объявляет — ISourceControlProvider& SourceControlProvider = GetProvider();
508 Если (IsEnabled() && SourceControlProvider.IsAvailable())
510   Объявляет — TArray<FString> PackagesNames;
511   Вызывает PackagesNames.Reserve(InObjects.Num())
512   Перебор — for (UObject* Object : InObjects)
514     Если (Object)
516       Если (UPackage* ObjectPackage = Object->GetPackage())
518         Объявляет — FString PackageFilename;
519         Если (FPackageName::DoesPackageExist(ObjectPackage->GetName(), &PackageFilename))
521           Вызывает PackagesNames.Add(PackageFilename)
527   Объявляет — TArray<FSourceControlStateRef> PackageSCCStates;
528   Если (PackagesNames.Num())
530     Вызывает SourceControlProvider.GetState(PackagesNames, PackageSCCStates, EStateCacheUsage::ForceUpdate)
533   Перебор — for (const FSourceControlStateRef& SCCState : PackageSCCStates)
535     Если (SCCState->IsSourceControlled())
537       Если (!SCCState->CanDelete())
539         Вызывает OutCanDeleteAssetResult.Set(false)
540         Вызывает UE_LOGF(LogSourceControl, Warning, "Asset(s) can't be deleted because at least one is currently checked out by another user and/or not at latest.")
541         Завершает вызов без значения
```

<a id="sym-965546"></a>

## FSourceControlModule::GetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 549 · function

```
bool FSourceControlModule::GetUseGlobalSettings() const
```

Возвращает результат SourceControlSettings.GetUseGlobalSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает SourceControlSettings.GetUseGlobalSettings()
```

<a id="sym-965547"></a>

## FSourceControlModule::SetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 554 · function

```
void FSourceControlModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

AST · строки 554–560

```
556 Вызывает SourceControlSettings.SetUseGlobalSettings(bIsUseGlobalSettings)
559 Вызывает ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless, EOnLoginWindowStartup::PreserveProvider)
```

<a id="sym-965548"></a>

## FSourceControlModule::GetSourceControlProviderChanging

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 562 · function

```
FSourceControlProviderChanging & FSourceControlModule::GetSourceControlProviderChanging()
```

Границы Ctags · строки 562–565

```
564 Возвращает OnSourceControlProviderChanging
```

<a id="sym-965549"></a>

## FSourceControlModule::RegisterProviderChanged

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 567 · function

```
FDelegateHandle FSourceControlModule::RegisterProviderChanged(const FSourceControlProviderChanged::FDelegate & SourceControlProviderChanged)
```

Возвращает результат OnSourceControlProviderChanged.Add с аргументами SourceControlProviderChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает OnSourceControlProviderChanged.Add(SourceControlProviderChanged)
```

<a id="sym-965550"></a>

## FSourceControlModule::UnregisterProviderChanged

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 572 · function

```
void FSourceControlModule::UnregisterProviderChanged(FDelegateHandle Handle)
```

Передаёт управление OnSourceControlProviderChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает OnSourceControlProviderChanged.Remove(Handle)
```

<a id="sym-965551"></a>

## FSourceControlModule::RegisterPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 577 · function

```
void FSourceControlModule::RegisterPreSubmitChangelistValidationEx(const FSourceControlPreSubmitChangelistValidationExDelegate & PreSubmitChangelistValidationDelegate)
```

Выполняет присваивание OnSourceControlPreSubmitChangelistValidation из PreSubmitChangelistValidationDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 577–580

```
579 Записывает в OnSourceControlPreSubmitChangelistValidation значение PreSubmitChangelistValidationDelegate
```

<a id="sym-965552"></a>

## FSourceControlModule::UnregisterPreSubmitChangelistValidation

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 582 · function

```
void FSourceControlModule::UnregisterPreSubmitChangelistValidation()
```

AST · строки 582–585

```
584 Записывает в OnSourceControlPreSubmitChangelistValidation значение FSourceControlPreSubmitChangelistValidationExDelegate()
```

<a id="sym-965553"></a>

## FSourceControlModule::GetRegisteredPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 587 · function

```
FSourceControlPreSubmitChangelistValidationExDelegate FSourceControlModule::GetRegisteredPreSubmitChangelistValidationEx()
```

AST · строки 587–590

```
589 Возвращает OnSourceControlPreSubmitChangelistValidation
```

<a id="sym-965554"></a>

## FSourceControlModule::RegisterPreSubmitFilesValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 592 · function

```
void FSourceControlModule::RegisterPreSubmitFilesValidationEx(const FSourceControlPreSubmitFilesValidationExDelegate & PreSubmitFilesValidationDelegate)
```

Выполняет присваивание OnSourceControlPreSubmitFilesValidation из PreSubmitFilesValidationDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в OnSourceControlPreSubmitFilesValidation значение PreSubmitFilesValidationDelegate
```

<a id="sym-965555"></a>

## FSourceControlModule::UnregisterPreSubmitFilesValidation

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 597 · function

```
void FSourceControlModule::UnregisterPreSubmitFilesValidation()
```

AST · строки 597–600

```
599 Записывает в OnSourceControlPreSubmitFilesValidation значение FSourceControlPreSubmitFilesValidationExDelegate()
```

<a id="sym-965556"></a>

## FSourceControlModule::GetRegisteredPreSubmitFilesValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 602 · function

```
FSourceControlPreSubmitFilesValidationExDelegate FSourceControlModule::GetRegisteredPreSubmitFilesValidationEx()
```

AST · строки 602–605

```
604 Возвращает OnSourceControlPreSubmitFilesValidation
```

<a id="sym-965557"></a>

## FSourceControlModule::RegisterPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 607 · function

```
FDelegateHandle FSourceControlModule::RegisterPreSubmitFinalize(const FSourceControlPreSubmitFinalizeDelegate::FDelegate & Delegate)
```

Возвращает результат OnPresubmitFinalize.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает OnPresubmitFinalize.Add(Delegate)
```

<a id="sym-965558"></a>

## FSourceControlModule::UnregisterPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 612 · function

```
void FSourceControlModule::UnregisterPreSubmitFinalize(FDelegateHandle Handle)
```

Передаёт управление OnPresubmitFinalize.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 612–615

```
614 Вызывает OnPresubmitFinalize.Remove(Handle)
```

<a id="sym-965559"></a>

## FSourceControlModule::GetOnPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 617 · function

```
const FSourceControlPreSubmitFinalizeDelegate & FSourceControlModule::GetOnPreSubmitFinalize() const
```

Границы Ctags · строки 617–620

```
619 Возвращает OnPresubmitFinalize
```

<a id="sym-965560"></a>

## FSourceControlModule::RegisterFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 622 · function

```
FDelegateHandle FSourceControlModule::RegisterFilesDeleted(const FSourceControlFilesDeletedDelegate::FDelegate & InDelegate)
```

Возвращает результат OnFilesDeleted.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает OnFilesDeleted.Add(InDelegate)
```

<a id="sym-965561"></a>

## FSourceControlModule::UnregisterFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 627 · function

```
void FSourceControlModule::UnregisterFilesDeleted(FDelegateHandle InHandle)
```

Передаёт управление OnFilesDeleted.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает OnFilesDeleted.Remove(InHandle)
```

<a id="sym-965562"></a>

## FSourceControlModule::GetOnFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 632 · function

```
const FSourceControlFilesDeletedDelegate & FSourceControlModule::GetOnFilesDeleted() const
```

Границы Ctags · строки 632–635

```
634 Возвращает OnFilesDeleted
```

<a id="sym-965563"></a>

## FSourceControlModule::RegisterCustomProjectsDelegate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 637 · function

```
void FSourceControlModule::RegisterCustomProjectsDelegate(FSourceControlCustomProjectsDelegate InCustomProjectsDelegate)
```

AST · строки 637–641

```
639 Записывает в CustomProjectsDelegate значение MoveTemp(InCustomProjectsDelegate)
640 Вызывает OnCustomProjectsChanged().Broadcast()
```

<a id="sym-965564"></a>

## FSourceControlModule::UnregisterCustomProjectsDelegate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 643 · function

```
void FSourceControlModule::UnregisterCustomProjectsDelegate()
```

AST · строки 643–647

```
645 Записывает в CustomProjectsDelegate значение FSourceControlCustomProjectsDelegate()
646 Вызывает OnCustomProjectsChanged().Broadcast()
```

<a id="sym-965565"></a>

## FSourceControlModule::GetCustomProjects

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 649 · function

```
TArray<FSourceControlProjectInfo> FSourceControlModule::GetCustomProjects() const
```

AST · строки 649–652

```
651 Возвращает CustomProjectsDelegate.IsBound() ? CustomProjectsDelegate.Execute() : TArray<FSourceControlProjectInfo>()
```

<a id="sym-965566"></a>

## FSourceControlModule::OnCustomProjectsChanged

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 654 · function

```
FSimpleMulticastDelegate & FSourceControlModule::OnCustomProjectsChanged()
```

Границы Ctags · строки 654–657

```
656 Возвращает CustomProjectsChangedDelegate
```

<a id="sym-965567"></a>

## FSourceControlModule::GetSourceControlProjectDir

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 659 · function

```
FString FSourceControlModule::GetSourceControlProjectDir() const
```

AST с фрагментами · строки 659–681

```
662 Объявляет — TArray<FSourceControlProjectInfo> CustomProjects = GetCustomProjects();
663 Если (!CustomProjects.IsEmpty())
665   Возвращает CustomProjects[0].ProjectDirectory
669 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (SourceControlProjectDirDelegate.IsBound())
672 Объявляет — FString ProjectDir = SourceControlProjectDirDelegate.Execute();
673 Если (!ProjectDir.IsEmpty())
675   Возвращает ProjectDir
678 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FPaths::ProjectDir();
```

<a id="sym-965568"></a>

## FSourceControlModule::RegisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 684 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FSourceControlModule::RegisterSourceControlProjectDirDelegate(const FSourceControlProjectDirDelegate & InSourceControlProjectDirDelegate)
```

Выполняет присваивание SourceControlProjectDirDelegate из InSourceControlProjectDirDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 684–687

```
686 Записывает в SourceControlProjectDirDelegate значение InSourceControlProjectDirDelegate
```

<a id="sym-965569"></a>

## FSourceControlModule::UnregisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 689 · function

```
void FSourceControlModule::UnregisterSourceControlProjectDirDelegate()
```

AST · строки 689–692

```
691 Записывает в SourceControlProjectDirDelegate значение FSourceControlProjectDirDelegate()
```

<a id="sym-965570"></a>

## FSourceControlModule::UsesCustomProjectDir

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 694 · function

```
bool FSourceControlModule::UsesCustomProjectDir() const
```

AST · строки 694–713

```
696 Если (CustomProjectsDelegate.IsBound())
698   Объявляет — TArray<FSourceControlProjectInfo> Projects = CustomProjectsDelegate.Execute();
699   Если (!Projects.IsEmpty())
701     Возвращает true
704 Иначе
704   Если (SourceControlProjectDirDelegate.IsBound())
706     Объявляет — FString ProjectDir = SourceControlProjectDirDelegate.Execute();
707     Если (!ProjectDir.IsEmpty())
709       Возвращает true
712 Возвращает false
```

<a id="sym-965571"></a>

## FSourceControlModule::GetSourceControlFileStatusMonitor

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 716 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSourceControlFileStatusMonitor & FSourceControlModule::GetSourceControlFileStatusMonitor()
```

Границы Ctags · строки 716–719

```
718 Возвращает *SourceControlFileStatusMonitor
```

<a id="sym-965572"></a>

## IMPLEMENT_MODULE

Source/Developer/SourceControl/Private/SourceControlModule.cpp, строка 721 · prototype

```
IMPLEMENT_MODULE(FSourceControlModule,SourceControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-965573"></a>

## FSourceControlModule::FSourceControlModule

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 25 · prototype

```
FSourceControlModule::FSourceControlModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965519)

<a id="sym-965574"></a>

## FSourceControlModule::StartupModule

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 28 · prototype

```
void FSourceControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965520)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-965575"></a>

## FSourceControlModule::ShutdownModule

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 29 · prototype

```
void FSourceControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0966.md#sym-965521)

<a id="sym-965576"></a>

## FSourceControlModule::GetProviderNames

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 32 · prototype

```
void FSourceControlModule::GetProviderNames(TArray<FName> & OutProviderNames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965526)

Комментарий исходника

```
ISourceControlModule implementation
```

<a id="sym-965577"></a>

## FSourceControlModule::Tick

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 33 · prototype

```
void FSourceControlModule::Tick()
```

[Разбор связанной реализации](symbols-0966.md#sym-965527)

<a id="sym-965578"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 34 · prototype

```
void FSourceControlModule::QueueStatusUpdate(const TArray<UPackage * > & InPackages)
```

[Разбор связанной реализации](symbols-0966.md#sym-965528)

<a id="sym-965579"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 35 · prototype

```
void FSourceControlModule::QueueStatusUpdate(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965529)

<a id="sym-965580"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 36 · prototype

```
void FSourceControlModule::QueueStatusUpdate(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965530)

<a id="sym-965581"></a>

## FSourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 37 · prototype

```
void FSourceControlModule::QueueStatusUpdate(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0966.md#sym-965531)

<a id="sym-965582"></a>

## FSourceControlModule::IsEnabled

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 38 · prototype

```
bool FSourceControlModule::IsEnabled() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965532)

<a id="sym-965583"></a>

## FSourceControlModule::GetProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 39 · prototype

```
ISourceControlProvider & FSourceControlModule::GetProvider() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965533)

<a id="sym-965584"></a>

## FSourceControlModule::CreateProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 40 · prototype

```
TUniquePtr<ISourceControlProvider> FSourceControlModule::CreateProvider(const FName & ProviderName,const FStringView & OwnerName,const FSourceControlInitSettings & InitialSettings) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965534)

<a id="sym-965585"></a>

## FSourceControlModule::GetAssetDataCache

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 41 · prototype

```
FSourceControlAssetDataCache & FSourceControlModule::GetAssetDataCache()
```

[Разбор связанной реализации](symbols-0966.md#sym-965535)

<a id="sym-965586"></a>

## FSourceControlModule::SetProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 42 · prototype

```
void FSourceControlModule::SetProvider(const FName & InName)
```

[Разбор связанной реализации](symbols-0966.md#sym-965536)

<a id="sym-965587"></a>

## FSourceControlModule::ShowLoginDialog

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 43 · prototype

```
void FSourceControlModule::ShowLoginDialog(const FSourceControlLoginClosed & InOnSourceControlLoginClosed,ELoginWindowMode::Type InLoginWindowMode,EOnLoginWindowStartup::Type InOnLoginWindowStartup=EOnLoginWindowStartup::ResetProviderToNone)
```

[Разбор связанной реализации](symbols-0966.md#sym-965523)

<a id="sym-965588"></a>

## FSourceControlModule::GetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 44 · prototype

```
bool FSourceControlModule::GetUseGlobalSettings() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965546)

<a id="sym-965589"></a>

## FSourceControlModule::SetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 45 · prototype

```
void FSourceControlModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

[Разбор связанной реализации](symbols-0966.md#sym-965547)

<a id="sym-965590"></a>

## FSourceControlModule::GetSourceControlProviderChanging

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 46 · prototype

```
FSourceControlProviderChanging & FSourceControlModule::GetSourceControlProviderChanging()
```

[Разбор связанной реализации](symbols-0966.md#sym-965548)

<a id="sym-965591"></a>

## FSourceControlModule::RegisterProviderChanged

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 47 · prototype

```
FDelegateHandle FSourceControlModule::RegisterProviderChanged(const FSourceControlProviderChanged::FDelegate & SourceControlProviderChanged)
```

[Разбор связанной реализации](symbols-0966.md#sym-965549)

<a id="sym-965592"></a>

## FSourceControlModule::UnregisterProviderChanged

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 48 · prototype

```
void FSourceControlModule::UnregisterProviderChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0966.md#sym-965550)

<a id="sym-965593"></a>

## FSourceControlModule::RegisterPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 50 · prototype

```
void FSourceControlModule::RegisterPreSubmitChangelistValidationEx(const FSourceControlPreSubmitChangelistValidationExDelegate & PreSubmitChangelistValidationDelegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965551)

<a id="sym-965594"></a>

## FSourceControlModule::UnregisterPreSubmitChangelistValidation

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 51 · prototype

```
void FSourceControlModule::UnregisterPreSubmitChangelistValidation()
```

[Разбор связанной реализации](symbols-0966.md#sym-965552)

<a id="sym-965595"></a>

## FSourceControlModule::GetRegisteredPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 52 · prototype

```
FSourceControlPreSubmitChangelistValidationExDelegate FSourceControlModule::GetRegisteredPreSubmitChangelistValidationEx()
```

[Разбор связанной реализации](symbols-0966.md#sym-965553)

<a id="sym-965596"></a>

## FSourceControlModule::RegisterPreSubmitFilesValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 54 · prototype

```
void FSourceControlModule::RegisterPreSubmitFilesValidationEx(const FSourceControlPreSubmitFilesValidationExDelegate & PreSubmitFilesValidationDelegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965554)

<a id="sym-965597"></a>

## FSourceControlModule::UnregisterPreSubmitFilesValidation

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 55 · prototype

```
void FSourceControlModule::UnregisterPreSubmitFilesValidation()
```

[Разбор связанной реализации](symbols-0966.md#sym-965555)

<a id="sym-965598"></a>

## FSourceControlModule::GetRegisteredPreSubmitFilesValidationEx

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 56 · prototype

```
FSourceControlPreSubmitFilesValidationExDelegate FSourceControlModule::GetRegisteredPreSubmitFilesValidationEx()
```

[Разбор связанной реализации](symbols-0966.md#sym-965556)

<a id="sym-965599"></a>

## FSourceControlModule::RegisterPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 58 · prototype

```
FDelegateHandle FSourceControlModule::RegisterPreSubmitFinalize(const FSourceControlPreSubmitFinalizeDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965557)

<a id="sym-965600"></a>

## FSourceControlModule::UnregisterPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 59 · prototype

```
void FSourceControlModule::UnregisterPreSubmitFinalize(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0966.md#sym-965558)

<a id="sym-965601"></a>

## FSourceControlModule::GetOnPreSubmitFinalize

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 60 · prototype

```
const FSourceControlPreSubmitFinalizeDelegate & FSourceControlModule::GetOnPreSubmitFinalize() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965559)

<a id="sym-965602"></a>

## FSourceControlModule::RegisterFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 62 · prototype

```
FDelegateHandle FSourceControlModule::RegisterFilesDeleted(const FSourceControlFilesDeletedDelegate::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965560)

<a id="sym-965603"></a>

## FSourceControlModule::UnregisterFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 63 · prototype

```
void FSourceControlModule::UnregisterFilesDeleted(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0966.md#sym-965561)

<a id="sym-965604"></a>

## FSourceControlModule::GetOnFilesDeleted

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 64 · prototype

```
const FSourceControlFilesDeletedDelegate & FSourceControlModule::GetOnFilesDeleted() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965562)

<a id="sym-965605"></a>

## FSourceControlModule::RegisterCustomProjectsDelegate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 66 · prototype

```
void FSourceControlModule::RegisterCustomProjectsDelegate(FSourceControlCustomProjectsDelegate InCustomProjectsDelegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965563)

<a id="sym-965606"></a>

## FSourceControlModule::UnregisterCustomProjectsDelegate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 67 · prototype

```
void FSourceControlModule::UnregisterCustomProjectsDelegate()
```

[Разбор связанной реализации](symbols-0966.md#sym-965564)

<a id="sym-965607"></a>

## FSourceControlModule::GetCustomProjects

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 68 · prototype

```
TArray<FSourceControlProjectInfo> FSourceControlModule::GetCustomProjects() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965565)

<a id="sym-965608"></a>

## FSourceControlModule::OnCustomProjectsChanged

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 69 · prototype

```
FSimpleMulticastDelegate & FSourceControlModule::OnCustomProjectsChanged()
```

[Разбор связанной реализации](symbols-0966.md#sym-965566)

<a id="sym-965609"></a>

## FSourceControlModule::GetSourceControlProjectDir

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 70 · prototype

```
FString FSourceControlModule::GetSourceControlProjectDir() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965567)

<a id="sym-965610"></a>

## FSourceControlModule::RegisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 73 · prototype

```
void FSourceControlModule::RegisterSourceControlProjectDirDelegate(const FSourceControlProjectDirDelegate & SourceControlProjectDirDelegate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965568)

<a id="sym-965611"></a>

## FSourceControlModule::UnregisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 75 · prototype

```
void FSourceControlModule::UnregisterSourceControlProjectDirDelegate()
```

[Разбор связанной реализации](symbols-0966.md#sym-965569)

<a id="sym-965612"></a>

## FSourceControlModule::UsesCustomProjectDir

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 77 · prototype

```
bool FSourceControlModule::UsesCustomProjectDir() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965570)

<a id="sym-965613"></a>

## FSourceControlModule::GetSourceControlFileStatusMonitor

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 79 · prototype

```
FSourceControlFileStatusMonitor & FSourceControlModule::GetSourceControlFileStatusMonitor()
```

[Разбор связанной реализации](symbols-0966.md#sym-965571)

<a id="sym-965614"></a>

## FSourceControlModule::SaveSettings

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 82 · prototype

```
void FSourceControlModule::SaveSettings()
```

[Разбор связанной реализации](symbols-0966.md#sym-965522)

Комментарий исходника

```
Save the settings to the ini file
```

<a id="sym-965615"></a>

## FSourceControlModule::GetNumSourceControlProviders

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 87 · prototype

```
int32 FSourceControlModule::GetNumSourceControlProviders()
```

[Разбор связанной реализации](symbols-0966.md#sym-965538)

Комментарий исходника

```
Get the number of currently registered source control providers.
```

<a id="sym-965616"></a>

## FSourceControlModule::SetCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 92 · prototype

```
void FSourceControlModule::SetCurrentSourceControlProvider(int32 ProviderIndex)
```

[Разбор связанной реализации](symbols-0966.md#sym-965539)

Комментарий исходника

```
Set the current source control provider by index.
```

<a id="sym-965617"></a>

## FSourceControlModule::GetSourceControlProviderName

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 97 · prototype

```
FName FSourceControlModule::GetSourceControlProviderName(int32 ProviderIndex)
```

[Разбор связанной реализации](symbols-0966.md#sym-965541)

Комментарий исходника

```
Get the name of the source control provider at the specified index.
```

<a id="sym-965618"></a>

## FSourceControlModule::GetLoginWidget

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 102 · prototype

```
TSharedPtr<class SSourceControlLogin> FSourceControlModule::GetLoginWidget() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965542)

Комментарий исходника

```
Get the one and only login widget, if any.
```

<a id="sym-965619"></a>

## FSourceControlModule::Get

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 109 · function

```
FSourceControlModule & FSourceControlModule::Get()
```

Границы Ctags · строки 109–112

```
111 Возвращает FModuleManager::LoadModuleChecked<FSourceControlModule>("SourceControl")
```

<a id="sym-965620"></a>

## FSourceControlModule::InitializeSourceControlProviders

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 116 · prototype

```
void FSourceControlModule::InitializeSourceControlProviders()
```

[Разбор связанной реализации](symbols-0966.md#sym-965525)

Комментарий исходника

```
Refresh & initialize the current source control provider
```

<a id="sym-965621"></a>

## FSourceControlModule::ClearCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 119 · prototype

```
void FSourceControlModule::ClearCurrentSourceControlProvider()
```

[Разбор связанной реализации](symbols-0966.md#sym-965537)

Комментарий исходника

```
Close the current source control provider & set the current to default - 'None'
```

<a id="sym-965622"></a>

## FSourceControlModule::SetCurrentSourceControlProvider

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 122 · prototype

```
void FSourceControlModule::SetCurrentSourceControlProvider(ISourceControlProvider & InProvider)
```

[Разбор связанной реализации](symbols-0966.md#sym-965540)

Комментарий исходника

```
Set the current source control provider to the passed-in value
```

<a id="sym-965623"></a>

## FSourceControlModule::OnSourceControlDialogClosed

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 125 · prototype

```
void FSourceControlModule::OnSourceControlDialogClosed(const TSharedRef<class SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0966.md#sym-965524)

Комментарий исходника

```
Delegate called when the source control window is closed
```

<a id="sym-965624"></a>

## FSourceControlModule::HandleModularFeatureRegistered

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 128 · prototype

```
void FSourceControlModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0966.md#sym-965543)

Комментарий исходника

```
Delegate handling when source control features are registered
```

<a id="sym-965625"></a>

## FSourceControlModule::HandleModularFeatureUnregistered

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 131 · prototype

```
void FSourceControlModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0966.md#sym-965544)

Комментарий исходника

```
Delegate handling when source control features are unregistered
```

<a id="sym-965626"></a>

## FSourceControlModule::OnAssetsCanDelete

Source/Developer/SourceControl/Private/SourceControlModule.h, строка 135 · prototype

```
void FSourceControlModule::OnAssetsCanDelete(const TArray<UObject * > & InObjects,FCanDeleteAssetResult & OutCanDeleteAssetResult) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965545)

Комментарий исходника

```
Delegate called when trying to delete asset(s) to verify that it is allowed by the SourceControl
```

<a id="sym-965627"></a>

## FUpdateStatus::IsDirectoryPath

Source/Developer/SourceControl/Private/SourceControlOperations.cpp, строка 11 · function

```
bool FUpdateStatus::IsDirectoryPath(const FString & Path) const
```

AST · строки 11–45

```
37 Если (bSetRequireDirPathEndWithSeparator)
39   Возвращает Path.EndsWith(TEXT("/")) || Path.EndsWith(TEXT("\\"))
41 Иначе
43   Возвращает IFileManager::Get().DirectoryExists(*Path)
```

<a id="sym-965628"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Private/SourceControlOperations.cpp, строка 48 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDownloadFile::FDownloadFile(FStringView InTargetDirectory,EVerbosity InVerbosity)
```

AST · строки 48–55

```
49 Инициализирует — : FDownloadFile(InTargetDirectory)
51 Если (InVerbosity == EVerbosity::None)
53   Вызывает SetEnableErrorLogging(false)
```

<a id="sym-965629"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Private/SourceControlOperations.cpp, строка 58 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDownloadFile::FDownloadFile(FStringView InTargetDirectory)
```

AST · строки 58–73

```
59 Инициализирует — : TargetDirectory(InTargetDirectory)
61 Вызывает FPaths::NormalizeDirectoryName(TargetDirectory)
67 Объявляет — FText Reason;
68 Если (!FPaths::ValidatePath(TargetDirectory, &Reason))
70   Вызывает UE_LOGF(LogSourceControl, Error, "Path '%ls' passed to FDownloadFile is invalid due to: %ls", *TargetDirectory, *Reason.ToString())
```

<a id="sym-965630"></a>

## FDownloadFile::GetFileData

Source/Developer/SourceControl/Private/SourceControlOperations.cpp, строка 75 · function

```
FSharedBuffer FDownloadFile::GetFileData(const FStringView & Filename)
```

AST · строки 75–87

```
77 Объявляет — const uint32 Hash = GetTypeHash(Filename);
78 Объявляет — FSharedBuffer* Buffer = FileDataMap.FindByHash(Hash, Filename);
79 Если (Buffer != nullptr)
81   Возвращает *Buffer
83 Иначе
85   Возвращает FSharedBuffer()
```

<a id="sym-965631"></a>

## FCreateWorkspace::FCreateWorkspace

Source/Developer/SourceControl/Private/SourceControlOperations.cpp, строка 89 · function

```
FCreateWorkspace::FCreateWorkspace(FStringView InWorkspaceName,FStringView InWorkspaceRoot)
```

AST · строки 89–96

```
90 Инициализирует — : WorkspaceName(InWorkspaceName)
92 Объявляет — TStringBuilder<512> AbsoluteWorkspaceName;
93 Вызывает FPathViews::ToAbsolutePath(InWorkspaceRoot, AbsoluteWorkspaceName)
95 Записывает в WorkspaceRoot значение AbsoluteWorkspaceName.ToString()
```

<a id="sym-965632"></a>

## USourceControlPreferences::IsValidationTagEnabled

Source/Developer/SourceControl/Private/SourceControlPreferences.cpp, строка 10 · function

```
bool USourceControlPreferences::IsValidationTagEnabled()
```

AST · строки 10–13

```
12 Возвращает GetDefault<USourceControlPreferences>()->bEnableValidationTag
```

<a id="sym-965633"></a>

## USourceControlPreferences::ShouldDeleteNewFilesOnRevert

Source/Developer/SourceControl/Private/SourceControlPreferences.cpp, строка 15 · function

```
bool USourceControlPreferences::ShouldDeleteNewFilesOnRevert()
```

AST · строки 15–18

```
17 Возвращает GetDefault<USourceControlPreferences>()->bShouldDeleteNewFilesOnRevert
```

<a id="sym-965634"></a>

## USourceControlPreferences::AreUncontrolledChangelistsEnabled

Source/Developer/SourceControl/Private/SourceControlPreferences.cpp, строка 20 · function

```
bool USourceControlPreferences::AreUncontrolledChangelistsEnabled()
```

AST · строки 20–23

```
22 Возвращает GetDefault<USourceControlPreferences>()->bEnableUncontrolledChangelists
```

<a id="sym-965635"></a>

## USourceControlPreferences::RequiresRevisionControlToRenameLocalizableAssets

Source/Developer/SourceControl/Private/SourceControlPreferences.cpp, строка 25 · function

```
bool USourceControlPreferences::RequiresRevisionControlToRenameLocalizableAssets()
```

AST · строки 25–37

```
28 Объявляет — bool bRevisionControlIsPerforce = true;
29 Объявляет — ISourceControlModule& SCModule = ISourceControlModule::Get();
30 Если (SCModule.IsEnabled())
32   Объявляет — ISourceControlProvider& SCProvider = SCModule.GetProvider();
33   Записывает в bRevisionControlIsPerforce значение SCProvider.GetName() == "Perforce"
36 Возвращает bRevisionControlIsPerforce && GetDefault<USourceControlPreferences>()->bRequiresRevisionControlToRenameLocalizableAssets
```

<a id="sym-965636"></a>

## FSourceControlResultInfo::OnConnectionFailed

Source/Developer/SourceControl/Private/SourceControlResultInfo.cpp, строка 9 · function

```
void FSourceControlResultInfo::OnConnectionFailed()
```

AST · строки 9–13

```
11 Вызывает ErrorMessages.Add(LOCTEXT("SC_ConnectionFailed", "Failed to connect to the server"))
12 Обновляет AdditionalErrorContext операцией |= с EAdditionalErrorContext::ConnectionFailed
```

<a id="sym-965637"></a>

## FSourceControlResultInfo::OnConnectionDroped

Source/Developer/SourceControl/Private/SourceControlResultInfo.cpp, строка 15 · function

```
void FSourceControlResultInfo::OnConnectionDroped()
```

AST · строки 15–19

```
17 Вызывает ErrorMessages.Add(LOCTEXT("SC_ConnectionDropped", "Connection to the server dropped"))
18 Обновляет AdditionalErrorContext операцией |= с EAdditionalErrorContext::ConnectionDropped
```

<a id="sym-965638"></a>

## FSourceControlResultInfo::DidConnectionFail

Source/Developer/SourceControl/Private/SourceControlResultInfo.cpp, строка 21 · function

```
bool FSourceControlResultInfo::DidConnectionFail() const
```

Возвращает результат EnumHasAnyFlags с аргументами AdditionalErrorContext, EAdditionalErrorContext::ConnectionFailed | EAdditionalErrorContext::ConnectionDropped. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–25

```
23 Возвращает EnumHasAnyFlags(AdditionalErrorContext, EAdditionalErrorContext::ConnectionFailed | EAdditionalErrorContext::ConnectionDropped)
```

<a id="sym-965639"></a>

## FSourceControlSettings::GetProvider

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 17 · function

```
const FString & FSourceControlSettings::GetProvider() const
```

Границы Ctags · строки 17–20

```
19 Возвращает Provider
```

<a id="sym-965640"></a>

## FSourceControlSettings::SetProvider

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 22 · function

```
void FSourceControlSettings::SetProvider(const FString & InString)
```

Выполняет присваивание Provider из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в Provider значение InString
```

<a id="sym-965641"></a>

## FSourceControlSettings::GetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 27 · function

```
bool FSourceControlSettings::GetUseGlobalSettings() const
```

AST · строки 27–30

```
29 Возвращает bUseGlobalSettings
```

<a id="sym-965642"></a>

## FSourceControlSettings::SetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 32 · function

```
void FSourceControlSettings::SetUseGlobalSettings(bool bInUseGlobalSettings)
```

Выполняет присваивание bUseGlobalSettings из bInUseGlobalSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в bUseGlobalSettings значение bInUseGlobalSettings
```

<a id="sym-965643"></a>

## FSourceControlSettings::LoadSettings

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 37 · function

```
void FSourceControlSettings::LoadSettings()
```

AST · строки 37–67

```
40 Объявляет — const FString& GlobalIniFile = SourceControlHelpers::GetGlobalSettingsIni();
41 Вызывает GConfig->GetBool(*SourceControlSettingsConstants::SettingsSection, TEXT("UseGlobalSettings"), bUseGlobalSettings, GlobalIniFile)
43 Объявляет — TArray<FString> Tokens;
44 Объявляет — TArray<FString> Switches;
45 Вызывает FCommandLine::Parse( FCommandLine::Get(), Tokens, Switches )
46 Объявляет — TMap<FString, FString> SwitchPairs;
47 Цикл — for (int32 SwitchIdx = Switches.Num() - 1; SwitchIdx >= 0; --SwitchIdx)
49   Объявляет — FString& Switch = Switches[SwitchIdx];
50   Объявляет — TArray<FString> SplitSwitch;
51   Если (2 == Switch.ParseIntoArray(SplitSwitch, TEXT("="), true))
53     Вызывает SwitchPairs.Add(SplitSwitch[0], SplitSwitch[1].TrimQuotes())
54     Вызывает Switches.RemoveAt(SwitchIdx)
58 Если ( SwitchPairs.Contains( TEXT("SCCProvider") ) )
60   Записывает в Provider значение SwitchPairs[TEXT("SCCProvider")]
62 Иначе
64   Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
65   Вызывает GConfig->GetString(*SourceControlSettingsConstants::SettingsSection, TEXT("Provider"), Provider, IniFile)
```

<a id="sym-965644"></a>

## FSourceControlSettings::SaveSettings

Source/Developer/SourceControl/Private/SourceControlSettings.cpp, строка 69 · function

```
void FSourceControlSettings::SaveSettings() const
```

AST · строки 69–75

```
71 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
72 Объявляет — const FString& GlobalIniFile = SourceControlHelpers::GetGlobalSettingsIni();
73 Вызывает GConfig->SetString(*SourceControlSettingsConstants::SettingsSection, TEXT("Provider"), *Provider, IniFile)
74 Вызывает GConfig->SetBool(*SourceControlSettingsConstants::SettingsSection, TEXT("UseGlobalSettings"), bUseGlobalSettings, GlobalIniFile)
```

<a id="sym-965645"></a>

## FSourceControlSettings::FSourceControlSettings

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 10 · function

```
FSourceControlSettings::FSourceControlSettings()
```

AST · строки 10–13

```
11 Инициализирует — : bUseGlobalSettings(false)
12 Пустое тело функции.
```

<a id="sym-965646"></a>

## FSourceControlSettings::GetProvider

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 16 · prototype

```
const FString & FSourceControlSettings::GetProvider() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965639)

Комментарий исходника

```
Get the provider we want to use
```

<a id="sym-965647"></a>

## FSourceControlSettings::SetProvider

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 19 · prototype

```
void FSourceControlSettings::SetProvider(const FString & InString)
```

[Разбор связанной реализации](symbols-0966.md#sym-965640)

Комментарий исходника

```
Set the provider we want to use
```

<a id="sym-965648"></a>

## FSourceControlSettings::GetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 22 · prototype

```
bool FSourceControlSettings::GetUseGlobalSettings() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965641)

Комментарий исходника

```
Get whether we should use global or per-project settings
```

<a id="sym-965649"></a>

## FSourceControlSettings::SetUseGlobalSettings

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 25 · prototype

```
void FSourceControlSettings::SetUseGlobalSettings(bool bInUseGlobalSettings)
```

[Разбор связанной реализации](symbols-0966.md#sym-965642)

Комментарий исходника

```
Set whether we should use global or per-project settings
```

<a id="sym-965650"></a>

## FSourceControlSettings::LoadSettings

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 28 · prototype

```
void FSourceControlSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0966.md#sym-965643)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-965651"></a>

## FSourceControlSettings::SaveSettings

Source/Developer/SourceControl/Private/SourceControlSettings.h, строка 31 · prototype

```
void FSourceControlSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965644)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-965652"></a>

## ISourceControlChangelist::~ISourceControlChangelist

Source/Developer/SourceControl/Public/ISourceControlChangelist.h, строка 21 · prototype

```
ISourceControlChangelist::~ISourceControlChangelist()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965653"></a>

## ISourceControlChangelist::CanDelete

Source/Developer/SourceControl/Public/ISourceControlChangelist.h, строка 27 · function

```
bool ISourceControlChangelist::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-965654"></a>

## ISourceControlChangelist::GetIdentifier

Source/Developer/SourceControl/Public/ISourceControlChangelist.h, строка 32 · function

```
FString ISourceControlChangelist::GetIdentifier() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("")
```

<a id="sym-965655"></a>

## ISourceControlChangelist::IsDefault

Source/Developer/SourceControl/Public/ISourceControlChangelist.h, строка 37 · function

```
bool ISourceControlChangelist::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-965656"></a>

## ISourceControlChangelistState::~ISourceControlChangelistState

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 22 · prototype

```
ISourceControlChangelistState::~ISourceControlChangelistState()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965657"></a>

## ISourceControlChangelistState::GetIconName

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 28 · prototype

```
FName ISourceControlChangelistState::GetIconName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965658"></a>

## ISourceControlChangelistState::GetSmallIconName

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 34 · prototype

```
FName ISourceControlChangelistState::GetSmallIconName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965659"></a>

## ISourceControlChangelistState::GetDisplayText

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 40 · prototype

```
FText ISourceControlChangelistState::GetDisplayText() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965660"></a>

## ISourceControlChangelistState::GetDescriptionText

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 46 · prototype

```
FText ISourceControlChangelistState::GetDescriptionText() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965661"></a>

## ISourceControlChangelistState::SupportsPersistentDescription

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 53 · function

```
bool ISourceControlChangelistState::SupportsPersistentDescription() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-965662"></a>

## ISourceControlChangelistState::GetDisplayTooltip

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 59 · prototype

```
FText ISourceControlChangelistState::GetDisplayTooltip() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965663"></a>

## ISourceControlChangelistState::GetTimeStamp

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 65 · prototype

```
const FDateTime & ISourceControlChangelistState::GetTimeStamp() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965664"></a>

## ISourceControlChangelistState::GetFilesStates

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 67 · prototype

```
const TArray<FSourceControlStateRef> ISourceControlChangelistState::GetFilesStates() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965665"></a>

## ISourceControlChangelistState::GetFilesStatesNum

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 68 · prototype

```
int32 ISourceControlChangelistState::GetFilesStatesNum() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965666"></a>

## ISourceControlChangelistState::GetShelvedFilesStates

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 70 · prototype

```
const TArray<FSourceControlStateRef> ISourceControlChangelistState::GetShelvedFilesStates() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965667"></a>

## ISourceControlChangelistState::GetShelvedFilesStatesNum

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 71 · prototype

```
int32 ISourceControlChangelistState::GetShelvedFilesStatesNum() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965668"></a>

## ISourceControlChangelistState::GetChangelist

Source/Developer/SourceControl/Public/ISourceControlChangelistState.h, строка 77 · prototype

```
FSourceControlChangelistRef ISourceControlChangelistState::GetChangelist() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965669"></a>

## ISourceControlLabel::~ISourceControlLabel

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 17 · prototype

```
ISourceControlLabel::~ISourceControlLabel()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965670"></a>

## ISourceControlLabel::GetName

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 22 · prototype

```
const FString & ISourceControlLabel::GetName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965671"></a>

## ISourceControlLabel::GetFileRevisions

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 29 · function

```
bool ISourceControlLabel::GetFileRevisions(const FString & InFile,TArray<TSharedRef<class ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

AST · строки 29–34

```
31 Объявляет — TArray<FString> Files;
32 Вызывает Files.Add(InFile)
33 Возвращает GetFileRevisions( Files, OutRevisions )
```

<a id="sym-965672"></a>

## ISourceControlLabel::GetFileRevisions

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 41 · prototype

```
bool ISourceControlLabel::GetFileRevisions(const TArray<FString> & InFiles,TArray<TSharedRef<class ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965673"></a>

## ISourceControlLabel::Sync

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 47 · function

```
bool ISourceControlLabel::Sync(const FString & InFilename) const
```

AST · строки 47–52

```
49 Объявляет — TArray<FString> Files;
50 Вызывает Files.Add(InFilename)
51 Возвращает Sync( Files )
```

<a id="sym-965674"></a>

## ISourceControlLabel::Sync

Source/Developer/SourceControl/Public/ISourceControlLabel.h, строка 58 · prototype

```
bool ISourceControlLabel::Sync(const TArray<FString> & InFilenames) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965675"></a>

## FSourceControlProjectInfo::FSourceControlProjectInfo

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 25 · function

```
FSourceControlProjectInfo::FSourceControlProjectInfo()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-965676"></a>

## FSourceControlProjectInfo::FSourceControlProjectInfo

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 28 · function

```
FSourceControlProjectInfo::FSourceControlProjectInfo(FString InProjectDirectory)
```

AST · строки 28–30

```
29 Инициализирует — : ProjectDirectory(MoveTemp(InProjectDirectory))
30 Пустое тело функции.
```

<a id="sym-965677"></a>

## operator ==

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 32 · function

```
bool operator ==(const FSourceControlProjectInfo & A,const FSourceControlProjectInfo & B)
```

AST · строки 32–36

```
34 Возвращает A.ProjectDirectory == B.ProjectDirectory && A.ContentDirectories == B.ContentDirectories
```

<a id="sym-965678"></a>

## operator !=

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 38 · function

```
bool operator !=(const FSourceControlProjectInfo & A,const FSourceControlProjectInfo & B)
```

AST · строки 38–41

```
40 Возвращает !(A == B)
```

<a id="sym-965679"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 50 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSourceControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-965680"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 53 · prototype

```
DECLARE_DELEGATE_OneParam(FSourceControlLoginClosed,bool)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlLoginClosed,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965681"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 56 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FSourceControlProviderChanging)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSourceControlProviderChanging). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965682"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 59 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FSourceControlProviderChanged,ISourceControlProvider &,ISourceControlProvider &)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FSourceControlProviderChanged,ISourceControlProvider &,ISourceControlProvider &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-965683"></a>

## DECLARE_DELEGATE_FourParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 62 · prototype

```
DECLARE_DELEGATE_FourParams(FSourceControlPreSubmitDataValidationDelegate,FSourceControlChangelistPtr,EDataValidationResult &,TArray<FText> &,TArray<FText> &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlPreSubmitDataValidationDelegate,FSourceControlChangelistPtr,EDataValidationResult &,TArray<FText> &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-965684"></a>

## DECLARE_DELEGATE_FourParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 63 · prototype

```
DECLARE_DELEGATE_FourParams(FSourceControlPreSubmitChangelistValidationDelegate,FSourceControlChangelistPtr,EDataValidationResult &,TArray<FText> &,TArray<FText> &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlPreSubmitChangelistValidationDelegate,FSourceControlChangelistPtr,EDataValidationResult &,TArray<FText> &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-965685"></a>

## DECLARE_DELEGATE_FourParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 64 · prototype

```
DECLARE_DELEGATE_FourParams(FSourceControlPreSubmitFilesValidationDelegate,TArray<FSourceControlStateRef> &,EDataValidationResult &,TArray<FText> &,TArray<FText> &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlPreSubmitFilesValidationDelegate,TArray<FSourceControlStateRef> &,EDataValidationResult &,TArray<FText> &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-965686"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 80 · prototype

```
DECLARE_DELEGATE_TwoParams(FSourceControlPreSubmitChangelistValidationExDelegate,FSourceControlChangelistPtr,FSourceControlValidationDelegateResult &)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlPreSubmitChangelistValidationExDelegate,FSourceControlChangelistPtr,FSourceControlValidationDelegateResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-965687"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 81 · prototype

```
DECLARE_DELEGATE_TwoParams(FSourceControlPreSubmitFilesValidationExDelegate,TArray<FSourceControlStateRef> &,FSourceControlValidationDelegateResult &)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlPreSubmitFilesValidationExDelegate,TArray<FSourceControlStateRef> &,FSourceControlValidationDelegateResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-965688"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 84 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FSourceControlProjectInfo>,FSourceControlCustomProjectsDelegate)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FSourceControlProjectInfo>,FSourceControlCustomProjectsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965689"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 87 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FSourceControlProjectDirDelegate)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FSourceControlProjectDirDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965690"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 98 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FSourceControlPreSubmitFinalizeDelegate,const TArray<FString> &,TArray<FText> &,TArray<FText> &)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FSourceControlPreSubmitFinalizeDelegate,const TArray<FString> &,TArray<FText> &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-965691"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSourceControlFilesDeletedDelegate,const TArray<FString> &)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FSourceControlFilesDeletedDelegate,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-965692"></a>

## FScopedDisableSourceControl::FScopedDisableSourceControl

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 141 · prototype

```
FScopedDisableSourceControl::FScopedDisableSourceControl(const bool InDisable=true)
```

[Разбор связанной реализации](symbols-0966.md#sym-965517)

<a id="sym-965693"></a>

## FScopedDisableSourceControl::~FScopedDisableSourceControl

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 142 · prototype

```
FScopedDisableSourceControl::~FScopedDisableSourceControl()
```

[Разбор связанной реализации](symbols-0966.md#sym-965518)

<a id="sym-965694"></a>

## FScopedDisableSourceControl::UE_NONCOPYABLE

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 144 · prototype

```
FScopedDisableSourceControl::UE_NONCOPYABLE(FScopedDisableSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-965695"></a>

## ISourceControlModule::GetProviderNames

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 160 · prototype

```
void ISourceControlModule::GetProviderNames(TArray<FName> & OutProviderNames)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965696"></a>

## ISourceControlModule::Tick

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 166 · prototype

```
void ISourceControlModule::Tick()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965697"></a>

## ISourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 172 · prototype

```
void ISourceControlModule::QueueStatusUpdate(const TArray<UPackage * > & InPackages)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965698"></a>

## ISourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 178 · prototype

```
void ISourceControlModule::QueueStatusUpdate(const TArray<FString> & InFilenames)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965699"></a>

## ISourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 184 · prototype

```
void ISourceControlModule::QueueStatusUpdate(UPackage * InPackage)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965700"></a>

## ISourceControlModule::QueueStatusUpdate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 190 · prototype

```
void ISourceControlModule::QueueStatusUpdate(const FString & InFilename)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965701"></a>

## ISourceControlModule::IsEnabled

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 195 · prototype

```
bool ISourceControlModule::IsEnabled() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965702"></a>

## ISourceControlModule::GetProvider

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 200 · prototype

```
ISourceControlProvider & ISourceControlModule::GetProvider() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965703"></a>

## ISourceControlModule::CreateProvider

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 219 · prototype

```
TUniquePtr<ISourceControlProvider> ISourceControlModule::CreateProvider(const FName & Name,const FStringView & OwningSystem,const FSourceControlInitSettings & InitialSettings) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965704"></a>

## ISourceControlModule::GetAssetDataCache

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 224 · prototype

```
FSourceControlAssetDataCache & ISourceControlModule::GetAssetDataCache()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965705"></a>

## ISourceControlModule::SetProvider

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 231 · prototype

```
void ISourceControlModule::SetProvider(const FName & InName)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965706"></a>

## ISourceControlModule::ShowLoginDialog

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 239 · prototype

```
void ISourceControlModule::ShowLoginDialog(const FSourceControlLoginClosed & InOnSourceControlLoginClosed,ELoginWindowMode::Type InLoginWindowMode,EOnLoginWindowStartup::Type InOnLoginWindowStartup=EOnLoginWindowStartup::ResetProviderToNone)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965707"></a>

## ISourceControlModule::GetUseGlobalSettings

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 245 · prototype

```
bool ISourceControlModule::GetUseGlobalSettings() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965708"></a>

## ISourceControlModule::SetUseGlobalSettings

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 251 · prototype

```
void ISourceControlModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965709"></a>

## ISourceControlModule::GetSourceControlProviderChanging

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 256 · prototype

```
FSourceControlProviderChanging & ISourceControlModule::GetSourceControlProviderChanging()
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965710"></a>

## ISourceControlModule::RegisterProviderChanged

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 261 · prototype

```
FDelegateHandle ISourceControlModule::RegisterProviderChanged(const FSourceControlProviderChanged::FDelegate & SourceControlProviderChanged)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965711"></a>

## ISourceControlModule::UnregisterProviderChanged

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 266 · prototype

```
void ISourceControlModule::UnregisterProviderChanged(FDelegateHandle Handle)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965712"></a>

## ISourceControlModule::RegisterPreSubmitDataValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 270 · function

```
void ISourceControlModule::RegisterPreSubmitDataValidation(const FSourceControlPreSubmitDataValidationDelegate & PreSubmitDataValidationDelegate)
```

Границы Ctags · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-965713"></a>

## ISourceControlModule::RegisterPreSubmitChangelistValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 272 · function

```
void ISourceControlModule::RegisterPreSubmitChangelistValidation(const FSourceControlPreSubmitChangelistValidationDelegate & PreSubmitChangelistValidationDelegate)
```

Границы Ctags · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-965714"></a>

## ISourceControlModule::RegisterPreSubmitFilesValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 274 · function

```
void ISourceControlModule::RegisterPreSubmitFilesValidation(const FSourceControlPreSubmitFilesValidationDelegate & PreSubmitFilesValidationDelegate)
```

Границы Ctags · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-965715"></a>

## ISourceControlModule::UnregisterPreSubmitDataValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 276 · function

```
void ISourceControlModule::UnregisterPreSubmitDataValidation()
```

Границы Ctags · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-965716"></a>

## ISourceControlModule::GetRegisteredPreSubmitDataValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 278 · function

```
FSourceControlPreSubmitDataValidationDelegate ISourceControlModule::GetRegisteredPreSubmitDataValidation()
```

Возвращает результат FSourceControlPreSubmitDataValidationDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает FSourceControlPreSubmitDataValidationDelegate()
```

<a id="sym-965717"></a>

## ISourceControlModule::GetRegisteredPreSubmitChangelistValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 280 · function

```
FSourceControlPreSubmitChangelistValidationDelegate ISourceControlModule::GetRegisteredPreSubmitChangelistValidation()
```

Возвращает результат FSourceControlPreSubmitChangelistValidationDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает FSourceControlPreSubmitChangelistValidationDelegate()
```

<a id="sym-965718"></a>

## ISourceControlModule::GetRegisteredPreSubmitFilesValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 282 · function

```
FSourceControlPreSubmitFilesValidationDelegate ISourceControlModule::GetRegisteredPreSubmitFilesValidation()
```

Возвращает результат FSourceControlPreSubmitFilesValidationDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает FSourceControlPreSubmitFilesValidationDelegate()
```

<a id="sym-965719"></a>

## ISourceControlModule::RegisterPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 287 · prototype

```
void ISourceControlModule::RegisterPreSubmitChangelistValidationEx(const FSourceControlPreSubmitChangelistValidationExDelegate & PreSubmitChangelistValidationDelegate)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965720"></a>

## ISourceControlModule::UnregisterPreSubmitChangelistValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 292 · prototype

```
void ISourceControlModule::UnregisterPreSubmitChangelistValidation()
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965721"></a>

## ISourceControlModule::GetRegisteredPreSubmitChangelistValidationEx

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 297 · prototype

```
FSourceControlPreSubmitChangelistValidationExDelegate ISourceControlModule::GetRegisteredPreSubmitChangelistValidationEx()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965722"></a>

## ISourceControlModule::RegisterPreSubmitFilesValidationEx

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 302 · prototype

```
void ISourceControlModule::RegisterPreSubmitFilesValidationEx(const FSourceControlPreSubmitFilesValidationExDelegate & PreSubmitFilesValidationDelegate)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965723"></a>

## ISourceControlModule::UnregisterPreSubmitFilesValidation

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 307 · prototype

```
void ISourceControlModule::UnregisterPreSubmitFilesValidation()
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965724"></a>

## ISourceControlModule::GetRegisteredPreSubmitFilesValidationEx

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 312 · prototype

```
FSourceControlPreSubmitFilesValidationExDelegate ISourceControlModule::GetRegisteredPreSubmitFilesValidationEx()
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965725"></a>

## ISourceControlModule::RegisterPreSubmitFinalize

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 318 · prototype

```
FDelegateHandle ISourceControlModule::RegisterPreSubmitFinalize(const FSourceControlPreSubmitFinalizeDelegate::FDelegate & Delegate)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965726"></a>

## ISourceControlModule::UnregisterPreSubmitFinalize

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 324 · prototype

```
void ISourceControlModule::UnregisterPreSubmitFinalize(FDelegateHandle Handle)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965727"></a>

## ISourceControlModule::GetOnPreSubmitFinalize

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 330 · prototype

```
const FSourceControlPreSubmitFinalizeDelegate & ISourceControlModule::GetOnPreSubmitFinalize() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965728"></a>

## ISourceControlModule::RegisterFilesDeleted

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 335 · prototype

```
FDelegateHandle ISourceControlModule::RegisterFilesDeleted(const FSourceControlFilesDeletedDelegate::FDelegate & InDelegate)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965729"></a>

## ISourceControlModule::UnregisterFilesDeleted

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 340 · prototype

```
void ISourceControlModule::UnregisterFilesDeleted(FDelegateHandle InHandle)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965730"></a>

## ISourceControlModule::GetOnFilesDeleted

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 345 · prototype

```
const FSourceControlFilesDeletedDelegate & ISourceControlModule::GetOnFilesDeleted() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965731"></a>

## ISourceControlModule::RegisterCustomProjectsDelegate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 350 · prototype

```
void ISourceControlModule::RegisterCustomProjectsDelegate(FSourceControlCustomProjectsDelegate InCustomProjectsDelegate)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965732"></a>

## ISourceControlModule::UnregisterCustomProjectsDelegate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 355 · prototype

```
void ISourceControlModule::UnregisterCustomProjectsDelegate()
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965733"></a>

## ISourceControlModule::GetCustomProjects

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 361 · prototype

```
TArray<FSourceControlProjectInfo> ISourceControlModule::GetCustomProjects() const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965734"></a>

## ISourceControlModule::OnCustomProjectsChanged

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 368 · prototype

```
FSimpleMulticastDelegate & ISourceControlModule::OnCustomProjectsChanged()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965735"></a>

## ISourceControlModule::GetSourceControlProjectDir

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 373 · prototype

```
FString ISourceControlModule::GetSourceControlProjectDir() const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965736"></a>

## ISourceControlModule::RegisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 376 · prototype

```
void ISourceControlModule::RegisterSourceControlProjectDirDelegate(const FSourceControlProjectDirDelegate & SourceControlProjectDirDelegate)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965737"></a>

## ISourceControlModule::UnregisterSourceControlProjectDirDelegate

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 379 · prototype

```
void ISourceControlModule::UnregisterSourceControlProjectDirDelegate()
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965738"></a>

## ISourceControlModule::UsesCustomProjectDir

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 382 · prototype

```
bool ISourceControlModule::UsesCustomProjectDir() const
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965739"></a>

## ISourceControlModule::GetSourceControlFileStatusMonitor

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 387 · prototype

```
FSourceControlFileStatusMonitor & ISourceControlModule::GetSourceControlFileStatusMonitor()
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965740"></a>

## ISourceControlModule::Get

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 394 · function

```
ISourceControlModule & ISourceControlModule::Get()
```

Границы Ctags · строки 394–398

```
396 Объявляет — static FName SourceControlModule("SourceControl");
397 Возвращает FModuleManager::LoadModuleChecked<ISourceControlModule>(SourceControlModule)
```

<a id="sym-965741"></a>

## ISourceControlModule::GetPtr

Source/Developer/SourceControl/Public/ISourceControlModule.h, строка 405 · function

```
ISourceControlModule * ISourceControlModule::GetPtr()
```

AST · строки 405–409

```
407 Объявляет — static FName SourceControlModule("SourceControl");
408 Возвращает FModuleManager::GetModulePtr<ISourceControlModule>(SourceControlModule)
```

<a id="sym-965742"></a>

## ISourceControlOperation::~ISourceControlOperation

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 14 · prototype

```
ISourceControlOperation::~ISourceControlOperation()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965743"></a>

## ISourceControlOperation::GetName

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 17 · prototype

```
FName ISourceControlOperation::GetName() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965744"></a>

## ISourceControlOperation::GetInProgressString

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 20 · function

```
FText ISourceControlOperation::GetInProgressString() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FText()
```

<a id="sym-965745"></a>

## ISourceControlOperation::GetResultInfo

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 26 · function

```
const FSourceControlResultInfo & ISourceControlOperation::GetResultInfo() const
```

Границы Ctags · строки 26–31

```
29 Объявляет — static const FSourceControlResultInfo ResultInfo = FSourceControlResultInfo();
30 Возвращает ResultInfo
```

<a id="sym-965746"></a>

## ISourceControlOperation::AddInfoMessge

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 34 · function

```
void ISourceControlOperation::AddInfoMessge(const FText & InInfo)
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-965747"></a>

## ISourceControlOperation::AddErrorMessge

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 40 · function

```
void ISourceControlOperation::AddErrorMessge(const FText & InError)
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-965748"></a>

## ISourceControlOperation::AddTag

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 46 · function

```
void ISourceControlOperation::AddTag(const FString & InTag)
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-965749"></a>

## ISourceControlOperation::AppendResultInfo

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 55 · function

```
void ISourceControlOperation::AppendResultInfo(const FSourceControlResultInfo & InResultInfo)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-965750"></a>

## ISourceControlOperation::CanBeCalledFromBackgroundThreads

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 65 · function

```
bool ISourceControlOperation::CanBeCalledFromBackgroundThreads() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-965751"></a>

## ISourceControlOperation::ShouldLogErrors

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 73 · function

```
bool ISourceControlOperation::ShouldLogErrors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-965752"></a>

## ISourceControlOperation::ShouldLogInfos

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 81 · function

```
bool ISourceControlOperation::ShouldLogInfos() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-965753"></a>

## ISourceControlOperation::Create

Source/Developer/SourceControl/Public/ISourceControlOperation.h, строка 88 · function

```
TSharedRef<Type,ESPMode::ThreadSafe> ISourceControlOperation::Create(TArgs &&...Args)
```

AST · строки 88–91

```
90 Возвращает MakeShareable( new Type(Forward<TArgs>(Args)...))
```

<a id="sym-965754"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 77 · prototype

```
DECLARE_DELEGATE_TwoParams(FSourceControlOperationComplete,const FSourceControlOperationRef &,ECommandResult::Type)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlOperationComplete,const FSourceControlOperationRef &,ECommandResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-965755"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 80 · prototype

```
DECLARE_DELEGATE_RetVal(FSourceControlOperationRef,FGetSourceControlOperation)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlOperationRef,FGetSourceControlOperation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965756"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 83 · prototype

```
DECLARE_MULTICAST_DELEGATE(FSourceControlStateChanged)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FSourceControlStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-965757"></a>

## ISourceControlProvider::FInitResult::FConnectionErrors::FConnectionErrors

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 146 · prototype

```
ISourceControlProvider::FInitResult::FConnectionErrors::FConnectionErrors()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965758"></a>

## ISourceControlProvider::FInitResult::FConnectionErrors::FConnectionErrors

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 147 · function

```
ISourceControlProvider::FInitResult::FConnectionErrors::FConnectionErrors(const FText & InErrorMessage,const TArray<FText> & InAdditionalErrors)
```

AST · строки 147–150

```
148 Инициализирует — : ErrorMessage(InErrorMessage), AdditionalErrors(InAdditionalErrors)
149 Пустое тело функции.
```

<a id="sym-965759"></a>

## ISourceControlProvider::FInitResult::FConnectionErrors::~FConnectionErrors

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 152 · prototype

```
ISourceControlProvider::FInitResult::FConnectionErrors::~FConnectionErrors()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965760"></a>

## ISourceControlProvider::~ISourceControlProvider

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 160 · prototype

```
ISourceControlProvider::~ISourceControlProvider()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965761"></a>

## ISourceControlProvider::Init

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 166 · prototype

```
void ISourceControlProvider::Init(bool bForceConnection=true)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965762"></a>

## ISourceControlProvider::Init

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 174 · prototype

```
FInitResult ISourceControlProvider::Init(EInitFlags Flags)
```

[Разбор связанной реализации](symbols-0966.md#sym-965277)

Комментарий исходника

```
Initialize source control provider.
@param Flags		Used to specialize initialization behavior, @see EInitFlags

@return			A structure containing the result as well as any errors. @see FInitResult
```

<a id="sym-965763"></a>

## ISourceControlProvider::Close

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 179 · prototype

```
void ISourceControlProvider::Close()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965764"></a>

## ISourceControlProvider::GetName

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 182 · prototype

```
const FName & ISourceControlProvider::GetName() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965765"></a>

## ISourceControlProvider::GetStatusText

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 185 · prototype

```
FText ISourceControlProvider::GetStatusText() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965766"></a>

## ISourceControlProvider::GetStatus

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 188 · prototype

```
TMap<EStatus,FString> ISourceControlProvider::GetStatus() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965767"></a>

## ISourceControlProvider::IsEnabled

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 191 · prototype

```
bool ISourceControlProvider::IsEnabled() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965768"></a>

## ISourceControlProvider::IsAvailable

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 199 · prototype

```
bool ISourceControlProvider::IsAvailable() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965769"></a>

## ISourceControlProvider::Login

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 209 · prototype

```
ECommandResult::Type ISourceControlProvider::Login(const FString & InPassword=FString (),EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965278)

Комментарий исходника

```
Login to the source control server (if any).
This is just a wrapper around Execute().
@param	InPassword						The password (if required) to use when logging in.
@param	InConcurrency					How to execute the operation, blocking or asynchronously on another thread.
@param	InOperationCompleteDelegate		Delegate to call when the operation is completed. This is called back internal to this call when executed on the main thread, or from Tick() when queued for asynchronous execution. If the provider is not enabled or if the command is not suported the delegate is immediately called with ECommandResult::Failed.
@return the result of the operation.
```

<a id="sym-965770"></a>

## ISourceControlProvider::QueryStateBranchConfig

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 216 · prototype

```
bool ISourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965771"></a>

## ISourceControlProvider::RegisterStateBranches

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 223 · prototype

```
void ISourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965772"></a>

## ISourceControlProvider::RegisterStateBranches

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 230 · prototype

```
void ISourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const TArray<FString> & ContentRoots)
```

[Разбор связанной реализации](symbols-0966.md#sym-965279)

Комментарий исходника

```
Register branches to query for state in addition to the current branch
@param	BranchNames			Names of the branches to query
@param	ContentRoots			Paths to the content roots for branch mapping
```

<a id="sym-965773"></a>

## ISourceControlProvider::GetStateBranchIndex

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 237 · prototype

```
int32 ISourceControlProvider::GetStateBranchIndex(const FString & BranchName) const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965774"></a>

## ISourceControlProvider::GetStateBranchAtIndex

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 245 · prototype

```
bool ISourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965775"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 254 · prototype

```
ECommandResult::Type ISourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965776"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 259 · prototype

```
ECommandResult::Type ISourceControlProvider::GetState(const TArray<UPackage * > & InPackages,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965280)

Комментарий исходника

```
Helper overload for state retrieval, see GetState().
```

<a id="sym-965777"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 264 · prototype

```
FSourceControlStatePtr ISourceControlProvider::GetState(const FString & InFile,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965282)

Комментарий исходника

```
Helper overload for state retrieval, see GetState().
```

<a id="sym-965778"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 269 · prototype

```
FSourceControlStatePtr ISourceControlProvider::GetState(const UPackage * InPackage,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965281)

Комментарий исходника

```
Helper overload for state retrieval, see GetState().
```

<a id="sym-965779"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 278 · prototype

```
ECommandResult::Type ISourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965780"></a>

## ISourceControlProvider::GetState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 283 · prototype

```
FSourceControlChangelistStatePtr ISourceControlProvider::GetState(const FSourceControlChangelistRef & InChangelist,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965283)

Комментарий исходника

```
Helper overload for state retrieval, see GetState().
```

<a id="sym-965781"></a>

## ISourceControlProvider::GetCachedStateByPredicate

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 288 · prototype

```
TArray<FSourceControlStateRef> ISourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965782"></a>

## ISourceControlProvider::RegisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 293 · prototype

```
FDelegateHandle ISourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965783"></a>

## ISourceControlProvider::UnregisterSourceControlStateChanged_Handle

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 298 · prototype

```
void ISourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965784"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 309 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965785"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 314 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965284)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965786"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 319 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965285)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965787"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 324 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const UPackage * InPackage,const EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965286)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965788"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 329 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const FString & InFile,const EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965287)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965789"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 334 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,const TArray<UPackage * > & InPackages,const EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965288)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965790"></a>

## ISourceControlProvider::Execute

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 339 · prototype

```
ECommandResult::Type ISourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965289)

Комментарий исходника

```
Helper overload for operation execution, see Execute().
```

<a id="sym-965791"></a>

## ISourceControlProvider::CanExecuteOperation

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 346 · prototype

```
bool ISourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965792"></a>

## ISourceControlProvider::CanCancelOperation

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 353 · prototype

```
bool ISourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965793"></a>

## ISourceControlProvider::CancelOperation

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 359 · prototype

```
void ISourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965794"></a>

## ISourceControlProvider::GetLabel

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 366 · prototype

```
TSharedPtr<class ISourceControlLabel> ISourceControlProvider::GetLabel(const FString & InLabelName) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965290)

Комментарий исходника

```
Get a label matching the passed-in name.
@param	InLabelName	String specifying the label name
@return the label, if any
```

<a id="sym-965795"></a>

## ISourceControlProvider::GetLabels

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 373 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> ISourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965796"></a>

## ISourceControlProvider::GetChangelists

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 380 · prototype

```
TArray<FSourceControlChangelistRef> ISourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965797"></a>

## ISourceControlProvider::TryToDownloadFileFromBackgroundThread

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 393 · prototype

```
bool ISourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const FString & InFile)
```

[Разбор связанной реализации](symbols-0966.md#sym-965291)

Комментарий исходника

```
Executes the FDownloadFile operation, but unlike the ::Execute method this can be called from a background thread, this
works because FDownloadFile is thread safe and it does not change the state of source control.
NOTE: This is only intended for use by the virtualization module and will be deprecated at some point in the future when
thread safety is built into the system.
NOTE: This is only implemented for the perforce source control provider with no plans to extend this to other providers.

@param InOperation The download operation to be executed.
@param InFile The depot path of a file to download.
@return True if the operation was a success, otherwise false.
```

<a id="sym-965798"></a>

## ISourceControlProvider::TryToDownloadFileFromBackgroundThread

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 406 · prototype

```
bool ISourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0966.md#sym-965292)

Комментарий исходника

```
Executes the FDownloadFile operation, but unlike the ::Execute method this can be called from a background thread, this
works because FDownloadFile is thread safe and it does not change the state of source control.
NOTE: This is only intended for use by the virtualization module and will be deprecated at some point in the future when
thread safety is built into the system.
NOTE: This is only implemented for the perforce source control provider with no plans to extend this to other providers.

@param InOperation The download operation to be executed.
@param InFile An array of depot paths for the files to download.
@return True if the operation was a success, otherwise false.
```

<a id="sym-965799"></a>

## ISourceControlProvider::SwitchWorkspace

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 418 · prototype

```
ECommandResult::Type ISourceControlProvider::SwitchWorkspace(FStringView NewWorkspaceName,FSourceControlResultInfo & OutResultInfo,FString * OutOldWorkspaceName)
```

[Разбор связанной реализации](symbols-0966.md#sym-965293)

Комментарий исходника

```
Used to switch the provider from one workspace to another. 
NOTE: This concept is currently only implemented for the perforce source control provider.

@param NewWorkspaceName			The name of the workspace to switch to
@param ResultInfo[out]			Errors and info messages generated will be written here
@param OutOldWorkspaceName[out]	The name of the previous workspace will be written to this FString if the pointer is valid (optional)

@return The result of the operation.
```

<a id="sym-965800"></a>

## ISourceControlProvider::UsesLocalReadOnlyState

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 423 · prototype

```
bool ISourceControlProvider::UsesLocalReadOnlyState() const
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965801"></a>

## ISourceControlProvider::UsesChangelists

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 428 · prototype

```
bool ISourceControlProvider::UsesChangelists() const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965802"></a>

## ISourceControlProvider::UsesUncontrolledChangelists

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 433 · prototype

```
bool ISourceControlProvider::UsesUncontrolledChangelists() const
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965803"></a>

## ISourceControlProvider::UsesCheckout

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 438 · prototype

```
bool ISourceControlProvider::UsesCheckout() const
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965804"></a>

## ISourceControlProvider::UsesFileRevisions

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 443 · prototype

```
bool ISourceControlProvider::UsesFileRevisions() const
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965805"></a>

## ISourceControlProvider::UsesSnapshots

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 448 · prototype

```
bool ISourceControlProvider::UsesSnapshots() const
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965806"></a>

## ISourceControlProvider::UsesSoftRevertOnDelete

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 453 · prototype

```
bool ISourceControlProvider::UsesSoftRevertOnDelete() const
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965807"></a>

## ISourceControlProvider::AllowsDiffAgainstDepot

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 458 · prototype

```
bool ISourceControlProvider::AllowsDiffAgainstDepot() const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965808"></a>

## ISourceControlProvider::HasChangesToSync

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 463 · prototype

```
TOptional<bool> ISourceControlProvider::HasChangesToSync() const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965809"></a>

## ISourceControlProvider::HasChangesToCheckIn

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 468 · prototype

```
TOptional<bool> ISourceControlProvider::HasChangesToCheckIn() const
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965810"></a>

## ISourceControlProvider::IsAtLatestRevision

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 471 · function

```
TOptional<bool> ISourceControlProvider::IsAtLatestRevision() const
```

AST · строки 471–471

```
471 Возвращает TOptional<bool>()
```

<a id="sym-965811"></a>

## ISourceControlProvider::GetNumLocalChanges

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 474 · function

```
TOptional<int> ISourceControlProvider::GetNumLocalChanges() const
```

AST · строки 474–474

```
474 Возвращает TOptional<int>()
```

<a id="sym-965812"></a>

## ISourceControlProvider::Tick

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 479 · prototype

```
void ISourceControlProvider::Tick()
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965813"></a>

## ISourceControlProvider::MakeSettingsWidget

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 486 · prototype

```
TSharedRef<class SWidget> ISourceControlProvider::MakeSettingsWidget() const
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965814"></a>

## ISourceControlProvider::Create

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 504 · function

```
TUniquePtr<ISourceControlProvider> ISourceControlProvider::Create(const FStringView & OwnerName,const FSourceControlInitSettings & InitialSettings) const
```

AST · строки 504–504

```
504 Возвращает TUniquePtr<ISourceControlProvider>()
```

<a id="sym-965815"></a>

## ENUM_CLASS_FLAGS

Source/Developer/SourceControl/Public/ISourceControlProvider.h, строка 507 · prototype

```
ENUM_CLASS_FLAGS(ISourceControlProvider::EInitFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-965816"></a>

## FAnnotationLine::FAnnotationLine

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 15 · function

```
FAnnotationLine::FAnnotationLine(int32 InChangeNumber,const FString & InUserName,const FString & InLine)
```

AST · строки 15–20

```
16 Инициализирует — : ChangeNumber(InChangeNumber) , UserName(InUserName) , Line(InLine)
19 Пустое тело функции.
```

<a id="sym-965817"></a>

## ISourceControlRevision::~ISourceControlRevision

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 36 · prototype

```
ISourceControlRevision::~ISourceControlRevision()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965818"></a>

## ISourceControlRevision::Get

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 44 · prototype

```
bool ISourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency=EConcurrency::Synchronous) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965819"></a>

## ISourceControlRevision::GetAnnotated

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 51 · prototype

```
bool ISourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965820"></a>

## ISourceControlRevision::GetAnnotated

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 58 · prototype

```
bool ISourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965821"></a>

## ISourceControlRevision::GetFilename

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 61 · prototype

```
const FString & ISourceControlRevision::GetFilename() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965822"></a>

## ISourceControlRevision::GetRevisionNumber

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 64 · prototype

```
int32 ISourceControlRevision::GetRevisionNumber() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965823"></a>

## ISourceControlRevision::GetRevision

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 67 · prototype

```
const FString & ISourceControlRevision::GetRevision() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965824"></a>

## ISourceControlRevision::GetDescription

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 70 · prototype

```
const FString & ISourceControlRevision::GetDescription() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965825"></a>

## ISourceControlRevision::GetUserName

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 73 · prototype

```
const FString & ISourceControlRevision::GetUserName() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965826"></a>

## ISourceControlRevision::GetClientSpec

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 76 · prototype

```
const FString & ISourceControlRevision::GetClientSpec() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965827"></a>

## ISourceControlRevision::GetAction

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 79 · prototype

```
const FString & ISourceControlRevision::GetAction() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965828"></a>

## ISourceControlRevision::GetBranchSource

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 82 · prototype

```
TSharedPtr<ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlRevision::GetBranchSource() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965829"></a>

## ISourceControlRevision::GetDate

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 85 · prototype

```
const FDateTime & ISourceControlRevision::GetDate() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965830"></a>

## ISourceControlRevision::GetCheckInIdentifier

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 88 · prototype

```
int32 ISourceControlRevision::GetCheckInIdentifier() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965831"></a>

## ISourceControlRevision::GetFileSize

Source/Developer/SourceControl/Public/ISourceControlRevision.h, строка 91 · prototype

```
int32 ISourceControlRevision::GetFileSize() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965832"></a>

## ISourceControlState::FResolveInfo::IsValid

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 37 · function

```
bool ISourceControlState::FResolveInfo::IsValid() const
```

AST · строки 37–40

```
39 Возвращает !RemoteRevision.IsEmpty() && !RemoteFile.IsEmpty()
```

<a id="sym-965833"></a>

## ISourceControlState::FResolveInfo::operator bool

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 42 · function

```
ISourceControlState::FResolveInfo::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает IsValid()
```

<a id="sym-965834"></a>

## ISourceControlState::~ISourceControlState

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 51 · prototype

```
ISourceControlState::~ISourceControlState()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-965835"></a>

## ISourceControlState::GetHistorySize

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 59 · prototype

```
int32 ISourceControlState::GetHistorySize() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965836"></a>

## ISourceControlState::GetHistoryItem

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 66 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965837"></a>

## ISourceControlState::FindHistoryRevision

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 73 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965838"></a>

## ISourceControlState::FindHistoryRevision

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 80 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlState::FindHistoryRevision(const FString & InRevision) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965839"></a>

## ISourceControlState::GetBaseRevForMerge

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 87 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlState::GetBaseRevForMerge() const
```

AST · строки 87–87

```
87 Возвращает FindHistoryRevision(GetResolveInfo().BaseRevision)
```

<a id="sym-965840"></a>

## ISourceControlState::GetResolveInfo

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 93 · function

```
FResolveInfo ISourceControlState::GetResolveInfo() const
```

AST · строки 93–93

```
93 Возвращает {}
```

<a id="sym-965841"></a>

## ISourceControlState::GetCurrentRevision

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 99 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> ISourceControlState::GetCurrentRevision() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965842"></a>

## ISourceControlState::GetIcon

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 105 · prototype

```
FSlateIcon ISourceControlState::GetIcon() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965843"></a>

## ISourceControlState::GetIconName

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 113 · function

```
FName ISourceControlState::GetIconName() const
```

AST · строки 113–113

```
113 Возвращает NAME_None
```

<a id="sym-965844"></a>

## ISourceControlState::GetSmallIconName

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 120 · function

```
FName ISourceControlState::GetSmallIconName() const
```

AST · строки 120–120

```
120 Возвращает NAME_None
```

<a id="sym-965845"></a>

## ISourceControlState::GetDisplayName

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 126 · prototype

```
FText ISourceControlState::GetDisplayName() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965846"></a>

## ISourceControlState::GetDisplayTooltip

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 132 · prototype

```
FText ISourceControlState::GetDisplayTooltip() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965847"></a>

## ISourceControlState::GetFilename

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 138 · prototype

```
const FString & ISourceControlState::GetFilename() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965848"></a>

## ISourceControlState::GetTimeStamp

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 144 · prototype

```
const FDateTime & ISourceControlState::GetTimeStamp() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965849"></a>

## ISourceControlState::CanCheckIn

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 147 · prototype

```
bool ISourceControlState::CanCheckIn() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965850"></a>

## ISourceControlState::CanCheckout

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 150 · prototype

```
bool ISourceControlState::CanCheckout() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965851"></a>

## ISourceControlState::IsCheckedOut

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 153 · prototype

```
bool ISourceControlState::IsCheckedOut() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965852"></a>

## ISourceControlState::IsCheckedOutOther

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 156 · prototype

```
bool ISourceControlState::IsCheckedOutOther(FString * Who=NULL) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965853"></a>

## ISourceControlState::IsCheckedOutInOtherBranch

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 159 · prototype

```
bool ISourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965854"></a>

## ISourceControlState::IsModifiedInOtherBranch

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 162 · prototype

```
bool ISourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965855"></a>

## ISourceControlState::IsCheckedOutOrModifiedInOtherBranch

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 165 · prototype

```
bool ISourceControlState::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965856"></a>

## ISourceControlState::GetCheckedOutBranches

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 168 · prototype

```
TArray<FString> ISourceControlState::GetCheckedOutBranches() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965857"></a>

## ISourceControlState::GetOtherUserBranchCheckedOuts

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 171 · prototype

```
FString ISourceControlState::GetOtherUserBranchCheckedOuts() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965858"></a>

## ISourceControlState::GetOtherBranchHeadModification

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 176 · prototype

```
bool ISourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965859"></a>

## ISourceControlState::GetCheckInIdentifier

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 178 · prototype

```
FSourceControlChangelistPtr ISourceControlState::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965875)

<a id="sym-965860"></a>

## ISourceControlState::IsCurrent

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 181 · prototype

```
bool ISourceControlState::IsCurrent() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965861"></a>

## ISourceControlState::IsSourceControlled

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 184 · prototype

```
bool ISourceControlState::IsSourceControlled() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965862"></a>

## ISourceControlState::IsLocal

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 187 · function

```
bool ISourceControlState::IsLocal() const
```

AST · строки 187–190

```
189 Возвращает IsAdded() || !IsSourceControlled() || IsIgnored()
```

<a id="sym-965863"></a>

## ISourceControlState::IsAdded

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 193 · prototype

```
bool ISourceControlState::IsAdded() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965864"></a>

## ISourceControlState::IsDeleted

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 196 · prototype

```
bool ISourceControlState::IsDeleted() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965865"></a>

## ISourceControlState::IsIgnored

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 199 · prototype

```
bool ISourceControlState::IsIgnored() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965866"></a>

## ISourceControlState::CanEdit

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 202 · prototype

```
bool ISourceControlState::CanEdit() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965867"></a>

## ISourceControlState::CanDelete

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 205 · prototype

```
bool ISourceControlState::CanDelete() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965868"></a>

## ISourceControlState::IsUnknown

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 208 · prototype

```
bool ISourceControlState::IsUnknown() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965869"></a>

## ISourceControlState::IsModified

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 211 · prototype

```
bool ISourceControlState::IsModified() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965870"></a>

## ISourceControlState::CanAdd

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 217 · prototype

```
bool ISourceControlState::CanAdd() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965871"></a>

## ISourceControlState::IsConflicted

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 220 · function

```
bool ISourceControlState::IsConflicted() const
```

AST · строки 220–223

```
222 Возвращает GetResolveInfo().IsValid()
```

<a id="sym-965872"></a>

## ISourceControlState::CanRevert

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 226 · prototype

```
bool ISourceControlState::CanRevert() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-965873"></a>

## ISourceControlState::GetWarningText

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 229 · function

```
TOptional<FText> ISourceControlState::GetWarningText() const
```

AST · строки 229–240

```
231 Объявляет — TOptional<FText> WarningText;
232 Если (IsConflicted() || !IsCurrent() || IsCheckedOutOther() || (!IsCheckedOut() && (IsCheckedOutInOtherBranch() || IsModifiedInOtherBranch())))
237   Вызывает WarningText.Emplace(GetDisplayTooltip())
239 Возвращает WarningText
```

<a id="sym-965874"></a>

## ISourceControlState::GetStatusText

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 243 · function

```
TOptional<FText> ISourceControlState::GetStatusText() const
```

AST · строки 243–251

```
245 Объявляет — TOptional<FText> StatusText = GetWarningText();
246 Если (!StatusText.IsSet() && IsCheckedOut())
248   Вызывает StatusText.Emplace(GetDisplayTooltip())
250 Возвращает StatusText
```

<a id="sym-965875"></a>

## ISourceControlState::GetCheckInIdentifier

Source/Developer/SourceControl/Public/ISourceControlState.h, строка 254 · function

```
FSourceControlChangelistPtr ISourceControlState::GetCheckInIdentifier() const
```

AST · строки 254–257

```
256 Возвращает {}
```

<a id="sym-965876"></a>

## FRevisionControlStyleManager::~FRevisionControlStyleManager

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 17 · prototype

```
FRevisionControlStyleManager::~FRevisionControlStyleManager()
```

[Разбор связанной реализации](symbols-0966.md#sym-965294)

<a id="sym-965877"></a>

## FRevisionControlStyleManager::ReloadTextures

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 20 · prototype

```
void FRevisionControlStyleManager::ReloadTextures()
```

[Разбор связанной реализации](symbols-0966.md#sym-965295)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-965878"></a>

## FRevisionControlStyleManager::Get

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 23 · prototype

```
const ISlateStyle & FRevisionControlStyleManager::Get()
```

[Разбор связанной реализации](symbols-0966.md#sym-965296)

Комментарий исходника

```
@return The current revision control style being used
```

<a id="sym-965879"></a>

## FRevisionControlStyleManager::GetStyleSetName

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 26 · prototype

```
FName FRevisionControlStyleManager::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0966.md#sym-965297)

Комментарий исходника

```
@return The name of the current revision control style being used
```

<a id="sym-965880"></a>

## FRevisionControlStyleManager::SetActiveRevisionControlStyle

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 29 · prototype

```
void FRevisionControlStyleManager::SetActiveRevisionControlStyle(FName InNewActiveRevisionControlStyleName)
```

[Разбор связанной реализации](symbols-0966.md#sym-965298)

Комментарий исходника

```
Set the active revision control style to the input style name
```

<a id="sym-965881"></a>

## FRevisionControlStyleManager::ResetToDefaultRevisionControlStyle

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 32 · prototype

```
void FRevisionControlStyleManager::ResetToDefaultRevisionControlStyle()
```

[Разбор связанной реализации](symbols-0966.md#sym-965299)

Комментарий исходника

```
Set the active revision control style to the default style
```

<a id="sym-965882"></a>

## FDefaultRevisionControlStyle::FDefaultRevisionControlStyle

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 52 · prototype

```
FDefaultRevisionControlStyle::FDefaultRevisionControlStyle()
```

[Разбор связанной реализации](symbols-0966.md#sym-965300)

<a id="sym-965883"></a>

## FDefaultRevisionControlStyle::GetStyleSetName

Source/Developer/SourceControl/Public/RevisionControlStyle/RevisionControlStyle.h, строка 55 · prototype

```
const FName & FDefaultRevisionControlStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965302)

<a id="sym-965884"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(int32,FNumConflicts)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FNumConflicts). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965885"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsVisible)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsVisible). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965886"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsEnabled)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsEnabled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-965887"></a>

## SSourceControlControls::SLATE_BEGIN_ARGS

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 23 · function

```
SSourceControlControls::SLATE_BEGIN_ARGS(SSourceControlControls)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-965888"></a>

## SSourceControlControls::Construct

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 31 · prototype

```
void SSourceControlControls::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0966.md#sym-965306)

Комментарий исходника

```
Construct this widget
```

<a id="sym-965889"></a>

## SSourceControlControls::GetSourceControlMiddleSeparatorVisibility

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 35 · prototype

```
EVisibility SSourceControlControls::GetSourceControlMiddleSeparatorVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965320)

Комментарий исходника

```
Separators
```

<a id="sym-965890"></a>

## SSourceControlControls::GetSourceControlRightSeparatorVisibility

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 36 · prototype

```
EVisibility SSourceControlControls::GetSourceControlRightSeparatorVisibility() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965312)

<a id="sym-965891"></a>

## SSourceControlControls::IsSourceControlSyncEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 39 · prototype

```
bool SSourceControlControls::IsSourceControlSyncEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965310)

Комментарий исходника

```
Sync button
```

<a id="sym-965892"></a>

## SSourceControlControls::HasSourceControlChangesToSync

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 40 · prototype

```
bool SSourceControlControls::HasSourceControlChangesToSync()
```

[Разбор связанной реализации](symbols-0966.md#sym-965309)

<a id="sym-965893"></a>

## SSourceControlControls::GetSourceControlSyncStatusVisibility

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 41 · prototype

```
EVisibility SSourceControlControls::GetSourceControlSyncStatusVisibility()
```

[Разбор связанной реализации](symbols-0966.md#sym-965311)

<a id="sym-965894"></a>

## SSourceControlControls::GetSourceControlSyncStatusText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 42 · prototype

```
FText SSourceControlControls::GetSourceControlSyncStatusText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965313)

<a id="sym-965895"></a>

## SSourceControlControls::GetSourceControlSyncStatusToolTipText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 43 · prototype

```
FText SSourceControlControls::GetSourceControlSyncStatusToolTipText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965314)

<a id="sym-965896"></a>

## SSourceControlControls::GetSourceControlSyncStatusIcon

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 44 · prototype

```
const FSlateBrush * SSourceControlControls::GetSourceControlSyncStatusIcon()
```

[Разбор связанной реализации](symbols-0966.md#sym-965315)

<a id="sym-965897"></a>

## SSourceControlControls::OnSourceControlSyncClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 45 · prototype

```
FReply SSourceControlControls::OnSourceControlSyncClicked()
```

[Разбор связанной реализации](symbols-0966.md#sym-965316)

<a id="sym-965898"></a>

## SSourceControlControls::IsSourceControlCheckInEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 48 · prototype

```
bool SSourceControlControls::IsSourceControlCheckInEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965318)

Комментарий исходника

```
Check-in button
```

<a id="sym-965899"></a>

## SSourceControlControls::HasSourceControlChangesToCheckIn

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 49 · prototype

```
bool SSourceControlControls::HasSourceControlChangesToCheckIn()
```

[Разбор связанной реализации](symbols-0966.md#sym-965317)

<a id="sym-965900"></a>

## SSourceControlControls::GetSourceControlCheckInStatusVisibility

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 50 · prototype

```
EVisibility SSourceControlControls::GetSourceControlCheckInStatusVisibility()
```

[Разбор связанной реализации](symbols-0966.md#sym-965319)

<a id="sym-965901"></a>

## SSourceControlControls::GetSourceControlCheckInStatusText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 51 · prototype

```
FText SSourceControlControls::GetSourceControlCheckInStatusText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965321)

<a id="sym-965902"></a>

## SSourceControlControls::GetSourceControlCheckInStatusToolTipText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 52 · prototype

```
FText SSourceControlControls::GetSourceControlCheckInStatusToolTipText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965322)

<a id="sym-965903"></a>

## SSourceControlControls::GetSourceControlCheckInStatusIcon

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 53 · prototype

```
const FSlateBrush * SSourceControlControls::GetSourceControlCheckInStatusIcon()
```

[Разбор связанной реализации](symbols-0966.md#sym-965323)

<a id="sym-965904"></a>

## SSourceControlControls::OnSourceControlCheckInChangesClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 54 · prototype

```
FReply SSourceControlControls::OnSourceControlCheckInChangesClicked()
```

[Разбор связанной реализации](symbols-0966.md#sym-965324)

<a id="sym-965905"></a>

## SSourceControlControls::IsSourceControlRestoreAsLatestEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 57 · prototype

```
bool SSourceControlControls::IsSourceControlRestoreAsLatestEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965325)

Комментарий исходника

```
Restore as latest button
```

<a id="sym-965906"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestVisibility

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 58 · prototype

```
EVisibility SSourceControlControls::GetSourceControlRestoreAsLatestVisibility()
```

[Разбор связанной реализации](symbols-0966.md#sym-965326)

<a id="sym-965907"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 59 · prototype

```
FText SSourceControlControls::GetSourceControlRestoreAsLatestText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965327)

<a id="sym-965908"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestToolTipText

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 60 · prototype

```
FText SSourceControlControls::GetSourceControlRestoreAsLatestToolTipText()
```

[Разбор связанной реализации](symbols-0966.md#sym-965328)

<a id="sym-965909"></a>

## SSourceControlControls::GetSourceControlRestoreAsLatestStatusIcon

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 61 · prototype

```
const FSlateBrush * SSourceControlControls::GetSourceControlRestoreAsLatestStatusIcon()
```

[Разбор связанной реализации](symbols-0966.md#sym-965329)

<a id="sym-965910"></a>

## SSourceControlControls::OnSourceControlRestoreAsLatestClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 62 · prototype

```
FReply SSourceControlControls::OnSourceControlRestoreAsLatestClicked()
```

[Разбор связанной реализации](symbols-0966.md#sym-965330)

<a id="sym-965911"></a>

## SSourceControlControls::GetNumConflictsRemaining

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 65 · prototype

```
int32 SSourceControlControls::GetNumConflictsRemaining()
```

[Разбор связанной реализации](symbols-0966.md#sym-965307)

<a id="sym-965912"></a>

## SSourceControlControls::GetNumConflictsUpcoming

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 66 · prototype

```
int32 SSourceControlControls::GetNumConflictsUpcoming()
```

[Разбор связанной реализации](symbols-0966.md#sym-965308)

<a id="sym-965913"></a>

## SSourceControlControls::SetNumConflictsRemaining

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 69 · function

```
void SSourceControlControls::SetNumConflictsRemaining(const FNumConflicts & InNumConflictsRemaining)
```

Выполняет присваивание NumConflictsRemaining из InNumConflictsRemaining. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в NumConflictsRemaining значение InNumConflictsRemaining
```

<a id="sym-965914"></a>

## SSourceControlControls::SetNumConflictsUpcoming

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 70 · function

```
void SSourceControlControls::SetNumConflictsUpcoming(const FNumConflicts & InNumConflictsUpcoming)
```

Выполняет присваивание NumConflictsUpcoming из InNumConflictsUpcoming. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в NumConflictsUpcoming значение InNumConflictsUpcoming
```

<a id="sym-965915"></a>

## SSourceControlControls::SetIsSyncLatestEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 72 · function

```
void SSourceControlControls::SetIsSyncLatestEnabled(const FIsEnabled & InSyncLatestEnabled)
```

Выполняет присваивание IsSyncLatestEnabled из InSyncLatestEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в IsSyncLatestEnabled значение InSyncLatestEnabled
```

<a id="sym-965916"></a>

## SSourceControlControls::SetIsCheckInChangesEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 73 · function

```
void SSourceControlControls::SetIsCheckInChangesEnabled(const FIsEnabled & InCheckInChangesEnabled)
```

Выполняет присваивание IsCheckInChangesEnabled из InCheckInChangesEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в IsCheckInChangesEnabled значение InCheckInChangesEnabled
```

<a id="sym-965917"></a>

## SSourceControlControls::SetIsRestoreAsLatestEnabled

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 74 · function

```
void SSourceControlControls::SetIsRestoreAsLatestEnabled(const FIsEnabled & InRestoreAsLatestEnabled)
```

Выполняет присваивание IsRestoreAsLatestEnabled из InRestoreAsLatestEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в IsRestoreAsLatestEnabled значение InRestoreAsLatestEnabled
```

<a id="sym-965918"></a>

## SSourceControlControls::SetIsSyncLatestVisible

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 76 · function

```
void SSourceControlControls::SetIsSyncLatestVisible(const FIsVisible & InSyncLatestVisible)
```

Выполняет присваивание IsSyncLatestVisible из InSyncLatestVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в IsSyncLatestVisible значение InSyncLatestVisible
```

<a id="sym-965919"></a>

## SSourceControlControls::SetIsCheckInChangesVisible

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 77 · function

```
void SSourceControlControls::SetIsCheckInChangesVisible(const FIsVisible & InCheckInChangesVisible)
```

Выполняет присваивание IsCheckInChangesVisible из InCheckInChangesVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в IsCheckInChangesVisible значение InCheckInChangesVisible
```

<a id="sym-965920"></a>

## SSourceControlControls::SetIsRestoreAsLatestVisible

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 78 · function

```
void SSourceControlControls::SetIsRestoreAsLatestVisible(const FIsVisible & InRestoreAsLatestVisible)
```

Выполняет присваивание IsRestoreAsLatestVisible из InRestoreAsLatestVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в IsRestoreAsLatestVisible значение InRestoreAsLatestVisible
```

<a id="sym-965921"></a>

## SSourceControlControls::SetOnSyncLatestClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 80 · function

```
void SSourceControlControls::SetOnSyncLatestClicked(const FOnClicked & InSyncLatestClicked)
```

Выполняет присваивание OnSyncLatestClicked из InSyncLatestClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в OnSyncLatestClicked значение InSyncLatestClicked
```

<a id="sym-965922"></a>

## SSourceControlControls::SetOnCheckInChangesClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 81 · function

```
void SSourceControlControls::SetOnCheckInChangesClicked(const FOnClicked & InCheckInChangesClicked)
```

Выполняет присваивание OnCheckInChangesClicked из InCheckInChangesClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в OnCheckInChangesClicked значение InCheckInChangesClicked
```

<a id="sym-965923"></a>

## SSourceControlControls::SetOnRestoreAsLatestClicked

Source/Developer/SourceControl/Public/SSourceControlControls.h, строка 82 · function

```
void SSourceControlControls::SetOnRestoreAsLatestClicked(const FOnClicked & InRestoreAsLatestClicked)
```

Выполняет присваивание OnRestoreAsLatestClicked из InRestoreAsLatestClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в OnRestoreAsLatestClicked значение InRestoreAsLatestClicked
```

<a id="sym-965924"></a>

## FScopedSourceControlProgress::FScopedSourceControlProgress

Source/Developer/SourceControl/Public/ScopedSourceControlProgress.h, строка 19 · prototype

```
FScopedSourceControlProgress::FScopedSourceControlProgress(const FText & InText,const FSimpleDelegate & InOnCancelled=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0966.md#sym-965383)

Комментарий исходника

```
Constructor.
Progress dialog is shown immediately (if possible) and is closed when this
object goes out of scope.
@param	InText			The text to display in the progress dialog. If this is empty the dialog will not be shown.
@param	InOnCancelled	The delegate to call when the cancel button is clicked.
```

<a id="sym-965925"></a>

## FScopedSourceControlProgress::~FScopedSourceControlProgress

Source/Developer/SourceControl/Public/ScopedSourceControlProgress.h, строка 22 · prototype

```
FScopedSourceControlProgress::~FScopedSourceControlProgress()
```

[Разбор связанной реализации](symbols-0966.md#sym-965384)

Комментарий исходника

```
Destructor - closes the dialog
```

<a id="sym-965926"></a>

## FScopedSourceControlProgress::Tick

Source/Developer/SourceControl/Public/ScopedSourceControlProgress.h, строка 25 · prototype

```
void FScopedSourceControlProgress::Tick()
```

[Разбор связанной реализации](symbols-0966.md#sym-965385)

Комментарий исходника

```
Makes sure the dialog is ticked
```

<a id="sym-965927"></a>

## FSourceControlAssetDataCache::Startup

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 44 · prototype

```
void FSourceControlAssetDataCache::Startup()
```

[Разбор связанной реализации](symbols-0966.md#sym-965387)

Комментарий исходника

```
Called when SourceControl module is starting up.
```

<a id="sym-965928"></a>

## FSourceControlAssetDataCache::Shutdown

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 47 · prototype

```
void FSourceControlAssetDataCache::Shutdown()
```

[Разбор связанной реализации](symbols-0966.md#sym-965392)

Комментарий исходника

```
Called when SourceControl module is shutting down.
```

<a id="sym-965929"></a>

## FSourceControlAssetDataCache::GetAssetDataArray

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 55 · prototype

```
bool FSourceControlAssetDataCache::GetAssetDataArray(FSourceControlStateRef InFileState,FAssetDataArrayPtr & OutAssetDataArrayPtr)
```

[Разбор связанной реализации](symbols-0966.md#sym-965393)

Комментарий исходника

```
Attempt to get AssetData for the provided SourceControlled file.
@param	InFileState				The asset to retrieve AssetData for.
@param	OutAssetDataArrayPtr	If retrieved, the AssetData will be returned in this argument.
@return True if processing is complete for the requested asset. False if the process is incomplete and AssetData could still be updated in the future.
```

<a id="sym-965930"></a>

## FSourceControlAssetDataCache::Tick

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 60 · prototype

```
void FSourceControlAssetDataCache::Tick()
```

[Разбор связанной реализации](symbols-0966.md#sym-965395)

Комментарий исходника

```
Called every update.
```

<a id="sym-965931"></a>

## FSourceControlAssetDataCache::OnSourceControlDialogShown

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 63 · prototype

```
void FSourceControlAssetDataCache::OnSourceControlDialogShown()
```

[Разбор связанной реализации](symbols-0966.md#sym-965396)

Комментарий исходника

```
Called when Source Control Dialog is shown. Prevents tasks to run while the dialog is opened.
```

<a id="sym-965932"></a>

## FSourceControlAssetDataCache::OnSourceControlDialogClosed

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 66 · prototype

```
void FSourceControlAssetDataCache::OnSourceControlDialogClosed()
```

[Разбор связанной реализации](symbols-0966.md#sym-965397)

Комментарий исходника

```
Called when Source Control Dialog is closed. Allow work to be resumed.
```

<a id="sym-965933"></a>

## FSourceControlAssetDataCache::AddAssetInformationEntry

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 75 · prototype

```
FSourceControlAssetDataEntry * FSourceControlAssetDataCache::AddAssetInformationEntry(FSourceControlStateRef InFileState)
```

[Разбор связанной реализации](symbols-0966.md#sym-965394)

Комментарий исходника

```
Adds a new entry to the AssetData information cache. Retrieving possible informations from SourceControl.
AssetData retrieval process is asynchronous, meaning it could not be available right after this call.
@param	InFileState				The asset to retrieve AssetData for.
@return A pointer to the newly created entry.
```

<a id="sym-965934"></a>

## FSourceControlAssetDataCache::DispatchDownloadFile

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 78 · prototype

```
void FSourceControlAssetDataCache::DispatchDownloadFile()
```

[Разбор связанной реализации](symbols-0966.md#sym-965398)

Комментарий исходника

```
Executes the FDownloadFile fast path for files in FilesToDownload. Game thread only.
```

<a id="sym-965935"></a>

## FSourceControlAssetDataCache::OnDownloadFileComplete

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 84 · prototype

```
void FSourceControlAssetDataCache::OnDownloadFileComplete(const TArray<FString> & InDispatchedFiles,const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0966.md#sym-965400)

Комментарий исходника

```
Called when the asynchronous FDownloadFile operation launched by DispatchDownloadFile completes.
Runs on the game thread.
```

<a id="sym-965936"></a>

## FSourceControlAssetDataCache::DispatchUpdateHistory

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 87 · prototype

```
void FSourceControlAssetDataCache::DispatchUpdateHistory()
```

[Разбор связанной реализации](symbols-0966.md#sym-965401)

Комментарий исходника

```
Executes Source Control Operation to retrieve History for files in FileHistoryToUpdate
```

<a id="sym-965937"></a>

## FSourceControlAssetDataCache::OnUpdateHistoryComplete

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 95 · prototype

```
void FSourceControlAssetDataCache::OnUpdateHistoryComplete(const TArray<FString> & InUpdatedFiles,const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0966.md#sym-965403)

Комментарий исходника

```
Called when the asynchronous Source Control Operation launched by GetFileHistory completes.
@param	InUpdatedFiles	An array representing the updated files.
@param	Operation		The Source Control operation used.
@param	InResult		The result of the operation.
```

<a id="sym-965938"></a>

## FSourceControlAssetDataCache::DispatchFetchAssetData

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 98 · prototype

```
void FSourceControlAssetDataCache::DispatchFetchAssetData()
```

[Разбор связанной реализации](symbols-0966.md#sym-965405)

Комментарий исходника

```
Launches AssetData retrieval tasks for files contained in AssetDataToFetch
```

<a id="sym-965939"></a>

## FSourceControlAssetDataCache::FetchAssetData

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 101 · prototype

```
void FSourceControlAssetDataCache::FetchAssetData(FSourceControlStateRef InFileState)
```

[Разбор связанной реализации](symbols-0966.md#sym-965408)

Комментарий исходника

```
The payload executed by AssetData retrieval tasks
```

<a id="sym-965940"></a>

## FSourceControlAssetDataCache::OnFetchAssetDataComplete

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 104 · prototype

```
void FSourceControlAssetDataCache::OnFetchAssetDataComplete()
```

[Разбор связанной реализации](symbols-0966.md#sym-965409)

Комментарий исходника

```
Called after a FetchAssetData retrieval task has been executed
```

<a id="sym-965941"></a>

## FSourceControlAssetDataCache::UpdatePendingAssetData

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 107 · prototype

```
void FSourceControlAssetDataCache::UpdatePendingAssetData()
```

[Разбор связанной реализации](symbols-0966.md#sym-965410)

Комментарий исходника

```
Updates the AssetData information cache with the information retrieved from Source Control
```

<a id="sym-965942"></a>

## FSourceControlAssetDataCache::OnSourceControlProviderChanged

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 110 · prototype

```
void FSourceControlAssetDataCache::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0966.md#sym-965411)

Комментарий исходника

```
Callback called when the SourceControlProvider is changed
```

<a id="sym-965943"></a>

## FSourceControlAssetDataCache::ClearPendingTasks

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 113 · prototype

```
void FSourceControlAssetDataCache::ClearPendingTasks()
```

[Разбор связанной реализации](symbols-0966.md#sym-965412)

Комментарий исходника

```
Wait for the currently running tasks to finish and clears all queues.
```

<a id="sym-965944"></a>

## FSourceControlAssetDataCache::ClearAssetData

Source/Developer/SourceControl/Public/SourceControlAssetDataCache.h, строка 116 · prototype

```
void FSourceControlAssetDataCache::ClearAssetData(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0966.md#sym-965404)

Комментарий исходника

```
Clears the asset data associated with it
```

<a id="sym-965945"></a>

## FSourceControlFileStatusMonitor::DECLARE_DELEGATE_TwoParams

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 28 · prototype

```
FSourceControlFileStatusMonitor::DECLARE_DELEGATE_TwoParams(FOnSourceControlFileStatus,const FString &,const ISourceControlState *)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSourceControlFileStatus,const FString &,const ISourceControlState *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-965946"></a>

## FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 31 · prototype

```
UE_API FSourceControlFileStatusMonitor::FSourceControlFileStatusMonitor()
```

[Разбор связанной реализации](symbols-0966.md#sym-965414)

<a id="sym-965947"></a>

## FSourceControlFileStatusMonitor::~FSourceControlFileStatusMonitor

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 32 · prototype

```
UE_API FSourceControlFileStatusMonitor::~FSourceControlFileStatusMonitor()
```

[Разбор связанной реализации](symbols-0966.md#sym-965416)

<a id="sym-965948"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFile

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 52 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StartMonitoringFile(uintptr_t OwnerId,const FString & AbsPathname,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

[Разбор связанной реализации](symbols-0966.md#sym-965419)

Комментарий исходника

```
Starts monitoring the source control status of the specified file. If the status is already known (the file is already monitored
by another party), the know status is returned right away, otherwise a request is sent to the source control provider to get the
status. The request is subject to the probation period policy to allow batching requests. The file status is refreshed according to
the refresh period policy.

The caller must be sure to call StopMonitoringFile() when the files status is not desired anymore. It is ok to call StopMonitoringFile()
within the callback OnSourceControlledFileStatus().

@param Owner The unique Id of the caller, typically the caller memory address.
@param AbsPathname The absolute path and filname of the file to monitor.
@param OnSourceControlledFileStatus Delegate invoked whe the status of the file is updated.

@see SetNewRequestProbationPeriod()
@see SetUpdateStatusPeriod()
@see SetSuspendMonitoringPolicy()
@see GetStatusAge()
```

<a id="sym-965949"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 53 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StartMonitoringFiles(uintptr_t OwnerId,const TArray<FString> & AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

[Разбор связанной реализации](symbols-0966.md#sym-965420)

<a id="sym-965950"></a>

## FSourceControlFileStatusMonitor::StartMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 54 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StartMonitoringFiles(uintptr_t OwnerId,const TSet<FString> & AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

[Разбор связанной реализации](symbols-0966.md#sym-965421)

<a id="sym-965951"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFile

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 65 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StopMonitoringFile(uintptr_t OwnerId,const FString & AbsPathname)
```

[Разбор связанной реализации](symbols-0966.md#sym-965422)

Комментарий исходника

```
Stops monitoring the source control status of the specified file. If the specified file is not monitored, the function
returns successfully.

@param OwnerId The unique Id of the caller, typically the caller memory address.
@param AbsPathname The absolute path and filname of the file to stop monitoring.

@note This can be called fron the FOnSourceControlFileStatus callback passed to StartMonitoringFile().
```

<a id="sym-965952"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 66 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId,const TArray<FString> & AbsPathnames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965423)

<a id="sym-965953"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 67 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId,const TSet<FString> & AbsPathnames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965424)

<a id="sym-965954"></a>

## FSourceControlFileStatusMonitor::StopMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 72 · prototype

```
UE_API void FSourceControlFileStatusMonitor::StopMonitoringFiles(uintptr_t OwnerId)
```

[Разбор связанной реализации](symbols-0966.md#sym-965425)

Комментарий исходника

```
Stops monitoring all the files that were registered by the specified owner Id.
```

<a id="sym-965955"></a>

## FSourceControlFileStatusMonitor::SetMonitoringFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 82 · prototype

```
UE_API void FSourceControlFileStatusMonitor::SetMonitoringFiles(uintptr_t OwnerId,TSet<FString> && AbsPathnames,FOnSourceControlFileStatus OnSourceControlledFileStatus)
```

[Разбор связанной реализации](symbols-0966.md#sym-965426)

Комментарий исходника

```
Starts monitoring files that weren't monitored yet by the specified owner, stops monitoring those that were monitored by the owner but are not in the
updated list and keep monitoring files that were monitored before and still in the updated list.

@param OwnerId The unique Id of the caller, typically the caller memory address.
@param AbsPathnames The list of absolute file pathnames that must be monitored. (The set is modified during the operation)
@param OnSourceControlledFileStatus Delegate invoked whe the status of the file is updated.
```

<a id="sym-965956"></a>

## FSourceControlFileStatusMonitor::GetMonitoredFiles

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 87 · prototype

```
UE_API TSet<FString> FSourceControlFileStatusMonitor::GetMonitoredFiles(uintptr_t OwnerId)
```

[Разбор связанной реализации](symbols-0966.md#sym-965427)

Комментарий исходника

```
Returns the set of files being monitored by the specifed owner.
```

<a id="sym-965957"></a>

## FSourceControlFileStatusMonitor::GetStatusAge

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 94 · prototype

```
UE_API TOptional<FTimespan> FSourceControlFileStatusMonitor::GetStatusAge(const FString & AbsPathname) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965428)

Комментарий исходника

```
Returns the file status age, i.e. (now - last_status_update) if the file is
monitored. If the initial status request hasn't been received yet, returns
zero.
```

<a id="sym-965958"></a>

## FSourceControlFileStatusMonitor::SetNewRequestProbationPeriodPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 102 · function

```
void FSourceControlFileStatusMonitor::SetNewRequestProbationPeriodPolicy(const FTimespan & InPropbationPeriod)
```

Выполняет присваивание ProbationPeriodPolicy из InPropbationPeriod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в ProbationPeriodPolicy значение InPropbationPeriod
```

<a id="sym-965959"></a>

## FSourceControlFileStatusMonitor::GetNewRequestProbationPeriodPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 103 · function

```
FTimespan FSourceControlFileStatusMonitor::GetNewRequestProbationPeriodPolicy() const
```

AST · строки 103–103

```
103 Возвращает ProbationPeriodPolicy
```

<a id="sym-965960"></a>

## FSourceControlFileStatusMonitor::SetUpdateStatusPeriodPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 112 · function

```
void FSourceControlFileStatusMonitor::SetUpdateStatusPeriodPolicy(const FTimespan & InRefreshPeriod)
```

Выполняет присваивание RefreshPeriodPolicy из InRefreshPeriod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в RefreshPeriodPolicy значение InRefreshPeriod
```

<a id="sym-965961"></a>

## FSourceControlFileStatusMonitor::GetUpdateStatusPeriodPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 113 · function

```
FTimespan FSourceControlFileStatusMonitor::GetUpdateStatusPeriodPolicy() const
```

AST · строки 113–113

```
113 Возвращает RefreshPeriodPolicy
```

<a id="sym-965962"></a>

## FSourceControlFileStatusMonitor::SetMaxFilePerRequestPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 119 · function

```
void FSourceControlFileStatusMonitor::SetMaxFilePerRequestPolicy(int32 MaxNum)
```

Выполняет присваивание MaxFileNumPerRequestPolicy из MaxNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в MaxFileNumPerRequestPolicy значение MaxNum
```

<a id="sym-965963"></a>

## FSourceControlFileStatusMonitor::GetMaxFilePerRequestPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 120 · function

```
int32 FSourceControlFileStatusMonitor::GetMaxFilePerRequestPolicy() const
```

AST · строки 120–120

```
120 Возвращает MaxFileNumPerRequestPolicy
```

<a id="sym-965964"></a>

## FSourceControlFileStatusMonitor::SetSuspendMonitoringPolicy

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 128 · function

```
void FSourceControlFileStatusMonitor::SetSuspendMonitoringPolicy(TFunction<bool ()> IsMonitoringSuspended)
```

AST · строки 128–128

```
128 Записывает в SuspendMonitoringPolicy значение MoveTemp(IsMonitoringSuspended)
```

<a id="sym-965965"></a>

## FSourceControlFileStatusMonitor::FUintptrHash::GetKeyHash

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 134 · function

```
uint32 FSourceControlFileStatusMonitor::FUintptrHash::GetKeyHash(const uintptr_t & Key)
```

AST · строки 134–137

```
136 Возвращает ::GetTypeHash(static_cast<uint64>(Key))
```

<a id="sym-965966"></a>

## FSourceControlFileStatusMonitor::FSourceControlFileStatus::FSourceControlFileStatus

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 142 · function

```
FSourceControlFileStatusMonitor::FSourceControlFileStatus::FSourceControlFileStatus(uintptr_t OriginalOwnerId,FOnSourceControlFileStatus InFileStatusUpdateDelegate)
```

AST · строки 142–145

```
144 Вызывает OwnerDelegateMap.Emplace(OriginalOwnerId, MoveTemp(InFileStatusUpdateDelegate))
```

<a id="sym-965967"></a>

## FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 154 · prototype

```
UE_API void FSourceControlFileStatusMonitor::OnSourceControlStatusUpdate(const TSharedRef<ISourceControlOperation> & InOperation,ECommandResult::Type InType)
```

[Разбор связанной реализации](symbols-0966.md#sym-965431)

Комментарий исходника

```
Invoked when the source control has updated the status for the requested files.
```

<a id="sym-965968"></a>

## FSourceControlFileStatusMonitor::OnSourceControlProviderChanged

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 157 · prototype

```
UE_API void FSourceControlFileStatusMonitor::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0966.md#sym-965418)

Комментарий исходника

```
Invoked when the source control provider changes.
```

<a id="sym-965969"></a>

## FSourceControlFileStatusMonitor::Tick

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 160 · prototype

```
UE_API bool FSourceControlFileStatusMonitor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0966.md#sym-965429)

Комментарий исходника

```
Invoked by the main loop ticker to fire source control requests.
```

<a id="sym-965970"></a>

## FSourceControlFileStatusMonitor::FindFileStatus

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 163 · prototype

```
UE_API TSharedPtr<FSourceControlFileStatus> FSourceControlFileStatusMonitor::FindFileStatus(const FString & Pathname) const
```

Комментарий исходника

```
Returns the specified files status or null if not found.
```

<a id="sym-965971"></a>

## FSourceControlFileStatusMonitor::HasOngoingRequest

Source/Developer/SourceControl/Public/SourceControlFileStatusMonitor.h, строка 166 · function

```
bool FSourceControlFileStatusMonitor::HasOngoingRequest() const
```

AST · строки 166–166

```
166 Возвращает RequestedStatusFiles.Num() > 0
```

<a id="sym-965972"></a>

## FSourceControlState::FSourceControlState

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 43 · function

```
FSourceControlState::FSourceControlState()
```

AST · строки 43–61

```
43 Инициализирует — : bIsValid(false), bIsUnknown(false), bCanCheckIn(false), bCanCheckOut(false), bIsCheckedOut(false), bIsCurrent(false), bIsSourceControlled(false), bIsAdded(false), bIsDeleted(false), bIsIgnored(false), bCanEdit(false), bCanDelete(false), bIsModified(false), bCanAdd(false), bIsConflicted(false), bCanRevert(false), bIsCheckedOutOther(false)
61 Пустое тело функции.
```

<a id="sym-965973"></a>

## FSourceControlState::SetFromStatus

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 63 · function

```
void FSourceControlState::SetFromStatus(const FSourceControlStatePtr & InStatus)
```

AST · строки 63–115

```
65 Если (InStatus)
67   Записывает в bIsValid значение true
71   Записывает в bIsUnknown значение InStatus->IsUnknown()
72   Записывает в bIsSourceControlled значение InStatus->IsSourceControlled()
73   Записывает в bCanCheckIn значение InStatus->CanCheckIn()
74   Записывает в bCanCheckOut значение InStatus->CanCheckout()
75   Записывает в bIsCheckedOut значение InStatus->IsCheckedOut()
76   Записывает в bIsCurrent значение InStatus->IsCurrent()
77   Записывает в bIsAdded значение InStatus->IsAdded()
78   Записывает в bIsDeleted значение InStatus->IsDeleted()
79   Записывает в bIsIgnored значение InStatus->IsIgnored()
80   Записывает в bCanEdit значение InStatus->CanEdit()
81   Записывает в bCanDelete значение InStatus->CanDelete()
82   Записывает в bCanAdd значение InStatus->CanAdd()
83   Записывает в bIsConflicted значение InStatus->IsConflicted()
84   Записывает в bCanRevert значение InStatus->CanRevert()
85   Записывает в bIsModified значение InStatus->IsModified()
86   Записывает в bIsCheckedOutOther значение InStatus->IsCheckedOutOther()
87   Записывает в bIsCheckedOutInOtherBranch значение InStatus->IsCheckedOutInOtherBranch()
88   Записывает в bIsModifiedInOtherBranch значение InStatus->IsModifiedInOtherBranch()
89   Записывает в Filename значение InStatus->GetFilename()
91   Если (bIsCheckedOutOther)
93     Вызывает InStatus->IsCheckedOutOther(&CheckedOutOther)
97   Объявляет — const int32 HistorySize = InStatus->GetHistorySize();
98   Цикл — for ( int32 Index = 0; Index < HistorySize; Index++ )
100     Если ( const ISourceControlRevision* Revision = InStatus->GetHistoryItem( Index ).Get() )
102       Объявляет — const FString User = Revision->GetUserName();
103       Если ( !User.IsEmpty() )
105         Записывает в PreviousUser значение User
106         Выходит из ближайшего цикла или switch — break;
111 Иначе
113   Записывает в bIsValid значение false
```

<a id="sym-965974"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 222 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnPostCheckOut,const FString &,const FText &,FText &)
```

Явное объявление · строки 222–222

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnPostCheckOut,const FString &,const FText &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-965975"></a>

## USourceControlHelpers::CurrentProvider

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 257 · prototype

```
UE_API FString USourceControlHelpers::CurrentProvider()
```

[Разбор связанной реализации](symbols-0966.md#sym-965439)

Комментарий исходника

```
Determine the name of the current source control provider.
@return	the name of the current source control provider. If one is not set then "None" is returned.
```

<a id="sym-965976"></a>

## USourceControlHelpers::IsEnabled

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 264 · prototype

```
UE_API bool USourceControlHelpers::IsEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965440)

Комментарий исходника

```
Determine if there is a source control system enabled
@return	true if enabled, false if not
```

<a id="sym-965977"></a>

## USourceControlHelpers::IsAvailable

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 273 · prototype

```
UE_API bool USourceControlHelpers::IsAvailable()
```

[Разбор связанной реализации](symbols-0966.md#sym-965441)

Комментарий исходника

```
Quick check if currently set source control provider is enabled and available for use
(server-based providers can use this to return whether the server is available or not)

@return	true if source control is available, false if it is not
```

<a id="sym-965978"></a>

## USourceControlHelpers::LastErrorMsg

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 280 · prototype

```
UE_API FText USourceControlHelpers::LastErrorMsg()
```

[Разбор связанной реализации](symbols-0966.md#sym-965442)

Комментарий исходника

```
Get status text set by SourceControl system if an error occurs regardless whether bSilent is set or not.
Only set if there was an error.
```

<a id="sym-965979"></a>

## USourceControlHelpers::SyncFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 291 · prototype

```
UE_API bool USourceControlHelpers::SyncFile(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965443)

Комментарий исходника

```
Use currently set source control provider to sync a file or directory to the head revision.
@note	Blocks until action is complete.

@param	InFile	The file or directory to sync - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965980"></a>

## USourceControlHelpers::SyncFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 302 · prototype

```
UE_API bool USourceControlHelpers::SyncFiles(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965444)

Комментарий исходника

```
Use currently set source control provider to sync files or directories to the head revision.
@note	Blocks until action is complete.

@param	InFiles	Files or directories to sync - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965981"></a>

## USourceControlHelpers::CheckOutFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 313 · prototype

```
UE_API bool USourceControlHelpers::CheckOutFile(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965446)

Комментарий исходника

```
Use currently set source control provider to check out a file.
@note	Blocks until action is complete.

@param	InFile		The file to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965982"></a>

## USourceControlHelpers::CheckOutFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 324 · prototype

```
UE_API bool USourceControlHelpers::CheckOutFiles(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965447)

Комментарий исходника

```
Use currently set source control provider to check out specified files.
@note	Blocks until action is complete.

@param	InFiles		Files to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965983"></a>

## USourceControlHelpers::CheckOutOrAddFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 335 · prototype

```
UE_API bool USourceControlHelpers::CheckOutOrAddFile(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965448)

Комментарий исходника

```
Use currently set source control provider to check out file or mark it for add.
@note	Blocks until action is complete.

@param	InFile		The file to check out/add - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965984"></a>

## USourceControlHelpers::CheckOutOrAddFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 346 · prototype

```
UE_API bool USourceControlHelpers::CheckOutOrAddFiles(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965449)

Комментарий исходника

```
Use currently set source control provider to check out files or mark them for add.
@note	Blocks until action is complete.

@param	InFiles		The files to check out/add - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965985"></a>

## USourceControlHelpers::CheckoutOrMarkForAdd

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 359 · prototype

```
UE_API bool USourceControlHelpers::CheckoutOrMarkForAdd(const FString & InDestFile,const FText & InFileDescription,const FOnPostCheckOut & OnPostCheckOut,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0966.md#sym-965489)

Комментарий исходника

```
Helper function perform an operation on files in our 'source controlled' directories, handling checkout/add etc.
@note	Blocks until action is complete. Older C++ only version of CheckOutOrAddFile().

@param	InDestFile			The path to the destination file
@param	InFileDescription	Description of the file to display to the user, e.g. "Text" or "Image"
@param	OnPostCheckOut		Delegate used for performing operation on files that may need a checkout, but before they are added to source control 
@param	OutFailReason		Text describing why the operation failed
@return	Success or failure of the operation
@see     CheckOutOrAddFile()
```

<a id="sym-965986"></a>

## USourceControlHelpers::MarkFileForAdd

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 370 · prototype

```
UE_API bool USourceControlHelpers::MarkFileForAdd(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965450)

Комментарий исходника

```
Use currently set source control provider to mark a file for add. Does nothing (and returns true) if the file is already under SC
@note	Blocks until action is complete.

@param	InFile		The file to add - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965987"></a>

## USourceControlHelpers::MarkFilesForAdd

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 381 · prototype

```
UE_API bool USourceControlHelpers::MarkFilesForAdd(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965451)

Комментарий исходника

```
Use currently set source control provider to mark files for add. Does nothing (and returns true) for any file that is already under SC
@note	Blocks until action is complete.

@param	InFiles		Files to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965988"></a>

## USourceControlHelpers::MarkFileForDelete

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 393 · prototype

```
UE_API bool USourceControlHelpers::MarkFileForDelete(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965452)

Комментарий исходника

```
Use currently set source control provider to remove file from source control and
delete the file.
@note	Blocks until action is complete.

@param	InFile		The file to delete - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965989"></a>

## USourceControlHelpers::MarkFilesForDelete

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 404 · prototype

```
UE_API bool USourceControlHelpers::MarkFilesForDelete(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965453)

Комментарий исходника

```
Use currently set source control provider to remove files from source control and delete the files.
@note	Blocks until action is complete.

@param	InFile		The file to delete - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent		if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965990"></a>

## USourceControlHelpers::RevertFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 415 · prototype

```
UE_API bool USourceControlHelpers::RevertFile(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965454)

Комментарий исходника

```
Use currently set source control provider to revert a file regardless whether any changes will be lost or not.
@note	Blocks until action is complete.

@param	InFile	The file to revert - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965991"></a>

## USourceControlHelpers::ApplyOperationAndReloadPackages

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 427 · prototype

```
UE_API bool USourceControlHelpers::ApplyOperationAndReloadPackages(const TArray<FString> & InPackagesToApplyOperation,const TFunctionRef<bool (const TArray<FString> &)> & InOperation,bool bReloadWorld=false,bool bInteractive=true)
```

[Разбор связанной реализации](symbols-0966.md#sym-965455)

Комментарий исходника

```
Applies the provided function and optionally reloads the world
@param	InPackagesToApplyOperation			The files/packages to apply the operation
@param	InOperation							The function to apply
@param	bReloadWorld						Reload the world
@param	bInteractive						Whether to prompt user when discarding changes
@return true if succeeded.
```

<a id="sym-965992"></a>

## USourceControlHelpers::RevertAndReloadPackages

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 438 · prototype

```
UE_API bool USourceControlHelpers::RevertAndReloadPackages(const TArray<FString> & InPackagesToRevert,bool bRevertAll=false,bool bReloadWorld=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965462)

Комментарий исходника

```
Reverts the provided files then reloads packages.
@param	InPackagesToRevert					The packages to revert
@param	bRevertAll							Whether to revert all files
@param	bReloadWorld						Reload the world
@return true if succeeded.
```

<a id="sym-965993"></a>

## USourceControlHelpers::RevertAllChangesAndReloadWorld

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 444 · prototype

```
UE_API bool USourceControlHelpers::RevertAllChangesAndReloadWorld()
```

[Разбор связанной реализации](symbols-0966.md#sym-965461)

Комментарий исходника

```
Reverts all changes and then reloads the world.
@return true if succeeded.
```

<a id="sym-965994"></a>

## USourceControlHelpers::RevertFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 457 · prototype

```
UE_API bool USourceControlHelpers::RevertFiles(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965465)

Комментарий исходника

```
Use currently set source control provider to revert files regardless whether any changes will be lost or not.
@note	Blocks until action is complete.

@param	InFiles	Files to revert - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965995"></a>

## USourceControlHelpers::RevertUnchangedFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 468 · prototype

```
UE_API bool USourceControlHelpers::RevertUnchangedFile(const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965466)

Комментарий исходника

```
Use currently set source control provider to revert a file provided no changes have been made.
@note	Blocks until action is complete.

@param	InFile	File to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965996"></a>

## USourceControlHelpers::RevertUnchangedFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 479 · prototype

```
UE_API bool USourceControlHelpers::RevertUnchangedFiles(const TArray<FString> & InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965467)

Комментарий исходника

```
Use currently set source control provider to revert files provided no changes have been made.
@note	Blocks until action is complete.

@param	InFiles	Files to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent	if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965997"></a>

## USourceControlHelpers::RevertUnchangedFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 489 · prototype

```
UE_API void USourceControlHelpers::RevertUnchangedFiles(ISourceControlProvider & InProvider,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0966.md#sym-965486)

Комментарий исходника

```
Helper function to get a list of files that are unchanged & revert them. This runs synchronous commands.
@note	Older C++ only version of RevertFiles(Files, false).
@see		RevertFiles()

@param	InProvider	The provider to use
@param	InFiles		The files to operate on
```

<a id="sym-965998"></a>

## USourceControlHelpers::CheckInFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 502 · prototype

```
UE_API bool USourceControlHelpers::CheckInFile(const FString & InFile,const FString & InDescription,bool bSilent=false,bool bKeepCheckedOut=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965468)

Комментарий исходника

```
Use currently set source control provider to check in a file.
@note	Blocks until action is complete.

@param	InFile			The file to check in - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	InDescription	Description for check in
@param	bSilent			if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@param	bKeepCheckedOut Keep files checked-out after checking in. This is helpful for maintaining "ownership" of files if further operations are needed.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-965999"></a>

## USourceControlHelpers::CheckInFiles

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 515 · prototype

```
UE_API bool USourceControlHelpers::CheckInFiles(const TArray<FString> & InFiles,const FString & InDescription,bool bSilent=false,bool bKeepCheckedOut=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965469)

Комментарий исходника

```
Use currently set source control provider to check in specified files.
@note	Blocks until action is complete.

@param	InFiles			Files to check out - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	InDescription	Description for check in
@param	bSilent			if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@param	bKeepCheckedOut Keep files checked-out after checking in. This is helpful for maintaining "ownership" of files if further operations are needed.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

<a id="sym-966000"></a>

## USourceControlHelpers::CopyFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 527 · prototype

```
UE_API bool USourceControlHelpers::CopyFile(const FString & InSourceFile,const FString & InDestFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965470)

Комментарий исходника

```
Use currently set source control provider to copy a file.
@note	Blocks until action is complete.

@param	InSourceFile	Source file string to copy from - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	InDestFile		Source file string to copy to - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard). If package, then uses same extension as source file.
@param	bSilent			if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	true if succeeded, false if failed and can call LastErrorMsg() for more info.
```

